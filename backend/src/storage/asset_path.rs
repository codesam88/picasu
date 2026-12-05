//! Root-relative asset paths: `(root, rel)` pairs instead of host absolute
//! paths.
//!
//! [`AssetLocation::from_absolute`] canonicalizes first (resolving symlinks)
//! and then requires containment under one of the configured roots; anything
//! outside `IMAGE_HOME`/`USERS_HOME`, the `users_home` root itself, or an
//! owner segment that fails user-id validation is refused with an explicit
//! error and never becomes a stored location. [`AssetLocation::resolve`] is
//! the single place a stored `(root, rel)` becomes an absolute path again,
//! via `get_resolved_image_home` / `users_dir_for`.
//!
//! Ingest is canonicalize-then-relativize: every stored key and `rel` is the
//! canonical form, so comparisons between stored locations are consistent
//! (a directory move only rewrites the `rel` prefix). A stored location is
//! turned back into an absolute path either lexically, with
//! [`AssetLocation::absolute_path`] (the exact inverse, no syscall, used when
//! rebuilding a display/API path), or with [`AssetLocation::resolve`] at a
//! real filesystem touch point where symlink containment must be re-checked.
//!
//! `rel` is a `String` with `/` separators: every existing path comparison
//! in the codebase operates on `/`-joined strings (`AssetLocation::is_under`
//! subtree checks, the `AssetRecord.path` / `AlbumMetadata.dir_path` fields,
//! the tagged `uploadFolder` form) and redb keys are `&str`, so a `String`
//! keeps byte-identity with today's keys and API rels. For `Personal`,
//! `rel` includes the owner segment (`alice/vacation`), matching how
//! get-albums relativizes against `users_home`. Case and Unicode are
//! preserved verbatim — the filesystem is the source of truth — and every
//! `rel` component must be valid UTF-8 (non-UTF-8 names are refused rather
//! than lossily aliased into one key).

// Some helpers (encoding width checks, error variants) are only exercised by
// the unit tests. File-level allow matches the style in `storage/user_shares.rs`.
#![allow(dead_code, clippy::must_use_candidate)]

use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::auth::users::validate_user_id;
use crate::storage::files::{
    UsersDirError, canonicalize_if_exists, get_resolved_image_home, get_resolved_users_home,
    is_safe_segment, users_dir_for,
};

/// The owning root of an [`AssetLocation`]: which configured home the `rel`
/// is relative to.
///
/// `Global` is the default so a legacy `AssetRecord` written before this
/// field existed deserializes without a migration; such a row is only
/// meaningful as a `Global` location and is discarded by the rebuild path if
/// its `rel` is not actually root-relative.
#[derive(
    Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, bitcode::Encode, bitcode::Decode,
)]
pub enum AssetRoot {
    /// `IMAGE_HOME` — the shared gallery tree.
    #[default]
    Global,
    /// `USERS_HOME/<owner>` — a user's personal tree. `owner` is a validated
    /// user id (see [`AssetLocation::validate`]).
    Personal { owner: String },
}

/// A stored, root-relative asset location: never a host absolute path.
///
/// Fields are public for pattern matching and construction in tests; every
/// consumer boundary re-validates (encode, decode, resolve), so a
/// hand-constructed invalid location cannot reach the filesystem or a key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetLocation {
    pub root: AssetRoot,
    /// Root-relative path with `/` separators. For [`AssetRoot::Personal`]
    /// this includes the owner segment (`alice/vacation`), for
    /// [`AssetRoot::Global`] it is relative to `IMAGE_HOME` (empty for the
    /// root itself).
    pub rel: String,
}

/// Why a path or key was refused. Refusals are explicit so callers can
/// never fall back to storing an absolute path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetPathError {
    /// The path is outside both configured roots — never stored.
    Outside,
    /// The `users_home` root itself is not an asset location.
    UsersRoot,
    /// The owner segment is not a validated user id.
    InvalidOwner,
    /// `rel` is not a safe root-relative form (empty/`.`/`..` segment,
    /// missing owner prefix, or a non-UTF-8 name).
    InvalidRel,
    /// The root this location resolves against is not configured.
    RootNotConfigured(&'static str),
    /// Canonicalizing the resolved path escapes the owning root (symlink).
    Escape,
    /// The key string is not a well-formed length-prefixed encoding.
    MalformedKey,
}

