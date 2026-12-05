use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex, RwLock};

use redb::ReadableTable;
use tempfile::TempDir;

use crate::model::config::{APP_CONFIG, AppConfig};
use crate::process::dir_album;
use crate::router::builder::build_rocket_with_config;
use crate::storage::cache::TREE_SNAPSHOT;
use crate::storage::db::METADATA_TABLE;
use crate::storage::db::TREE;
use crate::storage::files::DATA_PATH;
use crate::storage::files::get_resolved_image_home;
use rocket::local::blocking::Client;

/// Holds the tempdir alive for the entire test binary run.
pub struct TestEnv {
    pub _dir: TempDir,
}

pub static TEST_ENV: LazyLock<TestEnv> = LazyLock::new(|| {
    // Enable the test-only DB probe route for the entire `cargo test` process
    // (all scenario tests share one process).
    crate::router::get::get_test_probe::enable_test_probe();

    let dir = tempfile::tempdir().expect("create tempdir");
    let data_path = dir.path().to_path_buf();

    DATA_PATH
        .set(data_path.clone())
        .expect("DATA_PATH already set");

    let mut test_config = AppConfig::default();
    let image_home = data_path.join("images");
    std::fs::create_dir_all(&image_home).expect("create test image home");
    test_config.image_home = Some(image_home);
    // Opt the whole test binary into bootstrap mode: scenario tests start
    // with the empty-store window open (unauthenticated first create via
    // `POST /post/users/bootstrap`). Production's default is closed, so the
    // closed-mode behavior needs its own explicit test (`tests/enroll_gate`).
    test_config.bootstrap_admin = true;
    APP_CONFIG
        .set(RwLock::new(test_config))
        .expect("APP_CONFIG already set");

    {
        let txn = TREE.in_disk.begin_write().expect("begin write txn");
        txn.open_table(METADATA_TABLE)
            .expect("create METADATA_TABLE");
        txn.open_table(crate::storage::db::ASSET_BY_PATH)
            .expect("create ASSET_BY_PATH");
        txn.open_table(crate::storage::db::ASSET_BY_ID)
            .expect("create ASSET_BY_ID");
        txn.open_table(crate::storage::db::ASSET_BY_ALBUM)
            .expect("create ASSET_BY_ALBUM");
        txn.open_table(crate::storage::db::DUPE_INDEX)
            .expect("create DUPE_INDEX");
        txn.open_table(crate::storage::db::REVOCATIONS)
            .expect("create REVOCATIONS");
        txn.commit().expect("commit");
    }

    TestEnv { _dir: dir }
});

/// Read the stored album metadata payload for `album_id`.
pub fn read_album_payload(album_id: &str) -> crate::model::metadata_record::AlbumPayload {
    let txn = TREE.in_disk.begin_read().expect("begin read album payload");
    let table = txn
        .open_table(METADATA_TABLE)
        .expect("open METADATA_TABLE for album payload");
    match table.get(album_id).expect("get album payload") {
        Some(guard) => match guard.value() {
            crate::model::metadata_record::MetadataRecord::Album(payload) => payload,
            other => panic!("album {album_id} does not hold an album payload: {other:?}"),
        },
        None => panic!("album {album_id} has no metadata payload"),
    }
}

/// Member ids of `album_id` in `ASSET_BY_ALBUM` (key order).
pub fn album_member_ids(album_id: &str) -> Vec<String> {
    let txn = TREE.in_disk.begin_write().expect("begin write member scan");
    let members =
        crate::storage::asset_store::list_album_members(&txn, album_id).expect("list members");
    drop(txn);
    members
}

