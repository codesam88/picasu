#![cfg(test)]

//! J4 integration: the filesystem rebuild and the home-move drill.
//!
//! A rebuild is the only path that repopulates the asset tables after a reset
//! (there is no legacy absolute-row conversion). These tests drive the real
//! `clear` rebuild entry against a real image/users tree and pin the two
//! properties the `(root, rel)` representation exists for:
//!
//! - a rebuild on an empty database yields the same root-relative index as the
//!   filesystem (media, personal owner segments and the directory-album
//!   hierarchy), deterministically across rebuilds;
//! - moving `IMAGE_HOME` / `USERS_HOME` and only updating config leaves every
//!   stored row resolving under the new roots, with no asset-table write.
//!
//! Legacy rows written before J1 (absolute `ASSET_BY_PATH` keys, absolute
//! `AssetRecord.path`) are dropped by a rebuild rather than converted, and the
//! encoded-key scans ignore them until then.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use redb::ReadableTable;
use rocket::http::{ContentType, Header, Status};
use rocket::local::blocking::Client;
use serde_json::{Value, json};

use crate::model::asset::{AssetKind, AssetRecord};
use crate::model::user_share::{UserShare, UserSharePermission, UserShareSubject};
use crate::storage::asset_path::{AssetLocation, AssetRoot};
use crate::storage::db::{ASSET_BY_ID, ASSET_BY_PATH, TREE};
use crate::storage::user_shares::{create_user_share, list_user_shares_for_recipient};
use crate::tests::bootstrap::{cookie, lock, seed, setup_image_home, test_image_home};
use crate::tests::fixtures::auth_cookie;
use crate::tests::fixtures::wait::{index_timeout_ms, wait_for_album_index};
use crate::tests::share_ownership::enable_users_home;

fn write_photo(path: &Path) {
    std::fs::create_dir_all(path.parent().expect("photo parent")).expect("photo dir");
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
}

/// Run the rebuild entry: drop the asset tables, then scan both roots.
fn rebuild(client: &Client) {
    let resp = client
        .post("/post/index/album")
        .cookie(auth_cookie(client))
        .header(ContentType::JSON)
        .body(json!({ "album": "/", "clear": true }).to_string())
        .dispatch();
    assert_eq!(resp.status(), Status::Accepted, "rebuild accepted");
    wait_for_album_index(client, index_timeout_ms());
    crate::tasks::queue::writer::barrier_sync();
}

fn get_albums(client: &Client, user: &str) -> Value {
    let resp = client
        .get("/get/get-albums")
        .cookie(cookie(user, false))
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "get-albums as {user}");
    resp.into_json().expect("get-albums json")
}

fn get_user_shares(client: &Client, user: &str, direction: &str) -> Value {
    let resp = client
        .get(format!("/get/user-shares/{direction}"))
        .cookie(cookie(user, false))
        .dispatch();
    assert_eq!(
        resp.status(),
        Status::Ok,
        "user shares {direction} for {user}"
    );
    resp.into_json().expect("user shares json")
}

/// Prefetch a media-only snapshot as `user` and return the served rows.
///
/// The per-row `token` and snapshot `timestamp` are naturally unique per
/// prefetch, so they are stripped before comparison; the served asset data is
/// what the drill asserts is unchanged.
fn prefetch_media_rows(client: &Client, user: &str) -> Vec<Value> {
    let filter = json!({
        "And": [
            {"Not": {"ExtType": "album"}},
            {"Trashed": false}
        ]
    });
    let resp = client
        .post("/get/prefetch?include_personal=true")
        .cookie(cookie(user, false))
        .header(ContentType::JSON)
        .body(filter.to_string())
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "prefetch as {user}");
    let body: Value = resp.into_json().expect("prefetch json");
    let ts = body["prefetch"]["timestamp"].as_i64().expect("timestamp");
    let token = body["token"].as_str().expect("token");
    let len = body["prefetch"]["dataLength"].as_u64().expect("dataLength");
    let resp = client
        .get(format!("/get/get-data?timestamp={ts}&start=0&end={len}"))
        .cookie(cookie(user, false))
        .header(Header::new("Authorization", format!("Bearer {token}")))
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "get-data as {user}");
    let mut rows: Vec<Value> = resp.into_json().expect("get-data json");
    for row in &mut rows {
        if let Some(object) = row.as_object_mut() {
            object.remove("token");
            object.remove("timestamp");
        }
    }
    rows
}

type RawRows = Vec<(String, String)>;

