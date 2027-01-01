#![cfg(test)]

use crate::DATA_PATH;
use crate::tests::bootstrap::{
    TEST_ENV, TEST_SERIAL_GUARD, reset_backend_state, setup_image_home, test_image_home,
};
use std::collections::BTreeSet;
use std::fs;

fn snapshot_object_files() -> BTreeSet<String> {
    let data_path = DATA_PATH.get().expect("DATA_PATH set");
    let object_root = data_path.join("object");
    let mut out = BTreeSet::new();
    if !object_root.exists() {
        return out;
    }
    for entry in walkdir::WalkDir::new(&object_root)
        .into_iter()
        .filter_map(Result::ok)
    {
        if entry.file_type().is_file()
            && let Ok(rel) = entry.path().strip_prefix(&object_root)
        {
            out.insert(rel.to_string_lossy().into_owned());
        }
    }
    out
}

#[test]
fn scan_dropped_leaves_no_staged_derivatives() {
    let _guard = TEST_SERIAL_GUARD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let _ = &*TEST_ENV;
    reset_backend_state();
    let _client = setup_image_home();

    let dir = test_image_home().join("staged_deriv");
    fs::create_dir_all(&dir).expect("create dir");
    let photo = dir.join("photo.jpg");
    snapfab::generate_batch(&[snapfab::PhotoSpec {
        output: Some(photo.to_string_lossy().into_owned()),
        format: Some("jpeg".into()),
        width: Some(8),
        height: Some(8),
        tags: None,
        exif_date: None,
        minimal: false,
    }])
    .expect("generate photo");
    assert!(photo.exists());

    let before = snapshot_object_files();

    crate::workflow::scan_gate::arm();
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let job_id = 9_003_001;
    rt.block_on(crate::tasks::queue::submit_scan(photo.clone(), job_id))
        .expect("submit scan");
    rt.block_on(async {
        tokio::time::timeout(
            std::time::Duration::from_secs(10),
            crate::workflow::scan_gate::reached(),
        )
        .await
    })
    .expect("scan must reach the post-metadata flush gate");

    fs::remove_file(&photo).expect("remove photo");

    crate::workflow::scan_gate::release();
    let cancel = std::sync::atomic::AtomicBool::new(false);
    rt.block_on(crate::tasks::queue::drain_intake(job_id, &cancel));
    rt.block_on(crate::tasks::queue::writer::barrier());
    crate::workflow::scan_gate::disarm();

    let after = snapshot_object_files();
    assert_eq!(
        before, after,
        "a skipped scan must not leave derivative files behind"
    );
}
