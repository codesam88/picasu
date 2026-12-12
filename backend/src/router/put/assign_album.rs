use crate::error::{AppError, ErrorKind, ResultExt};
use crate::openapi_components::Unauthorized;

use crate::model::asset::AssetRecord;
use crate::process::dir_album::{get_parent_album_id, rewrite_dir_album_cache_prefix};
use crate::process::sanitize::find_unique_path;
use crate::router::auth::GuardMutate;
use crate::router::auth::GuardUser;
use crate::router::{AppResult, GuardResult};

use arrayvec::ArrayString;
use redb::ReadableTable;
use rocket::serde::{Deserialize, Serialize, json::Json};
use std::fs;
use std::path::Path;

/// Filename-collision strategy for moves and uploads: `skip` leaves an
/// existing destination untouched (the source stays put, outcome `skipped`);
/// `rename` lands the file under a unique suffixed name (outcome
/// `renamedFrom`). Required on assign with no default; upload defaults to
/// `rename`.
#[derive(Debug, Deserialize, utoipa::ToSchema, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum OnConflict {
    Skip,
    Rename,
}

/// Request body for `PUT /put/assign_album`. Strict: unknown fields (including
/// the legacy multi-alias `alias` path) are rejected rather than ignored.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssignAlbumData {
    /// Path-primary asset ID. The handler resolves the record and its
    /// physical path via `ASSET_BY_ID`, allowing independent
    /// movement of same-hash files.
    #[schema(value_type = String)]
    pub asset_id: ArrayString<64>,
    /// Destination album ID; must be a filesystem-backed directory album
    /// (manual albums are rejected with 400).
    #[schema(value_type = String)]
    pub album_id: ArrayString<64>,
    pub on_conflict: OnConflict,
}

/// Outcome of an `assign_album` call, reported to the caller so the UI is never
/// silent about what happened to the selected item.
#[derive(Debug, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AssignResult {
    pub outcome: AssignOutcome,
}

/// The concrete result of a successful assign: `moved`, `renamedFrom` (an
/// auto-`-001` suffix collision), or `skipped` (destination already exists and
/// strategy is skip).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum AssignOutcome {
    Moved,
    RenamedFrom,
    Skipped,
}

/// Move one asset, or one album directory, into another album.
///
/// `assetId` addresses the asset record and `albumId` the destination album,
/// whose directory is resolved from the album directory cache. Only the file at
/// the asset's own path moves, never hash-matched duplicates: the stored path
/// and album membership are rewritten to match, an album moves as its whole
/// directory tree with every descendant record's path rewritten, and a `.xmp`
/// sidecar rides along with the file. Album aggregates are maintained by deltas;
/// the query-cache version is bumped before the response returns, so the next
/// prefetch already reflects the move.
///
/// Corner cases: `onConflict` is required and has no default — `skip` leaves an
/// existing destination untouched and reports `skipped`, `rename` lands under a
/// suffixed name and reports `renamedFrom`, a plain move reports `moved`. An
/// asset already sitting in the destination directory reports `moved` without
/// anything being rewritten, and an album moved into itself or into one of its
/// own sub-albums is rejected. Compressed thumbnails and videos are keyed by
/// content hash, not by path, so no derivative moves or is invalidated.
///
/// Errors: 400 unknown asset or album id, a source path or album directory that
/// no longer exists, or a destination album that has no directory — 401 missing
/// or invalid credentials; share tokens are not accepted — 405 read-only
/// mode — 500 storage failure.
#[quint::event("API_ASSIGN_ALBUM_DIR_MOVE")]
#[quint::operation("OP-4")]
#[utoipa::path(
        tag = "albums",
        request_body = AssignAlbumData,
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
            (status = 200, description = "Item assigned to album", body = AssignResult),
            (status = 400, description = "Invalid input or item not found"),
            (status = 404, description = "Not found"),
            (status = 422, description = "Unprocessable entity"),
            (status = 401, response = Unauthorized),
            (status = 403, description = "Forbidden"),
            (status = 405, description = "Read-only mode"),
            (status = 500, description = "Internal error"),
        )
    )
]
#[put("/put/assign_album", format = "json", data = "<json_data>")]
pub async fn assign_album(
    auth: GuardResult<GuardUser>,
    mutation: GuardResult<GuardMutate>,
    json_data: Json<AssignAlbumData>,
) -> AppResult<Json<AssignResult>> {
    let GuardUser { claims } = auth?;
    let _ = mutation?;
    let (caller, _) = crate::router::put::users_password::caller_identity(&claims);

    let data = json_data.into_inner();
    let asset_id = data.asset_id;
    let album_id = data.album_id;
    let on_conflict = data.on_conflict;

    // Resolve album's directory from the in-memory cache.
    let album_dir = crate::process::dir_album::resolve_album_dir_str(album_id.as_str(), &caller)
        .ok_or_else(|| AppError::new(ErrorKind::InvalidInput, "Album not found in dir cache"))?;

    if !album_dir.is_dir() {
        return Err(AppError::new(
            ErrorKind::InvalidInput,
            format!(
                "Album directory no longer exists on disk: {} — re-index to refresh",
                album_dir.display()
            ),
        ));
    }

    // Write gate: destination album must be writable by the caller.
    crate::storage::files::write_gate(&caller, None, Some(&album_dir)).map_err(|_| {
        AppError::new(
            ErrorKind::PermissionDenied,
            "Destination album not writable",
        )
    })?;

    let outcome = tokio::task::spawn_blocking(move || {
        move_asset_into_album(asset_id, album_id, &album_dir, on_conflict, &caller)
    })
    .await
    .or_raise(|| (ErrorKind::Internal, "Failed to join blocking task"))??;

    crate::storage::tree_view::tree_changed();

    Ok(Json(AssignResult { outcome }))
}

/// Move a single asset (identified by `asset_id`) into `album_dir`.
/// This is the path-primary move: only the one physical file at the asset's
/// path is moved, regardless of hash-matched duplicates.
/// Albums move as directory trees via `move_album_into_album`.
#[quint::operation("OP-4")]
#[allow(warnings)]
fn move_asset_into_album(
    asset_id: ArrayString<64>,
    album_id: ArrayString<64>,
    album_dir: &Path,
    on_conflict: OnConflict,
    caller: &str,
) -> Result<AssignOutcome, AppError> {
    use crate::storage::asset_store;

    // Look up the asset record.
    let record = asset_store::get_asset_by_id(&asset_id)
        .or_raise(|| (ErrorKind::Database, "Failed to look up asset"))?
        .ok_or_else(|| AppError::new(ErrorKind::InvalidInput, "Asset not found"))?;

    // Albums move as directory trees.
    if record.kind == crate::model::asset::AssetKind::Album {
        return move_album_into_album(asset_id, album_id, album_dir, on_conflict, caller);
    }

    let source_path = record.location().resolve().map_err(|_| {
        AppError::new(
            ErrorKind::InvalidInput,
            "Asset path cannot be resolved under its root",
        )
    })?;
    if !source_path.exists() {
        return Err(AppError::new(
            ErrorKind::InvalidInput,
            format!("File not found at: {}", source_path.display()),
        ));
    }

    // Write gate: source must be writable by caller and not cross-owner vs dest.
    crate::storage::files::write_gate(caller, Some(&source_path), Some(album_dir)).map_err(
        |_| {
            AppError::new(
                ErrorKind::PermissionDenied,
                "Source or destination not writable",
            )
        },
    )?;
    let file_name = source_path
        .file_name()
        .ok_or_else(|| AppError::new(ErrorKind::InvalidInput, "File has no name"))?;
    let base_dest = album_dir.join(file_name);

    let (final_dest, outcome) = if base_dest.exists() {
        if source_path == base_dest {
            return Ok(AssignOutcome::Moved); // already there
        }
        match on_conflict {
            OnConflict::Skip => return Ok(AssignOutcome::Skipped),
            OnConflict::Rename => {
                let unique = crate::process::sanitize::find_unique_path(&base_dest)
                    .or_raise(|| (ErrorKind::IO, "Failed to find unique path"))?;
                (unique, AssignOutcome::RenamedFrom)
            }
        }
    } else {
        (base_dest, AssignOutcome::Moved)
    };

    // A move may rewrite `rel` (and, for a global ↔ personal move, the root),
    // but it must never transfer an asset between two users' personal trees.
    let source_location = record.location();
    let dest_location = crate::storage::asset_path::AssetLocation::from_absolute(&final_dest)
        .map_err(|_| {
            AppError::new(
                ErrorKind::InvalidInput,
                "Destination is outside the configured roots",
            )
        })?;
    if is_cross_owner(&source_location, &dest_location) {
        return Err(AppError::new(
            ErrorKind::PermissionDenied,
            "Cannot move across owners",
        ));
    }

    // The source and destination paths are leased for the whole filesystem +
    // row transaction. The lease itself bumps and (on drop) releases the
    // per-path generation. A concurrent verify or watcher removal sees the
    // lease and skips; a newer scan submit supersedes older queued work by
    // generation.
    let _lease = crate::tasks::path_epoch::lease_paths([source_path.clone(), final_dest.clone()]);

    // Resolve-then-validate: re-read the asset record under the lease and
    // confirm its path has not moved since resolution, closing the TOCTOU
    // window between resolving the asset id and acquiring the path lease.
    let record = crate::storage::asset_store::get_asset_by_id(&asset_id)
        .or_raise(|| (ErrorKind::Database, "Failed to look up asset"))?
        .ok_or_else(|| AppError::new(ErrorKind::InvalidInput, "Asset not found"))?;
    if record.location() != source_location {
        return Err(AppError::new(
            ErrorKind::InvalidInput,
            "Asset moved concurrently",
        ));
    }

    // Copy the destination sidecar (if any) before moving the asset, so an
    // interruption never leaves an asset without its metadata. An orphan copy
    // is the worst case.
    let sidecar = source_path.with_extension("xmp");
    if sidecar.exists() {
        let new_sidecar = final_dest.with_extension("xmp");
        let bytes = fs::read(&sidecar).or_raise(|| (ErrorKind::IO, "Failed to read sidecar"))?;
        crate::process::atomic_write::write_via_temp(&new_sidecar, "sidecar", |tmp| {
            fs::write(tmp, &bytes)
        })
        .or_raise(|| (ErrorKind::IO, "Failed to copy sidecar"))?;
    }

    // Move the file on disk.
    fs::rename(&source_path, &final_dest).or_raise(|| (ErrorKind::IO, "Failed to move file"))?;

    // Remove the old sidecar after the asset moved. A missing sidecar is
    // fine; a failure is logged but does not fail the assign.
    if sidecar.exists()
        && let Err(e) = fs::remove_file(&sidecar)
    {
        log::warn!("Failed to remove old sidecar {}: {e}", sidecar.display());
    }

    // Update the asset record with the new location and album.
    let mut updated = record.clone();
    updated.path.clone_from(&dest_location.rel);
    updated.root = dest_location.root.clone();
    updated.album_id = Some(album_id);

    // Rewrite ASSET_BY_ID + ASSET_BY_PATH in one transaction (see
    // `asset_store::move_asset_mapping`), mirroring `apply_dir_move_plans`.
    // move_asset_mapping now also performs the source/target album member-row
    // re-key and aggregate deltas in the same transaction.
    asset_store::move_asset_mapping(&source_location, &dest_location, &updated)
        .or_raise(|| (ErrorKind::Database, "Failed to update asset mapping"))?;

    // The metadata payload holds no path or album fields — composition
    // derives both from the updated AssetRecord — so no METADATA_TABLE
    // write is needed here.

    Ok(outcome)
}

