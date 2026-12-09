// src/router/get/get_data.rs

use crate::model::asset::{AssetKind, AssetRecord};
use crate::model::metadata_record::{MetadataRecord, compose_abstract_data};
use crate::model::response::DataBaseTimestampReturn;
use crate::model::response::{Row, ScrollBarData};
use crate::openapi_components::Unauthorized;
use crate::process::resolve_show_download_and_metadata;
use crate::process::transitor::{cover_content_hash_from_data, lean_media_abstract_data};
use crate::storage::cache::{SnapshotReadError, TREE_SNAPSHOT};
use crate::storage::db::{
    ASSET_BY_ID, METADATA_TABLE, TREE, open_metadata_table, open_tree_snapshot_table,
};
use redb::ReadableTable;

use crate::error::{AppError, ErrorKind, ResultExt};
use crate::router::auth::GuardSnapshot;
use crate::router::{AppResult, GuardResult};
use anyhow::Result;
use log::debug;
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use rocket::serde::json::Json;
use std::time::Instant;

/// Serve one page of timeline/list rows for a snapshot timestamp.
///
/// Returns the rows in the half-open index range `[start, end)` of the snapshot
/// named by `timestamp`. Media rows carry identity and timing fields only, so
/// tags, EXIF, description and rating come from the single-asset metadata
/// operation; album rows additionally carry their stored title, cover and
/// counts, which their tiles render.
///
/// Corner cases: `end` is clamped to the snapshot length, and a range that
/// starts past it answers with an empty array rather than an error. Each row's
/// timestamp is the snapshot's own sort date, so a media row keeps its
/// EXIF-derived date.
///
/// Errors: 400 unknown or expired snapshot id — 401 missing, invalid, or
/// mismatched prefetch token — 500 the snapshot or an asset record could not be
/// read.
#[utoipa::path(
        tag = "timeline",
        params(
            ("timestamp" = i64, Query, description = "Snapshot to read, identified by the timestamp returned by prefetch"),
            ("start" = usize, Query, description = "First row index of the requested range (inclusive)"),
            ("end" = usize, Query, description = "Row index to stop at (exclusive), clamped to the snapshot length"),
        ),
        security(("bearer_token" = [])),
        extensions(("x-picasu-auth" = json!({
            "guards": ["GuardSnapshot"],
            "credentials": ["snapshot"],
            "admin": "none",
            "shareScope": "n-a",
            "effects": ["read"],
            "invariants": ["AUTH-7"]
        }))),
        responses(
            (status = 200, description = "Data by timestamp range", body = Vec<DataBaseTimestampReturn>),
            (status = 400, description = "Invalid input"),
            (status = 401, response = Unauthorized),
            (status = 404, description = "Not found"),
            (status = 500, description = "Internal error"),
        )
    )
]
#[get("/get/get-data?<timestamp>&<start>&<end>")]
#[allow(clippy::too_many_lines)]
pub async fn get_data(
    guard_timestamp: GuardResult<GuardSnapshot>,
    timestamp: i64,
    start: usize,
    mut end: usize,
) -> AppResult<Json<Vec<DataBaseTimestampReturn>>> {
    let guard_timestamp = guard_timestamp?;
    tokio::task::spawn_blocking(move || {
        let start_time = Instant::now();

        let resolved_share_opt = guard_timestamp.claims.resolved_share_opt.clone();
        let caller = guard_timestamp.claims.caller.clone();
        let (show_download, show_metadata) =
            resolve_show_download_and_metadata(resolved_share_opt.clone());

        let metadata_table = open_metadata_table();
        let tree_snapshot =
            open_tree_snapshot_table(timestamp).map_err(SnapshotReadError::into_app_error)?;

        // Lean identity records for media rows (path, kind, times, album).
        let asset_txn = TREE
            .in_disk
            .begin_read()
            .or_raise(|| (ErrorKind::Database, "Failed to begin read transaction"))?;
        let asset_by_id = asset_txn
            .open_table(ASSET_BY_ID)
            .or_raise(|| (ErrorKind::Database, "Failed to open ASSET_BY_ID"))?;

        end = end.min(
            tree_snapshot
                .len()
                .map_err(SnapshotReadError::into_app_error)?,
        );

        if start >= end {
            return Ok(Json(vec![]));
        }

        let database_timestamp_return_list: Result<Vec<_>, AppError> =
            crate::tasks::runtime::INTERACTIVE_POOL.install(|| {
                (start..end)
                    .into_par_iter()
                    .map(|index| {
                        let reduced = tree_snapshot.get_reduced(index).or_raise(|| {
                            (
                                ErrorKind::Database,
                                format!("Failed to read snapshot entry for index {index}"),
                            )
                        })?;
                        let asset_id = reduced.asset_id;

                        let record_json = asset_by_id
                            .get(&*asset_id)
                            .or_raise(|| {
                                (
                                    ErrorKind::Database,
                                    format!("Failed to read ASSET_BY_ID for asset_id {asset_id}"),
                                )
                            })?
                            .ok_or_else(|| {
                                AppError::new(
                                    ErrorKind::Database,
                                    format!("No ASSET_BY_ID record for asset_id {asset_id}"),
                                )
                            })?;
                        let record: AssetRecord = serde_json::from_str(record_json.value())
                            .or_raise(|| {
                                (
                                    ErrorKind::Database,
                                    format!("Failed to parse AssetRecord for asset_id {asset_id}"),
                                )
                            })?;

                        let (abstract_data, cover_content_hash) = match record.kind {
                            // Albums keep their stored payload: tiles need
                            // title/cover/counts; identity (dir_path, id, trash)
                            // is composed from the AssetRecord.
                            AssetKind::Album => {
                                // Heal a dirty album on read before serving.
                                let stored_payload = metadata_table
                                    .get(&*asset_id)
                                    .ok()
                                    .flatten()
                                    .map(|g| g.value());
                                let is_dirty = matches!(
                                    &stored_payload,
                                    Some(MetadataRecord::Album(p)) if p.aggregates_dirty || p.item_count == 0
                                );
                                if is_dirty {
                                    let _ =
                                        crate::storage::asset_store::refresh_album_derived_if_dirty(
                                            &asset_id,
                                        );
                                }
                                // Re-read from a fresh transaction when a refresh committed,
                                // so the served row reflects the healed values.
                                let (fresh_record, payload) = if is_dirty {
                                    let rtxn = TREE.in_disk.begin_read().or_raise(|| {
                                        (ErrorKind::Database, "Failed to begin read txn")
                                    })?;
                                    let idt = rtxn.open_table(ASSET_BY_ID).or_raise(|| {
                                        (ErrorKind::Database, "Failed to open ASSET_BY_ID")
                                    })?;
                                    let mt = rtxn.open_table(METADATA_TABLE).or_raise(|| {
                                        (ErrorKind::Database, "Failed to open METADATA_TABLE")
                                    })?;
                                    let rj = idt
                                        .get(&*asset_id)
                                        .or_raise(|| {
                                            (
                                                ErrorKind::Database,
                                                format!(
                                                    "Failed to read ASSET_BY_ID for {asset_id}"
                                                ),
                                            )
                                        })?
                                        .ok_or_else(|| {
                                            AppError::new(
                                                ErrorKind::Database,
                                                format!("No ASSET_BY_ID record for {asset_id}"),
                                            )
                                        })?;
                                    let rec: AssetRecord = serde_json::from_str(rj.value())
                                        .or_raise(|| {
                                            (
                                                ErrorKind::Database,
                                                format!(
                                                    "Failed to parse AssetRecord for {asset_id}"
                                                ),
                                            )
                                        })?;
                                    let pl = mt
                                        .get(&*asset_id)
                                        .or_raise(|| {
                                            (
                                                ErrorKind::Database,
                                                format!(
                                                    "Failed to read album payload for {asset_id}"
                                                ),
                                            )
                                        })?
                                        .ok_or_else(|| {
                                            AppError::new(
                                                ErrorKind::Database,
                                                format!("Failed to retrieve album for {asset_id}"),
                                            )
                                        })?
                                        .value();
                                    (rec, pl)
                                } else {
                                    let pl = stored_payload.ok_or_else(|| {
                                        AppError::new(
                                            ErrorKind::Database,
                                            format!("Failed to retrieve album for {asset_id}"),
                                        )
                                    })?;
                                    (record.clone(), pl)
                                };
                                let abstract_data =
                                    compose_abstract_data(&fresh_record, Some(&payload));
                                let cover = cover_content_hash_from_data(&abstract_data);
                                (abstract_data, cover)
                            }
                            // Media rows: lean construction, no metadata read.
                            AssetKind::Image | AssetKind::Video => {
                                (lean_media_abstract_data(&record, &reduced), None)
                            }
                        };

                        let mut database_timestamp_return =
                            crate::process::transitor::abstract_data_to_timestamp_return(
                                abstract_data,
                                timestamp,
                                show_download,
                                show_metadata,
                                asset_id,
                                cover_content_hash,
                                caller.clone(),
                                resolved_share_opt.clone(),
                            );
                        // Row timestamps equal the tree snapshot's date (computed
                        // from the full in-memory record when the snapshot was taken),
                        // so lean rows keep the EXIF-derived sort date.
                        database_timestamp_return.timestamp = reduced.date;
                        Ok(database_timestamp_return)
                    })
                    .collect()
            });

        let duration = format!("{:?}", start_time.elapsed());
        debug!(duration = &*duration; "Get data: {start} ~ {end}");
        Ok(Json(database_timestamp_return_list?))
    })
    .await
    .or_raise(|| (ErrorKind::Internal, "Failed to join blocking task"))?
}

