#![cfg(test)]

use rocket::http::{ContentType, Status};
use serde_json::json;

use crate::tests::bootstrap::{lock, seed, setup_image_home, test_image_home};
use crate::tests::fixtures::test_password;

#[test]
fn root_id_resolution_and_cross_owner_refusal() {
    let _guard = lock();
    let client = setup_image_home();

    let data_path = crate::storage::files::DATA_PATH
        .get()
        .expect("DATA_PATH")
        .clone();
    let users_home = data_path.join("users");
    let _ = std::fs::remove_dir_all(&users_home);
    std::fs::create_dir_all(&users_home).expect("users home");

    {
        let mut c = crate::model::config::APP_CONFIG
            .get()
            .expect("cfg")
            .write()
            .expect("lock");
        c.users_home = Some(users_home.clone());
    }

    seed("alice", false, Some(test_password("t-alice").as_str()));
    seed("bob", false, Some(test_password("t-bob").as_str()));

    // need a source asset owned by alice; create via admin? Use helper create_album under image home (global).
    let (album_id, asset_id) =
        crate::tests::fixtures::authz::create_album(&client, "/writes/photo.jpg");
    let _ = (album_id,);

    // alice cookie
    let alice = crate::tests::bootstrap::cookie("alice", false);
    let bob = crate::tests::bootstrap::cookie("bob", false);

    // move asset to shared root as alice
    let resp = client
        .put("/put/assign_album")
        .cookie(alice.clone())
        .header(ContentType::JSON)
        .body(
            json!({"assetId": asset_id, "albumId": "root:shared", "onConflict": "rename"})
                .to_string(),
        )
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "shared root move: {resp:?}");

    // create dir under alice personal root as alice
    let resp = client
        .post("/post/create_dir_album")
        .cookie(alice.clone())
        .header(ContentType::JSON)
        .body(json!({"parentAlbumId": "root:personal:alice", "name": "sub"}).to_string())
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "create under own root: {resp:?}");

    // create dir under bob personal root as alice -> refused
    let resp = client
        .post("/post/create_dir_album")
        .cookie(alice.clone())
        .header(ContentType::JSON)
        .body(json!({"parentAlbumId": "root:personal:bob", "name": "sub"}).to_string())
        .dispatch();
    assert_eq!(
        resp.status(),
        Status::Forbidden,
        "foreign root create: {resp:?}"
    );

    // bare root:personal resolves to caller's own root (alice)
    let resp = client
        .post("/post/create_dir_album")
        .cookie(alice.clone())
        .header(ContentType::JSON)
        .body(json!({"parentAlbumId": "root:personal", "name": "sub2"}).to_string())
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "bare personal root: {resp:?}");

    // bob cannot use alice root
    let resp = client
        .post("/post/create_dir_album")
        .cookie(bob.clone())
        .header(ContentType::JSON)
        .body(json!({"parentAlbumId": "root:personal:alice", "name": "x"}).to_string())
        .dispatch();
    assert_eq!(
        resp.status(),
        Status::Forbidden,
        "bob foreign root: {resp:?}"
    );

    // cleanup config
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
fn upload_default_tagged_legacy_and_home_move() {
    let _guard = lock();
    let client = setup_image_home();

    let original_image = test_image_home();

    let data_path = crate::storage::files::DATA_PATH
        .get()
        .expect("DATA_PATH")
        .clone();
    let users_home = data_path.join("users");
    let _ = std::fs::remove_dir_all(&users_home);
    std::fs::create_dir_all(&users_home).expect("users home");

    seed("alice", true, Some(test_password("t-alice").as_str()));

    {
        let mut c = crate::model::config::APP_CONFIG
            .get()
            .expect("cfg")
            .write()
            .expect("lock");
        c.users_home = Some(users_home.clone());
    }

    let alice = crate::tests::bootstrap::cookie("alice", true);

    // set tagged upload default
    let resp = client
        .put("/put/admin/config")
        .cookie(alice.clone())
        .header(ContentType::JSON)
        .body(json!({"uploadFolder": "personal/alice/uploads"}).to_string())
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "set tagged: {resp:?}");

    let cfg: serde_json::Value = client
        .get("/get/config")
        .cookie(alice.clone())
        .dispatch()
        .into_json()
        .expect("config");
    assert_eq!(cfg["uploadFolder"], "personal/alice/uploads");

    // legacy fallback: untagged resolves to global
    let resolved = crate::storage::files::resolve_upload_folder("uploads").expect("resolve legacy");
    assert_eq!(resolved, test_image_home().join("uploads"));

    // tagged resolves to personal root's subpath
    let resolved = crate::storage::files::resolve_upload_folder("personal/alice/uploads")
        .expect("resolve tagged");
    assert_eq!(resolved, users_home.join("alice").join("uploads"));

    // root selection with trailing slash -> root dir itself
    let resolved =
        crate::storage::files::resolve_upload_folder("global/").expect("resolve global root");
    assert_eq!(resolved, test_image_home());
    let resolved = crate::storage::files::resolve_upload_folder("personal/alice/")
        .expect("resolve personal root");
    assert_eq!(resolved, users_home.join("alice"));

    // store as-is: tagged value round-trips through admin config
    let resp = client
        .put("/put/admin/config")
        .cookie(alice.clone())
        .header(ContentType::JSON)
        .body(json!({"uploadFolder": "global/"}).to_string())
        .dispatch();
    assert_eq!(resp.status(), Status::Ok, "set root tagged: {resp:?}");
    let cfg: serde_json::Value = client
        .get("/get/config")
        .cookie(alice.clone())
        .dispatch()
        .into_json()
        .expect("config");
    assert_eq!(cfg["uploadFolder"], "global/");

    // home move: change homes, re-resolve without rescan
    let new_image = data_path.join("images2");
    let new_users = data_path.join("users2");
    std::fs::create_dir_all(&new_image).expect("new image");
    std::fs::create_dir_all(&new_users).expect("new users");

    {
        let mut c = crate::model::config::APP_CONFIG
            .get()
            .expect("cfg")
            .write()
            .expect("lock");
        c.image_home = Some(new_image.clone());
        c.users_home = Some(new_users.clone());
    }

    let resolved = crate::storage::files::resolve_upload_folder("personal/alice/uploads")
        .expect("resolve moved");
    assert_eq!(resolved, new_users.join("alice").join("uploads"));

    let resolved =
        crate::storage::files::resolve_upload_folder("uploads").expect("resolve legacy moved");
    assert_eq!(resolved, new_image.join("uploads"));

    let resolved =
        crate::storage::files::resolve_upload_folder("global/").expect("resolve global root moved");
    assert_eq!(resolved, new_image);

    // restore (avoid calling test_image_home while holding lock)
    {
        let mut c = crate::model::config::APP_CONFIG
            .get()
            .expect("cfg")
            .write()
            .expect("lock");
        c.image_home = Some(original_image);
        c.users_home = None;
    }
}

