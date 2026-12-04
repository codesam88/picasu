#![cfg(test)]

//! Lifecycle of identity-bound grants across album/user operations: a real
//! delete or an out-of-scope move drops the subject's grant rows (bumping
//! each affected grantee), while trash/restore, user disable and Scan Now
//! change nothing. Residue left by a crash mid-operation must fail closed on
//! the read gate.

use rocket::http::{ContentType, Header, Status};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

use crate::model::personal_grant::{GrantPermission, GrantSubject, PersonalGrant};
use crate::storage::files::{PathClassification, classify_path, visible_to};
use crate::storage::grants::{
    can_read_personal_path, can_read_personal_path_with_grants, create_grant, get_grants_revision,
    list_grants_by_grantor, list_grants_for_grantee,
};
use crate::tests::bootstrap::{cookie, lock, seed, setup_image_home, test_image_home};
use crate::tests::share_ownership::{enable_users_home, personal_album_id};

fn grant(grantor: &str, grantee: &str, subject: GrantSubject) -> PersonalGrant {
    PersonalGrant {
        grantor: grantor.to_string(),
        grantee: grantee.to_string(),
        subject,
        permission: GrantPermission::Read,
    }
}

/// Fresh global + personal roots, three non-admin users and one admin.
/// Returns the client and the resolved `users_home`.
fn setup_users() -> (rocket::local::blocking::Client, PathBuf) {
    let client = setup_image_home();
    let users_home = enable_users_home();
    for user in ["alice", "bob", "carol"] {
        seed(user, false, None);
    }
    seed("adm", true, None);
    (client, users_home)
}

/// Create a directory and register it as a dir-album, returning its id.
fn create_dir_album(dir: &Path) -> String {
    std::fs::create_dir_all(dir).expect("album dir");
    crate::process::dir_album::get_or_create_dir_album(dir.to_path_buf())
        .expect("dir album")
        .to_string()
}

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

/// Prefetch a snapshot containing `asset_id` as the given `user` and return
/// the snapshot timestamp plus the row's snapshot index. Edit endpoints
/// address assets by snapshot position, not by id.
fn snapshot_index(
    client: &rocket::local::blocking::Client,
    user: &str,
    filter: &Value,
    asset_id: &str,
) -> (i64, usize) {
    let prefetch: Value = client
        .post("/get/prefetch?include_personal=true")
        .cookie(cookie(user, false))
        .header(ContentType::JSON)
        .body(filter.to_string())
        .dispatch()
        .into_json()
        .expect("prefetch json");
    let ts = prefetch["prefetch"]["timestamp"]
        .as_i64()
        .expect("timestamp");
    let token = prefetch["token"].as_str().expect("token");
    let rows: Vec<Value> = client
        .get(format!("/get/get-data?timestamp={ts}&start=0&end=50"))
        .cookie(cookie(user, false))
        .header(Header::new("Authorization", format!("Bearer {token}")))
        .dispatch()
        .into_json()
        .expect("rows json");
    let idx = rows
        .iter()
        .position(|row| row["assetId"].as_str() == Some(asset_id))
        .expect("asset row present in snapshot");
    (ts, idx)
}

fn set_trashed(
    client: &rocket::local::blocking::Client,
    user: &str,
    ts: i64,
    idx: usize,
    trashed: bool,
) -> Status {
    client
        .put("/put/edit_flags")
        .cookie(cookie(user, false))
        .header(ContentType::JSON)
        .body(json!({ "indexArray": [idx], "timestamp": ts, "isTrashed": trashed }).to_string())
        .dispatch()
        .status()
}

fn album_ids_in_listing(client: &rocket::local::blocking::Client, user: &str) -> Vec<String> {
    let albums: Value = client
        .get("/get/get-albums")
        .cookie(cookie(user, false))
        .dispatch()
        .into_json()
        .expect("get-albums json");
    albums
        .as_array()
        .expect("album array")
        .iter()
        .filter_map(|a| a["albumId"].as_str().map(str::to_string))
        .collect()
}

