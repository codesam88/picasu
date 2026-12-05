#![cfg(test)]

//! Lifecycle of identity-bound user shares across album/user operations: a real
//! delete or an out-of-scope move drops the subject's user share rows (bumping
//! each affected recipient), while trash/restore, user disable and Scan Now
//! change nothing. Residue left by a crash mid-operation must fail closed on
//! the read gate.

use rocket::http::{ContentType, Header, Status};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

use crate::model::user_share::{UserShare, UserSharePermission, UserShareSubject};
use crate::storage::files::{PathClassification, classify_path, visible_to};
use crate::storage::user_shares::{
    can_read_personal_path, can_read_personal_path_with_user_shares, create_user_share,
    get_user_shares_revision, list_user_shares_by_sharer, list_user_shares_for_recipient,
};
use crate::tests::bootstrap::{cookie, lock, seed, setup_image_home, test_image_home};
use crate::tests::share_ownership::{enable_users_home, personal_album_id};

fn user_share(sharer: &str, recipient: &str, subject: UserShareSubject) -> UserShare {
    UserShare {
        sharer: sharer.to_string(),
        recipient: recipient.to_string(),
        subject,
        permission: UserSharePermission::Read,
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

/// A permanent delete of a user-shared album removes every user share row on that
/// subject and bumps each affected recipient exactly once.
#[test]
fn permanent_delete_of_user_shared_album_prunes_subject_user_shares_and_bumps() {
    let _guard = lock();
    let (client, users_home) = setup_users();
    let album_id = create_dir_album(&users_home.join("alice").join("vacation"));

    assert!(
        create_user_share(&user_share(
            "alice",
            "bob",
            UserShareSubject::Album(album_id.clone())
        ))
        .expect("user share to bob")
    );
    assert!(
        create_user_share(&user_share(
            "alice",
            "carol",
            UserShareSubject::Album(album_id.clone())
        ))
        .expect("user share to carol")
    );
    let bob_rev = get_user_shares_revision("bob").expect("bob revision");
    let carol_rev = get_user_shares_revision("carol").expect("carol revision");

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
        list_user_shares_for_recipient("bob")
            .expect("bob user shares")
            .is_empty(),
        "bob's user share on the deleted album must be pruned"
    );
    assert!(
        list_user_shares_for_recipient("carol")
            .expect("carol user shares")
            .is_empty(),
        "carol's user share on the deleted album must be pruned"
    );
    assert_eq!(
        get_user_shares_revision("bob").expect("bob revision"),
        bob_rev + 1,
        "each affected recipient is bumped exactly once by the prune write"
    );
    assert_eq!(
        get_user_shares_revision("carol").expect("carol revision"),
        carol_rev + 1
    );
}

/// Deleting the sharer's whole personal tree prunes root user shares too: the
/// root scope no longer exists, so the rows must go with it instead of
/// lingering until a recreated directory silently revives them.
#[test]
fn permanent_delete_of_personal_root_prunes_root_user_shares() {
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

    assert!(
        create_user_share(&user_share("alice", "bob", UserShareSubject::Root))
            .expect("root user share")
    );
    // A sub-album user share on the same tree prunes with its own subject.
    let sub_album = create_dir_album(&users_home.join("alice").join("vacation"));
    assert!(
        create_user_share(&user_share(
            "alice",
            "bob",
            UserShareSubject::Album(sub_album.clone())
        ))
        .expect("sub-album user share")
    );
    let bob_rev = get_user_shares_revision("bob").expect("bob revision");

    let resp = client
        .delete("/delete/delete-data")
        .cookie(cookie("alice", false))
        .header(ContentType::JSON)
        .body(json!({ "assetIds": [root_album], "timestamp": 0 }).to_string())
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "owner deletes own personal root");

    assert!(
        list_user_shares_for_recipient("bob")
            .expect("bob user shares")
            .is_empty(),
        "deleting the personal tree prunes root and sub-album user shares alike"
    );
    assert!(
        get_user_shares_revision("bob").expect("bob revision") > bob_rev,
        "affected recipient is bumped by the prune"
    );
    assert!(
        !album_ids_in_listing(&client, "bob").contains(&sub_album),
        "recipient no longer lists the deleted tree"
    );
}

