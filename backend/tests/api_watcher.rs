//! E2E test: `fs_notify_watcher` flag controls auto-indexing behaviour, and
//! `album_index` correctly scopes to the requested path.
//!
//! Sequence verified:
//! 1. `fs_notify_watcher = false` → placing a file does NOT auto-index it.
//! 2. `album_index("subdir_a")` → only the file in `subdir_a` is indexed.
//! 3. Enabling the watcher does NOT retroactively index pre-existing files.
//! 4. `album_index("/")` (root) → all un-indexed files are found.

use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use picasu::{APP_CONFIG, AppConfig, build_rocket_with_config};
use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use serde_json::Value;
use snapfab::test_image::{PhotoSpec, generate_batch};

// ── Helpers ──────────────────────────────────────────────────────────────────

fn make_client() -> Client {
    let config = APP_CONFIG
        .get()
        .expect("APP_CONFIG installed by AppConfig::init()")
        .read()
        .expect("config lock not poisoned")
        .clone();
    Client::tracked(build_rocket_with_config(config)).expect("rocket client")
}

fn auth_cookie(client: &Client) -> rocket::http::Cookie<'static> {
    // The bootstrap window enrolls only via POST /post/users/bootstrap:
    // enroll the first admin once, then log in with its credentials. The
    // token is cached: nothing in this test revokes sessions, and each
    // login would otherwise pay a full-KDF round (integration tests link
    // the lib without cfg(test)).
    static ADMIN_TOKEN: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let token = ADMIN_TOKEN
        .get_or_init(|| {
            let body = r#"{"userId":"admin","password":"secret123"}"#;
            let r = client
                .post("/post/users/bootstrap")
                .header(ContentType::JSON)
                .body(body)
                .dispatch();
            assert_eq!(r.status(), Status::Ok, "bootstrap");
            let r = client
                .post("/post/users/authenticate")
                .header(ContentType::JSON)
                .body(body)
                .dispatch();
            assert_eq!(r.status(), Status::Ok, "authenticate");
            let set_cookie = r.headers().get_one("Set-Cookie").expect("Set-Cookie");
            let pair = set_cookie.split(';').next().expect("cookie pair");
            pair.strip_prefix("jwt=").expect("jwt cookie").to_owned()
        })
        .clone();
    rocket::http::Cookie::new("jwt", token)
}

/// Total number of items visible in the full library timeline.
fn indexed_count(client: &Client, image_home: &Path) -> u64 {
    let cookie = auth_cookie(client);
    let body = serde_json::json!({ "Path": image_home.to_string_lossy() });
    let r = client
        .post("/get/prefetch")
        .cookie(cookie)
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch();
    assert_eq!(r.status(), Status::Ok, "prefetch");
    let v: Value = serde_json::from_slice(&r.into_bytes().expect("prefetch body"))
        .expect("prefetch response must be JSON");
    v["prefetch"]["dataLength"].as_u64().unwrap_or(0)
}

/// Number of indexed rows whose path contains `path` exactly enough to
/// identify a single file (full absolute path).
fn path_count(client: &Client, path: &Path) -> u64 {
    let cookie = auth_cookie(client);
    let body = serde_json::json!({ "Path": path.to_string_lossy() });
    let r = client
        .post("/get/prefetch")
        .cookie(cookie)
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch();
    assert_eq!(r.status(), Status::Ok, "prefetch");
    let v: Value = serde_json::from_slice(&r.into_bytes().expect("prefetch body"))
        .expect("prefetch response must be JSON");
    v["prefetch"]["dataLength"].as_u64().unwrap_or(0)
}

