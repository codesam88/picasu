use crate::error::{AppError, ErrorKind};
use directories::ProjectDirs;
use log::{error, info};
use std::path::PathBuf;
use std::path::{Component, Path};
use std::sync::OnceLock;

pub static DATA_PATH: OnceLock<PathBuf> = OnceLock::new();
pub static CONFIG_DIR: OnceLock<PathBuf> = OnceLock::new();
/// Explicit `--config <file>` override. Set once at startup, before the first
/// config access; later calls are ignored.
pub static CONFIG_FILE: OnceLock<PathBuf> = OnceLock::new();

const CONFIG_FILE_NAME: &str = "config.toml";

/// Override the config file path (`--config <file>`). Must run before the
/// first call to [`get_config_path`]; a later call is ignored.
pub fn set_config_file(path: PathBuf) {
    let _ = CONFIG_FILE.set(path);
}

/// Where a root directory comes from, before it is created.
enum RootSource {
    /// The environment override.
    Env(PathBuf),
    /// The legacy single-folder layout: the working directory.
    LegacyCwd,
    /// The OS-standard directory.
    OsStandard(PathBuf),
    /// No OS-standard directory could be determined.
    Undetermined,
}

/// Resolve the source of a root directory. Shared by [`resolve_root`] (which
/// creates the directory) and [`resolve_root_path`] (which does not), so the
/// precedence cannot drift between them.
fn resolve_root_source(env_var: &str, os_dir: impl FnOnce(&ProjectDirs) -> PathBuf) -> RootSource {
    if let Some(p) = crate::env_override::lookup(env_var) {
        return RootSource::Env(PathBuf::from(p));
    }

    // Legacy back-compat: every pre-existing install has `config.toml`
    // sitting next to its `db`/`object`/`upload` folders in the working
    // directory. Detecting that file is a more precise signal than the old
    // "does ./db or ./object exist" sniff, and covers both roots with one
    // check.
    if Path::new(CONFIG_FILE_NAME).exists() {
        return RootSource::LegacyCwd;
    }

    if let Some(proj_dirs) = ProjectDirs::from("com", "picasu", "picasu") {
        return RootSource::OsStandard(os_dir(&proj_dirs));
    }

    RootSource::Undetermined
}

/// Resolves a root directory without touching the filesystem: environment
/// override > legacy single-folder layout > OS-standard directory >
/// working directory. Nothing is created and nothing is logged.
pub fn resolve_root_path(env_var: &str, os_dir: impl FnOnce(&ProjectDirs) -> PathBuf) -> PathBuf {
    match resolve_root_source(env_var, os_dir) {
        RootSource::Env(dir) | RootSource::OsStandard(dir) => dir,
        RootSource::LegacyCwd | RootSource::Undetermined => PathBuf::from("."),
    }
}

/// Resolves a root directory using a fixed precedence:
/// 1. `env_var`, if set — explicit override (e.g. `PICASU_DATA_HOME`).
/// 2. The legacy single-folder layout: if `./config.toml` already exists in
///    the working directory, pre-dates the split between config/data
///    locations below and must keep working unchanged.
/// 3. The OS-standard directory for `kind` (XDG on Linux, equivalent
///    conventions on Windows/macOS via the `directories` crate — which
///    itself honors `$XDG_CONFIG_HOME`/`$XDG_DATA_HOME` if set).
/// 4. The working directory, as a last resort if the OS directory can't be
///    determined at all.
pub fn resolve_root(
    env_var: &str,
    kind: &str,
    os_dir: impl FnOnce(&ProjectDirs) -> PathBuf,
) -> PathBuf {
    match resolve_root_source(env_var, os_dir) {
        RootSource::Env(dir) => {
            if let Err(e) = std::fs::create_dir_all(&dir) {
                error!(
                    "Failed to create {env_var} directory {}: {e}",
                    dir.display()
                );
            }
            info!(
                "{env_var} override detected. Using {kind} directory: {}",
                dir.display()
            );
            dir
        }
        RootSource::LegacyCwd => {
            info!("Legacy single-folder layout detected — using cwd for {kind}");
            PathBuf::from(".")
        }
        RootSource::OsStandard(dir) => {
            if !dir.exists()
                && let Err(e) = std::fs::create_dir_all(&dir)
            {
                error!("Failed to create {kind} directory {}: {e}", dir.display());
                return PathBuf::from(".");
            }
            info!("Using OS-standard {kind} directory: {}", dir.display());
            dir
        }
        RootSource::Undetermined => {
            info!("Could not determine system {kind} directory. Defaulting to cwd.");
            PathBuf::from(".")
        }
    }
}

