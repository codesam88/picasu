#![cfg(test)]

//! Identity-bound personal grants: storage round-trip, per-grantee revision,
//! subject validation, and pruning.

use crate::error::ErrorKind;
use crate::model::personal_grant::{GrantPermission, GrantSubject, PersonalGrant};
use crate::storage::grants::{
    can_read_personal_path, can_read_personal_path_with_grants, create_grant, get_grants_revision,
    list_grants_by_grantor, list_grants_for_grantee, prune_grants_for_subject,
    prune_grants_involving_user, revoke_grant,
};
use crate::tests::bootstrap::{lock, seed, setup_image_home};
use crate::tests::share_ownership::{enable_users_home, personal_album_id};
use std::path::PathBuf;

fn grant(grantor: &str, grantee: &str, subject: GrantSubject) -> PersonalGrant {
    PersonalGrant {
        grantor: grantor.to_string(),
        grantee: grantee.to_string(),
        subject,
        permission: GrantPermission::Read,
    }
}

/// Fresh global + personal roots and three seeded users. Every grant test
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
fn root_grant_round_trip_duplicate_and_revoke() {
    let _guard = lock();
    setup_users();

    let root = grant("alice", "bob", GrantSubject::Root);
    assert_eq!(get_grants_revision("bob").expect("revision"), 0);

    assert!(create_grant(&root).expect("create root grant"));
    assert_eq!(get_grants_revision("bob").expect("revision"), 1);
    assert_eq!(
        list_grants_for_grantee("bob").expect("list for grantee"),
        vec![root.clone()]
    );
    assert_eq!(
        list_grants_by_grantor("alice").expect("list by grantor"),
        vec![root.clone()]
    );

    // Duplicate create is an idempotent no-op: no second row, no bump.
    assert!(!create_grant(&root).expect("duplicate create"));
    assert_eq!(get_grants_revision("bob").expect("revision"), 1);
    assert_eq!(
        list_grants_for_grantee("bob")
            .expect("list for grantee")
            .len(),
        1
    );

    assert!(revoke_grant("alice", "bob", &GrantSubject::Root).expect("revoke"));
    assert_eq!(get_grants_revision("bob").expect("revision"), 2);
    assert_eq!(
        list_grants_for_grantee("bob")
            .expect("list for grantee")
            .len(),
        0
    );
    assert_eq!(
        list_grants_by_grantor("alice")
            .expect("list by grantor")
            .len(),
        0
    );

    // Revoke of an absent row is also a no-op.
    assert!(!revoke_grant("alice", "bob", &GrantSubject::Root).expect("revoke again"));
    assert_eq!(get_grants_revision("bob").expect("revision"), 2);
}

#[test]
fn grant_validation_rejects_self_unknown_and_non_read() {
    let _guard = lock();
    setup_users();

    let self_grant = grant("alice", "alice", GrantSubject::Root);
    assert_eq!(
        create_grant(&self_grant)
            .expect_err("self-grant must fail")
            .kind,
        ErrorKind::InvalidInput
    );

    let unknown = grant("alice", "nobody", GrantSubject::Root);
    assert_eq!(
        create_grant(&unknown)
            .expect_err("unknown grantee must fail")
            .kind,
        ErrorKind::NotFound
    );

    let empty_id = grant("alice", "   ", GrantSubject::Root);
    assert_eq!(
        create_grant(&empty_id)
            .expect_err("blank user id must fail")
            .kind,
        ErrorKind::InvalidInput
    );

    // V1 has a single permission value; a stored write permission cannot be
    // deserialized into it.
    assert!(serde_json::from_str::<GrantPermission>("\"write\"").is_err());
    assert_eq!(
        serde_json::from_str::<GrantPermission>("\"read\"").expect("read permission"),
        GrantPermission::Read
    );
    assert_eq!(get_grants_revision("bob").expect("revision"), 0);
}

#[test]
fn album_grant_requires_an_own_personal_dir_album() {
    let _guard = lock();
    let users_home = setup_users();

    let alice_album = personal_album_id(&users_home, "alice");
    let bob_album = personal_album_id(&users_home, "bob");
    let image_home = crate::storage::files::get_resolved_image_home().expect("image home");
    let global_dir = image_home.join("grant-global-album");
    std::fs::create_dir_all(&global_dir).expect("global album dir");
    let global_album = crate::process::dir_album::get_or_create_dir_album(global_dir)
        .expect("global dir album")
        .to_string();

    let own = grant("alice", "bob", GrantSubject::Album(alice_album.clone()));
    assert!(create_grant(&own).expect("own personal album grant"));
    assert_eq!(get_grants_revision("bob").expect("revision"), 1);
    assert_eq!(
        list_grants_for_grantee("bob").expect("list for grantee"),
        vec![own.clone()]
    );

    for (label, subject, kind) in [
        (
            "foreign personal album",
            GrantSubject::Album(bob_album),
            ErrorKind::PermissionDenied,
        ),
        (
            "global album",
            GrantSubject::Album(global_album),
            ErrorKind::PermissionDenied,
        ),
        (
            "missing album",
            GrantSubject::Album("no-such-album".to_string()),
            ErrorKind::NotFound,
        ),
    ] {
        let bad = grant("alice", "bob", subject);
        assert_eq!(
            create_grant(&bad).expect_err(label).kind,
            kind,
            "{label} must be refused"
        );
    }
    assert_eq!(
        list_grants_for_grantee("bob").expect("list for grantee"),
        vec![own],
        "refused creates must not leave rows"
    );
    assert_eq!(get_grants_revision("bob").expect("revision"), 1);
}

