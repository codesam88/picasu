use crate::error::{AppError, ErrorKind, ResultExt};
use crate::model::abstract_data::AbstractData;
use crate::model::album::AlbumCombined;
use crate::model::asset::{AssetKind, AssetRecord};
use crate::model::metadata_record::{compose_abstract_data, to_metadata_record};
use crate::openapi_components::Unauthorized;
use crate::process::sidecar_edit::{EditedItem, commit_metadata_edits};
use crate::router::auth::GuardMutate;
use crate::router::auth::GuardUser;
use crate::router::{AppResult, GuardResult};
use crate::storage::db::ASSET_BY_ID;
use crate::storage::db::METADATA_TABLE;
use crate::storage::db::TREE;
use crate::storage::files::write_gate;
use anyhow::Result;
use arrayvec::ArrayString;
use redb::ReadableTable;
use rocket::serde::{Deserialize, json::Json};
use serde::Serialize;
use std::path::Path;

/// Read-modify-write a single album's metadata payload: fetch it composed
/// with its identity `AssetRecord` (for `dir_path`/`id`/trash), apply
/// `mutate`, write its `.albuminfo.xmp` sidecar, and commit. Shared by every
/// single-field album edit endpoint below. Identity fields are never written
/// from the composed view.
///
/// The sidecar is written before the payload and inside the same transaction:
/// a failed write returns before the row is inserted and before the commit, so
/// the album's cache is left as it was. An album has the same
/// cache-must-not-claim-an-unwritten-edit obligation as a photo
/// (`process::sidecar_edit`).
///
/// `mutate` returns whether it changed the album. A `false` return skips the
/// sidecar write and the store, so reindexing a row that already matches its
/// `.albuminfo.xmp` is a no-op (and does not echo another sidecar write back
/// into the filesystem).
pub(crate) fn update_album(
    album_id: ArrayString<64>,
    write_sidecar: bool,
    mutate: impl FnOnce(&mut AlbumCombined) -> bool,
) -> Result<bool, AppError> {
    let txn = TREE
        .in_disk
        .begin_write()
        .or_raise(|| (ErrorKind::Database, "Failed to begin transaction"))?;
    {
        let mut metadata_table = txn
            .open_table(METADATA_TABLE)
            .or_raise(|| (ErrorKind::Database, "Failed to open data table"))?;
        let mut id_table = txn
            .open_table(ASSET_BY_ID)
            .or_raise(|| (ErrorKind::Database, "Failed to open ASSET_BY_ID"))?;

        let record_json = id_table
            .get(&*album_id)
            .or_raise(|| (ErrorKind::Database, "Failed to get album"))?
            .ok_or_else(|| AppError::new(ErrorKind::NotFound, "Album not found"))?;
        let record: AssetRecord = serde_json::from_str(record_json.value())
            .or_raise(|| (ErrorKind::Database, "Failed to deserialize AssetRecord"))?;
        drop(record_json);
        if record.kind != AssetKind::Album {
            return Err(AppError::new(
                ErrorKind::InvalidInput,
                "Expected Album but got different type",
            ));
        }
        let payload = metadata_table
            .get(&*album_id)
            .or_raise(|| (ErrorKind::Database, "Failed to get album"))?
            .map(|guard| guard.value());

        let AbstractData::Album(mut album) = compose_abstract_data(&record, payload.as_ref())
        else {
            return Err(AppError::new(
                ErrorKind::InvalidInput,
                "Expected Album but got different type",
            ));
        };

        if !mutate(&mut album) {
            return Ok(false);
        }

        let edited = [EditedItem {
            asset_id: album_id,
            data: AbstractData::Album(album),
        }];
        let mut store = |album_id: &ArrayString<64>, data: &AbstractData| {
            metadata_table
                .insert(&**album_id, to_metadata_record(data))
                .map(|_previous| ())
                .or_raise(|| (ErrorKind::Database, "Failed to update album"))?;
            // Album trash lives on the identity record, not the metadata
            // payload; keep it in step when a reindex flips it.
            if let AbstractData::Album(album) = data
                && album.metadata.is_trashed != record.is_trashed
            {
                let mut updated = record.clone();
                updated.is_trashed = album.metadata.is_trashed;
                let json = serde_json::to_string(&updated)
                    .or_raise(|| (ErrorKind::Database, "Failed to serialize album record"))?;
                id_table
                    .insert(&**album_id, json.as_str())
                    .map(|_previous| ())
                    .or_raise(|| (ErrorKind::Database, "Failed to update album record"))?;
            }
            Ok(())
        };
        if write_sidecar {
            commit_metadata_edits(&edited, &mut store)?;
        } else {
            let edited_path = edited[0].data.absolute_source_path().unwrap_or_default();
            let _lease = crate::tasks::path_epoch::lease_paths([edited_path]);
            store(&album_id, &edited[0].data)?;
        }
    }
    txn.commit()
        .or_raise(|| (ErrorKind::Database, "Failed to commit transaction"))?;
    Ok(true)
}