/// Returns the path to `config.toml`. See [`get_config_dir`] for how the
/// containing directory is resolved; a `--config` override wins over it.
pub fn get_config_path() -> PathBuf {
    CONFIG_FILE
        .get()
        .cloned()
        .unwrap_or_else(|| get_config_dir().join(CONFIG_FILE_NAME))
}

/// Directory holding `config.toml`. Override with `PICASU_CONFIG_HOME`;
/// otherwise resolved independently of [`get_data_path`] (see [`resolve_root`]).
pub fn get_config_dir() -> &'static PathBuf {
    CONFIG_DIR.get_or_init(|| {
        resolve_root("PICASU_CONFIG_HOME", "config", |p| {
            p.config_dir().to_path_buf()
        })
    })
}

/// Path of `config.toml`, resolved like [`get_config_path`] but without
/// creating directories: the offline CLI reads the file and must leave no
/// trace behind. A `--config` override wins.
pub fn config_path_readonly() -> PathBuf {
    CONFIG_FILE.get().cloned().unwrap_or_else(|| {
        resolve_root_path("PICASU_CONFIG_HOME", |p| p.config_dir().to_path_buf())
            .join(CONFIG_FILE_NAME)
    })
}

/// Directory holding `db/` and the `object/` derivative cache (`thumb/`,
/// `preview/`, `compressed/`). Override with `PICASU_DATA_HOME`.
/// Originals are never duplicated here; `IMAGE_HOME` is the single copy
/// (see `TODO.md` "Storage architecture fix"). This is still real,
/// back-up-worthy data — `db/index_v5.redb` is the only store of record for
/// tags/album-assignments/flags. (A handful of files under `db/` —
/// `cache_db.redb`, `temp_db.redb`, `expire_db.redb` — *are* safely
/// disposable; splitting those into a dedicated `PICASU_STATE_HOME` is a
/// possible follow-up, not yet done.)
pub fn get_data_path() -> &'static PathBuf {
    DATA_PATH
        .get_or_init(|| resolve_root("PICASU_DATA_HOME", "data", |p| p.data_dir().to_path_buf()))
}

/// Get the image path from the current config.
pub fn get_resolved_image_home() -> Option<std::path::PathBuf> {
    crate::model::config::with_config(|c| c.image_home.clone())
}

/// Resolved personal-users root, or `None` when the feature is disabled
/// (`users_home` unset/empty).
// Not yet called by request handlers; S1 wires indexing/watcher.
#[allow(dead_code)]
pub fn get_resolved_users_home() -> Option<std::path::PathBuf> {
    crate::model::config::with_config(|c| c.users_home.clone())
}

/// Classification of a canonical path relative to the configured roots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathClassification {
    Public,
    Personal { owner: String },
    UsersRoot,
    Outside,
}

fn clean_path(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in p.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

pub(crate) fn canonicalize_if_exists(p: &Path) -> PathBuf {
    if let Ok(c) = std::fs::canonicalize(p) {
        return c;
    }
    // Canonicalize the longest existing prefix so symlinked roots resolve
    // even when the final component (file/dir) does not yet exist.
    let mut prefix = p.to_path_buf();
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    while !prefix.as_os_str().is_empty() && !prefix.exists() {
        if let Some(name) = prefix.file_name() {
            tail.push(name.to_os_string());
            prefix = prefix.parent().map_or_default(Path::to_path_buf);
        } else {
            break;
        }
    }
    let mut out = std::fs::canonicalize(&prefix).unwrap_or_else(|_| clean_path(&prefix));
    for comp in tail.into_iter().rev() {
        out.push(comp);
    }
    if out.as_os_str().is_empty() {
        clean_path(p)
    } else {
        out
    }
}

pub(crate) fn is_safe_segment(s: &str) -> bool {
    use unicode_normalization::UnicodeNormalization;
    if s.is_empty() || s == "." || s == ".." {
        return false;
    }
    let normalized: String = s.nfkc().collect();
    if normalized.contains('/') || normalized.contains('\\') {
        return false;
    }
    if normalized == "." || normalized == ".." {
        return false;
    }
    let p = Path::new(s);
    let mut comps = p.components();
    match (comps.next(), comps.next()) {
        (Some(Component::Normal(_)), None) => {}
        _ => return false,
    }
    if s.chars().any(char::is_control) {
        return false;
    }
    // Reject known separator homoglyphs that NFKC may not collapse.
    for c in s.chars() {
        match c {
            '/' | '\\' | '／' | '＼' | '∕' | '⁄' | '﹨' => return false,
            _ => {}
        }
    }
    true
}

/// Why [`users_dir_for`] could not resolve a directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsersDirError {
    /// Personal areas are disabled (`users_home` unset/empty).
    Disabled,
    /// The user id is not a single safe path segment.
    InvalidUser,
}