/// A permanent delete of a granted album removes every grant row on that
/// subject and bumps each affected grantee exactly once.
#[test]
fn permanent_delete_of_granted_album_prunes_subject_grants_and_bumps() {
    let _guard = lock();
    let (client, users_home) = setup_users();
    let album_id = create_dir_album(&users_home.join("alice").join("vacation"));

    assert!(
        create_grant(&grant(
            "alice",
            "bob",
            GrantSubject::Album(album_id.clone())
        ))
        .expect("grant to bob")
    );
    assert!(
        create_grant(&grant(
            "alice",
            "carol",
            GrantSubject::Album(album_id.clone())
        ))
        .expect("grant to carol")
    );
    let bob_rev = get_grants_revision("bob").expect("bob revision");
    let carol_rev = get_grants_revision("carol").expect("carol revision");

    let resp = client
        .delete("/delete/delete-data")
        .cookie(cookie("alice", false))
        .header(ContentType::JSON)
        .body(json!({ "assetIds": [album_id], "timestamp": 0 }).to_string())
        .dispatch();
    assert_eq!(
        resp.status(),
        Status::Ok,
        "permanent delete of a personal album"
    );

    assert!(
        list_grants_for_grantee("bob")
            .expect("bob grants")
            .is_empty(),
        "bob's grant on the deleted album must be pruned"
    );
    assert!(
        list_grants_for_grantee("carol")
            .expect("carol grants")
            .is_empty(),
        "carol's grant on the deleted album must be pruned"
    );
    assert_eq!(
        get_grants_revision("bob").expect("bob revision"),
        bob_rev + 1,
        "each affected grantee is bumped exactly once by the prune write"
    );
    assert_eq!(
        get_grants_revision("carol").expect("carol revision"),
        carol_rev + 1
    );
}

/// Deleting the grantor's whole personal tree prunes root grants too: the
/// root scope no longer exists, so the rows must go with it instead of
/// lingering until a recreated directory silently revives them.
#[test]
fn permanent_delete_of_personal_root_prunes_root_grants() {
    let _guard = lock();
    let (client, users_home) = setup_users();
    let root_album = personal_album_id(&users_home, "alice");
    assert!(
        matches!(
            classify_path(&users_home.join("alice")),
            PathClassification::Personal { owner } if owner == "alice"
        ),
        "fixture must resolve alice's personal root"
    );

    assert!(create_grant(&grant("alice", "bob", GrantSubject::Root)).expect("root grant"));
    // A sub-album grant on the same tree prunes with its own subject.
    let sub_album = create_dir_album(&users_home.join("alice").join("vacation"));
    assert!(
        create_grant(&grant(
            "alice",
            "bob",
            GrantSubject::Album(sub_album.clone())
        ))
        .expect("sub-album grant")
    );
    let bob_rev = get_grants_revision("bob").expect("bob revision");

    let resp = client
        .delete("/delete/delete-data")
        .cookie(cookie("alice", false))
        .header(ContentType::JSON)
        .body(json!({ "assetIds": [root_album], "timestamp": 0 }).to_string())
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "owner deletes own personal root");

    assert!(
        list_grants_for_grantee("bob")
            .expect("bob grants")
            .is_empty(),
        "deleting the personal tree prunes root and sub-album grants alike"
    );
    assert!(
        get_grants_revision("bob").expect("bob revision") > bob_rev,
        "affected grantee is bumped by the prune"
    );
    assert!(
        !album_ids_in_listing(&client, "bob").contains(&sub_album),
        "grantee no longer lists the deleted tree"
    );
}

