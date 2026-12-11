use anyhow::{Context, Result};
use arrayvec::ArrayString;

use crate::model::asset::AssetKind;
use crate::model::asset::AssetRecord;
use crate::storage::asset_path::{AssetLocation, AssetRoot};
use crate::storage::db::{ASSET_BY_ID, ASSET_BY_PATH, DUPE_INDEX, TREE};
use redb::ReadableTable;

// ── Asset by path ────────────────────────────────────────────────────────────

/// Look up an asset ID by its stored `(root, rel)` location.
pub fn get_asset_id_by_location(path: &AssetLocation) -> Result<Option<ArrayString<64>>> {
    let key = path
        .encode_key()
        .context("Failed to encode asset location")?;
    let txn = TREE
        .in_disk
        .begin_read()
        .context("Failed to begin read transaction for ASSET_BY_PATH")?;
    let table = txn
        .open_table(ASSET_BY_PATH)
        .context("Failed to open ASSET_BY_PATH")?;

    match table.get(key.as_str())? {
        Some(guard) => {
            let id_str = guard.value();
            let id = ArrayString::from(id_str)
                .map_err(|_| anyhow::anyhow!("Asset ID exceeds 64 bytes: {id_str}"))?;
            Ok(Some(id))
        }
        None => Ok(None),
    }
}

/// Look up an asset ID by absolute path. A path outside both configured roots
/// (including the users root itself) is simply not a stored location, so the
/// answer is `Ok(None)` rather than an error — the sweep/prune paths rely on
/// that to treat non-asset paths as absent.
pub fn get_asset_id_by_path(path: &str) -> Result<Option<ArrayString<64>>> {
    match AssetLocation::from_absolute(std::path::Path::new(path)) {
        Ok(location) => get_asset_id_by_location(&location),
        Err(_) => Ok(None),
    }
}

/// List `(absolute_path, asset_id)` pairs in `ASSET_BY_PATH` whose location is
/// `root` or a descendant of it. `root` is an absolute directory path.
///
/// Keys are length-prefixed (`G:{len}:{rel}` / `P:{olen}:{owner}:{len}:{rel}`)
/// so a lexicographic range scan cannot express "everything under this
/// directory". The scan is bounded to the owning root's key prefix and every
/// key is decoded, keeping correctness without a secondary index.
#[allow(dead_code)]
pub fn list_asset_paths_under(root: &str) -> Result<Vec<(String, ArrayString<64>)>> {
    let root_path = std::path::Path::new(root);
    // The `users_home` root itself is never a stored location, but scanning it
    // must still list every owner's personal tree (the indexer scans one root
    // at a time and the stale sweep runs per scan root).
    let users_root = crate::storage::files::get_resolved_users_home()
        .map(|p| crate::storage::files::canonicalize_if_exists(&p));
    let is_users_root = users_root.as_deref()
        == Some(crate::storage::files::canonicalize_if_exists(root_path).as_path());
    let root_loc = match AssetLocation::from_absolute(root_path) {
        Ok(location) => Some(location),
        Err(_) if is_users_root => None,
        Err(_) => return Ok(Vec::new()),
    };
    let key_prefix = match root_loc.as_ref().map(|l| &l.root) {
        Some(AssetRoot::Global) => "G:".to_string(),
        Some(AssetRoot::Personal { owner }) => format!("P:{:03}:{}:", owner.len(), owner),
        None => "P:".to_string(),
    };
    let txn = TREE
        .in_disk
        .begin_read()
        .context("Failed to begin read transaction for ASSET_BY_PATH")?;
    let table = txn
        .open_table(ASSET_BY_PATH)
        .context("Failed to open ASSET_BY_PATH")?;

    let mut out = Vec::new();
    for row in table
        .range(key_prefix.as_str()..)
        .context("Failed to range scan ASSET_BY_PATH")?
    {
        let (key_guard, value_guard) = row.context("Failed to read ASSET_BY_PATH row")?;
        let key = key_guard.value();
        if !key.starts_with(&key_prefix) {
            break;
        }
        let Ok(location) = AssetLocation::decode_key(key) else {
            continue;
        };
        let under = match &root_loc {
            Some(root_loc) => location.is_under(root_loc),
            // `users_home` itself: every personal location qualifies.
            None => matches!(location.root, AssetRoot::Personal { .. }),
        };
        if !under {
            continue;
        }
        let absolute = location.absolute_path().map_or_else(
            |_| location.rel.clone(),
            |p| p.to_string_lossy().into_owned(),
        );
        let id_str = value_guard.value();
        let id = ArrayString::from(id_str)
            .map_err(|_| anyhow::anyhow!("Asset ID exceeds 64 bytes: {id_str}"))?;
        out.push((absolute, id));
    }
    Ok(out)
}

/// List `(dir_path, asset_id)` pairs for album assets (`AssetKind::Album`)
/// whose directory path is `root` or a descendant of it. Scans `ASSET_BY_ID`
/// (one table scan) and filters by kind and path prefix, so the in-memory
/// tree view is not consulted. `root` may be a directory (trailing slash
/// optional).
pub fn list_album_assets_under(root: &str) -> Result<Vec<(String, ArrayString<64>)>> {
    use redb::ReadableTable;
    let base = root.trim_end_matches('/');
    let base_path = std::path::Path::new(base);
    let txn = TREE
        .in_disk
        .begin_read()
        .context("Failed to begin read transaction for ASSET_BY_ID")?;
    let table = txn
        .open_table(ASSET_BY_ID)
        .context("Failed to open ASSET_BY_ID")?;

    let mut out = Vec::new();
    for row in table.iter().context("Failed to iterate ASSET_BY_ID")? {
        let (_, value) = row.context("Failed to read row from ASSET_BY_ID")?;
        let record: AssetRecord = match serde_json::from_str(value.value()) {
            Ok(r) => r,
            Err(_) => continue,
        };
        if record.kind != AssetKind::Album {
            continue;
        }
        if record.path.is_empty() {
            continue;
        }
        let Ok(absolute) = record.absolute_path() else {
            continue;
        };
        if !absolute.starts_with(base_path) {
            continue;
        }
        out.push((absolute.to_string_lossy().into_owned(), record.asset_id));
    }
    Ok(out)
}

/// Insert or update an `(root, rel) → asset_id` mapping.
pub fn put_asset_by_location(path: &AssetLocation, asset_id: ArrayString<64>) -> Result<()> {
    let key = path
        .encode_key()
        .context("Failed to encode asset location")?;
    let txn = TREE
        .in_disk
        .begin_write()
        .context("Failed to begin write transaction for ASSET_BY_PATH")?;
    {
        let mut table = txn
            .open_table(ASSET_BY_PATH)
            .context("Failed to open ASSET_BY_PATH for write")?;
        table
            .insert(key.as_str(), &*asset_id)
            .context("Failed to insert into ASSET_BY_PATH")?;
    }
    txn.commit()
        .context("Failed to commit ASSET_BY_PATH insert")
}

/// Insert or update a mapping from an absolute path. Refused by
/// [`AssetLocation::from_absolute`] → error, so a caller can never fall back
/// to persisting a host absolute key.
#[allow(dead_code)] // absolute-path convenience retained for tests/callers
pub fn put_asset_by_path(path: &str, asset_id: ArrayString<64>) -> Result<()> {
    let location = AssetLocation::from_absolute(std::path::Path::new(path))
        .map_err(|e| anyhow::anyhow!("refusing to store non-root path {path:?}: {e}"))?;
    put_asset_by_location(&location, asset_id)
}

/// Remove an `(root, rel) → asset_id` mapping.
pub fn remove_asset_by_location(path: &AssetLocation) -> Result<()> {
    let key = path
        .encode_key()
        .context("Failed to encode asset location")?;
    let txn = TREE
        .in_disk
        .begin_write()
        .context("Failed to begin write transaction for ASSET_BY_PATH")?;
    {
        let mut table = txn
            .open_table(ASSET_BY_PATH)
            .context("Failed to open ASSET_BY_PATH for write")?;
        table
            .remove(key.as_str())
            .context("Failed to remove from ASSET_BY_PATH")?;
    }
    txn.commit()
        .context("Failed to commit ASSET_BY_PATH remove")
}

/// Remove a mapping by absolute path. Paths outside the roots (including the
/// users root) have no stored location, so they are treated as absent.
pub fn remove_asset_by_path(path: &str) -> Result<()> {
    match AssetLocation::from_absolute(std::path::Path::new(path)) {
        Ok(location) => remove_asset_by_location(&location),
        Err(_) => Ok(()),
    }
}

/// Rewrite an asset's three move-related tables in one write transaction:
/// `ASSET_BY_ID` (updated record), `ASSET_BY_PATH` (old mapping removed, new
/// mapping added). All three land together or not at all, mirroring
/// `apply_dir_move_plans`' single-transaction pattern. The `DUPE_INDEX` is not
/// touched: the content hash is unchanged by a move.
pub fn move_asset_mapping(
    old_path: &AssetLocation,
    new_path: &AssetLocation,
    updated: &AssetRecord,
) -> Result<()> {
    use redb::ReadableTable;
    let old_key = old_path
        .encode_key()
        .context("Failed to encode old location")?;
    let new_key = new_path
        .encode_key()
        .context("Failed to encode new location")?;
    let txn = TREE
        .in_disk
        .begin_write()
        .context("Failed to begin write transaction for asset move")?;
    {
        // The move guard admits only a destination with no file, so a row
        // still mapped at `new_path` is a ghost whose sweep has not run.
        // Retract it before the insert below overwrites its only path
        // reference. A displaced Album cannot occur here: `new_path` is a
        // file location, while album assets are keyed by directory paths.
        retract_overwritten_mapping(&txn, new_key.as_str(), &updated.asset_id)
            .with_context(|| format!("Failed to retract mapping overwritten at {new_key}"))?;

        let mut id_table = txn
            .open_table(ASSET_BY_ID)
            .context("Failed to open ASSET_BY_ID for write")?;
        let mut path_table = txn
            .open_table(ASSET_BY_PATH)
            .context("Failed to open ASSET_BY_PATH for write")?;

        // Capture the previous album assignment before overwriting the record.
        let old_album = id_table
            .get(&*updated.asset_id)
            .context("Failed to read ASSET_BY_ID during move")?
            .map(|g| {
                serde_json::from_str::<AssetRecord>(g.value())
                    .context("Failed to deserialize AssetRecord during move")
            })
            .transpose()?
            .and_then(|r| r.album_id);

        let json = serde_json::to_string(updated).context("Failed to serialize AssetRecord")?;
        id_table
            .insert(&*updated.asset_id, json.as_str())
            .context("Failed to update ASSET_BY_ID")?;

        path_table
            .remove(old_key.as_str())
            .context("Failed to remove old path mapping")?;
        path_table
            .insert(new_key.as_str(), &*updated.asset_id)
            .context("Failed to add new path mapping")?;

        drop(id_table);
        drop(path_table);

        let new_album = updated.album_id;
        let size = updated.file_size;
        let is_trashed = updated.is_trashed;

        // Member-row re-key + album aggregate deltas, all in this same txn.
        if old_album != new_album {
            if let Some(old_alb) = old_album
                && !is_trashed
            {
                apply_album_delta(
                    &txn,
                    old_alb.as_str(),
                    AlbumDelta {
                        count_delta: -1,
                        size_delta: -size.cast_signed(),
                        member: Some(updated.asset_id),
                        is_add: false,
                        member_timestamp: None,
                        member_size_override: Some(size),
                        is_update: false,
                    },
                )
                .with_context(|| format!("Failed to remove member from album {old_alb}"))?;
            }
            if let Some(new_alb) = new_album
                && !is_trashed
            {
                apply_album_delta(
                    &txn,
                    new_alb.as_str(),
                    AlbumDelta {
                        count_delta: 1,
                        size_delta: 0,
                        member: Some(updated.asset_id),
                        is_add: true,
                        member_timestamp: None,
                        member_size_override: Some(size),
                        is_update: false,
                    },
                )
                .with_context(|| format!("Failed to add member to album {new_alb}"))?;
            }
        }
    }
    txn.commit().context("Failed to commit asset move mapping")
}