/// Resolve the on-disk directory owned by `user_id`.
// Not yet called by request handlers; S1 wires indexing/watcher.
#[allow(dead_code)]
pub fn users_dir_for(user_id: &str) -> Result<PathBuf, UsersDirError> {
    let root = get_resolved_users_home().ok_or(UsersDirError::Disabled)?;
    let canonical =
        crate::auth::users::validate_user_id(user_id).map_err(|_| UsersDirError::InvalidUser)?;
    if !is_safe_segment(&canonical) {
        return Err(UsersDirError::InvalidUser);
    }
    Ok(root.join(canonical))
}

/// Classify a canonical path as public, personal (with owner), the users
/// root itself, or outside both roots.
// Not yet called by request handlers; S1 wires indexing/watcher.
#[allow(dead_code)]
pub fn classify_path(canonical: &Path) -> PathClassification {
    let canonical = canonicalize_if_exists(canonical);

    if let Some(users_root) = get_resolved_users_home() {
        let users_root = canonicalize_if_exists(&users_root);
        if canonical == users_root {
            return PathClassification::UsersRoot;
        }
        if let Ok(rel) = canonical.strip_prefix(&users_root) {
            let mut comps = rel.components();
            if let Some(Component::Normal(seg)) = comps.next() {
                return PathClassification::Personal {
                    owner: seg.to_string_lossy().to_string(),
                };
            }
            return PathClassification::UsersRoot;
        }
    }

    if let Some(image_root) = get_resolved_image_home() {
        let image_root = canonicalize_if_exists(&image_root);
        if canonical == image_root || canonical.starts_with(&image_root) {
            return PathClassification::Public;
        }
    }

    PathClassification::Outside
}

/// Whether `caller` may see the data at `path`: public paths are always
/// visible, personal paths to their owner or to a recipient holding a live root
/// or album user share, and the users root itself is never visible. Paths outside
/// both roots are treated as public (legacy). Read-only: this does not widen
/// [`write_gate`].
pub fn visible_to(caller: &str, path: &Path) -> bool {
    match classify_path(path) {
        PathClassification::Public | PathClassification::Outside => true,
        PathClassification::UsersRoot => false,
        // Own paths need no user share lookup: keep the old short-circuit so a
        // user-share store failure cannot lock the owner out of their own tree.
        PathClassification::Personal { owner } if owner == caller => true,
        PathClassification::Personal { .. } => {
            let Ok(user_shares) =
                crate::storage::user_shares::list_user_shares_for_recipient(caller)
            else {
                return false;
            };
            visible_to_with_user_shares(caller, path, &user_shares)
        }
    }
}

/// Whether `caller` may manage (create, edit, delete, reveal) shares on the
/// album at `path`. Personal paths are owner-only: a live user share confers
/// read access, never share management (AUTH-19), so a recipient on a foreign
/// personal album is refused exactly like an invisible one. Public, outside
/// and users-root paths keep the [`visible_to`] rule.
pub fn share_mintable_to(caller: &str, path: &Path) -> bool {
    match classify_path(path) {
        PathClassification::Personal { owner } => owner == caller,
        _ => visible_to(caller, path),
    }
}

/// Batch form of [`visible_to`] for read paths that classify many rows in one
/// request: pass a recipient user share list fetched once for the whole request.
/// Public/outside paths and the users root need no user share list at all.
pub fn visible_to_with_user_shares(
    caller: &str,
    path: &Path,
    user_shares: &[crate::model::user_share::UserShare],
) -> bool {
    match classify_path(path) {
        PathClassification::Public | PathClassification::Outside => true,
        PathClassification::UsersRoot => false,
        PathClassification::Personal { owner } => {
            owner == caller
                || crate::storage::user_shares::can_read_personal_path_with_user_shares(
                    caller,
                    &owner,
                    path,
                    user_shares,
                )
        }
    }
}

