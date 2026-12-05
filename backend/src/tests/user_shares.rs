#![cfg(test)]

//! Identity-bound personal user shares: storage round-trip, per-recipient revision,
//! subject validation, and pruning.

use crate::error::ErrorKind;
use crate::model::user_share::{UserShare, UserSharePermission, UserShareSubject};
use crate::storage::user_shares::{
    can_read_personal_path, can_read_personal_path_with_user_shares, create_user_share,
    get_user_shares_revision, list_user_shares_by_sharer, list_user_shares_for_recipient,
    prune_user_shares_for_subject, prune_user_shares_involving_user, revoke_user_share,
};
use crate::tests::bootstrap::{lock, seed, setup_image_home};
use crate::tests::share_ownership::{enable_users_home, personal_album_id};
use std::path::PathBuf;

fn user_share(sharer: &str, recipient: &str, subject: UserShareSubject) -> UserShare {
    UserShare {
        sharer: sharer.to_string(),
        recipient: recipient.to_string(),
        subject,
        permission: UserSharePermission::Read,
    }
}

/// Fresh global + personal roots and three seeded users. Every user share test
/// serializes through `lock` and resets shared state via `setup_image_home`.
fn setup_users() -> PathBuf {
    let _client = setup_image_home();
    let users_home = enable_users_home();
    for user in ["alice", "bob", "carol"] {
        seed(user, false, None);
    }
    users_home
}

#[test]
fn root_user_share_round_trip_duplicate_and_revoke() {
    let _guard = lock();
    setup_users();

    let root = user_share("alice", "bob", UserShareSubject::Root);
    assert_eq!(get_user_shares_revision("bob").expect("revision"), 0);

    assert!(create_user_share(&root).expect("create root user share"));
    assert_eq!(get_user_shares_revision("bob").expect("revision"), 1);
    assert_eq!(
        list_user_shares_for_recipient("bob").expect("list for recipient"),
        vec![root.clone()]
    );
    assert_eq!(
        list_user_shares_by_sharer("alice").expect("list by sharer"),
        vec![root.clone()]
    );

    // Duplicate create is an idempotent no-op: no second row, no bump.
    assert!(!create_user_share(&root).expect("duplicate create"));
    assert_eq!(get_user_shares_revision("bob").expect("revision"), 1);
    assert_eq!(
        list_user_shares_for_recipient("bob")
            .expect("list for recipient")
            .len(),
        1
    );

    assert!(revoke_user_share("alice", "bob", &UserShareSubject::Root).expect("revoke"));
    assert_eq!(get_user_shares_revision("bob").expect("revision"), 2);
    assert_eq!(
        list_user_shares_for_recipient("bob")
            .expect("list for recipient")
            .len(),
        0
    );
    assert_eq!(
        list_user_shares_by_sharer("alice")
            .expect("list by sharer")
            .len(),
        0
    );

    // Revoke of an absent row is also a no-op.
    assert!(!revoke_user_share("alice", "bob", &UserShareSubject::Root).expect("revoke again"));
    assert_eq!(get_user_shares_revision("bob").expect("revision"), 2);
}

#[test]
fn user_share_validation_rejects_self_unknown_and_non_read() {
    let _guard = lock();
    setup_users();

    let self_user_share = user_share("alice", "alice", UserShareSubject::Root);
    assert_eq!(
        create_user_share(&self_user_share)
            .expect_err("self-user share must fail")
            .kind,
        ErrorKind::InvalidInput
    );

    let unknown = user_share("alice", "nobody", UserShareSubject::Root);
    assert_eq!(
        create_user_share(&unknown)
            .expect_err("unknown recipient must fail")
            .kind,
        ErrorKind::NotFound
    );

    let empty_id = user_share("alice", "   ", UserShareSubject::Root);
    assert_eq!(
        create_user_share(&empty_id)
            .expect_err("blank user id must fail")
            .kind,
        ErrorKind::InvalidInput
    );

    // V1 has a single permission value; a stored write permission cannot be
    // deserialized into it.
    assert!(serde_json::from_str::<UserSharePermission>("\"write\"").is_err());
    assert_eq!(
        serde_json::from_str::<UserSharePermission>("\"read\"").expect("read permission"),
        UserSharePermission::Read
    );
    assert_eq!(get_user_shares_revision("bob").expect("revision"), 0);
}

#[test]
fn album_user_share_requires_an_own_personal_dir_album() {
    let _guard = lock();
    let users_home = setup_users();

    let alice_album = personal_album_id(&users_home, "alice");
    let bob_album = personal_album_id(&users_home, "bob");
    let image_home = crate::storage::files::get_resolved_image_home().expect("image home");
    let global_dir = image_home.join("user share-global-album");
    std::fs::create_dir_all(&global_dir).expect("global album dir");
    let global_album = crate::process::dir_album::get_or_create_dir_album(global_dir)
        .expect("global dir album")
        .to_string();

    let own = user_share("alice", "bob", UserShareSubject::Album(alice_album.clone()));
    assert!(create_user_share(&own).expect("own personal album user share"));
    assert_eq!(get_user_shares_revision("bob").expect("revision"), 1);
    assert_eq!(
        list_user_shares_for_recipient("bob").expect("list for recipient"),
        vec![own.clone()]
    );

    for (label, subject, kind) in [
        (
            "foreign personal album",
            UserShareSubject::Album(bob_album),
            ErrorKind::PermissionDenied,
        ),
        (
            "global album",
            UserShareSubject::Album(global_album),
            ErrorKind::PermissionDenied,
        ),
        (
            "missing album",
            UserShareSubject::Album("no-such-album".to_string()),
            ErrorKind::NotFound,
        ),
    ] {
        let bad = user_share("alice", "bob", subject);
        assert_eq!(
            create_user_share(&bad).expect_err(label).kind,
            kind,
            "{label} must be refused"
        );
    }
    assert_eq!(
        list_user_shares_for_recipient("bob").expect("list for recipient"),
        vec![own],
        "refused creates must not leave rows"
    );
    assert_eq!(get_user_shares_revision("bob").expect("revision"), 1);
}

