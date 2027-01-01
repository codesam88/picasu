use crate::error::handle_error;
use crate::model::abstract_data::AbstractData;
use crate::model::media::{MediaOutcome, classify_media_file, is_valid_media_file};
use crate::storage::files::get_resolved_image_home;
use crate::storage::files::get_resolved_users_home;
use crate::tasks::queue::{
    submit_watcher_album_reindex, submit_watcher_index, submit_watcher_remove,
};
use crate::tasks::runtime::spawn;
use anyhow::Result;
use log::{debug, error, info, warn};
use mini_executor::BatchTask;
use notify::event::{ModifyKind, RenameMode};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::{
        LazyLock, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};
use tokio::time::{Duration, sleep};
use walkdir::WalkDir;

static IS_WATCHING: AtomicBool = AtomicBool::new(false);

static WATCHER_HANDLE: LazyLock<Mutex<Option<RecommendedWatcher>>> =
    LazyLock::new(|| Mutex::new(None));

/// The last trigger time for each path
static DEBOUNCE_POOL: LazyLock<Mutex<HashMap<PathBuf, Instant>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// A pending `From` table entry: the paths carried by the `From` event plus
/// the instant it was recorded.
type PendingFromEntry = (Vec<PathBuf>, Instant);

/// Pending `RenameMode::From` events that arrived with a notify tracker
/// cookie, awaiting their `RenameMode::To` pair. Best-effort only: a rewrite
/// here can race a queued removal for the same paths, and removals skip
/// leased paths, so identity preservation across a split rename is not
/// guaranteed under concurrent mutation. Entries older than ~2s are evicted
/// when new events are processed; the table is discarded on shutdown.
static PENDING_FROM: LazyLock<Mutex<HashMap<usize, PendingFromEntry>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub struct StartWatcherTask;

impl BatchTask for StartWatcherTask {
    fn batch_run(_: Vec<Self>) -> impl std::future::Future<Output = ()> + Send {
        if let Err(e) = start_watcher_task_internal() {
            handle_error(e);
        }
        std::future::ready(())
    }
}

/// Stop watching. Dropping the notify watcher ends its event thread; any
/// debounce task already in flight is rejected by the intake shutdown gate.
pub(crate) fn stop_watcher() {
    *WATCHER_HANDLE.lock().expect("lock poisoned") = None;
    IS_WATCHING.store(false, Ordering::SeqCst);
    if let Ok(mut guard) = PENDING_FROM.lock() {
        guard.clear();
    }
}

/// Reload watcher with the new path from config
pub fn reload_watcher() {
    if crate::tasks::queue::is_shutting_down() {
        // Shutdown is in progress: do not drop/recreate the watcher (it is
        // already stopped) and never resurrect a live watcher mid-drain.
        return;
    }

    info!("Reloading watcher...");

    {
        let mut guard = WATCHER_HANDLE.lock().expect("lock poisoned");
        *guard = None; // Drop old watcher
    }

    // Reset the flag so we can start again
    IS_WATCHING.store(false, Ordering::SeqCst);
    if let Ok(mut guard) = PENDING_FROM.lock() {
        guard.clear();
    }

    if let Err(e) = start_watcher_task_internal() {
        error!("Failed to reload watcher: {e}");
    }
}

fn start_watcher_task_internal() -> Result<()> {
    // Refuse to start (or restart) a watcher while shutting down: a detached
    // startup task or in-flight reload must not resurrect a live watcher
    // mid-drain.
    if crate::tasks::queue::is_shutting_down() {
        IS_WATCHING.store(false, Ordering::SeqCst);
        return Ok(());
    }

    // Fast-path: already running.
    if IS_WATCHING.swap(true, Ordering::SeqCst) {
        return Ok(());
    }

    let (fs_notify_watcher_enabled, raw_image_path, raw_users_path) = {
        let cfg = crate::model::config::with_config(crate::model::config::AppConfig::clone);
        (
            cfg.fs_notify_watcher,
            cfg.image_home.clone(),
            cfg.users_home.clone(),
        )
    };

    if !fs_notify_watcher_enabled {
        info!("fs_notify_watcher disabled — skipping filesystem watcher");
        IS_WATCHING.store(false, Ordering::SeqCst);
        return Ok(());
    }

    let Some(raw_image_path) = raw_image_path else {
        warn!("No path to watch");
        IS_WATCHING.store(false, Ordering::SeqCst);
        return Ok(());
    };

    // Path is already absolute from config
    let image_path = raw_image_path;

    // Build the watcher.
    let mut watcher = new_watcher(image_path.clone(), raw_users_path.clone())?;
    if image_path.exists() {
        watcher
            .watch(&image_path, RecursiveMode::Recursive)
            .map_err(|e| anyhow::anyhow!("Failed to watch path {}: {e}", image_path.display()))?;
        info!("Watching path {}", image_path.display());
    } else {
        error!("Path not found, skipped: {}", image_path.display());
    }

    if let Some(users_path) = raw_users_path
        && users_path.exists()
    {
        watcher
            .watch(&users_path, RecursiveMode::Recursive)
            .map_err(|e| anyhow::anyhow!("Failed to watch path {}: {e}", users_path.display()))?;
        info!("Watching path {}", users_path.display());
    }

    // Store it globally to keep it alive.
    *WATCHER_HANDLE.lock().expect("lock poisoned") = Some(watcher);
    Ok(())
}

fn submit_to_debounce_pool(path: PathBuf) {
    let now = Instant::now();

    {
        let mut pool = DEBOUNCE_POOL.lock().expect("lock poisoned");
        pool.insert(path.clone(), now);
    }

    // Start a task to check after 1 second (running on the shared runtime)
    spawn(async move {
        sleep(Duration::from_secs(1)).await;

        // Check if there are any events for the same path within this 1 second (i.e., whether the last time is still now)
        let should_run = {
            let mut pool = DEBOUNCE_POOL.lock().expect("lock poisoned");
            match pool.get(&path).copied() {
                Some(last) if last == now => {
                    // Not updated, remove and execute
                    pool.remove(&path);
                    true
                }
                _ => false, // There are later events or it has been removed, abandon this time
            }
        };

        let watcher_still_enabled = crate::model::config::with_config(|c| c.fs_notify_watcher);

        let under_root = get_resolved_image_home().is_some_and(|r| path.starts_with(&r))
            || get_resolved_users_home().is_some_and(|r| path.starts_with(&r));

        if should_run && watcher_still_enabled && under_root {
            if path.is_dir() {
                if let Err(e) = submit_watcher_album_reindex(path).await {
                    handle_error(e);
                }
            } else {
                match classify_media_file(&path) {
                    MediaOutcome::Index => {
                        if let Err(e) = submit_watcher_index(path).await {
                            handle_error(e);
                        }
                    }
                    MediaOutcome::Skip(reason) => {
                        debug!("Ignoring unrecognized file {}: {reason:?}", path.display());
                    }
                }
            }
        }
    });
}