impl std::fmt::Display for AssetPathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Outside => write!(f, "path is outside both configured roots"),
            Self::UsersRoot => write!(f, "the users_home root itself is not an asset location"),
            Self::InvalidOwner => write!(f, "owner is not a validated user id"),
            Self::InvalidRel => write!(f, "rel is not a safe root-relative path"),
            Self::RootNotConfigured(root) => write!(f, "{root} is not configured"),
            Self::Escape => write!(f, "path escapes its owning root through a symlink"),
            Self::MalformedKey => write!(f, "malformed asset path key"),
        }
    }
}

impl std::error::Error for AssetPathError {}

impl AssetLocation {
    /// Classify an absolute path into a root-relative location: canonicalize
    /// (resolving symlinks), then require containment under the owning root.
    ///
    /// # Errors
    /// [`AssetPathError::Outside`] when the canonical path is under neither
    /// root, [`AssetPathError::UsersRoot`] for the `users_home` root itself,
    /// [`AssetPathError::InvalidOwner`] when the first users-root segment is
    /// not a validated user id, [`AssetPathError::InvalidRel`] for a
    /// non-UTF-8 or non-normalized component.
    pub fn from_absolute(path: &Path) -> Result<Self, AssetPathError> {
        let canonical = canonicalize_if_exists(path);

        // Users root first, matching files::classify_path; the two roots are
        // validated disjoint at config load, so at most one branch matches.
        if let Some(users_root) = get_resolved_users_home() {
            let users_root = canonicalize_if_exists(&users_root);
            if canonical == users_root {
                return Err(AssetPathError::UsersRoot);
            }
            if let Ok(rel) = canonical.strip_prefix(&users_root) {
                match rel.components().next() {
                    None => return Err(AssetPathError::UsersRoot),
                    Some(Component::Normal(owner)) => {
                        let owner = owner.to_str().ok_or(AssetPathError::InvalidOwner)?;
                        validate_owner(owner)?;
                    }
                    Some(_) => return Err(AssetPathError::InvalidRel),
                }
                let rel = rel_string(rel)?;
                let owner = rel.split('/').next().unwrap_or_default().to_string();
                return Ok(Self {
                    root: AssetRoot::Personal { owner },
                    rel,
                });
            }
        }

        if let Some(image_root) = get_resolved_image_home() {
            let image_root = canonicalize_if_exists(&image_root);
            if let Ok(rel) = canonical.strip_prefix(&image_root) {
                return Ok(Self {
                    root: AssetRoot::Global,
                    rel: rel_string(rel)?,
                });
            }
        }

        Err(AssetPathError::Outside)
    }

    /// Resolve back to the canonical absolute filesystem path — the single
    /// choke point through `get_resolved_image_home` / `users_dir_for`.
    ///
    /// # Errors
    /// [`AssetPathError::RootNotConfigured`] when the owning home is
    /// unset, [`AssetPathError::InvalidRel`] / [`AssetPathError::InvalidOwner`]
    /// for an invalid location, [`AssetPathError::Escape`] when
    /// canonicalization leaves the owning root (symlinked `rel` component).
    pub fn resolve(&self) -> Result<PathBuf, AssetPathError> {
        self.validate()?;
        let (base, rel) = match &self.root {
            AssetRoot::Global => (
                get_resolved_image_home().ok_or(AssetPathError::RootNotConfigured("IMAGE_HOME"))?,
                self.rel.as_str(),
            ),
            AssetRoot::Personal { owner } => {
                let base = users_dir_for(owner).map_err(|error| match error {
                    UsersDirError::Disabled => AssetPathError::RootNotConfigured("USERS_HOME"),
                    UsersDirError::InvalidUser => AssetPathError::InvalidOwner,
                })?;
                // rel includes the owner segment; join the rest onto the
                // owner's directory so users_dir_for stays the choke point.
                let rest = self
                    .rel
                    .strip_prefix(owner.as_str())
                    .ok_or(AssetPathError::InvalidRel)?;
                (base, rest.strip_prefix('/').unwrap_or(rest))
            }
        };
        let joined = if rel.is_empty() {
            base.clone()
        } else {
            base.join(rel)
        };
        // Canonicalize first, then require containment under the owning root:
        // a rel component that symlinks outside the root is refused.
        let canonical = canonicalize_if_exists(&joined);
        if !canonical.starts_with(canonicalize_if_exists(&base)) {
            return Err(AssetPathError::Escape);
        }
        Ok(canonical)
    }