#[test]
fn prune_subject_bumps_every_affected_recipient_once() {
    let _guard = lock();
    let users_home = setup_users();
    let album = personal_album_id(&users_home, "alice");

    let root = user_share("alice", "bob", UserShareSubject::Root);
    let album_bob = user_share("alice", "bob", UserShareSubject::Album(album.clone()));
    let album_carol = user_share("alice", "carol", UserShareSubject::Album(album.clone()));
    for g in [&root, &album_bob, &album_carol] {
        assert!(create_user_share(g).expect("create user share"));
    }
    assert_eq!(get_user_shares_revision("bob").expect("revision"), 2);
    assert_eq!(get_user_shares_revision("carol").expect("revision"), 1);

    assert_eq!(
        prune_user_shares_for_subject("alice", &UserShareSubject::Album(album.clone()))
            .expect("prune album user shares"),
        2
    );
    // One bump per recipient per write, even if that recipient had two rows.
    assert_eq!(get_user_shares_revision("bob").expect("revision"), 3);
    assert_eq!(get_user_shares_revision("carol").expect("revision"), 2);
    assert_eq!(
        list_user_shares_for_recipient("bob").expect("list for recipient"),
        vec![root]
    );
    assert_eq!(
        list_user_shares_for_recipient("carol")
            .expect("list for recipient")
            .len(),
        0
    );

    assert_eq!(
        prune_user_shares_for_subject("alice", &UserShareSubject::Album(album))
            .expect("prune again"),
        0
    );
    assert_eq!(get_user_shares_revision("bob").expect("revision"), 3);
}

#[test]
fn prune_involving_user_removes_both_sides_and_bumps_survivors() {
    let _guard = lock();
    let users_home = setup_users();
    let album = personal_album_id(&users_home, "alice");

    let unrelated = user_share("carol", "bob", UserShareSubject::Root);
    for g in [
        user_share("alice", "bob", UserShareSubject::Root),
        user_share("alice", "bob", UserShareSubject::Album(album)),
        user_share("carol", "alice", UserShareSubject::Root),
        unrelated.clone(),
    ] {
        assert!(create_user_share(&g).expect("create user share"));
    }

    assert_eq!(
        prune_user_shares_involving_user("alice").expect("prune user shares"),
        3
    );
    assert_eq!(get_user_shares_revision("alice").expect("revision"), 2);
    // Three creates bumped bob to 3; two removals in one write bump once → 4.
    assert_eq!(get_user_shares_revision("bob").expect("revision"), 4);
    assert_eq!(
        list_user_shares_for_recipient("bob").expect("list for recipient"),
        vec![unrelated.clone()],
        "unrelated user share must survive"
    );
    assert_eq!(
        list_user_shares_for_recipient("alice")
            .expect("list for recipient")
            .len(),
        0
    );
    assert_eq!(
        list_user_shares_by_sharer("carol").expect("list by sharer"),
        vec![unrelated]
    );

    assert_eq!(
        prune_user_shares_involving_user("alice").expect("prune again"),
        0
    );
    assert_eq!(get_user_shares_revision("alice").expect("revision"), 2);
    assert_eq!(get_user_shares_revision("bob").expect("revision"), 4);
}

#[test]
fn revision_is_per_recipient_and_defaults_to_zero() {
    let _guard = lock();
    setup_users();

    assert_eq!(get_user_shares_revision("bob").expect("revision"), 0);
    assert_eq!(get_user_shares_revision("carol").expect("revision"), 0);

    assert!(
        create_user_share(&user_share("alice", "bob", UserShareSubject::Root))
            .expect("user share to bob")
    );
    assert_eq!(get_user_shares_revision("bob").expect("revision"), 1);
    assert_eq!(get_user_shares_revision("carol").expect("revision"), 0);

    assert!(
        create_user_share(&user_share("carol", "bob", UserShareSubject::Root))
            .expect("second user share to bob")
    );
    assert_eq!(get_user_shares_revision("bob").expect("revision"), 2);
}

#[test]
fn batch_user_share_check_uses_the_supplied_user_shares_snapshot() {
    let _guard = lock();
    let users_home = setup_users();
    assert!(
        create_user_share(&user_share("alice", "bob", UserShareSubject::Root))
            .expect("root user share")
    );

    // One fetch, then many path checks against that snapshot.
    let user_shares = list_user_shares_for_recipient("bob").expect("user share snapshot");
    let alice_path = users_home.join("alice").join("photo.jpg");
    assert!(can_read_personal_path_with_user_shares(
        "bob",
        "alice",
        &alice_path,
        &user_shares
    ));
    assert!(!can_read_personal_path_with_user_shares(
        "carol",
        "alice",
        &alice_path,
        &user_shares
    ));
    assert!(!can_read_personal_path_with_user_shares(
        "bob",
        "alice",
        &users_home,
        &user_shares
    ));

    revoke_user_share("alice", "bob", &UserShareSubject::Root).expect("revoke");
    assert!(
        !can_read_personal_path("bob", "alice", &alice_path),
        "storage revoke must close the path"
    );
    assert!(
        can_read_personal_path_with_user_shares("bob", "alice", &alice_path, &user_shares),
        "the batch variant must not re-read storage per path"
    );
}
