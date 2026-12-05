#![cfg(test)]

//! Personal-area read isolation: a user sees their own personal album and
//! never another user's, and the `users_home` root itself is never listed.

use rocket::http::{ContentType, Status};
use serde_json::{Value, json};

use crate::model::user_share::{UserShare, UserSharePermission, UserShareSubject};
use crate::storage::user_shares::{create_user_share, revoke_user_share};
use crate::tests::bootstrap::{cookie, lock, seed, setup_image_home};
use crate::tests::share_ownership::{enable_users_home, personal_album_id};

fn user_share(sharer: &str, recipient: &str, subject: UserShareSubject) -> UserShare {
    UserShare {
        sharer: sharer.to_string(),
        recipient: recipient.to_string(),
        subject,
        permission: UserSharePermission::Read,
    }
}

#[test]
fn get_albums_omits_other_users_personal_album() {
    let _guard = lock();
    let client = setup_image_home();
    let users_home = enable_users_home();
    seed("read-a", false, None);
    seed("read-b", false, None);

    let a_album = personal_album_id(&users_home, "read-a");
    let b_album = personal_album_id(&users_home, "read-b");

    // As read-a: own album present, read-b's absent.
    let albums: Value = client
        .get("/get/get-albums")
        .cookie(cookie("read-a", false))
        .dispatch()
        .into_json()
        .expect("get-albums json");
    let ids: Vec<&str> = albums
        .as_array()
        .expect("album array")
        .iter()
        .filter_map(|a| a["albumId"].as_str())
        .collect();
    assert!(ids.contains(&a_album.as_str()), "own album missing");
    assert!(
        !ids.contains(&b_album.as_str()),
        "other user's personal album leaked: {ids:?}"
    );

    // root/owner markers on the own album
    let own = albums
        .as_array()
        .expect("album array")
        .iter()
        .find(|a| a["albumId"].as_str() == Some(&a_album))
        .expect("own album row");
    assert_eq!(own["root"], "personal");
    assert_eq!(own["owner"], "read-a");

    // As read-b: the mirror image.
    let albums: Value = client
        .get("/get/get-albums")
        .cookie(cookie("read-b", false))
        .dispatch()
        .into_json()
        .expect("get-albums json");
    let ids: Vec<&str> = albums
        .as_array()
        .expect("album array")
        .iter()
        .filter_map(|a| a["albumId"].as_str())
        .collect();
    assert!(ids.contains(&b_album.as_str()), "own album missing");
    assert!(
        !ids.contains(&a_album.as_str()),
        "other user's album leaked"
    );

    // users_home root itself never appears (no album with root == null personal root)
    assert!(
        !albums
            .as_array()
            .expect("album array")
            .iter()
            .any(|a| a["root"].is_null() && a["dirPath"].as_str() == Some("")),
        "users root leaked"
    );
}