#[test]
fn resolve_upload_folder_rejects_dotdot_and_absolute_accepts_legacy() {
    let _guard = crate::tests::bootstrap::lock();
    let _client = crate::tests::bootstrap::setup_image_home();
    let image = crate::tests::bootstrap::test_image_home();

    // Legacy relative value resolves under image home.
    let resolved = crate::storage::files::resolve_upload_folder("uploads").expect("legacy resolve");
    assert_eq!(resolved, image.join("uploads"));

    // Absolute values are rejected.
    assert!(crate::storage::files::resolve_upload_folder("/tmp/escape").is_err());
    assert!(crate::storage::files::resolve_upload_folder("global//tmp/escape").is_err());

    // Parent-dir traversal is rejected.
    assert!(crate::storage::files::resolve_upload_folder("../escape").is_err());
    assert!(crate::storage::files::resolve_upload_folder("global/../escape").is_err());
    assert!(crate::storage::files::resolve_upload_folder("personal/alice/../bob").is_err());
}

use crate::model::abstract_data::AbstractData;
use crate::model::album::{AlbumCombined, AlbumMetadata};
use crate::model::expression::Expression;
use crate::model::object::{ObjectSchema, ObjectType};

fn album_row(dir: &str) -> AbstractData {
    let id = arrayvec::ArrayString::from("album-row").expect("id fits");
    AbstractData::Album(AlbumCombined {
        object: ObjectSchema::new(id, ObjectType::Album),
        metadata: AlbumMetadata {
            id,
            dir_path: dir.to_string(),
            ..Default::default()
        },
    })
}

#[test]
fn parent_album_synthetic_root_matches_top_level_in_any_path_form() {
    let _guard = lock();
    let _client = setup_image_home();
    let home = test_image_home();
    let abs_top = home.join("Top").to_string_lossy().into_owned();
    let abs_nested = home.join("Top").join("Sub").to_string_lossy().into_owned();
    let filter =
        Expression::ParentAlbum(arrayvec::ArrayString::from("root:shared").expect("id fits"))
            .generate_filter();

    // Top-level albums match whether stored absolute or relative.
    assert!(filter(&album_row(&abs_top)), "absolute top-level");
    assert!(filter(&album_row("Top")), "relative top-level");
    // Nested albums, the root record itself, images, and personal-relative
    // rows (resolved against the queried global root) do not match.
    assert!(!filter(&album_row(&abs_nested)), "nested absolute");
    assert!(!filter(&album_row("Top/Sub")), "nested relative");
    assert!(!filter(&album_row("")), "root record");
    assert!(
        !filter(&album_row("alice/Own")),
        "personal-relative is not a global top-level dir"
    );
    let img = {
        let id = arrayvec::ArrayString::from("img").expect("id fits");
        AbstractData::Image(crate::model::image::ImageCombined {
            object: ObjectSchema::new(id, ObjectType::Image),
            metadata: crate::model::image::ImageMetadata::new(0, 10, 10, "jpg".to_string()),
        })
    };
    assert!(!filter(&img), "images never match ParentAlbum");
}