/// Assert the album's stored aggregates equal a fresh recompute from the
/// member table. Uses the same timestamp rule as production
/// (`DEFAULT_PRIORITY_LIST`) and the record's `file_size`.
///
/// For an empty album only the aggregate fields are pinned; its cover follows
/// the descendant rule and is exercised by the empty-transition test.
pub fn assert_album_aggregates_exact(album_id: &str) {
    use crate::model::abstract_data::AbstractData;

    let payload = read_album_payload(album_id);
    let members = album_member_ids(album_id);
    assert_eq!(
        payload.item_count,
        members.len(),
        "album {album_id} item_count must equal member rows"
    );

    let mut expected_size = 0u64;
    let mut min_ts = i64::MAX;
    let mut max_ts = i64::MIN;
    let mut cover: Option<arrayvec::ArrayString<64>> = None;
    let mut cover_ts = i64::MAX;
    for member in &members {
        let record = crate::storage::asset_store::get_asset_by_id(member)
            .expect("read member record")
            .unwrap_or_else(|| panic!("member {member} of {album_id} has no record"));
        let metadata = crate::process::transitor::load_metadata_record(member)
            .expect("read member metadata payload");
        let ad = crate::model::metadata_record::compose_abstract_data(&record, metadata.as_ref());
        let ts = ad.compute_timestamp(crate::constant::DEFAULT_PRIORITY_LIST);
        min_ts = min_ts.min(ts);
        max_ts = max_ts.max(ts);
        expected_size += record.file_size;
        if ts < cover_ts {
            cover_ts = ts;
            cover = Some(record.asset_id);
        }
        if let AbstractData::Album(_) = ad {
            panic!("album members must be media assets");
        }
    }

    assert_eq!(
        payload.item_size, expected_size,
        "album {album_id} item_size must equal member sizes"
    );
    // Slice B: range/cover may be stale (aggregates_dirty) until the lazy
    // refresh runs; only pin them when the album is clean.
    if !payload.aggregates_dirty {
        if members.is_empty() {
            assert_eq!(payload.start_time, None, "empty album start_time");
            assert_eq!(payload.end_time, None, "empty album end_time");
        } else {
            assert_eq!(
                payload.start_time,
                Some(min_ts),
                "album {album_id} start_time must be the oldest member"
            );
            assert_eq!(
                payload.end_time,
                Some(max_ts),
                "album {album_id} end_time must be the newest member"
            );
            assert_eq!(
                payload.cover, cover,
                "album {album_id} cover must be the oldest member"
            );
        }
    }
}

/// The image home path used by the test environment.
/// Derived from the test config that `TEST_ENV` sets up.
pub fn test_image_home() -> PathBuf {
    let _ = &*TEST_ENV;
    get_resolved_image_home().expect("IMAGE_HOME must be configured in test config")
}

/// Serialize the fields from `updates` into the config and write a
/// config.toml to the test directory for audit.  Affects the next call to
/// `make_client()` (the guard reads `APP_CONFIG` at request time).
pub fn write_config(updates: &serde_json::Value) {
    use serde::Serialize;
    #[derive(Serialize)]
    struct ConfigFile<'a> {
        picasu: &'a AppConfig,
    }
    let mut config = APP_CONFIG
        .get()
        .expect("APP_CONFIG set by TEST_ENV")
        .write()
        .expect("APP_CONFIG lock not poisoned");
    if let Some(obj) = updates.as_object() {
        if let Some(val) = obj
            .get("read_only_mode")
            .and_then(serde_json::Value::as_bool)
        {
            config.read_only_mode = val;
        }
        if let Some(val) = obj
            .get("allow_registration")
            .and_then(serde_json::Value::as_bool)
        {
            config.allow_registration = val;
        }
        if let Some(val) = obj
            .get("trivial_passwords")
            .and_then(serde_json::Value::as_bool)
        {
            config.trivial_passwords = val;
        }
        if let Some(val) = obj
            .get("bootstrap_admin")
            .and_then(serde_json::Value::as_bool)
        {
            config.bootstrap_admin = val;
        }
        if let Some(val) = obj
            .get("fs_notify_watcher")
            .and_then(serde_json::Value::as_bool)
        {
            config.fs_notify_watcher = val;
        }
        if let Some(val) = obj
            .get("validate_upload_content")
            .and_then(serde_json::Value::as_bool)
        {
            config.validate_upload_content = val;
        }
        if let Some(val) = obj
            .get("use_client_timestamp_info")
            .and_then(serde_json::Value::as_bool)
        {
            config.use_client_timestamp_info = val;
        }
        if let Some(val) = obj
            .get("normalize_upload_filenames")
            .and_then(serde_json::Value::as_bool)
        {
            config.normalize_upload_filenames = val;
        }
    }
    // Write a copy to disk for documentation/debugging.
    let data_path = DATA_PATH.get().expect("DATA_PATH set");
    let config_path = data_path.join("config.toml");
    if let Ok(toml) = toml::to_string_pretty(&ConfigFile { picasu: &config }) {
        let _ = std::fs::write(&config_path, toml);
    }
}

