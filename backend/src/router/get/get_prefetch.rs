use crate::error::{AppError, ErrorKind, ResultExt};
use crate::model::abstract_data::AbstractData;
use crate::model::album::ResolvedShare;
use crate::model::expression::{AlbumFilterValue, Expression};
use crate::model::optional_bool::OptionalBool;
use crate::model::response::DatabaseTimestamp;
use crate::model::response::Prefetch;
use crate::model::response::ReducedData;
use crate::model::user_share::UserShare;
use crate::openapi_components::Unauthorized;
use crate::router::AppResult;
use crate::router::GuardResult;
use crate::router::auth::ClaimsSnapshot;
use crate::router::auth::GuardPresenter;
use crate::storage::cache::QUERY_SNAPSHOT;
use crate::storage::cache::TREE_SNAPSHOT;
use crate::storage::cache::next_snapshot_id;
use crate::storage::db::snapshot_tree_arc;
use crate::storage::ser_de::QueryCacheEntry;
use crate::storage::tree_view;
use crate::storage::user_shares::{get_user_shares_revision, list_user_shares_for_recipient};
use crate::tasks::BATCH_COORDINATOR;
use crate::tasks::observe::{self, Stage, Timer, claim_report, mono_ms};

use crate::tasks::batcher::flush_query_snapshot::FlushQuerySnapshotTask;
use crate::tasks::batcher::flush_tree_snapshot::FlushTreeSnapshotTask;

use bitcode::{Decode, Encode};
use log::{debug, trace, warn};
use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};
use rocket::serde::json::Json;
use serde::{Deserialize, Serialize};
use std::hash::Hasher;
use std::hash::{DefaultHasher, Hash};
use std::mem;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Instant;

#[derive(Debug, Clone, Deserialize, Serialize, Decode, Encode)]
#[serde(rename_all = "camelCase")]
#[derive(utoipa::ToSchema)]
pub struct PrefetchReturn {
    pub prefetch: Prefetch,
    pub token: String,
    pub resolved_share_opt: Option<ResolvedShare>,
}

impl PrefetchReturn {
    fn new(prefetch: Prefetch, token: String, resolved_share_opt: Option<ResolvedShare>) -> Self {
        Self {
            prefetch,
            token,
            resolved_share_opt,
        }
    }
}

// -----------------------------------------------------------------------------
// Convenience: &DatabaseTimestamp → ReducedData
// -----------------------------------------------------------------------------
impl From<&DatabaseTimestamp> for ReducedData {
    fn from(source: &DatabaseTimestamp) -> Self {
        Self {
            asset_id: source.asset_id,
            hash: source.abstract_data.hash(),
            width: source.abstract_data.width(),
            height: source.abstract_data.height(),
            date: source.timestamp,
            update_at: source.abstract_data.update_at(),
            pending: source.abstract_data.pending(),
        }
    }
}

// -----------------------------------------------------------------------------
// ── Helper functions for each step ──────────────────────────────────────────
// -----------------------------------------------------------------------------

fn check_query_cache(
    query_hash: u64,
    resolved_share_option: &mut Option<ResolvedShare>,
    caller_id: &str,
    user_shares_rev: u64,
) -> Option<Json<PrefetchReturn>> {
    let find_cache_start_time = Instant::now();

    // Check cache first
    if let Ok(Some(prefetch)) = QUERY_SNAPSHOT.read_query_snapshot(query_hash) {
        let duration = format!("{:?}", find_cache_start_time.elapsed());
        debug!(duration = &*duration; "Query cache found");
        let claims = ClaimsSnapshot::new_with_user_shares_rev(
            caller_id.to_string(),
            mem::take(resolved_share_option),
            prefetch.timestamp,
            user_shares_rev,
        );
        return Some(Json(PrefetchReturn::new(
            prefetch,
            claims.encode(),
            claims.resolved_share_opt,
        )));
    }

    let duration = format!("{:?}", find_cache_start_time.elapsed());
    debug!(duration = &*duration; "Query cache not found. Generate a new one.");
    None
}

