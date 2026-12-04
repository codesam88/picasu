#![cfg(test)]

//! J3 read-path contract: every wire payload serves root-relative asset paths.
//!
//! The database stores `(root, rel)` and the composed `AbstractData` resolves
//! back to an absolute path only at a filesystem touch point. These scenario
//! tests pin the user-visible half of that rule: `get-data`, `get-metadata`,
//! `get-albums` and `get-export` never carry a host absolute path, from a user
//! session or a share session, and a metadata-hiding share still strips the
//! path entirely.

use rocket::http::{Header, Status};
use rocket::local::blocking::Client;
use serde_json::Value;

use crate::tests::bootstrap::{cookie, lock, seed, setup_image_home, test_image_home};
use crate::tests::fixtures::authz::{create_album, create_share, prefetch_as_share};

fn image_home_prefix() -> String {
    test_image_home().to_string_lossy().into_owned()
}

/// A served path must be root-relative and must not embed the host home.
fn assert_root_relative(label: &str, value: &str) {
    assert!(
        !value.starts_with('/'),
        "{label} must be root-relative, got {value:?}"
    );
    let home = image_home_prefix();
    assert!(
        !value.contains(&home),
        "{label} must not carry the configured home {home:?}: {value:?}"
    );
}

fn prefetch_as_user(client: &Client, user: &str, locate: &str) -> (i64, String, u64) {
    let resp = client
        .post(format!("/get/prefetch?locate={locate}"))
        .cookie(cookie(user, false))
        .header(rocket::http::ContentType::JSON)
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "prefetch as {user}");
    let body: Value = resp.into_json().expect("prefetch json");
    (
        body["prefetch"]["timestamp"].as_i64().expect("timestamp"),
        body["token"].as_str().expect("token").to_string(),
        body["prefetch"]["dataLength"].as_u64().expect("dataLength"),
    )
}

fn user_rows(client: &Client, user: &str, ts: i64, token: &str, end: u64) -> Vec<Value> {
    let resp = client
        .get(format!("/get/get-data?timestamp={ts}&start=0&end={end}"))
        .cookie(cookie(user, false))
        .header(Header::new("Authorization", format!("Bearer {token}")))
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "get-data");
    resp.into_json().expect("get-data json")
}

fn share_rows(
    client: &Client,
    album_id: &str,
    share_id: &str,
    ts: i64,
    token: &str,
    end: u64,
) -> Vec<Value> {
    let resp = client
        .get(format!("/get/get-data?timestamp={ts}&start=0&end={end}"))
        .header(Header::new("x-album-id", album_id.to_string()))
        .header(Header::new("x-share-id", share_id.to_string()))
        .header(Header::new("Authorization", format!("Bearer {token}")))
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "share get-data");
    resp.into_json().expect("share get-data json")
}

fn row_for<'a>(rows: &'a [Value], asset_id: &str) -> &'a Value {
    rows.iter()
        .find(|row| row["assetId"].as_str() == Some(asset_id))
        .unwrap_or_else(|| panic!("row for {asset_id} missing: {rows:?}"))
}

#[test]
fn user_wire_paths_are_root_relative() {
    let _guard = lock();
    let client = setup_image_home();
    let (album_id, asset_id) = create_album(&client, "/j3_user/album/photo.jpg");
    seed("j3-user", false, None);

    let (ts, token, data_length) = prefetch_as_user(&client, "j3-user", &asset_id);
    assert!(data_length >= 1, "prefetch must yield rows");
    let rows = user_rows(&client, "j3-user", ts, &token, data_length);

    // get-data: media file entry and album dirPath.
    let media = row_for(&rows, &asset_id);
    let file = media["abstractData"]["path"]["file"]
        .as_str()
        .expect("media file entry");
    assert_eq!(file, "j3_user/album/photo.jpg");
    assert_root_relative("get-data media file", file);

    let album = row_for(&rows, &album_id);
    let dir = album["abstractData"]["dirPath"]
        .as_str()
        .expect("album dirPath");
    assert_eq!(dir, "j3_user/album");
    assert_root_relative("get-data album dirPath", dir);

    // get-metadata: the full single-asset view uses the same wire form.
    let resp = client
        .get(format!("/get/metadata/{asset_id}?timestamp={ts}"))
        .cookie(cookie("j3-user", false))
        .header(Header::new("Authorization", format!("Bearer {token}")))
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "user get-metadata");
    let metadata: Value = resp.into_json().expect("get-metadata json");
    let file = metadata["path"]["file"]
        .as_str()
        .expect("metadata media file entry");
    assert_eq!(file, "j3_user/album/photo.jpg");
    assert_root_relative("get-metadata media file", file);

    let resp = client
        .get(format!("/get/metadata/{album_id}?timestamp={ts}"))
        .cookie(cookie("j3-user", false))
        .header(Header::new("Authorization", format!("Bearer {token}")))
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "user album get-metadata");
    let metadata: Value = resp.into_json().expect("album get-metadata json");
    let dir = metadata["dirPath"].as_str().expect("album dirPath");
    assert_eq!(dir, "j3_user/album");
    assert_root_relative("get-metadata album dirPath", dir);

    // get-albums keeps its documented relative contract.
    let albums: Value = client
        .get("/get/get-albums")
        .cookie(cookie("j3-user", false))
        .dispatch()
        .into_json()
        .expect("get-albums json");
    let listed = albums
        .as_array()
        .expect("album array")
        .iter()
        .find(|album| album["albumId"].as_str() == Some(&album_id))
        .expect("indexed album listed");
    assert_eq!(listed["root"], "global");
    let dir = listed["dirPath"].as_str().expect("album dirPath");
    assert_eq!(dir, "j3_user/album");
    assert_root_relative("get-albums dirPath", dir);
}