/// Trigger an album index on `album_path` (relative to `IMAGE_HOME`, `/` = root)
/// and block until the job reaches the `completed` state.
fn run_album_index(client: &Client, album_path: &str) {
    let cookie = auth_cookie(client);
    let body = serde_json::json!({ "album": album_path });
    let r = client
        .post("/post/index/album")
        .cookie(cookie.clone())
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch();
    assert_eq!(r.status(), Status::Accepted, "album_index({album_path})");

    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let r = client
            .get("/get/index/status")
            .cookie(cookie.clone())
            .dispatch();
        let v: Value = serde_json::from_slice(&r.into_bytes().expect("status body"))
            .expect("index status response must be JSON");
        match v["state"].as_str().unwrap_or("unknown") {
            "completed" => return,
            "failed" => panic!("album_index({album_path}) reported failure"),
            "canceled" => panic!("album_index({album_path}) was canceled"),
            _ => {}
        }
        assert!(
            Instant::now() < deadline,
            "album_index({album_path}) did not complete within 30 s"
        );
        thread::sleep(Duration::from_millis(100));
    }
}

/// Place a minimal JPEG at `image_home/relative` without triggering any scan.
fn place_photo(image_home: &Path, relative: &str) {
    let dest = image_home.join(relative);
    std::fs::create_dir_all(dest.parent().expect("parent dir")).expect("create dirs");
    generate_batch(&[PhotoSpec {
        output: Some(dest.to_string_lossy().to_string()),
        format: Some("jpeg".into()),
        width: Some(4),
        height: Some(4),
        tags: None,
        exif_date: None,
        minimal: false,
    }])
    .expect("generate test photo");
}

// ── Test ─────────────────────────────────────────────────────────────────────