    /// Rebuild the absolute path by joining the configured root with `rel`.
    ///
    /// Unlike [`AssetLocation::resolve`] this is lexical and syscall-free:
    /// `rel` was canonicalized when the location was ingested, so the join is
    /// the exact inverse of [`AssetLocation::from_absolute`] for a stored
    /// location. Use [`AssetLocation::resolve`] at a real filesystem touch
    /// point (where symlink containment must be re-checked).
    ///
    /// # Errors
    /// [`AssetPathError::RootNotConfigured`] when the owning home is unset,
    /// plus the validation errors of [`AssetLocation::encode_key`].
    pub fn absolute_path(&self) -> Result<PathBuf, AssetPathError> {
        self.validate()?;
        let base =
            match &self.root {
                AssetRoot::Global => get_resolved_image_home()
                    .ok_or(AssetPathError::RootNotConfigured("IMAGE_HOME"))?,
                AssetRoot::Personal { .. } => get_resolved_users_home()
                    .ok_or(AssetPathError::RootNotConfigured("USERS_HOME"))?,
            };
        Ok(if self.rel.is_empty() {
            base
        } else {
            base.join(&self.rel)
        })
    }

    /// Whether this location is `ancestor` itself or sits below it. Both
    /// locations must share the same root; `rel` components are compared by
    /// segment so `a/b` does not match `a/bc`.
    pub fn is_under(&self, ancestor: &Self) -> bool {
        if self.root != ancestor.root {
            return false;
        }
        ancestor.rel.is_empty()
            || self.rel == ancestor.rel
            || self
                .rel
                .strip_prefix(&ancestor.rel)
                .is_some_and(|rest| rest.starts_with('/'))
    }

    /// Encode as the length-prefixed key form for `ASSET_BY_PATH`
    /// (mirrors the `storage/user_shares.rs` `{:03}:{len}:{seg}` pattern).
    ///
    /// # Errors
    /// Validation errors when the location is not storable.
    pub fn encode_key(&self) -> Result<String, AssetPathError> {
        self.validate()?;
        Ok(match &self.root {
            AssetRoot::Global => format!("G:{:03}:{}", self.rel.len(), self.rel),
            AssetRoot::Personal { owner } => format!(
                "P:{:03}:{}:{:03}:{}",
                owner.len(),
                owner,
                self.rel.len(),
                self.rel
            ),
        })
    }

    /// Decode a key produced by [`AssetLocation::encode_key`]. The encoded
    /// length is the field's byte length, zero-padded to a width of 3 (the
    /// canonical form — non-canonical paddings are rejected so one location
    /// cannot produce two distinct keys).
    ///
    /// # Errors
    /// [`AssetPathError::MalformedKey`] for structural violations,
    /// [`AssetPathError::InvalidOwner`] / [`AssetPathError::InvalidRel`]
    /// when the parsed location is not storable.
    pub fn decode_key(key: &str) -> Result<Self, AssetPathError> {
        let (tag, rest) = key.split_once(':').ok_or(AssetPathError::MalformedKey)?;
        let location = match tag {
            "G" => {
                let (rel, rest) = take_field(rest)?;
                if !rest.is_empty() {
                    return Err(AssetPathError::MalformedKey);
                }
                Self {
                    root: AssetRoot::Global,
                    rel: rel.to_string(),
                }
            }
            "P" => {
                let (owner, rest) = take_field(rest)?;
                // The next field is preceded by exactly one separator colon;
                // its absence (or a doubled one) is a malformed key.
                let rest = rest.strip_prefix(':').ok_or(AssetPathError::MalformedKey)?;
                let (rel, rest) = take_field(rest)?;
                if !rest.is_empty() {
                    return Err(AssetPathError::MalformedKey);
                }
                Self {
                    root: AssetRoot::Personal {
                        owner: owner.to_string(),
                    },
                    rel: rel.to_string(),
                }
            }
            _ => return Err(AssetPathError::MalformedKey),
        };
        location.validate()?;
        Ok(location)
    }