/// Visibility of one row against a request-wide user share snapshot.
///
/// `allow_user_shared` is true only for album navigation (My Albums roots, a
/// sharer-scoped drill-in, or an explicit album/parent-album query). The
/// unscoped timeline never merges user-shared rows, even with
/// `include_personal=true`.
fn row_visible(
    ad: &AbstractData,
    caller: &str,
    include_personal: bool,
    user_shares: &[UserShare],
    allow_user_shared: bool,
) -> bool {
    if let Some(path) = ad.visibility_path() {
        if !crate::storage::files::visible_to_with_user_shares(caller, &path, user_shares) {
            return false;
        }
        // The timeline opt-in toggle governs all personal rows (media and
        // albums). A personal row of any kind requires `include_personal`;
        // a foreign row additionally requires an album-scoped query so a
        // user share cannot widen the timeline.
        if let crate::storage::files::PathClassification::Personal { owner } =
            crate::storage::files::classify_path(&path)
            && ((owner != caller && !allow_user_shared) || !include_personal)
        {
            return false;
        }
    }
    true
}

#[allow(clippy::too_many_arguments)]
fn filter_items(
    expression_option: Option<Expression>,
    resolved_share_option: Option<&ResolvedShare>,
    caller_id: &str,
    include_personal: bool,
    personal_only_roots: bool,
    drill_sharer: Option<&str>,
    user_shares: &[UserShare],
    allow_user_shared: bool,
) -> Vec<ReducedData> {
    let filter_items_start_time = Instant::now();

    // The prefetch filter is the hot read path: take a shared `Arc` handle so
    // no rows are copied and no tree guard is held across `par_iter`. Bumping
    // the epoch publishes a new view; in-flight readers keep their snapshot.
    let clone_timer = Timer::start(Stage::FilterSnapshotClone);
    let tree_snapshot = snapshot_tree_arc();
    let source_rows = u64::try_from(tree_snapshot.len()).unwrap_or(u64::MAX);
    clone_timer.finish(source_rows);

    let par_iter_timer = Timer::start(Stage::FilterParIter);
    // Interactive pool: prefetch joins must not compete with bulk scan work
    // on the shared pool. `install` scopes every split below to the
    // dedicated pool; the global pool never sees this work.
    let reduced_data_vector: Vec<ReducedData> =
        crate::tasks::runtime::INTERACTIVE_POOL.install(|| {
            match (expression_option, resolved_share_option) {
                // If we have a resolved share then it must have a filter expression
                (Some(expr), Some(resolved_share)) => {
                    let filter_fn = if resolved_share.share.show_metadata {
                        expr.generate_filter()
                    } else {
                        expr.generate_filter_hide_metadata(resolved_share.album_id)
                    };
                    tree_snapshot
                        .par_iter()
                        .filter(|db_ts| {
                            // Share scoping comes from the injected Expression::Album, and
                            // share callers have caller_id ""; visible_to is not applied here.
                            if let Some(path) = db_ts.abstract_data.visibility_path()
                                && crate::storage::files::classify_path(&path)
                                    == crate::storage::files::PathClassification::UsersRoot
                            {
                                return false;
                            }
                            filter_fn(&db_ts.abstract_data)
                        })
                        .map(std::convert::Into::into)
                        .collect()
                }
                (Some(expr), None) => {
                    // The sharer-scoped drill-in admits albums granted below
                    // the sharer's root by ignoring `RootAlbum` conditions; the
                    // rest of the query (type, trash, search) still applies.
                    let drill_relaxed = drill_sharer
                        .is_some()
                        .then(|| expr.clone().generate_filter_admitting_non_root());
                    let filter_fn = expr.generate_filter();
                    tree_snapshot
                        .par_iter()
                        .filter(|database_timestamp| {
                            let ad = &database_timestamp.abstract_data;
                            if !row_visible(
                                ad,
                                caller_id,
                                include_personal,
                                user_shares,
                                allow_user_shared,
                            ) {
                                return false;
                            }
                            if let Some(sharer) = drill_sharer {
                                // Sharer drill-in: only live-granted albums owned
                                // by that sharer. The grant check keeps a revoked
                                // or unrelated tree out, and every non-album row
                                // (media, the users root, outside paths) fails the
                                // type classification.
                                let Some(path) = ad.visibility_path() else {
                                    return false;
                                };
                                let crate::storage::files::PathClassification::Personal {
                                    owner,
                                } = crate::storage::files::classify_path(&path)
                                else {
                                    return false;
                                };
                                if owner == caller_id || owner != sharer {
                                    return false;
                                }
                                return crate::storage::user_shares::can_read_personal_path_with_user_shares(
                                        caller_id, &owner, &path, user_shares,
                                    )
                                    && matches!(ad, AbstractData::Album(_))
                                    && !ad.is_trashed()
                                    && drill_relaxed
                                        .as_ref()
                                        .is_some_and(|filter| filter(ad));
                            }
                            // MyAlbums roots view: keep the caller's own personal
                            // rows plus rows covered by a live user share. Drop
                            // every other personal row (outside/empty-path, the
                            // users root, and unrelated personal roots) so a
                            // global folder such as `uploads` can never leak into
                            // /my-albums. The `RootAlbum(true)` selector then
                            // keeps roots only: granted sub-albums stay in the
                            // sharer-scoped drill-in, not in this grid.
                            if personal_only_roots && let Some(path) = ad.visibility_path() {
                                match crate::storage::files::classify_path(&path) {
                                    crate::storage::files::PathClassification::Personal { owner }
                                        if owner == caller_id => {}
                                    crate::storage::files::PathClassification::Personal { owner }
                                        if crate::storage::user_shares::can_read_personal_path_with_user_shares(
                                            caller_id, &owner, &path, user_shares,
                                        ) => {}
                                    _ => return false,
                                }
                            }
                            filter_fn(ad)
                        })
                        .map(std::convert::Into::into)
                        .collect()
                }
                (None, _) => tree_snapshot
                    .par_iter()
                    .filter(|database_timestamp| {
                        let ad = &database_timestamp.abstract_data;
                        row_visible(ad, caller_id, include_personal, user_shares, allow_user_shared)
                    })
                    .map(std::convert::Into::into)
                    .collect(),
            }
        });
    par_iter_timer.finish(u64::try_from(reduced_data_vector.len()).unwrap_or(u64::MAX));

    let duration = format!("{:?}", filter_items_start_time.elapsed());
    trace!(duration = &*duration; "Filter items");

    reduced_data_vector
}

