use serde::{Deserialize, Serialize};

use crate::{
    model::abstract_data::AbstractData, model::album::ResolvedShare, router::auth::ClaimsAsset,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseTimestamp {
    pub abstract_data: AbstractData,
    pub timestamp: i64,
    /// The path-primary asset ID for this record.
    pub asset_id: arrayvec::ArrayString<64>,
}

impl DatabaseTimestamp {
    pub fn with_asset_id(
        abstract_data: AbstractData,
        priority_list: &[&str],
        asset_id: arrayvec::ArrayString<64>,
    ) -> Self {
        let timestamp = abstract_data.compute_timestamp(priority_list);
        Self {
            abstract_data,
            timestamp,
            asset_id,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(utoipa::ToSchema)]
pub struct DataBaseTimestampReturn {
    #[schema(value_type = Object)]
    pub abstract_data: AbstractData,
    pub timestamp: i64,
    pub token: String,
    /// Path-primary asset ID.
    pub asset_id: String,
    /// For albums: the cover image's content hash (used for compressed
    /// thumbnail URL construction and token validation). `None` for media
    /// items or albums without a cover.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_hash: Option<String>,
}

impl DataBaseTimestampReturn {
    /// Create with `asset_id` included in the token for path-primary identity.
    /// For albums, `cover_content_hash` is the cover image's `object.id`
    /// (content hash), looked up from `METADATA_TABLE` by the cover's
    /// `asset_id`.  It is used for the token's `hash` claim (`GuardHash`
    /// validation) and exposed to the frontend for compressed thumbnail URL
    /// construction.
    #[allow(clippy::too_many_arguments, clippy::needless_pass_by_value)]
    pub fn with_asset_id(
        abstract_data: AbstractData,
        priority_list: &[&str],
        token_timestamp: i64,
        allow_original: bool,
        asset_id: arrayvec::ArrayString<64>,
        cover_content_hash: Option<arrayvec::ArrayString<64>>,
        caller: String,
        resolved_share_opt: Option<ResolvedShare>,
    ) -> Self {
        let timestamp = abstract_data.compute_timestamp(priority_list);
        let token = match &abstract_data {
            AbstractData::Image(img) => ClaimsAsset::new(
                img.object.id,
                asset_id,
                token_timestamp,
                allow_original,
                caller.clone(),
                resolved_share_opt.clone(),
            )
            .encode(),
            AbstractData::Video(vid) => ClaimsAsset::new(
                vid.object.id,
                asset_id,
                token_timestamp,
                allow_original,
                caller.clone(),
                resolved_share_opt.clone(),
            )
            .encode(),
            AbstractData::Album(album) => {
                // Album cover compressed path uses the cover's content hash.
                // The token must carry that hash so GuardHash can validate it.
                // Set allow_original = false: album covers have no independent
                // original — the asset_id in the token is the album's, not a
                // media asset, so original access would resolve to nothing.
                let token_hash =
                    cover_content_hash.unwrap_or(album.metadata.cover.unwrap_or(asset_id));
                ClaimsAsset::new(
                    token_hash,
                    asset_id,
                    token_timestamp,
                    false,
                    caller.clone(),
                    resolved_share_opt.clone(),
                )
                .encode()
            }
        };
        let cover_hash = cover_content_hash.map(|h| h.to_string());
        Self {
            abstract_data,
            timestamp,
            token,
            asset_id: asset_id.to_string(),
            cover_hash,
        }
    }
}

use arrayvec::ArrayString;
use bitcode::{Decode, Encode};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Decode, Encode)]
pub struct ReducedData {
    /// Path-primary asset ID.
    pub asset_id: ArrayString<64>,
    /// Content hash (blake3) of the media — compressed-thumbnail URLs and the
    /// serving token's `hash` claim.
    pub hash: ArrayString<64>,
    pub width: u32,
    pub height: u32,
    pub date: i64,
    /// Stored `object.update_at` — the `updated_at` cache-bust key for image
    /// URLs. Carried in the snapshot so lean list rows preserve it without a
    /// `METADATA_TABLE` read (rotate / regenerate-thumbnail rely on it).
    pub update_at: i64,
    /// Stored `object.pending` — true while a thumbnail/video frame is still
    /// being generated (rendered as the tile "processing" chip).
    pub pending: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, Decode, Encode)]
#[serde(rename_all = "camelCase")]
#[derive(utoipa::ToSchema)]
pub struct Prefetch {
    pub timestamp: i64,
    pub locate_to: Option<usize>,
    pub data_length: usize,
}

impl Prefetch {
    pub fn new(timestamp: i64, locate_to: Option<usize>, data_length: usize) -> Self {
        Self {
            timestamp,
            locate_to,
            data_length,
        }
    }
}

#[allow(clippy::struct_field_names)]
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Encode, Decode)]
#[serde(rename_all = "camelCase")]
#[derive(utoipa::ToSchema)]
pub struct DisplayElement {
    pub display_width: u32,
    pub display_height: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Encode, Decode)]
#[serde(rename_all = "camelCase")]
#[derive(utoipa::ToSchema)]
#[allow(clippy::struct_field_names)]
pub struct Row {
    pub start: usize,
    pub end: usize,
    pub display_elements: Vec<DisplayElement>,
    pub row_index: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
#[derive(utoipa::ToSchema)]
pub struct ScrollBarData {
    pub year: usize,
    pub month: usize,
    pub index: usize,
}

use chrono::Utc;

use std::path::Path;

/// The asset's file entry: the single source path and its timestamps,
/// assembled from the identity `AssetRecord` at composition time. `file` is
/// the stored root-relative form (no host prefix); internal consumers rebuild
/// the absolute path from the composed view's owning root. A view type for the
/// wire — never stored (the metadata payload holds no path; `AssetRecord` owns
/// the identity, including the trash flag).
#[derive(
    Debug, Default, Clone, PartialEq, Eq, Deserialize, Serialize, Decode, Encode, utoipa::ToSchema,
)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub file: String,
    pub modified: i64,
    pub scan_time: i64,
    /// Trash flag for the asset's file entry. The record is visible in the
    /// gallery while the path is live and in the trash view while it is
    /// trashed; a missing path (`path: None`) matches neither view. A newly
    /// discovered path is always live.
    pub is_trashed: bool,
}

impl FileEntry {
    pub fn new(file: &Path, modified: i64) -> Self {
        Self {
            file: file.to_string_lossy().into_owned(),
            modified,
            scan_time: Utc::now().timestamp_millis(),
            is_trashed: false,
        }
    }
}