/// Serve the display layout of one batched row of a snapshot.
///
/// `index` addresses a batch of 20 consecutive snapshot entries. The response
/// reports the batch's `start` / `end` offsets plus each entry's display width
/// and height and nothing else — no asset data — so a virtualized grid can
/// reserve space before it fetches the rows themselves.
///
/// Corner cases: an `index` beyond the snapshot's last batch is a server-side
/// fault rather than an empty row, and the last batch of a snapshot shorter
/// than 20 entries is reported with `end` past the snapshot length.
///
/// Errors: 400 unknown or expired snapshot id — 401 missing, invalid, or
/// mismatched prefetch token — 500 the snapshot could not be read or the row
/// index is out of bounds.
#[utoipa::path(
        tag = "timeline",
        params(
            ("index" = usize, Query, description = "Batch to lay out, addressing 20 consecutive snapshot entries"),
            ("timestamp" = i64, Query, description = "Snapshot to read, identified by the timestamp returned by prefetch"),
        ),
        security(("bearer_token" = [])),
        extensions(("x-picasu-auth" = json!({
            "guards": ["GuardSnapshot"],
            "credentials": ["snapshot"],
            "admin": "none",
            "shareScope": "n-a",
            "effects": ["read"],
            "invariants": ["AUTH-7"]
        }))),
        responses(
            (status = 200, description = "Row data", body = Row),
            (status = 400, description = "Invalid input"),
            (status = 401, response = Unauthorized),
            (status = 404, description = "Not found"),
            (status = 500, description = "Internal error"),
        )
    )
]
#[get("/get/get-rows?<index>&<timestamp>")]
pub async fn get_rows(
    auth: GuardResult<GuardSnapshot>,
    index: usize,
    timestamp: i64,
) -> AppResult<Json<Row>> {
    let _ = auth?;
    tokio::task::spawn_blocking(move || {
        let start_time = Instant::now();
        let filtered_rows = TREE_SNAPSHOT
            .read_row(index, timestamp)
            .map_err(SnapshotReadError::into_app_error)?;
        let duration = format!("{:?}", start_time.elapsed());
        debug!(duration = &*duration; "Read rows: index = {index}");
        Ok(Json(filtered_rows))
    })
    .await
    .or_raise(|| (ErrorKind::Internal, "Failed to join blocking task"))?
}