fn compute_locate(
    reduced_data_vector: &[ReducedData],
    locate_option: Option<&String>,
) -> Option<usize> {
    let layout_start_time = Instant::now();

    // Find locate index if requested.
    // Asset ID is authoritative for location. A missing/unknown asset ID
    // returns None — never silently resolves another same-hash asset.
    let locate_to_index = crate::tasks::observe::timed(
        Stage::ComputeLocate,
        u64::try_from(reduced_data_vector.len()).unwrap_or(u64::MAX),
        || {
            locate_option.and_then(|locate_str| {
                crate::tasks::runtime::INTERACTIVE_POOL.install(|| {
                    reduced_data_vector
                        .par_iter()
                        .position_first(|reduced| reduced.asset_id.as_str() == locate_str.as_str())
                })
            })
        },
    );

    let duration = format!("{:?}", layout_start_time.elapsed());
    trace!(duration = &*duration; "Compute layout");

    locate_to_index
}

fn build_cache_key(
    expression_option: Option<&Expression>,
    locate_option: Option<&String>,
    caller_id: &str,
    include_personal: bool,
    personal_only_roots: bool,
    drill_sharer: Option<&str>,
    user_shares_rev: Option<u64>,
) -> u64 {
    let cache_key_start_time = Instant::now();

    let mut hasher = DefaultHasher::new();
    expression_option.hash(&mut hasher);
    locate_option.hash(&mut hasher);
    caller_id.hash(&mut hasher);
    include_personal.hash(&mut hasher);
    personal_only_roots.hash(&mut hasher);
    drill_sharer.hash(&mut hasher);
    // A user share write bumps the revision, so identical queries no longer hit
    // snapshots computed with the earlier user share set. `None` (read failure)
    // hashes distinctly and is never used for a cache lookup.
    user_shares_rev.hash(&mut hasher);
    let query_hash = hasher.finish();

    let duration = format!("{:?}", cache_key_start_time.elapsed());
    trace!(duration = &*duration; "Build cache key");

    query_hash
}