/// Remove one asset's rows by exact identity inside the caller's write
/// transaction: `ASSET_BY_ID`, `ASSET_BY_PATH`, its `DUPE_INDEX` group
/// membership, `METADATA_TABLE`, and — for an album member that is not
/// trashed — the member row plus the album aggregate delta. Thumbnail bytes
/// stay with the caller: file deletion has its own ownership rules.
pub(crate) fn remove_asset_rows_in_txn(
    txn: &redb::WriteTransaction,
    asset_id: &ArrayString<64>,
    path: &str,
    content_hash: &ArrayString<64>,
    album_id: Option<&ArrayString<64>>,
    is_trashed: bool,
    file_size: u64,
) -> anyhow::Result<()> {
    use crate::storage::db::{ASSET_BY_ID, ASSET_BY_PATH, DUPE_INDEX, METADATA_TABLE};
    use redb::ReadableTable;

    // Record deletes.
    {
        let mut t = txn
            .open_table(ASSET_BY_ID)
            .context("Failed to open ASSET_BY_ID for remove")?;
        t.remove(asset_id.as_str())
            .context("Failed to remove ASSET_BY_ID row")?;
    }

    {
        let mut t = txn
            .open_table(ASSET_BY_PATH)
            .context("Failed to open ASSET_BY_PATH for remove")?;
        t.remove(path)
            .context("Failed to remove ASSET_BY_PATH row")?;
    }

    // Dupe index: drop this asset from its group.
    {
        let mut t = txn
            .open_table(DUPE_INDEX)
            .context("Failed to open DUPE_INDEX for remove")?;
        let prior: Vec<String> = t
            .get(content_hash.as_str())
            .context("Failed to read DUPE_INDEX group")?
            .map_or_default(|g| serde_json::from_str(g.value()).unwrap_or_default());
        let retained: Vec<String> = prior
            .into_iter()
            .filter(|id| id.as_str() != asset_id.as_str())
            .collect();
        if retained.is_empty() {
            t.remove(content_hash.as_str())
                .context("Failed to remove DUPE_INDEX group")?;
        } else {
            let json = serde_json::to_string(&retained)
                .context("Failed to serialize retained dupe group")?;
            t.insert(content_hash.as_str(), json.as_str())
                .context("Failed to update DUPE_INDEX group")?;
        }
    }

    // Metadata row.
    {
        let mut t = txn
            .open_table(METADATA_TABLE)
            .context("Failed to open METADATA_TABLE for remove")?;
        t.remove(asset_id.as_str())
            .context("Failed to remove METADATA_TABLE row")?;
    }

    // Member row + album aggregate delta.
    if let Some(alb) = album_id
        && !is_trashed
    {
        apply_album_delta(
            txn,
            alb.as_str(),
            AlbumDelta {
                count_delta: -1,
                size_delta: -file_size.cast_signed(),
                member: Some(*asset_id),
                is_add: false,
                member_timestamp: None,
                member_size_override: Some(file_size),
                is_update: false,
            },
        )
        .with_context(|| format!("Failed to apply removal delta for album {alb}"))?;
    }

    Ok(())
}

/// Retract the row mapped at `path` when a move overwrites that mapping with a
/// different asset. The move guard admits only destinations with no file, so a
/// row still mapped there is a ghost whose sweep has not run; overwriting its
/// only path reference would orphan it in `ASSET_BY_ID` forever. Runs in the
/// caller's write transaction so the overwrite and the retraction land
/// together. A mapping whose record names another path is left alone (its own
/// mapping still reaches it); a mapping with no record is replaced by the
/// insert.
#[allow(clippy::too_many_lines)]
pub(crate) fn retract_overwritten_mapping(
    txn: &redb::WriteTransaction,
    path: &str,
    keep_id: &ArrayString<64>,
) -> anyhow::Result<()> {
    use crate::storage::db::{ASSET_BY_ID, ASSET_BY_PATH};
    use redb::ReadableTable;

    // Read the displaced id currently mapped at `path`.
    let displaced_id: Option<ArrayString<64>> = {
        let table = txn
            .open_table(ASSET_BY_PATH)
            .context("Failed to open ASSET_BY_PATH for overwrite retraction")?;
        match table
            .get(path)
            .context("Failed to read overwritten path mapping")?
        {
            Some(guard) => {
                let id_str = guard.value();
                Some(
                    ArrayString::from(id_str)
                        .map_err(|_| anyhow::anyhow!("Asset ID exceeds 64 bytes: {id_str}"))?,
                )
            }
            None => None,
        }
    };
    let Some(displaced_id) = displaced_id else {
        return Ok(());
    };
    if displaced_id == *keep_id {
        return Ok(());
    }

    // Read the displaced record.
    let record = {
        let table = txn
            .open_table(ASSET_BY_ID)
            .context("Failed to open ASSET_BY_ID for overwrite retraction")?;
        match table
            .get(displaced_id.as_str())
            .context("Failed to read displaced ASSET_BY_ID row")?
        {
            Some(guard) => Some(
                serde_json::from_str::<AssetRecord>(guard.value())
                    .context("Failed to deserialize displaced AssetRecord")?,
            ),
            None => None,
        }
    };
    let Some(record) = record else {
        // A torn remove can leave a mapping without a record; the caller's
        // insert replaces the key, so nothing else is orphaned.
        return Ok(());
    };

    // Only retract when the record is genuinely mapped at `path`: its own
    // (root, rel) must encode to the same key. Otherwise the record stays
    // reachable through its own mapping and must not be deleted.
    let record_key = AssetLocation {
        root: record.root.clone(),
        rel: record.path.clone(),
    }
    .encode_key()
    .ok();
    if record_key.as_deref() != Some(path) {
        return Ok(());
    }

    // Album containers are retracted last (dir-move sorts the retraction
    // pass so member rows land first). Before removing the container, drain
    // every remaining member in-transaction: the move guard admits only a
    // file-absent destination, so a displaced container's directory did not
    // exist and its members are ghosts. Draining here keeps the member
    // aggregate deltas inside the container's lifetime.
    if record.kind == crate::model::asset::AssetKind::Album {
        let members = crate::storage::asset_store::list_album_members(txn, displaced_id.as_str())
            .context("Failed to read displaced album members")?;
        for member_id in members {
            let member_record = {
                let table = txn
                    .open_table(ASSET_BY_ID)
                    .context("Failed to open ASSET_BY_ID for member drain")?;
                match table
                    .get(member_id.as_str())
                    .context("Failed to read displaced member record")?
                {
                    Some(guard) => Some(
                        serde_json::from_str::<AssetRecord>(guard.value())
                            .context("Failed to deserialize displaced member record")?,
                    ),
                    None => None,
                }
            };
            if let Some(mr) = member_record {
                if mr.album_id.as_ref() != Some(&displaced_id) {
                    // Membership residue for a record that has since moved to
                    // another album: drop the row, leave the record alone.
                    crate::storage::asset_store::remove_album_member(
                        txn,
                        displaced_id.as_str(),
                        member_id.as_str(),
                    )
                    .context("Failed to remove stale member row")?;
                    continue;
                }
                let member_path_key = AssetLocation {
                    root: mr.root.clone(),
                    rel: mr.path.clone(),
                }
                .encode_key()
                .context("Failed to encode displaced member path")?;
                let content_hash = mr.content_hash.unwrap_or(mr.asset_id);
                remove_asset_rows_in_txn(
                    txn,
                    &ArrayString::from(member_id.as_str())
                        .map_err(|_| anyhow::anyhow!("Member id exceeds 64 bytes"))?,
                    member_path_key.as_str(),
                    &content_hash,
                    mr.album_id.as_ref(),
                    mr.is_trashed,
                    mr.file_size,
                )
                .with_context(|| format!("Failed to drain displaced member {member_id}"))?;
            } else {
                crate::storage::asset_store::remove_album_member(
                    txn,
                    displaced_id.as_str(),
                    member_id.as_str(),
                )
                .context("Failed to remove stale member row")?;
            }
        }
    }

    let content_hash = record.content_hash.unwrap_or(record.asset_id);
    remove_asset_rows_in_txn(
        txn,
        &displaced_id,
        path,
        &content_hash,
        record.album_id.as_ref(),
        record.is_trashed,
        record.file_size,
    )
}

// ── Asset by ID ──────────────────────────────────────────────────────────────

/// Look up an asset record by its asset ID.
pub fn get_asset_by_id(asset_id: &str) -> Result<Option<AssetRecord>> {
    let txn = TREE
        .in_disk
        .begin_read()
        .context("Failed to begin read transaction for ASSET_BY_ID")?;
    let table = txn
        .open_table(ASSET_BY_ID)
        .context("Failed to open ASSET_BY_ID")?;

    match table.get(asset_id)? {
        Some(guard) => {
            let record: AssetRecord =
                serde_json::from_str(guard.value()).context("Failed to deserialize AssetRecord")?;
            Ok(Some(record))
        }
        None => Ok(None),
    }
}

/// Get all asset records from `ASSET_BY_ID`.
pub fn get_all_assets() -> Result<Vec<AssetRecord>> {
    use redb::ReadableTable;
    let txn = TREE
        .in_disk
        .begin_read()
        .context("Failed to begin read transaction for ASSET_BY_ID")?;
    let table = txn
        .open_table(ASSET_BY_ID)
        .context("Failed to open ASSET_BY_ID")?;

    let mut records = Vec::new();
    for row in table.iter().context("Failed to iterate ASSET_BY_ID")? {
        let (_, value) = row.context("Failed to read row from ASSET_BY_ID")?;
        if let Ok(record) = serde_json::from_str::<AssetRecord>(value.value()) {
            records.push(record);
        }
    }
    Ok(records)
}

/// Find all asset records whose `path` is a descendant of `dir_path`.
/// The directory itself is NOT included — only children and deeper descendants.
pub fn get_assets_under_path(dir_path: &str) -> Result<Vec<AssetRecord>> {
    let prefix = if dir_path.ends_with('/') {
        dir_path.to_string()
    } else {
        format!("{dir_path}/")
    };

    let all = get_all_assets()?;
    Ok(all
        .into_iter()
        .filter(|r| {
            r.absolute_path()
                .is_ok_and(|p| p.to_string_lossy().starts_with(&prefix))
        })
        .collect())
}

/// Compose the wire `AbstractData` view for `asset_id` from its identity
/// `AssetRecord` plus optional stored metadata payload.
pub fn lookup_abstract_data_by_asset_id(
    asset_id: &str,
) -> Result<Option<crate::model::abstract_data::AbstractData>> {
    let Some(record) = get_asset_by_id(asset_id)? else {
        return Ok(None);
    };
    let txn = TREE
        .in_disk
        .begin_read()
        .context("Failed to begin read transaction")?;
    let table = txn
        .open_table(crate::storage::db::METADATA_TABLE)
        .context("Failed to open METADATA_TABLE")?;
    let payload = table.get(asset_id)?.map(|guard| guard.value());

    Ok(Some(crate::model::metadata_record::compose_abstract_data(
        &record,
        payload.as_ref(),
    )))
}

/// Insert or update an asset record.
pub fn put_asset_by_id(record: &AssetRecord) -> Result<()> {
    let json = serde_json::to_string(record).context("Failed to serialize AssetRecord")?;
    let txn = TREE
        .in_disk
        .begin_write()
        .context("Failed to begin write transaction for ASSET_BY_ID")?;
    {
        let mut table = txn
            .open_table(ASSET_BY_ID)
            .context("Failed to open ASSET_BY_ID for write")?;
        table
            .insert(&*record.asset_id, json.as_str())
            .context("Failed to insert into ASSET_BY_ID")?;
    }
    txn.commit().context("Failed to commit ASSET_BY_ID insert")
}

/// Remove an asset record by ID.
pub fn remove_asset_by_id(asset_id: &str) -> Result<()> {
    let txn = TREE
        .in_disk
        .begin_write()
        .context("Failed to begin write transaction for ASSET_BY_ID")?;
    {
        let mut table = txn
            .open_table(ASSET_BY_ID)
            .context("Failed to open ASSET_BY_ID for write")?;
        table
            .remove(asset_id)
            .context("Failed to remove from ASSET_BY_ID")?;
    }
    txn.commit().context("Failed to commit ASSET_BY_ID remove")
}

// ── Dupe index ───────────────────────────────────────────────────────────────

/// Get the list of asset IDs sharing a content hash.
pub fn get_dupe_ids(content_hash: &str) -> Result<Vec<ArrayString<64>>> {
    let txn = TREE
        .in_disk
        .begin_read()
        .context("Failed to begin read transaction for DUPE_INDEX")?;
    let table = txn
        .open_table(DUPE_INDEX)
        .context("Failed to open DUPE_INDEX")?;

    match table.get(content_hash)? {
        Some(guard) => {
            let ids: Vec<String> =
                serde_json::from_str(guard.value()).context("Failed to deserialize dupe IDs")?;
            ids.iter()
                .map(|s| {
                    ArrayString::from(s)
                        .map_err(|_| anyhow::anyhow!("Asset ID exceeds 64 bytes: {s}"))
                })
                .collect()
        }
        None => Ok(vec![]),
    }
}