#[test]
fn share_wire_paths_are_root_relative_and_hide_preserved() {
    let _guard = lock();
    let client = setup_image_home();
    let (album_id, asset_id) = create_album(&client, "/j3_share/album/photo.jpg");

    // A metadata-visible share serves relative paths.
    let (visible_share, _) = create_share(&client, &album_id, true, true, false);
    let (ts, token, _) = prefetch_as_share(&client, &album_id, &visible_share, Some(&asset_id));
    let rows = share_rows(&client, &album_id, &visible_share, ts, &token, 50);
    let media = row_for(&rows, &asset_id);
    let file = media["abstractData"]["path"]["file"]
        .as_str()
        .expect("share media file entry");
    assert_eq!(file, "j3_share/album/photo.jpg");
    assert_root_relative("share get-data media file", file);

    let resp = client
        .get(format!("/get/metadata/{asset_id}?timestamp={ts}"))
        .header(Header::new("x-album-id", album_id.clone()))
        .header(Header::new("x-share-id", visible_share.clone()))
        .header(Header::new("Authorization", format!("Bearer {token}")))
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "share get-metadata");
    let metadata: Value = resp.into_json().expect("share get-metadata json");
    let file = metadata["path"]["file"]
        .as_str()
        .expect("share metadata file entry");
    assert_eq!(file, "j3_share/album/photo.jpg");
    assert_root_relative("share get-metadata media file", file);

    // A metadata-hiding share still strips the path entirely.
    let (hidden_share, _) = create_share(&client, &album_id, false, true, false);
    let (hidden_ts, hidden_token, _) =
        prefetch_as_share(&client, &album_id, &hidden_share, Some(&asset_id));
    let rows = share_rows(
        &client,
        &album_id,
        &hidden_share,
        hidden_ts,
        &hidden_token,
        50,
    );
    let media = row_for(&rows, &asset_id);
    assert!(
        media["abstractData"]["path"].is_null(),
        "a metadata-hiding share must not serve a path: {media:?}"
    );

    let resp = client
        .get(format!("/get/metadata/{asset_id}?timestamp={hidden_ts}"))
        .header(Header::new("x-album-id", album_id.clone()))
        .header(Header::new("x-share-id", hidden_share.clone()))
        .header(Header::new(
            "Authorization",
            format!("Bearer {hidden_token}"),
        ))
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "hidden share get-metadata");
    let metadata: Value = resp.into_json().expect("hidden share get-metadata json");
    assert!(
        metadata["path"].is_null(),
        "a metadata-hiding share must not serve a metadata path: {metadata:?}"
    );
}

#[test]
fn export_carries_no_host_absolute_paths() {
    let _guard = lock();
    let client = setup_image_home();
    let (_album_id, _asset_id) = create_album(&client, "/j3_export/album/photo.jpg");

    let resp = client
        .get("/get/get-export")
        .cookie(cookie("admin", true))
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "get-export");
    let body = resp.into_string().expect("export body");

    let home = image_home_prefix();
    assert!(
        !body.contains(&home),
        "export leaked the configured image home {home:?}"
    );

    let parsed: Value = serde_json::from_str(&body).expect("export json");
    let entries = parsed.as_array().expect("export array");
    assert!(!entries.is_empty(), "export must carry the indexed rows");
    let mut saw_media = false;
    let mut saw_album = false;
    for entry in entries {
        if let Some(file) = entry["value"]["path"]["file"].as_str() {
            saw_media = true;
            assert_root_relative("export media file", file);
        }
        if let Some(dir) = entry["value"]["dirPath"].as_str() {
            saw_album = true;
            assert_root_relative("export album dirPath", dir);
        }
    }
    assert!(saw_media, "export must include the indexed media row");
    assert!(saw_album, "export must include the indexed album row");
    assert!(
        body.contains("j3_export/album/photo.jpg"),
        "export must keep root-relative identity"
    );
}