/// Whether `path` is an album metadata sidecar describing its parent
/// directory.
fn is_album_sidecar(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case(".albuminfo.xmp"))
}

/// Whether `path` is a per-asset `.xmp` sidecar (not the album's
/// `.albuminfo.xmp`, which describes a directory rather than one asset).
fn is_asset_sidecar(path: &Path) -> bool {
    let is_xmp = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("xmp"));
    is_xmp && !is_album_sidecar(path)
}

/// The media file a `.xmp` sidecar describes: the same stem with a supported
/// media extension in the same directory. `None` when the sidecar has no
/// sibling media (an orphan, which the index/sweep surfaces).
fn sibling_media(sidecar: &Path) -> Option<PathBuf> {
    let parent = sidecar.parent()?;
    let stem = sidecar.file_stem()?;
    std::fs::read_dir(parent)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .find(|path| path.file_stem().is_some_and(|s| s == stem) && is_valid_media_file(path))
}

/// A sidecar create/modify/remove is metadata for its sibling media file:
/// reindex that media so the sidecar is adopted or dropped, debounced like a
/// media event.
fn submit_sibling_media_index(sidecar: &Path) {
    if let Some(media) = sibling_media(sidecar) {
        submit_to_debounce_pool(media);
    }
}

/// An `.albuminfo.xmp` create/modify/remove is metadata for its parent
/// directory's album: reindex that album's row, debounced like a media
/// event.
fn submit_album_sidecar_reindex(sidecar: &Path) {
    if let Some(parent) = sidecar.parent() {
        submit_to_debounce_pool(parent.to_path_buf());
    }
}

/// Handle an external file removal: find the DB record that owns `path`,
/// clear the record's path, and if no path remains remove the
/// record + thumbnail.
fn submit_removal_to_watcher(path: PathBuf) {
    spawn(async move {
        // The worker checks the path lease and generation before pruning, so
        // an API move/delete echo cannot remove a row the request still owns.
        if let Err(e) = submit_watcher_remove(path).await {
            warn!("removal submit failed: {e:#}");
        }
    });
}

/// What a watcher-observed removal resolves to. The caller submits the
/// record to the serial writer; this function performs no DB writes itself
/// so the writer stays the sole background `TREE` write path.
pub(crate) enum RemovalAction {
    /// The record keeps a path (multi-file asset lost one file): re-insert.
    Insert(AbstractData),
    /// The record lost its last path: remove the record.
    Remove(AbstractData),
}

/// Handle an external file removal: find the DB record that owns `path`,
/// clear the record's path, and report whether the record (and its
/// thumbnail) survives or must be removed.
#[quint::event("FS_DELETE")]
#[quint::operation("OP-12")]
pub(crate) fn handle_removed_file(removed: &Path) -> Option<RemovalAction> {
    use crate::process::path::clear_asset_path;

    // Scan in-memory tree to find the record that owns this path.
    let matching: Option<AbstractData> = {
        // Short watcher-side scan on the blocking pool; no Rayon work is
        // nested while the guard is held.
        let tree = crate::storage::db::snapshot_tree();
        tree.iter()
            .find(|dt| {
                dt.abstract_data
                    .absolute_source_path()
                    .is_some_and(|path| path == removed)
            })
            .map(|dt| dt.abstract_data.clone())
    };

    let Some(mut abstract_data) = matching else {
        return None; // Unknown file, nothing to do.
    };

    // Metadata-only: clear the record's path and let the serial writer drop
    // the row and its derivatives. The sidecar is left for a re-created media
    // file to inherit.
    let original_entry = abstract_data.path().cloned();
    let has_path = clear_asset_path(&mut abstract_data, removed);

    if has_path {
        Some(RemovalAction::Insert(abstract_data))
    } else {
        // Restore the removed path so the serial writer resolves the row by
        // its exact path instead of falling into the empty-path hash-group
        // reap (which is root-blind and could prune siblings).
        if let Some(slot) = abstract_data.path_mut() {
            *slot = original_entry;
        }
        Some(RemovalAction::Remove(abstract_data))
    }
}

/// Map a set of watcher-observed paths to a scan-root selector for a full
/// rescan: `"global"` when every path is under the image root, `"personal"`
/// when every path is under the users root, and `"auto"` (both roots) for a
/// mixed or unknown set.
pub(crate) fn rescan_mode_for(
    paths: &[PathBuf],
    image_root: &Path,
    users_root: Option<&Path>,
) -> &'static str {
    if paths.is_empty() {
        return "auto";
    }
    let mut all_image = true;
    let mut all_users = true;
    for path in paths {
        let under_image = path.starts_with(image_root);
        let under_users = users_root.is_some_and(|r| path.starts_with(r));
        if !under_image {
            all_image = false;
        }
        if !under_users {
            all_users = false;
        }
        if !all_image && !all_users {
            return "auto";
        }
    }
    if all_image {
        "global"
    } else if all_users {
        "personal"
    } else {
        "auto"
    }
}

fn new_watcher(image_root: PathBuf, users_root: Option<PathBuf>) -> Result<RecommendedWatcher> {
    notify::recommended_watcher(move |result: Result<Event, notify::Error>| match result {
        Ok(event) => handle_event(event, &image_root, users_root.as_deref()),
        Err(err) => {
            handle_error(anyhow::anyhow!("Watch error: {err:#?}"));
        }
    })
    .map_err(|e| anyhow::anyhow!("Failed to create watcher: {e}"))
}

