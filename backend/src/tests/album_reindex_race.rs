#![cfg(test)]

use crate::tests::bootstrap::{
    TEST_ENV, TEST_SERIAL_GUARD, reset_backend_state, setup_image_home, test_image_home,
};
use crate::tests::fixtures::authz::create_album;
use arrayvec::ArrayString;
use std::sync::{Arc, Mutex};

#[test]
fn reindex_dir_album_does_not_clobber_concurrent_edit() {
    let _guard = TEST_SERIAL_GUARD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let _ = &*TEST_ENV;
    reset_backend_state();
    let client = setup_image_home();

    let (album_id_str, _asset_id) = create_album(&client, "album_reindex/photo.jpg");
    let dir = test_image_home().join("album_reindex");
    let album_id: ArrayString<64> = album_id_str.parse().expect("album id fits");

    // Simulate the intake generation bump that a real scan/reindex carries.
    crate::tasks::path_epoch::next_generation(&dir);

    crate::router::put::album_reindex_gate::arm();
    let result: Arc<Mutex<Option<Result<bool, crate::error::AppError>>>> =
        Arc::new(Mutex::new(None));
    let result_clone = result.clone();
    let dir_clone = dir.clone();
    let handle = std::thread::spawn(move || {
        let r = crate::router::put::edit_album::reindex_dir_album(&dir_clone);
        *result_clone.lock().expect("result lock") = Some(r);
    });

    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    rt.block_on(async {
        tokio::time::timeout(
            std::time::Duration::from_secs(10),
            crate::router::put::album_reindex_gate::reached(),
        )
        .await
    })
    .expect("reindex must reach the pause point");

    // Concurrent edit through the normal album edit path: leases the dir and
    // bumps its generation.
    crate::router::put::edit_album::update_album(album_id, true, |album| {
        album.metadata.custom_title = Some("Concurrent".to_string());
        album.metadata.title = Some("Concurrent".to_string());
        true
    })
    .expect("concurrent edit must commit");

    crate::router::put::album_reindex_gate::release();
    handle.join().expect("join reindex thread");
    crate::router::put::album_reindex_gate::disarm();

    let r = result
        .lock()
        .expect("result lock")
        .take()
        .expect("result present");
    // The reindex must have aborted rather than overwriting.
    assert!(
        matches!(r, Ok(false)),
        "aborted reindex must return Ok(false), got {r:?}"
    );

    let composed = crate::process::transitor::compose_by_asset_id(&album_id_str)
        .expect("compose")
        .expect("album present");
    match composed {
        crate::model::abstract_data::AbstractData::Album(album) => {
            assert_eq!(
                album.metadata.custom_title.as_deref(),
                Some("Concurrent"),
                "concurrent edit must survive the reindex"
            );
        }
        _ => panic!("expected album"),
    }
}