/// Moving a granted album out of the grantor's personal space (to public)
/// prunes the grant and bumps the grantee; moving it within the grantor's
/// personal space keeps the grant and does not bump.
#[test]
fn out_of_scope_move_prunes_grants_but_intra_personal_move_keeps_them() {
    let _guard = lock();
    let (client, users_home) = setup_users();

    let vacation = create_dir_album(&users_home.join("alice").join("vacation"));
    let trip = create_dir_album(&users_home.join("alice").join("trip"));
    let archive = create_dir_album(&users_home.join("alice").join("archive"));
    let public_dest = create_dir_album(&test_image_home().join("pubdest"));

    assert!(
        create_grant(&grant(
            "alice",
            "bob",
            GrantSubject::Album(vacation.clone())
        ))
        .expect("grant vacation")
    );
    assert!(
        create_grant(&grant("alice", "bob", GrantSubject::Album(trip.clone())))
            .expect("grant trip")
    );
    let rev = get_grants_revision("bob").expect("bob revision");

    let resp = client
        .put("/put/assign_album")
        .cookie(cookie("alice", false))
        .header(ContentType::JSON)
        .body(
            json!({
                "assetId": trip,
                "albumId": archive,
                "onConflict": "rename"
            })
            .to_string(),
        )
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "intra-personal move");
    let grants = list_grants_for_grantee("bob").expect("bob grants");
    assert!(
        grants
            .iter()
            .any(|g| g.subject == GrantSubject::Album(trip.clone())),
        "grant must survive a move within the grantor's personal space: {grants:?}"
    );
    assert_eq!(
        get_grants_revision("bob").expect("bob revision"),
        rev,
        "intra-personal move must not bump the grantee"
    );

    let resp = client
        .put("/put/assign_album")
        .cookie(cookie("alice", false))
        .header(ContentType::JSON)
        .body(
            json!({
                "assetId": vacation,
                "albumId": public_dest,
                "onConflict": "rename"
            })
            .to_string(),
        )
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "out-of-scope move");
    let grants = list_grants_for_grantee("bob").expect("bob grants");
    assert_eq!(
        grants,
        vec![grant("alice", "bob", GrantSubject::Album(trip))],
        "the out-of-scope subject's grant must be pruned"
    );
    assert_eq!(
        get_grants_revision("bob").expect("bob revision"),
        rev + 1,
        "the prune must bump the grantee once"
    );
}

/// Trash is a flag: the grant rows and the grantee revision are untouched
/// across trash and restore, and the grant still resolves afterwards.
#[test]
fn trash_then_restore_keeps_the_grant() {
    let _guard = lock();
    let (client, users_home) = setup_users();
    let vault_dir = users_home.join("alice").join("vault");
    create_dir_album(&vault_dir);
    crate::tasks::actor::album_index::index_album_with_root("/", false, None)
        .expect("index accepted");
    wait_for_index_completion();
    // Resolve the id after indexing so the subject matches the live cache.
    let vault = crate::process::dir_album::get_album_id_for_dir(&vault_dir)
        .expect("vault album id")
        .to_string();
    assert!(
        create_grant(&grant("alice", "bob", GrantSubject::Album(vault.clone())))
            .expect("grant vault")
    );
    let rev = get_grants_revision("bob").expect("bob revision");

    let untrashed = json!({ "And": [{"ExtType": "album"}, {"Trashed": false}] });
    let (ts, idx) = snapshot_index(&client, "alice", &untrashed, &vault);
    assert_eq!(
        set_trashed(&client, "alice", ts, idx, true),
        Status::Ok,
        "trash the granted album"
    );
    assert_eq!(
        list_grants_for_grantee("bob").expect("bob grants"),
        vec![grant("alice", "bob", GrantSubject::Album(vault.clone()))],
        "trash must not prune the grant"
    );
    assert_eq!(
        get_grants_revision("bob").expect("bob revision"),
        rev,
        "trash must not bump the grantee"
    );

    // The trashed album is still addressable: no `Trashed` clause in filter.
    let any_trash = json!({ "ExtType": "album" });
    let (ts, idx) = snapshot_index(&client, "alice", &any_trash, &vault);
    assert_eq!(
        set_trashed(&client, "alice", ts, idx, false),
        Status::Ok,
        "restore the granted album"
    );
    assert_eq!(
        list_grants_for_grantee("bob").expect("bob grants"),
        vec![grant("alice", "bob", GrantSubject::Album(vault))],
        "restore must not prune the grant"
    );
    assert_eq!(
        get_grants_revision("bob").expect("bob revision"),
        rev,
        "restore must not bump the grantee"
    );
    assert!(
        can_read_personal_path("bob", "alice", &vault_dir),
        "the grant still resolves after restore"
    );
}