/// Move a sub-album's whole directory into `target_dir` (another album's
/// directory), then update every DB record whose path lived under the old
/// directory.
///
/// When the descendant directory name does not collide with an existing target
/// path, the whole tree is renamed to `target_dir/<name>/...` and every record
/// under the old prefix is rewritten. The physical `fs::rename` carries each
/// file's `.xmp` sidecar along, so only the stored path *strings* need
/// updating.
///
/// On a name collision (`base_dest` already exists):
/// - `Skip` leaves both source and target untouched, reported as `Skipped`.
/// - `Rename` renames the whole directory to a unique `-001` sibling
///   (`find_unique_path`) with the same path-rewrite, reported as
///   `RenamedFrom`.
#[quint::operation("OP-5")]
#[allow(clippy::too_many_lines)]
fn move_album_into_album(
    album_id: ArrayString<64>,
    target_album_id: ArrayString<64>,
    target_dir: &Path,
    on_conflict: OnConflict,
    caller: &str,
) -> Result<AssignOutcome, AppError> {
    // The album directory path is identity — read it from AssetRecord.
    let record = crate::storage::asset_store::get_asset_by_id(&album_id)
        .or_raise(|| (ErrorKind::Database, "Failed to look up album"))?
        .ok_or_else(|| AppError::new(ErrorKind::InvalidInput, "Album not found"))?;
    let source_dir = record.location().resolve().map_err(|_| {
        AppError::new(
            ErrorKind::InvalidInput,
            "Album directory cannot be resolved under its root",
        )
    })?;
    if !source_dir.is_dir() {
        return Err(AppError::new(
            ErrorKind::InvalidInput,
            format!(
                "Album directory no longer exists on disk: {} — re-index to refresh",
                source_dir.display()
            ),
        ));
    }

    if target_dir == source_dir || target_dir.starts_with(&source_dir) {
        return Err(AppError::new(
            ErrorKind::InvalidInput,
            "Cannot move an album into itself or one of its own sub-albums",
        ));
    }

    // Refuse moves carrying foreign-owned shares before any filesystem mutation.
    {
        let read_txn = crate::storage::db::TREE
            .in_disk
            .begin_read()
            .or_raise(|| (ErrorKind::Database, "Failed to begin transaction"))?;
        let metadata_table = read_txn
            .open_table(crate::storage::db::METADATA_TABLE)
            .or_raise(|| (ErrorKind::Database, "Failed to open data table"))?;
        if let Some(guard) = metadata_table
            .get(album_id.as_str())
            .or_raise(|| (ErrorKind::Database, "Failed to get album"))?
            && let crate::model::metadata_record::MetadataRecord::Album(album_payload) =
                guard.value()
        {
            for share in album_payload.share_list.values() {
                if share.created_by != caller {
                    return Err(AppError::new(
                        ErrorKind::PermissionDenied,
                        "Album has shares owned by other users",
                    ));
                }
            }
        }
    }

    // Write gate: source and destination must be writable by caller.
    crate::storage::files::write_gate(caller, Some(&source_dir), Some(target_dir)).map_err(
        |_| {
            AppError::new(
                ErrorKind::PermissionDenied,
                "Source or destination not writable",
            )
        },
    )?;
    let dir_name = source_dir
        .file_name()
        .ok_or_else(|| AppError::new(ErrorKind::InvalidInput, "Album directory has no name"))?;
    let base_dest = target_dir.join(dir_name);

    // Snapshot the old parent album id before any transaction / cache mutation:
    // `get_parent_album_id` locks `DIR_ALBUM_CACHE`, which must never be
    // acquired while holding a write txn (lock-order convention).
    let old_parent_id = get_parent_album_id(&source_dir);

    // Lease the source subtree before the rename creates a window where the old
    // directory is absent but the rows still point at it. The lease itself
    // bumps and (on drop) releases the per-path generation.
    let _source_lease = crate::tasks::path_epoch::lease_subtree(source_dir.clone());

    // Resolve-then-validate under the lease.
    let reloaded = crate::storage::asset_store::get_asset_by_id(&album_id)
        .or_raise(|| (ErrorKind::Database, "Failed to look up album"))?
        .ok_or_else(|| AppError::new(ErrorKind::InvalidInput, "Album not found"))?;
    if reloaded.path != record.path || reloaded.root != record.root {
        return Err(AppError::new(
            ErrorKind::InvalidInput,
            "Album moved concurrently",
        ));
    }

    let (new_dir, outcome) = if base_dest.exists() {
        match on_conflict {
            OnConflict::Skip => return Ok(AssignOutcome::Skipped),
            OnConflict::Rename => {
                let dest_dir = find_unique_path(&base_dest)?;
                rename_dir(&source_dir, &dest_dir)?;
                (Some(dest_dir), AssignOutcome::RenamedFrom)
            }
        }
    } else {
        // No collision: land the whole tree in place (Moved).
        let dest_dir = base_dest;
        rename_dir(&source_dir, &dest_dir)?;
        (Some(dest_dir), AssignOutcome::Moved)
    };

    if let Some(new_dir) = new_dir {
        let _dest_lease = crate::tasks::path_epoch::lease_subtree(new_dir.clone());
        rewrite_dir_album_cache_prefix(&source_dir, &new_dir);
        // Collect the descendant set up front (read txn / scans outside the
        // write transaction), then land every path re-key plus the dirty marks
        // for the affected albums (moved album + old/new parents) in a single
        // write transaction. The fs rename stays where it is above.
        let source_location = record.location();
        let mut plans = collect_dir_move_plans(&source_dir, &new_dir)
            .or_raise(|| (ErrorKind::Database, "Failed to collect dir move plans"))?;
        for plan in &mut plans {
            if plan.old_location == source_location {
                plan.record.album_id = Some(target_album_id);
            }
        }
        let ctx = DirMoveAlbumContext {
            moved_album: album_id,
            target_album: target_album_id,
            old_parent: old_parent_id,
        };
        apply_dir_move_plans_with_albums(&plans, Some(ctx)).or_raise(|| {
            (
                ErrorKind::Database,
                "Failed to update asset tables after dir move",
            )
        })?;

        // The rename and the row rewrites are durable; now drop the user shares
        // whose subject left the sharer's personal space. An album still
        // classified as the sharer's personal path keeps its user share (moves
        // within the sharer's own tree); any other scope — public, another
        // user, or a directory that no longer resolves — prunes in its own
        // write, bumping that subject's recipients once. A crash between the
        // rename and this prune leaves a stale row that fails closed on
        // resolve, because the album no longer classifies as
        // sharer-personal.
        for plan in &plans {
            if plan.record.kind != crate::model::asset::AssetKind::Album {
                continue;
            }
            let subject =
                crate::model::user_share::UserShareSubject::Album(plan.record.asset_id.to_string());
            let new_path = plan.new_location.absolute_path().unwrap_or_default();
            let new_path = new_path.as_path();
            for sharer in crate::storage::user_shares::sharers_for_subject(&subject)? {
                if !matches!(
                    crate::storage::files::classify_path(new_path),
                    crate::storage::files::PathClassification::Personal { owner }
                        if owner == sharer
                ) {
                    crate::storage::user_shares::prune_user_shares_for_subject(&sharer, &subject)?;
                }
            }
        }
    }

    Ok(outcome)
}

/// `fs::rename` a whole album directory from `source_dir` to `dest_dir`.
fn rename_dir(source_dir: &Path, dest_dir: &Path) -> Result<(), AppError> {
    fs::rename(source_dir, dest_dir).map_err(|e| {
        AppError::new(
            ErrorKind::Internal,
            format!("Failed to move album directory: {e}"),
        )
    })
}

/// Test-only seam: when set to a non-negative index `k`, `apply_dir_move_plans`
/// returns an error at plan `k` without committing, simulating a failure mid-apply.
#[cfg(test)]
pub(crate) static DIR_MOVE_FAIL_AT: std::sync::atomic::AtomicIsize =
    std::sync::atomic::AtomicIsize::new(-1);