/// Serializes all scenario tests so they run one at a time.
/// The tests share a common `DATA_PATH`, TREE, and image directory.
/// Without this guard, parallel scenario tests collide on the indexer,
/// `TREE_SNAPSHOT` timestamp keys, `APP_CONFIG` mutations, and filesystem
/// state — causing non-deterministic failures.
pub static TEST_SERIAL_GUARD: Mutex<()> = Mutex::new(());

/// Reset the login-throttle knobs to the shipped defaults (canonical values
/// live beside the schedules in `auth::rate_limit`). Split from
/// [`reset_backend_state`] so that function stays within the line budget.
fn reset_login_throttle_knobs(config: &mut AppConfig) {
    use crate::auth::rate_limit as throttle;
    config.trust_proxy_forwarded_for = false;
    config.login_ip_window_secs = throttle::LOGIN_IP_WINDOW_SECS;
    config.login_ip_max_failures = throttle::LOGIN_IP_MAX_FAILURES;
    config.login_ip_base_ban_secs = throttle::LOGIN_IP_BASE_BAN_SECS;
    config.login_ip_max_ban_secs = throttle::LOGIN_IP_MAX_BAN_SECS;
    config.login_ip_long_window_secs = throttle::LOGIN_IP_LONG_WINDOW_SECS;
    config.login_ip_long_max_failures = throttle::LOGIN_IP_LONG_MAX_FAILURES;
    config.login_ip_long_base_ban_secs = throttle::LOGIN_IP_LONG_BASE_BAN_SECS;
    config.login_ip_long_max_ban_secs = throttle::LOGIN_IP_LONG_MAX_BAN_SECS;
    config.login_user_long_window_secs = throttle::LOGIN_USER_LONG_WINDOW_SECS;
    config.login_user_long_max_failures = throttle::LOGIN_USER_LONG_MAX_FAILURES;
    config.login_user_long_base_ban_secs = throttle::LOGIN_USER_LONG_BASE_BAN_SECS;
    config.login_user_long_max_ban_secs = throttle::LOGIN_USER_LONG_MAX_BAN_SECS;
}

