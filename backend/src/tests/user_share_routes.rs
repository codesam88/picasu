//! I4 user share CRUD HTTP routes (TDD RED).
//!
//! Creation authorization choice: the sharer is always the session caller —
//! the request body carries no `sharer` field, so a caller cannot mint a
//! user share on another user's tree (`falsifier`: a body naming another sharer
//! is rejected by `deny_unknown_fields`, pinned by
//! `create_rejects_sharer_field`).
//! Non-sharer revoke answers 404 (no-oracle): the same status as a
//! nonexistent row, so the denial leaks nothing about other users' user shares.

#![cfg(test)]

use rocket::http::{ContentType, Status};
use serde_json::{Value, json};

use crate::tests::bootstrap::{cookie, lock, seed, setup_image_home};
use crate::tests::share_ownership::{enable_users_home, personal_album_id};

fn setup_user_share_users() -> rocket::local::blocking::Client {
    let client = setup_image_home();
    let _ = enable_users_home();
    seed("g-alice", false, None);
    seed("g-bob", false, None);
    seed("g-carol", false, None);
    seed("g-root", true, None);
    client
}

fn post_user_share(
    client: &rocket::local::blocking::Client,
    user: &str,
    admin: bool,
    body: &Value,
) -> Status {
    client
        .post("/post/user-shares")
        .cookie(cookie(user, admin))
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch()
        .status()
}

fn delete_user_share(
    client: &rocket::local::blocking::Client,
    user: &str,
    admin: bool,
    body: &Value,
) -> Status {
    client
        .delete("/delete/user-shares")
        .cookie(cookie(user, admin))
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch()
        .status()
}

fn root_body(recipient: &str) -> Value {
    json!({ "recipient": recipient, "subject": { "type": "root" } })
}

fn album_body(recipient: &str, album_id: &str) -> Value {
    json!({ "recipient": recipient, "subject": { "type": "album", "albumId": album_id } })
}

#[test]
fn create_root_user_share_for_existing_user_is_200() {
    let _guard = lock();
    let client = setup_user_share_users();
    assert_eq!(
        post_user_share(&client, "g-alice", false, &root_body("g-bob")),
        Status::Ok
    );
}

#[test]
fn create_for_unknown_user_is_404() {
    let _guard = lock();
    let client = setup_user_share_users();
    assert_eq!(
        post_user_share(&client, "g-alice", false, &root_body("g-ghost")),
        Status::NotFound
    );
}

#[test]
fn create_self_share_is_400() {
    let _guard = lock();
    let client = setup_user_share_users();
    assert_eq!(
        post_user_share(&client, "g-alice", false, &root_body("g-alice")),
        Status::BadRequest
    );
}

#[test]
fn create_duplicate_is_idempotent_200() {
    let _guard = lock();
    let client = setup_user_share_users();
    assert_eq!(
        post_user_share(&client, "g-alice", false, &root_body("g-bob")),
        Status::Ok
    );
    assert_eq!(
        post_user_share(&client, "g-alice", false, &root_body("g-bob")),
        Status::Ok,
        "duplicate user share must stay an idempotent 200"
    );
    let outgoing: Value = client
        .get("/get/user-shares/outgoing")
        .cookie(cookie("g-alice", false))
        .dispatch()
        .into_json()
        .expect("outgoing json");
    assert_eq!(outgoing.as_array().expect("array").len(), 1);
}

#[test]
fn create_on_someone_elses_tree_is_404() {
    let _guard = lock();
    let client = setup_user_share_users();
    let users_home = enable_users_home();
    seed("g-alice2", false, None);
    seed("g-bob2", false, None);
    seed("g-carol2", false, None);
    let alice_album = personal_album_id(&users_home, "g-alice2");
    // Bob (sharer == caller) names Alice's album: not his tree, no oracle.
    assert_eq!(
        post_user_share(
            &client,
            "g-bob2",
            false,
            &album_body("g-carol2", &alice_album)
        ),
        Status::NotFound
    );
}

#[test]
fn create_rejects_sharer_field() {
    let _guard = lock();
    let client = setup_user_share_users();
    // The sharer is the caller, always: a body naming another sharer must
    // not mint — `deny_unknown_fields` rejects it.
    let status = post_user_share(
        &client,
        "g-alice",
        false,
        &json!({ "sharer": "g-bob", "recipient": "g-bob", "subject": { "type": "root" } }),
    );
    assert!(
        status == Status::BadRequest || status == Status::UnprocessableEntity,
        "sharer field must be rejected, got {status}"
    );
}

#[test]
fn create_album_user_share_on_own_tree_is_200() {
    let _guard = lock();
    let client = setup_user_share_users();
    let users_home = enable_users_home();
    let alice_album = personal_album_id(&users_home, "g-alice");
    assert_eq!(
        post_user_share(
            &client,
            "g-alice",
            false,
            &album_body("g-bob", &alice_album)
        ),
        Status::Ok
    );
}