/// A single planned path rewrite produced by collecting the records whose
/// path lives under a moved directory. Built first (read-only) so the
/// apply step can commit every rewrite in one transaction.
#[derive(Clone, Debug)]
pub(crate) struct DirMovePlan {
    /// Original location to remove from `ASSET_BY_PATH`.
    pub old_location: crate::storage::asset_path::AssetLocation,
    /// New location to insert into `ASSET_BY_PATH`.
    pub new_location: crate::storage::asset_path::AssetLocation,
    /// Updated `AssetRecord` (path rewritten) to store under `ASSET_BY_ID`.
    pub record: AssetRecord,
}

/// Whether a move changes owner: both locations are personal and belong to
/// different users. Global ↔ personal moves are allowed (the write gate still
/// decides whether the caller may write both); a move between two users'
/// personal trees is refused so a rename can never transfer ownership.
pub(crate) fn is_cross_owner(
    source: &crate::storage::asset_path::AssetLocation,
    dest: &crate::storage::asset_path::AssetLocation,
) -> bool {
    use crate::storage::asset_path::AssetRoot;
    matches!(
        (&source.root, &dest.root),
        (AssetRoot::Personal { owner: a }, AssetRoot::Personal { owner: b }) if a != b
    )
}

/// Collect the set of `DirMovePlan`s for every asset whose path is `source_dir`
/// or a descendant of it. Uses the bounded decode scan
/// (`asset_store::list_asset_paths_under`) instead of a full-table scan.
///
/// Within a root a directory move rewrites `rel` only; a global ↔ personal
/// move also rewrites `root` (ownership transfer permitted by the write gate),
/// and the asset ids are preserved. A move between two users' personal roots
/// is refused.
pub(crate) fn collect_dir_move_plans(
    source_dir: &Path,
    dest_dir: &Path,
) -> Result<Vec<DirMovePlan>, AppError> {
    use crate::storage::asset_path::AssetLocation;
    use crate::storage::asset_store;

    let source_location = AssetLocation::from_absolute(source_dir).map_err(|_| {
        AppError::new(
            ErrorKind::InvalidInput,
            "Source directory is outside the configured roots",
        )
    })?;
    let dest_location = AssetLocation::from_absolute(dest_dir).map_err(|_| {
        AppError::new(
            ErrorKind::InvalidInput,
            "Destination directory is outside the configured roots",
        )
    })?;
    if is_cross_owner(&source_location, &dest_location) {
        return Err(AppError::new(
            ErrorKind::PermissionDenied,
            "Cannot move across owners",
        ));
    }

    let pairs =
        asset_store::list_asset_paths_under(&source_dir.to_string_lossy()).or_raise(|| {
            (
                ErrorKind::Database,
                "Failed to list asset paths under source",
            )
        })?;

    let mut plans = Vec::with_capacity(pairs.len());
    for (old_path, asset_id) in pairs {
        let old_location = AssetLocation::from_absolute(Path::new(&old_path)).map_err(|_| {
            AppError::new(
                ErrorKind::Internal,
                format!("asset path not under a root: {old_path}"),
            )
        })?;
        let suffix = old_location
            .rel
            .strip_prefix(&source_location.rel)
            .ok_or_else(|| {
                AppError::new(
                    ErrorKind::Internal,
                    format!("asset path not under source dir: {old_path}"),
                )
            })?;
        let suffix = suffix.strip_prefix('/').unwrap_or(suffix);
        let new_rel = if suffix.is_empty() {
            dest_location.rel.clone()
        } else if dest_location.rel.is_empty() {
            suffix.to_string()
        } else {
            format!("{}/{}", dest_location.rel, suffix)
        };
        let new_location = AssetLocation {
            root: dest_location.root.clone(),
            rel: new_rel,
        };

        let record = asset_store::get_asset_by_id(asset_id.as_ref())
            .or_raise(|| (ErrorKind::Database, "Failed to read asset record"))?
            .ok_or_else(|| {
                AppError::new(
                    ErrorKind::InvalidInput,
                    format!("Asset not found: {asset_id}"),
                )
            })?;

        let mut updated = record;
        updated.path.clone_from(&new_location.rel);
        updated.root = new_location.root.clone();

        plans.push(DirMovePlan {
            old_location,
            new_location,
            record: updated,
        });
    }

    Ok(plans)
}

/// Context for dirty-marking albums while applying a directory move's path
/// rewrites, all inside the same write transaction.
#[derive(Clone, Debug)]
pub(crate) struct DirMoveAlbumContext {
    pub moved_album: ArrayString<64>,
    pub target_album: ArrayString<64>,
    pub old_parent: Option<ArrayString<64>>,
}

/// Apply every plan in `plans` in a single write transaction. A failure on any
/// plan aborts the whole transaction (the dropped `txn` rolls back), so no
/// partial prefix rewrite is ever committed. On success all path-map removes/
/// inserts and record path updates land together.
#[quint::operation("OP-5")]
#[allow(warnings)]
pub(crate) fn apply_dir_move_plans(plans: &[DirMovePlan]) -> Result<(), AppError> {
    apply_dir_move_plans_with_albums(plans, None)
}

/// Like [`apply_dir_move_plans`], but additionally applies album-membership
/// deltas and dirty-marks for the affected albums inside the same transaction.
#[quint::operation("OP-5")]
#[allow(warnings, clippy::too_many_lines)]
pub(crate) fn apply_dir_move_plans_with_albums(
    plans: &[DirMovePlan],
    ctx: Option<DirMoveAlbumContext>,
) -> Result<(), AppError> {
    use crate::storage::asset_store::{self, AlbumDelta};
    use crate::storage::db::{ASSET_BY_ID, ASSET_BY_PATH, TREE};

    #[cfg(test)]
    let fail_at: isize = DIR_MOVE_FAIL_AT.load(std::sync::atomic::Ordering::SeqCst);
    #[cfg(not(test))]
    let fail_at: isize = -1;
    let _ = fail_at;

    // Precondition: no destination held a file before the move. The request
    // paths enforce it with their pre-rename `exists()` checks (Skip/Rename);
    // the watcher relies on rename(2) semantics. A post-hoc existence check
    // here would reject legitimate moves, because after the rename the moved
    // member files do exist at their destination paths.
    let txn = TREE
        .in_disk
        .begin_write()
        .or_raise(|| (ErrorKind::Database, "Failed to begin write transaction"))?;
    {
        // Destination paths are file-absent (the rename target did not exist),
        // so a row still mapped at a new path is a ghost. Retract each before
        // the rewrite overwrites its only path reference. The retraction runs
        // in the same transaction as the prefix rewrite.
        //
        // Order: non-album (member/media) rows first, album containers last,
        // so a member retraction's album aggregate delta still sees the
        // displaced album record. Path rewrites below keep their original
        // plan order.
        let retract_non_album: Vec<&DirMovePlan> = plans
            .iter()
            .filter(|p| p.record.kind != crate::model::asset::AssetKind::Album)
            .collect();
        let retract_album: Vec<&DirMovePlan> = plans
            .iter()
            .filter(|p| p.record.kind == crate::model::asset::AssetKind::Album)
            .collect();
        for plan in retract_non_album
            .into_iter()
            .chain(retract_album.into_iter())
        {
            let new_key = plan
                .new_location
                .encode_key()
                .or_raise(|| (ErrorKind::Database, "Failed to encode new location"))?;
            crate::storage::asset_store::retract_overwritten_mapping(
                &txn,
                new_key.as_str(),
                &plan.record.asset_id,
            )
            .or_raise(|| {
                (
                    ErrorKind::Database,
                    "Failed to retract mapping overwritten by dir move",
                )
            })?;
        }

        let mut path_table = txn
            .open_table(ASSET_BY_PATH)
            .or_raise(|| (ErrorKind::Database, "Failed to open ASSET_BY_PATH"))?;
        let mut id_table = txn
            .open_table(ASSET_BY_ID)
            .or_raise(|| (ErrorKind::Database, "Failed to open ASSET_BY_ID"))?;

        for (i, plan) in plans.iter().enumerate() {
            let _ = i;
            #[cfg(test)]
            if fail_at >= 0 && i.cast_signed() == fail_at {
                return Err(AppError::new(
                    ErrorKind::Database,
                    format!("injected failure at plan {i}"),
                ));
            }

            let old_key = plan
                .old_location
                .encode_key()
                .or_raise(|| (ErrorKind::Database, "Failed to encode old location"))?;
            let new_key = plan
                .new_location
                .encode_key()
                .or_raise(|| (ErrorKind::Database, "Failed to encode new location"))?;
            path_table
                .remove(old_key.as_str())
                .or_raise(|| (ErrorKind::Database, "Failed to remove old path mapping"))?;
            path_table
                .insert(new_key.as_str(), &*plan.record.asset_id)
                .or_raise(|| (ErrorKind::Database, "Failed to add new path mapping"))?;

            let json = serde_json::to_string(&plan.record)
                .or_raise(|| (ErrorKind::Serialization, "Failed to serialize AssetRecord"))?;
            id_table
                .insert(&*plan.record.asset_id, json.as_str())
                .or_raise(|| (ErrorKind::Database, "Failed to update asset record"))?;
        }

        drop(path_table);
        drop(id_table);

        // Dirty marks for affected albums, same txn. NOTE: sub-albums are
        // not members of their parents in ASSET_BY_ALBUM (membership is
        // direct media only; the parent_album relation is path-derived at
        // query time), so a cross-parent move must not add or remove member
        // rows — only the dirty flags. The moved album itself is marked
        // dirty (cover fallback may change with its new path).
        if let Some(ctx) = ctx {
            let moved = ctx.moved_album;
            let target = ctx.target_album;
            let old_parent = ctx.old_parent;

            // Dirty-mark the old and new parents (deduplicated when same).
            let mut dirty_parents = Vec::new();
            if let Some(old) = old_parent {
                if old != target {
                    dirty_parents.push(old);
                }
            }
            dirty_parents.push(target);
            for parent in dirty_parents {
                asset_store::apply_album_delta(
                    &txn,
                    parent.as_str(),
                    AlbumDelta {
                        count_delta: 0,
                        size_delta: 0,
                        member: None,
                        is_add: false,
                        member_timestamp: None,
                        member_size_override: None,
                        is_update: false,
                    },
                )
                .or_raise(|| {
                    (
                        ErrorKind::Database,
                        "Failed to mark parent album dirty after dir move",
                    )
                })?;
            }

            // Mark the moved album itself dirty (cover fallback may change).
            asset_store::apply_album_delta(
                &txn,
                moved.as_str(),
                AlbumDelta {
                    count_delta: 0,
                    size_delta: 0,
                    member: None,
                    is_add: false,
                    member_timestamp: None,
                    member_size_override: None,
                    is_update: false,
                },
            )
            .or_raise(|| (ErrorKind::Database, "Failed to mark moved album dirty"))?;
        }
    }

    // Injection seam after path+dirty work? Keep existing semantics: injected
    // failure at plan index returns before commit. Additional injection points
    // are not required.
    txn.commit()
        .or_raise(|| (ErrorKind::Database, "Failed to commit dir move"))?;

    Ok(())
}

