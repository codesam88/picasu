//! I4 grant CRUD HTTP routes (TDD RED).
//!
//! Creation authorization choice: the grantor is always the session caller —
//! the request body carries no `grantor` field, so a caller cannot mint a
//! grant on another user's tree (`falsifier`: a body naming another grantor
//! is rejected by `deny_unknown_fields`, pinned by
//! `create_rejects_grantor_field`).
//! Non-grantor revoke answers 404 (no-oracle): the same status as a
//! nonexistent row, so the denial leaks nothing about other users' grants.

#![cfg(test)]

use rocket::http::{ContentType, Status};
use serde_json::{Value, json};

use crate::tests::bootstrap::{cookie, lock, seed, setup_image_home};
use crate::tests::share_ownership::{enable_users_home, personal_album_id};

fn setup_grant_users() -> rocket::local::blocking::Client {
    let client = setup_image_home();
    let _ = enable_users_home();
    seed("g-alice", false, None);
    seed("g-bob", false, None);
    seed("g-carol", false, None);
    seed("g-root", true, None);
    client
}

fn post_grant(
    client: &rocket::local::blocking::Client,
    user: &str,
    admin: bool,
    body: &Value,
) -> Status {
    client
        .post("/post/grants")
        .cookie(cookie(user, admin))
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch()
        .status()
}

fn delete_grant(
    client: &rocket::local::blocking::Client,
    user: &str,
    admin: bool,
    body: &Value,
) -> Status {
    client
        .delete("/delete/grants")
        .cookie(cookie(user, admin))
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch()
        .status()
}

fn root_body(grantee: &str) -> Value {
    json!({ "grantee": grantee, "subject": { "type": "root" } })
}

fn album_body(grantee: &str, album_id: &str) -> Value {
    json!({ "grantee": grantee, "subject": { "type": "album", "albumId": album_id } })
}

#[test]
fn create_root_grant_for_existing_user_is_200() {
    let _guard = lock();
    let client = setup_grant_users();
    assert_eq!(
        post_grant(&client, "g-alice", false, &root_body("g-bob")),
        Status::Ok
    );
}

#[test]
fn create_for_unknown_user_is_404() {
    let _guard = lock();
    let client = setup_grant_users();
    assert_eq!(
        post_grant(&client, "g-alice", false, &root_body("g-ghost")),
        Status::NotFound
    );
}

#[test]
fn create_self_grant_is_400() {
    let _guard = lock();
    let client = setup_grant_users();
    assert_eq!(
        post_grant(&client, "g-alice", false, &root_body("g-alice")),
        Status::BadRequest
    );
}

#[test]
fn create_duplicate_is_idempotent_200() {
    let _guard = lock();
    let client = setup_grant_users();
    assert_eq!(
        post_grant(&client, "g-alice", false, &root_body("g-bob")),
        Status::Ok
    );
    assert_eq!(
        post_grant(&client, "g-alice", false, &root_body("g-bob")),
        Status::Ok,
        "duplicate grant must stay an idempotent 200"
    );
    let outgoing: Value = client
        .get("/get/grants/outgoing")
        .cookie(cookie("g-alice", false))
        .dispatch()
        .into_json()
        .expect("outgoing json");
    assert_eq!(outgoing.as_array().expect("array").len(), 1);
}

#[test]
fn create_on_someone_elses_tree_is_404() {
    let _guard = lock();
    let client = setup_grant_users();
    let users_home = enable_users_home();
    seed("g-alice2", false, None);
    seed("g-bob2", false, None);
    seed("g-carol2", false, None);
    let alice_album = personal_album_id(&users_home, "g-alice2");
    // Bob (grantor == caller) names Alice's album: not his tree, no oracle.
    assert_eq!(
        post_grant(
            &client,
            "g-bob2",
            false,
            &album_body("g-carol2", &alice_album)
        ),
        Status::NotFound
    );
}

