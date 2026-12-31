//! Intake workers and the scan-done barrier.
//!
//! Workers dequeue [`IntakeItem`]s in lane order and run each through the
//! matching pipeline: scan and watcher files through
//! `workflow::process_file`, removals through the watcher removal handler
//! plus writer barriers, expiry sweeps through the serial writer, and
//! Interactive album updates are no-ops: album aggregates are maintained by
//! deltas at write time. Completion feeds the per-job barrier in
//! [`drain_intake`]; the `barrier_*` functions are generation barriers over
//! the serial writer (see `super::writer`), keeping the same call sites and
//! the same flush→sweep→flush→drain-before-Completed order.

use super::bridge::run_io;
use super::intake::{
    IntakeItem, IntakeKind, job_progress, note_item_complete, recv_item, remove_job,
};
use crate::tasks::path_epoch;
use log::{debug, warn};

/// Test-only gate that parks every worker between dequeue and dispatch.
///
/// Lets a test observe the stored-but-not-indexed window deterministically:
/// the upload route must return without minting a row regardless of worker
/// timing, so the test holds intake, asserts the no-row state, and only then
/// releases the workers. Mirrors the `FORCE_CASCADE_PANIC` test-hook pattern
/// in `tasks/queue/writer.rs`; nothing here is compiled into release builds.
#[cfg(test)]
static HOLD_INTAKE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(test)]
static INTAKE_IN_FLIGHT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[cfg(test)]
static INTAKE_HOLD_ENTERED: tokio::sync::Notify = tokio::sync::Notify::const_new();

#[cfg(test)]
static INTAKE_HOLD_RELEASE: tokio::sync::Notify = tokio::sync::Notify::const_new();