/// Ensure the personal home directory and its dir-album record exist for
/// `id`. No-op when personal areas are disabled. Pre-existing users created
/// before `users_home` was enabled are covered by the admin Scan Now pass
/// (which indexes empty directories too).
pub fn ensure_personal_home(id: &str) -> Result<(), crate::error::AppError> {
    if get_resolved_users_home().is_none() {
        return Ok(());
    }
    let dir = users_dir_for(id).map_err(|_| {
        crate::error::AppError::new(crate::error::ErrorKind::InvalidInput, "invalid user id")
    })?;
    std::fs::create_dir_all(&dir)
        .map_err(|e| crate::error::AppError::new(crate::error::ErrorKind::IO, e.to_string()))?;
    crate::process::dir_album::get_or_create_dir_album(dir).map_err(|e| {
        crate::error::AppError::new(crate::error::ErrorKind::Internal, e.to_string())
    })?;
    Ok(())
}

/// Why a write through the central gate was refused. The variants are
/// informational; handlers map them to their own `ErrorKind` (typically
/// `PermissionDenied`, HTTP 403).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteDenial {
    /// The path is (or resolves to) the `users_home` root itself, which is
    /// never addressable.
    UsersRoot,
    /// A personal path whose owner is not `caller`.
    NotOwner,
    /// A move pairing two personal trees with different owners.
    CrossOwner,
}

/// Central write gate for S3. `source` and `dest` are optional: pass
/// `Some(path)` for whichever side an operation touches (a delete touches
/// only the source; a create/upload touches only the destination; a move
/// touches both). Returns `Ok(())` when every supplied path is writable by
/// `caller`, and `Err(reason)` otherwise. Refuses the `users_home` root in
/// either role, personal paths owned by someone else, and cross-owner moves.
pub fn write_gate(
    caller: &str,
    source: Option<&Path>,
    dest: Option<&Path>,
) -> Result<(), WriteDenial> {
    // Cross-owner pairing is reported distinctly when both sides are personal
    // trees with different owners.
    if let (Some(s), Some(d)) = (source, dest)
        && let (
            PathClassification::Personal { owner: so },
            PathClassification::Personal { owner: do_ },
        ) = (classify_path(s), classify_path(d))
        && so != do_
    {
        return Err(WriteDenial::CrossOwner);
    }
    for path in [source, dest].into_iter().flatten() {
        match classify_path(path) {
            PathClassification::UsersRoot => return Err(WriteDenial::UsersRoot),
            PathClassification::Personal { owner } if owner != caller => {
                return Err(WriteDenial::NotOwner);
            }
            _ => {}
        }
    }
    Ok(())
}

/// Validate that the two roots do not equal or nest in either direction.
pub fn validate_path_roots<I, U>(image_home: Option<I>, users_home: Option<U>) -> anyhow::Result<()>
where
    I: AsRef<Path>,
    U: AsRef<Path>,
{
    if let (Some(img), Some(usr)) = (image_home, users_home) {
        let img = canonicalize_if_exists(img.as_ref());
        let usr = canonicalize_if_exists(usr.as_ref());
        if img == usr || img.starts_with(&usr) || usr.starts_with(&img) {
            return Err(anyhow::anyhow!(
                "users_home must not equal or be nested inside/outside image_home"
            ));
        }
    }
    Ok(())
}

/// Parsed upload-folder target: which root it lives under and the relative
/// path beneath that root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadFolderTarget {
    Global { rel: String },
    Personal { segment: String, rel: String },
}

/// Parse the stored `uploadFolder` string into its root + relative path.
/// Tagged forms: `global/<rel>` and `personal/<segment>/<rel>` (with the
/// bare `global`/`personal/<segment>` forms meaning the root itself). Any
/// other value is treated as a legacy path relative to `IMAGE_HOME`.
pub fn parse_upload_folder(s: &str) -> UploadFolderTarget {
    if let Some(rest) = s.strip_prefix("global/") {
        UploadFolderTarget::Global {
            rel: rest.to_string(),
        }
    } else if s == "global" {
        UploadFolderTarget::Global { rel: String::new() }
    } else if let Some(rest) = s.strip_prefix("personal/") {
        let mut parts = rest.splitn(2, '/');
        let segment = parts.next().unwrap_or("").to_string();
        let rel = parts.next().unwrap_or("").to_string();
        UploadFolderTarget::Personal { segment, rel }
    } else {
        UploadFolderTarget::Global { rel: s.to_string() }
    }
}