/// Re-read `.albuminfo.xmp` for the dir-album at `dir_path` and apply its
/// managed values to the album row through [`update_album`]; an absent
/// sidecar resets them to defaults. Returns whether the row changed.
/// The field set is described in `docs/metadata.md`.
pub(crate) fn reindex_dir_album(dir_path: &Path) -> Result<bool, AppError> {
    // Capture the directory generation before reading the sidecar so a
    // concurrent mutation that lands in between is detected.
    let baseline_generation = crate::tasks::path_epoch::current_generation(dir_path);

    let album_id = crate::process::dir_album::get_album_id_for_dir(dir_path).or_else(|| {
        crate::storage::asset_store::get_asset_id_by_path(&dir_path.to_string_lossy())
            .ok()
            .flatten()
    });
    let Some(album_id) = album_id else {
        return Ok(false);
    };
    let albuminfo = crate::process::dir_album::read_albuminfo(dir_path);
    // A removed sidecar is not recreated: the row resets to defaults while
    // the filesystem keeps its absent-sidecar truth.
    let sidecar_present = dir_path.join(".albuminfo.xmp").exists();
    let crate::process::xmp::XmpData {
        tags,
        description,
        rating,
        title,
        cover_asset_id,
        trashed,
        ..
    } = albuminfo;

    #[cfg(test)]
    crate::router::put::album_reindex_gate::pause();

    // Try-and-abort: a concurrent mutation that bumped the directory
    // generation (or holds a lease) after the sidecar read cancels this
    // reindex so its stale read cannot overwrite the edit.
    if crate::tasks::path_epoch::superseded(
        baseline_generation,
        crate::tasks::path_epoch::is_busy(dir_path),
        crate::tasks::path_epoch::current_generation(dir_path),
    ) {
        return Ok(false);
    }

    update_album(album_id, sidecar_present, |album| {
        let default_title =
            crate::process::dir_album::derive_default_title(&album.metadata.dir_path);
        let desired_custom_title = title;
        let desired_title = desired_custom_title.clone().unwrap_or(default_title);
        let desired_cover = cover_asset_id
            .as_deref()
            .and_then(|id| ArrayString::from(id).ok());
        let cover_changed = desired_cover != album.metadata.manual_cover;
        let changed = album.metadata.custom_title != desired_custom_title
            || album.metadata.title.as_deref() != Some(desired_title.as_str())
            || album.object.description != description
            || album.object.tags != tags
            || album.object.rating != rating
            || album.metadata.is_trashed != trashed
            || cover_changed;
        if !changed {
            return false;
        }
        album.metadata.custom_title = desired_custom_title;
        album.metadata.title = Some(desired_title);
        album.object.description = description;
        album.object.tags = tags;
        album.object.rating = rating;
        album.metadata.is_trashed = trashed;
        if cover_changed {
            album.metadata.manual_cover = desired_cover;
            album.metadata.cover = desired_cover;
            album.metadata.aggregates_dirty = true;
        }
        true
    })
}

/// Payload for updating a specific album's cover image.
#[derive(Debug, Clone, Deserialize, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[derive(utoipa::ToSchema)]
pub struct SetAlbumCover {
    #[schema(value_type = String)]
    pub album_id: ArrayString<64>,
    /// The `asset_id` of the image to set as cover.
    #[schema(value_type = String)]
    pub cover_asset_id: ArrayString<64>,
}