#[cfg(test)]
static INTAKE_CANCEL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Hold every worker at the dequeue/dispatch boundary until [`release_intake`].
#[cfg(test)]
pub(crate) fn hold_intake() {
    HOLD_INTAKE.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Release held workers. Idempotent; a later reach of the gate does not park.
#[cfg(test)]
pub(crate) fn release_intake() {
    HOLD_INTAKE.store(false, std::sync::atomic::Ordering::SeqCst);
    INTAKE_HOLD_RELEASE.notify_waiters();
}

/// Cancel any worker currently parked on the intake hold: it drops its dequeued
/// item instead of dispatching it. Used by the reset fence so a parked item
/// cannot resurrect rows after the wipe. Test-only.
#[cfg(test)]
pub(crate) fn cancel_intake() {
    INTAKE_CANCEL.store(true, std::sync::atomic::Ordering::SeqCst);
    INTAKE_HOLD_RELEASE.notify_waiters();
}

/// Clear the intake cancel flag after the reset fence finishes.
#[cfg(test)]
pub(crate) fn clear_intake_cancel() {
    INTAKE_CANCEL.store(false, std::sync::atomic::Ordering::SeqCst);
}

/// Wait until at least one worker has parked on the hold.
#[cfg(test)]
pub(crate) async fn wait_until_intake_held() {
    INTAKE_HOLD_ENTERED.notified().await;
}

/// Number of intake items currently being dispatched (test-only).
#[cfg(test)]
pub(crate) fn intake_in_flight() -> usize {
    INTAKE_IN_FLIGHT.load(std::sync::atomic::Ordering::SeqCst)
}

/// Park a worker after dequeue while the test hold is set.
///
/// Returns `true` when the worker was cancelled by the reset fence and must
/// skip dispatch of its item; `false` when it was released normally.
#[cfg(test)]
async fn wait_while_intake_held() -> bool {
    if INTAKE_CANCEL.load(std::sync::atomic::Ordering::SeqCst) {
        return true;
    }
    if !HOLD_INTAKE.load(std::sync::atomic::Ordering::SeqCst) {
        return false;
    }
    INTAKE_HOLD_ENTERED.notify_one();
    loop {
        let notified = INTAKE_HOLD_RELEASE.notified();
        tokio::pin!(notified);
        notified.as_mut().enable();
        if INTAKE_CANCEL.load(std::sync::atomic::Ordering::SeqCst) {
            return true;
        }
        if !HOLD_INTAKE.load(std::sync::atomic::Ordering::SeqCst) {
            return false;
        }
        notified.await;
    }
}

/// Worker main loop: dequeue intake items until every lane closes.
pub(crate) async fn worker_loop() {
    loop {
        let Some(item) = recv_item().await else {
            return;
        };
        #[cfg(test)]
        // Count before the hold wait so a worker parked in the hold still
        // blocks the reset fence; otherwise a dequeued-but-parked item would
        // dispatch after the wipe.
        INTAKE_IN_FLIGHT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        #[cfg(test)]
        let intake_cancelled = wait_while_intake_held().await;
        #[cfg(test)]
        if intake_cancelled {
            INTAKE_IN_FLIGHT.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
            continue;
        }
        dispatch_item(item).await;
        #[cfg(test)]
        INTAKE_IN_FLIGHT.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Route one item to its pipeline.
async fn dispatch_item(item: IntakeItem) {
    debug!(
        "intake worker: {} (lane {:?}, gen {})",
        item.path.display(),
        item.priority,
        item.generation
    );
    match item.kind {
        IntakeKind::Scan { job_id } => process_scan_item(item, job_id).await,
        IntakeKind::WatcherIndex => process_watcher_index(item).await,
        IntakeKind::WatcherRemove => process_watcher_remove(item).await,
        IntakeKind::WatcherAlbumRehydrate => process_watcher_album_rehydrate(item).await,
        IntakeKind::ExpireCheck => process_expire_check().await,
        IntakeKind::InteractiveAlbum { reply, .. } => {
            // Album aggregates are maintained by deltas at write time; no
            // deferred self-update remains.
            let outcome: Result<(), anyhow::Error> = Ok(());
            if let Some(tx) = reply {
                let _ = tx.send(outcome);
            }
        }
    }
}

/// File identity captured at enqueue, for the staleness check.
fn enqueued_identity(item: &IntakeItem) -> (Option<std::time::SystemTime>, Option<u64>) {
    (item.mtime, item.len)
}

/// A newer submit for the same path supersedes this item: skip it without
/// touching the scan counters.
fn is_superseded(item: &IntakeItem) -> bool {
    path_epoch::current_generation(&item.path) != Some(item.generation)
}

/// The file changed since enqueue: skip it; a later scan picks it up. A
/// file that no longer stats is still processed so the open failure is
/// reported as a failed file, as before.
fn is_stale(item: &IntakeItem) -> bool {
    if let Ok(meta) = std::fs::metadata(&item.path) {
        let fresh = (meta.modified().ok(), Some(meta.len()));
        if fresh != enqueued_identity(item) {
            return true;
        }
    }
    false
}

/// Run one scan item and complete its share of the job barrier.
async fn process_scan_item(item: IntakeItem, job_id: u64) {
    let progress = job_progress(job_id);
    if is_superseded(&item) {
        note_item_complete(&progress);
        return;
    }
    if is_stale(&item) || path_epoch::is_busy(&item.path) {
        path_epoch::release_generation(&item.path, item.generation);
        note_item_complete(&progress);
        return;
    }

    match crate::workflow::process_file(item.path.clone()).await {
        Ok(()) => crate::tasks::actor::album_index::note_file_processed(job_id),
        Err(err) => {
            crate::error::handle_error(err);
            crate::tasks::actor::album_index::note_file_failed(
                job_id,
                Some(item.path.display().to_string()),
            );
        }
    }
    path_epoch::release_generation(&item.path, item.generation);
    note_item_complete(&progress);
}

/// The removal cleanup for `path`, shared by the watcher-remove lane and by
/// an index item that finds its path gone.
///
/// Resolves the record that owns `path`, clears its path, and hands the row
/// (and its derivatives) to the serial writer. Metadata-only: the filesystem
/// has already changed, and the sidecar is left in place for a re-created
/// media file to inherit. Shared so a removal suppressed by a newer submit
/// still happens when that submit runs and finds the path missing.
async fn apply_removal(path: std::path::PathBuf) {
    use crate::tasks::batcher::start_watcher::{RemovalAction, handle_removed_file};

    let action = match run_io({
        let path = path.clone();
        move || Ok::<_, anyhow::Error>(handle_removed_file(&path))
    })
    .await
    {
        Ok(action) => action,
        Err(err) => {
            warn!("removal handler failed for {}: {err:#}", path.display());
            None
        }
    };
    match action {
        Some(RemovalAction::Insert(data)) => {
            if let Err(err) = crate::tasks::queue::writer::submit_flush_insert(vec![data]).await {
                warn!("writer submit failed for removal: {err:#}");
            }
        }
        Some(RemovalAction::Remove(data)) => {
            if let Err(err) = crate::tasks::queue::writer::submit_flush_remove(vec![data]).await {
                warn!("writer submit failed for removal: {err:#}");
            }
        }
        None => {}
    }
}

/// Run one watcher-debounced index item. Same pipeline as the scan lane,
/// without job-barrier accounting.
///
/// When the path is gone the item performs the removal cleanup instead of
/// indexing: a newer submit can suppress the queued removal, and the cleanup
/// must not depend on which of the two runs.
async fn process_watcher_index(item: IntakeItem) {
    if is_superseded(&item) {
        return;
    }
    if is_stale(&item) || path_epoch::is_busy(&item.path) {
        path_epoch::release_generation(&item.path, item.generation);
        return;
    }
    if item.path.exists()
        && let Err(err) = crate::workflow::process_file(item.path.clone()).await
    {
        crate::error::handle_error(err);
    }
    if !item.path.exists() {
        apply_removal(item.path.clone()).await;
    }
    path_epoch::release_generation(&item.path, item.generation);
}

/// Run one watcher-observed `.albuminfo.xmp` change: re-hydrate the album row
/// for the directory from its sidecar. A newer submit for the same directory
/// supersedes this item; a held mutation lease on the directory skips it (the
/// mutation owns the row until it finishes).
async fn process_watcher_album_rehydrate(item: IntakeItem) {
    if is_superseded(&item) {
        return;
    }
    if path_epoch::is_busy(&item.path) {
        path_epoch::release_generation(&item.path, item.generation);
        return;
    }
    let dir = item.path.clone();
    match run_io(move || {
        crate::router::put::edit_album::rehydrate_dir_album(&dir)
            .map_err(|err| anyhow::anyhow!("{err}"))
    })
    .await
    {
        Ok(true) => crate::storage::tree_view::tree_changed(),
        Ok(false) => {}
        Err(err) => warn!(
            "album sidecar rehydrate failed for {}: {err:#}",
            item.path.display()
        ),
    }
    path_epoch::release_generation(&item.path, item.generation);
}

/// Run one watcher-observed removal: the shared cleanup, then the same flush +
/// update barrier the removal used to run inline.
async fn process_watcher_remove(item: IntakeItem) {
    use crate::tasks::queue::writer::barrier;

    if is_superseded(&item) {
        return;
    }
    if path_epoch::is_busy(&item.path) {
        path_epoch::release_generation(&item.path, item.generation);
        return;
    }
    apply_removal(item.path.clone()).await;
    path_epoch::release_generation(&item.path, item.generation);
    barrier().await;
}

/// Run one expiry sweep through the serial writer's ordered cascade stage
/// (which runs it on the Rayon pool — its inner `par_*` sections nest on the
/// same pool — and re-arms the looper timer once it completes).
async fn process_expire_check() {
    use crate::tasks::queue::writer::{WriteOp, barrier, submit};

    if let Err(err) = submit(WriteOp::ExpireCheck).await {
        warn!("expire check submit failed: {err:#}");
        return;
    }
    barrier().await;
}

/// Wait until every item submitted for `job_id` has completed. The walk has
/// finished submitting by the time this runs, so the submitted count is
/// final; each completion stores a [`Notify`](tokio::sync::Notify) permit,
/// so no wakeup is lost between the count check and the wait.
pub async fn drain_intake(job_id: u64, cancel: &std::sync::atomic::AtomicBool) {
    if super::intake::is_shutting_down() {
        remove_job(job_id);
        return;
    }
    let progress = job_progress(job_id);
    loop {
        let (submitted, completed) = progress.counts();
        if completed >= submitted {
            break;
        }
        tokio::select! {
            () = progress.wait_for_completion() => {}
            () = super::intake::wait_for_job_cancel(cancel) => {
                remove_job(job_id);
                return;
            }
        }
    }
    remove_job(job_id);
}
