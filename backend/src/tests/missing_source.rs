#![cfg(test)]

//! A source that disappears before the pipeline opens it is a normal scan
//! race, not a server fault.

use crate::tests::bootstrap::{TEST_ENV, lock, reset_backend_state, test_image_home};
use std::fs;

#[test]
fn process_file_skips_a_source_that_vanished_before_open() {
    let _guard = lock();
    let _ = &*TEST_ENV;
    reset_backend_state();

    let dir = test_image_home().join("vanished_source");
    fs::create_dir_all(&dir).expect("create source dir");
    let photo = dir.join("gone.jpg");
    let _ = fs::remove_file(&photo);

    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let result = rt.block_on(crate::workflow::process_file(photo.clone()));

    fs::remove_dir_all(&dir).ok();
    reset_backend_state();

    assert!(
        result.is_ok(),
        "a vanished source must be skipped, not reported as a failure: {result:?}"
    );
}