#[test]
fn create_rejects_grantor_field() {
    let _guard = lock();
    let client = setup_grant_users();
    // The grantor is the caller, always: a body naming another grantor must
    // not mint — `deny_unknown_fields` rejects it.
    let status = post_grant(
        &client,
        "g-alice",
        false,
        &json!({ "grantor": "g-bob", "grantee": "g-bob", "subject": { "type": "root" } }),
    );
    assert!(
        status == Status::BadRequest || status == Status::UnprocessableEntity,
        "grantor field must be rejected, got {status}"
    );
}

#[test]
fn create_album_grant_on_own_tree_is_200() {
    let _guard = lock();
    let client = setup_grant_users();
    let users_home = enable_users_home();
    let alice_album = personal_album_id(&users_home, "g-alice");
    assert_eq!(
        post_grant(
            &client,
            "g-alice",
            false,
            &album_body("g-bob", &alice_album)
        ),
        Status::Ok
    );
}

#[test]
fn revoke_by_grantor_is_200_and_closes_incoming() {
    let _guard = lock();
    let client = setup_grant_users();
    assert_eq!(
        post_grant(&client, "g-alice", false, &root_body("g-bob")),
        Status::Ok
    );
    let incoming: Value = client
        .get("/get/grants/incoming")
        .cookie(cookie("g-bob", false))
        .dispatch()
        .into_json()
        .expect("incoming json");
    assert_eq!(incoming.as_array().expect("array").len(), 1);
    assert_eq!(
        delete_grant(&client, "g-alice", false, &root_body("g-bob")),
        Status::Ok
    );
    let incoming: Value = client
        .get("/get/grants/incoming")
        .cookie(cookie("g-bob", false))
        .dispatch()
        .into_json()
        .expect("incoming json after revoke");
    assert_eq!(
        incoming.as_array().expect("array").len(),
        0,
        "revoke must close the grantee's incoming list"
    );
}

#[test]
fn revoke_by_non_grantor_is_404_no_oracle() {
    let _guard = lock();
    let client = setup_grant_users();
    assert_eq!(
        post_grant(&client, "g-alice", false, &root_body("g-bob")),
        Status::Ok
    );
    // Carol is neither grantor nor admin: same 404 as a nonexistent row.
    assert_eq!(
        delete_grant(&client, "g-carol", false, &root_body("g-bob")),
        Status::NotFound
    );
    // The grant survives the foreign revoke attempt.
    let incoming: Value = client
        .get("/get/grants/incoming")
        .cookie(cookie("g-bob", false))
        .dispatch()
        .into_json()
        .expect("incoming json");
    assert_eq!(incoming.as_array().expect("array").len(), 1);
}

#[test]
fn admin_lists_all_and_deletes() {
    let _guard = lock();
    let client = setup_grant_users();
    assert_eq!(
        post_grant(&client, "g-alice", false, &root_body("g-bob")),
        Status::Ok
    );
    let all: Value = client
        .get("/get/admin/grants")
        .cookie(cookie("g-root", true))
        .dispatch()
        .into_json()
        .expect("admin all json");
    assert_eq!(all.as_array().expect("array").len(), 1);
    // Non-admin callers are not admitted to the admin list.
    let status = client
        .get("/get/admin/grants")
        .cookie(cookie("g-bob", false))
        .dispatch()
        .status();
    assert_eq!(status, Status::Unauthorized);
    // Admin delete removes the row.
    let status = client
        .delete("/delete/admin/grants")
        .cookie(cookie("g-root", true))
        .header(ContentType::JSON)
        .body(
            json!({ "grantor": "g-alice", "grantee": "g-bob", "subject": { "type": "root" } })
                .to_string(),
        )
        .dispatch()
        .status();
    assert_eq!(status, Status::Ok);
    let all: Value = client
        .get("/get/admin/grants")
        .cookie(cookie("g-root", true))
        .dispatch()
        .into_json()
        .expect("admin all json after delete");
    assert_eq!(all.as_array().expect("array").len(), 0);
}