fn identity_rows() -> (RawRows, RawRows) {
    let txn = TREE.in_disk.begin_read().expect("read txn");
    let path_table = txn.open_table(ASSET_BY_PATH).expect("open ASSET_BY_PATH");
    let mut paths: Vec<(String, String)> = path_table
        .iter()
        .expect("iterate ASSET_BY_PATH")
        .map(|row| {
            let (key, value) = row.expect("read path row");
            (key.value().to_string(), value.value().to_string())
        })
        .collect();
    paths.sort();
    drop(path_table);

    let id_table = txn.open_table(ASSET_BY_ID).expect("open ASSET_BY_ID");
    let mut ids: Vec<(String, String)> = id_table
        .iter()
        .expect("iterate ASSET_BY_ID")
        .map(|row| {
            let (key, value) = row.expect("read id row");
            (key.value().to_string(), value.value().to_string())
        })
        .collect();
    ids.sort();
    (paths, ids)
}

fn records_by_id() -> BTreeMap<String, AssetRecord> {
    let (_, ids) = identity_rows();
    ids.into_iter()
        .map(|(id, json)| {
            let record: AssetRecord =
                serde_json::from_str(&json).expect("deserialize stored AssetRecord");
            assert_eq!(
                id.as_str(),
                record.asset_id.as_str(),
                "record key must be its asset id"
            );
            (id, record)
        })
        .collect()
}

fn raw_path_table_contains(key: &str) -> bool {
    let txn = TREE.in_disk.begin_read().expect("read txn");
    let table = txn.open_table(ASSET_BY_PATH).expect("open ASSET_BY_PATH");
    table.get(key).expect("read raw key").is_some()
}