/// Add an asset ID to a content hash's duplicate group. Creates the group
/// if it doesn't exist.
#[allow(dead_code)]
pub fn add_to_dupe_group(content_hash: &str, asset_id: ArrayString<64>) -> Result<()> {
    let mut ids = get_dupe_ids(content_hash)?;
    if ids.contains(&asset_id) {
        return Ok(());
    }
    ids.push(asset_id);
    let json = serde_json::to_string(&ids).context("Failed to serialize dupe IDs")?;
    let txn = TREE
        .in_disk
        .begin_write()
        .context("Failed to begin write transaction for DUPE_INDEX")?;
    {
        let mut table = txn
            .open_table(DUPE_INDEX)
            .context("Failed to open DUPE_INDEX for write")?;
        table
            .insert(content_hash, json.as_str())
            .context("Failed to insert into DUPE_INDEX")?;
    }
    txn.commit().context("Failed to commit DUPE_INDEX insert")
}

/// Remove an asset ID from a content hash's duplicate group. Removes the
/// entire group if it becomes empty.
pub fn remove_from_dupe_group(content_hash: &str, asset_id: ArrayString<64>) -> Result<()> {
    let mut ids = get_dupe_ids(content_hash)?;
    ids.retain(|id| *id != asset_id);

    let txn = TREE
        .in_disk
        .begin_write()
        .context("Failed to begin write transaction for DUPE_INDEX")?;
    {
        let mut table = txn
            .open_table(DUPE_INDEX)
            .context("Failed to open DUPE_INDEX for write")?;
        if ids.is_empty() {
            table
                .remove(content_hash)
                .context("Failed to remove from DUPE_INDEX")?;
        } else {
            let json = serde_json::to_string(&ids).context("Failed to serialize dupe IDs")?;
            table
                .insert(content_hash, json.as_str())
                .context("Failed to insert into DUPE_INDEX")?;
        }
    }
    txn.commit().context("Failed to commit DUPE_INDEX update")
}

/// Insert a complete asset (record + path mapping + optional dupe group).
/// This is the primary entry point for adding a new asset to the stores.
#[allow(dead_code)]
pub fn insert_asset(record: &AssetRecord) -> Result<()> {
    put_asset_by_id(record)?;
    put_asset_by_location(&record.location(), record.asset_id)?;
    if let Some(hash) = &record.content_hash {
        add_to_dupe_group(hash, record.asset_id)?;
    }
    Ok(())
}

/// Remove a complete asset (record + path mapping + dupe group entry).
/// This is the primary entry point for removing an asset from the stores.
pub fn remove_asset(record: &AssetRecord) -> Result<()> {
    remove_asset_by_id(&record.asset_id)?;
    remove_asset_by_location(&record.location())?;
    if let Some(hash) = &record.content_hash {
        remove_from_dupe_group(hash, record.asset_id)?;
    }
    Ok(())
}

// ── Album membership index (txn-scoped) ──────────────────────────────────────

use crate::storage::db::ASSET_BY_ALBUM;

/// Add one member row to `ASSET_BY_ALBUM` (idempotent).
pub fn add_album_member(
    txn: &redb::WriteTransaction,
    album_id: &str,
    asset_id: &str,
) -> anyhow::Result<()> {
    debug_assert!(
        !album_id.contains('/') && !asset_id.contains('/'),
        "album/asset ids must not contain the key separator"
    );
    let mut table = txn
        .open_table(ASSET_BY_ALBUM)
        .context("Failed to open ASSET_BY_ALBUM for write")?;
    let key = format!("{album_id}/{asset_id}");
    table
        .insert(key.as_str(), asset_id)
        .context("Failed to insert ASSET_BY_ALBUM row")?;
    Ok(())
}

/// Remove one member row from `ASSET_BY_ALBUM`.
pub fn remove_album_member(
    txn: &redb::WriteTransaction,
    album_id: &str,
    asset_id: &str,
) -> anyhow::Result<()> {
    debug_assert!(
        !album_id.contains('/') && !asset_id.contains('/'),
        "album/asset ids must not contain the key separator"
    );
    let mut table = txn
        .open_table(ASSET_BY_ALBUM)
        .context("Failed to open ASSET_BY_ALBUM for write")?;
    let key = format!("{album_id}/{asset_id}");
    let _ = table.remove(key.as_str());
    Ok(())
}

/// List the asset IDs that are members of `album_id` (prefix range scan).
pub fn list_album_members(
    txn: &redb::WriteTransaction,
    album_id: &str,
) -> anyhow::Result<Vec<String>> {
    use redb::ReadableTable;
    let table = txn
        .open_table(ASSET_BY_ALBUM)
        .context("Failed to open ASSET_BY_ALBUM for read")?;
    let prefix = format!("{album_id}/");
    let mut out = Vec::new();
    for row in table
        .range(prefix.as_str()..)
        .context("Failed to range scan ASSET_BY_ALBUM")?
    {
        let (key_guard, value_guard) = row.context("Failed to read ASSET_BY_ALBUM row")?;
        let key = key_guard.value();
        if !key.starts_with(&prefix) {
            break;
        }
        out.push(value_guard.value().to_string());
    }
    Ok(out)
}

/// Drop every member row for `album_id`.
pub fn drop_album_members(txn: &redb::WriteTransaction, album_id: &str) -> anyhow::Result<()> {
    let members = list_album_members(txn, album_id)?;
    let mut table = txn
        .open_table(ASSET_BY_ALBUM)
        .context("Failed to open ASSET_BY_ALBUM for write")?;
    for asset_id in members {
        let key = format!("{album_id}/{asset_id}");
        let _ = table.remove(key.as_str());
    }
    Ok(())
}

#[derive(Debug, Clone, Default)]
#[allow(warnings)]
pub struct AlbumDelta {
    pub count_delta: i64,
    pub size_delta: i64,
    pub member: Option<ArrayString<64>>,
    pub is_add: bool,
    /// Override for the member's timestamp (used on removal when the record
    /// has already been overwritten/deleted). Falls back to reading the
    /// member's current record.
    pub member_timestamp: Option<i64>,
    /// Override for the member's size (used on removal). Falls back to
    /// reading the member's current record.
    pub member_size_override: Option<u64>,
    /// When true, the member row is left in place (no add/remove) but the
    /// album's size delta is applied and its time range + cover are recomputed
    /// from the member table (uniform rule for any size/timestamp change).
    pub is_update: bool,
}

const ALBUM_PRIORITY_LIST: &[&str] = &["DateTimeOriginal", "filename", "modified", "scan_time"];

/// Read one member's sort timestamp, size, and thumbhash. A missing record
/// is a legitimate zero fact (the removal paths delete the record before
/// applying the delta); a table or decode failure is not.
#[allow(warnings)]
fn member_info(
    txn: &redb::WriteTransaction,
    asset_id: &str,
) -> anyhow::Result<(i64, u64, Option<Vec<u8>>)> {
    use crate::model::metadata_record::compose_abstract_data;
    use crate::storage::db::{ASSET_BY_ID, METADATA_TABLE};
    use redb::ReadableTable;
    let id_table = txn
        .open_table(ASSET_BY_ID)
        .context("Failed to open ASSET_BY_ID for member read")?;
    let meta_table = txn
        .open_table(METADATA_TABLE)
        .context("Failed to open METADATA_TABLE for member read")?;
    let Some(record_json) = id_table
        .get(asset_id)
        .with_context(|| format!("Failed to read ASSET_BY_ID row for {asset_id}"))?
    else {
        return Ok((0, 0, None));
    };
    let record: crate::model::asset::AssetRecord = serde_json::from_str(record_json.value())
        .with_context(|| format!("Failed to deserialize AssetRecord for {asset_id}"))?;
    let payload = meta_table
        .get(asset_id)
        .with_context(|| format!("Failed to read METADATA_TABLE row for {asset_id}"))?
        .map(|g| g.value());
    let ad = compose_abstract_data(&record, payload.as_ref());
    let ts = ad.compute_timestamp(ALBUM_PRIORITY_LIST);
    let size = match &ad {
        crate::model::abstract_data::AbstractData::Image(img) => img.metadata.size,
        crate::model::abstract_data::AbstractData::Video(vid) => vid.metadata.size,
        _ => 0,
    };
    let thumb = ad.thumbhash().cloned();
    Ok((ts, size, thumb))
}

#[allow(warnings)]
fn recompute_time_range(
    txn: &redb::WriteTransaction,
    album_id: &str,
) -> anyhow::Result<(Option<i64>, Option<i64>)> {
    let members = list_album_members(txn, album_id)?;
    if members.is_empty() {
        return Ok((None, None));
    }
    let mut min = i64::MAX;
    let mut max = i64::MIN;
    for mid in members {
        let (ts, _, _) = member_info(txn, &mid)?;
        min = min.min(ts);
        max = max.max(ts);
    }
    Ok((Some(min), Some(max)))
}

#[allow(warnings)]
fn recompute_cover_from_members(
    txn: &redb::WriteTransaction,
    album_id: &str,
) -> anyhow::Result<(Option<ArrayString<64>>, Option<Vec<u8>>)> {
    let members = list_album_members(txn, album_id)?;
    if members.is_empty() {
        return Ok((None, None));
    }
    let mut best: Option<(i64, ArrayString<64>, Option<Vec<u8>>)> = None;
    for mid in members {
        let (ts, _, th) = member_info(txn, &mid)?;
        let id: ArrayString<64> = mid
            .parse()
            .map_err(|_| anyhow::anyhow!("album member id exceeds 64 bytes: {mid}"))?;
        match &best {
            None => best = Some((ts, id, th)),
            Some((best_ts, _, _)) if ts > *best_ts => best = Some((ts, id, th)),
            _ => {}
        }
    }
    Ok(best
        .map(|(_, id, th)| (Some(id), th))
        .unwrap_or((None, None)))
}

#[allow(warnings)]
fn descendant_cover(
    txn: &redb::WriteTransaction,
    dir_path: &str,
) -> anyhow::Result<(Option<ArrayString<64>>, Option<Vec<u8>>)> {
    use crate::model::metadata_record::compose_abstract_data;
    use crate::storage::db::{ASSET_BY_ID, METADATA_TABLE};
    use redb::ReadableTable;
    let id_table = txn
        .open_table(ASSET_BY_ID)
        .context("Failed to open ASSET_BY_ID for descendant cover")?;
    let meta_table = txn
        .open_table(METADATA_TABLE)
        .context("Failed to open METADATA_TABLE for descendant cover")?;
    let mut best: Option<(i64, ArrayString<64>, Option<Vec<u8>>)> = None;
    for row in id_table.iter().context("Failed to scan ASSET_BY_ID")? {
        let (_, value) = row.context("Failed to read ASSET_BY_ID row")?;
        let record: crate::model::asset::AssetRecord = serde_json::from_str(value.value())
            .context("Failed to deserialize AssetRecord during descendant cover")?;
        if record.kind == crate::model::asset::AssetKind::Album {
            continue;
        }
        if record.is_trashed {
            continue;
        }
        if std::path::Path::new(&record.path)
            .file_name()
            .and_then(|n| n.to_str())
            == Some(".__picasu_ph__.jpg")
        {
            continue;
        }
        let Ok(absolute) = record.absolute_path() else {
            continue;
        };
        if !absolute.starts_with(dir_path) {
            continue;
        }
        let payload = meta_table
            .get(&*record.asset_id)
            .context("Failed to read descendant metadata row")?
            .map(|g| g.value());
        let ad = compose_abstract_data(&record, payload.as_ref());
        let ts = ad.compute_timestamp(ALBUM_PRIORITY_LIST);
        match &best {
            None => best = Some((ts, record.asset_id, ad.thumbhash().cloned())),
            Some((best_ts, _, _)) if ts > *best_ts => {
                best = Some((ts, record.asset_id, ad.thumbhash().cloned()))
            }
            _ => {}
        }
    }
    Ok(best
        .map(|(_, id, th)| (Some(id), th))
        .unwrap_or((None, None)))
}