fn wait_for_index_completion() {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        let status = crate::tasks::actor::album_index::album_index_status();
        match status.state {
            crate::tasks::actor::album_index::AlbumIndexState::Running => {}
            _ => return,
        }
        assert!(
            std::time::Instant::now() <= deadline,
            "index did not complete within 30s"
        );
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

#[test]
fn prefetch_include_personal_toggle_is_server_enforced() {
    let _guard = lock();
    let client = setup_image_home();
    let users_home = enable_users_home();
    seed("read-a", false, None);
    seed("read-b", false, None);

    let a_dir = users_home.join("read-a");
    let b_dir = users_home.join("read-b");
    std::fs::create_dir_all(&a_dir).expect("a dir");
    std::fs::create_dir_all(&b_dir).expect("b dir");
    let a_photo = a_dir.join("photo.jpg");
    let b_photo = b_dir.join("photo.jpg");
    snapfab::generate_batch(&[snapfab::PhotoSpec {
        output: Some(a_photo.to_string_lossy().into()),
        format: Some("jpeg".into()),
        width: Some(8),
        height: Some(8),
        tags: None,
        exif_date: None,
        minimal: false,
    }])
    .expect("gen a");
    snapfab::generate_batch(&[snapfab::PhotoSpec {
        output: Some(b_photo.to_string_lossy().into()),
        format: Some("jpeg".into()),
        width: Some(8),
        height: Some(8),
        tags: None,
        exif_date: None,
        minimal: false,
    }])
    .expect("gen b");

    crate::process::dir_album::reset_dir_album_cache();
    crate::tasks::actor::album_index::index_album_with_root("/", false, None)
        .expect("index accepted");
    wait_for_index_completion();

    let filter = serde_json::json!({
        "And": [
            {"Not": {"ExtType": "album"}},
            {"Trashed": false}
        ]
    });

    for user in ["read-a", "read-b"] {
        let resp = client
            .post("/get/prefetch")
            .cookie(cookie(user, false))
            .header(rocket::http::ContentType::JSON)
            .body(filter.to_string())
            .dispatch();
        assert_eq!(resp.status(), rocket::http::Status::Ok, "prefetch {user}");
        let body: serde_json::Value = resp.into_json().expect("prefetch json");
        assert_eq!(
            body["prefetch"]["dataLength"].as_u64(),
            Some(0),
            "{user} default must exclude personal photos"
        );
    }

    let resp = client
        .post("/get/prefetch?include_personal=true")
        .cookie(cookie("read-a", false))
        .header(rocket::http::ContentType::JSON)
        .body(filter.to_string())
        .dispatch();
    assert_eq!(
        resp.status(),
        rocket::http::Status::Ok,
        "prefetch read-a opt-in"
    );
    let body: serde_json::Value = resp.into_json().expect("prefetch json");
    assert_eq!(
        body["prefetch"]["dataLength"].as_u64(),
        Some(1),
        "read-a opt-in must include own photo"
    );

    let resp = client
        .post("/get/prefetch?include_personal=true")
        .cookie(cookie("read-b", false))
        .header(rocket::http::ContentType::JSON)
        .body(filter.to_string())
        .dispatch();
    assert_eq!(
        resp.status(),
        rocket::http::Status::Ok,
        "prefetch read-b opt-in"
    );
    let body: serde_json::Value = resp.into_json().expect("prefetch json");
    assert_eq!(
        body["prefetch"]["dataLength"].as_u64(),
        Some(1),
        "read-b opt-in must include own photo"
    );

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
fn prefetch_root_albums_respect_include_personal_flag() {
    let _guard = lock();
    let client = setup_image_home();
    let _users_home = enable_users_home();
    seed("read-a", false, None);
    seed("read-b", false, None);

    let image_home = crate::tests::bootstrap::test_image_home();
    let global_album = image_home.join("globalroot");
    std::fs::create_dir_all(&global_album).expect("global album dir");

    // index both roots (cache already holds the personal-home albums created
    // by `seed`, so the walk reuses them instead of duplicating)
    crate::tasks::actor::album_index::index_album_with_root("/", false, None)
        .expect("index accepted");
    wait_for_index_completion();

    let filter = serde_json::json!({
        "And": [
            {"ExtType": "album"},
            {"Trashed": false},
            {"RootAlbum": true}
        ]
    });

    // default (no flag): only global root album
    for user in ["read-a", "read-b"] {
        let resp = client
            .post("/get/prefetch")
            .cookie(cookie(user, false))
            .header(rocket::http::ContentType::JSON)
            .body(filter.to_string())
            .dispatch();
        assert_eq!(
            resp.status(),
            rocket::http::Status::Ok,
            "prefetch {user} default"
        );
        let body: serde_json::Value = resp.into_json().expect("prefetch json");
        assert_eq!(
            body["prefetch"]["dataLength"].as_u64(),
            Some(1),
            "{user} default must return only global root album"
        );
    }

    // opt-in: global + own personal root (never the other user's)
    for user in ["read-a", "read-b"] {
        let resp = client
            .post("/get/prefetch?include_personal=true")
            .cookie(cookie(user, false))
            .header(rocket::http::ContentType::JSON)
            .body(filter.to_string())
            .dispatch();
        assert_eq!(
            resp.status(),
            rocket::http::Status::Ok,
            "prefetch {user} opt-in"
        );
        let body: serde_json::Value = resp.into_json().expect("prefetch json");
        assert_eq!(
            body["prefetch"]["dataLength"].as_u64(),
            Some(1),
            "{user} opt-in must return only own personal root album"
        );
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

// ── B3: get_metadata personal-area read isolation ────────────────────

/// Shared setup: two users, one personal photo each (alice's tagged with a
/// unique tag), indexed. Returns alice/bob snapshot tokens + timestamps and
/// alice's personal asset id.
fn setup_personal_metadata() -> (
    rocket::local::blocking::Client,
    i64,
    String,
    String,
    i64,
    String,
) {
    let client = setup_image_home();
    let users_home = enable_users_home();
    seed("alice", false, None);
    seed("bob", false, None);

    let alice_dir = users_home.join("alice");
    let bob_dir = users_home.join("bob");
    std::fs::create_dir_all(&alice_dir).expect("a dir");
    std::fs::create_dir_all(&bob_dir).expect("b dir");
    let alice_photo = alice_dir.join("photo.jpg");
    let bob_photo = bob_dir.join("photo.jpg");
    snapfab::generate_batch(&[snapfab::PhotoSpec {
        output: Some(alice_photo.to_string_lossy().into()),
        format: Some("jpeg".into()),
        width: Some(8),
        height: Some(8),
        tags: Some(vec!["alice-secret-tag".to_string()]),
        exif_date: None,
        minimal: false,
    }])
    .expect("gen a");
    snapfab::generate_batch(&[snapfab::PhotoSpec {
        output: Some(bob_photo.to_string_lossy().into()),
        format: Some("jpeg".into()),
        width: Some(8),
        height: Some(8),
        tags: None,
        exif_date: None,
        minimal: false,
    }])
    .expect("gen b");

    crate::process::dir_album::reset_dir_album_cache();
    crate::tasks::actor::album_index::index_album_with_root("/", false, None)
        .expect("index accepted");
    wait_for_index_completion();

    let filter = json!({
        "And": [
            {"Not": {"ExtType": "album"}},
            {"Trashed": false}
        ]
    });

    // alice prefetch with personal opt-in to discover her asset id
    let resp = client
        .post("/get/prefetch?include_personal=true")
        .cookie(cookie("alice", false))
        .header(ContentType::JSON)
        .body(filter.to_string())
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "alice prefetch");
    let body: Value = resp.into_json().expect("alice prefetch json");
    let ts_alice = body["prefetch"]["timestamp"].as_i64().expect("ts");
    let token_alice = body["token"].as_str().expect("token").to_string();

    let resp = client
        .get(format!("/get/get-data?timestamp={ts_alice}&start=0&end=10"))
        .cookie(cookie("alice", false))
        .header(rocket::http::Header::new(
            "Authorization",
            format!("Bearer {token_alice}"),
        ))
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "alice get-data");
    let data: Value = resp.into_json().expect("alice get-data json");
    let arr = data.as_array().expect("data array");
    assert_eq!(
        arr.len(),
        1,
        "expected one personal photo row for alice, got {}",
        arr.len()
    );
    let asset_alice = arr[0]["assetId"].as_str().expect("assetId").to_string();

    // bob prefetch (default, no personal) for a snapshot bearer + timestamp
    let resp = client
        .post("/get/prefetch")
        .cookie(cookie("bob", false))
        .header(ContentType::JSON)
        .body(filter.to_string())
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "bob prefetch");
    let body: Value = resp.into_json().expect("bob prefetch json");
    let ts_bob = body["prefetch"]["timestamp"].as_i64().expect("ts");
    let token_bob = body["token"].as_str().expect("token").to_string();

    (
        client,
        ts_alice,
        token_alice,
        asset_alice,
        ts_bob,
        token_bob,
    )
}

#[test]
fn b3_bob_snapshot_cannot_read_alice_personal_metadata() {
    let _guard = lock();
    let (client, _ts_alice, _token_alice, asset_alice, ts_bob, token_bob) =
        setup_personal_metadata();

    let resp = client
        .get(format!("/get/metadata/{asset_alice}?timestamp={ts_bob}"))
        .cookie(cookie("bob", false))
        .header(rocket::http::Header::new(
            "Authorization",
            format!("Bearer {token_bob}"),
        ))
        .dispatch();
    assert_eq!(
        resp.status(),
        Status::NotFound,
        "bob must not read alice metadata"
    );

    let body = resp.into_string().unwrap_or_default();
    assert!(
        !body.contains("alice-secret-tag"),
        "alice's tag leaked to bob: {body}"
    );
    assert!(
        !body.contains("/users/alice"),
        "alice's path leaked to bob: {body}"
    );
}

#[test]
fn prefetch_my_albums_personal_only_excludes_global_root() {
    let _guard = lock();
    let client = setup_image_home();
    let _users_home = enable_users_home();
    seed("read-a", false, None);
    seed("read-b", false, None);

    let image_home = crate::tests::bootstrap::test_image_home();
    let global_album = image_home.join("globalroot");
    std::fs::create_dir_all(&global_album).expect("global album dir");

    crate::tasks::actor::album_index::index_album_with_root("/", false, None)
        .expect("index accepted");
    wait_for_index_completion();

    let filter = serde_json::json!({
        "And": [
            {"ExtType": "album"},
            {"Trashed": false},
            {"RootAlbum": true}
        ]
    });

    let resp = client
        .post("/get/prefetch?include_personal=true")
        .cookie(cookie("read-a", false))
        .header(rocket::http::ContentType::JSON)
        .body(filter.to_string())
        .dispatch();
    assert_eq!(resp.status(), rocket::http::Status::Ok, "prefetch read-a");
    let body: serde_json::Value = resp.into_json().expect("prefetch json");
    assert_eq!(
        body["prefetch"]["dataLength"].as_u64(),
        Some(1),
        "MyAlbums-equivalent prefetch must return only own personal root, got {:?}",
        body["prefetch"]["dataLength"]
    );

    // Prove the single returned row is the own personal root, not the global one.
    let ts = body["prefetch"]["timestamp"].as_i64().expect("ts");
    let token = body["token"].as_str().expect("token").to_string();
    let data_resp = client
        .get(format!("/get/get-data?timestamp={ts}&start=0&end=10"))
        .cookie(cookie("read-a", false))
        .header(rocket::http::Header::new(
            "Authorization",
            format!("Bearer {token}"),
        ))
        .dispatch();
    assert_eq!(data_resp.status(), rocket::http::Status::Ok, "get-data");
    let data: serde_json::Value = data_resp.into_json().expect("get-data json");
    let arr = data.as_array().expect("data array");
    assert_eq!(arr.len(), 1, "expected one row");
    let ad = &arr[0]["abstractData"];
    let dir = ad["metadata"]["dirPath"].as_str().unwrap_or("");
    assert!(
        !dir.contains("globalroot"),
        "global root leaked into MyAlbums view: {dir}"
    );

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
fn b3_alice_reads_own_personal_metadata_ok() {
    let _guard = lock();
    let (client, ts_alice, token_alice, asset_alice, _ts_bob, _token_bob) =
        setup_personal_metadata();

    let resp = client
        .get(format!("/get/metadata/{asset_alice}?timestamp={ts_alice}"))
        .cookie(cookie("alice", false))
        .header(rocket::http::Header::new(
            "Authorization",
            format!("Bearer {token_alice}"),
        ))
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "alice must read own metadata");

    let body: Value = resp.into_json().expect("metadata json");
    assert_eq!(body["type"], "image");
    let tags = body["tags"].as_array().cloned().unwrap_or_default();
    let tag_strs: Vec<&str> = tags.iter().filter_map(|t| t.as_str()).collect();
    assert!(
        tag_strs.contains(&"alice-secret-tag"),
        "own tag missing: {tag_strs:?}"
    );
}

#[test]
fn my_albums_excludes_global_uploads() {
    let _guard = lock();
    let client = setup_image_home();
    let _users_home = enable_users_home();
    seed("read-a", false, None);

    let image_home = crate::tests::bootstrap::test_image_home();
    std::fs::create_dir_all(image_home.join("uploads")).expect("uploads dir");

    crate::tasks::actor::album_index::index_album_with_root("/", false, None)
        .expect("index accepted");
    wait_for_index_completion();

    let filter = serde_json::json!({
        "And": [
            {"ExtType": "album"},
            {"Trashed": false},
            {"RootAlbum": true}
        ]
    });

    let resp = client
        .post("/get/prefetch?include_personal=true")
        .cookie(cookie("read-a", false))
        .header(ContentType::JSON)
        .body(filter.to_string())
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "prefetch");
    let body: Value = resp.into_json().expect("prefetch json");
    let ts = body["prefetch"]["timestamp"].as_i64().expect("ts");
    let token = body["token"].as_str().expect("token").to_string();
    let n = body["prefetch"]["dataLength"].as_u64().expect("n");

    let data_resp = client
        .get(format!("/get/get-data?timestamp={ts}&start=0&end={n}"))
        .cookie(cookie("read-a", false))
        .header(rocket::http::Header::new(
            "Authorization",
            format!("Bearer {token}"),
        ))
        .dispatch();
    assert_eq!(data_resp.status(), Status::Ok, "get-data");
    let rows: Value = data_resp.into_json().expect("data json");

    if let Some(arr) = rows.as_array() {
        for row in arr {
            let title = row["abstractData"]["title"].as_str().unwrap_or("");
            let dir_path = row["abstractData"]["dirPath"].as_str().unwrap_or("");
            assert_ne!(title, "Uploads", "global uploads leaked: {row}");
            assert!(
                !dir_path.ends_with("/uploads") && dir_path != "uploads",
                "uploads path leaked: {dir_path}"
            );
        }
    }

    assert!(
        n <= 1,
        "/my-albums returned {n} rows, expected only own personal root"
    );

    {
        let mut c = crate::model::config::APP_CONFIG
            .get()
            .expect("cfg")
            .write()
            .expect("lock");
        c.users_home = None;
    }
}