#[test]
fn revoke_by_sharer_is_200_and_closes_incoming() {
    let _guard = lock();
    let client = setup_user_share_users();
    assert_eq!(
        post_user_share(&client, "g-alice", false, &root_body("g-bob")),
        Status::Ok
    );
    let incoming: Value = client
        .get("/get/user-shares/incoming")
        .cookie(cookie("g-bob", false))
        .dispatch()
        .into_json()
        .expect("incoming json");
    assert_eq!(incoming.as_array().expect("array").len(), 1);
    assert_eq!(
        delete_user_share(&client, "g-alice", false, &root_body("g-bob")),
        Status::Ok
    );
    let incoming: Value = client
        .get("/get/user-shares/incoming")
        .cookie(cookie("g-bob", false))
        .dispatch()
        .into_json()
        .expect("incoming json after revoke");
    assert_eq!(
        incoming.as_array().expect("array").len(),
        0,
        "revoke must close the recipient's incoming list"
    );
}

#[test]
fn revoke_by_non_sharer_is_404_no_oracle() {
    let _guard = lock();
    let client = setup_user_share_users();
    assert_eq!(
        post_user_share(&client, "g-alice", false, &root_body("g-bob")),
        Status::Ok
    );
    // Carol is neither sharer nor admin: same 404 as a nonexistent row.
    assert_eq!(
        delete_user_share(&client, "g-carol", false, &root_body("g-bob")),
        Status::NotFound
    );
    // The user share survives the foreign revoke attempt.
    let incoming: Value = client
        .get("/get/user-shares/incoming")
        .cookie(cookie("g-bob", false))
        .dispatch()
        .into_json()
        .expect("incoming json");
    assert_eq!(incoming.as_array().expect("array").len(), 1);
}

#[test]
fn admin_lists_all_and_deletes() {
    let _guard = lock();
    let client = setup_user_share_users();
    assert_eq!(
        post_user_share(&client, "g-alice", false, &root_body("g-bob")),
        Status::Ok
    );
    let all: Value = client
        .get("/get/admin/user-shares")
        .cookie(cookie("g-root", true))
        .dispatch()
        .into_json()
        .expect("admin all json");
    assert_eq!(all.as_array().expect("array").len(), 1);
    // Non-admin callers are not admitted to the admin list.
    let status = client
        .get("/get/admin/user-shares")
        .cookie(cookie("g-bob", false))
        .dispatch()
        .status();
    assert_eq!(status, Status::Unauthorized);
    // Admin delete removes the row.
    let status = client
        .delete("/delete/admin/user-shares")
        .cookie(cookie("g-root", true))
        .header(ContentType::JSON)
        .body(
            json!({ "sharer": "g-alice", "recipient": "g-bob", "subject": { "type": "root" } })
                .to_string(),
        )
        .dispatch()
        .status();
    assert_eq!(status, Status::Ok);
    let all: Value = client
        .get("/get/admin/user-shares")
        .cookie(cookie("g-root", true))
        .dispatch()
        .into_json()
        .expect("admin all json after delete");
    assert_eq!(all.as_array().expect("array").len(), 0);
}

#[test]
fn user_share_listings_carry_identity_and_subject() {
    let _guard = lock();
    let client = setup_image_home();
    let users_home = enable_users_home();
    for (user, admin) in [
        ("g-alice", false),
        ("g-bob", false),
        ("g-carol", false),
        ("g-root", true),
    ] {
        seed(user, admin, None);
    }
    let carol_album = personal_album_id(&users_home, "g-carol");
    assert_eq!(
        post_user_share(&client, "g-alice", false, &root_body("g-bob")),
        Status::Ok
    );
    assert_eq!(
        post_user_share(
            &client,
            "g-carol",
            false,
            &album_body("g-bob", &carol_album)
        ),
        Status::Ok
    );

    // Outgoing: the sharer's own rows, addressed to the recipient.
    let outgoing: Value = client
        .get("/get/user-shares/outgoing")
        .cookie(cookie("g-alice", false))
        .dispatch()
        .into_json()
        .expect("outgoing json");
    let rows = outgoing.as_array().expect("array");
    assert_eq!(rows.len(), 1, "alice issued one user share: {rows:?}");
    assert_eq!(rows[0]["sharer"], "g-alice");
    assert_eq!(rows[0]["recipient"], "g-bob");
    assert_eq!(rows[0]["subject"], json!({"type": "root"}));
    assert_eq!(rows[0]["permission"], "read");

    // Incoming: the same rows, seen by the recipient, grouped by sharer.
    let incoming: Value = client
        .get("/get/user-shares/incoming")
        .cookie(cookie("g-bob", false))
        .dispatch()
        .into_json()
        .expect("incoming json");
    let rows = incoming.as_array().expect("array");
    assert_eq!(rows.len(), 2, "bob holds two user shares: {rows:?}");
    let album_row = rows
        .iter()
        .find(|r| r["sharer"] == "g-carol")
        .expect("carol's user share in bob's incoming");
    assert_eq!(album_row["recipient"], "g-bob");
    assert_eq!(
        album_row["subject"],
        json!({"type": "album", "albumId": carol_album})
    );

    // Admin sees every row.
    let all: Value = client
        .get("/get/admin/user-shares")
        .cookie(cookie("g-root", true))
        .dispatch()
        .into_json()
        .expect("admin all json");
    assert_eq!(all.as_array().expect("array").len(), 2);
}
