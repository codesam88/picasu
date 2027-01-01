//! Test-only pause between an album reindex's sidecar read and its write.
//!
//! Mirrors `workflow::scan_gate` but for the synchronous `reindex_dir_album`
//! path. The pause is invoked from sync code, so it blocks the calling thread
//! on a condvar; `reached` is exposed as an async `Notify` so tests can await
//! it from a tokio runtime just like the scan gate.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};
use tokio::sync::Notify;

static ARMED: AtomicBool = AtomicBool::new(false);
static REACHED: Notify = Notify::const_new();
static RELEASE_STATE: Mutex<bool> = Mutex::new(false);
static RELEASE_COND: Condvar = Condvar::new();

#[allow(dead_code)]
pub(crate) fn arm() {
    ARMED.store(true, Ordering::SeqCst);
}

#[allow(dead_code)]
pub(crate) fn disarm() {
    ARMED.store(false, Ordering::SeqCst);
    release();
}

#[allow(dead_code)]
pub(crate) fn release() {
    let mut guard = RELEASE_STATE.lock().expect("release state lock");
    *guard = true;
    RELEASE_COND.notify_all();
}

#[allow(dead_code)]
pub(crate) async fn reached() {
    REACHED.notified().await;
}

#[allow(dead_code)]
pub(crate) fn pause() {
    if !ARMED.load(Ordering::SeqCst) {
        return;
    }
    REACHED.notify_one();
    let mut guard = RELEASE_STATE.lock().expect("release state lock");
    while !*guard {
        guard = RELEASE_COND.wait(guard).expect("release condvar");
    }
    *guard = false;
}