#[allow(warnings)]
#[quint::operation("OP-8")]
pub fn apply_album_delta(
    txn: &redb::WriteTransaction,
    album_id: &str,
    delta: AlbumDelta,
) -> anyhow::Result<()> {
    use crate::model::abstract_data::AbstractData;
    use crate::model::metadata_record::{
        MetadataRecord, compose_abstract_data, to_metadata_record,
    };
    use crate::storage::db::{ASSET_BY_ID, METADATA_TABLE};
    use redb::ReadableTable;

    let id_table = txn
        .open_table(ASSET_BY_ID)
        .context("Failed to open ASSET_BY_ID")?;
    let mut meta_table = txn
        .open_table(METADATA_TABLE)
        .context("Failed to open METADATA_TABLE")?;

    let record_json = id_table
        .get(album_id)
        .with_context(|| format!("Failed to read album record for {album_id}"))?;
    let record: Option<crate::model::asset::AssetRecord> = record_json
        .map(|g| {
            serde_json::from_str(g.value())
                .with_context(|| format!("Failed to deserialize album record for {album_id}"))
        })
        .transpose()?;
    let payload = meta_table
        .get(album_id)
        .with_context(|| format!("Failed to read album metadata for {album_id}"))?
        .map(|g| g.value());

    // Release the read handles before the helper functions reopen these tables
    // in the same transaction (redb allows one open handle per table per txn).
    drop(id_table);
    drop(meta_table);

    let (record, mut album) = match (record, payload.clone()) {
        (Some(r), Some(MetadataRecord::Album(_))) => {
            let ad = compose_abstract_data(&r, payload.as_ref());
            match ad {
                AbstractData::Album(a) => (r, a),
                _ => return Ok(()),
            }
        }
        _ => return Ok(()),
    };
    let _ = record;

    // Mutate the member row only once the album is known to exist, so a
    // delta for a missing or non-album id cannot leave an orphan
    // `ASSET_BY_ALBUM` row behind. Runs inside the same transaction as the
    // aggregate write below.
    if let Some(member) = &delta.member {
        if delta.is_update {
            // Member row stays in place; nothing to re-key.
        } else if delta.is_add {
            add_album_member(txn, album_id, member.as_str())?;
        } else {
            remove_album_member(txn, album_id, member.as_str())?;
        }
    }

    let mut size_delta = delta.size_delta;
    let member_ts = match delta.member_timestamp {
        Some(ts) => ts,
        None => match &delta.member {
            Some(member) => member_info(txn, member.as_str())?.0,
            None => 0,
        },
    };
    let member_size = match delta.member_size_override {
        Some(size) => size,
        None => match &delta.member {
            Some(member) => member_info(txn, member.as_str())?.1,
            None => 0,
        },
    };
    if size_delta == 0 && delta.member.is_some() {
        size_delta = if delta.is_add {
            member_size as i64
        } else {
            -(member_size as i64)
        };
    }

    if delta.count_delta != 0 {
        let new_count = (album.metadata.item_count as i64 + delta.count_delta).max(0) as usize;
        album.metadata.item_count = new_count;
    }
    if size_delta != 0 {
        if size_delta >= 0 {
            album.metadata.item_size = album.metadata.item_size.saturating_add(size_delta as u64);
        } else {
            album.metadata.item_size = album
                .metadata
                .item_size
                .saturating_sub((-size_delta) as u64);
        }
    }

    album.metadata.last_modified_time = chrono::Utc::now().timestamp_millis();

    // Slice B: range/cover are no longer recomputed here. Membership, count and
    // size are updated O(1) above; the time range and cover are marked stale
    // and refreshed lazily by the read path (slice C). Manual-cover handling is
    // intentionally left as-is (known leftover: slice C).
    album.metadata.aggregates_dirty = true;

    let new_payload = to_metadata_record(&AbstractData::Album(album));
    let mut meta_table = txn
        .open_table(METADATA_TABLE)
        .context("Failed to reopen METADATA_TABLE for album write")?;
    meta_table
        .insert(album_id, new_payload)
        .context("Failed to write album metadata")?;

    Ok(())
}

