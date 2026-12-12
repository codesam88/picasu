use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use anyhow::{Context, Result};
use arrayvec::ArrayString;
use chrono::Utc;
use log::info;

use crate::model::abstract_data::AbstractData;
use crate::model::album::AlbumCombined;
use crate::model::asset::AssetRecord;
use crate::model::metadata_record::{MetadataRecord, to_metadata_record};
use crate::model::object::{ObjectSchema, ObjectType};
use crate::process::hash::generate_random_hash;
use crate::storage::db::ASSET_BY_ID;
use crate::storage::db::METADATA_TABLE;
use crate::storage::db::TREE;
use crate::storage::files::{get_resolved_image_home, users_dir_for};
use redb::ReadableTable;

/// Mutex wrapper for `DIR_ALBUM_CACHE` that registers acquisitions with the
/// runtime lock-order checker.
pub struct DirAlbumCacheMutex {
    inner: std::sync::Mutex<std::collections::HashMap<PathBuf, ArrayString<64>>>,
}

impl DirAlbumCacheMutex {
    pub fn lock(&self) -> DirAlbumCacheGuard<'_> {
        let guard = self.inner.lock().expect("lock poisoned");
        crate::lock_order::acquire(
            crate::lock_order::Resource::DirAlbumCache,
            "DIR_ALBUM_CACHE.lock",
        );
        DirAlbumCacheGuard {
            inner: guard,
            released: false,
        }
    }
}

/// Guard for `DirAlbumCacheMutex` that deregisters on drop.
pub struct DirAlbumCacheGuard<'a> {
    inner: std::sync::MutexGuard<'a, std::collections::HashMap<PathBuf, ArrayString<64>>>,
    released: bool,
}

impl std::ops::Deref for DirAlbumCacheGuard<'_> {
    type Target = std::collections::HashMap<PathBuf, ArrayString<64>>;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl std::ops::DerefMut for DirAlbumCacheGuard<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl Drop for DirAlbumCacheGuard<'_> {
    fn drop(&mut self) {
        if !self.released {
            crate::lock_order::release(crate::lock_order::Resource::DirAlbumCache);
            self.released = true;
        }
    }
}

/// In-memory cache: dir path → album ID.
/// The mutex is held for the full duration of `get_or_create_dir_album` to
/// prevent races under concurrent file indexing.
static DIR_ALBUM_CACHE: LazyLock<DirAlbumCacheMutex> = LazyLock::new(|| DirAlbumCacheMutex {
    inner: Mutex::new(HashMap::new()),
});

/// Populate `DIR_ALBUM_CACHE` from the database at startup by scanning all
/// albums that have a stored metadata payload, joining each with its
/// identity `AssetRecord` for the directory path.  Must be called after
/// `initialize()`.
///
/// If filesystem albums are enabled, all cached albums are also queued for a
/// stats self-update so their counts are correct from first request.
pub fn init_dir_album_cache() {
    let mut cache = DIR_ALBUM_CACHE.lock();

    let read_txn = TREE
        .in_disk
        .begin_read()
        .expect("failed to begin read transaction");
    let metadata_table = read_txn
        .open_table(METADATA_TABLE)
        .expect("failed to open METADATA_TABLE");
    let id_table = read_txn
        .open_table(ASSET_BY_ID)
        .expect("failed to open ASSET_BY_ID");

    let mut stale_count = 0usize;
    for entry in metadata_table
        .iter()
        .expect("failed to iterate table")
        .flatten()
    {
        let (key, guard) = entry;
        if !matches!(guard.value(), MetadataRecord::Album(_)) {
            continue;
        }
        let Some(record_json) = id_table.get(key.value()).ok().flatten() else {
            continue;
        };
        let Ok(record) = serde_json::from_str::<AssetRecord>(record_json.value()) else {
            continue;
        };
        // The cache stays keyed by the resolved absolute directory (callers
        // and `rewrite_dir_album_cache_prefix` already work in that domain);
        // only the persisted record is root-relative.
        let Ok(path) = record.absolute_path() else {
            stale_count += 1;
            continue;
        };
        if path.is_dir() {
            cache.insert(path, record.asset_id);
        } else {
            stale_count += 1;
        }
    }

    if stale_count > 0 {
        info!("Skipped {stale_count} stale dir album entries (directories no longer exist)");
    }
    debug!("Loaded {} dir album mappings from database", cache.len());
}