/// Deleting a user removes the grants on both sides of its identity:
/// rows it issued (it is the grantor) and rows it holds (it is the
/// grantee). Every surviving grantee is bumped once; unrelated rows and
/// their revisions stay untouched.
#[test]
fn user_delete_prunes_grants_on_both_sides_and_bumps_survivors() {
    let _guard = lock();
    let (client, users_home) = setup_users();
    let alice_home = personal_album_id(&users_home, "alice");

    for g in [
        grant("alice", "bob", GrantSubject::Root),
        grant("alice", "bob", GrantSubject::Album(alice_home)),
        grant("carol", "alice", GrantSubject::Root),
        grant("carol", "bob", GrantSubject::Root),
    ] {
        assert!(create_grant(&g).expect("create grant"));
    }
    // bob: 3 creates; alice: 1; carol: 0.
    let bob_rev = get_grants_revision("bob").expect("bob revision");
    let alice_rev = get_grants_revision("alice").expect("alice revision");
    let carol_rev = get_grants_revision("carol").expect("carol revision");
    assert_eq!((bob_rev, alice_rev, carol_rev), (3, 1, 0));

    let resp = client
        .delete("/delete/users/alice")
        .cookie(cookie("adm", true))
        .header(Header::new(
            "X-Picasu-Password",
            crate::tests::fixtures::test_password("adm"),
        ))
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "delete alice");

    assert!(
        list_grants_for_grantee("alice")
            .expect("alice as grantee")
            .is_empty(),
        "rows the deleted user held must be pruned"
    );
    assert!(
        list_grants_by_grantor("alice")
            .expect("alice as grantor")
            .is_empty(),
        "rows the deleted user issued must be pruned"
    );
    assert_eq!(
        list_grants_for_grantee("bob").expect("bob grants"),
        vec![grant("carol", "bob", GrantSubject::Root)],
        "unrelated rows must survive"
    );
    assert_eq!(
        get_grants_revision("bob").expect("bob revision"),
        bob_rev + 1,
        "the surviving grantee is bumped once by the prune write"
    );
    assert_eq!(
        get_grants_revision("alice").expect("alice revision"),
        alice_rev + 1
    );
    assert_eq!(
        get_grants_revision("carol").expect("carol revision"),
        carol_rev,
        "an untouched grantee must not be bumped"
    );
}

/// Disabling an account is a no-action for grants: rows, listings and
/// revisions on both sides are byte-identical before and after.
#[test]
fn disabling_a_user_leaves_grants_and_revisions_untouched() {
    let _guard = lock();
    let (client, users_home) = setup_users();
    let alice_home = personal_album_id(&users_home, "alice");

    for g in [
        grant("alice", "bob", GrantSubject::Root),
        grant("alice", "bob", GrantSubject::Album(alice_home)),
        grant("carol", "alice", GrantSubject::Root),
        grant("bob", "carol", GrantSubject::Root),
    ] {
        assert!(create_grant(&g).expect("create grant"));
    }
    let bob_before = list_grants_for_grantee("bob").expect("bob grants");
    let alice_before = list_grants_for_grantee("alice").expect("alice grants");
    let revs_before = (
        get_grants_revision("bob").expect("bob revision"),
        get_grants_revision("alice").expect("alice revision"),
        get_grants_revision("carol").expect("carol revision"),
    );

    let resp = client
        .put("/put/users/disabled")
        .cookie(cookie("adm", true))
        .header(ContentType::JSON)
        .body(json!({ "userId": "alice", "disabled": true }).to_string())
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "disable alice");

    assert_eq!(
        list_grants_for_grantee("bob").expect("bob grants"),
        bob_before,
        "disable must not prune grantor-side rows"
    );
    assert_eq!(
        list_grants_for_grantee("alice").expect("alice grants"),
        alice_before,
        "disable must not prune grantee-side rows"
    );
    assert_eq!(
        (
            get_grants_revision("bob").expect("bob revision"),
            get_grants_revision("alice").expect("alice revision"),
            get_grants_revision("carol").expect("carol revision"),
        ),
        revs_before,
        "disable must not bump any revision"
    );
}

/// Crash-residue proof for the delete path: the filesystem deletion is
/// durable but the prune never ran, so a stale row keyed on the deleted
/// album id survives — and must deny, because the id no longer resolves to
/// a grantor-personal directory.
#[test]
fn stale_grant_row_for_a_deleted_album_fails_closed() {
    let _guard = lock();
    let (_client, users_home) = setup_users();
    let vault_dir = users_home.join("alice").join("vault");
    let vault = create_dir_album(&vault_dir);
    assert!(create_grant(&grant("alice", "bob", GrantSubject::Album(vault))).expect("grant vault"));
    assert!(
        can_read_personal_path("bob", "alice", &vault_dir),
        "precondition: the live grant resolves"
    );

    // Build the residue directly: removal durable, prune not yet run.
    std::fs::remove_dir_all(&vault_dir).expect("remove album dir");
    crate::process::dir_album::evict_dir_album(&vault_dir);

    assert_eq!(
        list_grants_for_grantee("bob").expect("bob grants").len(),
        1,
        "the stale row must still exist — this is the crash window"
    );
    assert!(
        !can_read_personal_path("bob", "alice", &vault_dir),
        "a stale row for a deleted album must fail closed on resolve"
    );
    let grants = list_grants_for_grantee("bob").expect("grants");
    assert!(
        !can_read_personal_path_with_grants("bob", "alice", &vault_dir, &grants),
        "the batch form must fail closed too"
    );
    assert!(
        !visible_to("bob", &vault_dir),
        "the read gate must deny the stale path"
    );
}