    /// Re-check every invariant of this location. Called at every boundary
    /// (encode, decode, resolve) so a hand-constructed invalid location
    /// cannot reach the filesystem or a key.
    fn validate(&self) -> Result<(), AssetPathError> {
        match &self.root {
            AssetRoot::Global => validate_rel(&self.rel, None),
            AssetRoot::Personal { owner } => {
                validate_owner(owner)?;
                validate_rel(&self.rel, Some(owner))
            }
        }
    }
}

/// Parse one `len:value` field (the `storage/user_shares.rs` pattern): the
/// length is in bytes and its canonical encoding is zero-padded to a width
/// of 3, so one location cannot produce two distinct keys.
fn take_field(s: &str) -> Result<(&str, &str), AssetPathError> {
    let (length_text, rest) = s.split_once(':').ok_or(AssetPathError::MalformedKey)?;
    let length: usize = length_text
        .parse()
        .map_err(|_| AssetPathError::MalformedKey)?;
    if length_text != format!("{length:03}") {
        return Err(AssetPathError::MalformedKey);
    }
    // `get` also rejects a length that would cut through a char boundary.
    let field = rest.get(..length).ok_or(AssetPathError::MalformedKey)?;
    Ok((field, &rest[length..]))
}

/// The owner must survive `users_dir_for` unchanged: identity-trimmed user
/// id plus the same segment safety `users_dir_for` applies, so decode and
/// resolve agree on what may be stored.
fn validate_owner(owner: &str) -> Result<(), AssetPathError> {
    let validated = validate_user_id(owner).map_err(|_| AssetPathError::InvalidOwner)?;
    if validated != owner || !is_safe_segment(owner) {
        return Err(AssetPathError::InvalidOwner);
    }
    Ok(())
}

/// `rel` must be a root-relative path of non-empty `.`/`..`-free segments
/// and, for a personal root, must start with the owner segment.
fn validate_rel(rel: &str, owner: Option<&str>) -> Result<(), AssetPathError> {
    if !rel.is_empty() {
        for segment in rel.split('/') {
            if segment.is_empty() || segment == "." || segment == ".." {
                return Err(AssetPathError::InvalidRel);
            }
        }
    }
    if let Some(owner) = owner
        && rel != owner
        && !rel.starts_with(&format!("{owner}/"))
    {
        return Err(AssetPathError::InvalidRel);
    }
    Ok(())
}