fn insert_data_into_tree_snapshot(reduced_data_vector: Vec<ReducedData>) -> (i64, usize) {
    let db_start_time = Instant::now();

    // Persist to snapshot
    let timestamp_millis = next_snapshot_id();
    let reduced_data_vector_length = reduced_data_vector.len();
    TREE_SNAPSHOT
        .in_memory
        .insert(timestamp_millis, reduced_data_vector);
    BATCH_COORDINATOR.execute_batch_detached(FlushTreeSnapshotTask);

    let duration = format!("{:?}", db_start_time.elapsed());
    trace!(duration = &*duration; "Write cache into memory");

    (timestamp_millis, reduced_data_vector_length)
}

#[allow(clippy::too_many_arguments)]
fn create_json_response(
    timestamp_millis: i64,
    locate_to_index: Option<usize>,
    reduced_data_vector_length: usize,
    query_hash: u64,
    computed_at_epoch: u64,
    resolved_share_option: Option<ResolvedShare>,
    caller_id: &str,
    user_shares_rev: u64,
) -> Json<PrefetchReturn> {
    let json_start_time = Instant::now();

    let prefetch = Prefetch::new(
        timestamp_millis,
        locate_to_index,
        reduced_data_vector_length,
    );

    // Cache the result, stamped with the epoch the rows were computed at
    // (captured before the filter ran — see the call site).
    QUERY_SNAPSHOT.in_memory.insert(
        query_hash,
        QueryCacheEntry {
            epoch: computed_at_epoch,
            prefetch,
        },
    );
    BATCH_COORDINATOR.execute_batch_detached(FlushQuerySnapshotTask);

    // Build response
    let claims = ClaimsSnapshot::new_with_user_shares_rev(
        caller_id.to_string(),
        resolved_share_option,
        timestamp_millis,
        user_shares_rev,
    );
    let json = Json(PrefetchReturn::new(
        prefetch,
        claims.encode(),
        claims.resolved_share_opt,
    ));

    let duration = format!("{:?}", json_start_time.elapsed());
    trace!(duration = &*duration; "Create JSON response");

    json
}

// -----------------------------------------------------------------------------
// ── Single prefetch function ─────────────────────────────────────────────────
// -----------------------------------------------------------------------------