#[allow(clippy::too_many_lines)]
#[test]
fn watcher_disabled_and_album_index_targeting() {
    // ── Setup ─────────────────────────────────────────────────────────────
    let dir = tempfile::tempdir().expect("tempdir");
    let data_dir = dir.path().join("data");
    let cfg_dir = dir.path().join("config");
    let image_home = dir.path().join("images");

    std::fs::create_dir_all(&data_dir).expect("create PICASU_DATA_HOME dir");
    std::fs::create_dir_all(&cfg_dir).expect("create PICASU_CONFIG_HOME dir");
    std::fs::create_dir_all(&image_home).expect("create PICASU_IMAGE_HOME dir");

    // Start with watcher disabled so nothing is auto-indexed via FS events.
    std::fs::write(
        cfg_dir.join("config.toml"),
        "[gallery]\nfs_notify_watcher = false\n",
    )
    .expect("write watcher-disabled config.toml");

    unsafe {
        std::env::set_var(
            "PICASU_CONFIG_HOME",
            cfg_dir.to_str().expect("config home path is UTF-8"),
        );
        std::env::set_var(
            "PICASU_DATA_HOME",
            data_dir.to_str().expect("data home path is UTF-8"),
        );
        std::env::set_var(
            "PICASU_IMAGE_HOME",
            image_home.to_str().expect("image home path is UTF-8"),
        );
    }

    AppConfig::init(picasu::CliOverrides::default()).expect("test config init must succeed");

    // The first admin is enrolled through the bootstrap window (empty
    // store + flag); production defaults to closed.
    {
        let mut cfg = APP_CONFIG
            .get()
            .expect("APP_CONFIG installed by AppConfig::init()")
            .write()
            .expect("config lock not poisoned");
        cfg.bootstrap_admin = true;
    }

    {
        let cfg = APP_CONFIG
            .get()
            .expect("APP_CONFIG installed by AppConfig::init()")
            .read()
            .expect("config lock not poisoned");
        assert!(!cfg.fs_notify_watcher, "watcher should start disabled");
    }

    // ── Phase 1: place file — nothing should be indexed ───────────────────
    place_photo(&image_home, "subdir_a/photo_a.jpg");

    let client = make_client();
    assert_eq!(
        indexed_count(&client, &image_home),
        0,
        "watcher disabled: file placed without scan must not appear in index"
    );

    // ── Phase 2: album_index on subdir_a — only photo_a indexed ──────────
    run_album_index(&client, "subdir_a");
    assert_eq!(
        indexed_count(&client, &image_home),
        1,
        "album_index(subdir_a) must index exactly the one file in that folder"
    );

    // ── Phase 3: add photo_b in subdir_b — still only 1 item ─────────────
    place_photo(&image_home, "subdir_b/photo_b.jpg");
    assert_eq!(
        indexed_count(&client, &image_home),
        1,
        "new file placed while watcher is disabled must not appear automatically"
    );

    // ── Phase 4: enabling the watcher must not retroactively scan ─────────
    {
        let mut cfg = APP_CONFIG
            .get()
            .expect("APP_CONFIG installed by AppConfig::init()")
            .read()
            .expect("config lock not poisoned")
            .clone();
        cfg.fs_notify_watcher = true;
        AppConfig::update(cfg).expect("enable watcher");
    }
    // Give any spurious background activity a moment to settle.
    thread::sleep(Duration::from_millis(300));
    assert_eq!(
        indexed_count(&client, &image_home),
        1,
        "enabling the watcher must not retroactively index pre-existing files"
    );

    // Rename the indexed file and verify the row follows (REQ-2).
    let old_path = image_home.join("subdir_a/photo_a.jpg");
    let new_path = image_home.join("subdir_a/renamed_a.jpg");
    assert_eq!(
        path_count(&client, &old_path),
        1,
        "before rename: old path must be indexed"
    );
    assert_eq!(
        path_count(&client, &new_path),
        0,
        "before rename: new path must not be indexed"
    );

    std::fs::rename(&old_path, &new_path).expect("rename photo_a");

    let deadline = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline {
        if path_count(&client, &old_path) == 0 && path_count(&client, &new_path) == 1 {
            break;
        }
        thread::sleep(Duration::from_millis(200));
    }
    assert_eq!(
        path_count(&client, &old_path),
        0,
        "after rename: old path must no longer be indexed"
    );
    assert_eq!(
        path_count(&client, &new_path),
        1,
        "after rename: new path must be indexed"
    );

    // Directory rename follows the descendant row (REQ-3).
    let old_dir_file = image_home.join("subdir_a/renamed_a.jpg");
    let new_dir_file = image_home.join("subdir_c/renamed_a.jpg");
    assert_eq!(
        path_count(&client, &old_dir_file),
        1,
        "before dir rename: old file path must be indexed"
    );
    std::fs::rename(image_home.join("subdir_a"), image_home.join("subdir_c"))
        .expect("rename subdir_a to subdir_c");

    let deadline = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline {
        if path_count(&client, &old_dir_file) == 0 && path_count(&client, &new_dir_file) == 1 {
            break;
        }
        thread::sleep(Duration::from_millis(200));
    }
    assert_eq!(
        path_count(&client, &old_dir_file),
        0,
        "after dir rename: old file path must not be indexed"
    );
    assert_eq!(
        path_count(&client, &new_dir_file),
        1,
        "after dir rename: new subdir_c file path must be indexed"
    );

    // Reset to disabled for the final scan phase.
    {
        let mut cfg = APP_CONFIG
            .get()
            .expect("APP_CONFIG installed by AppConfig::init()")
            .read()
            .expect("config lock not poisoned")
            .clone();
        cfg.fs_notify_watcher = false;
        AppConfig::update(cfg).expect("disable watcher");
    }

    // ── Phase 5: album_index on root — both photos indexed ────────────────
    run_album_index(&client, "/");
    assert_eq!(
        indexed_count(&client, &image_home),
        2,
        "album_index(/) must index all files under image_home"
    );

    // ── Cleanup ───────────────────────────────────────────────────────────
    unsafe {
        std::env::remove_var("PICASU_CONFIG_HOME");
        std::env::remove_var("PICASU_DATA_HOME");
        std::env::remove_var("PICASU_IMAGE_HOME");
    }
}