/// Join path components with `/`. Every component must be a UTF-8 `Normal`
/// segment; non-UTF-8 names are refused instead of being lossily aliased
/// into one key.
fn rel_string(rel: &Path) -> Result<String, AssetPathError> {
    let mut out = String::new();
    for component in rel.components() {
        let Component::Normal(segment) = component else {
            return Err(AssetPathError::InvalidRel);
        };
        let segment = segment.to_str().ok_or(AssetPathError::InvalidRel)?;
        if !out.is_empty() {
            out.push('/');
        }
        out.push_str(segment);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::files::canonicalize_if_exists;
    use std::os::unix::ffi::OsStrExt;

    /// Run `f` with fresh `IMAGE_HOME`/`USERS_HOME` roots in a tempdir,
    /// restoring the previous config afterwards.
    fn with_roots(f: impl FnOnce(&Path)) {
        let _guard = crate::tests::bootstrap::lock();
        let _ = &*crate::tests::bootstrap::TEST_ENV;
        let tmp = tempfile::tempdir().expect("tempdir");
        let (old_image, old_users) = {
            let config = crate::model::config::APP_CONFIG
                .get()
                .expect("cfg")
                .read()
                .expect("lock");
            (config.image_home.clone(), config.users_home.clone())
        };
        {
            let mut config = crate::model::config::APP_CONFIG
                .get()
                .expect("cfg")
                .write()
                .expect("lock");
            config.image_home = Some(tmp.path().join("images"));
            config.users_home = Some(tmp.path().join("users"));
        }
        std::fs::create_dir_all(tmp.path().join("images")).expect("images dir");
        std::fs::create_dir_all(tmp.path().join("users")).expect("users dir");
        f(tmp.path());
        {
            let mut config = crate::model::config::APP_CONFIG
                .get()
                .expect("cfg")
                .write()
                .expect("lock");
            config.image_home = old_image;
            config.users_home = old_users;
        }
    }

    fn write_file(path: &Path) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("mkdir");
        }
        std::fs::write(path, b"content").expect("write");
    }

    fn global(rel: &str) -> AssetLocation {
        AssetLocation {
            root: AssetRoot::Global,
            rel: rel.to_string(),
        }
    }

    fn personal(owner: &str, rel: &str) -> AssetLocation {
        AssetLocation {
            root: AssetRoot::Personal {
                owner: owner.to_string(),
            },
            rel: rel.to_string(),
        }
    }

    #[test]
    fn from_absolute_classifies_global_and_personal() {
        with_roots(|root| {
            let images = root.join("images");
            let users = root.join("users");

            let photo = images.join("Vacation").join("Café.jpg");
            write_file(&photo);
            let global_loc = AssetLocation::from_absolute(&photo).expect("global location");
            assert_eq!(global_loc.root, AssetRoot::Global);
            assert_eq!(global_loc.rel, "Vacation/Café.jpg");

            let alice_photo = users.join("alice").join("vacation").join("photo.jpg");
            write_file(&alice_photo);
            let personal_loc =
                AssetLocation::from_absolute(&alice_photo).expect("personal location");
            assert_eq!(
                personal_loc.root,
                AssetRoot::Personal {
                    owner: "alice".to_string()
                }
            );
            // Personal rel carries the owner segment: users_home-relative,
            // the same form get-albums serves today (e.g. alice/vacation).
            assert_eq!(personal_loc.rel, "alice/vacation/photo.jpg");

            // The image root itself is the global root with an empty rel.
            let root_loc = AssetLocation::from_absolute(&images).expect("image root");
            assert_eq!(root_loc, global(""));
            // The owner's own directory is its personal root.
            let alice_root =
                AssetLocation::from_absolute(&users.join("alice")).expect("alice root");
            assert_eq!(alice_root, personal("alice", "alice"));
        });
    }

    #[test]
    fn from_absolute_normalizes_segments() {
        with_roots(|root| {
            let images = root.join("images");
            std::fs::create_dir_all(images.join("beach")).expect("beach");
            std::fs::create_dir_all(images.join("vacation")).expect("vacation");
            std::fs::write(images.join("beach").join("img.jpg"), b"x").expect("file");

            let messy = images
                .join("vacation")
                .join("..")
                .join("beach")
                .join(".")
                .join("img.jpg");
            let loc = AssetLocation::from_absolute(&messy).expect("normalized");
            assert_eq!(loc.root, AssetRoot::Global);
            assert_eq!(loc.rel, "beach/img.jpg");

            // Trailing slash on a directory input yields no trailing separator.
            let dir = PathBuf::from(format!("{}/", images.join("beach").display()));
            let loc = AssetLocation::from_absolute(&dir).expect("dir");
            assert_eq!(loc.rel, "beach");
        });
    }

    #[test]
    fn from_absolute_refuses_outside_and_users_root() {
        with_roots(|root| {
            let users = root.join("users");
            let outside = root.join("outside.jpg");
            write_file(&outside);

            assert_eq!(
                AssetLocation::from_absolute(&outside),
                Err(AssetPathError::Outside)
            );
            assert_eq!(
                AssetLocation::from_absolute(&users),
                Err(AssetPathError::UsersRoot)
            );
        });
    }

    #[test]
    fn from_absolute_refuses_unvalidated_owner() {
        with_roots(|root| {
            let users = root.join("users");
            // Leading/trailing whitespace fails validate_user_id identity:
            // users_dir_for would resolve a different directory.
            let weird = users.join(" alice ");
            write_file(&weird.join("x.jpg"));
            assert_eq!(
                AssetLocation::from_absolute(&weird.join("x.jpg")),
                Err(AssetPathError::InvalidOwner)
            );
        });
    }

    #[test]
    fn from_absolute_refuses_non_utf8_names() {
        with_roots(|root| {
            let images = root.join("images");
            let photo = images.join(std::ffi::OsStr::from_bytes(b"caf\xe9.jpg"));
            write_file(&photo);
            // Refused rather than lossily aliased into a different key.
            assert_eq!(
                AssetLocation::from_absolute(&photo),
                Err(AssetPathError::InvalidRel)
            );
        });
    }

    #[test]
    fn from_absolute_refuses_symlink_escape() {
        with_roots(|root| {
            let images = root.join("images");
            let users = root.join("users");
            let outside = root.join("outside");
            std::fs::create_dir_all(&outside).expect("outside");
            std::fs::write(outside.join("secret.jpg"), b"x").expect("secret");

            let link = images.join("link");
            if std::os::unix::fs::symlink(&outside, &link).is_err() {
                return; // environment without symlink support
            }
            assert_eq!(
                AssetLocation::from_absolute(&link.join("secret.jpg")),
                Err(AssetPathError::Outside)
            );

            let alice = users.join("alice");
            std::fs::create_dir_all(&alice).expect("alice");
            if std::os::unix::fs::symlink(&outside, alice.join("link")).is_err() {
                return;
            }
            assert_eq!(
                AssetLocation::from_absolute(&alice.join("link").join("secret.jpg")),
                Err(AssetPathError::Outside)
            );
        });
    }

    #[test]
    fn resolve_roundtrips_from_absolute() {
        with_roots(|root| {
            let images = root.join("images");
            let users = root.join("users");

            let global = images.join("Vacation").join("Café.jpg");
            write_file(&global);
            let personal = users.join("alice").join("vacation").join("photo.jpg");
            write_file(&personal);
            for path in [&global, &personal] {
                let loc = AssetLocation::from_absolute(path).expect("location");
                assert_eq!(
                    loc.resolve().expect("resolve"),
                    canonicalize_if_exists(path)
                );
            }

            // A not-yet-existing target still resolves under its root.
            let fresh = AssetLocation::from_absolute(&images.join("new").join("x.jpg"))
                .expect("fresh location");
            assert_eq!(fresh.rel, "new/x.jpg");
            assert_eq!(
                fresh.resolve().expect("fresh resolve"),
                canonicalize_if_exists(&images.join("new/x.jpg"))
            );
        });
    }

    #[test]
    fn resolve_refuses_invalid_rel_and_unconfigured_roots() {
        with_roots(|_| {
            assert_eq!(
                global("../x.jpg").resolve(),
                Err(AssetPathError::InvalidRel)
            );
            assert_eq!(
                global("/etc/passwd").resolve(),
                Err(AssetPathError::InvalidRel)
            );
            assert_eq!(
                personal("alice", "vacation/photo.jpg").resolve(),
                Err(AssetPathError::InvalidRel)
            );
            assert_eq!(
                personal(" alice ", " alice /x.jpg").resolve(),
                Err(AssetPathError::InvalidOwner)
            );

            {
                let mut config = crate::model::config::APP_CONFIG
                    .get()
                    .expect("cfg")
                    .write()
                    .expect("lock");
                config.image_home = None;
                config.users_home = None;
            }
            assert_eq!(
                global("x.jpg").resolve(),
                Err(AssetPathError::RootNotConfigured("IMAGE_HOME"))
            );
            assert_eq!(
                personal("alice", "alice/x.jpg").resolve(),
                Err(AssetPathError::RootNotConfigured("USERS_HOME"))
            );
        });
    }

    #[test]
    fn resolve_refuses_symlink_escape() {
        with_roots(|root| {
            let images = root.join("images");
            let outside = root.join("outside");
            std::fs::create_dir_all(&outside).expect("outside");
            std::fs::write(outside.join("secret.jpg"), b"x").expect("secret");
            if std::os::unix::fs::symlink(&outside, images.join("link")).is_err() {
                return; // environment without symlink support
            }
            // Lexically inside image_home, canonically outside: refuse.
            assert_eq!(
                global("link/secret.jpg").resolve(),
                Err(AssetPathError::Escape)
            );
        });
    }

    #[test]
    fn encode_decode_roundtrips_keys() {
        let cases = [
            global(""),
            global("beach/photo.jpg"),
            // ':' inside a rel is safe because the length prefix bounds the field.
            global("Vacation/2024/Café photo: raw.jpg"),
            // Rel with a byte length above 999: the width-3 length field grows.
            global(&format!("deep/{}/x.jpg", "segment-".repeat(140))),
            personal("alice", "alice/vacation/photo.jpg"),
            personal("alice", "alice"),
            personal("bob-2", "bob-2"),
        ];
        for location in cases {
            let key = location.encode_key().expect("encode");
            let decoded = AssetLocation::decode_key(&key).expect("decode");
            assert_eq!(decoded, location, "roundtrip for {key:?}");
            // Canonical encoding: decoding and re-encoding is byte-identical.
            assert_eq!(decoded.encode_key().expect("re-encode"), key);
        }
    }

    #[test]
    fn decode_rejects_malformed_keys() {
        let malformed = [
            ("", AssetPathError::MalformedKey),
            ("G", AssetPathError::MalformedKey),
            ("X:003:abc", AssetPathError::MalformedKey),
            ("G:abc:abc", AssetPathError::MalformedKey),
            // Non-canonical zero-padding: "5" instead of "005".
            ("G:5:abc", AssetPathError::MalformedKey),
            // Declared length exceeds the payload.
            ("G:010:abc", AssetPathError::MalformedKey),
            // Trailing garbage after the field.
            ("G:003:abcd", AssetPathError::MalformedKey),
            // Missing rel field.
            ("P:005:alice", AssetPathError::MalformedKey),
            // Rel does not start with the owner segment.
            ("P:005:alice:005:bob/!", AssetPathError::InvalidRel),
            ("P:003:ali:014:alice/vacation", AssetPathError::InvalidRel),
            // Owner is not a validated user id.
            ("P:002:..:004:../x", AssetPathError::InvalidOwner),
            // rel escape survives field parsing but not validation.
            ("G:008:../x.jpg", AssetPathError::InvalidRel),
        ];
        for (key, expected) in malformed {
            assert_eq!(
                AssetLocation::decode_key(key),
                Err(expected),
                "decoding {key:?}"
            );
        }
    }

    #[test]
    fn keys_are_unique_per_root() {
        let g = global("alice/vacation");
        let p = personal("alice", "alice/vacation");
        let g_key = g.encode_key().expect("encode global");
        let p_key = p.encode_key().expect("encode personal");
        assert_ne!(g_key, p_key);

        // The root tag survives the roundtrip — same rel, different root.
        assert_eq!(
            AssetLocation::decode_key(&g_key).expect("decode").root,
            AssetRoot::Global
        );
        assert_eq!(
            AssetLocation::decode_key(&p_key).expect("decode").root,
            AssetRoot::Personal {
                owner: "alice".to_string()
            }
        );
    }

    #[test]
    fn encode_refuses_invalid_locations() {
        assert_eq!(
            global("a/../b").encode_key(),
            Err(AssetPathError::InvalidRel)
        );
        assert_eq!(
            personal("alice", "vacation/photo.jpg").encode_key(),
            Err(AssetPathError::InvalidRel)
        );
        assert_eq!(
            personal(" alice ", " alice /x.jpg").encode_key(),
            Err(AssetPathError::InvalidOwner)
        );
    }

    #[test]
    fn case_and_unicode_preserved_verbatim() {
        with_roots(|root| {
            let images = root.join("images");
            let photo = images.join("Ünïcode").join("MiXeD_CaSe.JPG");
            write_file(&photo);

            let loc = AssetLocation::from_absolute(&photo).expect("location");
            assert_eq!(loc.rel, "Ünïcode/MiXeD_CaSe.JPG");

            let key = loc.encode_key().expect("encode");
            assert_eq!(AssetLocation::decode_key(&key).expect("decode"), loc);
            assert_eq!(
                loc.resolve().expect("resolve"),
                canonicalize_if_exists(&photo)
            );
        });
    }
}