/// The root-relative index a rebuild is expected to derive from the tree.
fn expected_location_keys(image_home: &Path, users_home: Option<&Path>) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    let mut roots = vec![image_home.to_path_buf()];
    if let Some(users) = users_home {
        roots.push(users.to_path_buf());
    }
    for root in roots {
        for entry in walkdir::WalkDir::new(&root)
            .follow_links(false)
            .into_iter()
            .filter_map(Result::ok)
        {
            if entry.path() == root {
                continue;
            }
            let is_media = entry.file_type().is_file()
                && entry
                    .path()
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("jpg"));
            if !entry.file_type().is_dir() && !is_media {
                continue;
            }
            let location =
                AssetLocation::from_absolute(entry.path()).expect("classify expected path");
            keys.insert(location.encode_key().expect("encode expected key"));
        }
    }
    keys
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct IndexRow {
    key: String,
    kind: AssetKind,
    root: AssetRoot,
    rel: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct IndexSnapshot {
    rows: Vec<IndexRow>,
    media_to_album: BTreeMap<String, String>,
}

fn snapshot_index() -> IndexSnapshot {
    let records = records_by_id();
    let mut by_id: BTreeMap<String, (String, AssetKind)> = BTreeMap::new();
    let mut rows = Vec::new();
    for (id, record) in &records {
        let location = record.location();
        let key = location.encode_key().expect("encode stored location");
        assert_eq!(
            record.path, location.rel,
            "record path must equal the decoded rel"
        );
        assert_eq!(
            record.root, location.root,
            "record root must equal the decoded root"
        );
        by_id.insert(id.clone(), (key.clone(), record.kind));
        rows.push(IndexRow {
            key,
            kind: record.kind,
            root: record.root.clone(),
            rel: record.path.clone(),
        });
    }
    rows.sort_by(|a, b| {
        a.key
            .cmp(&b.key)
            .then_with(|| a.kind.to_string().cmp(&b.kind.to_string()))
    });

    let mut media_to_album = BTreeMap::new();
    for record in records.values() {
        if !record.kind.is_media() {
            continue;
        }
        let media_key = record.location().encode_key().expect("encode media");
        let album_id = record
            .album_id
            .unwrap_or_else(|| panic!("media {} has no album", record.path));
        let (album_key, album_kind) = by_id
            .get(album_id.as_str())
            .unwrap_or_else(|| panic!("album {album_id} for {} is missing", record.path));
        assert_eq!(
            *album_kind,
            AssetKind::Album,
            "album id must point at an album"
        );
        media_to_album.insert(media_key, album_key.clone());
    }

    IndexSnapshot {
        rows,
        media_to_album,
    }
}

fn assert_all_records_resolve(image_home: &Path, users_home: &Path) {
    for record in records_by_id().values() {
        let expected = match &record.root {
            AssetRoot::Global => image_home.join(&record.path),
            AssetRoot::Personal { .. } => users_home.join(&record.path),
        };
        assert_eq!(
            record.absolute_path().expect("lexical absolute path"),
            expected,
            "record {} must resolve under the current roots",
            record.path
        );
        let resolved = record
            .location()
            .resolve()
            .unwrap_or_else(|e| panic!("record {} must resolve: {e}", record.path));
        assert_eq!(resolved, expected, "resolved path for {}", record.path);
        assert!(
            expected.exists(),
            "{} must exist after the move",
            expected.display()
        );
    }
}

fn seed_legacy_row(path: &str, asset_id: &str) {
    let record = json!({
        "assetId": asset_id,
        "kind": "image",
        "path": path,
        "contentHash": null,
        "fileSize": 1,
        "ext": "jpg",
        "modified": 1,
        "scanTime": 1,
        "isTrashed": false,
        "albumId": null
    });
    let txn = TREE
        .in_disk
        .begin_write()
        .expect("write txn for legacy row");
    {
        let mut path_table = txn.open_table(ASSET_BY_PATH).expect("open ASSET_BY_PATH");
        let mut id_table = txn.open_table(ASSET_BY_ID).expect("open ASSET_BY_ID");
        path_table
            .insert(path, asset_id)
            .expect("insert legacy absolute key");
        id_table
            .insert(asset_id, record.to_string().as_str())
            .expect("insert legacy record");
    }
    txn.commit().expect("commit legacy row");
}

/// Restore the configured roots when the drill ends, even if an assertion
/// panics (the serial test guard would otherwise leak the moved home).
struct RootConfigRestore {
    old_image: Option<PathBuf>,
    old_users: Option<PathBuf>,
}

impl RootConfigRestore {
    fn capture() -> Self {
        let config = crate::model::config::APP_CONFIG
            .get()
            .expect("APP_CONFIG set")
            .read()
            .expect("config lock");
        Self {
            old_image: config.image_home.clone(),
            old_users: config.users_home.clone(),
        }
    }
}

impl Drop for RootConfigRestore {
    fn drop(&mut self) {
        let mut config = crate::model::config::APP_CONFIG
            .get()
            .expect("APP_CONFIG set")
            .write()
            .expect("config lock");
        config.image_home.clone_from(&self.old_image);
        config.users_home.clone_from(&self.old_users);
    }
}

fn set_config_roots(image: &Path, users: &Path) {
    let mut config = crate::model::config::APP_CONFIG
        .get()
        .expect("APP_CONFIG set")
        .write()
        .expect("config lock");
    config.image_home = Some(image.to_path_buf());
    config.users_home = Some(users.to_path_buf());
}

/// Restart-equivalent re-resolution: config is the only changed input, so
/// every in-memory cache is rebuilt from the untouched tables.
fn restart_equivalent() {
    crate::process::dir_album::reset_dir_album_cache();
    crate::storage::cache::QUERY_SNAPSHOT.in_memory.clear();
    crate::storage::cache::TREE_SNAPSHOT.in_memory.clear();
    crate::storage::tree_view::invalidate_tree_view();
    crate::process::dir_album::init_dir_album_cache();
}

/// Rename one root, point config at it, re-resolve, and assert that neither
/// the rename nor the re-resolution opened an asset write transaction.
fn move_root_and_assert_write_free(old: &Path, new: &Path, kind: &str) {
    crate::tasks::queue::writer::barrier_sync();
    let _ = crate::storage::db::TREE_WRITE_TXN_COUNT.swap(0, std::sync::atomic::Ordering::SeqCst);
    std::fs::rename(old, new).unwrap_or_else(|e| panic!("move {kind}: {e}"));
    let (image, users) = {
        let config = crate::model::config::APP_CONFIG
            .get()
            .expect("APP_CONFIG set")
            .read()
            .expect("config lock");
        (
            config.image_home.clone().expect("image home"),
            config.users_home.clone().expect("users home"),
        )
    };
    if kind == "IMAGE_HOME" {
        set_config_roots(new, &users);
    } else {
        set_config_roots(&image, new);
    }
    restart_equivalent();
    assert_eq!(
        crate::storage::db::TREE_WRITE_TXN_COUNT.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "moving {kind} and re-resolving the caches must not open an asset write transaction"
    );
}

#[test]
fn rebuild_repopulates_the_root_relative_index_from_the_filesystem() {
    let _guard = lock();
    let client = setup_image_home();
    let users_home = enable_users_home();
    seed("alice", false, None);
    let image_home = test_image_home();

    write_photo(&image_home.join("rebuild/album/photo.jpg"));
    write_photo(&image_home.join("rebuild/top.jpg"));
    write_photo(&users_home.join("alice/vacation/photo.jpg"));
    std::fs::create_dir_all(image_home.join("rebuild/empty/nested")).expect("empty dirs");
    std::fs::create_dir_all(users_home.join("alice/empty")).expect("empty personal dir");

    rebuild(&client);

    let (paths, _ids) = identity_rows();
    let actual_keys: BTreeSet<String> = paths.iter().map(|(key, _)| key.clone()).collect();
    let expected = expected_location_keys(&image_home, Some(&users_home));
    assert_eq!(
        actual_keys, expected,
        "rebuild must yield exactly the filesystem's (root, rel) locations"
    );
    for key in &actual_keys {
        assert!(
            key.starts_with("G:") || key.starts_with("P:"),
            "every stored key must be an encoded root-relative location, got {key:?}"
        );
        assert!(
            AssetLocation::decode_key(key).is_ok(),
            "stored key must decode: {key:?}"
        );
    }

    let records = records_by_id();
    // Personal owner segment and root.
    for record in records.values().filter(|r| r.path.starts_with("alice/")) {
        assert_eq!(
            record.root,
            AssetRoot::Personal {
                owner: "alice".to_string()
            },
            "personal record {} must carry its owner root",
            record.path
        );
    }
    assert!(
        records.values().any(|r| {
            r.kind == AssetKind::Album
                && r.path == "alice"
                && r.root
                    == AssetRoot::Personal {
                        owner: "alice".to_string(),
                    }
        }),
        "the owner directory must be a personal album"
    );

    // Album hierarchy: every media file points at the album of its parent dir.
    let snapshot = snapshot_index();
    for (media_key, album_key) in &snapshot.media_to_album {
        let media = records
            .values()
            .find(|r| {
                r.location()
                    .encode_key()
                    .ok()
                    .as_deref()
                    .is_some_and(|key| key == media_key)
            })
            .expect("media record for snapshot key");
        let parent = Path::new(&media.path)
            .parent()
            .expect("media has a parent")
            .to_string_lossy()
            .into_owned();
        let album = records
            .values()
            .find(|r| {
                r.location()
                    .encode_key()
                    .ok()
                    .as_deref()
                    .is_some_and(|key| key == album_key)
            })
            .expect("album record for snapshot key");
        assert_eq!(
            album.path, parent,
            "album must be the media parent directory"
        );
        assert_eq!(
            album.root, media.root,
            "media and its album must share a root"
        );
    }
    assert!(
        records
            .values()
            .any(|r| r.kind == AssetKind::Album && r.path == "rebuild/empty/nested"),
        "empty directories must become albums"
    );

    // A second empty-database rebuild derives the same index (ids may differ).
    rebuild(&client);
    assert_eq!(
        snapshot_index(),
        snapshot,
        "rebuild must be deterministic over the same filesystem"
    );
}

#[test]
fn home_move_re_resolves_rows_without_rewriting_the_database() {
    let _guard = lock();
    let client = setup_image_home();
    let users_home = enable_users_home();
    seed("alice", false, None);
    seed("bob", false, None);
    let image_home = test_image_home();

    write_photo(&image_home.join("move/album/photo.jpg"));
    write_photo(&users_home.join("alice/vacation/photo.jpg"));
    rebuild(&client);

    // Heal any lazy album aggregates before taking the baseline, so only the
    // move is under test.
    let _ = get_albums(&client, "alice");
    crate::tasks::queue::writer::barrier_sync();

    assert!(
        create_user_share(&UserShare {
            sharer: "alice".to_string(),
            recipient: "bob".to_string(),
            subject: UserShareSubject::Root,
            permission: UserSharePermission::Read,
        })
        .expect("create personal root user share")
    );

    let before_rows = identity_rows();
    let before_albums = get_albums(&client, "alice");
    let before_outgoing = get_user_shares(&client, "alice", "outgoing");
    let before_incoming = get_user_shares(&client, "bob", "incoming");
    let before_prefetch = prefetch_media_rows(&client, "alice");
    assert!(
        !before_prefetch.is_empty(),
        "baseline prefetch must have rows"
    );
    assert_eq!(
        list_user_shares_for_recipient("bob")
            .expect("bob user shares")
            .len(),
        1,
        "baseline user share row"
    );
    assert_all_records_resolve(&image_home, &users_home);

    let new_image = image_home
        .parent()
        .expect("image home parent")
        .join("images_moved");
    let new_users = users_home
        .parent()
        .expect("users home parent")
        .join("users_moved");
    let _restore = RootConfigRestore::capture();

    // Move IMAGE_HOME first: personal rows still resolve under the old users
    // root while global rows move.
    move_root_and_assert_write_free(&image_home, &new_image, "IMAGE_HOME");
    assert_eq!(
        identity_rows(),
        before_rows,
        "the stored identity rows must be byte-identical after moving IMAGE_HOME"
    );
    assert_all_records_resolve(&new_image, &users_home);

    // Listings, user shares and prefetch serve the same data from the moved root.
    assert_eq!(get_albums(&client, "alice"), before_albums, "album listing");
    assert_eq!(
        get_user_shares(&client, "alice", "outgoing"),
        before_outgoing,
        "outgoing user shares"
    );
    assert_eq!(
        get_user_shares(&client, "bob", "incoming"),
        before_incoming,
        "incoming user shares"
    );
    assert_eq!(
        prefetch_media_rows(&client, "alice"),
        before_prefetch,
        "prefetch rows"
    );

    // Move USERS_HOME separately: personal rows now resolve under the new
    // users root, global rows stay put.
    move_root_and_assert_write_free(&users_home, &new_users, "USERS_HOME");
    assert_eq!(
        identity_rows(),
        before_rows,
        "the stored identity rows must be byte-identical after moving USERS_HOME"
    );
    assert_all_records_resolve(&new_image, &new_users);

    assert_eq!(get_albums(&client, "alice"), before_albums, "album listing");
    assert_eq!(
        get_user_shares(&client, "alice", "outgoing"),
        before_outgoing,
        "outgoing user shares"
    );
    assert_eq!(
        get_user_shares(&client, "bob", "incoming"),
        before_incoming,
        "incoming user shares"
    );
    assert_eq!(
        prefetch_media_rows(&client, "alice"),
        before_prefetch,
        "prefetch rows"
    );
}

#[test]
fn rebuild_drops_legacy_absolute_rows_and_scans_ignore_them() {
    let _guard = lock();
    let client = setup_image_home();
    let image_home = test_image_home();

    let live = image_home.join("legacy/photo.jpg");
    write_photo(&live);
    let live_abs = live.to_string_lossy().into_owned();
    let ghost_abs = image_home
        .join("legacy/ghost.jpg")
        .to_string_lossy()
        .into_owned();
    seed_legacy_row(&live_abs, "legacy_live_row");
    seed_legacy_row(&ghost_abs, "legacy_ghost_row");

    // Before the rebuild the legacy rows are inert: they are not addressed by
    // the encoded-key lookup and the decode scan does not enumerate them.
    assert!(
        raw_path_table_contains(&live_abs),
        "fixture legacy row must be stored as a raw absolute key"
    );
    assert!(
        crate::storage::asset_store::get_asset_id_by_path(&live_abs)
            .expect("encoded lookup")
            .is_none(),
        "an encoded lookup must not resolve a legacy absolute key"
    );
    let listed = crate::storage::asset_store::list_asset_paths_under(&image_home.to_string_lossy())
        .expect("decode scan");
    assert!(
        !listed.iter().any(|(_, id)| {
            id.as_str() == "legacy_live_row" || id.as_str() == "legacy_ghost_row"
        }),
        "the decode scan must ignore legacy absolute keys: {listed:?}"
    );

    rebuild(&client);

    // The rebuild drops the legacy rows instead of converting them.
    assert!(
        !raw_path_table_contains(&live_abs) && !raw_path_table_contains(&ghost_abs),
        "legacy absolute keys must be dropped by the rebuild"
    );
    let records = records_by_id();
    assert!(
        !records.contains_key("legacy_live_row") && !records.contains_key("legacy_ghost_row"),
        "legacy records must not survive the rebuild"
    );

    // The live file is re-derived from the filesystem with a fresh identity,
    // not carried over from the legacy row.
    let live_location = AssetLocation::from_absolute(&live).expect("classify live file");
    let new_id = crate::storage::asset_store::get_asset_id_by_location(&live_location)
        .expect("encoded live lookup")
        .expect("rebuilt live file must have an encoded row");
    assert_ne!(
        new_id.as_str(),
        "legacy_live_row",
        "the rebuild must derive a new record, not reuse the legacy id"
    );
    assert_eq!(
        records
            .get(new_id.as_str())
            .expect("rebuilt live record")
            .path,
        live_location.rel,
        "rebuilt record must be root-relative"
    );

    // A ghost path has no filesystem source, so the rebuild leaves no row.
    let ghost_location =
        AssetLocation::from_absolute(Path::new(&ghost_abs)).expect("classify ghost path");
    assert!(
        crate::storage::asset_store::get_asset_id_by_location(&ghost_location)
            .expect("ghost lookup")
            .is_none(),
        "a legacy row with no filesystem source must not become an encoded row"
    );
}
