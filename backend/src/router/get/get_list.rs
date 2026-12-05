use crate::error::AppError;
use crate::model::album::Share;
use crate::openapi_components::Unauthorized;
use crate::process::dir_album::get_parent_album_id;
use crate::router::auth::GuardUser;
use crate::router::put::users_password::caller_identity;
use crate::router::{AppResult, GuardResult};
use crate::storage::db::TREE;
use crate::storage::db::TagInfo;
use crate::storage::db::share_visible_to;

use rocket::serde::json::Json;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};

/// Reserved album-id prefix for server-emitted virtual grantor roots in
/// `GET /get/get-albums`. Real album ids are lowercase alphanumeric random
/// hashes, so the `:` separator cannot collide. The suffix is the sharer id.
pub const VIRTUAL_GRANTOR_PREFIX: &str = "virtual:grantor:";

/// List every tag in the tree with the number of assets carrying it.
///
/// Counts every stored tag in the tree together with how many assets carry it,
/// so the result covers assets outside the snapshot or share a client happens
/// to be viewing.
///
/// Corner cases: the counts are accumulated in parallel, so the order of the
/// returned list is unspecified and not stable between calls.
///
/// Errors: 400 invalid input — 401 missing, invalid or share-role session —
/// 403 no enrolled users — 500 storage failure.
#[utoipa::path(
        tag = "timeline",
        security(("cookie_jwt" = [])),
        extensions(("x-picasu-auth" = json!({
            "guards": ["GuardUser"],
            "credentials": ["session"],
            "admin": "any",
            "shareScope": "n-a",
            "effects": ["read"],
            "invariants": []
        }))),
        responses(
            (status = 200, description = "List of tags", body = Vec<TagInfo>),
            (status = 400, description = "Invalid input"),
            (status = 401, response = Unauthorized),
            (status = 403, description = "Forbidden"),
            (status = 500, description = "Internal error"),
        )
    )
]
#[get("/get/get-tags")]
pub async fn get_tags(auth: GuardResult<GuardUser>) -> AppResult<Json<Vec<TagInfo>>> {
    let GuardUser { claims } = auth?;
    let (caller, _) = caller_identity(&claims);
    tokio::task::spawn_blocking(move || {
        let vec_tags_info = crate::storage::db::read_tags(&caller);
        Ok(Json(vec_tags_info))
    })
    .await
    .map_err(|e| AppError::from(anyhow::Error::from(e)))? // Handle JoinError
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AlbumInfo {
    pub album_id: String,
    pub album_name: Option<String>,
    #[schema(value_type = HashMap<String, ShareInfo>)]
    pub share_list: HashMap<String, ShareInfo>,
    pub dir_path: Option<String>,
    /// Root namespace of the album: `"global"` for the public tree or
    /// `"personal"` for a per-user area. `None` when the album lives outside
    /// both configured roots.
    pub root: Option<String>,
    /// Owner user id for personal albums; `None` for global albums.
    pub owner: Option<String>,
    /// Album ID of the direct parent directory album, or `None` for top-level
    /// dir albums and all user-created albums.
    pub parent_album_id: Option<String>,
    /// Sharer id when this is a foreign personal album kept solely because
    /// of a live read user share; `null` for the caller's own and global albums.
    pub granted_by: Option<String>,
}

/// Build the opaque album id for a sharer's virtual grantor root. It is a pure
/// function of the sharer id, so it stays stable across restarts with no
/// storage.
pub fn virtual_grantor_album_id(sharer: &str) -> String {
    format!("{VIRTUAL_GRANTOR_PREFIX}{sharer}")
}

/// Build the virtual root row for a sharer that has granted at least one
/// readable album. The id resolves in no dir helper, so addressing it behaves
/// like any unknown album id (404-no-oracle); it only groups the entries.
fn virtual_grantor_root(sharer: &str) -> AlbumInfo {
    AlbumInfo {
        album_id: virtual_grantor_album_id(sharer),
        album_name: Some(sharer.to_string()),
        share_list: HashMap::new(),
        dir_path: Some(sharer.to_string()),
        root: Some("personal".to_string()),
        owner: Some(sharer.to_string()),
        parent_album_id: None,
        granted_by: Some(sharer.to_string()),
    }
}

/// Append one virtual root per sharer with at least one granted row in the
/// emitted set. Deriving from the emitted rows (not the raw share list) keeps
/// existence consistent with readability: a deleted or unreadable subject
/// yields no row, hence no virtual root. A real row already listed at the
/// sharer's own root serves as that entry, so it is not duplicated; exactly one
/// root is emitted per sharer.
fn append_virtual_grantor_roots(album_info_list: &mut Vec<AlbumInfo>) {
    let virtual_sharers: BTreeSet<String> = album_info_list
        .iter()
        .filter_map(|album| album.granted_by.clone())
        .collect();
    let real_root_paths: BTreeSet<String> = album_info_list
        .iter()
        .filter_map(|album| album.dir_path.clone())
        .collect();
    for sharer in virtual_sharers {
        if !real_root_paths.contains(&sharer) {
            album_info_list.push(virtual_grantor_root(&sharer));
        }
    }
}

/// One album's share entry as served to clients: the policy plus presence of
/// a password, never the secret itself.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
#[allow(clippy::struct_excessive_bools)]
pub struct ShareInfo {
    /// Non-secret handle for the share (blake3 of the bearer token, first
    /// 16 hex chars). Listings never carry the bearer itself.
    pub key_fingerprint: String,
    pub description: String,
    /// Whether a share password is configured; the stored secret never
    /// leaves the backend through an album read.
    pub has_password: bool,
    pub show_metadata: bool,
    pub show_download: bool,
    pub show_upload: bool,
    pub exp: i64,
}

impl From<&Share> for ShareInfo {
    fn from(share: &Share) -> Self {
        Self {
            key_fingerprint: share.fingerprint(),
            description: share.description.clone(),
            has_password: share.password.is_some(),
            show_metadata: share.show_metadata,
            show_download: share.show_download,
            show_upload: share.show_upload,
            exp: share.exp,
        }
    }
}

/// List every album the metadata tree knows.
///
/// Returns one entry per album with `albumId`, `albumName`, the album's
/// `shareList` share definitions, `dirPath` and `parentAlbumId`.
///
/// Corner cases: `dirPath` is reported relative to the configured `imagePath`
/// (or `users_home` for personal albums); albums outside both roots have a
/// null `dirPath` so no host absolute path crosses the API. `parentAlbumId`
/// names the direct parent directory album and is `null` for top-level dir
/// albums and all manually created albums. Share entries carry `hasPassword`
/// presence only — the stored password is never returned by an album read.
/// Each album's
/// `shareList` is scoped to the caller: only shares they created are listed
/// (see [`crate::storage::db::share_visible_to`]). A foreign personal album
/// appears only while a read user share is live, marked by `grantedBy`;
/// unshared foreign albums are omitted. Each sharer with at least one such
/// granted row also gets one virtual grantor root (`albumId` prefixed with
/// [`VIRTUAL_GRANTOR_PREFIX`]) unless the sharer's real root is already
/// listed; the virtual id resolves in no album lookup and grants no access.
///
/// Errors: 401 missing, invalid or share-role session — 403 no enrolled
/// users — 500 storage failure.
#[utoipa::path(
        tag = "albums",
        security(("cookie_jwt" = [])),
        extensions(("x-picasu-auth" = json!({
            "guards": ["GuardUser"],
            "credentials": ["session"],
            "admin": "any",
            "shareScope": "n-a",
            "effects": ["read"],
            "invariants": []
        }))),
        responses(
            (status = 200, description = "List of albums", body = Vec<AlbumInfo>),
            (status = 401, response = Unauthorized),
            (status = 403, description = "Forbidden"),
            (status = 500, description = "Internal error"),
        )
    )
]
#[get("/get/get-albums")]
pub async fn get_albums(auth: GuardResult<GuardUser>) -> AppResult<Json<Vec<AlbumInfo>>> {
    let GuardUser { claims } = auth?;
    let (caller, is_admin) = caller_identity(&claims);
    tokio::task::spawn_blocking(move || {
        let image_home = crate::model::config::with_config(|c| c.image_home.clone());
        let users_home = crate::storage::files::get_resolved_users_home();

        // Share ownership for this request: only the caller's own shares
        // are listed. The admin panel does not filter.
        let album_list = TREE
            .read_albums()
            .map_err(|e| e.context("Failed to read albums"))?;
        // Heal any dirty albums before serving.
        let dirty_ids: Vec<String> = album_list
            .iter()
            .filter(|a| a.metadata.aggregates_dirty || a.metadata.item_count == 0)
            .map(|a| a.object.id.to_string())
            .collect();
        for id in dirty_ids {
            let _ = crate::storage::asset_store::refresh_album_derived_if_dirty(&id);
        }
        let album_list = TREE
            .read_albums()
            .map_err(|e| e.context("Failed to read albums"))?;
        let mut album_info_list = Vec::new();
        // One user-share list fetch for the whole listing; per-row checks use the
        // batch predicate so a large personal tree does not re-read storage.
        let user_shares = crate::storage::user_shares::list_user_shares_for_recipient(&caller)
            .unwrap_or_else(|err| {
                log::warn!("Failed to read user share list for album listing: {err}");
                Vec::new()
            });
        for album in album_list {
            // The stored record carries `(root, rel)`; rebuild the absolute
            // form lexically for classification, user share checks and the
            // dir-album cache lookup, then serve the already-relative path.
            let dir_abs = crate::storage::asset_path::AssetLocation {
                root: album.metadata.root.clone(),
                rel: album.metadata.dir_path.clone(),
            }
            .absolute_path()
            .unwrap_or_else(|_| std::path::PathBuf::from(&album.metadata.dir_path));
            let classification = crate::storage::files::classify_path(&dir_abs);
            // Never expose the users root itself. Foreign personal albums are
            // listed only under a live read user share, marked with its sharer;
            // unshared rows stay hidden (404-no-oracle for direct access).
            let mut granted_by = None;
            match &classification {
                crate::storage::files::PathClassification::UsersRoot => continue,
                crate::storage::files::PathClassification::Personal { owner }
                    if owner != &caller =>
                {
                    if !crate::storage::user_shares::can_read_personal_path_with_user_shares(
                        &caller,
                        owner,
                        &dir_abs,
                        &user_shares,
                    ) {
                        continue;
                    }
                    granted_by = Some(owner.clone());
                }
                _ => {}
            }

            // The dir-album cache is keyed by absolute directory paths.
            let parent_album_id = get_parent_album_id(&dir_abs).map(|id| id.to_string());

            let (root, owner, dir_path) = match &classification {
                crate::storage::files::PathClassification::Personal { owner } => {
                    let rel = users_home
                        .as_ref()
                        .and_then(|root| dir_abs.strip_prefix(root).ok())
                        .map_or_else(
                            || album.metadata.dir_path.clone(),
                            |rel| rel.to_string_lossy().into_owned(),
                        );
                    (Some("personal".to_string()), Some(owner.clone()), Some(rel))
                }
                crate::storage::files::PathClassification::Public => {
                    let rel = image_home
                        .as_ref()
                        .and_then(|root| dir_abs.strip_prefix(root).ok())
                        .map_or_else(
                            || album.metadata.dir_path.clone(),
                            |rel| rel.to_string_lossy().into_owned(),
                        );
                    (Some("global".to_string()), None, Some(rel))
                }
                _ => (None, None, None),
            };

            album_info_list.push(AlbumInfo {
                album_id: album.object.id.to_string(),
                album_name: album.metadata.title,
                share_list: album
                    .metadata
                    .share_list
                    .iter()
                    .filter(|(_, share)| share_visible_to(&caller, is_admin, &share.created_by))
                    .map(|(_, share)| (share.fingerprint(), ShareInfo::from(share)))
                    .collect(),
                dir_path,
                root,
                owner,
                parent_album_id,
                granted_by,
            });
        }
        append_virtual_grantor_roots(&mut album_info_list);
        Ok(Json(album_info_list))
    })
    .await
    .map_err(|e| AppError::from(anyhow::Error::from(e)))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_grantor_root_has_the_documented_shape() {
        let row = virtual_grantor_root("pepe");
        assert_eq!(row.album_id, "virtual:grantor:pepe");
        assert!(row.album_id.starts_with(VIRTUAL_GRANTOR_PREFIX));
        assert_eq!(row.album_name.as_deref(), Some("pepe"));
        assert_eq!(row.dir_path.as_deref(), Some("pepe"));
        assert_eq!(row.root.as_deref(), Some("personal"));
        assert_eq!(row.owner.as_deref(), Some("pepe"));
        assert_eq!(row.granted_by.as_deref(), Some("pepe"));
        assert_eq!(row.parent_album_id, None);
        assert!(row.share_list.is_empty());
    }

    #[test]
    fn virtual_grantor_album_id_is_stable_and_pure() {
        assert_eq!(
            virtual_grantor_album_id("alice"),
            virtual_grantor_album_id("alice")
        );
        assert_ne!(
            virtual_grantor_album_id("alice"),
            virtual_grantor_album_id("bob")
        );
    }
}