/// Set the cover image of an album.
///
/// `albumId` must resolve to an album record and `coverAssetId` to an existing
/// record. The album's `cover` becomes `coverAssetId` and its `thumbhash` is
/// overwritten with the cover's, and the in-memory tree is rebuilt before the
/// call returns.
///
/// The new cover is persisted to the album's `.albuminfo.xmp` sidecar (as
/// `picasu:CoverAssetId`) via the shared sidecar-then-store contract, so it
/// survives a database rebuild. The cover's kind is never checked, so any
/// asset can serve as the cover.
///
/// Errors: 400 `albumId` names a media record — 401 missing or invalid
/// credentials; share tokens are not accepted — 404 `albumId` or `coverAssetId`
/// names no record — 405 read-only mode — 500 storage failure.
#[utoipa::path(
        tag = "albums",
        request_body = SetAlbumCover,
        security(("cookie_jwt" = [])),
        extensions(("x-picasu-auth" = json!({
            "guards": ["GuardUser", "GuardMutate"],
            "credentials": ["session"],
            "admin": "any",
            "shareScope": "n-a",
            "effects": ["write"],
            "invariants": ["AUTH-12"]
        }))),
        responses(
            (status = 200, description = "Album cover updated"),
            (status = 400, description = "Invalid input"),
            (status = 422, description = "Unprocessable entity"),
            (status = 401, response = Unauthorized),
            (status = 403, description = "Forbidden"),
            (status = 405, description = "Read-only mode"),
            (status = 500, description = "Internal error"),
            (status = 404, description = "Not found"),
        )
    )
]
#[put("/put/set_album_cover", data = "<set_album_cover>")]
pub async fn set_album_cover(
    auth: GuardResult<GuardUser>,
    mutation: GuardResult<GuardMutate>,
    set_album_cover: Json<SetAlbumCover>,
) -> AppResult<()> {
    let GuardUser { claims } = auth?;
    let _ = mutation?;
    let (caller, _) = crate::router::put::users_password::caller_identity(&claims);

    tokio::task::spawn_blocking(move || -> Result<(), AppError> {
        let set_album_cover_inner = set_album_cover.into_inner();
        let album_id = set_album_cover_inner.album_id;
        let cover_asset_id = set_album_cover_inner.cover_asset_id;

        let txn = TREE
            .in_disk
            .begin_write()
            .or_raise(|| (ErrorKind::Database, "Failed to begin transaction"))?;
        {
            let mut metadata_table = txn
                .open_table(METADATA_TABLE)
                .or_raise(|| (ErrorKind::Database, "Failed to open data table"))?;
            let id_table = txn
                .open_table(ASSET_BY_ID)
                .or_raise(|| (ErrorKind::Database, "Failed to open ASSET_BY_ID"))?;

            let record_for = |id: &ArrayString<64>| -> Result<AssetRecord, AppError> {
                let json = id_table
                    .get(&**id)
                    .or_raise(|| (ErrorKind::Database, "Failed to get asset record"))?
                    .ok_or_else(|| AppError::new(ErrorKind::NotFound, "Album not found"))?;
                serde_json::from_str(json.value())
                    .or_raise(|| (ErrorKind::Database, "Failed to deserialize AssetRecord"))
            };

            let record = record_for(&album_id)?;
            if record.kind != AssetKind::Album {
                return Err(AppError::new(
                    ErrorKind::InvalidInput,
                    "Expected Album but got different type",
                ));
            }
            let payload = metadata_table
                .get(&*album_id)
                .or_raise(|| (ErrorKind::Database, "Failed to get album"))?
                .map(|guard| guard.value());
            let AbstractData::Album(mut album) = compose_abstract_data(&record, payload.as_ref())
            else {
                return Err(AppError::new(
                    ErrorKind::InvalidInput,
                    "Expected Album but got different type",
                ));
            };

            let cover_record = record_for(&cover_asset_id)
                .map_err(|_| AppError::new(ErrorKind::NotFound, "Cover image not found"))?;
            let cover_payload = metadata_table
                .get(&*cover_asset_id)
                .or_raise(|| (ErrorKind::Database, "Failed to get cover image"))?
                .ok_or_else(|| AppError::new(ErrorKind::NotFound, "Cover image not found"))?
                .value();
            let cover_data = compose_abstract_data(&cover_record, Some(&cover_payload));

            // Write gate: album and cover must be writable/visible to caller.
            let cover_path = cover_record
                .absolute_path()
                .map_err(|_| AppError::new(ErrorKind::PermissionDenied, "Cover not writable"))?;
            let album_path = record
                .absolute_path()
                .map_err(|_| AppError::new(ErrorKind::PermissionDenied, "Album not writable"))?;
            crate::storage::files::write_gate(&caller, Some(&cover_path), Some(&album_path))
                .map_err(|_| {
                    AppError::new(ErrorKind::PermissionDenied, "Cover or album not writable")
                })?;

            album.set_cover(&cover_data, cover_asset_id);
            let abstract_data = AbstractData::Album(album);

            let edited = [EditedItem {
                asset_id: album_id,
                data: abstract_data,
            }];
            commit_metadata_edits(&edited, |id, data: &AbstractData| {
                metadata_table
                    .insert(&**id, to_metadata_record(data))
                    .map(|_previous| ())
                    .or_raise(|| (ErrorKind::Database, "Failed to update album"))
            })?;
        }
        txn.commit()
            .or_raise(|| (ErrorKind::Database, "Failed to commit transaction"))?;
        Ok(())
    })
    .await
    .or_raise(|| (ErrorKind::Internal, "Failed to join blocking task"))??;

    crate::storage::tree_view::tree_changed();
    Ok(())
}