fn write_photo(path: &std::path::Path) {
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

#[test]
fn get_albums_keeps_user_shared_foreign_with_marker_and_omits_unshared() {
    let _guard = lock();
    let client = setup_image_home();
    let users_home = enable_users_home();
    for user in ["alice", "bob", "carol"] {
        seed(user, false, None);
    }
    let alice_album = personal_album_id(&users_home, "alice");
    let bob_album = personal_album_id(&users_home, "bob");
    let carol_album = personal_album_id(&users_home, "carol");

    assert!(
        create_user_share(&user_share(
            "alice",
            "bob",
            UserShareSubject::Album(alice_album.clone())
        ))
        .expect("album user share")
    );

    let albums: Value = client
        .get("/get/get-albums")
        .cookie(cookie("bob", false))
        .dispatch()
        .into_json()
        .expect("get-albums json");
    let rows = albums.as_array().expect("album array");
    let user_shared = rows
        .iter()
        .find(|a| a["albumId"].as_str() == Some(&alice_album))
        .expect("user-shared album must be listed for the recipient");
    assert_eq!(user_shared["root"], "personal");
    assert_eq!(user_shared["owner"], "alice");
    assert_eq!(
        user_shared["grantedBy"], "alice",
        "user-shared foreign row must carry its sharer marker"
    );
    assert!(
        !rows
            .iter()
            .any(|a| a["albumId"].as_str() == Some(&carol_album)),
        "unshared foreign album must stay hidden"
    );
    let own = rows
        .iter()
        .find(|a| a["albumId"].as_str() == Some(&bob_album))
        .expect("own album");
    assert!(
        own["grantedBy"].is_null(),
        "own album has no sharer marker: {own}"
    );

    revoke_user_share(
        "alice",
        "bob",
        &UserShareSubject::Album(alice_album.clone()),
    )
    .expect("revoke album user share");
    let albums: Value = client
        .get("/get/get-albums")
        .cookie(cookie("bob", false))
        .dispatch()
        .into_json()
        .expect("get-albums json after revoke");
    assert!(
        !albums
            .as_array()
            .expect("album array")
            .iter()
            .any(|a| a["albumId"].as_str() == Some(&alice_album)),
        "revoked album must disappear immediately"
    );
}

#[test]
fn prefetch_my_albums_includes_user_shared_root_but_timeline_excludes_it() {
    let _guard = lock();
    let client = setup_image_home();
    let users_home = enable_users_home();
    for user in ["alice", "bob", "carol"] {
        seed(user, false, None);
    }
    write_photo(&users_home.join("alice").join("photo.jpg"));
    write_photo(&users_home.join("bob").join("photo.jpg"));

    crate::process::dir_album::reset_dir_album_cache();
    crate::tasks::actor::album_index::index_album_with_root("/", false, None)
        .expect("index accepted");
    wait_for_index_completion();
    assert!(
        create_user_share(&user_share("alice", "bob", UserShareSubject::Root))
            .expect("root user share")
    );

    let root_filter = json!({
        "And": [
            {"ExtType": "album"},
            {"Trashed": false},
            {"RootAlbum": true}
        ]
    });
    let prefetch = |filter: &Value| -> Value {
        let resp = client
            .post("/get/prefetch?include_personal=true")
            .cookie(cookie("bob", false))
            .header(ContentType::JSON)
            .body(filter.to_string())
            .dispatch();
        assert_eq!(resp.status(), Status::Ok, "prefetch");
        resp.into_json().expect("prefetch json")
    };

    let fetch_dirs = |filter: &Value| -> (usize, Vec<String>) {
        let body = prefetch(filter);
        let n = usize::try_from(body["prefetch"]["dataLength"].as_u64().expect("length"))
            .expect("length fits");
        let ts = body["prefetch"]["timestamp"].as_i64().expect("timestamp");
        let token = body["token"].as_str().expect("token");
        let data: Value = client
            .get(format!("/get/get-data?timestamp={ts}&start=0&end={n}"))
            .cookie(cookie("bob", false))
            .header(rocket::http::Header::new(
                "Authorization",
                format!("Bearer {token}"),
            ))
            .dispatch()
            .into_json()
            .expect("data json");
        let dirs = data
            .as_array()
            .expect("data array")
            .iter()
            .filter_map(|row| row["abstractData"]["dirPath"].as_str().map(str::to_string))
            .collect();
        (n, dirs)
    };
    let is_alice = |dir: &str| dir.ends_with("/alice") || dir == "alice";

    let (_, dirs) = fetch_dirs(&root_filter);
    assert!(
        dirs.iter().any(|dir| is_alice(dir)),
        "user-shared personal root missing from MyAlbums: {dirs:?}"
    );

    let timeline_filter = json!({
        "And": [
            {"Not": {"ExtType": "album"}},
            {"Trashed": false}
        ]
    });
    let (n, dirs) = fetch_dirs(&timeline_filter);
    assert_eq!(
        n, 1,
        "timeline must not merge the recipient's user-shared photo"
    );
    assert!(
        !dirs.iter().any(|dir| is_alice(dir)),
        "user-shared photo leaked into timeline: {dirs:?}"
    );

    revoke_user_share("alice", "bob", &UserShareSubject::Root).expect("revoke root user share");
    let (_, dirs) = fetch_dirs(&root_filter);
    assert!(
        !dirs.iter().any(|dir| is_alice(dir)),
        "revoked root still in MyAlbums: {dirs:?}"
    );
    let (n, _) = fetch_dirs(&timeline_filter);
    assert_eq!(n, 1, "timeline still shows only the caller's own photo");
}

#[test]
fn bare_root_personal_never_yields_the_sharer_tree() {
    let _guard = lock();
    let _client = setup_image_home();
    let _users_home = enable_users_home();
    for user in ["alice", "bob"] {
        seed(user, false, None);
    }
    assert!(
        create_user_share(&user_share("alice", "bob", UserShareSubject::Root))
            .expect("root user share")
    );

    let resolve = |id: &str| crate::process::dir_album::resolve_album_dir_str(id, "bob");
    assert_eq!(
        resolve("root:personal"),
        crate::storage::files::users_dir_for("bob").ok()
    );
    assert_ne!(
        resolve("root:personal"),
        crate::storage::files::users_dir_for("alice").ok()
    );
    assert_eq!(
        resolve("root:personal:alice"),
        crate::storage::files::users_dir_for("alice").ok()
    );
}

#[test]
fn parent_album_filter_shows_only_the_user_shared_subtree_to_recipient() {
    let _guard = lock();
    let client = setup_image_home();
    let users_home = enable_users_home();
    for user in ["alice", "bob"] {
        seed(user, false, None);
    }
    let user_shared_dir = users_home.join("alice").join("holiday");
    let sibling_dir = users_home.join("alice").join("private");
    std::fs::create_dir_all(&user_shared_dir).expect("user-shared dir");
    std::fs::create_dir_all(&sibling_dir).expect("sibling dir");
    crate::process::dir_album::get_or_create_dir_album(user_shared_dir.clone())
        .expect("user-shared album");
    crate::process::dir_album::get_or_create_dir_album(sibling_dir.clone()).expect("sibling album");
    crate::tasks::actor::album_index::index_album_with_root("/", false, None)
        .expect("index accepted");
    wait_for_index_completion();

    // Resolve ids after indexing so the user share subject matches the live cache.
    let user_shared_id = crate::process::dir_album::get_album_id_for_dir(&user_shared_dir)
        .expect("user-shared album id")
        .to_string();
    let private_id = crate::process::dir_album::get_album_id_for_dir(&sibling_dir)
        .expect("sibling album id")
        .to_string();
    assert!(
        create_user_share(&user_share(
            "alice",
            "bob",
            UserShareSubject::Album(user_shared_id.clone())
        ))
        .expect("album user share")
    );

    let filter = json!({"ParentAlbum": "root:personal:alice"});
    let prefetch = || -> Value {
        let resp = client
            .post("/get/prefetch?include_personal=true")
            .cookie(cookie("bob", false))
            .header(ContentType::JSON)
            .body(filter.to_string())
            .dispatch();
        assert_eq!(resp.status(), Status::Ok, "prefetch");
        resp.into_json().expect("prefetch json")
    };

    let body = prefetch();
    let n = body["prefetch"]["dataLength"].as_u64().expect("length");
    assert!(n >= 1, "user-shared album must be reachable: {body}");
    let ts = body["prefetch"]["timestamp"].as_i64().expect("timestamp");
    let token = body["token"].as_str().expect("token");
    let data: Value = client
        .get(format!("/get/get-data?timestamp={ts}&start=0&end={n}"))
        .cookie(cookie("bob", false))
        .header(rocket::http::Header::new(
            "Authorization",
            format!("Bearer {token}"),
        ))
        .dispatch()
        .into_json()
        .expect("data json");
    let ids: Vec<&str> = data
        .as_array()
        .expect("data array")
        .iter()
        .filter_map(|row| row["assetId"].as_str())
        .collect();
    assert!(
        ids.contains(&user_shared_id.as_str()),
        "user-shared album missing: {ids:?}"
    );
    assert!(
        !ids.contains(&private_id.as_str()),
        "unshared sibling leaked: {ids:?}"
    );
}

fn shared_holiday_setup(
    held: &std::sync::MutexGuard<'static, ()>,
) -> (rocket::local::blocking::Client, String, String) {
    // joe grants jane `$USERS_HOME/joe/archive/holiday` (album scope) and
    // returns the client plus the (holiday, joe-root) album ids. The caller
    // keeps the serial-test lock alive; the guard parameter proves it.
    let _ = held;
    let client = setup_image_home();
    let users_home = enable_users_home();
    for user in ["joe", "jane"] {
        seed(user, false, None);
    }
    write_photo(&users_home.join("joe/archive/holiday/beach.jpg"));
    write_photo(&users_home.join("jane/mine.jpg"));

    crate::process::dir_album::reset_dir_album_cache();
    crate::tasks::actor::album_index::index_album_with_root("/", false, None)
        .expect("index accepted");
    wait_for_index_completion();
    let holiday =
        crate::process::dir_album::get_or_create_dir_album(users_home.join("joe/archive/holiday"))
            .expect("holiday dir album")
            .to_string();
    let joe_root = crate::process::dir_album::get_or_create_dir_album(users_home.join("joe"))
        .expect("joe root dir album")
        .to_string();
    assert!(
        create_user_share(&user_share(
            "joe",
            "jane",
            UserShareSubject::Album(holiday.clone())
        ))
        .expect("album user share")
    );
    // lock must be held for the whole test; the caller keeps the guard.
    (client, holiday, joe_root)
}

#[test]
fn album_scoped_user_share_lists_relative_path_with_sharer_marker() {
    let guard = lock();
    let (client, holiday, _) = shared_holiday_setup(&guard);
    // get-albums: the granted row carries the sharer marker and the
    // owner-prefixed relative path — never a host absolute path.
    let albums: Value = client
        .get("/get/get-albums")
        .cookie(cookie("jane", false))
        .dispatch()
        .into_json()
        .expect("get-albums json");
    let row = albums
        .as_array()
        .expect("album array")
        .iter()
        .find(|a| a["albumId"].as_str() == Some(holiday.as_str()))
        .expect("user-shared sub-album must be listed for the recipient");
    assert_eq!(row["grantedBy"], "joe");
    assert_eq!(row["owner"], "joe");
    assert_eq!(row["dirPath"], "joe/archive/holiday");
    assert!(
        !row["dirPath"].as_str().unwrap_or_default().starts_with('/'),
        "no host absolute path on the wire: {row:?}"
    );
}

#[test]
fn album_scoped_user_share_stays_out_of_my_albums_and_timeline() {
    // Discovery happens through the shared-with-me section, not prefetch:
    // the non-root granted album (and the uncovered grantor root) are no
    // My Albums rows, and granted media never merges into the timeline.
    let guard = lock();
    let (client, holiday, joe_root) = shared_holiday_setup(&guard);
    let fetch_ids = |filter: &Value| {
        let body: Value = client
            .post("/get/prefetch?include_personal=true")
            .cookie(cookie("jane", false))
            .header(ContentType::JSON)
            .body(filter.to_string())
            .dispatch()
            .into_json()
            .expect("prefetch json");
        let n = usize::try_from(body["prefetch"]["dataLength"].as_u64().expect("length"))
            .expect("length fits");
        let ts = body["prefetch"]["timestamp"].as_i64().expect("timestamp");
        let token = body["token"].as_str().expect("token");
        let data: Value = client
            .get(format!("/get/get-data?timestamp={ts}&start=0&end={n}"))
            .cookie(cookie("jane", false))
            .header(rocket::http::Header::new(
                "Authorization",
                format!("Bearer {token}"),
            ))
            .dispatch()
            .into_json()
            .expect("data json");
        data.as_array()
            .expect("data array")
            .iter()
            .filter_map(|row| row["assetId"].as_str().map(str::to_string))
            .collect::<Vec<_>>()
    };
    let root_filter = json!({
        "And": [
            {"ExtType": "album"},
            {"Trashed": false},
            {"RootAlbum": true}
        ]
    });
    let ids = fetch_ids(&root_filter);
    assert!(
        !ids.iter().any(|id| id == &holiday || id == &joe_root),
        "album-scoped user share must not surface in the My Albums root view: {ids:?}"
    );

    let timeline_filter = json!({
        "And": [
            {"Not": {"ExtType": "album"}},
            {"Trashed": false}
        ]
    });
    let ids = fetch_ids(&timeline_filter);
    assert_eq!(
        ids.len(),
        1,
        "timeline shows only jane's own photo: {ids:?}"
    );
}