#[allow(clippy::needless_pass_by_value)]
fn execute_prefetch_logic(
    expression_option: Option<Expression>,
    locate_option: Option<&String>,
    mut resolved_share_option: Option<ResolvedShare>,
    caller_id: String,
    include_personal: bool,
    personal_only_roots: bool,
    drill_sharer: Option<String>,
) -> Json<PrefetchReturn> {
    // Start timer
    let start_time = Instant::now();
    let total_timer = Timer::start(Stage::PrefetchTotal);

    // One user-share list fetch and one revision read per prefetch — never per row.
    // A share caller has no personal user share table; a revision read failure is
    // fail-closed: no cache lookup and a token revision nobody can match.
    let (user_shares, user_shares_rev_state) = if caller_id.is_empty() {
        (Vec::new(), Ok(0))
    } else {
        let user_shares = list_user_shares_for_recipient(&caller_id).unwrap_or_else(|err| {
            warn!("Failed to read user share list for prefetch: {err}");
            Vec::new()
        });
        (user_shares, get_user_shares_revision(&caller_id))
    };
    let allow_user_shared = personal_only_roots
        || drill_sharer.is_some()
        || expression_option
            .as_ref()
            .is_some_and(Expression::has_album_scope);

    // Step 1: Build cache key for response creation
    let query_hash = build_cache_key(
        expression_option.as_ref(),
        locate_option,
        &caller_id,
        include_personal,
        personal_only_roots,
        drill_sharer.as_deref(),
        user_shares_rev_state.as_ref().ok().copied(),
    );

    // Step 2: Check if query cache is available. Only a successfully read
    // revision may reuse a cached snapshot; otherwise recompute from scratch.
    if let Ok(user_shares_rev) = &user_shares_rev_state
        && let Some(cached_response) = check_query_cache(
            query_hash,
            &mut resolved_share_option,
            &caller_id,
            *user_shares_rev,
        )
    {
        total_timer.finish(0);
        return cached_response;
    }
    let user_shares_rev = user_shares_rev_state.unwrap_or(u64::MAX);

    // Step 3: Filter items. The epoch is captured before computing: any
    // write committing while the filter runs advances past it, so the
    // entry stamps as stale on the next read instead of serving rows
    // that never saw the write.
    let computed_at_epoch = tree_view::current_epoch();
    let reduced_data_vector = filter_items(
        expression_option,
        resolved_share_option.as_ref(),
        &caller_id,
        include_personal,
        personal_only_roots,
        drill_sharer.as_deref(),
        &user_shares,
        allow_user_shared,
    );

    // Step 4: Compute layout
    let locate_to_index = compute_locate(&reduced_data_vector, locate_option);

    // Step 6: Insert data into TREE_SNAPSHOT
    let (timestamp_millis, reduced_data_vector_length) =
        insert_data_into_tree_snapshot(reduced_data_vector);

    // Step 7: Create and return JSON response
    let json = create_json_response(
        timestamp_millis,
        locate_to_index,
        reduced_data_vector_length,
        query_hash,
        computed_at_epoch,
        resolved_share_option,
        &caller_id,
        user_shares_rev,
    );

    total_timer.finish(u64::try_from(reduced_data_vector_length).unwrap_or(u64::MAX));

    // Total elapsed time
    let duration = format!("{:?}", start_time.elapsed());
    trace!(duration = &*duration; "(total time) Get_data_length complete");

    json
}

/// Concurrent in-flight prefetch handlers. Legitimate bursts (tests,
/// storms) run at most a handful; sustained counts far beyond the worker
/// budget mean runaway or looping callers.
static PREFETCH_IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);
static PREFETCH_IN_FLIGHT_LAST_WARN_MS: AtomicU64 = AtomicU64::new(0);

/// Tripwire multiplier over the Tokio worker budget.
const IN_FLIGHT_WARN_MULTIPLE: usize = 4;

/// Pure predicate for the in-flight tripwire (unit-testable).
fn prefetch_concurrency_over_limit(in_flight: usize, workers: usize) -> bool {
    in_flight > IN_FLIGHT_WARN_MULTIPLE * workers.max(1)
}

/// RAII guard: tracks one in-flight prefetch handler, warns on breach.
struct InFlightGuard;