/// Serve the scroll bar positions of a snapshot.
///
/// Returns one entry per year/month boundary in snapshot order, each naming the
/// `index` of the first entry in that bucket, so scroll bar positions map onto
/// dates without loading any rows.
///
/// Errors: 400 unknown or expired snapshot id — 401 missing, invalid, or
/// mismatched prefetch token.
#[utoipa::path(
        tag = "timeline",
        params(
            ("timestamp" = i64, Query, description = "Snapshot to read, identified by the timestamp returned by prefetch"),
        ),
        security(("bearer_token" = [])),
        extensions(("x-picasu-auth" = json!({
            "guards": ["GuardSnapshot"],
            "credentials": ["snapshot"],
            "admin": "none",
            "shareScope": "n-a",
            "effects": ["read"],
            "invariants": ["AUTH-7"]
        }))),
        responses(
            (status = 200, description = "Scroll bar data", body = Vec<ScrollBarData>),
            (status = 400, description = "Invalid input"),
            (status = 401, response = Unauthorized),
            (status = 404, description = "Not found"),
        )
    )
]
#[get("/get/get-scroll-bar?<timestamp>")]
pub fn get_scroll_bar(
    auth: GuardResult<GuardSnapshot>,
    timestamp: i64,
) -> AppResult<Json<Vec<ScrollBarData>>> {
    let _ = auth?;
    let scrollbar_data = TREE_SNAPSHOT
        .read_scrollbar(timestamp)
        .map_err(SnapshotReadError::into_app_error)?;
    Ok(Json(scrollbar_data))
}