/// Pure mapping of a watcher event to (old path, new path) for renames.
///
/// Returns `Some` only for the rename modes that carry a known direction;
/// other events yield `(None, None)` so callers fall back to the generic
/// modify handling.
pub(crate) fn rename_paths(event: &Event) -> (Option<PathBuf>, Option<PathBuf>) {
    match event.kind {
        EventKind::Modify(ModifyKind::Name(RenameMode::Both)) => {
            let mut it = event.paths.iter();
            (it.next().cloned(), it.next().cloned())
        }
        EventKind::Modify(ModifyKind::Name(RenameMode::From)) => {
            (event.paths.first().cloned(), None)
        }
        EventKind::Modify(ModifyKind::Name(RenameMode::To)) => (None, event.paths.first().cloned()),
        _ => (None, None),
    }
}

/// Drain pending `From` entries that are older than ~2s, returning their
/// carried paths. Expired entries are processed here through the same
/// unpaired-`From` removal logic so their removals are not lost.
pub(crate) fn drain_expired_pending_from(now: Instant) -> Vec<Vec<PathBuf>> {
    let expired = {
        let Ok(mut guard) = PENDING_FROM.lock() else {
            return Vec::new();
        };
        let mut expired: Vec<Vec<PathBuf>> = Vec::new();
        guard.retain(|_, (paths, ts)| {
            if now.duration_since(*ts) < Duration::from_secs(2) {
                true
            } else {
                expired.push(paths.clone());
                false
            }
        });
        expired
    };
    // Process expired entries through the unpaired-From removal path so
    // their dir-aware removals are submitted instead of being dropped.
    for paths in &expired {
        handle_unpaired_from(paths);
    }
    expired
}

/// Unpaired `From` handling: dir-aware removals for paths with descendant
/// rows, plain removal for single media files.
fn handle_unpaired_from(paths: &[PathBuf]) {
    for path in paths {
        let old_str = path.to_string_lossy();
        let rows =
            crate::storage::asset_store::list_asset_paths_under(&old_str).unwrap_or_default();
        let has_descendants = rows.iter().any(|(p, _)| p.as_str() != old_str.as_ref());
        if !rows.is_empty() && has_descendants {
            let old = path.clone();
            spawn(async move {
                let _lease = crate::tasks::path_epoch::lease_subtree(old.clone());
                let rows =
                    crate::storage::asset_store::list_asset_paths_under(&old.to_string_lossy())
                        .unwrap_or_default();
                for (p, _) in rows {
                    submit_removal_to_watcher(PathBuf::from(p));
                }
            });
        } else if is_valid_media_file(path) {
            submit_removal_to_watcher(path.clone());
        }
    }
}

/// Shared paired-rename handling: directory rewrite when the destination is a
/// directory, otherwise old-path removal plus new-path index submission.
pub(crate) fn handle_paired_rename(old: Option<PathBuf>, new: Option<PathBuf>) {
    if let (Some(old), Some(new)) = (&old, &new)
        && new.is_dir()
    {
        let old = old.clone();
        let new = new.clone();
        spawn(async move {
            let result = tokio::task::spawn_blocking(move || {
                let _lease = crate::tasks::path_epoch::lease_subtree(old.clone());
                let _new_lease = crate::tasks::path_epoch::lease_subtree(new.clone());
                crate::process::dir_album::rewrite_dir_album_cache_prefix(&old, &new);
                crate::router::put::assign_album::update_asset_tables_after_dir_move(&old, &new)
                    .map_err(|e| anyhow::anyhow!("{e}"))?;
                crate::storage::tree_view::mark_tree_dirty();
                Ok::<(), anyhow::Error>(())
            })
            .await;
            match result {
                Ok(Ok(())) => {}
                Ok(Err(e)) => {
                    warn!("directory rename row rewrite failed: {e:#}");
                }
                Err(e) => warn!("directory rename task panicked: {e}"),
            }
        });
    } else {
        if let Some(old) = old {
            if is_valid_media_file(&old) {
                submit_removal_to_watcher(old);
            } else if is_album_sidecar(&old) {
                submit_album_sidecar_reindex(&old);
            }
        }
        if let Some(new) = new {
            if is_valid_media_file(&new) {
                submit_to_debounce_pool(new);
            } else if is_album_sidecar(&new) {
                submit_album_sidecar_reindex(&new);
            }
        }
    }
}

/// Register externally created/moved directories (including empty ones) as
/// dir-albums without waiting for a full rescan. Directories are processed
/// parent-first so nested albums find their parent already registered.
fn register_created_dirs(dirs: Vec<PathBuf>) {
    if dirs.is_empty() {
        return;
    }
    let mut unique: Vec<PathBuf> = dirs
        .into_iter()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    unique.sort_by_key(|p| p.components().count());

    let image_root = get_resolved_image_home();
    let users_root = get_resolved_users_home();

    spawn(async move {
        for dir in unique {
            if image_root.as_ref() == Some(&dir) || users_root.as_ref() == Some(&dir) {
                continue;
            }
            let under_image = image_root.as_ref().is_some_and(|r| dir.starts_with(r));
            let under_users = users_root.as_ref().is_some_and(|r| dir.starts_with(r));
            if !under_image && !under_users {
                continue;
            }
            let dc = dir.clone();
            if let Err(e) = tokio::task::spawn_blocking(move || {
                crate::process::dir_album::get_or_create_dir_album(dc)
            })
            .await
            .unwrap_or_else(|e| Err(anyhow::anyhow!("{e}")))
            {
                warn!("dir album registration failed for {}: {e:#}", dir.display());
            }
        }
    });
}