/// Validate a stored `uploadFolder` value for the given caller: tagged shape,
/// relative path free of `..`, a valid and caller-visible root segment.
pub fn validate_upload_folder(s: &str, caller: &str) -> Result<(), AppError> {
    let target = parse_upload_folder(s);
    let (root_dir, rel) = match &target {
        UploadFolderTarget::Global { rel } => (
            get_resolved_image_home()
                .ok_or_else(|| AppError::new(ErrorKind::InvalidInput, "No imagePath configured"))?,
            rel.as_str(),
        ),
        UploadFolderTarget::Personal { segment, rel } => {
            let dir = users_dir_for(segment)
                .map_err(|_| AppError::new(ErrorKind::InvalidInput, "Invalid personal segment"))?;
            (dir, rel.as_str())
        }
    };

    if !visible_to(caller, &root_dir) {
        return Err(AppError::new(
            ErrorKind::PermissionDenied,
            "Upload folder root not visible to caller",
        ));
    }

    validate_upload_rel(rel)?;

    Ok(())
}

/// Validate the relative portion of a stored `uploadFolder` value: it must be
/// a relative path free of `..` (and other non-normal) components. Shared by
/// [`validate_upload_folder`] and [`resolve_upload_folder`] so the invariant is
/// enforced at resolution time too, not only at write time.
fn validate_upload_rel(rel: &str) -> Result<(), AppError> {
    let rel_path = Path::new(rel);
    if rel_path.is_absolute() {
        return Err(AppError::new(
            ErrorKind::InvalidInput,
            "upload_folder must be a relative path",
        ));
    }
    for comp in rel_path.components() {
        match comp {
            Component::Normal(_) | Component::CurDir => {}
            Component::ParentDir => {
                return Err(AppError::new(
                    ErrorKind::InvalidInput,
                    "upload_folder must not contain '..' components",
                ));
            }
            _ => {
                return Err(AppError::new(
                    ErrorKind::InvalidInput,
                    "upload_folder contains an invalid component",
                ));
            }
        }
    }
    Ok(())
}

/// Resolve the stored `uploadFolder` value against the current homes.
pub fn resolve_upload_folder(s: &str) -> Result<PathBuf, AppError> {
    let target = parse_upload_folder(s);
    match target {
        UploadFolderTarget::Global { rel } => {
            let root = get_resolved_image_home()
                .ok_or_else(|| AppError::new(ErrorKind::InvalidInput, "No imagePath configured"))?;
            validate_upload_rel(&rel)?;
            // Containment check against the resolved root: even after component
            // validation, refuse to escape the root.
            let joined = if rel.is_empty() {
                root.clone()
            } else {
                root.join(&rel)
            };
            if !joined.starts_with(&root) {
                return Err(AppError::new(
                    ErrorKind::InvalidInput,
                    "upload_folder must stay within its root",
                ));
            }
            Ok(joined)
        }
        UploadFolderTarget::Personal { segment, rel } => {
            let root = users_dir_for(&segment)
                .map_err(|_| AppError::new(ErrorKind::InvalidInput, "Invalid personal segment"))?;
            validate_upload_rel(&rel)?;
            let joined = if rel.is_empty() {
                root.clone()
            } else {
                root.join(&rel)
            };
            if !joined.starts_with(&root) {
                return Err(AppError::new(
                    ErrorKind::InvalidInput,
                    "upload_folder must stay within its root",
                ));
            }
            Ok(joined)
        }
    }
}