#[test]
fn prune_subject_bumps_every_affected_grantee_once() {
    let _guard = lock();
    let users_home = setup_users();
    let album = personal_album_id(&users_home, "alice");

    let root = grant("alice", "bob", GrantSubject::Root);
    let album_bob = grant("alice", "bob", GrantSubject::Album(album.clone()));
    let album_carol = grant("alice", "carol", GrantSubject::Album(album.clone()));
    for g in [&root, &album_bob, &album_carol] {
        assert!(create_grant(g).expect("create grant"));
    }
    assert_eq!(get_grants_revision("bob").expect("revision"), 2);
    assert_eq!(get_grants_revision("carol").expect("revision"), 1);

    assert_eq!(
        prune_grants_for_subject("alice", &GrantSubject::Album(album.clone()))
            .expect("prune album grants"),
        2
    );
    // One bump per grantee per write, even if that grantee had two rows.
    assert_eq!(get_grants_revision("bob").expect("revision"), 3);
    assert_eq!(get_grants_revision("carol").expect("revision"), 2);
    assert_eq!(
        list_grants_for_grantee("bob").expect("list for grantee"),
        vec![root]
    );
    assert_eq!(
        list_grants_for_grantee("carol")
            .expect("list for grantee")
            .len(),
        0
    );

    assert_eq!(
        prune_grants_for_subject("alice", &GrantSubject::Album(album)).expect("prune again"),
        0
    );
    assert_eq!(get_grants_revision("bob").expect("revision"), 3);
}

#[test]
fn prune_involving_user_removes_both_sides_and_bumps_survivors() {
    let _guard = lock();
    let users_home = setup_users();
    let album = personal_album_id(&users_home, "alice");

    let unrelated = grant("carol", "bob", GrantSubject::Root);
    for g in [
        grant("alice", "bob", GrantSubject::Root),
        grant("alice", "bob", GrantSubject::Album(album)),
        grant("carol", "alice", GrantSubject::Root),
        unrelated.clone(),
    ] {
        assert!(create_grant(&g).expect("create grant"));
    }

    assert_eq!(
        prune_grants_involving_user("alice").expect("prune user grants"),
        3
    );
    assert_eq!(get_grants_revision("alice").expect("revision"), 2);
    // Three creates bumped bob to 3; two removals in one write bump once → 4.
    assert_eq!(get_grants_revision("bob").expect("revision"), 4);
    assert_eq!(
        list_grants_for_grantee("bob").expect("list for grantee"),
        vec![unrelated.clone()],
        "unrelated grant must survive"
    );
    assert_eq!(
        list_grants_for_grantee("alice")
            .expect("list for grantee")
            .len(),
        0
    );
    assert_eq!(
        list_grants_by_grantor("carol").expect("list by grantor"),
        vec![unrelated]
    );

    assert_eq!(
        prune_grants_involving_user("alice").expect("prune again"),
        0
    );
    assert_eq!(get_grants_revision("alice").expect("revision"), 2);
    assert_eq!(get_grants_revision("bob").expect("revision"), 4);
}

#[test]
fn revision_is_per_grantee_and_defaults_to_zero() {
    let _guard = lock();
    setup_users();

    assert_eq!(get_grants_revision("bob").expect("revision"), 0);
    assert_eq!(get_grants_revision("carol").expect("revision"), 0);

    assert!(create_grant(&grant("alice", "bob", GrantSubject::Root)).expect("grant to bob"));
    assert_eq!(get_grants_revision("bob").expect("revision"), 1);
    assert_eq!(get_grants_revision("carol").expect("revision"), 0);

    assert!(create_grant(&grant("carol", "bob", GrantSubject::Root)).expect("second grant to bob"));
    assert_eq!(get_grants_revision("bob").expect("revision"), 2);
}

#[test]
fn batch_grant_check_uses_the_supplied_grants_snapshot() {
    let _guard = lock();
    let users_home = setup_users();
    assert!(create_grant(&grant("alice", "bob", GrantSubject::Root)).expect("root grant"));

    // One fetch, then many path checks against that snapshot.
    let grants = list_grants_for_grantee("bob").expect("grant snapshot");
    let alice_path = users_home.join("alice").join("photo.jpg");
    assert!(can_read_personal_path_with_grants(
        "bob",
        "alice",
        &alice_path,
        &grants
    ));
    assert!(!can_read_personal_path_with_grants(
        "carol",
        "alice",
        &alice_path,
        &grants
    ));
    assert!(!can_read_personal_path_with_grants(
        "bob",
        "alice",
        &users_home,
        &grants
    ));

    revoke_grant("alice", "bob", &GrantSubject::Root).expect("revoke");
    assert!(
        !can_read_personal_path("bob", "alice", &alice_path),
        "storage revoke must close the path"
    );
    assert!(
        can_read_personal_path_with_grants("bob", "alice", &alice_path, &grants),
        "the batch variant must not re-read storage per path"
    );
}