#[allow(clippy::too_many_lines)]
pub(crate) fn handle_event(event: Event, image_root: &Path, users_root: Option<&Path>) {
    // Overflow / rescan: a backend may have missed events, so force a
    // full rescan of the affected root instead of reacting to the
    // (possibly incomplete) event stream.
    if event.need_rescan() {
        let mode = rescan_mode_for(&event.paths, image_root, users_root);
        if let Err(e) =
            crate::tasks::actor::album_index::index_album_with_root("/", false, Some(mode))
        {
            if e.kind == crate::error::ErrorKind::Conflict {
                debug!("rescan submit skipped (index already running): {e}");
            } else {
                warn!("rescan submit failed for root mode {mode}: {e:#}");
            }
        } else {
            info!("submitted full rescan ({mode}) after watcher overflow/rescan");
        }
    }

    drain_expired_pending_from(Instant::now());

    match event.kind {
        EventKind::Create(_) => {
            let mut path_list: HashSet<PathBuf> = HashSet::new();
            let mut dir_list: Vec<PathBuf> = Vec::new();

            for path in event.paths {
                if path.is_file() {
                    path_list.insert(path);
                } else if path.is_dir() {
                    for dir_entry in WalkDir::new(&path)
                        .into_iter()
                        .filter_map(std::result::Result::ok)
                    {
                        if dir_entry.file_type().is_file() {
                            path_list.insert(dir_entry.into_path());
                        } else if dir_entry.file_type().is_dir() {
                            dir_list.push(dir_entry.into_path());
                        }
                    }
                }
            }

            for path in path_list {
                if is_valid_media_file(&path) {
                    submit_to_debounce_pool(path);
                } else if is_album_sidecar(&path) {
                    submit_album_sidecar_reindex(&path);
                } else if is_asset_sidecar(&path) {
                    submit_sibling_media_index(&path);
                }
            }

            // Register externally created directories (including empty ones) as
            // dir-albums, parent-first, so they show up without a full rescan.
            register_created_dirs(dir_list);
        }

        EventKind::Modify(ModifyKind::Name(RenameMode::Both)) => {
            // notify delivers (from, to) in this order.
            let (old, new) = rename_paths(&event);
            handle_paired_rename(old, new);
        }

        EventKind::Modify(ModifyKind::Name(RenameMode::From)) => {
            if let Some(cookie) = event.tracker() {
                // Paired fast path: wait for the matching `To` event.
                let mut guard = PENDING_FROM.lock().expect("lock poisoned");
                guard.insert(cookie, (event.paths.clone(), Instant::now()));
            } else {
                // Unpaired: process immediately, dir-aware via DB state.
                handle_unpaired_from(&event.paths);
            }
        }

        EventKind::Modify(ModifyKind::Name(RenameMode::To)) => {
            // Try pairing with a pending `From`.
            let cookie = event.tracker();
            let mut paired = false;
            if let Some(c) = cookie {
                let pending = {
                    let mut guard = PENDING_FROM.lock().expect("lock poisoned");
                    guard.remove(&c)
                };
                if let Some((old_paths, ts)) = pending
                    && ts.elapsed() < Duration::from_secs(2)
                {
                    paired = true;
                    let old = old_paths.first().cloned();
                    let new = event.paths.first().cloned();
                    if let (Some(old), Some(new)) = (old, new) {
                        handle_paired_rename(Some(old), Some(new));
                    }
                }
            }

            if !paired {
                // Unpaired: dir-aware walk mirroring the Create arm.
                let mut dir_list: Vec<PathBuf> = Vec::new();
                for path in &event.paths {
                    if path.is_dir() {
                        let mut path_list: HashSet<PathBuf> = HashSet::new();
                        for dir_entry in WalkDir::new(path)
                            .into_iter()
                            .filter_map(std::result::Result::ok)
                        {
                            if dir_entry.file_type().is_file() {
                                path_list.insert(dir_entry.into_path());
                            } else if dir_entry.file_type().is_dir() {
                                dir_list.push(dir_entry.into_path());
                            }
                        }
                        for p in path_list {
                            if is_valid_media_file(&p) {
                                submit_to_debounce_pool(p);
                            } else if is_album_sidecar(&p) {
                                submit_album_sidecar_reindex(&p);
                            } else if is_asset_sidecar(&p) {
                                submit_sibling_media_index(&p);
                            }
                        }
                    } else if is_valid_media_file(path) {
                        submit_to_debounce_pool(path.clone());
                    } else if is_album_sidecar(path) {
                        submit_album_sidecar_reindex(path);
                    } else if is_asset_sidecar(path) {
                        submit_sibling_media_index(path);
                    }
                }
                register_created_dirs(dir_list);
            }
        }

        EventKind::Modify(_) => {
            let mut path_list: HashSet<PathBuf> = HashSet::new();

            for path in event.paths {
                if path.is_file() {
                    path_list.insert(path);
                }
            }

            for path in path_list {
                if is_valid_media_file(&path) {
                    submit_to_debounce_pool(path);
                } else if is_album_sidecar(&path) {
                    submit_album_sidecar_reindex(&path);
                } else if is_asset_sidecar(&path) {
                    submit_sibling_media_index(&path);
                }
            }
        }

        EventKind::Remove(_) => {
            for path in event.paths {
                if is_valid_media_file(&path) {
                    submit_removal_to_watcher(path);
                } else if is_album_sidecar(&path) {
                    submit_album_sidecar_reindex(&path);
                } else if is_asset_sidecar(&path) {
                    submit_sibling_media_index(&path);
                }
            }
        }

        _ => { /* ignore other kinds */ }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::actor::album_index::{AlbumIndexState, album_index_status};
    use notify::event::Flag;
    use std::time::{Duration, Instant};

    #[test]
    fn rescan_event_submits_a_scan() {
        let _guard = crate::tests::bootstrap::lock();
        let _client = crate::tests::bootstrap::setup_image_home();
        let image_home = crate::tests::bootstrap::test_image_home();
        let event = Event::new(EventKind::Other)
            .set_flag(Flag::Rescan)
            .add_path(image_home.join("a.jpg"));

        handle_event(event, &image_home, None);

        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let status = album_index_status();
            if !matches!(status.state, AlbumIndexState::Running) {
                assert!(
                    matches!(status.state, AlbumIndexState::Completed),
                    "rescan state: {:?}",
                    status.state
                );
                break;
            }
            assert!(
                Instant::now() <= deadline,
                "rescan did not complete within 30s"
            );
            std::thread::sleep(Duration::from_millis(50));
        }

        crate::tests::bootstrap::reset_backend_state();
    }

    #[test]
    fn rescan_mode_image_path_is_global() {
        let image_root = PathBuf::from("/data/images");
        let users_root = Some(PathBuf::from("/data/users"));
        let event = Event::new(EventKind::Other)
            .set_flag(Flag::Rescan)
            .add_path(image_root.join("a.jpg"));
        assert_eq!(
            rescan_mode_for(&event.paths, &image_root, users_root.as_deref()),
            "global"
        );
    }

    #[test]
    fn rescan_mode_users_path_is_personal() {
        let image_root = PathBuf::from("/data/images");
        let users_root = Some(PathBuf::from("/data/users"));
        let event = Event::new(EventKind::Other)
            .set_flag(Flag::Rescan)
            .add_path(users_root.as_deref().expect("users root").join("u/a.jpg"));
        assert_eq!(
            rescan_mode_for(&event.paths, &image_root, users_root.as_deref()),
            "personal"
        );
    }

    #[test]
    fn rescan_mode_mixed_or_unknown_is_auto() {
        let image_root = PathBuf::from("/data/images");
        let users_root = Some(PathBuf::from("/data/users"));
        let event = Event::new(EventKind::Other)
            .set_flag(Flag::Rescan)
            .add_path(image_root.join("a.jpg"))
            .add_path(users_root.as_deref().expect("users root").join("u/b.jpg"));
        assert_eq!(
            rescan_mode_for(&event.paths, &image_root, users_root.as_deref()),
            "auto"
        );

        let event2 = Event::new(EventKind::Other)
            .set_flag(Flag::Rescan)
            .add_path(PathBuf::from("/tmp/other.jpg"));
        assert_eq!(
            rescan_mode_for(&event2.paths, &image_root, users_root.as_deref()),
            "auto"
        );
    }
    #[test]
    fn rename_paths_both_returns_old_and_new() {
        let old = PathBuf::from("/tmp/a.jpg");
        let new = PathBuf::from("/tmp/b.jpg");
        let event = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::Both)))
            .add_path(old.clone())
            .add_path(new.clone());
        assert_eq!(rename_paths(&event), (Some(old), Some(new)));
    }

    #[test]
    fn rename_paths_from_returns_old_only() {
        let old = PathBuf::from("/tmp/a.jpg");
        let event =
            Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::From))).add_path(old.clone());
        assert_eq!(rename_paths(&event), (Some(old), None));
    }

    #[test]
    fn rename_paths_to_returns_new_only() {
        let new = PathBuf::from("/tmp/b.jpg");
        let event =
            Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::To))).add_path(new.clone());
        assert_eq!(rename_paths(&event), (None, Some(new)));
    }

    #[test]
    fn rename_paths_other_returns_none() {
        let event = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::Any)))
            .add_path(PathBuf::from("/tmp/a.jpg"));
        assert_eq!(rename_paths(&event), (None, None));
    }

    #[allow(clippy::items_after_statements)]
    fn clear_asset_tables() {
        use crate::storage::db::{ASSET_BY_ID, ASSET_BY_PATH};
        use redb::ReadableTable;
        let txn = crate::storage::db::TREE
            .in_disk
            .begin_write()
            .expect("begin write for clear");
        for table_def in [ASSET_BY_PATH, ASSET_BY_ID] {
            {
                let t = txn.open_table(table_def).expect("open table for clear");
                let keys: Vec<String> = t
                    .iter()
                    .expect("iterate")
                    .filter_map(|r| r.ok().map(|(k, _)| k.value().to_string()))
                    .collect();
                drop(t);
                let mut t = txn.open_table(table_def).expect("reopen table for clear");
                for key in &keys {
                    t.remove(key.as_str()).expect("remove key");
                }
            }
        }
        txn.commit().expect("commit clear");
    }

    #[test]
    #[allow(clippy::items_after_statements)]
    fn split_dir_rename_moves_descendant_rows() {
        let _guard = crate::tests::bootstrap::lock();
        let _ = &*crate::tests::bootstrap::TEST_ENV;
        let _client = crate::tests::bootstrap::setup_image_home();
        clear_asset_tables();

        use crate::model::asset::{AssetKind, AssetRecord};
        use crate::storage::asset_store;
        let image_home = crate::tests::bootstrap::test_image_home();
        let old_dir = image_home.join("split_old_dir");
        let new_dir = image_home.join("split_new_dir");
        std::fs::create_dir_all(&new_dir).expect("create new dir");

        let record = AssetRecord::new_media(
            AssetKind::Image,
            crate::storage::asset_path::AssetLocation::from_absolute(&old_dir.join("photo.jpg"))
                .expect("old location"),
            None,
            10,
            "jpg".into(),
            0,
        );
        let id = record.asset_id;
        asset_store::insert_asset(&record).expect("insert test asset");

        // Paired split events with a shared tracker cookie.
        let from_event = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::From)))
            .set_tracker(777)
            .add_path(old_dir.clone());
        handle_event(
            from_event,
            &crate::tests::bootstrap::test_image_home(),
            None,
        );

        let to_event = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::To)))
            .set_tracker(777)
            .add_path(new_dir.clone());
        handle_event(to_event, &crate::tests::bootstrap::test_image_home(), None);

        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let old_rows =
                asset_store::list_asset_paths_under(&old_dir.to_string_lossy()).unwrap_or_default();
            let new_rows =
                asset_store::list_asset_paths_under(&new_dir.to_string_lossy()).unwrap_or_default();
            if old_rows.is_empty() && new_rows.iter().any(|(_, aid)| *aid == id) {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "rows did not move: old={old_rows:?} new={new_rows:?}"
            );
            std::thread::sleep(Duration::from_millis(50));
        }

        clear_asset_tables();
    }

    #[test]
    #[allow(clippy::items_after_statements)]
    fn unpaired_to_walks_directory_and_indexes_files() {
        let _guard = crate::tests::bootstrap::lock();
        let _client = crate::tests::bootstrap::setup_image_home();
        let image_home = crate::tests::bootstrap::test_image_home();

        let dir = image_home.join("walkdir_to");
        std::fs::create_dir_all(&dir).expect("create dir");
        use snapfab::test_image::{PhotoSpec, generate_batch};
        let photo = dir.join("pic.jpg");
        generate_batch(&[PhotoSpec {
            output: Some(photo.to_string_lossy().to_string()),
            format: Some("jpeg".into()),
            width: Some(4),
            height: Some(4),
            tags: None,
            exif_date: None,
            minimal: false,
        }])
        .expect("generate test photo");

        let event =
            Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::To))).add_path(dir.clone());
        handle_event(event, &image_home, None);

        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            let rows = crate::storage::asset_store::list_asset_paths_under(&dir.to_string_lossy())
                .unwrap_or_default();
            if !rows.is_empty() {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "no index row appeared under {}",
                dir.display()
            );
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    #[test]
    #[allow(clippy::items_after_statements)]
    fn create_event_registers_empty_directory() {
        let _guard = crate::tests::bootstrap::lock();
        let _client = crate::tests::bootstrap::setup_image_home();
        let image_home = crate::tests::bootstrap::test_image_home();

        let dir = image_home.join("empty_created");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create dir");

        let event =
            Event::new(EventKind::Create(notify::event::CreateKind::Any)).add_path(dir.clone());
        handle_event(event, &image_home, None);

        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if crate::process::dir_album::get_album_id_for_dir(&dir).is_some() {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "empty dir not registered: {}",
                dir.display()
            );
            std::thread::sleep(Duration::from_millis(50));
        }

        std::fs::remove_dir_all(&dir).ok();
        crate::tests::bootstrap::reset_backend_state();
    }

    #[test]
    #[allow(clippy::items_after_statements)]
    fn expired_pending_from_drains_removals() {
        let _guard = crate::tests::bootstrap::lock();
        let _ = &*crate::tests::bootstrap::TEST_ENV;
        let _client = crate::tests::bootstrap::setup_image_home();
        clear_asset_tables();

        use crate::model::asset::{AssetKind, AssetRecord};
        use crate::storage::asset_store;
        let image_home = crate::tests::bootstrap::test_image_home();
        let old_dir = image_home.join("expired_pending_dir");
        let hash = arrayvec::ArrayString::<64>::from("testhash").expect("valid hash");
        let record = AssetRecord::new_media(
            AssetKind::Image,
            crate::storage::asset_path::AssetLocation::from_absolute(&old_dir.join("photo.jpg"))
                .expect("old location"),
            Some(hash),
            10,
            "jpg".into(),
            0,
        );
        let id = record.asset_id;
        asset_store::insert_asset(&record).expect("insert test asset");

        // Pending From with a cookie; no matching To ever arrives.
        let from_event = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::From)))
            .set_tracker(999)
            .add_path(old_dir.clone());
        handle_event(
            from_event,
            &crate::tests::bootstrap::test_image_home(),
            None,
        );

        // Drain as if ~3s later: expired entry must be returned and processed.
        let expired = drain_expired_pending_from(Instant::now() + Duration::from_secs(3));
        assert!(
            expired.iter().any(|paths| paths == &vec![old_dir.clone()]),
            "expired pending from not drained: {expired:?}"
        );

        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let old_rows =
                asset_store::list_asset_paths_under(&old_dir.to_string_lossy()).unwrap_or_default();
            if old_rows.is_empty() {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "expired pending from did not remove rows: {old_rows:?}"
            );
            std::thread::sleep(Duration::from_millis(50));
        }

        // Row is gone entirely.
        assert!(
            !asset_store::list_asset_paths_under(&old_dir.to_string_lossy())
                .unwrap_or_default()
                .iter()
                .any(|(_, aid)| *aid == id)
        );

        clear_asset_tables();
    }

    #[test]
    #[allow(clippy::items_after_statements)]
    fn handle_removed_file_leaves_the_sidecar() {
        let _guard = crate::tests::bootstrap::lock();
        let _ = &*crate::tests::bootstrap::TEST_ENV;
        let _client = crate::tests::bootstrap::setup_image_home();
        clear_asset_tables();

        use crate::model::asset::{AssetKind, AssetRecord};
        use crate::storage::asset_store;
        let image_home = crate::tests::bootstrap::test_image_home();
        let path = image_home.join("removed.jpg");
        std::fs::write(&path, b"jpg").expect("write media file");
        let sidecar = image_home.join("removed.xmp");
        std::fs::write(&sidecar, b"<x:xmpmeta/>").expect("write sidecar");

        let record = AssetRecord::new_media(
            AssetKind::Image,
            crate::storage::asset_path::AssetLocation::from_absolute(&path).expect("location"),
            None,
            10,
            "jpg".into(),
            0,
        );
        asset_store::insert_asset(&record).expect("insert test asset");
        crate::storage::tree_view::mark_tree_dirty();

        // The external delete removed the media but left the sidecar behind.
        std::fs::remove_file(&path).expect("remove media");
        assert!(!path.exists(), "media must be gone before the removal");

        assert!(
            matches!(handle_removed_file(&path), Some(RemovalAction::Remove(_))),
            "the last path gone must resolve to a row removal"
        );
        assert!(
            sidecar.exists(),
            "the sidecar must survive: a re-created media file inherits it"
        );

        clear_asset_tables();
    }

    #[test]
    #[allow(clippy::items_after_statements)]
    fn handle_removed_file_does_not_delete_a_live_media_file() {
        let _guard = crate::tests::bootstrap::lock();
        let _ = &*crate::tests::bootstrap::TEST_ENV;
        let _client = crate::tests::bootstrap::setup_image_home();
        clear_asset_tables();

        use crate::model::asset::{AssetKind, AssetRecord};
        use crate::storage::asset_store;
        let image_home = crate::tests::bootstrap::test_image_home();
        let path = image_home.join("recreated.jpg");
        std::fs::write(&path, b"jpg").expect("write media file");

        let record = AssetRecord::new_media(
            AssetKind::Image,
            crate::storage::asset_path::AssetLocation::from_absolute(&path).expect("location"),
            None,
            10,
            "jpg".into(),
            0,
        );
        asset_store::insert_asset(&record).expect("insert test asset");
        crate::storage::tree_view::mark_tree_dirty();

        // A removal racing a re-create: the media is back, and a metadata-only
        // removal must leave it (and its bytes) on disk.
        assert!(
            matches!(handle_removed_file(&path), Some(RemovalAction::Remove(_))),
            "the removal still resolves to a row removal"
        );
        assert!(
            path.exists(),
            "a metadata-only removal must not delete a live media file"
        );

        clear_asset_tables();
    }

    #[test]
    #[allow(clippy::items_after_statements)]
    fn watcher_index_cleans_up_a_vanished_path() {
        let _guard = crate::tests::bootstrap::lock();
        let _ = &*crate::tests::bootstrap::TEST_ENV;
        let _client = crate::tests::bootstrap::setup_image_home();
        clear_asset_tables();

        use crate::model::asset::{AssetKind, AssetRecord};
        use crate::storage::asset_store;
        let image_home = crate::tests::bootstrap::test_image_home();
        let path = image_home.join("vanished.jpg");
        std::fs::write(&path, b"jpg").expect("write media file");

        let record = AssetRecord::new_media(
            AssetKind::Image,
            crate::storage::asset_path::AssetLocation::from_absolute(&path).expect("location"),
            None,
            10,
            "jpg".into(),
            0,
        );
        asset_store::insert_asset(&record).expect("insert test asset");
        crate::storage::tree_view::mark_tree_dirty();
        std::fs::remove_file(&path).expect("remove media");

        // A newer submit can supersede the queued removal, so the index item
        // must perform the same cleanup when it finds the path gone.
        let runtime = &crate::tasks::runtime::RUNTIME;
        runtime
            .block_on(crate::tasks::queue::submit_watcher_index(path.clone()))
            .expect("submit index");

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            let gone = asset_store::get_asset_id_by_path(&path.to_string_lossy())
                .ok()
                .flatten()
                .is_none();
            if gone {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "the index of a vanished path must remove the stale row"
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        }

        clear_asset_tables();
    }

    #[test]
    #[allow(clippy::items_after_statements)]
    fn sidecar_event_reindexes_the_sibling_media() {
        let _guard = crate::tests::bootstrap::lock();
        let _ = &*crate::tests::bootstrap::TEST_ENV;
        let _client = crate::tests::bootstrap::setup_image_home();
        clear_asset_tables();

        let image_home = crate::tests::bootstrap::test_image_home();
        let media = image_home.join("sidecar_media.jpg");
        let sidecar = image_home.join("sidecar_media.xmp");
        snapfab::generate_batch(&[snapfab::PhotoSpec {
            output: Some(media.to_string_lossy().into_owned()),
            format: Some("jpeg".into()),
            width: Some(8),
            height: Some(8),
            tags: None,
            exif_date: None,
            minimal: true,
        }])
        .expect("generate media");
        std::fs::write(&sidecar, media_sidecar_xmp("First caption")).expect("write sidecar");

        // A sidecar create is metadata for the sibling media: the debounce
        // reindexes it and the row adopts the sidecar's description.
        let event =
            Event::new(EventKind::Create(notify::event::CreateKind::Any)).add_path(sidecar.clone());
        handle_event(event, &crate::tests::bootstrap::test_image_home(), None);
        wait_for_sibling_description(&media, "First caption", "create");

        // A sidecar modify reindexes the sibling again, so the changed
        // sidecar replaces the adopted metadata.
        std::fs::write(&sidecar, media_sidecar_xmp("Second caption")).expect("rewrite sidecar");
        let event = Event::new(EventKind::Modify(ModifyKind::Any)).add_path(sidecar);
        handle_event(event, &crate::tests::bootstrap::test_image_home(), None);
        wait_for_sibling_description(&media, "Second caption", "modify");

        clear_asset_tables();
    }

    /// A per-asset sidecar XMP packet carrying a description.
    fn media_sidecar_xmp(description: &str) -> String {
        format!(
            r#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
<rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/">
<dc:description><rdf:Alt><rdf:li xml:lang="x-default">{description}</rdf:li></rdf:Alt></dc:description>
</rdf:Description>
</rdf:RDF>
</x:xmpmeta>"#
        )
    }

    /// The description the indexed row adopted from its sidecar, if any.
    fn sibling_description(media: &std::path::Path) -> Option<String> {
        let id = crate::storage::asset_store::get_asset_id_by_path(&media.to_string_lossy())
            .ok()
            .flatten()?;
        crate::process::transitor::compose_by_asset_id(&id)
            .ok()
            .flatten()
            .and_then(|data| data.description().map(str::to_string))
    }

    /// Wait for the reindex to publish a durable effect: the row's description
    /// matching the sidecar. The reindex's submission generation is released
    /// as soon as the watcher item finishes, so it cannot be observed
    /// reliably; the adopted metadata can.
    fn wait_for_sibling_description(media: &std::path::Path, expected: &str, what: &str) {
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            if sibling_description(media).as_deref() == Some(expected) {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "a sidecar {what} must reindex its sibling media (last={:?})",
                sibling_description(media)
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn album_sidecar_xmp(
        title: &str,
        description: &str,
        tags: &[&str],
        rating: u32,
        trashed: bool,
        cover: Option<&str>,
    ) -> String {
        let trashed = if trashed {
            "<picasu:Trashed>True</picasu:Trashed>"
        } else {
            ""
        };
        let cover = cover.map_or_else(String::new, |id| {
            format!("<picasu:CoverAssetId>{id}</picasu:CoverAssetId>")
        });
        let tags = tags.iter().fold(String::new(), |mut acc, tag| {
            acc.push_str("<rdf:li>");
            acc.push_str(tag);
            acc.push_str("</rdf:li>");
            acc
        });
        format!(
            r#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
<rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmlns:picasu="http://picasu.app/xmp/1.0/">
<dc:title><rdf:Alt><rdf:li xml:lang="x-default">{title}</rdf:li></rdf:Alt></dc:title>
<dc:description><rdf:Alt><rdf:li xml:lang="x-default">{description}</rdf:li></rdf:Alt></dc:description>
<dc:subject><rdf:Bag>{tags}</rdf:Bag></dc:subject>
<xmp:Rating>{rating}</xmp:Rating>
{trashed}
{cover}
</rdf:Description>
</rdf:RDF>
</x:xmpmeta>"#
        )
    }

    fn wait_for_album_state(
        album_id: &arrayvec::ArrayString<64>,
        what: &str,
        predicate: impl Fn(&crate::model::metadata_record::AlbumPayload) -> bool,
    ) {
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            let payload = crate::tests::bootstrap::read_album_payload(album_id.as_str());
            if predicate(&payload) {
                break;
            }
            let record = crate::storage::asset_store::get_asset_by_id(album_id.as_str())
                .expect("read album record")
                .expect("album record exists");
            assert!(
                Instant::now() < deadline,
                "{what}: album row stayed stale: title={:?} custom_title={:?} description={:?} tags={:?} rating={:?} trashed={}",
                payload.title,
                payload.custom_title,
                payload.description,
                payload.tags,
                payload.rating,
                record.is_trashed,
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn album_sidecar_events_reindex_create_modify_remove() {
        let _guard = crate::tests::bootstrap::lock();
        let _ = &*crate::tests::bootstrap::TEST_ENV;
        let _client = crate::tests::bootstrap::setup_image_home();
        let image_home = crate::tests::bootstrap::test_image_home();
        let dir = image_home.join("album_sidecar_reindex");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create album dir");
        let album_id = crate::process::dir_album::get_or_create_dir_album(dir.clone())
            .expect("create dir album");
        let sidecar = dir.join(".albuminfo.xmp");

        // Create: an external sidecar appears after the album was hydrated.
        std::fs::write(
            &sidecar,
            album_sidecar_xmp("First Title", "First desc", &["hiking"], 4, false, None),
        )
        .expect("write sidecar");
        let event =
            Event::new(EventKind::Create(notify::event::CreateKind::Any)).add_path(sidecar.clone());
        handle_event(event, &image_home, None);
        wait_for_album_state(&album_id, "create", |p| {
            p.title.as_deref() == Some("First Title")
                && p.custom_title.as_deref() == Some("First Title")
                && p.description.as_deref() == Some("First desc")
                && p.tags == std::collections::HashSet::from(["hiking".to_string()])
                && p.rating == Some(4)
                && p.manual_cover.is_none()
        });

        // Modify: an external editor rewrites the sidecar, including trash
        // and manual-cover markers.
        std::fs::write(
            &sidecar,
            album_sidecar_xmp(
                "Second Title",
                "Second desc",
                &["travel", "city"],
                2,
                true,
                Some("cover-xyz"),
            ),
        )
        .expect("rewrite sidecar");
        let event = Event::new(EventKind::Modify(ModifyKind::Any)).add_path(sidecar.clone());
        handle_event(event, &image_home, None);
        wait_for_album_state(&album_id, "modify", |p| {
            p.title.as_deref() == Some("Second Title")
                && p.custom_title.as_deref() == Some("Second Title")
                && p.description.as_deref() == Some("Second desc")
                && p.tags
                    == std::collections::HashSet::from(["travel".to_string(), "city".to_string()])
                && p.rating == Some(2)
                && p.cover.as_deref() == Some("cover-xyz")
                && p.manual_cover.as_deref() == Some("cover-xyz")
        });
        assert!(
            crate::storage::asset_store::get_asset_by_id(album_id.as_str())
                .expect("read album record")
                .expect("album record exists")
                .is_trashed,
            "the sidecar trash marker must reach the album identity record"
        );

        // A repeat reindex against the now-matching row is a no-op: it
        // does not rewrite the sidecar (Picasu's own edit echo settles here).
        let sidecar_bytes = std::fs::read(&sidecar).expect("read normalized sidecar");
        assert!(
            !crate::router::put::edit_album::reindex_dir_album(&dir).expect("idempotent reindex"),
            "reindexing a row that already matches its sidecar must be a no-op"
        );
        assert_eq!(
            std::fs::read(&sidecar).expect("read sidecar after no-op"),
            sidecar_bytes,
            "a no-op reindex must not rewrite the sidecar"
        );

        // Remove: the row resets to the directory-derived defaults.
        std::fs::remove_file(&sidecar).expect("remove sidecar");
        let event =
            Event::new(EventKind::Remove(notify::event::RemoveKind::Any)).add_path(sidecar.clone());
        handle_event(event, &image_home, None);
        wait_for_album_state(&album_id, "remove", |p| {
            p.title.as_deref() == Some("Album Sidecar Reindex")
                && p.custom_title.is_none()
                && p.description.is_none()
                && p.tags.is_empty()
                && p.rating.is_none()
                && p.cover.is_none()
                && p.manual_cover.is_none()
        });
        assert!(
            !sidecar.exists(),
            "reindexing from an absent sidecar must not recreate the file"
        );

        let album_record = crate::storage::asset_store::get_asset_by_id(album_id.as_str())
            .expect("read album record")
            .expect("album record exists");
        assert!(
            !album_record.is_trashed,
            "removing the sidecar clears the trash marker"
        );

        std::fs::remove_dir_all(&dir).ok();
        crate::tests::bootstrap::reset_backend_state();
    }

    #[test]
    fn start_watcher_task_internal_skips_when_shutting_down() {
        // Process-global shutdown state: nextest runs one process per test
        // (see AGENTS.md), so flipping it here cannot poison other tests.
        let _guard = crate::tests::bootstrap::lock();
        let _ = &*crate::tests::bootstrap::TEST_ENV;
        let _client = crate::tests::bootstrap::setup_image_home();

        // Establish a clean watcher state before flipping shutdown.
        stop_watcher();

        crate::tasks::queue::begin_shutdown();
        assert!(crate::tasks::queue::is_shutting_down());

        let result = start_watcher_task_internal();
        assert!(result.is_ok(), "start must be a no-op while shutting down");

        assert!(
            !IS_WATCHING.load(Ordering::SeqCst),
            "IS_WATCHING must stay false while shutting down"
        );
        assert!(
            WATCHER_HANDLE.lock().expect("lock poisoned").is_none(),
            "no watcher handle must be created while shutting down"
        );
    }

    #[test]
    fn rescan_mode_for_per_root_attribution() {
        let img = std::path::PathBuf::from("/img");
        let usr = std::path::PathBuf::from("/usr");
        assert_eq!(
            rescan_mode_for(&[img.join("a.jpg")], &img, Some(&usr)),
            "global"
        );
        assert_eq!(
            rescan_mode_for(&[usr.join("b.jpg")], &img, Some(&usr)),
            "personal"
        );
        assert_eq!(
            rescan_mode_for(&[img.join("a.jpg"), usr.join("b.jpg")], &img, Some(&usr)),
            "auto"
        );
        assert_eq!(rescan_mode_for(&[], &img, Some(&usr)), "auto");
    }
}