/// Test-harness fence for the intake queues: hold workers, drop queued items,
/// wait for in-flight dispatch to finish, drain the writer, then release.
#[cfg(test)]
fn fence_intake_queue() {
    crate::tasks::queue::worker::hold_intake();
    crate::tasks::queue::intake::drain_intake_channels();
    // Cancel (rather than release) any worker parked mid-dispatch so its item
    // cannot resurrect rows after the wipe below. Released workers finish first.
    crate::tasks::queue::worker::cancel_intake();
    let intake_deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while crate::tasks::queue::worker::intake_in_flight() > 0
        && std::time::Instant::now() < intake_deadline
    {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    crate::tasks::queue::writer::barrier_sync();
    crate::tasks::queue::worker::release_intake();
    crate::tasks::queue::worker::clear_intake_cancel();
}

/// The revision table has a `u64` value type, so it cannot share the
/// generic string-keyed drain loop with the other asset tables.
fn clear_user_shares_revision(txn: &redb::WriteTransaction) {
    let mut table = txn
        .open_table(crate::storage::db::USER_SHARES_REVISION)
        .expect("open USER_SHARES_REVISION for cleanup");
    let keys: Vec<String> = table
        .iter()
        .expect("iterate USER_SHARES_REVISION")
        .map(|r| r.expect("read row").0.value().to_string())
        .collect();
    for key in &keys {
        table.remove(key.as_str()).expect("remove key");
    }
}

/// Reset all shared backend state between scenario tests.
/// This prevents data contamination across serialized scenarios
/// by clearing the database, caches, filesystem, and config mutations.
pub fn reset_backend_state() {
    // Drain the serial writer + cascade queues first so no in-flight flush
    // can land on disk between/after the table wipes below.
    crate::tasks::queue::writer::barrier_sync();

    // Quiesce any in-flight index job before wiping shared state, so a
    // leaked job from a previous scenario cannot race the wipe or compete
    // for the shared writer/cascade/worker resources.
    crate::tasks::actor::album_index::cancel_and_wait_index_idle(
        crate::tests::fixtures::wait::index_timeout_ms(),
    );

    // Fence the intake queues (test harness only).
    fence_intake_queue();

    // Clear in-memory caches.
    TREE_SNAPSHOT.in_memory.clear();
    *TREE.in_memory.write().expect("TREE in_memory lock") = Arc::new(vec![]);
    crate::storage::tree_view::invalidate_tree_view();

    // Clear on-disk query snapshot cache tables.
    {
        let query_db = &crate::storage::cache::QUERY_SNAPSHOT.in_disk;
        if let Ok(txn) = query_db.begin_write() {
            // The query snapshot tables are named by version timestamp.
            // We can't enumerate table names in redb, but clearing the
            // in-memory cache above is sufficient for most cases.
            txn.commit().expect("commit query snapshot cleanup");
        }
    }

    // Drain the on-disk index table.
    let txn = TREE
        .in_disk
        .begin_write()
        .expect("begin db write for cleanup");
    {
        let mut table = txn
            .open_table(METADATA_TABLE)
            .expect("open METADATA_TABLE for cleanup");
        let keys: Vec<String> = table
            .iter()
            .expect("iterate METADATA_TABLE")
            .map(|r| r.expect("read row").0.value().to_string())
            .collect();
        for key in &keys {
            table.remove(key.as_str()).expect("remove key");
        }
    }
    txn.commit().expect("commit METADATA_TABLE drain");

    // Also drain the path-primary asset tables and the user store.
    let txn = TREE
        .in_disk
        .begin_write()
        .expect("begin db write for asset table cleanup");
    for table_def in [
        crate::storage::db::ASSET_BY_PATH,
        crate::storage::db::ASSET_BY_ID,
        crate::storage::db::ASSET_BY_ALBUM,
        crate::storage::db::DUPE_INDEX,
        crate::storage::db::INVITES,
        crate::storage::db::REVOCATIONS,
        crate::storage::db::USER_SHARES,
    ] {
        let mut table = txn
            .open_table(table_def)
            .expect("open asset table for cleanup");
        let keys: Vec<String> = table
            .iter()
            .expect("iterate asset table")
            .filter_map(|r| r.ok().map(|(k, _)| k.value().to_string()))
            .collect();
        for key in &keys {
            table.remove(key.as_str()).expect("remove key");
        }
    }
    clear_user_shares_revision(&txn);
    txn.commit().expect("commit asset table drain");

    // Wipe everything under DATA_PATH except the open `db/` directory.
    // `TREE_SNAPSHOT_IN_DISK` keeps `db/index_v5.redb` open for the whole
    // test binary, so its file must not be unlinked. This removes residual
    // content-addressed thumbnails (`object/compressed/...`), stale config
    // files, and any other on-disk residue a previous scenario left behind.
    let data_path = DATA_PATH.get().expect("DATA_PATH set");
    for entry in std::fs::read_dir(data_path)
        .unwrap_or_else(|e| panic!("read DATA_PATH {}: {e}", data_path.display()))
    {
        let entry = entry.expect("read DATA_PATH entry");
        if entry.file_name() == "db" {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            std::fs::remove_dir_all(&path)
                .unwrap_or_else(|e| panic!("remove {}: {e}", path.display()));
        } else {
            std::fs::remove_file(&path)
                .unwrap_or_else(|e| panic!("remove {}: {e}", path.display()));
        }
    }

    // Recreate the image directory.
    let image_home = test_image_home();
    std::fs::create_dir_all(&image_home)
        .unwrap_or_else(|e| panic!("create image_home {}: {e}", image_home.display()));

    // Remove the user store so authenticated scenarios never leak
    // password hashes into later (empty-store) scenarios. The DATA_PATH wipe
    // above already removes it in practice; this makes the guarantee
    // explicit and independent of wipe ordering.
    crate::auth::user_store::remove_store(&crate::auth::users::user_store_path());

    // Clear directory album cache so stale album IDs are not reused.
    dir_album::reset_dir_album_cache();

    // Reset config mutations (e.g. read_only_mode set by write_config).
    let mut config = APP_CONFIG
        .get()
        .expect("APP_CONFIG set")
        .write()
        .expect("APP_CONFIG lock");
    config.read_only_mode = false;
    config.allow_registration = false;
    config.trivial_passwords = false;
    config.users_home = None;
    // Tests run in bootstrap mode (empty-store window open); production's
    // default is closed. Individual tests opt out via `write_config`.
    config.bootstrap_admin = true;
    config.fs_notify_watcher = true;
    config.index_backstop_interval_secs = 0;
    config.normalize_upload_filenames = true;
    config.validate_upload_content = true;
    config.use_client_timestamp_info = false;
    // Reset login-throttle knobs to the shipped defaults: throttle tests
    // shrink them and the tracker rebuilds from whatever is configured.
    // Canonical values live beside the schedules in `auth::rate_limit`.
    reset_login_throttle_knobs(&mut config);

    // Drop the shared login throttle tracker so scenarios never inherit
    // failure counts or bans from a previous scenario.
    crate::router::post::users_authenticate::reset_login_throttle();
    crate::router::put::users_password::reset_password_throttle();
}

/// Build the test Rocket instance with the current `APP_CONFIG`, without a
/// client. Used by tests that inspect the mounted route table.
pub fn build_test_rocket() -> rocket::Rocket<rocket::Build> {
    let _ = &*TEST_ENV;
    let config = APP_CONFIG
        .get()
        .expect("APP_CONFIG set")
        .read()
        .expect("APP_CONFIG lock")
        .clone();
    build_rocket_with_config(config)
}

/// Build a Rocket test client with the current `APP_CONFIG`.
pub fn make_client() -> Client {
    Client::tracked(build_test_rocket()).expect("valid rocket instance")
}

/// Serialize a test against the shared backend state; every test module
/// funnels through here instead of module-local copies.
pub fn lock() -> std::sync::MutexGuard<'static, ()> {
    TEST_SERIAL_GUARD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Reset shared state and return a fresh client (bootstrap mode, empty
/// store).
pub fn setup() -> Client {
    let _ = &*TEST_ENV;
    reset_backend_state();
    make_client()
}

/// [`setup`] plus `set_image_home`: required by discovery fixtures that
/// resolve paths through a module-level `OnceLock`, not the config.
pub fn setup_image_home() -> Client {
    let _ = &*TEST_ENV;
    reset_backend_state();
    crate::tests::fixtures::set_image_home(test_image_home());
    make_client()
}

/// Mint a `jwt` cookie for an existing user id without hashing (signs
/// locally). The token carries the user's current token version, so the
/// guard accepts it exactly like a freshly minted one.
pub fn cookie(id: &str, admin: bool) -> rocket::http::Cookie<'static> {
    let ver = crate::auth::users::user_record(id)
        .ok()
        .flatten()
        .map_or_default(|record| record.ver);
    let claims = crate::router::auth::ClaimsSession::new_user(id.to_string(), admin, ver);
    rocket::http::Cookie::new("jwt", claims.encode())
}

/// Create the user record and, when a password is given, write its hash
/// directly to the passwd file. Each given password pays one PBKDF2 round.
pub fn seed(id: &str, admin: bool, password: Option<&str>) {
    let generated;
    let pw = if let Some(pw) = password {
        pw
    } else {
        generated = crate::tests::fixtures::test_password(id);
        generated.as_str()
    };
    crate::auth::users::provision_user(id, pw, admin).expect("seed user");
}

/// Temporarily flip the bootstrap flag (enrollment-window tests opt out of
/// the harness default); `reset_backend_state` restores it.
pub fn set_bootstrap_admin(enabled: bool) {
    let mut config = crate::model::config::APP_CONFIG
        .get()
        .expect("APP_CONFIG set")
        .write()
        .expect("APP_CONFIG lock");
    config.bootstrap_admin = enabled;
}

/// Log in over HTTP; returns the status and, on success, the session
/// profile plus the raw token from the `Set-Cookie` header. Each call
/// pays one PBKDF2 round (two for unknown users: dummy verify).
pub fn login(
    client: &Client,
    user_id: &str,
    password: &str,
) -> (
    rocket::http::Status,
    Option<serde_json::Value>,
    Option<String>,
) {
    let resp = client
        .post("/post/users/authenticate")
        .header(rocket::http::ContentType::JSON)
        .body(serde_json::json!({ "userId": user_id, "password": password }).to_string())
        .dispatch();
    let status = resp.status();
    let ok = status == rocket::http::Status::Ok;
    let token = resp
        .headers()
        .get_one("Set-Cookie")
        .and_then(|h| h.split(';').next())
        .and_then(|pair| pair.strip_prefix("jwt="))
        .map(str::to_string)
        .filter(|_| ok);
    let profile: Option<serde_json::Value> = resp
        .into_string()
        .and_then(|b| serde_json::from_str(&b).ok())
        .filter(|_| ok);
    (status, profile, token)
}

/// [`login`] reduced to the status, for call sites that only assert codes.
pub fn login_status(client: &Client, user_id: &str, password: &str) -> rocket::http::Status {
    login(client, user_id, password).0
}

/// Decode a session cookie token back into claims (no hashing).
pub fn decode(token: &str) -> crate::router::auth::ClaimsSession {
    let validation = jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::HS256);
    crate::router::auth::decode_typed(token, &validation).expect("decode token")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `reset_backend_state` must leave no on-disk residue between scenarios
    /// except the still-open redb database under `db/`. Otherwise a delete
    /// scenario can remove shared thumbnails in `object/compressed` that a
    /// later scenario still expects.
    #[test]
    fn reset_backend_state_wipes_data_path_residue() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;
        let data_path = DATA_PATH.get().expect("DATA_PATH set");

        let thumb = data_path.join("object/compressed/ab/abcdef0123456789.jpg");
        std::fs::create_dir_all(thumb.parent().expect("thumb has a parent dir"))
            .expect("create stale thumbnail parent");
        std::fs::write(&thumb, b"stale thumbnail").expect("write stale thumbnail");
        let config_file = data_path.join("config.toml");
        std::fs::write(&config_file, b"stale config").expect("write stale config");
        let db_file = data_path.join("db/index_v5.redb");
        assert!(db_file.exists(), "open redb file must exist before reset");

        reset_backend_state();

        assert!(!thumb.exists(), "residual thumbnail must be wiped");
        assert!(!config_file.exists(), "stale config.toml must be wiped");
        assert!(db_file.exists(), "open redb file must survive the wipe");
        assert!(test_image_home().exists(), "image_home must be recreated");
    }

    /// After `reset_backend_state` returns, no previously submitted writer
    /// queue item may still land on disk.
    #[tokio::test(flavor = "multi_thread")]
    #[allow(clippy::await_holding_lock)]
    async fn reset_backend_state_drains_writer_queue() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;

        reset_backend_state();

        let root = test_image_home().join("reset_drain");
        std::fs::create_dir_all(&root).expect("create reset_drain dir");
        let path = root.join("photo.jpg");
        snapfab::generate_batch(&[snapfab::PhotoSpec {
            output: Some(path.to_string_lossy().into_owned()),
            format: Some("jpeg".into()),
            width: Some(4),
            height: Some(4),
            tags: None,
            exif_date: None,
            minimal: false,
        }])
        .expect("generate reset-drain photo");
        let hash = crate::process::hash::blake3_hasher(
            std::fs::File::open(&path).expect("open reset-drain photo"),
        )
        .expect("hash reset-drain photo");
        let data = crate::model::abstract_data::AbstractData::new(&path, hash)
            .expect("build reset-drain data");

        // Slow the flush so it cannot finish before reset runs.
        crate::tasks::batcher::flush_tree::FLUSH_DELAY_MS
            .store(200, std::sync::atomic::Ordering::SeqCst);

        // Submit a flush without waiting for it to complete, then reset
        // immediately so the item is (pre-fix) still pending during the wipe.
        crate::tasks::queue::writer::submit_flush_insert(vec![data])
            .await
            .expect("submit reset-drain flush");

        reset_backend_state();

        // Release the delay for any later flush.
        crate::tasks::batcher::flush_tree::FLUSH_DELAY_MS
            .store(0, std::sync::atomic::Ordering::SeqCst);

        // Let any (pre-fix) still-pending flush finish.
        crate::tasks::queue::writer::barrier().await;
        std::thread::sleep(std::time::Duration::from_millis(100));

        let txn = TREE.in_disk.begin_read().expect("begin read after reset");
        let table = txn
            .open_table(METADATA_TABLE)
            .expect("open METADATA_TABLE after reset");
        let count = table.iter().expect("iterate METADATA_TABLE").count();
        assert_eq!(
            count, 0,
            "reset_backend_state must drain the writer queue; {count} rows survived"
        );

        std::fs::remove_dir_all(&root).ok();
    }

    #[tokio::test(flavor = "multi_thread")]
    #[allow(clippy::await_holding_lock)]
    async fn reset_backend_state_drains_all_asset_tables_and_snapshot() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;

        reset_backend_state();

        let root = test_image_home().join("reset_fuzz");
        std::fs::create_dir_all(&root).expect("create reset_fuzz dir");
        let path = root.join("photo.jpg");
        snapfab::generate_batch(&[snapfab::PhotoSpec {
            output: Some(path.to_string_lossy().into_owned()),
            format: Some("jpeg".into()),
            width: Some(4),
            height: Some(4),
            tags: None,
            exif_date: None,
            minimal: false,
        }])
        .expect("generate reset-fuzz photo");
        let hash = crate::process::hash::blake3_hasher(
            std::fs::File::open(&path).expect("open reset-fuzz photo"),
        )
        .expect("hash reset-fuzz photo");
        let data = crate::model::abstract_data::AbstractData::new(&path, hash)
            .expect("build reset-fuzz data");

        // Slow the flush so it cannot finish before reset runs.
        crate::tasks::batcher::flush_tree::FLUSH_DELAY_MS
            .store(200, std::sync::atomic::Ordering::SeqCst);

        // Submit a flush without waiting for it to complete, then reset
        // immediately so the item is still pending during the wipe.
        crate::tasks::queue::writer::submit_flush_insert(vec![data])
            .await
            .expect("submit reset-fuzz flush");

        reset_backend_state();

        // Release the delay for any later flush.
        crate::tasks::batcher::flush_tree::FLUSH_DELAY_MS
            .store(0, std::sync::atomic::Ordering::SeqCst);

        // Let any (pre-fix) still-pending flush finish.
        crate::tasks::queue::writer::barrier().await;
        std::thread::sleep(std::time::Duration::from_millis(100));

        // All asset tables must be empty.
        let txn = TREE.in_disk.begin_read().expect("begin read after reset");
        for (name, count) in [
            ("METADATA_TABLE", {
                let t = txn.open_table(METADATA_TABLE).expect("open METADATA_TABLE");
                t.iter().expect("iter").count()
            }),
            ("ASSET_BY_PATH", {
                let t = txn
                    .open_table(crate::storage::db::ASSET_BY_PATH)
                    .expect("open ASSET_BY_PATH");
                t.iter().expect("iter").count()
            }),
            ("ASSET_BY_ID", {
                let t = txn
                    .open_table(crate::storage::db::ASSET_BY_ID)
                    .expect("open ASSET_BY_ID");
                t.iter().expect("iter").count()
            }),
            ("ASSET_BY_ALBUM", {
                let t = txn
                    .open_table(crate::storage::db::ASSET_BY_ALBUM)
                    .expect("open ASSET_BY_ALBUM");
                t.iter().expect("iter").count()
            }),
            ("DUPE_INDEX", {
                let t = txn
                    .open_table(crate::storage::db::DUPE_INDEX)
                    .expect("open DUPE_INDEX");
                t.iter().expect("iter").count()
            }),
        ] {
            assert_eq!(count, 0, "reset must drain {name}; {count} rows survived");
        }
        drop(txn);

        // In-memory snapshot cache must be empty.
        assert!(
            TREE_SNAPSHOT.in_memory.is_empty(),
            "reset must clear TREE_SNAPSHOT in_memory"
        );

        std::fs::remove_dir_all(&root).ok();
    }

    /// An intake item parked mid-dispatch (worker dequeued it but has not
    /// indexed it) must not resurrect a row after `reset_backend_state`:
    /// the fence cancels the parked worker's item, so the wiped tables stay
    /// empty and releasing intake does not re-insert the row.
    #[tokio::test(flavor = "multi_thread")]
    #[allow(clippy::await_holding_lock)]
    async fn reset_backend_state_intake_parked_dispatch_does_not_resurrect() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;

        reset_backend_state();

        let root = test_image_home().join("intake_park");
        std::fs::create_dir_all(&root).expect("create intake_park dir");
        let path = root.join("photo.jpg");
        snapfab::generate_batch(&[snapfab::PhotoSpec {
            output: Some(path.to_string_lossy().into_owned()),
            format: Some("jpeg".into()),
            width: Some(4),
            height: Some(4),
            tags: None,
            exif_date: None,
            minimal: false,
        }])
        .expect("generate intake-park photo");

        // Park the worker after it dequeues the intake item.
        crate::tasks::queue::worker::hold_intake();
        crate::tasks::queue::intake::submit_watcher_index(path.clone())
            .await
            .expect("submit parked intake item");

        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            crate::tasks::queue::worker::wait_until_intake_held(),
        )
        .await
        .expect("a worker must dequeue the item and park mid-dispatch");

        // Reset while the worker is parked; the fence must cancel it.
        reset_backend_state();

        // Releasing must not let the cancelled item dispatch after the wipe.
        crate::tasks::queue::worker::release_intake();

        // Give any (buggy) late dispatch a chance to land.
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;

        let row = crate::storage::asset_store::get_asset_id_by_path(&path.to_string_lossy())
            .expect("read ASSET_BY_PATH after reset");
        assert!(
            row.is_none(),
            "parked intake item resurrected a row after reset: {row:?}"
        );

        let txn = TREE.in_disk.begin_read().expect("begin read after reset");
        for (name, count) in [
            ("METADATA_TABLE", {
                let t = txn.open_table(METADATA_TABLE).expect("open METADATA_TABLE");
                t.iter().expect("iter").count()
            }),
            ("ASSET_BY_PATH", {
                let t = txn
                    .open_table(crate::storage::db::ASSET_BY_PATH)
                    .expect("open ASSET_BY_PATH");
                t.iter().expect("iter").count()
            }),
            ("ASSET_BY_ID", {
                let t = txn
                    .open_table(crate::storage::db::ASSET_BY_ID)
                    .expect("open ASSET_BY_ID");
                t.iter().expect("iter").count()
            }),
        ] {
            assert_eq!(count, 0, "reset must drain {name}; {count} rows survived");
        }
        drop(txn);

        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn reset_backend_state_clears_user_store() {
        let _guard = TEST_SERIAL_GUARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = &*TEST_ENV;

        // Establish entry state: sibling scenario tests leave user rows
        // behind (their setup cleans at start, not at end).
        reset_backend_state();

        crate::auth::users::create_user("s2b-reset-user", true).expect("create user");
        let passwd_path = crate::auth::users::user_store_path();
        assert_eq!(
            crate::auth::users::user_count().expect("user count before reset"),
            1
        );
        assert!(passwd_path.exists(), "passwd file must exist before reset");

        reset_backend_state();

        assert_eq!(
            crate::auth::users::user_count().expect("user count after reset"),
            0,
            "SESSIONS table must be empty after reset"
        );
        assert!(
            crate::auth::users::list_users()
                .expect("list users after reset")
                .is_empty(),
            "reset wipes the user store"
        );
        assert_eq!(
            crate::auth::users::user_record("s2b-reset-user").expect("get user after reset"),
            None
        );
        assert!(
            !passwd_path.exists(),
            "passwd file must be removed by reset"
        );
    }
}