/// Payload for renaming an album.
#[derive(Debug, Clone, Deserialize, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[derive(utoipa::ToSchema)]
pub struct SetAlbumTitle {
    #[schema(value_type = String)]
    pub album_id: ArrayString<64>,
    pub title: Option<String>,
}

/// Set the display title of an album.
///
/// `albumId` names the album to edit and `title` its new display title. Both
/// the raw display `title` and `custom_title`, the value written to the album's
/// `.albuminfo.xmp` sidecar, take the submitted value, and the in-memory tree
/// is rebuilt before the call returns.
///
/// Corner cases: `title: null` clears `custom_title` and falls `title` back to
/// the directory-derived default, so a cleared title leaves no empty string
/// behind.
///
/// Errors: 400 malformed body — 401 missing or invalid session —
/// 403 no enrolled user — 405 read-only mode — 500 storage failure.
#[utoipa::path(
        tag = "albums",
        request_body = SetAlbumTitle,
        security(("cookie_jwt" = [])),
        extensions(("x-picasu-auth" = json!({
            "guards": ["GuardUser", "GuardMutate"],
            "credentials": ["session"],
            "admin": "any",
            "shareScope": "n-a",
            "effects": ["write"],
            "invariants": ["AUTH-12"]
        }))),
        responses(
            (status = 200, description = "Album title updated"),
            (status = 400, description = "Invalid input"),
            (status = 404, description = "Not found"),
            (status = 422, description = "Unprocessable entity"),
            (status = 401, response = Unauthorized),
            (status = 403, description = "Forbidden"),
            (status = 405, description = "Read-only mode"),
            (status = 500, description = "Internal error"),
        )
    )
]
#[put("/put/set_album_title", data = "<set_album_title>")]
pub async fn set_album_title(
    auth: GuardResult<GuardUser>,
    mutation: GuardResult<GuardMutate>,
    set_album_title: Json<SetAlbumTitle>,
) -> AppResult<()> {
    let GuardUser { claims } = auth?;
    let _ = mutation?;
    let (caller, _) = crate::router::put::users_password::caller_identity(&claims);

    let set_album_title_inner = set_album_title.into_inner();
    let album_id = set_album_title_inner.album_id;

    tokio::task::spawn_blocking(move || {
        // Gate before any effect
        {
            let read_txn = TREE
                .in_disk
                .begin_read()
                .or_raise(|| (ErrorKind::Database, "Failed to begin transaction"))?;
            let id_table = read_txn
                .open_table(ASSET_BY_ID)
                .or_raise(|| (ErrorKind::Database, "Failed to open ASSET_BY_ID"))?;
            let record_json = id_table
                .get(&*album_id)
                .or_raise(|| (ErrorKind::Database, "Failed to get album"))?
                .ok_or_else(|| AppError::new(ErrorKind::NotFound, "Album not found"))?;
            let record: AssetRecord = serde_json::from_str(record_json.value())
                .or_raise(|| (ErrorKind::Database, "Failed to deserialize AssetRecord"))?;
            if record.kind != AssetKind::Album {
                return Err(AppError::new(
                    ErrorKind::InvalidInput,
                    "Expected Album but got different type",
                ));
            }
            if !record.path.is_empty() {
                let album_path = record.absolute_path().map_err(|_| {
                    AppError::new(ErrorKind::PermissionDenied, "Album not writable")
                })?;
                write_gate(&caller, Some(&album_path), None).map_err(|_| {
                    AppError::new(ErrorKind::PermissionDenied, "Album not writable")
                })?;
            }
        }

        update_album(album_id, true, |album| {
            album
                .metadata
                .custom_title
                .clone_from(&set_album_title_inner.title);
            album.metadata.title = set_album_title_inner.title.or_else(|| {
                Some(crate::process::dir_album::derive_default_title(
                    &album.metadata.absolute_dir_path().to_string_lossy(),
                ))
            });
            true
        })?;
        Ok(())
    })
    .await
    .or_raise(|| (ErrorKind::Internal, "Failed to join blocking task"))??;

    crate::storage::tree_view::tree_changed();

    Ok(())
}