/// Moving a user-shared album out of the sharer's personal space (to public)
/// prunes the user share and bumps the recipient; moving it within the sharer's
/// personal space keeps the user share and does not bump.
#[test]
fn out_of_scope_move_prunes_user_shares_but_intra_personal_move_keeps_them() {
    let _guard = lock();
    let (client, users_home) = setup_users();

    let vacation = create_dir_album(&users_home.join("alice").join("vacation"));
    let trip = create_dir_album(&users_home.join("alice").join("trip"));
    let archive = create_dir_album(&users_home.join("alice").join("archive"));
    let public_dest = create_dir_album(&test_image_home().join("pubdest"));

    assert!(
        create_user_share(&user_share(
            "alice",
            "bob",
            UserShareSubject::Album(vacation.clone())
        ))
        .expect("user share vacation")
    );
    assert!(
        create_user_share(&user_share(
            "alice",
            "bob",
            UserShareSubject::Album(trip.clone())
        ))
        .expect("user share trip")
    );
    let rev = get_user_shares_revision("bob").expect("bob revision");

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
    let user_shares = list_user_shares_for_recipient("bob").expect("bob user shares");
    assert!(
        user_shares
            .iter()
            .any(|g| g.subject == UserShareSubject::Album(trip.clone())),
        "user share must survive a move within the sharer's personal space: {user_shares:?}"
    );
    assert_eq!(
        get_user_shares_revision("bob").expect("bob revision"),
        rev,
        "intra-personal move must not bump the recipient"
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
    let user_shares = list_user_shares_for_recipient("bob").expect("bob user shares");
    assert_eq!(
        user_shares,
        vec![user_share("alice", "bob", UserShareSubject::Album(trip))],
        "the out-of-scope subject's user share must be pruned"
    );
    assert_eq!(
        get_user_shares_revision("bob").expect("bob revision"),
        rev + 1,
        "the prune must bump the recipient once"
    );
}

/// Trash is a flag: the user share rows and the recipient revision are untouched
/// across trash and restore, and the user share still resolves afterwards.
#[test]
fn trash_then_restore_keeps_the_user_share() {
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
        create_user_share(&user_share(
            "alice",
            "bob",
            UserShareSubject::Album(vault.clone())
        ))
        .expect("user share vault")
    );
    let rev = get_user_shares_revision("bob").expect("bob revision");

    let untrashed = json!({ "And": [{"ExtType": "album"}, {"Trashed": false}] });
    let (ts, idx) = snapshot_index(&client, "alice", &untrashed, &vault);
    assert_eq!(
        set_trashed(&client, "alice", ts, idx, true),
        Status::Ok,
        "trash the user-shared album"
    );
    assert_eq!(
        list_user_shares_for_recipient("bob").expect("bob user shares"),
        vec![user_share(
            "alice",
            "bob",
            UserShareSubject::Album(vault.clone())
        )],
        "trash must not prune the user share"
    );
    assert_eq!(
        get_user_shares_revision("bob").expect("bob revision"),
        rev,
        "trash must not bump the recipient"
    );

    // The trashed album is still addressable: no `Trashed` clause in filter.
    let any_trash = json!({ "ExtType": "album" });
    let (ts, idx) = snapshot_index(&client, "alice", &any_trash, &vault);
    assert_eq!(
        set_trashed(&client, "alice", ts, idx, false),
        Status::Ok,
        "restore the user-shared album"
    );
    assert_eq!(
        list_user_shares_for_recipient("bob").expect("bob user shares"),
        vec![user_share("alice", "bob", UserShareSubject::Album(vault))],
        "restore must not prune the user share"
    );
    assert_eq!(
        get_user_shares_revision("bob").expect("bob revision"),
        rev,
        "restore must not bump the recipient"
    );
    assert!(
        can_read_personal_path("bob", "alice", &vault_dir),
        "the user share still resolves after restore"
    );
}