/// Render an on-disk directory as a tagged, root-relative upload-folder
/// string (`global/<rel>` / `personal/<segment>/<rel>`), or `None` when it
/// does not live under a configured root. Used so no host absolute path
/// crosses the API in upload responses.
pub fn tagged_upload_path(path: &Path) -> Option<String> {
    let path = canonicalize_if_exists(path);

    if let Some(root) = get_resolved_image_home() {
        let root = canonicalize_if_exists(&root);
        if let Ok(rel) = path.strip_prefix(&root) {
            let rel = rel.to_string_lossy().replace('\\', "/");
            if rel.is_empty() {
                return Some("global/".to_string());
            }
            return Some(format!("global/{rel}"));
        }
    }

    if let Some(root) = get_resolved_users_home() {
        let root = canonicalize_if_exists(&root);
        if let Ok(rel) = path.strip_prefix(&root) {
            let rel = rel.to_string_lossy().replace('\\', "/");
            let mut parts = rel.splitn(2, '/');
            let segment = parts.next().unwrap_or("");
            if segment.is_empty() {
                return None;
            }
            let rest = parts.next().unwrap_or("");
            if rest.is_empty() {
                return Some(format!("personal/{segment}/"));
            }
            return Some(format!("personal/{segment}/{rest}"));
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::model::config::AppConfig;
    use std::path::PathBuf;

    #[test]
    fn validate_path_roots_rejects_equal_and_nested() {
        let img = PathBuf::from("/tmp/img");
        let usr = PathBuf::from("/tmp/img");
        assert!(validate_path_roots(Some(&img), Some(&usr)).is_err());

        let usr = PathBuf::from("/tmp/img/sub");
        assert!(validate_path_roots(Some(&img), Some(&usr)).is_err());

        let img = PathBuf::from("/tmp/img/sub");
        let usr = PathBuf::from("/tmp/img");
        assert!(validate_path_roots(Some(&img), Some(&usr)).is_err());

        let img = PathBuf::from("/tmp/img");
        let usr = PathBuf::from("/tmp/users");
        assert!(validate_path_roots(Some(&img), Some(&usr)).is_ok());

        assert!(validate_path_roots(None::<PathBuf>, Some(PathBuf::from("/tmp/users"))).is_ok());
    }

    #[test]
    fn validate_path_roots_rejects_symlinked_nested_root() {
        let tmp = std::env::temp_dir().join("picasu-s0-symlink-validate");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).expect("tmp");
        let image = tmp.join("image");
        let users = tmp.join("users");
        std::fs::create_dir_all(&image).expect("image");
        std::fs::create_dir_all(&users).expect("users");
        let link = tmp.join("link-to-image");
        let _ = std::fs::remove_file(&link);
        if std::os::unix::fs::symlink(&image, &link).is_err() {
            let _ = std::fs::remove_dir_all(&tmp);
            return;
        }
        // users_home symlinked into image_home must be rejected
        assert!(validate_path_roots(Some(&image), Some(&link)).is_err());
        let _ = std::fs::remove_file(&link);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn appconfig_validate_users_home() {
        let cfg = AppConfig {
            image_home: Some(PathBuf::from("/tmp/img")),
            users_home: Some(PathBuf::from("/tmp/img")),
            ..AppConfig::default()
        };
        assert!(cfg.validate_users_home().is_err());

        let cfg = AppConfig {
            image_home: Some(PathBuf::from("/tmp/img")),
            users_home: Some(PathBuf::from("/tmp/users")),
            ..AppConfig::default()
        };
        assert!(cfg.validate_users_home().is_ok());
    }

    #[test]
    fn users_dir_for_disabled_and_invalid() {
        let _g = crate::tests::bootstrap::lock();
        let _ = &*crate::tests::bootstrap::TEST_ENV;
        {
            let mut c = crate::model::config::APP_CONFIG
                .get()
                .expect("cfg")
                .write()
                .expect("lock");
            c.users_home = None;
        }
        assert_eq!(users_dir_for("alice"), Err(UsersDirError::Disabled));

        let root = tempfile::tempdir().expect("tmp");
        let users = root.path().join("users");
        std::fs::create_dir_all(&users).expect("users");
        {
            let mut c = crate::model::config::APP_CONFIG
                .get()
                .expect("cfg")
                .write()
                .expect("lock");
            c.image_home = Some(root.path().join("images"));
            c.users_home = Some(users.clone());
        }
        assert_eq!(users_dir_for(""), Err(UsersDirError::InvalidUser));
        assert_eq!(users_dir_for("a/b"), Err(UsersDirError::InvalidUser));
        assert_eq!(users_dir_for("alice").expect("ok"), users.join("alice"));

        {
            let mut c = crate::model::config::APP_CONFIG
                .get()
                .expect("cfg")
                .write()
                .expect("lock");
            c.users_home = None;
        }
    }

    #[test]
    fn classify_path_cases() {
        let _g = crate::tests::bootstrap::lock();
        let _ = &*crate::tests::bootstrap::TEST_ENV;
        let root = tempfile::tempdir().expect("tmp");
        let images = root.path().join("images");
        let users = root.path().join("users");
        std::fs::create_dir_all(&images).expect("images");
        std::fs::create_dir_all(&users).expect("users");
        {
            let mut c = crate::model::config::APP_CONFIG
                .get()
                .expect("cfg")
                .write()
                .expect("lock");
            c.image_home = Some(images.clone());
            c.users_home = Some(users.clone());
        }

        assert_eq!(
            classify_path(&images.join("a.jpg")),
            PathClassification::Public
        );
        assert_eq!(
            classify_path(&users.join("alice").join("x.jpg")),
            PathClassification::Personal {
                owner: "alice".to_string()
            }
        );
        assert_eq!(classify_path(&users), PathClassification::UsersRoot);
        assert_eq!(
            classify_path(&root.path().join("other").join("z.jpg")),
            PathClassification::Outside
        );

        // classify through a symlinked users_home still yields Personal
        let link = root.path().join("users-link");
        let _ = std::fs::remove_file(&link);
        if std::os::unix::fs::symlink(&users, &link).is_ok() {
            // point config at the symlinked root temporarily
            {
                let mut c = crate::model::config::APP_CONFIG
                    .get()
                    .expect("cfg")
                    .write()
                    .expect("lock");
                c.users_home = Some(link.clone());
            }
            assert_eq!(
                classify_path(&link.join("alice").join("x.jpg")),
                PathClassification::Personal {
                    owner: "alice".to_string()
                }
            );
            {
                let mut c = crate::model::config::APP_CONFIG
                    .get()
                    .expect("cfg")
                    .write()
                    .expect("lock");
                c.users_home = Some(users.clone());
            }
            let _ = std::fs::remove_file(&link);
        }

        {
            let mut c = crate::model::config::APP_CONFIG
                .get()
                .expect("cfg")
                .write()
                .expect("lock");
            c.users_home = None;
        }
    }

    #[test]
    fn write_gate_refuses_users_root_and_other_personal() {
        let _g = crate::tests::bootstrap::lock();
        let _ = &*crate::tests::bootstrap::TEST_ENV;
        let root = tempfile::tempdir().expect("tmp");
        let images = root.path().join("images");
        let users = root.path().join("users");
        std::fs::create_dir_all(&images).expect("images");
        std::fs::create_dir_all(&users).expect("users");
        {
            let mut c = crate::model::config::APP_CONFIG
                .get()
                .expect("cfg")
                .write()
                .expect("lock");
            c.image_home = Some(images.clone());
            c.users_home = Some(users.clone());
        }

        let alice_file = users.join("alice").join("a.jpg");
        let bob_file = users.join("bob").join("b.jpg");
        let public_file = images.join("p.jpg");

        // users_root refused
        assert!(write_gate("alice", None, Some(&users)).is_err());
        // other's personal refused
        assert!(write_gate("alice", Some(&bob_file), None).is_err());
        // cross-owner pair refused
        assert!(write_gate("alice", Some(&alice_file), Some(&bob_file)).is_err());
        // own personal + public allowed
        assert!(write_gate("alice", Some(&alice_file), Some(&public_file)).is_ok());
        // public allowed
        assert!(write_gate("alice", None, Some(&public_file)).is_ok());

        {
            let mut c = crate::model::config::APP_CONFIG
                .get()
                .expect("cfg")
                .write()
                .expect("lock");
            c.users_home = None;
        }
    }

    /// Shared setup for user-share-aware `visible_to` checks: fresh roots, three
    /// users, and a personal root user share from alice to bob.
    fn setup_user_share() -> PathBuf {
        let _client = crate::tests::bootstrap::setup_image_home();
        let users_home = crate::tests::share_ownership::enable_users_home();
        for user in ["alice", "bob", "carol"] {
            crate::tests::bootstrap::seed(user, false, None);
        }
        let user_share = crate::model::user_share::UserShare {
            sharer: "alice".to_string(),
            recipient: "bob".to_string(),
            subject: crate::model::user_share::UserShareSubject::Root,
            permission: crate::model::user_share::UserSharePermission::Read,
        };
        crate::storage::user_shares::create_user_share(&user_share).expect("root user share");
        users_home
    }

    fn disable_users_home() {
        let mut c = crate::model::config::APP_CONFIG
            .get()
            .expect("cfg")
            .write()
            .expect("lock");
        c.users_home = None;
    }

    #[test]
    fn visible_to_root_user_share_covers_personal_tree_only() {
        let _g = crate::tests::bootstrap::lock();
        let users_home = setup_user_share();
        let alice_dir = users_home.join("alice");
        let alice_file = alice_dir.join("photo.jpg");
        let public_file = get_resolved_image_home()
            .expect("image home")
            .join("public.jpg");

        assert!(
            visible_to("bob", &alice_file),
            "root user share must cover files"
        );
        assert!(
            visible_to("bob", &alice_dir),
            "root user share covers its root"
        );
        assert!(
            !visible_to("bob", &users_home),
            "users root is never visible, even to a recipient"
        );
        assert!(
            !visible_to("carol", &alice_file),
            "non-recipient stays denied"
        );
        assert!(visible_to("bob", &public_file), "public unchanged");
        assert!(
            visible_to("bob", Path::new("/nowhere/outside.jpg")),
            "outside unchanged"
        );

        crate::storage::user_shares::revoke_user_share(
            "alice",
            "bob",
            &crate::model::user_share::UserShareSubject::Root,
        )
        .expect("revoke root user share");
        assert!(!visible_to("bob", &alice_file), "revoke closes access");
        disable_users_home();
    }

    #[test]
    fn visible_to_album_user_share_covers_dir_and_descendants_only() {
        let _g = crate::tests::bootstrap::lock();
        let users_home = setup_user_share();
        let alice_dir = users_home.join("alice");
        let user_shared_dir = alice_dir.join("holiday");
        let sibling_dir = alice_dir.join("other");
        std::fs::create_dir_all(&user_shared_dir).expect("user-shared dir");
        std::fs::create_dir_all(&sibling_dir).expect("sibling dir");
        let album_id = crate::process::dir_album::get_or_create_dir_album(user_shared_dir.clone())
            .expect("dir album")
            .to_string();
        // Drop the root user share: only the album user share remains.
        crate::storage::user_shares::revoke_user_share(
            "alice",
            "bob",
            &crate::model::user_share::UserShareSubject::Root,
        )
        .expect("revoke root user share");
        let album_user_share = crate::model::user_share::UserShare {
            sharer: "alice".to_string(),
            recipient: "bob".to_string(),
            subject: crate::model::user_share::UserShareSubject::Album(album_id.clone()),
            permission: crate::model::user_share::UserSharePermission::Read,
        };
        crate::storage::user_shares::create_user_share(&album_user_share)
            .expect("album user share");

        assert!(visible_to("bob", &user_shared_dir), "album dir visible");
        assert!(
            visible_to("bob", &user_shared_dir.join("nested").join("x.jpg")),
            "descendants visible"
        );
        assert!(
            !visible_to("bob", &sibling_dir.join("y.jpg")),
            "sibling outside album stays denied"
        );
        assert!(
            !visible_to("bob", &alice_dir.join("root.jpg")),
            "personal root outside album stays denied"
        );
        assert!(
            !visible_to("carol", &user_shared_dir),
            "non-recipient denied"
        );

        crate::storage::user_shares::revoke_user_share(
            "alice",
            "bob",
            &crate::model::user_share::UserShareSubject::Album(album_id),
        )
        .expect("revoke album user share");
        assert!(!visible_to("bob", &user_shared_dir), "revoke closes album");
        disable_users_home();
    }

    #[test]
    fn visible_to_overlap_is_union_and_revoke_is_subject_scoped() {
        let _g = crate::tests::bootstrap::lock();
        let users_home = setup_user_share();
        let user_shared_dir = users_home.join("alice").join("shared");
        let sibling_dir = users_home.join("alice").join("private");
        std::fs::create_dir_all(&user_shared_dir).expect("user-shared dir");
        std::fs::create_dir_all(&sibling_dir).expect("sibling dir");
        let album_id = crate::process::dir_album::get_or_create_dir_album(user_shared_dir.clone())
            .expect("dir album")
            .to_string();
        let album_user_share = crate::model::user_share::UserShare {
            sharer: "alice".to_string(),
            recipient: "bob".to_string(),
            subject: crate::model::user_share::UserShareSubject::Album(album_id.clone()),
            permission: crate::model::user_share::UserSharePermission::Read,
        };
        crate::storage::user_shares::create_user_share(&album_user_share)
            .expect("album user share");

        let path = user_shared_dir.join("x.jpg");
        assert!(visible_to("bob", &path), "both user shares cover the path");

        // Revoking the root leaves the sub-album user share live, but nothing else.
        crate::storage::user_shares::revoke_user_share(
            "alice",
            "bob",
            &crate::model::user_share::UserShareSubject::Root,
        )
        .expect("revoke root user share");
        assert!(
            visible_to("bob", &path),
            "album user share survives root revoke"
        );
        assert!(
            !visible_to("bob", &sibling_dir.join("y.jpg")),
            "root revoke closes the rest of the tree"
        );

        // Revoking the album does not resurrect the root.
        crate::storage::user_shares::revoke_user_share(
            "alice",
            "bob",
            &crate::model::user_share::UserShareSubject::Album(album_id),
        )
        .expect("revoke album user share");
        assert!(!visible_to("bob", &path), "both user shares are gone");
        disable_users_home();
    }

    #[test]
    fn recipient_write_is_still_denied_by_write_gate() {
        let _g = crate::tests::bootstrap::lock();
        let users_home = setup_user_share();
        let alice_file = users_home.join("alice").join("photo.jpg");

        assert!(visible_to("bob", &alice_file), "read user share is live");
        assert_eq!(
            write_gate("bob", Some(&alice_file), None),
            Err(WriteDenial::NotOwner),
            "read-only user share must never permit writes"
        );
        disable_users_home();
    }
}