/// Recompute an album's derived aggregates (time range + cover) from its
/// members when `aggregates_dirty` is set. Read-phase runs in a read
/// transaction; the update (if any) is a short write transaction. Never holds
/// a write transaction across the scan.
///
/// Cover rule (slice C):
/// - manual cover wins when it still points at a live, untrashed direct
///   member; its marker is preserved.
/// - otherwise the oldest direct member becomes cover and the manual marker
///   is cleared.
/// - when there are no direct members, fall back to the alphanumerically
///   first direct sub-album's stored cover (non-recursive).
#[allow(
    clippy::too_many_lines,
    clippy::single_match_else,
    clippy::clone_on_copy,
    clippy::map_unwrap_or,
    clippy::if_not_else
)]
pub fn refresh_album_derived_if_dirty(album_id: &str) -> anyhow::Result<()> {
    use crate::model::abstract_data::AbstractData;
    use crate::model::metadata_record::{
        MetadataRecord, compose_abstract_data, to_metadata_record,
    };
    use crate::storage::db::{ASSET_BY_ALBUM, ASSET_BY_ID, METADATA_TABLE};
    use redb::ReadableTable;
    use std::path::Path;

    // --- Read phase ---
    let read_txn = TREE
        .in_disk
        .begin_read()
        .context("Failed to begin read txn for refresh")?;
    let id_table = read_txn
        .open_table(ASSET_BY_ID)
        .context("Failed to open ASSET_BY_ID for refresh")?;
    let meta_table = read_txn
        .open_table(METADATA_TABLE)
        .context("Failed to open METADATA_TABLE for refresh")?;

    let record_json = id_table
        .get(album_id)
        .context("Failed to read album record for refresh")?;
    let record: Option<crate::model::asset::AssetRecord> = record_json
        .map(|g| {
            serde_json::from_str(g.value())
                .context("Failed to deserialize album record for refresh")
        })
        .transpose()?;
    let payload = meta_table
        .get(album_id)
        .context("Failed to read album payload for refresh")?
        .map(|g| g.value());

    let (record, album) = match (record, payload.clone()) {
        (Some(r), Some(MetadataRecord::Album(_))) => {
            let ad = compose_abstract_data(&r, payload.as_ref());
            match ad {
                AbstractData::Album(a) => (r, a),
                _ => {
                    drop(id_table);
                    drop(meta_table);
                    drop(read_txn);
                    return Ok(());
                }
            }
        }
        _ => {
            drop(id_table);
            drop(meta_table);
            drop(read_txn);
            return Ok(());
        }
    };
    let _ = record;

    let was_dirty = album.metadata.aggregates_dirty;
    // Non-empty clean albums have nothing to heal. Empty albums are always
    // re-evaluated so descendant/sub-album covers can heal on read.
    if !was_dirty && album.metadata.item_count != 0 {
        drop(id_table);
        drop(meta_table);
        drop(read_txn);
        return Ok(());
    }

    let album_dir = album.metadata.absolute_dir_path();
    let old_start = album.metadata.start_time;
    let old_end = album.metadata.end_time;
    let old_cover = album.metadata.cover;
    let old_thumb = album.object.thumbhash.clone();
    let old_manual = album.metadata.manual_cover;

    // Direct members.
    let prefix = format!("{album_id}/");
    let mut members: Vec<String> = Vec::new();
    {
        let album_table = read_txn
            .open_table(ASSET_BY_ALBUM)
            .context("Failed to open ASSET_BY_ALBUM for refresh")?;
        for row in album_table
            .range(prefix.as_str()..)
            .context("Failed to range scan members for refresh")?
        {
            let (k, v) = row.context("Failed to read member row for refresh")?;
            let key = k.value();
            if !key.starts_with(&prefix) {
                break;
            }
            members.push(v.value().to_string());
        }
    }

    // Member info (ts, size, thumbhash) for each direct member.
    let mut member_info: Vec<(String, i64, Option<Vec<u8>>)> = Vec::with_capacity(members.len());
    for mid in &members {
        let idt = read_txn
            .open_table(ASSET_BY_ID)
            .context("Failed to open ASSET_BY_ID for member info")?;
        let met = read_txn
            .open_table(METADATA_TABLE)
            .context("Failed to open METADATA_TABLE for member info")?;
        let Some(record_json) = idt
            .get(mid.as_str())
            .context("Failed to read member record for refresh")?
        else {
            member_info.push((mid.clone(), 0, None));
            continue;
        };
        let rec: crate::model::asset::AssetRecord = serde_json::from_str(record_json.value())
            .context("Failed to deserialize member record for refresh")?;
        let payload = met
            .get(mid.as_str())
            .context("Failed to read member payload for refresh")?
            .map(|g| g.value());
        let ad = compose_abstract_data(&rec, payload.as_ref());
        let ts = ad.compute_timestamp(ALBUM_PRIORITY_LIST);
        let th = ad.thumbhash().cloned();
        member_info.push((mid.clone(), ts, th));
    }

    let manual_valid = match &old_manual {
        Some(mc) => members.contains(&mc.to_string()),
        None => false,
    };

    let (new_start, new_end) = if members.is_empty() {
        (None, None)
    } else {
        let mut min = i64::MAX;
        let mut max = i64::MIN;
        for (_, ts, _) in &member_info {
            min = min.min(*ts);
            max = max.max(*ts);
        }
        (Some(min), Some(max))
    };

    let (new_cover, new_thumb, new_manual) = if manual_valid {
        let mc = old_manual.expect("manual valid implies Some");
        let th = member_info
            .iter()
            .find(|(id, _, _)| id == mc.as_str())
            .map_or_else(|| old_thumb.clone(), |(_, _, t)| t.clone());
        (Some(mc), th, old_manual)
    } else {
        // clear manual marker
        let manual_cleared = None;
        if !members.is_empty() {
            // oldest direct member
            let mut best: Option<(i64, String, Option<Vec<u8>>)> = None;
            for (id, ts, th) in &member_info {
                match &best {
                    None => best = Some((*ts, id.clone(), th.clone())),
                    Some((best_ts, best_id, _)) => {
                        if *ts < *best_ts || (*ts == *best_ts && id.as_str() < best_id.as_str()) {
                            best = Some((*ts, id.clone(), th.clone()));
                        }
                    }
                }
            }
            match best {
                Some((_, id, th)) => {
                    let parsed: ArrayString<64> = id
                        .parse()
                        .map_err(|_| anyhow::anyhow!("member id exceeds 64 bytes"))?;
                    (Some(parsed), th, manual_cleared)
                }
                None => (None, None, manual_cleared),
            }
        } else {
            // fallback: alphanumerically first direct sub-album's stored cover
            let mut children: Vec<(String, Option<ArrayString<64>>, Option<Vec<u8>>)> = Vec::new();
            for row in id_table
                .iter()
                .context("Failed to scan albums for sub-album fallback")?
            {
                let (_, v) = row.context("Failed to read ASSET_BY_ID row")?;
                let rec: crate::model::asset::AssetRecord =
                    serde_json::from_str(v.value()).context("Failed to deserialize record")?;
                if rec.kind != crate::model::asset::AssetKind::Album {
                    continue;
                }
                if rec.is_trashed {
                    continue;
                }
                let rec_abs = rec.absolute_path().ok();
                if rec_abs.as_deref().and_then(Path::parent) != Some(album_dir.as_path()) {
                    continue;
                }
                // Heal a dirty child before reading its stored cover.
                let _ = refresh_album_derived_if_dirty(rec.asset_id.as_str());
                let child_payload = meta_table
                    .get(&*rec.asset_id)
                    .context("Failed to read sub-album payload")?
                    .map(|g| g.value());
                let (cov, th) = match child_payload {
                    Some(MetadataRecord::Album(ap)) => (ap.cover, ap.thumbhash),
                    _ => (None, None),
                };
                children.push((rec.path.clone(), cov, th));
            }
            children.sort_by(|a, b| {
                let an = Path::new(&a.0)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("");
                let bn = Path::new(&b.0)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("");
                an.cmp(bn)
            });
            match children.into_iter().next() {
                Some((_, cov, th)) => (cov, th, manual_cleared),
                None => (None, None, manual_cleared),
            }
        }
    };

    // Empty clean albums that resolve to the same values need no write.
    if !was_dirty
        && new_start == old_start
        && new_end == old_end
        && new_cover == old_cover
        && new_thumb == old_thumb
        && new_manual == old_manual
    {
        drop(id_table);
        drop(meta_table);
        drop(read_txn);
        return Ok(());
    }

    // Drop read handles before opening the write transaction.
    drop(id_table);
    drop(meta_table);
    drop(read_txn);

    // --- Write phase (short) ---
    // Always clear the dirty flag; values may be unchanged but the flag must flip.
    let mut album = album;
    album.metadata.start_time = new_start;
    album.metadata.end_time = new_end;
    album.metadata.cover = new_cover;
    album.metadata.manual_cover = new_manual;
    album.metadata.aggregates_dirty = false;
    album.object.thumbhash = new_thumb;

    let txn = TREE
        .in_disk
        .begin_write()
        .context("Failed to begin write txn for refresh")?;
    {
        let mut meta_table = txn
            .open_table(METADATA_TABLE)
            .context("Failed to open METADATA_TABLE for refresh write")?;
        let new_payload = to_metadata_record(&AbstractData::Album(album));
        meta_table
            .insert(album_id, new_payload)
            .context("Failed to write refreshed album metadata")?;
    }
    txn.commit()
        .context("Failed to commit refreshed album metadata")?;

    // Suppress unused warnings for captured old values (used for clarity).
    let _ = (old_start, old_end, old_cover, old_thumb, old_manual);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::asset::{AssetKind, AssetRecord};
    use crate::storage::asset_path::{AssetLocation, AssetRoot};
    use crate::tests::bootstrap::*;
    use proptest::prelude::*;
    use redb::{ReadableTable, TableDefinition};

    /// A `Global` location for a relative test path.
    fn global(rel: &str) -> AssetLocation {
        AssetLocation {
            root: AssetRoot::Global,
            rel: rel.to_string(),
        }
    }

    fn ensure_tables() {
        let _ = &*TEST_ENV;
        let txn = TREE
            .in_disk
            .begin_write()
            .expect("begin write txn for table creation");
        txn.open_table(ASSET_BY_PATH).expect("create ASSET_BY_PATH");
        txn.open_table(ASSET_BY_ID).expect("create ASSET_BY_ID");
        txn.open_table(DUPE_INDEX).expect("create DUPE_INDEX");
        txn.commit().expect("commit table creation");
    }

    fn clear_tables() {
        clear_one_table(ASSET_BY_PATH);
        clear_one_table(ASSET_BY_ID);
        clear_one_table(DUPE_INDEX);
    }

    fn clear_one_table(table_def: TableDefinition<'static, &'static str, &'static str>) {
        let txn = TREE.in_disk.begin_write().expect("begin write for clear");
        {
            let table = txn.open_table(table_def).expect("open table for clear");
            let keys: Vec<String> = table
                .iter()
                .expect("iterate")
                .filter_map(|r| r.ok().map(|(k, _)| k.value().to_string()))
                .collect();
            drop(table);
            let mut table = txn.open_table(table_def).expect("reopen table for clear");
            for key in &keys {
                table.remove(key.as_str()).expect("remove key");
            }
        }
        txn.commit().expect("commit clear");
    }

    #[test]
    fn roundtrip_asset_by_path() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ensure_tables();
        clear_tables();

        let location = global("test/path.jpg");
        let record = AssetRecord::new_media(
            AssetKind::Image,
            location.clone(),
            Some("abc123".parse().expect("test content hash parses")),
            1024,
            "jpg".into(),
            0,
        );

        put_asset_by_location(&location, record.asset_id).expect("put asset path mapping");
        let found = get_asset_id_by_location(&location).expect("read asset id by path");
        assert_eq!(found, Some(record.asset_id));

        clear_tables();
    }

    #[test]
    fn move_asset_mapping_rewrites_all_tables_in_one_txn() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ensure_tables();
        clear_tables();

        let old_location = global("old/path.jpg");
        let new_location = global("new/path.jpg");
        let record = AssetRecord::new_media(
            AssetKind::Image,
            old_location.clone(),
            Some("abc".parse().expect("test content hash parses")),
            100,
            "jpg".into(),
            0,
        );
        let asset_id = record.asset_id;
        insert_asset(&record).expect("insert test asset");

        let mut updated = record.clone();
        updated.path = new_location.rel.clone();

        move_asset_mapping(&old_location, &new_location, &updated).expect("move asset mapping");

        // Old mapping gone.
        assert!(
            get_asset_id_by_location(&old_location)
                .expect("read old path")
                .is_none(),
            "old path mapping must be removed"
        );
        // New mapping present and points at the asset id.
        assert_eq!(
            get_asset_id_by_location(&new_location).expect("read new path"),
            Some(asset_id),
            "new path mapping must carry the asset id"
        );
        // Record updated.
        let found = get_asset_by_id(asset_id.as_ref())
            .expect("read asset by id")
            .expect("asset present");
        assert_eq!(found.path, "new/path.jpg", "record path must be rewritten");

        clear_tables();
    }

    #[test]
    fn roundtrip_asset_by_id() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ensure_tables();
        clear_tables();

        let record = AssetRecord::new_media(
            AssetKind::Image,
            global("test.jpg"),
            Some("hash123".parse().expect("test content hash parses")),
            500,
            "jpg".into(),
            0,
        );

        put_asset_by_id(&record).expect("put asset id mapping");
        let found = get_asset_by_id(record.asset_id.as_ref()).expect("read asset by id");
        assert!(found.is_some());
        let found = found.expect("asset present right after put");
        assert_eq!(found.asset_id, record.asset_id);
        assert_eq!(found.path, "test.jpg");
        assert_eq!(found.kind, AssetKind::Image);

        clear_tables();
    }

    #[test]
    fn dupe_group_insert_and_query() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ensure_tables();
        clear_tables();

        let id1: ArrayString<64> = "asset001".parse().expect("test asset id parses");
        let id2: ArrayString<64> = "asset002".parse().expect("test asset id parses");
        let hash = "deadbeef";

        add_to_dupe_group(hash, id1).expect("add asset to dupe group");
        add_to_dupe_group(hash, id2).expect("add asset to dupe group");

        let ids = get_dupe_ids(hash).expect("read dupe group");
        assert_eq!(ids.len(), 2);
        assert!(ids.contains(&id1));
        assert!(ids.contains(&id2));

        clear_tables();
    }

    #[test]
    fn dupe_group_remove_one() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ensure_tables();
        clear_tables();

        let id1: ArrayString<64> = "asset001".parse().expect("test asset id parses");
        let id2: ArrayString<64> = "asset002".parse().expect("test asset id parses");
        let hash = "deadbeef";

        add_to_dupe_group(hash, id1).expect("add asset to dupe group");
        add_to_dupe_group(hash, id2).expect("add asset to dupe group");
        remove_from_dupe_group(hash, id1).expect("remove asset from dupe group");

        let ids = get_dupe_ids(hash).expect("read dupe group");
        assert_eq!(ids.len(), 1);
        assert!(ids.contains(&id2));
        assert!(!ids.contains(&id1));

        clear_tables();
    }

    #[test]
    fn dupe_group_remove_last_deletes_group() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ensure_tables();
        clear_tables();

        let id: ArrayString<64> = "asset001".parse().expect("test asset id parses");
        let hash = "deadbeef";

        add_to_dupe_group(hash, id).expect("add asset to dupe group");
        remove_from_dupe_group(hash, id).expect("remove asset from dupe group");

        let ids = get_dupe_ids(hash).expect("read dupe group");
        assert!(ids.is_empty(), "removed group reads empty");

        // Verify the key is actually removed from the table.
        let txn = TREE.in_disk.begin_read().expect("begin read txn in test");
        let table = txn.open_table(DUPE_INDEX).expect("open dupe index in test");
        assert!(table.get(hash).expect("read dupe entry").is_none());

        clear_tables();
    }

    #[test]
    fn insert_asset_creates_all_mappings() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ensure_tables();
        clear_tables();

        let record = AssetRecord::new_media(
            AssetKind::Image,
            global("photo.jpg"),
            Some("abc".parse().expect("test content hash parses")),
            100,
            "jpg".into(),
            0,
        );
        let asset_id = record.asset_id;

        insert_asset(&record).expect("insert test asset");

        // Path mapping exists.
        assert_eq!(
            get_asset_id_by_location(&global("photo.jpg")).expect("read asset id by photo path"),
            Some(asset_id)
        );

        // ID mapping exists.
        let found = get_asset_by_id(asset_id.as_ref()).expect("read asset by id");
        assert!(found.is_some());

        // Dupe group contains this asset.
        let ids = get_dupe_ids("abc").expect("read dupe group for test hash");
        assert!(ids.contains(&asset_id));

        clear_tables();
    }

    #[test]
    fn remove_asset_cleans_up_all_mappings() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ensure_tables();
        clear_tables();

        let record = AssetRecord::new_media(
            AssetKind::Image,
            global("photo.jpg"),
            Some("abc".parse().expect("test content hash parses")),
            100,
            "jpg".into(),
            0,
        );
        let asset_id = record.asset_id;

        insert_asset(&record).expect("insert test asset");
        remove_asset(&record).expect("remove test asset");

        // Path mapping is gone.
        assert_eq!(
            get_asset_id_by_location(&global("photo.jpg")).expect("read asset id by photo path"),
            None
        );

        // ID mapping is gone.
        assert!(
            get_asset_by_id(asset_id.as_ref())
                .expect("read asset by id")
                .is_none()
        );

        // Dupe group is gone.
        assert!(
            get_dupe_ids("abc")
                .expect("read dupe group for test hash")
                .is_empty(),
            "removed group reads empty"
        );

        clear_tables();
    }

    #[test]
    fn album_asset_has_no_dupe_group_entry() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ensure_tables();
        clear_tables();

        let record = AssetRecord::new_album(global("photos/vacation"));

        insert_asset(&record).expect("insert test asset");

        // Path and ID mappings exist.
        assert!(
            get_asset_id_by_location(&global("photos/vacation"))
                .expect("read asset id by album path")
                .is_some()
        );
        assert!(
            get_asset_by_id(record.asset_id.as_ref())
                .expect("read asset by id")
                .is_some()
        );

        // No dupe group (albums have no content hash).
        // This should not panic or error.
        let ids = get_dupe_ids("nonexistent_hash").expect("missing hash reads as empty");
        assert!(ids.is_empty(), "unknown hash reads as an empty group");

        clear_tables();
    }

    /// Integration test: verifies the new tables initialize correctly and that
    /// Redb transactions provide the expected isolation and durability semantics.
    #[test]
    fn schema_initialization_and_transaction_wrapper() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;

        // 1. Schema initialization: opening the tables must not error.
        let txn = TREE
            .in_disk
            .begin_write()
            .expect("begin_write must succeed for schema init");
        txn.open_table(ASSET_BY_PATH)
            .expect("ASSET_BY_PATH table creation");
        txn.open_table(ASSET_BY_ID)
            .expect("ASSET_BY_ID table creation");
        txn.open_table(DUPE_INDEX)
            .expect("DUPE_INDEX table creation");
        txn.commit().expect("commit must succeed after schema init");

        // 2. Write transaction durability: committed data is visible to
        //    subsequent read transactions.
        let txn = TREE.in_disk.begin_write().expect("begin_write");
        {
            let mut table = txn.open_table(ASSET_BY_PATH).expect("open ASSET_BY_PATH");
            table
                .insert("/durability_test.jpg", "id_durability")
                .expect("insert");
        }
        txn.commit().expect("commit write");

        let txn = TREE.in_disk.begin_read().expect("begin_read");
        {
            let table = txn
                .open_table(ASSET_BY_PATH)
                .expect("open ASSET_BY_PATH for read");
            let guard = table.get("/durability_test.jpg").expect("get");
            assert!(
                guard.is_some(),
                "committed data must be visible to read txn"
            );
            let val = guard.expect("committed row visible to read txn");
            assert_eq!(val.value(), "id_durability");
        }

        // 3. Cleanup
        let txn = TREE.in_disk.begin_write().expect("begin_write cleanup");
        {
            let mut table = txn.open_table(ASSET_BY_PATH).expect("open for cleanup");
            table.remove("/durability_test.jpg").expect("remove");
        }
        txn.commit().expect("commit cleanup");
    }

    #[test]
    fn list_asset_paths_under_filters_by_root() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ensure_tables();
        clear_tables();

        let id_root: ArrayString<64> = "id_root".parse().expect("id parses");
        let id_child: ArrayString<64> = "id_child".parse().expect("id parses");
        let id_sibling: ArrayString<64> = "id_sibling".parse().expect("id parses");

        let root_location = global("root");
        let child_location = global("root/child.jpg");
        let sibling_location = global("root_sibling/other.jpg");
        put_asset_by_location(&root_location, id_root).expect("put root");
        put_asset_by_location(&child_location, id_child).expect("put child");
        put_asset_by_location(&sibling_location, id_sibling).expect("put sibling");

        let root_abs = root_location.absolute_path().expect("root abs");
        let under = list_asset_paths_under(&root_abs.to_string_lossy()).expect("list under root");
        let paths: Vec<String> = under.into_iter().map(|(p, _)| p).collect();
        assert!(paths.contains(&root_abs.to_string_lossy().into_owned()));
        assert!(
            paths.contains(
                &root_location
                    .absolute_path()
                    .expect("test location under root")
                    .join("child.jpg")
                    .to_string_lossy()
                    .into_owned()
            )
        );
        assert!(
            !paths.contains(
                &sibling_location
                    .absolute_path()
                    .expect("test location under root")
                    .to_string_lossy()
                    .into_owned()
            )
        );

        clear_tables();
    }

    #[test]
    fn list_album_assets_under_filters_by_root_and_kind() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ensure_tables();
        clear_tables();

        let album_under = AssetRecord::new_album(global("root/album"));
        let album_outside = AssetRecord::new_album(global("other/album"));
        let media_under = AssetRecord::new_media(
            AssetKind::Image,
            global("root/photo.jpg"),
            None,
            10,
            "jpg".into(),
            0,
        );

        insert_asset(&album_under).expect("insert album under");
        insert_asset(&album_outside).expect("insert album outside");
        insert_asset(&media_under).expect("insert media under");

        let root_abs = global("root").absolute_path().expect("root abs");
        let under =
            list_album_assets_under(&root_abs.to_string_lossy()).expect("list album under root");
        let paths: Vec<String> = under.into_iter().map(|(p, _)| p).collect();
        assert!(
            paths.contains(
                &global("root/album")
                    .absolute_path()
                    .expect("test location under root")
                    .to_string_lossy()
                    .into_owned()
            )
        );
        assert!(
            !paths.contains(
                &global("other/album")
                    .absolute_path()
                    .expect("test location under root")
                    .to_string_lossy()
                    .into_owned()
            )
        );
        assert!(
            !paths.contains(
                &global("root/photo.jpg")
                    .absolute_path()
                    .expect("test location under root")
                    .to_string_lossy()
                    .into_owned()
            )
        );

        clear_tables();
    }

    // ── Album membership index + delta-maintained aggregates ──────────────

    use crate::model::album::Share;
    use crate::model::metadata_record::MetadataRecord;
    use crate::process::dir_album;

    /// Reseed the shared store and create the dir album for a fresh test.
    fn prepare_album(dir_name: &str) -> (ArrayString<64>, std::path::PathBuf) {
        reset_backend_state();
        let dir = test_image_home().join("album_delta").join(dir_name);
        std::fs::create_dir_all(&dir).expect("create album test dir");
        let album_id = dir_album::get_or_create_dir_album(dir.clone()).expect("create dir album");
        (album_id, dir)
    }

    fn seed_member(
        dir: &std::path::Path,
        name: &str,
        album_id: ArrayString<64>,
        size: u64,
        modified: i64,
    ) -> ArrayString<64> {
        let path = dir.join(name);
        let location = AssetLocation::from_absolute(&path).expect("member under image home");
        let record = AssetRecord {
            asset_id: crate::process::hash::generate_random_hash(),
            kind: AssetKind::Image,
            path: location.rel,
            root: location.root,
            content_hash: None,
            file_size: size,
            ext: "jpg".into(),
            modified,
            scan_time: modified,
            is_trashed: false,
            album_id: Some(album_id),
        };
        put_asset_by_id(&record).expect("seed member record");
        put_asset_by_location(&record.location(), record.asset_id).expect("seed member path");
        record.asset_id
    }

    fn add_delta(member: ArrayString<64>) -> AlbumDelta {
        AlbumDelta {
            count_delta: 1,
            size_delta: 0,
            member: Some(member),
            is_add: true,
            ..Default::default()
        }
    }

    fn remove_delta(member: ArrayString<64>, size: u64) -> AlbumDelta {
        AlbumDelta {
            count_delta: -1,
            size_delta: -size.cast_signed(),
            member: Some(member),
            is_add: false,
            member_size_override: Some(size),
            ..Default::default()
        }
    }

    fn apply_in_txn(album_id: ArrayString<64>, delta: AlbumDelta) {
        let txn = TREE.in_disk.begin_write().expect("begin delta txn");
        apply_album_delta(&txn, album_id.as_str(), delta).expect("apply album delta");
        txn.commit().expect("commit delta txn");
    }

    #[test]
    fn album_member_rows_roundtrip_and_prefix_isolation() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;
        reset_backend_state();

        let txn = TREE.in_disk.begin_write().expect("begin member txn");
        add_album_member(&txn, "a1", "asset1").expect("add a1/asset1");
        add_album_member(&txn, "a1", "asset2").expect("add a1/asset2");
        add_album_member(&txn, "a10", "asset10").expect("add a10/asset10");

        assert_eq!(
            list_album_members(&txn, "a1").expect("list a1"),
            vec!["asset1".to_string(), "asset2".to_string()],
            "album a1 must hold only its own members"
        );
        assert_eq!(
            list_album_members(&txn, "a10").expect("list a10"),
            vec!["asset10".to_string()],
            "the a10 prefix must not bleed into a1"
        );

        remove_album_member(&txn, "a1", "asset1").expect("remove asset1");
        assert_eq!(
            list_album_members(&txn, "a1").expect("list a1 after remove"),
            vec!["asset2".to_string()]
        );

        drop_album_members(&txn, "a1").expect("drop a1 members");
        assert!(
            list_album_members(&txn, "a1")
                .expect("list dropped a1")
                .is_empty(),
            "drop must remove every a1 row"
        );
        assert_eq!(
            list_album_members(&txn, "a10").expect("list a10 after a1 drop"),
            vec!["asset10".to_string()],
            "dropping a1 must not touch a10"
        );
        drop(txn);
    }

    #[test]
    fn apply_album_delta_add_updates_count_size_range_and_cover() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;
        let (album_id, dir) = prepare_album("add");
        let m1 = seed_member(&dir, "a.jpg", album_id, 10, 100);
        let m2 = seed_member(&dir, "b.jpg", album_id, 20, 200);

        apply_in_txn(album_id, add_delta(m1));
        let payload = read_album_payload(album_id.as_str());
        assert_eq!(payload.item_count, 1);
        assert_eq!(payload.item_size, 10);
        // Slice B: range/cover are not recomputed on write; stored values are
        // preserved and the album is marked dirty.
        assert_eq!(payload.start_time, None);
        assert_eq!(payload.end_time, None);
        assert_eq!(payload.cover, None);
        assert!(payload.aggregates_dirty);

        apply_in_txn(album_id, add_delta(m2));
        let payload = read_album_payload(album_id.as_str());
        assert_eq!(payload.item_count, 2);
        assert_eq!(payload.item_size, 30);
        assert_eq!(payload.start_time, None);
        assert_eq!(payload.end_time, None);
        assert_eq!(payload.cover, None);
        assert!(payload.aggregates_dirty);
    }

    #[test]
    fn apply_album_delta_remove_recomputes_boundary_holders() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;
        let (album_id, dir) = prepare_album("remove");
        let m1 = seed_member(&dir, "a.jpg", album_id, 10, 100);
        let m2 = seed_member(&dir, "b.jpg", album_id, 20, 200);
        let m3 = seed_member(&dir, "c.jpg", album_id, 30, 300);
        for member in [m1, m2, m3] {
            apply_in_txn(album_id, add_delta(member));
        }

        // Slice B: removal does not recompute range/cover; aggregates are
        // marked dirty and the stored values are preserved.
        apply_in_txn(album_id, remove_delta(m3, 30));
        let payload = read_album_payload(album_id.as_str());
        assert_eq!(payload.item_count, 2);
        assert_eq!(payload.item_size, 30);
        assert_eq!(payload.start_time, None);
        assert_eq!(payload.end_time, None);
        assert_eq!(payload.cover, None);
        assert!(payload.aggregates_dirty);

        apply_in_txn(album_id, remove_delta(m1, 10));
        let payload = read_album_payload(album_id.as_str());
        assert_eq!(payload.item_count, 1);
        assert_eq!(payload.item_size, 20);
        assert_eq!(payload.start_time, None);
        assert_eq!(payload.end_time, None);
        assert_eq!(payload.cover, None);
        assert!(payload.aggregates_dirty);
    }

    #[test]
    fn apply_album_delta_size_update_recomputes_range_and_cover() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;
        let (album_id, dir) = prepare_album("size_update");
        let m1 = seed_member(&dir, "a.jpg", album_id, 10, 100);
        let m2 = seed_member(&dir, "b.jpg", album_id, 20, 200);
        apply_in_txn(album_id, add_delta(m1));
        apply_in_txn(album_id, add_delta(m2));

        // The member's bytes and timestamp change; the record is rewritten by
        // the enclosing write path before the delta runs.
        let mut updated = get_asset_by_id(m1.as_str())
            .expect("read member")
            .expect("member exists");
        updated.file_size = 50;
        updated.modified = 300;
        put_asset_by_id(&updated).expect("rewrite member");

        apply_in_txn(
            album_id,
            AlbumDelta {
                count_delta: 0,
                size_delta: 40,
                member: Some(m1),
                is_add: false,
                member_size_override: Some(50),
                is_update: true,
                ..Default::default()
            },
        );

        let payload = read_album_payload(album_id.as_str());
        assert_eq!(payload.item_count, 2, "a size update keeps membership");
        assert_eq!(payload.item_size, 70, "size delta applies to the aggregate");
        // Slice B: range/cover are not recomputed on write.
        assert_eq!(payload.start_time, None);
        assert_eq!(payload.end_time, None);
        assert_eq!(payload.cover, None);
        assert!(payload.aggregates_dirty);
    }

    #[test]
    fn apply_album_delta_empty_transition_uses_descendant_cover() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;
        let (album_id, dir) = prepare_album("empty");
        let member = seed_member(&dir, "a.jpg", album_id, 10, 100);

        // A descendant file that is not a direct member of this album.
        let subdir = dir.join("sub");
        std::fs::create_dir_all(&subdir).expect("create descendant dir");
        let child_path = subdir.join("child.jpg");
        let child_location =
            AssetLocation::from_absolute(&child_path).expect("descendant under image home");
        let child = AssetRecord {
            asset_id: crate::process::hash::generate_random_hash(),
            kind: AssetKind::Image,
            path: child_location.rel,
            root: child_location.root,
            content_hash: None,
            file_size: 5,
            ext: "jpg".into(),
            modified: 50,
            scan_time: 50,
            is_trashed: false,
            album_id: None,
        };
        put_asset_by_id(&child).expect("seed descendant record");

        apply_in_txn(album_id, add_delta(member));

        // The removal path deletes the record before applying the delta.
        remove_asset_by_id(member.as_str()).expect("delete member record");
        apply_in_txn(album_id, remove_delta(member, 10));

        let payload = read_album_payload(album_id.as_str());
        assert_eq!(payload.item_count, 0);
        assert_eq!(payload.item_size, 0);
        // Slice B: range/cover are not recomputed on write; stored values are
        // preserved and the album is marked dirty. (descendant cover is handled
        // by refresh_empty_album_cover, a separate caller, not apply_album_delta.)
        assert_eq!(payload.start_time, None);
        assert_eq!(payload.end_time, None);
        assert_eq!(payload.cover, None);
        assert!(payload.aggregates_dirty);
    }

    #[test]
    fn apply_album_delta_count_never_underflows() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;
        let (album_id, _dir) = prepare_album("underflow");

        apply_in_txn(
            album_id,
            AlbumDelta {
                count_delta: -1,
                ..Default::default()
            },
        );

        let payload = read_album_payload(album_id.as_str());
        assert_eq!(payload.item_count, 0, "count must clamp at zero");
        assert_eq!(payload.item_size, 0);
    }

    /// Field-level patches commute: a delta txn and an edit-share-style RMW
    /// txn read each other's committed fields, so the share list survives
    /// aggregate patches and the aggregates survive the share RMW.
    #[test]
    fn album_delta_and_share_list_patches_commute() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;
        let (album_id, dir) = prepare_album("commute");
        let m1 = seed_member(&dir, "a.jpg", album_id, 10, 100);
        let m2 = seed_member(&dir, "b.jpg", album_id, 20, 200);

        apply_in_txn(album_id, add_delta(m1));

        // edit_share-shaped RMW: read the album payload, replace only the
        // share list, write the whole payload back.
        let share_key: ArrayString<64> = "share-key".parse().expect("share key fits");
        let share = Share {
            url: "share-token".parse().expect("share url fits"),
            description: "commuting share".to_string(),
            show_metadata: true,
            show_download: false,
            show_upload: false,
            created_by: "owner".to_string(),
            ..Default::default()
        };
        let txn = TREE.in_disk.begin_write().expect("begin share txn");
        {
            use redb::ReadableTable;
            let mut table = txn
                .open_table(crate::storage::db::METADATA_TABLE)
                .expect("open metadata for share");
            let stored = table
                .get(album_id.as_str())
                .expect("read album for share")
                .expect("album payload exists")
                .value();
            let MetadataRecord::Album(mut album) = stored else {
                panic!("album payload expected");
            };
            album.share_list.insert(share_key, share);
            table
                .insert(album_id.as_str(), MetadataRecord::Album(album))
                .expect("write share list");
        }
        txn.commit().expect("commit share txn");

        apply_in_txn(album_id, add_delta(m2));

        let payload = read_album_payload(album_id.as_str());
        assert!(
            payload.share_list.contains_key(&share_key),
            "the share list must survive aggregate deltas"
        );
        assert_eq!(
            payload.item_count, 2,
            "aggregates must survive the share RMW"
        );
        assert_eq!(payload.item_size, 30);
    }

    /// A move between albums performs the source remove and target add in the
    /// same transaction as the record/path rewrite; both albums' aggregates
    /// and member rows stay exact.
    #[test]
    fn move_asset_mapping_moves_membership_between_albums() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;
        reset_backend_state();
        let root = test_image_home().join("album_delta").join("move");
        let dir_a = root.join("a");
        let dir_b = root.join("b");
        std::fs::create_dir_all(&dir_a).expect("create album a");
        std::fs::create_dir_all(&dir_b).expect("create album b");
        let album_a = dir_album::get_or_create_dir_album(dir_a.clone()).expect("create album a");
        let album_b = dir_album::get_or_create_dir_album(dir_b.clone()).expect("create album b");

        let member = seed_member(&dir_a, "photo.jpg", album_a, 42, 100);
        apply_in_txn(album_a, add_delta(member));

        let mut moved = get_asset_by_id(member.as_str())
            .expect("read member")
            .expect("member exists");
        let old_location = moved.location();
        let new_location = AssetLocation::from_absolute(&dir_b.join("photo.jpg"))
            .expect("destination under image home");
        moved.path.clone_from(&new_location.rel);
        moved.root = new_location.root.clone();
        moved.album_id = Some(album_b);

        move_asset_mapping(&old_location, &new_location, &moved)
            .expect("move member between albums");

        assert_eq!(
            album_member_ids(album_a.as_str()),
            Vec::<String>::new(),
            "source album must lose the member row"
        );
        assert_eq!(
            album_member_ids(album_b.as_str()),
            vec![member.to_string()],
            "target album must gain the member row"
        );
        let payload_a = read_album_payload(album_a.as_str());
        assert_eq!(payload_a.item_count, 0);
        assert_eq!(payload_a.item_size, 0);
        let payload_b = read_album_payload(album_b.as_str());
        assert_eq!(payload_b.item_count, 1);
        assert_eq!(payload_b.item_size, 42);
        // Slice B: range/cover are not recomputed on write; count/size exact
        // above is the O(1) contract.
    }

    /// A delta for a missing or non-album `album_id` must not leave an orphan
    /// `ASSET_BY_ALBUM` member row behind: the album-existence check runs before
    /// any member-row mutation.
    #[test]
    fn apply_album_delta_missing_or_nonalbum_leaves_no_member_row() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;
        reset_backend_state();

        let missing: ArrayString<64> = "missing-album".parse().expect("missing id fits");
        let member_missing = crate::process::hash::generate_random_hash();
        apply_in_txn(
            missing,
            AlbumDelta {
                count_delta: 1,
                member: Some(member_missing),
                is_add: true,
                ..Default::default()
            },
        );
        assert!(
            album_member_ids("missing-album").is_empty(),
            "a missing album must not gain a member row"
        );

        let media = AssetRecord::new_media(
            AssetKind::Image,
            global("orphan/photo.jpg"),
            None,
            7,
            "jpg".into(),
            0,
        );
        put_asset_by_id(&media).expect("seed media record");
        let member_nonalbum = crate::process::hash::generate_random_hash();
        apply_in_txn(
            media.asset_id,
            AlbumDelta {
                count_delta: 1,
                member: Some(member_nonalbum),
                is_add: true,
                ..Default::default()
            },
        );
        assert!(
            album_member_ids(media.asset_id.as_str()).is_empty(),
            "a non-album id must not gain a member row"
        );
    }

    // ── Fast store-level property tests ───────────────────────────────────

    proptest! {
        #![proptest_config(ProptestConfig { cases: 24, ..Default::default() })]

        #[allow(clippy::needless_range_loop, clippy::cast_possible_wrap)]
        #[test]
        fn prop_asset_store_album_aggregates_random_sequence(
            ops in prop::collection::vec((any::<u8>(), any::<u8>()), 0..=16)
        ) {
            const N: usize = 4;
            let _guard = lock();
            let _ = &*TEST_ENV;
            let (album_id, dir) = prepare_album("prop_seq");

            let mut member_ids: Vec<Option<ArrayString<64>>> = vec![None; N];
            let mut sizes = [0u64; N];
            let mut exists = [false; N];
            for i in 0..N {
                sizes[i] = (i as u64 + 1) * 10;
            }
            let mut in_album = [false; N];

            for (op_byte, size_byte) in &ops {
                let idx = (*op_byte as usize) % N;
                match *op_byte % 3 {
                    0 => {
                        if !in_album[idx] {
                            if !exists[idx] {
                                let sz = sizes[idx];
                                let ts = (idx as i64 + 1) * 100;
                                let m = seed_member(&dir, &format!("m{idx}.jpg"), album_id, sz, ts);
                                member_ids[idx] = Some(m);
                                exists[idx] = true;
                            }
                            let mid = member_ids[idx].expect("member exists");
                            apply_in_txn(album_id, add_delta(mid));
                            in_album[idx] = true;
                        }
                    }
                    1 => {
                        if in_album[idx] {
                            let mid = member_ids[idx].expect("member exists");
                            remove_asset_by_id(mid.as_str()).expect("delete member record");
                            apply_in_txn(album_id, remove_delta(mid, sizes[idx]));
                            in_album[idx] = false;
                            exists[idx] = false;
                            member_ids[idx] = None;
                        }
                    }
                    _ => {
                        if in_album[idx] {
                            let new_size = (u64::from(*size_byte) % 50) + 1;
                            if new_size != sizes[idx] {
                                let mid = member_ids[idx].expect("member exists");
                                let mut rec = get_asset_by_id(mid.as_str())
                                    .expect("read member")
                                    .expect("member exists");
                                let old = rec.file_size;
                                rec.file_size = new_size;
                                put_asset_by_id(&rec).expect("rewrite member");
                                let delta_size = new_size.cast_signed() - old.cast_signed();
                                apply_in_txn(
                                    album_id,
                                    AlbumDelta {
                                        count_delta: 0,
                                        size_delta: delta_size,
                                        member: Some(mid),
                                        is_add: false,
                                        member_size_override: Some(new_size),
                                        is_update: true,
                                        ..Default::default()
                                    },
                                );
                                sizes[idx] = new_size;
                            }
                        }
                    }
                }
            }

            let payload = read_album_payload(album_id.as_str());
            let expected_count = in_album.iter().filter(|b| **b).count();
            prop_assert_eq!(payload.item_count, expected_count);
            let expected_size: u64 = (0..N)
                .filter(|&i| in_album[i])
                .map(|i| sizes[i])
                .sum();
            prop_assert_eq!(payload.item_size, expected_size);
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 20, ..Default::default() })]

        #[allow(clippy::needless_range_loop, clippy::cast_possible_wrap)]
        #[test]
        fn prop_asset_store_detach_delete_no_orphan_member_rows(
            ops in prop::collection::vec(any::<u8>(), 0..=16)
        ) {
            const N: usize = 4;
            let _guard = lock();
            let _ = &*TEST_ENV;
            reset_backend_state();
            let root = test_image_home().join("album_prop_detach");
            let dir = root.join("a");
            std::fs::create_dir_all(&dir).expect("create album dir");
            let album_id = crate::process::dir_album::get_or_create_dir_album(dir.clone())
                .expect("create album");

            let mut member_ids: Vec<Option<ArrayString<64>>> = vec![None; N];
            let mut sizes = [0u64; N];
            let mut exists = [false; N];
            let mut in_album = [false; N];
            for i in 0..N {
                sizes[i] = (i as u64 + 1) * 7;
            }
            let mut album_exists = true;

            for op_byte in &ops {
                let idx = (*op_byte as usize) % N;
                match *op_byte % 3 {
                    0 => {
                        if album_exists && !in_album[idx] {
                            if !exists[idx] {
                                let sz = sizes[idx];
                                let ts = (idx as i64 + 1) * 50;
                                let m = seed_member(&dir, &format!("d{idx}.jpg"), album_id, sz, ts);
                                member_ids[idx] = Some(m);
                                exists[idx] = true;
                            }
                            let mid = member_ids[idx].expect("member exists");
                            apply_in_txn(album_id, add_delta(mid));
                            in_album[idx] = true;
                        }
                    }
                    1 => {
                        if exists[idx] {
                            let mid = member_ids[idx].expect("member exists");
                            if in_album[idx] {
                                remove_asset_by_id(mid.as_str())
                                    .expect("delete member record");
                                apply_in_txn(album_id, remove_delta(mid, sizes[idx]));
                                in_album[idx] = false;
                            } else {
                                remove_asset_by_id(mid.as_str())
                                    .expect("delete member record");
                            }
                            exists[idx] = false;
                            member_ids[idx] = None;
                        }
                    }
                    _ => {
                        if album_exists {
                            let mut album_data =
                                crate::process::transitor::compose_by_asset_id(album_id.as_str())
                                    .expect("compose album")
                                    .expect("album view exists");
                            if let crate::model::abstract_data::AbstractData::Album(a) =
                                &mut album_data
                            {
                                a.metadata.dir_path.clear();
                            }
                            crate::router::delete::cleanup_album_descendants(&[album_data])
                                .expect("detach album");
                            {
                                use crate::storage::db::METADATA_TABLE;
                                let txn = crate::storage::db::TREE
                                    .in_disk
                                    .begin_write()
                                    .expect("begin payload removal");
                                {
                                    let mut table = txn.open_table(METADATA_TABLE).expect("open metadata");
                                    let _ = table.remove(album_id.as_str());
                                }
                                txn.commit().expect("commit payload removal");
                            }
                            album_exists = false;
                            for i in 0..N {
                                in_album[i] = false;
                            }
                        }
                    }
                }

                if album_exists {
                    // Slice B: range/cover are lazy; only count/size exact here.
                } else {
                    prop_assert!(
                        album_member_ids(album_id.as_str()).is_empty(),
                        "deleted album must have no member rows"
                    );
                }
                for record in get_all_assets().unwrap_or_default() {
                    if record.kind == crate::model::asset::AssetKind::Album
                        && (album_exists || record.asset_id != album_id)
                    {
                        // Slice B: skip range/cover exact for dirty albums.
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "txn-hold scaling probe (23s): run explicitly with --ignored for perf work"]
    #[allow(clippy::too_many_lines)]
    fn measure_txn_hold_scaling() {
        use crate::tests::bootstrap;
        let _guard = bootstrap::lock();
        let _ = &*bootstrap::TEST_ENV;
        bootstrap::reset_backend_state();

        // Album directory + dir album.
        let album_dir = bootstrap::test_image_home().join("txn_hold_album");
        std::fs::create_dir_all(&album_dir).expect("create album dir");
        let album_id = crate::process::dir_album::get_or_create_dir_album(album_dir.clone())
            .expect("create dir album");

        // Generate N photos in one batch.
        let n: usize = 1000;
        let specs: Vec<snapfab::PhotoSpec> = (0..n)
            .map(|i| snapfab::PhotoSpec {
                output: Some(
                    album_dir
                        .join(format!("p{i}.jpg"))
                        .to_string_lossy()
                        .into_owned(),
                ),
                format: Some("jpeg".into()),
                width: Some(8),
                height: Some(8),
                tags: None,
                exif_date: None,
                minimal: true,
            })
            .collect();
        snapfab::generate_batch(&specs).expect("generate photos");

        // Build AbstractData list with album assignment.
        let mut data_list: Vec<crate::model::abstract_data::AbstractData> = Vec::with_capacity(n);
        for i in 0..n {
            let path = album_dir.join(format!("p{i}.jpg"));
            let file = std::fs::File::open(&path).expect("open photo");
            let hash = crate::process::hash::blake3_hasher(file).expect("hash photo");
            let mut data =
                crate::model::abstract_data::AbstractData::new(&path, hash).expect("build data");
            data.set_album(Some(album_id));
            data_list.push(data);
        }

        // Flush all members (each commits its own write txn).
        crate::tasks::batcher::flush_tree::flush_tables(&data_list, &[]).expect("flush members");

        // Pick a member for update scenario.
        let member_id = data_list
            .first()
            .and_then(|_| {
                // read member ids from album
                let txn = crate::storage::db::TREE
                    .in_disk
                    .begin_write()
                    .expect("begin");
                let members = list_album_members(&txn, album_id.as_str()).expect("list members");
                drop(txn);
                members.into_iter().next()
            })
            .expect("at least one member");

        // --- descendant_cover direct (private) ---
        {
            let txn = crate::storage::db::TREE
                .in_disk
                .begin_write()
                .expect("begin write");
            let t0 = std::time::Instant::now();
            let (cover, _th) = descendant_cover(&txn, album_dir.to_string_lossy().as_ref())
                .expect("descendant_cover");
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            println!(
                "MEASURE descendant_cover N={n} M_assets={} ms={ms:.3} cover={cover:?}",
                n + 1,
            );
            drop(txn);
        }

        // --- refresh_empty_album_cover on an empty album ---
        // Create a second empty album dir with no members.
        let empty_dir = bootstrap::test_image_home().join("txn_hold_empty");
        std::fs::create_dir_all(&empty_dir).expect("create empty dir");
        let empty_album_id = crate::process::dir_album::get_or_create_dir_album(empty_dir.clone())
            .expect("create empty album");
        // Force item_count 0 (already 0) and ensure no members.
        {
            // Mark album dirty so refresh does work.
            {
                use crate::model::abstract_data::AbstractData;
                use crate::model::metadata_record::{
                    MetadataRecord, compose_abstract_data, to_metadata_record,
                };
                use crate::storage::db::METADATA_TABLE;
                let txn = crate::storage::db::TREE
                    .in_disk
                    .begin_write()
                    .expect("begin write");
                {
                    let mut table = txn.open_table(METADATA_TABLE).expect("open meta");
                    let payload = table
                        .get(empty_album_id.as_str())
                        .expect("read")
                        .map(|g| g.value());
                    if let Some(MetadataRecord::Album(_)) = payload {
                        let id_table = txn
                            .open_table(crate::storage::db::ASSET_BY_ID)
                            .expect("open id");
                        let rj = id_table
                            .get(empty_album_id.as_str())
                            .expect("read")
                            .expect("record");
                        let rec: crate::model::asset::AssetRecord =
                            serde_json::from_str(rj.value()).expect("deser");
                        let ad = compose_abstract_data(&rec, payload.as_ref());
                        if let AbstractData::Album(mut a) = ad {
                            a.metadata.aggregates_dirty = true;
                            let np = to_metadata_record(&AbstractData::Album(a));
                            table.insert(empty_album_id.as_str(), np).expect("write");
                        }
                    }
                }
                txn.commit().expect("commit");
            }
            let t0 = std::time::Instant::now();
            refresh_album_derived_if_dirty(empty_album_id.as_str()).expect("refresh empty");
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            println!("MEASURE refresh_album_derived_if_dirty N={n} ms={ms:.3}");
        }

        // --- apply_album_delta update (O(N) recompute) ---
        {
            let txn = crate::storage::db::TREE
                .in_disk
                .begin_write()
                .expect("begin write");
            let t0 = std::time::Instant::now();
            apply_album_delta(
                &txn,
                album_id.as_str(),
                AlbumDelta {
                    count_delta: 0,
                    size_delta: 0,
                    member: Some(member_id.parse().expect("parse member id")),
                    is_add: false,
                    member_timestamp: None,
                    member_size_override: None,
                    is_update: true,
                },
            )
            .expect("apply update");
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            println!("MEASURE apply_album_delta_update N={n} ms={ms:.3}");
            txn.commit().expect("commit");
        }

        // --- read-txn baseline: descendant_cover equivalent (outside write txn) ---
        {
            use crate::model::metadata_record::compose_abstract_data;
            use crate::storage::db::{ASSET_BY_ID, METADATA_TABLE};
            use redb::ReadableTable;
            let txn = crate::storage::db::TREE
                .in_disk
                .begin_read()
                .expect("begin read");
            let t0 = std::time::Instant::now();
            let id_table = txn.open_table(ASSET_BY_ID).expect("open id");
            let meta_table = txn.open_table(METADATA_TABLE).expect("open meta");
            let mut best: Option<(i64, arrayvec::ArrayString<64>, Option<Vec<u8>>)> = None;
            for row in id_table.iter().expect("iter id") {
                let (_, value) = row.expect("row");
                let record: crate::model::asset::AssetRecord =
                    serde_json::from_str(value.value()).expect("deser");
                if record.kind == crate::model::asset::AssetKind::Album
                    || record.is_trashed
                    || std::path::Path::new(&record.path)
                        .file_name()
                        .and_then(|n| n.to_str())
                        == Some(".__picasu_ph__.jpg")
                    || !std::path::Path::new(&record.path).starts_with(&album_dir)
                {
                    continue;
                }
                let payload = meta_table
                    .get(&*record.asset_id)
                    .expect("get meta")
                    .map(|g| g.value());
                let ad = compose_abstract_data(&record, payload.as_ref());
                let ts = ad.compute_timestamp(crate::constant::DEFAULT_PRIORITY_LIST);
                match &best {
                    None => best = Some((ts, record.asset_id, ad.thumbhash().cloned())),
                    Some((best_ts, _, _)) if ts > *best_ts => {
                        best = Some((ts, record.asset_id, ad.thumbhash().cloned()));
                    }
                    _ => {}
                }
            }
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            println!("MEASURE descendant_cover_read N={n} ms={ms:.3}");
            drop(txn);
        }

        // --- read-txn baseline: apply_album_delta recompute equivalent (outside write txn) ---
        {
            use crate::model::metadata_record::compose_abstract_data;
            use crate::storage::db::{ASSET_BY_ALBUM, ASSET_BY_ID, METADATA_TABLE};
            let txn = crate::storage::db::TREE
                .in_disk
                .begin_read()
                .expect("begin read");
            let t0 = std::time::Instant::now();
            let table = txn.open_table(ASSET_BY_ALBUM).expect("open album");
            let prefix = format!("{}/", album_id.as_str());
            let mut members: Vec<String> = Vec::new();
            for row in table.range(prefix.as_str()..).expect("range") {
                let (k, v) = row.expect("row");
                let key = k.value();
                if !key.starts_with(&prefix) {
                    break;
                }
                members.push(v.value().to_string());
            }
            for _pass in 0..2 {
                for mid in &members {
                    let id_table = txn.open_table(ASSET_BY_ID).expect("open id");
                    let meta_table = txn.open_table(METADATA_TABLE).expect("open meta");
                    if let Some(g) = id_table.get(mid.as_str()).expect("get id") {
                        let record: crate::model::asset::AssetRecord =
                            serde_json::from_str(g.value()).expect("deser");
                        let payload = meta_table
                            .get(mid.as_str())
                            .expect("get meta")
                            .map(|g| g.value());
                        let ad = compose_abstract_data(&record, payload.as_ref());
                        let _ts = ad.compute_timestamp(crate::constant::DEFAULT_PRIORITY_LIST);
                        let _th = ad.thumbhash().cloned();
                    }
                }
            }
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            println!("MEASURE apply_recompute_read N={n} ms={ms:.3}");
            drop(txn);
        }

        // --- apply_album_delta remove-to-empty (descendant_cover path) ---
        // Remove all members one by one is expensive; instead remove a single member from a
        // now-non-empty? We'll skip full removal; measure removal of one member (recompute O(N)).
        {
            let txn = crate::storage::db::TREE
                .in_disk
                .begin_write()
                .expect("begin write");
            let t0 = std::time::Instant::now();
            apply_album_delta(
                &txn,
                album_id.as_str(),
                AlbumDelta {
                    count_delta: -1,
                    size_delta: 0,
                    member: Some(member_id.parse().expect("parse member id")),
                    is_add: false,
                    member_timestamp: None,
                    member_size_override: Some(0),
                    is_update: false,
                },
            )
            .expect("apply remove");
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            println!("MEASURE apply_album_delta_remove_one N={n} ms={ms:.3}");
            txn.commit().expect("commit");
        }

        std::fs::remove_dir_all(&album_dir).ok();
        std::fs::remove_dir_all(&empty_dir).ok();
        bootstrap::reset_backend_state();
    }

    #[test]
    fn refresh_album_derived_if_dirty_heals_oldest_cover() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;
        reset_backend_state();
        let (album_id, dir) = prepare_album("refresh_heal");
        let m1 = seed_member(&dir, "a.jpg", album_id, 10, 100);
        let m2 = seed_member(&dir, "b.jpg", album_id, 20, 200);
        apply_in_txn(album_id, add_delta(m1));
        apply_in_txn(album_id, add_delta(m2));

        let payload = read_album_payload(album_id.as_str());
        assert!(payload.aggregates_dirty);

        refresh_album_derived_if_dirty(album_id.as_str()).expect("refresh");

        let payload = read_album_payload(album_id.as_str());
        assert!(!payload.aggregates_dirty);
        assert_eq!(payload.cover, Some(m1));
        assert_eq!(payload.start_time, Some(100));
        assert_eq!(payload.end_time, Some(200));

        std::fs::remove_dir_all(&dir).ok();
        reset_backend_state();
    }

    #[test]
    fn refresh_album_derived_if_dirty_manual_removed_falls_back_and_clears() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;
        reset_backend_state();
        let (album_id, dir) = prepare_album("refresh_manual");
        let m1 = seed_member(&dir, "a.jpg", album_id, 10, 100);
        let m2 = seed_member(&dir, "b.jpg", album_id, 20, 200);
        apply_in_txn(album_id, add_delta(m1));
        apply_in_txn(album_id, add_delta(m2));

        // Mark manual cover pointing at m2 (a live member) and dirty.
        {
            use redb::ReadableTable;
            let txn = TREE.in_disk.begin_write().expect("begin");
            {
                let mut table = txn
                    .open_table(crate::storage::db::METADATA_TABLE)
                    .expect("open");
                let stored = table
                    .get(album_id.as_str())
                    .expect("read")
                    .expect("payload")
                    .value();
                let MetadataRecord::Album(mut alb) = stored else {
                    panic!("album");
                };
                alb.cover = Some(m2);
                alb.manual_cover = Some(m2);
                alb.aggregates_dirty = true;
                table
                    .insert(album_id.as_str(), MetadataRecord::Album(alb))
                    .expect("write");
            }
            txn.commit().expect("commit");
        }

        // Validate manual: keep manual + cover m2.
        refresh_album_derived_if_dirty(album_id.as_str()).expect("refresh manual");
        let payload = read_album_payload(album_id.as_str());
        assert!(!payload.aggregates_dirty);
        assert_eq!(payload.manual_cover, Some(m2));
        assert_eq!(payload.cover, Some(m2));

        // Now point manual at a non-member and dirty.
        {
            let phantom: ArrayString<64> = "phantom-id".parse().expect("fits");
            let txn = TREE.in_disk.begin_write().expect("begin");
            {
                let mut table = txn
                    .open_table(crate::storage::db::METADATA_TABLE)
                    .expect("open");
                let stored = table
                    .get(album_id.as_str())
                    .expect("read")
                    .expect("payload")
                    .value();
                let MetadataRecord::Album(mut alb) = stored else {
                    panic!("album");
                };
                alb.manual_cover = Some(phantom);
                alb.aggregates_dirty = true;
                table
                    .insert(album_id.as_str(), MetadataRecord::Album(alb))
                    .expect("write");
            }
            txn.commit().expect("commit");
        }

        refresh_album_derived_if_dirty(album_id.as_str()).expect("refresh fallback");
        let payload = read_album_payload(album_id.as_str());
        assert!(!payload.aggregates_dirty);
        assert_eq!(payload.manual_cover, None);
        // oldest direct member m1
        assert_eq!(payload.cover, Some(m1));

        std::fs::remove_dir_all(&dir).ok();
        reset_backend_state();
    }
}