/// Deleting a user removes the user shares on both sides of its identity:
/// rows it issued (it is the sharer) and rows it holds (it is the
/// recipient). Every surviving recipient is bumped once; unrelated rows and
/// their revisions stay untouched.
#[test]
fn user_delete_prunes_user_shares_on_both_sides_and_bumps_survivors() {
    let _guard = lock();
    let (client, users_home) = setup_users();
    let alice_home = personal_album_id(&users_home, "alice");

    for g in [
        user_share("alice", "bob", UserShareSubject::Root),
        user_share("alice", "bob", UserShareSubject::Album(alice_home)),
        user_share("carol", "alice", UserShareSubject::Root),
        user_share("carol", "bob", UserShareSubject::Root),
    ] {
        assert!(create_user_share(&g).expect("create user share"));
    }
    // bob: 3 creates; alice: 1; carol: 0.
    let bob_rev = get_user_shares_revision("bob").expect("bob revision");
    let alice_rev = get_user_shares_revision("alice").expect("alice revision");
    let carol_rev = get_user_shares_revision("carol").expect("carol revision");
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
        list_user_shares_for_recipient("alice")
            .expect("alice as recipient")
            .is_empty(),
        "rows the deleted user held must be pruned"
    );
    assert!(
        list_user_shares_by_sharer("alice")
            .expect("alice as sharer")
            .is_empty(),
        "rows the deleted user issued must be pruned"
    );
    assert_eq!(
        list_user_shares_for_recipient("bob").expect("bob user shares"),
        vec![user_share("carol", "bob", UserShareSubject::Root)],
        "unrelated rows must survive"
    );
    assert_eq!(
        get_user_shares_revision("bob").expect("bob revision"),
        bob_rev + 1,
        "the surviving recipient is bumped once by the prune write"
    );
    assert_eq!(
        get_user_shares_revision("alice").expect("alice revision"),
        alice_rev + 1
    );
    assert_eq!(
        get_user_shares_revision("carol").expect("carol revision"),
        carol_rev,
        "an untouched recipient must not be bumped"
    );
}

/// Disabling an account is a no-action for user shares: rows, listings and
/// revisions on both sides are byte-identical before and after.
#[test]
fn disabling_a_user_leaves_user_shares_and_revisions_untouched() {
    let _guard = lock();
    let (client, users_home) = setup_users();
    let alice_home = personal_album_id(&users_home, "alice");

    for g in [
        user_share("alice", "bob", UserShareSubject::Root),
        user_share("alice", "bob", UserShareSubject::Album(alice_home)),
        user_share("carol", "alice", UserShareSubject::Root),
        user_share("bob", "carol", UserShareSubject::Root),
    ] {
        assert!(create_user_share(&g).expect("create user share"));
    }
    let bob_before = list_user_shares_for_recipient("bob").expect("bob user shares");
    let alice_before = list_user_shares_for_recipient("alice").expect("alice user shares");
    let revs_before = (
        get_user_shares_revision("bob").expect("bob revision"),
        get_user_shares_revision("alice").expect("alice revision"),
        get_user_shares_revision("carol").expect("carol revision"),
    );

    let resp = client
        .put("/put/users/disabled")
        .cookie(cookie("adm", true))
        .header(ContentType::JSON)
        .body(json!({ "userId": "alice", "disabled": true }).to_string())
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "disable alice");

    assert_eq!(
        list_user_shares_for_recipient("bob").expect("bob user shares"),
        bob_before,
        "disable must not prune sharer-side rows"
    );
    assert_eq!(
        list_user_shares_for_recipient("alice").expect("alice user shares"),
        alice_before,
        "disable must not prune recipient-side rows"
    );
    assert_eq!(
        (
            get_user_shares_revision("bob").expect("bob revision"),
            get_user_shares_revision("alice").expect("alice revision"),
            get_user_shares_revision("carol").expect("carol revision"),
        ),
        revs_before,
        "disable must not bump any revision"
    );
}

/// Crash-residue proof for the delete path: the filesystem deletion is
/// durable but the prune never ran, so a stale row keyed on the deleted
/// album id survives — and must deny, because the id no longer resolves to
/// a sharer-personal directory.
#[test]
fn stale_user_share_row_for_a_deleted_album_fails_closed() {
    let _guard = lock();
    let (_client, users_home) = setup_users();
    let vault_dir = users_home.join("alice").join("vault");
    let vault = create_dir_album(&vault_dir);
    assert!(
        create_user_share(&user_share("alice", "bob", UserShareSubject::Album(vault)))
            .expect("user share vault")
    );
    assert!(
        can_read_personal_path("bob", "alice", &vault_dir),
        "precondition: the live user share resolves"
    );

    // Build the residue directly: removal durable, prune not yet run.
    std::fs::remove_dir_all(&vault_dir).expect("remove album dir");
    crate::process::dir_album::evict_dir_album(&vault_dir);

    assert_eq!(
        list_user_shares_for_recipient("bob")
            .expect("bob user shares")
            .len(),
        1,
        "the stale row must still exist — this is the crash window"
    );
    assert!(
        !can_read_personal_path("bob", "alice", &vault_dir),
        "a stale row for a deleted album must fail closed on resolve"
    );
    let user_shares = list_user_shares_for_recipient("bob").expect("user shares");
    assert!(
        !can_read_personal_path_with_user_shares("bob", "alice", &vault_dir, &user_shares),
        "the batch form must fail closed too"
    );
    assert!(
        !visible_to("bob", &vault_dir),
        "the read gate must deny the stale path"
    );
}