impl InFlightGuard {
    fn enter() -> Self {
        let in_flight = PREFETCH_IN_FLIGHT.fetch_add(1, Ordering::Relaxed) + 1;
        let workers = *crate::tasks::runtime::CURRENT_NUM_THREADS;
        if prefetch_concurrency_over_limit(in_flight, workers)
            && claim_report(&PREFETCH_IN_FLIGHT_LAST_WARN_MS, mono_ms())
        {
            warn!(
                "observe concurrency: prefetch in_flight={in_flight} over limit {IN_FLIGHT_WARN_MULTIPLE}x{workers} workers"
            );
        }
        Self
    }
}

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        PREFETCH_IN_FLIGHT.fetch_sub(1, Ordering::Relaxed);
    }
}
/// Evaluate a list query, snapshot its result, and return the snapshot id.
///
/// The optional JSON filter body selects the assets to include; results are
/// cached by expression, `locate` and tree version, so an identical query
/// reuses the snapshot that already exists. The response carries the snapshot
/// `timestamp`, the row count, the `locateTo` index, a new prefetch bearer
/// token valid for 300 seconds, and the resolved share when the query ran for
/// one. That token and timestamp are what the row, data and scroll bar
/// operations require.
///
/// Filter body: the optional JSON body is one `Expression` — either a
/// combinator `{"And": [...]}`, `{"Or": [...]}` or `{"Not": expr}` whose
/// children are expressions, or a leaf object: `{"Tag": "nature"}` or
/// `{"Tag": true}`, `{"ExtType": "image"}`, `{"Ext": "jpg"}`,
/// `{"Model": "Apple"}` or `{"Model": true}`, `{"Make": "Apple"}` or
/// `{"Make": true}`, `{"Path": "vacation"}`, `{"Album": "<id>"}` or
/// `{"Album": true}`, `{"RootAlbum": true}`, `{"ParentAlbum": "<id>"}`,
/// `{"Any": "text"}` or `{"Trashed": true}`. `Tag`, `Model`, `Make` and
/// `Album` take a string to match or a boolean to test presence; the other
/// leaves take only the shown type.
///
/// Corner cases: the filter body is optional, and a body the server cannot
/// parse is treated as absent and selects the whole tree. For a share the
/// album filter is combined with the supplied expression, and a share that
/// hides metadata additionally rewrites the filter so metadata-derived
/// conditions (tag, path, camera make or model) can never match. `locate`
/// names the asset whose row index comes back as `locateTo`, which is `null`
/// when that asset is not in the result. `sharer` scopes the result to albums
/// granted by that sharer (the My Albums drill-in); a share-role caller cannot
/// use it.
///
/// Errors: 400 half-supplied share credentials or an id that is not an album —
/// 401 no valid admin or share credentials — 500 the tree could not be read or
/// the snapshot could not be stored.
#[utoipa::path(
        tag = "timeline",
        params(
            ("locate" = Option<String>, Query, description = "Asset whose row index comes back as locateTo"),
            ("include_personal" = Option<bool>, Query, description = "Opt-in flag including the caller's own personal items in the timeline"),
            ("sharer" = Option<String>, Query, description = "Sharer whose granted albums this query drills into"),
        ),
        request_body = Option<serde_json::Value>,
        security(("album_id" = [], "share_id" = []), ("cookie_jwt" = [])),
        extensions(("x-picasu-auth" = json!({
            "guards": ["GuardPresenter"],
            "credentials": ["session", "share"],
            "admin": "any",
            "shareScope": "album",
            "effects": ["read"],
            "invariants": ["AUTH-6", "AUTH-9"]
        }))),
        responses(
            (status = 200, description = "Prefetch result", body = PrefetchReturn),
            (status = 400, description = "Invalid input"),
            (status = 404, description = "Not found"),
            (status = 422, description = "Unprocessable entity"),
            (status = 401, response = Unauthorized),
            (status = 500, description = "Internal error"),
        )
    )
]
#[post(
    "/get/prefetch?<locate>&<include_personal>&<sharer>",
    format = "json",
    data = "<query_data>"
)]
#[allow(non_snake_case)]
pub async fn prefetch(
    auth_guard: GuardResult<GuardPresenter>,
    query_data: Option<Json<Expression>>,
    locate: Option<String>,
    include_personal: Option<OptionalBool>,
    sharer: Option<String>,
) -> AppResult<Json<PrefetchReturn>> {
    let auth_guard = auth_guard?;
    let (caller_id, drill_sharer) = match &auth_guard.claims.role {
        crate::router::auth::Role::User { id, .. } => {
            (id.clone(), sharer.filter(|value| !value.is_empty()))
        }
        // A share-role snapshot has no personal user share table and no
        // caller-owned grant to drill into.
        crate::router::auth::Role::Share(_) => (String::new(), None),
    };
    let include_personal = match include_personal {
        Some(OptionalBool::Value(value)) => value,
        Some(OptionalBool::Invalid) => {
            return Err(AppError::new(
                ErrorKind::InvalidInput,
                "include_personal must be true or false".to_string(),
            ));
        }
        None => false,
    };
    // Combine album filter (if any) with the client‑supplied query.
    let mut combined_expression_option = query_data.map(rocket::serde::json::Json::into_inner);
    let resolved_share_option = auth_guard.claims.get_share();

    // MyAlbums roots mode: `include_personal` plus a `root_album:true`
    // selector is sent only by `/my-albums` (the basic string is
    // `and(type:"album", trashed:false, root_album:true)`; every other view
    // either omits personal or does not select root albums). The mode drops
    // public-tree roots and keeps the caller's own personal roots plus real
    // grantor roots. Granted sub-albums are reached through the sharer-scoped
    // drill-in below, not flattened into this grid. Ownership is still
    // enforced by `row_visible`.
    let personal_only_roots = include_personal
        && combined_expression_option
            .as_ref()
            .is_some_and(Expression::contains_root_album_true)
        && drill_sharer.is_none();

    if let Some(resolved_share) = &resolved_share_option {
        let album_filter_expression =
            Expression::Album(AlbumFilterValue::Value(resolved_share.album_id));

        combined_expression_option = Some(match combined_expression_option {
            Some(client_expression) => {
                Expression::And(vec![album_filter_expression, client_expression])
            }
            None => album_filter_expression,
        });
    }

    // Execute on blocking thread. The queue wait is measured here, at the
    // handoff: the total is recorded inside the job, so a slow dispatch
    // attributes to the pool queue rather than the work itself.
    let queued_at = Instant::now();
    let _in_flight = InFlightGuard::enter();
    let job_handle = tokio::task::spawn_blocking(move || {
        observe::record(
            Stage::BlockingQueueWait,
            u64::try_from(queued_at.elapsed().as_micros()).unwrap_or(u64::MAX),
            0,
        );
        execute_prefetch_logic(
            combined_expression_option,
            locate.as_ref(),
            resolved_share_option,
            caller_id,
            include_personal,
            personal_only_roots,
            drill_sharer,
        )
    })
    .await
    .or_raise(|| (ErrorKind::Internal, "Failed to join blocking task"))?;

    Ok(job_handle)
}

