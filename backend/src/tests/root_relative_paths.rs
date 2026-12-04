//! J2 integration: the asset tables store `(root, rel)` rather than host
//! absolute paths.
//!
//! These tests drive the real indexer flush and directory-move rewrite, then
//! inspect the raw redb rows. They assert that the on-disk key is the
//! `AssetLocation::encode_key` form and that the record/album paths are
//! root-relative, while prefix listing, renames and the configured homes keep
//! working.

#![cfg(test)]

use std::path::{Path, PathBuf};

use arrayvec::ArrayString;
use redb::ReadableTable;

use crate::model::abstract_data::AbstractData;
use crate::storage::asset_path::AssetLocation;
use crate::storage::db::{ASSET_BY_ID, ASSET_BY_PATH, TREE};
use crate::tests::bootstrap::{lock, setup_image_home, test_image_home};

fn make_jpeg(dir: &Path, name: &str) -> PathBuf {
    std::fs::create_dir_all(dir).expect("create test dir");
    snapfab::generate_batch(&[snapfab::PhotoSpec {
        output: Some(dir.join(name).to_string_lossy().into()),
        format: Some("jpeg".into()),
        width: Some(4),
        height: Some(4),
        tags: None,
        exif_date: None,
        minimal: false,
    }])
    .expect("generate jpeg");
    dir.join(name)
}

fn hash_file(path: &Path) -> ArrayString<64> {
    let file = std::fs::File::open(path).expect("open file for hashing");
    crate::process::hash::blake3_hasher(file).expect("hash file")
}

/// Ingest one real file through the indexer flush path.
fn ingest(path: &Path) {
    let data = AbstractData::new(path, hash_file(path)).expect("build AbstractData");
    crate::tasks::batcher::flush_tree::flush_tables(&[data], &[]).expect("flush tables");
}

/// Raw `ASSET_BY_PATH` key for `path`, if any.
fn keys_for(path: &Path) -> Vec<(String, String)> {
    let txn = TREE.in_disk.begin_read().expect("read txn");
    let table = txn.open_table(ASSET_BY_PATH).expect("open ASSET_BY_PATH");
    let location = AssetLocation::from_absolute(path).expect("classify test path");
    let encoded = location.encode_key().expect("encode location");
    let mut out = Vec::new();
    for row in table.iter().expect("iterate ASSET_BY_PATH") {
        let (k, v) = row.expect("read row");
        if k.value() == encoded {
            out.push((k.value().to_string(), v.value().to_string()));
        }
    }
    out
}

/// Raw `AssetRecord` at the location's encoded key.
fn record_for(path: &Path) -> Option<serde_json::Value> {
    let txn = TREE.in_disk.begin_read().expect("read txn");
    let path_table = txn.open_table(ASSET_BY_PATH).expect("open ASSET_BY_PATH");
    let location = AssetLocation::from_absolute(path).expect("classify test path");
    let encoded = location.encode_key().expect("encode location");
    let id = path_table
        .get(encoded.as_str())
        .expect("read path row")
        .map(|g| g.value().to_string())?;
    let id_table = txn.open_table(ASSET_BY_ID).expect("open ASSET_BY_ID");
    let json = id_table
        .get(id.as_str())
        .expect("read id row")
        .map(|g| g.value().to_string())?;
    Some(serde_json::from_str(&json).expect("record json"))
}

fn set_users_home(users_home: &Path) {
    std::fs::create_dir_all(users_home).expect("create users home");
    let mut cfg = crate::model::config::APP_CONFIG
        .get()
        .expect("config")
        .write()
        .expect("lock");
    cfg.users_home = Some(users_home.to_path_buf());
}

#[test]
fn ingest_stores_root_relative_key_and_record() {
    let _guard = lock();
    setup_image_home();
    let image_home = test_image_home();

    let dir = image_home.join("j2_ingest");
    let photo = make_jpeg(&dir, "photo.jpg");
    ingest(&photo);

    let location = AssetLocation::from_absolute(&photo).expect("classify");
    let encoded = location.encode_key().expect("encode");
    let rows = keys_for(&photo);
    assert_eq!(
        rows.len(),
        1,
        "ASSET_BY_PATH must hold exactly the encoded location key {encoded:?}, rows: {rows:?}"
    );
    assert_eq!(rows[0].0, encoded, "key must be the encoded location");

    let record = record_for(&photo).expect("stored record");
    assert_eq!(
        record["path"], location.rel,
        "AssetRecord.path must be the root-relative path, got {record:?}"
    );
}

#[test]
fn dir_rename_rewrites_rel_only_and_preserves_ids() {
    let _guard = lock();
    setup_image_home();
    let image_home = test_image_home();

    let src = image_home.join("j2_rename_src");
    let dst = image_home.join("j2_rename_dst");
    let photo = make_jpeg(&src, "photo.jpg");
    ingest(&photo);
    let id = keys_for(&photo).first().expect("ingested row").1.clone();
    std::fs::rename(&src, &dst).expect("rename dir");

    crate::router::put::assign_album::update_asset_tables_after_dir_move(&src, &dst)
        .expect("dir move rewrite");

    let moved = dst.join("photo.jpg");
    let new_location = AssetLocation::from_absolute(&moved).expect("classify moved");
    let new_key = new_location.encode_key().expect("encode moved");

    // Old location is gone; new location carries the preserved id.
    let txn = TREE.in_disk.begin_read().expect("read txn");
    let table = txn.open_table(ASSET_BY_PATH).expect("open table");
    let old_location = AssetLocation::from_absolute(&photo).expect("classify old");
    let old_key = old_location.encode_key().expect("encode old");
    assert!(
        table.get(old_key.as_str()).expect("old lookup").is_none(),
        "old encoded key must be removed"
    );
    let stored_id = table
        .get(new_key.as_str())
        .expect("new lookup")
        .map(|g| g.value().to_string())
        .expect("new encoded key must exist");
    assert_eq!(stored_id, id, "asset id must be preserved across rename");
    drop(table);
    drop(txn);

    let record = record_for(&moved).expect("moved record");
    assert_eq!(
        record["path"], new_location.rel,
        "rename must rewrite rel only"
    );
}