/// Crash-residue proof for the move path: the filesystem rename is durable
/// but the prune never ran. The stale row survives while the album no longer
/// classifies as sharer-personal, and the user share gate must deny it — the
/// album's public visibility after the move comes from its new scope, not
/// from the user share.
#[test]
fn stale_user_share_row_for_an_album_moved_out_of_scope_fails_closed() {
    let _guard = lock();
    let (_client, users_home) = setup_users();
    let vault_dir = users_home.join("alice").join("vault");
    let vault = create_dir_album(&vault_dir);
    assert!(
        create_user_share(&user_share("alice", "bob", UserShareSubject::Album(vault)))
            .expect("user share vault")
    );
    assert!(
        can_read_personal_path("bob", "alice", &vault_dir),
        "precondition: the live user share resolves"
    );

    // Build the residue directly: rename durable, prune not yet run.
    let dest = test_image_home().join("crash_pub");
    std::fs::create_dir_all(&dest).expect("public dest dir");
    std::fs::rename(&vault_dir, &dest).expect("rename out of scope");
    crate::process::dir_album::rewrite_dir_album_cache_prefix(&vault_dir, &dest);

    assert_eq!(
        classify_path(&dest),
        PathClassification::Public,
        "precondition: the album no longer classifies as sharer-personal"
    );
    assert_eq!(
        list_user_shares_for_recipient("bob")
            .expect("bob user shares")
            .len(),
        1,
        "the stale row must still exist — this is the crash window"
    );
    assert!(
        !can_read_personal_path("bob", "alice", &dest),
        "a stale row for an out-of-scope album must fail closed"
    );
    let user_shares = list_user_shares_for_recipient("bob").expect("user shares");
    assert!(
        !can_read_personal_path_with_user_shares("bob", "alice", &dest, &user_shares),
        "the batch form must fail closed too"
    );
}

/// Scan Now walks filesystem roots; it does not touch the user share table and
/// does not widen read visibility. After a scan the revisions are
/// unchanged, the recipient still resolves through its user share, and a user
/// without a user share still sees nothing of the scanned personal tree.
#[test]
fn scan_now_does_not_widen_user_shared_visibility() {
    let _guard = lock();
    let (client, users_home) = setup_users();
    write_photo(&users_home.join("alice").join("secret.jpg"));

    assert!(
        create_user_share(&user_share("alice", "bob", UserShareSubject::Root))
            .expect("root user share to bob")
    );
    let bob_rev = get_user_shares_revision("bob").expect("bob revision");
    let carol_rev = get_user_shares_revision("carol").expect("carol revision");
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
        get_user_shares_revision("bob").expect("bob revision"),
        bob_rev,
        "a scan must not bump user-shares revision"
    );
    assert_eq!(
        get_user_shares_revision("carol").expect("carol revision"),
        carol_rev,
        "a scan must not bump user-shares revision"
    );
    assert_eq!(
        list_user_shares_for_recipient("bob")
            .expect("bob user shares")
            .len(),
        1,
        "a scan must not create or remove user share rows"
    );

    assert!(
        can_read_personal_path("bob", "alice", &users_home.join("alice")),
        "the existing user share still resolves after the scan"
    );
    assert!(
        !visible_to("carol", &users_home.join("alice")),
        "the scan must not user share a stranger access"
    );
    assert!(
        album_ids_in_listing(&client, "bob").contains(&alice_home),
        "the recipient still lists the user-shared album"
    );
    assert!(
        !album_ids_in_listing(&client, "carol").contains(&alice_home),
        "the scan must not add the personal album to a stranger's listing"
    );
}