/// Update asset tables after a directory move.
/// For each asset whose path starts with `source_dir`, update it
/// to the corresponding path under `dest_dir`. Collects all planned rewrites
/// first, then applies them in a single write transaction (atomic).
pub(crate) fn update_asset_tables_after_dir_move(
    source_dir: &Path,
    dest_dir: &Path,
) -> Result<(), AppError> {
    let plans = collect_dir_move_plans(source_dir, dest_dir)?;
    apply_dir_move_plans(&plans)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Path-primary request contract: `assetId` identifies the one physical
    /// file (resolved server-side via its path). There is no
    /// caller-supplied `alias` path in the body, and `onConflict` remains
    /// required with no default.
    #[test]
    fn assign_album_data_schema_is_path_primary() {
        let spec: serde_json::Value = serde_json::from_str(&crate::openapi::generate_json())
            .expect("generated OpenAPI must be valid JSON");
        let schema = &spec["components"]["schemas"]["AssignAlbumData"];
        let properties = schema["properties"]
            .as_object()
            .expect("AssignAlbumData must declare properties");

        assert!(
            !properties.contains_key("alias"),
            "alias must not appear in AssignAlbumData; asset_id resolves the path"
        );

        let mut required: Vec<&str> = schema["required"]
            .as_array()
            .expect("AssignAlbumData must declare required fields")
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        required.sort_unstable();
        assert_eq!(required, ["albumId", "assetId", "onConflict"]);
    }

    /// The path-primary body (assetId + albumId + onConflict, no alias)
    /// deserializes into the handler's request type.
    #[test]
    fn assign_album_data_deserializes_without_alias() {
        let data: AssignAlbumData = serde_json::from_str(
            r#"{"assetId":"asset-1","albumId":"album-1","onConflict":"rename"}"#,
        )
        .expect("path-primary body without alias must deserialize");
        assert_eq!(&*data.asset_id, "asset-1");
        assert_eq!(&*data.album_id, "album-1");
        assert_eq!(data.on_conflict, OnConflict::Rename);
    }

    /// A legacy body that still carries `alias` is rejected: the field is
    /// not part of the path-primary contract, and backward compatibility
    /// with the multi-alias request shape is not a goal.
    #[test]
    fn assign_album_data_rejects_legacy_alias_field() {
        let err = serde_json::from_str::<AssignAlbumData>(
            r#"{"assetId":"asset-1","albumId":"album-1","onConflict":"rename","alias":"/old/path.jpg"}"#,
        )
        .expect_err("legacy alias field must be rejected");
        assert!(
            err.to_string().contains("alias"),
            "rejection must name the unknown field: {err}"
        );
    }

    /// Public-contract polish: a single-line summary (multi-line summaries
    /// become invalid HTML anchors in the generated reference), a real tag,
    /// and docs on the conflict enum and the destination field.
    #[test]
    fn assign_album_openapi_summary_tag_and_field_docs() {
        let spec: serde_json::Value = serde_json::from_str(&crate::openapi::generate_json())
            .expect("generated OpenAPI must be valid JSON");

        let op = &spec["paths"]["/put/assign_album"]["put"];
        let tags = op["tags"].as_array().expect("assign must declare tags");
        assert!(
            tags.iter().any(|t| t == "albums"),
            "assign_album must be tagged `albums`: {tags:?}"
        );
        let summary = op["summary"].as_str().expect("assign must have a summary");
        assert!(
            !summary.contains('\n'),
            "summary must be a single line (raw newlines break reference anchors): {summary:?}"
        );

        let on_conflict_desc = spec["components"]["schemas"]["OnConflict"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            !on_conflict_desc.is_empty(),
            "OnConflict must describe the skip/rename semantics"
        );

        let album_id_desc = spec["components"]["schemas"]["AssignAlbumData"]["properties"]
            ["albumId"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            !album_id_desc.is_empty(),
            "AssignAlbumData.albumId must be documented"
        );
    }

    /// The per-asset move writes `ASSET_BY_ID` and then `ASSET_BY_PATH` in
    /// separate transactions. This test constructs the torn window directly
    /// (filesystem move + id-table write, path rewrite not yet landed), then
    /// runs the next scan's flush and the sweep: the stale source path is
    /// pruned and every remaining path key resolves to a record naming that
    /// path. It pins OP-4's `aspectsN5SplitWindowTest` heal half. Honest
    /// limit: `move_asset_into_album` has no failure-injection seam, so the
    /// window is built by hand; and the heal allocates a new asset id for the
    /// moved file (N5 identity loss on a mid-move crash remains open) — only
    /// cross-table coherence is restored.
    #[test]
    fn move_split_window_scan_and_sweep_heal_cross_table() {
        use crate::model::abstract_data::AbstractData;
        use crate::process::hash::blake3_hasher;
        use crate::storage::asset_store;
        use crate::tasks::batcher::flush_tree::{flush_tables, sweep_remove_batch};
        use crate::tests::bootstrap;
        use snapfab::{PhotoSpec, generate_batch};
        use std::fs::File;

        let _guard = bootstrap::lock();
        let _ = &*bootstrap::TEST_ENV;
        bootstrap::reset_backend_state();

        let root = bootstrap::test_image_home();
        let src_dir = root.join("move_window/a");
        let dst_dir = root.join("move_window/b");
        std::fs::create_dir_all(&src_dir).expect("create source dir");
        std::fs::create_dir_all(&dst_dir).expect("create destination dir");
        let source = src_dir.join("photo.jpg");
        let dest = dst_dir.join("photo.jpg");
        generate_batch(&[PhotoSpec {
            output: Some(source.to_string_lossy().into_owned()),
            format: Some("jpeg".into()),
            width: Some(4),
            height: Some(4),
            tags: None,
            exif_date: None,
            minimal: false,
        }])
        .expect("generate move-window photo");

        let hash = blake3_hasher(File::open(&source).expect("open source")).expect("hash source");
        flush_tables(
            &[AbstractData::new(&source, hash).expect("build source data")],
            &[],
        )
        .expect("flush tables");
        let old_id = asset_store::get_asset_id_by_path(&source.to_string_lossy())
            .expect("read source path")
            .expect("source row exists");

        // The move's filesystem half plus the ASSET_BY_ID write, before the
        // ASSET_BY_PATH rewrite: the exact N5 split window.
        std::fs::rename(&source, &dest).expect("move file");
        let mut moved = asset_store::get_asset_by_id(old_id.as_str())
            .expect("read moved record")
            .expect("moved record exists");
        moved.path = dest.to_string_lossy().into_owned();
        asset_store::put_asset_by_id(&moved).expect("id-table write");
        assert_eq!(
            asset_store::get_asset_id_by_path(&source.to_string_lossy())
                .expect("read stale source mapping"),
            Some(old_id),
            "window premise: the source path mapping still exists"
        );
        assert!(
            asset_store::get_asset_id_by_path(&dest.to_string_lossy())
                .expect("read destination mapping")
                .is_none(),
            "window premise: the destination has no path mapping yet"
        );

        // The next scan flushes the file at its new path, then the sweep
        // prunes the stale source entry.
        flush_tables(
            &[AbstractData::new(&dest, hash).expect("build destination data")],
            &[],
        )
        .expect("flush tables");
        sweep_remove_batch(std::slice::from_ref(&source)).expect("sweep remove batch");

        let new_id = asset_store::get_asset_id_by_path(&dest.to_string_lossy())
            .expect("read destination path")
            .expect("destination row exists");
        let new_record = asset_store::get_asset_by_id(new_id.as_str())
            .expect("read destination record")
            .expect("destination record exists");
        assert_eq!(
            new_record.absolute_path().ok(),
            Some(dest.clone()),
            "destination mapping must point at a record naming the destination"
        );
        assert!(
            asset_store::get_asset_id_by_path(&source.to_string_lossy())
                .expect("read swept source mapping")
                .is_none(),
            "the sweep must remove the stale source mapping"
        );
        assert!(
            asset_store::get_asset_by_id(old_id.as_str())
                .expect("read stale record")
                .is_none(),
            "the sweep must remove the split record once its mapping is stale"
        );

        // No path key may point at a missing record or a record describing
        // another path.
        let rows = asset_store::list_asset_paths_under(&root.to_string_lossy())
            .expect("list path rows under root");
        for (path, id) in rows {
            let record = asset_store::get_asset_by_id(id.as_str())
                .expect("read mapped record")
                .unwrap_or_else(|| panic!("path mapping {path} points at a missing record"));
            assert_eq!(
                record
                    .absolute_path()
                    .ok()
                    .map(|p| p.to_string_lossy().into_owned()),
                Some(path.clone()),
                "path mapping {path} and record path must agree"
            );
        }

        std::fs::remove_dir_all(root.join("move_window")).ok();
        bootstrap::reset_backend_state();
    }

    #[test]
    fn update_asset_tables_after_dir_move_preserves_asset_id() {
        use crate::model::asset::{AssetKind, AssetRecord};
        use crate::storage::asset_store;
        use crate::storage::db::{ASSET_BY_ID, ASSET_BY_PATH};
        use crate::tests::bootstrap;
        use redb::ReadableTable;

        let _guard = bootstrap::lock();
        let _ = &*bootstrap::TEST_ENV;

        // Ensure tables exist.
        let txn = crate::storage::db::TREE
            .in_disk
            .begin_write()
            .expect("begin write txn for table creation");
        txn.open_table(ASSET_BY_PATH).expect("create ASSET_BY_PATH");
        txn.open_table(ASSET_BY_ID).expect("create ASSET_BY_ID");
        txn.commit().expect("commit table creation");

        // Clear both tables.
        for table_def in [ASSET_BY_PATH, ASSET_BY_ID] {
            let txn = crate::storage::db::TREE
                .in_disk
                .begin_write()
                .expect("begin write for clear");
            {
                let t = txn.open_table(table_def).expect("open table for clear");
                let keys: Vec<String> = t
                    .iter()
                    .expect("iterate")
                    .filter_map(|r| r.ok().map(|(k, _)| k.value().to_string()))
                    .collect();
                drop(t);
                let mut t = txn.open_table(table_def).expect("reopen table for clear");
                for key in &keys {
                    t.remove(key.as_str()).expect("remove key");
                }
            }
            txn.commit().expect("commit clear");
        }

        let image_home = bootstrap::test_image_home();
        let src_dir = image_home.join("dir_move_src");
        let dst_dir = image_home.join("dir_move_dst");
        std::fs::create_dir_all(&src_dir).expect("create source dir");
        let source = src_dir.join("photo.jpg");
        let dest = dst_dir.join("photo.jpg");
        let source_location =
            crate::storage::asset_path::AssetLocation::from_absolute(&source).expect("source loc");
        let dest_location =
            crate::storage::asset_path::AssetLocation::from_absolute(&dest).expect("dest loc");

        let record = AssetRecord::new_media(
            AssetKind::Image,
            source_location.clone(),
            None,
            10,
            "jpg".into(),
            0,
        );
        let id = record.asset_id;
        asset_store::insert_asset(&record).expect("insert test asset");

        super::update_asset_tables_after_dir_move(&src_dir, &dst_dir).expect("dir move rewrite");

        assert!(
            asset_store::get_asset_id_by_location(&source_location)
                .expect("read old path")
                .is_none(),
            "old path mapping must be removed"
        );
        assert_eq!(
            asset_store::get_asset_id_by_location(&dest_location).expect("read new path"),
            Some(id),
            "new path mapping must carry the same asset id"
        );
        let updated = asset_store::get_asset_by_id(id.as_ref())
            .expect("read record")
            .expect("record present");
        assert_eq!(updated.asset_id, id, "asset id must be preserved");
        assert_eq!(
            updated.path, dest_location.rel,
            "path must be rewritten to the destination rel"
        );

        // Cleanup.
        for table_def in [ASSET_BY_PATH, ASSET_BY_ID] {
            let txn = crate::storage::db::TREE
                .in_disk
                .begin_write()
                .expect("begin write for cleanup");
            {
                let t = txn.open_table(table_def).expect("open table for cleanup");
                let keys: Vec<String> = t
                    .iter()
                    .expect("iterate")
                    .filter_map(|r| r.ok().map(|(k, _)| k.value().to_string()))
                    .collect();
                drop(t);
                let mut t = txn.open_table(table_def).expect("reopen table for cleanup");
                for key in &keys {
                    t.remove(key.as_str()).expect("remove key");
                }
            }
            txn.commit().expect("commit cleanup");
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn update_asset_tables_after_dir_move_is_all_or_nothing() {
        use crate::model::asset::{AssetKind, AssetRecord};
        use crate::storage::asset_store;
        use crate::storage::db::{ASSET_BY_ID, ASSET_BY_PATH};
        use crate::tests::bootstrap;
        use redb::ReadableTable;
        use std::sync::atomic::Ordering;

        let _guard = bootstrap::lock();
        let _ = &*bootstrap::TEST_ENV;

        // Ensure tables exist.
        let txn = crate::storage::db::TREE
            .in_disk
            .begin_write()
            .expect("begin write txn for table creation");
        txn.open_table(ASSET_BY_PATH).expect("create ASSET_BY_PATH");
        txn.open_table(ASSET_BY_ID).expect("create ASSET_BY_ID");
        txn.commit().expect("commit table creation");

        // Clear both tables.
        for table_def in [ASSET_BY_PATH, ASSET_BY_ID] {
            let txn = crate::storage::db::TREE
                .in_disk
                .begin_write()
                .expect("begin write for clear");
            {
                let t = txn.open_table(table_def).expect("open table for clear");
                let keys: Vec<String> = t
                    .iter()
                    .expect("iterate")
                    .filter_map(|r| r.ok().map(|(k, _)| k.value().to_string()))
                    .collect();
                drop(t);
                let mut t = txn.open_table(table_def).expect("reopen table for clear");
                for key in &keys {
                    t.remove(key.as_str()).expect("remove key");
                }
            }
            txn.commit().expect("commit clear");
        }

        let image_home = bootstrap::test_image_home();
        let src_dir = image_home.join("dir_move_atomic_src");
        let dst_dir = image_home.join("dir_move_atomic_dst");
        std::fs::create_dir_all(&src_dir).expect("create source dir");
        let (src, dst) = (src_dir.as_path(), dst_dir.as_path());

        let mut ids = Vec::new();
        for i in 0..3 {
            let location = crate::storage::asset_path::AssetLocation::from_absolute(
                &src_dir.join(format!("photo{i}.jpg")),
            )
            .expect("source location");
            let record =
                AssetRecord::new_media(AssetKind::Image, location, None, 10, "jpg".into(), 0);
            ids.push(record.asset_id);
            asset_store::insert_asset(&record).expect("insert test asset");
        }

        let plans = super::collect_dir_move_plans(src, dst).expect("collect plans");
        assert_eq!(plans.len(), 3);

        // Inject a failure at plan index 1.
        super::DIR_MOVE_FAIL_AT.store(1, Ordering::SeqCst);
        let res = super::apply_dir_move_plans(&plans);
        super::DIR_MOVE_FAIL_AT.store(-1, Ordering::SeqCst);
        assert!(res.is_err(), "apply must fail when a plan fails");

        // All-or-nothing: old prefix fully intact, no new-prefix rows.
        for i in 0..3 {
            let old = crate::storage::asset_path::AssetLocation::from_absolute(
                &src_dir.join(format!("photo{i}.jpg")),
            )
            .expect("source location");
            assert!(
                asset_store::get_asset_id_by_location(&old)
                    .expect("read old path")
                    .is_some(),
                "old path must remain: {}",
                old.rel
            );
        }
        let new_rows =
            asset_store::list_asset_paths_under(&dst.to_string_lossy()).expect("list new");
        assert!(
            new_rows.is_empty(),
            "no new-prefix rows must exist: {new_rows:?}"
        );
        for id in &ids {
            let rec = asset_store::get_asset_by_id(id.as_ref())
                .expect("read record")
                .expect("record present");
            assert!(
                rec.absolute_path().is_ok_and(|p| p.starts_with(&src_dir)),
                "record path unchanged: {}",
                rec.path
            );
        }

        // Cleanup.
        for table_def in [ASSET_BY_PATH, ASSET_BY_ID] {
            let txn = crate::storage::db::TREE
                .in_disk
                .begin_write()
                .expect("begin write for cleanup");
            {
                let t = txn.open_table(table_def).expect("open table for cleanup");
                let keys: Vec<String> = t
                    .iter()
                    .expect("iterate")
                    .filter_map(|r| r.ok().map(|(k, _)| k.value().to_string()))
                    .collect();
                drop(t);
                let mut t = txn.open_table(table_def).expect("reopen table for cleanup");
                for key in &keys {
                    t.remove(key.as_str()).expect("remove key");
                }
            }
            txn.commit().expect("commit cleanup");
        }
    }

    fn read_metadata_payload(
        asset_id: &str,
    ) -> Option<crate::model::metadata_record::MetadataRecord> {
        let txn = crate::storage::db::TREE
            .in_disk
            .begin_read()
            .expect("begin read txn for metadata");
        let table = txn
            .open_table(crate::storage::db::METADATA_TABLE)
            .expect("open METADATA_TABLE");
        table.get(asset_id).ok().flatten().map(|g| g.value())
    }

    #[test]
    fn move_preserves_destination_sidecar_and_removes_source_sidecar() {
        use crate::tests::bootstrap::{lock, setup_image_home, test_image_home};
        use crate::tests::fixtures::auth_cookie;
        use crate::tests::fixtures::authz::create_album;
        use rocket::http::{ContentType, Status};
        use serde_json::json;

        let _guard = lock();
        let client = setup_image_home();
        let (source_album_id, asset_id) = create_album(&client, "/writes/photo.jpg");

        let resp = client
            .post("/post/create_dir_album")
            .cookie(auth_cookie(&client))
            .header(ContentType::JSON)
            .body(json!({ "parentAlbumId": source_album_id, "name": "dest" }).to_string())
            .dispatch();
        assert_eq!(resp.status(), Status::Ok, "create dest album: {resp:?}");
        let target_album_id = resp.into_string().expect("album id").trim().to_string();

        let image_home = test_image_home();
        let source_dir = image_home.join("writes");
        let dest_dir = image_home.join("writes/dest");
        let source_photo = source_dir.join("photo.jpg");
        let source_sidecar = source_dir.join("photo.xmp");
        let dest_photo = dest_dir.join("photo.jpg");
        let dest_sidecar = dest_dir.join("photo.xmp");

        let sidecar_bytes = b"<xmp>tags/rating</xmp>";
        std::fs::write(&source_sidecar, sidecar_bytes).expect("write source sidecar");

        let before_payload = read_metadata_payload(&asset_id);

        let resp = client
            .put("/put/assign_album")
            .cookie(auth_cookie(&client))
            .header(ContentType::JSON)
            .body(
                json!({
                    "assetId": asset_id,
                    "albumId": target_album_id,
                    "onConflict": "rename"
                })
                .to_string(),
            )
            .dispatch();
        assert_eq!(resp.status(), Status::Ok, "assign: {resp:?}");

        assert!(dest_photo.exists(), "destination asset must exist");
        assert!(!source_photo.exists(), "source asset must be gone");
        assert!(dest_sidecar.exists(), "destination sidecar must exist");
        assert!(!source_sidecar.exists(), "source sidecar must be gone");
        assert_eq!(
            std::fs::read(&dest_sidecar).expect("read dest sidecar"),
            sidecar_bytes,
            "destination sidecar bytes must match"
        );

        let after_payload = read_metadata_payload(&asset_id);
        assert_eq!(
            before_payload, after_payload,
            "metadata payload must be undisturbed by a successful move"
        );

        std::fs::remove_dir_all(image_home.join("writes")).ok();
        crate::tests::bootstrap::reset_backend_state();
    }

    #[test]
    fn move_crash_heal_reindexes_from_destination_sidecar() {
        // Construct the crash residue directly: file + sidecar present at
        // destination, DB left in the torn state (id table updated to dest
        // path, path mapping still stale at source). Then drive a rescan/scan
        // apply of the destination dir and assert the healed row's metadata
        // payload carries the sidecar's user metadata.
        use crate::model::abstract_data::AbstractData;
        use crate::process::hash::blake3_hasher;
        use crate::storage::asset_store;
        use crate::tasks::batcher::flush_tree::{flush_tables, sweep_remove_batch};
        use crate::tests::bootstrap::{lock, reset_backend_state, test_image_home};
        use snapfab::{PhotoSpec, generate_batch};
        use std::fs::File;

        let _guard = lock();
        let _ = &*crate::tests::bootstrap::TEST_ENV;
        reset_backend_state();

        let root = test_image_home();
        let src_dir = root.join("move_crash/a");
        let dst_dir = root.join("move_crash/b");
        std::fs::create_dir_all(&src_dir).expect("create source dir");
        std::fs::create_dir_all(&dst_dir).expect("create destination dir");
        let source = src_dir.join("photo.jpg");
        let dest = dst_dir.join("photo.jpg");
        let dest_sidecar = dst_dir.join("photo.xmp");

        generate_batch(&[PhotoSpec {
            output: Some(source.to_string_lossy().into_owned()),
            format: Some("jpeg".into()),
            width: Some(4),
            height: Some(4),
            tags: None,
            exif_date: None,
            minimal: false,
        }])
        .expect("generate photo");

        // Seed a sidecar carrying user metadata (tags/rating) at the destination,
        // mirroring copy-before-rename. A valid XMP packet so the scanner's
        // sidecar read yields non-default metadata.
        let sidecar_bytes = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
<rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:xmp="http://ns.adobe.com/xap/1.0/">
<dc:subject><rdf:Bag><rdf:li>heal-tag</rdf:li></rdf:Bag></dc:subject>
<xmp:Rating>5</xmp:Rating>
</rdf:Description>
</rdf:RDF>
</x:xmpmeta>"#;
        std::fs::write(&dest_sidecar, sidecar_bytes).expect("write dest sidecar");

        let hash = blake3_hasher(File::open(&source).expect("open source")).expect("hash source");
        // Index the source first (no sidecar metadata on source).
        let src_data = AbstractData::new(&source, hash).expect("build source data");
        std::fs::rename(&source, &dest).expect("move file");

        // Destination AbstractData carries the sidecar's user metadata (as a
        // scan would read it from the .xmp).
        let xmp = crate::process::xmp::extract_xmp_data_from_file(&dest);
        assert!(!xmp.tags.is_empty(), "sidecar must yield tags");
        let mut dest_data = AbstractData::new(&dest, hash).expect("build dest data");
        if let AbstractData::Image(img) = &mut dest_data {
            img.object.tags = xmp.tags.clone();
            img.object.rating = xmp.rating;
        }

        // Torn DB state: id table updated to dest path, path mapping still at
        // source (the N5 split window).
        flush_tables(&[src_data], &[]).expect("flush tables");
        let old_id = asset_store::get_asset_id_by_path(&source.to_string_lossy())
            .expect("read source path")
            .expect("source row exists");
        let mut moved = asset_store::get_asset_by_id(old_id.as_str())
            .expect("read moved record")
            .expect("moved record exists");
        moved.path = dest.to_string_lossy().into_owned();
        asset_store::put_asset_by_id(&moved).expect("id-table write");

        // Drive a rescan of the destination: flush the destination file, then
        // sweep the stale source mapping.
        flush_tables(&[dest_data], &[]).expect("flush tables");
        sweep_remove_batch(std::slice::from_ref(&source)).expect("sweep remove batch");

        // Healed row at destination must carry the sidecar's user metadata.
        let new_id = asset_store::get_asset_id_by_path(&dest.to_string_lossy())
            .expect("read dest path")
            .expect("dest row exists after heal");
        let new_record = asset_store::get_asset_by_id(new_id.as_str())
            .expect("read dest record")
            .expect("dest record present");
        assert_eq!(new_record.absolute_path().ok(), Some(dest.clone()));

        let txn = crate::storage::db::TREE
            .in_disk
            .begin_read()
            .expect("begin read");
        let table = txn
            .open_table(crate::storage::db::METADATA_TABLE)
            .expect("open meta");
        let payload = table
            .get(new_id.as_str())
            .expect("read payload")
            .expect("payload present")
            .value();
        match payload {
            crate::model::metadata_record::MetadataRecord::Image(p) => {
                assert!(!p.tags.is_empty(), "healed payload tags must be non-empty");
                assert_eq!(
                    p.rating,
                    Some(5),
                    "healed payload rating must come from sidecar"
                );
            }
            _ => panic!("expected image payload"),
        }

        drop(txn);
        std::fs::remove_dir_all(root.join("move_crash")).ok();
        reset_backend_state();
    }

    /// A directory move rewrites paths only: membership is keyed by `album_id`,
    /// so the member row and aggregates must be untouched and remain exact.
    #[test]
    fn dir_move_preserves_album_membership_and_aggregates() {
        use crate::model::abstract_data::AbstractData;
        use crate::process::hash::blake3_hasher;
        use crate::storage::asset_store;
        use crate::tests::bootstrap::{
            TEST_ENV, album_member_ids, assert_album_aggregates_exact, lock, read_album_payload,
            reset_backend_state, test_image_home,
        };
        use std::fs::File;

        let _guard = lock();
        let _ = &*TEST_ENV;
        reset_backend_state();

        let root = test_image_home().join("dir_move_membership");
        let src = root.join("album");
        let dst = root.join("moved");
        std::fs::create_dir_all(&src).expect("create album dir");
        let album_id =
            crate::process::dir_album::get_or_create_dir_album(src.clone()).expect("create album");

        let path = src.join("photo.jpg");
        snapfab::generate_batch(&[snapfab::PhotoSpec {
            output: Some(path.to_string_lossy().into_owned()),
            format: Some("jpeg".into()),
            width: Some(8),
            height: Some(8),
            tags: None,
            exif_date: None,
            minimal: false,
        }])
        .expect("generate photo");
        let hash = blake3_hasher(File::open(&path).expect("open photo")).expect("hash photo");
        let mut data = AbstractData::new(&path, hash).expect("build photo data");
        data.set_album(Some(album_id));
        crate::tasks::batcher::flush_tree::flush_tables(&[data], &[]).expect("flush album member");

        let member_id = asset_store::get_asset_id_by_path(&path.to_string_lossy())
            .expect("read member path")
            .expect("member path exists");
        assert_eq!(
            album_member_ids(album_id.as_str()),
            vec![member_id.to_string()]
        );

        std::fs::rename(&src, &dst).expect("move album directory");
        let plans = collect_dir_move_plans(&src, &dst).expect("collect dir move plans");
        apply_dir_move_plans(&plans).expect("apply dir move plans");

        let moved = asset_store::get_asset_by_id(member_id.as_str())
            .expect("read moved member")
            .expect("moved member exists");
        assert!(
            moved.absolute_path().is_ok_and(|p| p.starts_with(&dst)),
            "record path must live under the destination: {}",
            moved.path
        );
        assert_eq!(
            album_member_ids(album_id.as_str()),
            vec![member_id.to_string()],
            "a path-only move must not re-key the member row"
        );
        let payload = read_album_payload(album_id.as_str());
        assert_eq!(payload.item_count, 1);
        assert_album_aggregates_exact(album_id.as_str());

        std::fs::remove_dir_all(&root).ok();
        reset_backend_state();
    }

    #[test]
    fn cross_parent_album_move_marks_dirty_without_changing_membership() {
        use crate::model::abstract_data::AbstractData;
        use crate::process::hash::blake3_hasher;
        use crate::storage::asset_store;
        use crate::tests::bootstrap::{
            TEST_ENV, album_member_ids, assert_album_aggregates_exact, lock, read_album_payload,
            reset_backend_state, test_image_home,
        };
        use std::fs::File;

        let _guard = lock();
        let _ = &*TEST_ENV;
        reset_backend_state();

        let root = test_image_home().join("cross_parent_move");
        let dir_a = root.join("a");
        let dir_b = root.join("b");
        std::fs::create_dir_all(&dir_a).expect("create album dir a");
        std::fs::create_dir_all(&dir_b).expect("create album dir b");
        let album_a =
            crate::process::dir_album::get_or_create_dir_album(dir_a.clone()).expect("album a");
        let album_b =
            crate::process::dir_album::get_or_create_dir_album(dir_b.clone()).expect("album b");

        for (dir, name, album) in [(&dir_a, "a.jpg", album_a), (&dir_b, "b.jpg", album_b)] {
            let path = dir.join(name);
            snapfab::generate_batch(&[snapfab::PhotoSpec {
                output: Some(path.to_string_lossy().into_owned()),
                format: Some("jpeg".into()),
                width: Some(8),
                height: Some(8),
                tags: None,
                exif_date: None,
                minimal: false,
            }])
            .expect("generate photo");
            let hash = blake3_hasher(File::open(&path).expect("open photo")).expect("hash photo");
            let mut data = AbstractData::new(&path, hash).expect("build photo data");
            data.set_album(Some(album));
            crate::tasks::batcher::flush_tree::flush_tables(&[data], &[]).expect("flush member");
        }

        let member_a = asset_store::get_asset_id_by_path(&dir_a.join("a.jpg").to_string_lossy())
            .expect("read member a")
            .expect("member a exists");
        let member_b = asset_store::get_asset_id_by_path(&dir_b.join("b.jpg").to_string_lossy())
            .expect("read member b")
            .expect("member b exists");

        // Heal derivation state so the move starts from clean albums.
        let _ = asset_store::refresh_album_derived_if_dirty(album_a.as_str());
        let _ = asset_store::refresh_album_derived_if_dirty(album_b.as_str());
        assert!(!read_album_payload(album_a.as_str()).aggregates_dirty);
        assert!(!read_album_payload(album_b.as_str()).aggregates_dirty);

        move_album_into_album(album_a, album_b, &dir_b, OnConflict::Rename, "test")
            .expect("move album a into b");

        // Membership is direct media only: no album row may appear in a
        // parent's member list, and counts are unchanged by the move.
        assert_eq!(
            album_member_ids(album_b.as_str()),
            vec![member_b.to_string()],
            "moving a sub-album in must not add a member row"
        );
        assert_eq!(
            album_member_ids(album_a.as_str()),
            vec![member_a.to_string()],
            "the moved album keeps its own member"
        );
        assert_eq!(read_album_payload(album_b.as_str()).item_count, 1);
        assert_eq!(read_album_payload(album_a.as_str()).item_count, 1);
        // The move dirty-marks the moved album and the new parent.
        assert!(read_album_payload(album_b.as_str()).aggregates_dirty);
        assert!(read_album_payload(album_a.as_str()).aggregates_dirty);
        assert_album_aggregates_exact(album_a.as_str());
        assert_album_aggregates_exact(album_b.as_str());

        let moved = asset_store::get_asset_by_id(member_a.as_str())
            .expect("read moved member")
            .expect("moved member exists");
        assert!(
            moved
                .absolute_path()
                .is_ok_and(|p| p.starts_with(dir_b.join("a"))),
            "member path must live under the destination: {}",
            moved.path
        );

        std::fs::remove_dir_all(&root).ok();
        reset_backend_state();
    }
    /// A directory move can land on destination paths whose rows are ghosts
    /// (file gone, sweep not yet run). The prefix rewrite overwrites those
    /// mappings, so it must retract the displaced rows in the same
    /// transaction instead of orphaning their records.
    #[test]
    #[allow(clippy::too_many_lines)]
    fn dir_move_onto_ghost_retracts_displaced_row() {
        use crate::model::abstract_data::AbstractData;
        use crate::process::hash::blake3_hasher;
        use crate::storage::asset_store;
        use crate::tasks::batcher::flush_tree::flush_tables;
        use crate::tests::bootstrap::{
            TEST_ENV, album_member_ids, assert_album_aggregates_exact, lock, reset_backend_state,
            test_image_home,
        };
        use snapfab::{PhotoSpec, generate_batch};
        use std::fs::File;

        let _guard = lock();
        let _ = &*TEST_ENV;
        reset_backend_state();

        let root = test_image_home().join("dir_move_ghost");
        let src = root.join("album");
        let dst = root.join("moved");
        std::fs::create_dir_all(&src).expect("create source dir");
        std::fs::create_dir_all(&dst).expect("create ghost destination dir");
        let src_album =
            crate::process::dir_album::get_or_create_dir_album(src.clone()).expect("source album");
        let dst_album =
            crate::process::dir_album::get_or_create_dir_album(dst.clone()).expect("dest album");

        // The ghost at the destination path.
        let ghost_path = dst.join("photo.jpg");
        generate_batch(&[PhotoSpec {
            output: Some(ghost_path.to_string_lossy().into_owned()),
            format: Some("jpeg".into()),
            width: Some(4),
            height: Some(4),
            tags: None,
            exif_date: None,
            minimal: false,
        }])
        .expect("generate ghost photo");
        let ghost_hash = blake3_hasher(File::open(&ghost_path).expect("open ghost photo"))
            .expect("hash ghost photo");
        let mut ghost_data = AbstractData::new(&ghost_path, ghost_hash).expect("build ghost data");
        ghost_data.set_album(Some(dst_album));
        flush_tables(&[ghost_data], &[]).expect("flush ghost member");
        let ghost_id = asset_store::get_asset_id_by_path(&ghost_path.to_string_lossy())
            .expect("read ghost path")
            .expect("ghost path exists");
        assert_album_aggregates_exact(dst_album.as_str());
        std::fs::remove_file(&ghost_path).expect("delete ghost file");
        std::fs::remove_dir_all(&dst).expect("remove ghost destination dir");

        // The asset whose directory moves onto the ghost's path.
        let source = src.join("photo.jpg");
        generate_batch(&[PhotoSpec {
            output: Some(source.to_string_lossy().into_owned()),
            format: Some("jpeg".into()),
            width: Some(8),
            height: Some(8),
            tags: None,
            exif_date: None,
            minimal: false,
        }])
        .expect("generate mover photo");
        let mover_hash =
            blake3_hasher(File::open(&source).expect("open mover photo")).expect("hash mover");
        let mut mover_data = AbstractData::new(&source, mover_hash).expect("build mover data");
        mover_data.set_album(Some(src_album));
        flush_tables(&[mover_data], &[]).expect("flush mover");
        let mover_id = asset_store::get_asset_id_by_path(&source.to_string_lossy())
            .expect("read mover path")
            .expect("mover path exists");

        std::fs::rename(&src, &dst).expect("move album directory");
        let plans = collect_dir_move_plans(&src, &dst).expect("collect dir move plans");
        apply_dir_move_plans(&plans).expect("apply dir move plans");

        // The destination path names the mover, whose record survives.
        let moved_path = dst.join("photo.jpg").to_string_lossy().into_owned();
        assert_eq!(
            asset_store::get_asset_id_by_path(&moved_path).expect("read moved path"),
            Some(mover_id),
            "destination mapping must name the mover"
        );
        let stored = asset_store::get_asset_by_id(mover_id.as_str())
            .expect("read mover record")
            .expect("mover record exists");
        assert!(
            stored
                .absolute_path()
                .is_ok_and(|p| p == dst.join("photo.jpg")),
            "mover record path must be rewritten"
        );

        // The displaced ghost is retracted from every table and its album.
        assert!(
            asset_store::get_asset_by_id(ghost_id.as_str())
                .expect("read ghost record")
                .is_none(),
            "the displaced record must leave ASSET_BY_ID"
        );
        assert!(
            crate::process::transitor::load_metadata_record(ghost_id.as_str())
                .expect("read ghost metadata")
                .is_none(),
            "the displaced payload must leave METADATA_TABLE"
        );
        assert!(
            !asset_store::get_dupe_ids(ghost_hash.as_str())
                .expect("read ghost dupe group")
                .contains(&ghost_id),
            "the displaced id must leave DUPE_INDEX"
        );
        assert_eq!(
            album_member_ids(dst_album.as_str()),
            Vec::<String>::new(),
            "the ghost member row must be retracted"
        );
        // The displaced (empty) container is retracted too.
        assert!(
            asset_store::get_asset_by_id(dst_album.as_str())
                .expect("read dst album record")
                .is_none(),
            "the displaced container record must leave ASSET_BY_ID"
        );
        assert!(
            crate::process::transitor::load_metadata_record(dst_album.as_str())
                .expect("read dst album metadata")
                .is_none(),
            "the displaced container payload must leave METADATA_TABLE"
        );
        assert_album_aggregates_exact(src_album.as_str());

        std::fs::remove_dir_all(&root).ok();
        reset_backend_state();
    }

    /// An externally removed album directory (container + member both ghosts)
    /// must be retracted by a directory move onto its path: the displaced
    /// container's record and metadata leave their tables, the displaced
    /// member's rows leave theirs, and the mover's mappings win.
    #[test]
    #[allow(clippy::too_many_lines)]
    fn dir_move_onto_ghost_album_container_retracts() {
        use crate::model::abstract_data::AbstractData;
        use crate::process::hash::blake3_hasher;
        use crate::storage::asset_store;
        use crate::tasks::batcher::flush_tree::flush_tables;
        use crate::tests::bootstrap::{
            TEST_ENV, assert_album_aggregates_exact, lock, reset_backend_state, test_image_home,
        };
        use snapfab::{PhotoSpec, generate_batch};
        use std::fs::File;

        let _guard = lock();
        let _ = &*TEST_ENV;
        reset_backend_state();

        let root = test_image_home().join("dir_move_ghost_album");
        let src = root.join("src");
        let dst = root.join("dst");
        std::fs::create_dir_all(&src).expect("create src dir");
        std::fs::create_dir_all(&dst).expect("create dst dir");
        let src_album =
            crate::process::dir_album::get_or_create_dir_album(src.clone()).expect("src album");
        let dst_album =
            crate::process::dir_album::get_or_create_dir_album(dst.clone()).expect("dst album");

        // Ghost member + container at destination, then externally removed.
        let ghost_path = dst.join("photo.jpg");
        generate_batch(&[PhotoSpec {
            output: Some(ghost_path.to_string_lossy().into_owned()),
            format: Some("jpeg".into()),
            width: Some(4),
            height: Some(4),
            tags: None,
            exif_date: None,
            minimal: false,
        }])
        .expect("generate ghost photo");
        let ghost_hash = blake3_hasher(File::open(&ghost_path).expect("open ghost photo"))
            .expect("hash ghost photo");
        let mut ghost_data = AbstractData::new(&ghost_path, ghost_hash).expect("build ghost data");
        ghost_data.set_album(Some(dst_album));
        flush_tables(&[ghost_data], &[]).expect("flush ghost member");
        let ghost_id = asset_store::get_asset_id_by_path(&ghost_path.to_string_lossy())
            .expect("read ghost path")
            .expect("ghost path exists");
        assert_album_aggregates_exact(dst_album.as_str());
        std::fs::remove_file(&ghost_path).expect("delete ghost file");
        std::fs::remove_dir_all(&dst).expect("remove ghost destination dir");

        // Mover side.
        let source = src.join("photo.jpg");
        generate_batch(&[PhotoSpec {
            output: Some(source.to_string_lossy().into_owned()),
            format: Some("jpeg".into()),
            width: Some(8),
            height: Some(8),
            tags: None,
            exif_date: None,
            minimal: false,
        }])
        .expect("generate mover photo");
        let mover_hash =
            blake3_hasher(File::open(&source).expect("open mover photo")).expect("hash mover");
        let mut mover_data = AbstractData::new(&source, mover_hash).expect("build mover data");
        mover_data.set_album(Some(src_album));
        flush_tables(&[mover_data], &[]).expect("flush mover");
        let mover_id = asset_store::get_asset_id_by_path(&source.to_string_lossy())
            .expect("read mover path")
            .expect("mover path exists");

        std::fs::rename(&src, &dst).expect("move album directory");
        let plans = collect_dir_move_plans(&src, &dst).expect("collect dir move plans");
        apply_dir_move_plans(&plans).expect("apply dir move plans");

        // Mover's mappings win.
        let moved_path = dst.join("photo.jpg").to_string_lossy().into_owned();
        assert_eq!(
            asset_store::get_asset_id_by_path(&moved_path).expect("read moved path"),
            Some(mover_id),
            "destination mapping must name the mover"
        );

        // Displaced ghost member retracted.
        assert!(
            asset_store::get_asset_by_id(ghost_id.as_str())
                .expect("read ghost record")
                .is_none(),
            "displaced member record must leave ASSET_BY_ID"
        );
        assert!(
            crate::process::transitor::load_metadata_record(ghost_id.as_str())
                .expect("read ghost metadata")
                .is_none(),
            "displaced member payload must leave METADATA_TABLE"
        );
        assert!(
            !asset_store::get_dupe_ids(ghost_hash.as_str())
                .expect("read ghost dupe group")
                .contains(&ghost_id),
            "displaced member id must leave DUPE_INDEX"
        );

        // Displaced container retracted.
        assert!(
            asset_store::get_asset_by_id(dst_album.as_str())
                .expect("read dst album record")
                .is_none(),
            "displaced container record must leave ASSET_BY_ID"
        );
        assert!(
            crate::process::transitor::load_metadata_record(dst_album.as_str())
                .expect("read dst album metadata")
                .is_none(),
            "displaced container payload must leave METADATA_TABLE"
        );

        // Mover album aggregates stay exact.
        assert_album_aggregates_exact(src_album.as_str());

        std::fs::remove_dir_all(&root).ok();
        reset_backend_state();
    }

    /// A displaced album container whose members are not all overwritten by
    /// the move must still drain every member (and the container) in the
    /// same transaction.
    #[test]
    #[allow(clippy::too_many_lines)]
    fn dir_move_onto_ghost_album_drains_uncovered_members() {
        use crate::model::abstract_data::AbstractData;
        use crate::process::hash::blake3_hasher;
        use crate::storage::asset_store;
        use crate::tasks::batcher::flush_tree::flush_tables;
        use crate::tests::bootstrap::{
            TEST_ENV, album_member_ids, assert_album_aggregates_exact, lock, reset_backend_state,
            test_image_home,
        };
        use snapfab::{PhotoSpec, generate_batch};
        use std::fs::File;

        let _guard = lock();
        let _ = &*TEST_ENV;
        reset_backend_state();

        let root = test_image_home().join("dir_move_ghost_drain");
        let src = root.join("src");
        let dst = root.join("dst");
        std::fs::create_dir_all(&src).expect("create src dir");
        std::fs::create_dir_all(&dst).expect("create dst dir");
        let src_album =
            crate::process::dir_album::get_or_create_dir_album(src.clone()).expect("src album");
        let dst_album =
            crate::process::dir_album::get_or_create_dir_album(dst.clone()).expect("dst album");

        // Two ghost members at destination.
        for name in ["photo1.jpg", "photo2.jpg"] {
            let p = dst.join(name);
            generate_batch(&[PhotoSpec {
                output: Some(p.to_string_lossy().into_owned()),
                format: Some("jpeg".into()),
                width: Some(4),
                height: Some(4),
                tags: None,
                exif_date: None,
                minimal: false,
            }])
            .expect("generate ghost photo");
            let h = blake3_hasher(File::open(&p).expect("open ghost photo")).expect("hash ghost");
            let mut d = AbstractData::new(&p, h).expect("build ghost data");
            d.set_album(Some(dst_album));
            flush_tables(&[d], &[]).expect("flush ghost member");
            std::fs::remove_file(&p).expect("delete ghost file");
        }
        assert_album_aggregates_exact(dst_album.as_str());
        std::fs::remove_dir_all(&dst).expect("remove ghost destination dir");

        // Mover side: only photo1.jpg (overwrites one of the two ghosts).
        let source = src.join("photo1.jpg");
        generate_batch(&[PhotoSpec {
            output: Some(source.to_string_lossy().into_owned()),
            format: Some("jpeg".into()),
            width: Some(8),
            height: Some(8),
            tags: None,
            exif_date: None,
            minimal: false,
        }])
        .expect("generate mover photo");
        let mover_hash =
            blake3_hasher(File::open(&source).expect("open mover photo")).expect("hash mover");
        let mut mover_data = AbstractData::new(&source, mover_hash).expect("build mover data");
        mover_data.set_album(Some(src_album));
        flush_tables(&[mover_data], &[]).expect("flush mover");
        let mover_id = asset_store::get_asset_id_by_path(&source.to_string_lossy())
            .expect("read mover path")
            .expect("mover path exists");

        // Capture ghost member ids before the move.
        let ghost1_id =
            asset_store::get_asset_id_by_path(&dst.join("photo1.jpg").to_string_lossy())
                .unwrap_or(None);
        // photo1 mapping overwritten; still readable pre-move? Already removed dir, but mapping remains.
        let ghost2_path = dst.join("photo2.jpg");
        let ghost2_id = asset_store::get_asset_id_by_path(&ghost2_path.to_string_lossy())
            .expect("read ghost2 path")
            .expect("ghost2 path exists");

        std::fs::rename(&src, &dst).expect("move album directory");
        let plans = collect_dir_move_plans(&src, &dst).expect("collect dir move plans");
        apply_dir_move_plans(&plans).expect("apply dir move plans");

        // Mover wins at photo1.
        let moved_path = dst.join("photo1.jpg").to_string_lossy().into_owned();
        assert_eq!(
            asset_store::get_asset_id_by_path(&moved_path).expect("read moved path"),
            Some(mover_id)
        );

        // Both ghost members retracted.
        if let Some(g1) = ghost1_id {
            assert!(
                asset_store::get_asset_by_id(g1.as_str())
                    .expect("read ghost1")
                    .is_none(),
                "ghost1 record must leave"
            );
            assert!(
                crate::process::transitor::load_metadata_record(g1.as_str())
                    .expect("read ghost1 meta")
                    .is_none(),
                "ghost1 payload must leave"
            );
        }
        assert!(
            asset_store::get_asset_by_id(ghost2_id.as_str())
                .expect("read ghost2")
                .is_none(),
            "ghost2 record must leave"
        );
        assert!(
            crate::process::transitor::load_metadata_record(ghost2_id.as_str())
                .expect("read ghost2 meta")
                .is_none(),
            "ghost2 payload must leave"
        );

        // Container retracted.
        assert!(
            asset_store::get_asset_by_id(dst_album.as_str())
                .expect("read dst album")
                .is_none(),
            "container record must leave"
        );
        assert!(
            crate::process::transitor::load_metadata_record(dst_album.as_str())
                .expect("read dst album meta")
                .is_none(),
            "container payload must leave"
        );

        assert_eq!(album_member_ids(dst_album.as_str()), Vec::<String>::new());
        assert_album_aggregates_exact(src_album.as_str());

        std::fs::remove_dir_all(&root).ok();
        reset_backend_state();
    }
}