/// Convert a directory name into a human-readable album title.
/// Replaces `_`, `-`, `.` with spaces and title-cases each word.
pub fn prettify_dir_name(name: &str) -> String {
    name.replace(['_', '-', '.'], " ")
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Derive the default display title for a dir-album from its directory path
/// (basename, prettified). Used both at creation and whenever a custom title
/// is cleared back to the path-derived default.
pub fn derive_default_title(dir_path: &str) -> String {
    let name = Path::new(dir_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Album");
    prettify_dir_name(name)
}

/// Return the album ID whose `dir_path` is the direct parent of `dir_path`,
/// or `None` if no such album exists in the cache (i.e. `dir_path` is a
/// top-level dir album directly under a sync root).
pub fn get_parent_album_id(dir_path: &Path) -> Option<ArrayString<64>> {
    let parent = dir_path.parent()?;
    DIR_ALBUM_CACHE.lock().get(parent).copied()
}

/// Return the album ID for `dir_path` itself, if it is already a known
/// filesystem-hierarchy album — regardless of whether it was registered via
/// `ensure_dir_albums`'s sync-root walk or some other path (e.g. created
/// directly by a test, or loaded at startup by `init_dir_album_cache`).
pub fn get_album_id_for_dir(dir_path: &Path) -> Option<ArrayString<64>> {
    DIR_ALBUM_CACHE.lock().get(dir_path).copied()
}

/// Return the directory path corresponding to `album_id`, or `None` if it is
/// not a filesystem-hierarchy album (or has not been loaded into the cache yet).
pub fn get_dir_path_for_album(album_id: ArrayString<64>) -> Option<PathBuf> {
    // Synthetic roots have no DB record; resolve them directly.
    let s = album_id.as_str();
    if s == "root:shared" {
        return get_resolved_image_home();
    }
    if let Some(seg) = s.strip_prefix("root:personal:") {
        return users_dir_for(seg).ok();
    }
    DIR_ALBUM_CACHE.lock().iter().find_map(|(path, &id)| {
        if id == album_id {
            Some(path.clone())
        } else {
            None
        }
    })
}

/// Resolve an album id (including synthetic root ids) to its directory.
/// `caller` is the authenticated user id, used for the bare `root:personal`
/// form (the caller's own personal root). Foreign personal roots resolve to
/// their owner's directory and are refused by `write_gate`/`visible_to`.
pub fn resolve_album_dir_str(album_id: &str, caller: &str) -> Option<PathBuf> {
    if album_id == "root:shared" {
        return get_resolved_image_home();
    }
    if album_id == "root:personal" {
        return users_dir_for(caller).ok();
    }
    if let Some(seg) = album_id.strip_prefix("root:personal:") {
        return users_dir_for(seg).ok();
    }
    let id: ArrayString<64> = album_id.parse().ok()?;
    get_dir_path_for_album(id)
}

/// Remove a single directory album entry from `DIR_ALBUM_CACHE`.
/// Called when an album directory is deleted from disk.
pub fn evict_dir_album(dir_path: &Path) {
    DIR_ALBUM_CACHE.lock().remove(dir_path);
}

/// Rewrite `DIR_ALBUM_CACHE` entries after a directory (and everything
/// nested under it) has been physically moved from `old_prefix` to
/// `new_prefix` — the moved album's own entry and any nested sub-album
/// entries all get re-keyed under the new location.
pub fn rewrite_dir_album_cache_prefix(old_prefix: &Path, new_prefix: &Path) {
    let mut cache = DIR_ALBUM_CACHE.lock();
    let matching: Vec<(PathBuf, ArrayString<64>)> = cache
        .iter()
        .filter(|(path, _)| path.starts_with(old_prefix))
        .map(|(path, &id)| (path.clone(), id))
        .collect();
    for (old_path, id) in matching {
        cache.remove(&old_path);
        if let Ok(rel) = old_path.strip_prefix(old_prefix) {
            cache.insert(new_prefix.join(rel), id);
        }
    }
}

/// Clear `DIR_ALBUM_CACHE`.
/// Called from test teardown and from the HTTP reset path so stale album IDs
/// are not reused after the asset tables are dropped.
pub fn reset_dir_album_cache() {
    let mut cache = DIR_ALBUM_CACHE.lock();
    cache.clear();
}

/// Test-only accessor for the `DIR_ALBUM_CACHE` mutex. Used by lock-order
/// tests to hold the mutex while exercising a code path that must not take
/// it while holding a write transaction.
#[cfg(test)]
pub fn lock_dir_album_cache_for_test() -> DirAlbumCacheGuard<'static> {
    DIR_ALBUM_CACHE.lock()
}

/// Find or create the album corresponding to `dir_path`.
/// Must be called from a blocking context (e.g., `tokio::task::spawn_blocking`).
///
/// Holds `DIR_ALBUM_CACHE`'s mutex for the entire duration to guarantee
/// at-most-once album creation per directory under concurrent indexing.
pub fn get_or_create_dir_album(dir_path: PathBuf) -> Result<ArrayString<64>> {
    let mut cache = DIR_ALBUM_CACHE.lock();

    if let Some(&id) = cache.get(&dir_path) {
        return Ok(id);
    }

    let album_id = write_album_to_db(&dir_path)
        .with_context(|| format!("Failed to create album for {}", dir_path.display()))?;

    cache.insert(dir_path, album_id);

    // Invalidate the view so the new album is visible to the next reader.
    crate::storage::tree_view::tree_changed();

    Ok(album_id)
}

// ── internal helpers ───────────────────────────────────────────────────────────

/// Read `.albuminfo.xmp` from `dir_path` if present, for hydrating a dir-album's
/// initial metadata. Returns default (empty) data if the file is absent,
/// unreadable, or not a well-formed XMP packet — the caller falls back to
/// path-derived defaults in that case.
pub(crate) fn read_albuminfo(dir_path: &Path) -> crate::process::xmp::XmpData {
    let sidecar = dir_path.join(".albuminfo.xmp");
    match std::fs::read(&sidecar) {
        Ok(bytes) => crate::process::xmp::extract_xmp_data_from_packet(&bytes),
        Err(_) => crate::process::xmp::XmpData::default(),
    }
}

fn write_album_to_db(dir_path: &Path) -> Result<ArrayString<64>> {
    let album_id = generate_random_hash();
    let location = crate::storage::asset_path::AssetLocation::from_absolute(dir_path)
        .map_err(|e| anyhow::anyhow!("refusing to store album outside configured roots: {e}"))?;
    let dir_path_str = dir_path.to_string_lossy().into_owned();
    let default_title = derive_default_title(&dir_path_str);

    let albuminfo = read_albuminfo(dir_path);
    // `custom_title` reflects only what was actually persisted to the sidecar
    // (i.e. explicitly set via the frontend/API at some point) — `title` is
    // the resolved display value, falling back to the directory name when
    // there is no custom title. Only `custom_title` may ever be written back
    // to the sidecar (see `write_sidecar_for`); baking the resolved default
    // into it would freeze the title across later directory renames.
    let custom_title = albuminfo.title.clone();
    let title = custom_title.clone().unwrap_or(default_title);

    let now = Utc::now().timestamp_millis();
    let object = ObjectSchema {
        id: album_id,
        obj_type: ObjectType::Album,
        pending: false,
        thumbhash: None,
        description: albuminfo.description,
        tags: albuminfo.tags,
        rating: albuminfo.rating,
        update_at: now,
    };
    let metadata = crate::model::album::AlbumMetadata {
        id: album_id,
        title: Some(title.clone()),
        created_time: now,
        start_time: None,
        end_time: None,
        last_modified_time: now,
        cover: albuminfo
            .cover_asset_id
            .as_deref()
            .and_then(|id| ArrayString::from(id).ok()),
        manual_cover: albuminfo
            .cover_asset_id
            .as_deref()
            .and_then(|id| ArrayString::from(id).ok()),
        aggregates_dirty: false,
        item_count: 0,
        item_size: 0,
        share_list: std::collections::HashMap::new(),
        dir_path: dir_path_str.clone(),
        root: location.root.clone(),
        custom_title,
        // A dir-album whose `.albuminfo.xmp` carries the trash marker comes
        // back trashed after a rebuild, the same rule media records follow.
        is_trashed: albuminfo.trashed,
    };
    let abstract_data = AbstractData::Album(AlbumCombined { object, metadata });
    let payload = to_metadata_record(&abstract_data);

    let txn = TREE
        .in_disk
        .begin_write()
        .context("Failed to begin write transaction for dir album")?;
    {
        {
            let mut table = txn
                .open_table(METADATA_TABLE)
                .context("Failed to open data table")?;
            table
                .insert(&*album_id, payload)
                .context("Failed to insert dir album")?;
        }

        let record = AssetRecord::new_album(location.clone());
        let record = AssetRecord {
            asset_id: album_id,
            ..record
        };
        let json = serde_json::to_string(&record).context("Failed to serialize dir album")?;
        let key = location.encode_key().context("encode album location")?;
        // A row may already be mapped here: a media file deleted before the
        // sweep, or an album container whose directory is gone. Overwriting
        // its only path reference would orphan it, so retract it first, in
        // this transaction. Redb allows one open handle per table, so this
        // runs before the path/id tables are opened below.
        crate::storage::asset_store::retract_overwritten_mapping(&txn, key.as_str(), &album_id)
            .context("Failed to retract mapping overwritten by dir album creation")?;

        let mut path_table = txn
            .open_table(crate::storage::db::ASSET_BY_PATH)
            .context("Failed to open ASSET_BY_PATH")?;
        let mut id_table = txn
            .open_table(crate::storage::db::ASSET_BY_ID)
            .context("Failed to open ASSET_BY_ID")?;
        let _ = path_table.insert(key.as_str(), &*album_id);
        let _ = id_table.insert(&*album_id, json.as_str());
    }
    txn.commit().context("Failed to commit dir album")?;

    debug!(
        "Created filesystem album '{}' (id: {}) for {}",
        title,
        album_id,
        dir_path.display()
    );

    Ok(album_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separators_become_spaces_and_words_are_capitalised() {
        assert_eq!(prettify_dir_name("vacation_2023"), "Vacation 2023");
        assert_eq!(prettify_dir_name("my-holiday.photos"), "My Holiday Photos");
        assert_eq!(prettify_dir_name("road_trip-2022"), "Road Trip 2022");
    }

    #[test]
    fn already_capitalised_words_are_preserved() {
        assert_eq!(prettify_dir_name("Paris"), "Paris");
        assert_eq!(prettify_dir_name("NYC_2024"), "NYC 2024");
    }

    #[test]
    fn consecutive_separators_collapse() {
        assert_eq!(prettify_dir_name("a__b"), "A B");
        assert_eq!(prettify_dir_name("a--b"), "A B");
    }

    #[test]
    fn empty_input_returns_empty() {
        assert_eq!(prettify_dir_name(""), "");
    }

    #[test]
    fn unicode_first_char_is_uppercased() {
        assert_eq!(prettify_dir_name("été_photos"), "Été Photos");
    }

    /// Runtime lock-order checker must fire on an inverted acquisition:
    /// holding the `TREE.in_disk` write transaction while locking
    /// `DIR_ALBUM_CACHE` is the inversion the checker exists to catch.
    #[test]
    #[should_panic(expected = "lock-order inversion")]
    fn lock_order_checker_catches_inverted_acquisition() {
        let txn = TREE.in_disk.begin_write().expect("begin write");
        // Inverted: cache (level 1) acquired while tree (level 2) is held.
        let _cache = DIR_ALBUM_CACHE.lock();
        drop(txn);
    }

    #[test]
    fn evict_dir_album_removes_entry_from_cache() {
        let dir = tempfile::tempdir().expect("failed to create temp dir");
        let path = dir.path().to_path_buf();

        let id: ArrayString<64> = "test-album-id".parse().expect("valid ArrayString<64> id");
        DIR_ALBUM_CACHE.lock().insert(path.clone(), id);

        assert_eq!(get_album_id_for_dir(&path), Some(id));

        super::evict_dir_album(&path);

        assert_eq!(get_album_id_for_dir(&path), None);
    }

    /// A media row whose file was deleted externally, then a directory is
    /// created at the same path and registered as a dir album: the displaced
    /// ghost must be retracted instead of orphaned by the album's path write.
    #[test]
    fn dir_album_create_over_ghost_retracts_displaced_row() {
        use crate::model::abstract_data::AbstractData;
        use crate::process::hash::blake3_hasher;
        use crate::storage::asset_store;
        use crate::tasks::batcher::flush_tree::flush_tables;
        use crate::tests::bootstrap::{TEST_ENV, lock, reset_backend_state, test_image_home};
        use snapfab::{PhotoSpec, generate_batch};
        use std::fs::File;

        let _guard = lock();
        let _ = &*TEST_ENV;
        reset_backend_state();

        let root = test_image_home().join("dir_album_ghost");
        std::fs::create_dir_all(&root).expect("create root");
        let p = root.join("item.jpg");

        generate_batch(&[PhotoSpec {
            output: Some(p.to_string_lossy().into_owned()),
            format: Some("jpeg".into()),
            width: Some(4),
            height: Some(4),
            tags: None,
            exif_date: None,
            minimal: false,
        }])
        .expect("generate media");
        let hash = blake3_hasher(File::open(&p).expect("open media")).expect("hash media");
        let data = AbstractData::new(&p, hash).expect("abstract data");
        flush_tables(&[data], &[]).expect("index media");
        let media_id = asset_store::get_asset_id_by_path(&p.to_string_lossy())
            .expect("read media path")
            .expect("media mapped");

        // External delete, before any sweep runs.
        std::fs::remove_file(&p).expect("delete media");

        // A directory appears at the same path; watcher registration creates
        // the dir album there.
        std::fs::create_dir_all(&p).expect("create dir at media path");
        let album_id = super::get_or_create_dir_album(p.clone()).expect("create dir album");

        assert_eq!(
            asset_store::get_asset_id_by_path(&p.to_string_lossy()).expect("read path"),
            Some(album_id),
            "directory album must own the path"
        );
        assert!(
            asset_store::get_asset_by_id(media_id.as_str())
                .expect("read displaced record")
                .is_none(),
            "displaced ghost media row must be retracted, not orphaned"
        );
        assert!(
            crate::process::transitor::load_metadata_record(media_id.as_str())
                .expect("read displaced payload")
                .is_none(),
            "displaced ghost payload must be retracted, not orphaned"
        );
    }

    mod read_albuminfo_tests {
        use super::*;

        #[test]
        fn returns_default_when_albuminfo_missing() {
            let dir = tempfile::tempdir().expect("failed to create temp dir");
            let data = read_albuminfo(dir.path());
            assert_eq!(data.title, None);
            assert_eq!(data.description, None);
            assert!(data.tags.is_empty());
            assert_eq!(data.rating, None);
        }

        #[test]
        fn reads_title_description_tags_rating_from_albuminfo() {
            let dir = tempfile::tempdir().expect("failed to create temp dir");
            let xmp = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
<rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:xmp="http://ns.adobe.com/xap/1.0/">
<dc:title><rdf:Alt><rdf:li xml:lang="x-default">Custom Title</rdf:li></rdf:Alt></dc:title>
<dc:description><rdf:Alt><rdf:li xml:lang="x-default">A trip</rdf:li></rdf:Alt></dc:description>
<dc:subject><rdf:Bag><rdf:li>hiking</rdf:li></rdf:Bag></dc:subject>
<xmp:Rating>5</xmp:Rating>
</rdf:Description>
</rdf:RDF>
</x:xmpmeta>"#;
            std::fs::write(dir.path().join(".albuminfo.xmp"), xmp)
                .expect("failed to write fixture");

            let data = read_albuminfo(dir.path());
            assert_eq!(data.title.as_deref(), Some("Custom Title"));
            assert_eq!(data.description.as_deref(), Some("A trip"));
            assert_eq!(
                data.tags,
                std::collections::HashSet::from(["hiking".to_string()])
            );
            assert_eq!(data.rating, Some(5));
        }

        #[test]
        fn reads_cover_asset_id_from_albuminfo() {
            let dir = tempfile::tempdir().expect("failed to create temp dir");
            let xmp = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
<rdf:Description xmlns:picasu="http://picasu.app/xmp/1.0/">
<picasu:CoverAssetId>cover-xyz</picasu:CoverAssetId>
</rdf:Description>
</rdf:RDF>
</x:xmpmeta>"#;
            std::fs::write(dir.path().join(".albuminfo.xmp"), xmp).expect("write");
            let data = read_albuminfo(dir.path());
            assert_eq!(data.cover_asset_id.as_deref(), Some("cover-xyz"));

            // Legacy short spelling still reads.
            let dir2 = tempfile::tempdir().expect("failed to create temp dir");
            let xmp2 = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
<rdf:Description xmlns:picasu="http://picasu.app/xmp/1.0/">
<picasu:Cover>cover-legacy</picasu:Cover>
</rdf:Description>
</rdf:RDF>
</x:xmpmeta>"#;
            std::fs::write(dir2.path().join(".albuminfo.xmp"), xmp2).expect("write");
            let data2 = read_albuminfo(dir2.path());
            assert_eq!(data2.cover_asset_id.as_deref(), Some("cover-legacy"));
        }
    }
}