#[test]
fn ingest_personal_stores_owner_prefix_and_users_root_listing() {
    let _guard = lock();
    setup_image_home();
    let image_home = test_image_home();
    let users_home = image_home
        .parent()
        .expect("image home parent")
        .join("j2_personal_users");
    set_users_home(&users_home);

    let photo = make_jpeg(&users_home.join("alice").join("album"), "photo.jpg");
    ingest(&photo);

    let location = AssetLocation::from_absolute(&photo).expect("classify personal");
    assert_eq!(
        location.root,
        crate::storage::asset_path::AssetRoot::Personal {
            owner: "alice".to_string()
        }
    );
    assert_eq!(location.rel, "alice/album/photo.jpg");
    let rows = keys_for(&photo);
    assert_eq!(rows.len(), 1, "personal row must use the encoded key");
    assert_eq!(rows[0].0, location.encode_key().expect("encode personal"));

    let record = record_for(&photo).expect("personal record");
    assert_eq!(record["path"], "alice/album/photo.jpg");

    // Scanning the users root itself must list every owner's tree.
    let rows = crate::storage::asset_store::list_asset_paths_under(&users_home.to_string_lossy())
        .expect("list personal root");
    assert!(
        rows.iter().any(|(p, _)| *p == photo.to_string_lossy()),
        "users-root scan must find the personal asset: {rows:?}"
    );
}

#[test]
fn prefix_listing_reads_encoded_location_keys() {
    let _guard = lock();
    setup_image_home();
    let image_home = test_image_home();

    let dir = image_home.join("j2_prefix");
    let photo = make_jpeg(&dir, "photo.jpg");
    ingest(&photo);

    // The listing API still takes/returns absolute paths; it must decode the
    // encoded key form instead of relying on lexicographic key prefixes.
    let rows = crate::storage::asset_store::list_asset_paths_under(&dir.to_string_lossy())
        .expect("prefix listing");
    assert_eq!(
        rows.len(),
        1,
        "listing must find the ingested asset: {rows:?}"
    );
    assert_eq!(rows[0].0, photo.to_string_lossy());

    // Explicitly seed a second encoded-key row under the same directory and
    // confirm it is found too: this is the case a literal key-prefix scan
    // cannot satisfy once keys are length-prefixed.
    let sibling = dir.join("sibling.jpg");
    let sibling_loc = AssetLocation::from_absolute(&sibling).expect("classify sibling");
    let sibling_key = sibling_loc.encode_key().expect("encode sibling");
    let txn = TREE.in_disk.begin_write().expect("write txn");
    {
        let mut table = txn.open_table(ASSET_BY_PATH).expect("open table");
        table
            .insert(sibling_key.as_str(), "sibling_asset_id")
            .expect("insert encoded row");
    }
    txn.commit().expect("commit");

    let rows = crate::storage::asset_store::list_asset_paths_under(&dir.to_string_lossy())
        .expect("prefix listing");
    assert!(
        rows.iter().any(|(p, _)| *p == sibling.to_string_lossy()),
        "encoded-key sibling must be listed: {rows:?}"
    );
}

#[test]
fn cross_owner_dir_move_is_refused() {
    let _guard = lock();
    setup_image_home();
    let image_home = test_image_home();
    let users_home = image_home
        .parent()
        .expect("image home parent")
        .join("j2_users");
    set_users_home(&users_home);

    let src = users_home.join("alice").join("cross_src");
    let dst = users_home.join("bob").join("cross_dst");
    let photo = make_jpeg(&src, "photo.jpg");
    ingest(&photo);

    let result = crate::router::put::assign_album::update_asset_tables_after_dir_move(&src, &dst);
    assert!(
        result.is_err(),
        "moving a directory between personal owners must be refused"
    );

    let rows = keys_for(&photo);
    assert_eq!(rows.len(), 1, "source row must remain after refusal");

    // The record stayed in alice's personal root.
    let record = record_for(&photo).expect("record");
    assert_eq!(record["path"], "alice/cross_src/photo.jpg");
}

#[test]
fn configured_home_roots_are_unchanged_by_ingest() {
    let _guard = lock();
    setup_image_home();
    let image_home = test_image_home();
    let before = crate::model::config::APP_CONFIG
        .get()
        .expect("config")
        .read()
        .expect("lock")
        .image_home
        .clone();

    let photo = make_jpeg(&image_home.join("j2_homes"), "photo.jpg");
    ingest(&photo);

    let after = crate::model::config::APP_CONFIG
        .get()
        .expect("config")
        .read()
        .expect("lock")
        .image_home
        .clone();
    assert_eq!(before, after, "ingest must not mutate the configured root");

    // The ingested record still resolves under the configured image home.
    let record = record_for(&photo).expect("record");
    let rel = record["path"].as_str().expect("rel string");
    assert_eq!(
        image_home.join(rel),
        photo,
        "rel must resolve back under IMAGE_HOME"
    );
}