#[cfg(test)]
mod tests {
    use super::{build_cache_key, prefetch_concurrency_over_limit};

    #[test]
    fn cache_key_changes_with_user_shares_revision() {
        let key = |rev| build_cache_key(None, None, "bob", true, true, None, rev);
        assert_ne!(key(Some(0)), key(Some(1)));
        assert_ne!(key(Some(1)), key(Some(2)));
        assert_ne!(
            key(None),
            key(Some(0)),
            "a failed revision read never reuses a cache entry"
        );
    }

    #[test]
    fn concurrency_tripwire_fires_only_well_above_burst_levels() {
        // 8 workers (bench storms run 8 concurrent clients): quiet and
        // at-capacity traffic stays silent.
        assert!(!prefetch_concurrency_over_limit(0, 8));
        assert!(!prefetch_concurrency_over_limit(8, 8));
        assert!(!prefetch_concurrency_over_limit(32, 8));
        // Sustained load far beyond any legitimate burst trips the warn.
        assert!(prefetch_concurrency_over_limit(33, 8));
        assert!(prefetch_concurrency_over_limit(100, 8));
        // Single-core box: anything above the 4x floor trips.
        assert!(!prefetch_concurrency_over_limit(4, 1));
        assert!(prefetch_concurrency_over_limit(5, 1));
    }
}