/// Crash-residue proof for the move path: the filesystem rename is durable
/// but the prune never ran. The stale row survives while the album no longer
/// classifies as grantor-personal, and the grant gate must deny it — the
/// album's public visibility after the move comes from its new scope, not
/// from the grant.
#[test]
fn stale_grant_row_for_an_album_moved_out_of_scope_fails_closed() {
    let _guard = lock();
    let (_client, users_home) = setup_users();
    let vault_dir = users_home.join("alice").join("vault");
    let vault = create_dir_album(&vault_dir);
    assert!(create_grant(&grant("alice", "bob", GrantSubject::Album(vault))).expect("grant vault"));
    assert!(
        can_read_personal_path("bob", "alice", &vault_dir),
        "precondition: the live grant resolves"
    );

    // Build the residue directly: rename durable, prune not yet run.
    let dest = test_image_home().join("crash_pub");
    std::fs::create_dir_all(&dest).expect("public dest dir");
    std::fs::rename(&vault_dir, &dest).expect("rename out of scope");
    crate::process::dir_album::rewrite_dir_album_cache_prefix(&vault_dir, &dest);

    assert_eq!(
        classify_path(&dest),
        PathClassification::Public,
        "precondition: the album no longer classifies as grantor-personal"
    );
    assert_eq!(
        list_grants_for_grantee("bob").expect("bob grants").len(),
        1,
        "the stale row must still exist — this is the crash window"
    );
    assert!(
        !can_read_personal_path("bob", "alice", &dest),
        "a stale row for an out-of-scope album must fail closed"
    );
    let grants = list_grants_for_grantee("bob").expect("grants");
    assert!(
        !can_read_personal_path_with_grants("bob", "alice", &dest, &grants),
        "the batch form must fail closed too"
    );
}

/// Scan Now walks filesystem roots; it does not touch the grant table and
/// does not widen read visibility. After a scan the revisions are
/// unchanged, the grantee still resolves through its grant, and a user
/// without a grant still sees nothing of the scanned personal tree.
#[test]
fn scan_now_does_not_widen_granted_visibility() {
    let _guard = lock();
    let (client, users_home) = setup_users();
    write_photo(&users_home.join("alice").join("secret.jpg"));

    assert!(create_grant(&grant("alice", "bob", GrantSubject::Root)).expect("root grant to bob"));
    let bob_rev = get_grants_revision("bob").expect("bob revision");
    let carol_rev = get_grants_revision("carol").expect("carol revision");
    let alice_home = personal_album_id(&users_home, "alice");

    let resp = client
        .post("/post/index/album")
        .cookie(cookie("adm", true))
        .header(ContentType::JSON)
        .body(json!({ "album": "/", "root": "personal" }).to_string())
        .dispatch();
    assert_eq!(resp.status(), Status::Accepted, "Scan Now");
    wait_for_index_completion();

    assert_eq!(
        get_grants_revision("bob").expect("bob revision"),
        bob_rev,
        "a scan must not bump grantsRevision"
    );
    assert_eq!(
        get_grants_revision("carol").expect("carol revision"),
        carol_rev,
        "a scan must not bump grantsRevision"
    );
    assert_eq!(
        list_grants_for_grantee("bob").expect("bob grants").len(),
        1,
        "a scan must not create or remove grant rows"
    );

    assert!(
        can_read_personal_path("bob", "alice", &users_home.join("alice")),
        "the existing grant still resolves after the scan"
    );
    assert!(
        !visible_to("carol", &users_home.join("alice")),
        "the scan must not grant a stranger access"
    );
    assert!(
        album_ids_in_listing(&client, "bob").contains(&alice_home),
        "the grantee still lists the granted album"
    );
    assert!(
        !album_ids_in_listing(&client, "carol").contains(&alice_home),
        "the scan must not add the personal album to a stranger's listing"
    );
}
