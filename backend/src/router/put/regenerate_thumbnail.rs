use crate::error::{AppError, ErrorKind, ResultExt};
use crate::model::abstract_data::AbstractData;
use crate::openapi_components::Unauthorized;
use crate::process::misc::{generate_phash, generate_thumbhash};
use crate::process::thumbnail::generate_image_derivatives;
use crate::router::{AppResult, GuardResult};
use crate::storage::asset_store;
use crate::storage::files::write_gate;
use crate::tasks::batcher::flush_tree::FlushTreeTask;

use crate::router::auth::GuardMutate;
use crate::router::auth::GuardUser;
use crate::tasks::BATCH_COORDINATOR;
use anyhow::Result;
use arrayvec::ArrayString;
use log::info;
use rocket::form::{Errors, Form};
use rocket::fs::TempFile;

#[derive(FromForm, Debug)]
pub struct RegenerateThumbnailForm<'r> {
    /// Asset ID of the image to regenerate thumbnail for
    #[field(name = "asset_id")]
    pub asset_id: String,

    /// Frame file to use for thumbnail generation
    #[field(name = "frame")]
    pub frame: TempFile<'r>,
}

/// Replace an asset's derivative tiers with an uploaded frame.
///
/// The multipart body carries the `asset_id` and the `frame` file. The frame is
/// decoded once and rendered into both content-addressed tiers,
/// `object/thumb/<hash[0..2]>/<hash>.jpg` and
/// `object/preview/<hash[0..2]>/<hash>.jpg`, overwriting whatever was there.
/// `thumbhash`, `phash` and `updatedAt` are recomputed from the frame and
/// flushed.
///
/// Corner cases: the record is looked up and write-gated before the frame is
/// rendered, so an unknown or unwritable id leaves the derivative files
/// untouched. The stored dimensions, EXIF and `.albuminfo.xmp` sidecar are left
/// untouched.
///
/// Errors: 400 malformed multipart body or an `asset_id` longer than 64 bytes —
/// 401 missing or invalid credentials; share tokens are not accepted —
/// 404 `asset_id` names no asset record — 405 read-only mode — 500 frame decode,
/// derivative write, or storage failure.
#[utoipa::path(
        tag = "assets",
        request_body(content_type = "multipart/form-data", content = Object),
        security(("cookie_jwt" = [])),
        extensions(("x-picasu-auth" = json!({
            "guards": ["GuardUser", "GuardMutate"],
            "credentials": ["session"],
            "admin": "any",
            "shareScope": "n-a",
            "effects": ["write"],
            "invariants": ["AUTH-12"]
        }))),
        responses(
            (status = 200, description = "Thumbnail regenerated"),
            (status = 400, description = "Invalid input"),
            (status = 401, response = Unauthorized),
            (status = 403, description = "Forbidden"),
            (status = 405, description = "Read-only mode"),
            (status = 500, description = "Internal error"),
            (status = 404, description = "Not found"),
        )
    )
]
#[put("/put/regenerate-thumbnail-with-frame", data = "<form>")]
pub async fn regenerate_thumbnail_with_frame(
    auth: GuardResult<GuardUser>,
    mutation: GuardResult<GuardMutate>,
    form: Result<Form<RegenerateThumbnailForm<'_>>, Errors<'_>>,
) -> AppResult<()> {
    let GuardUser { claims } = auth?;
    let _ = mutation?;
    let (caller, _) = crate::router::put::users_password::caller_identity(&claims);
    let inner_form = match form {
        Ok(form) => form.into_inner(),
        Err(errors) => {
            let error_msg = errors
                .iter()
                .fold(String::from("Form parsing failed: "), |acc, e| {
                    format!("{acc}; {e}")
                });
            return Err(AppError::new(ErrorKind::InvalidInput, error_msg));
        }
    };

    if inner_form.asset_id.is_empty() {
        return Err(AppError::new(ErrorKind::InvalidInput, "Invalid asset_id"));
    }
    // Convert asset_id string to ArrayString
    let asset_id = ArrayString::<64>::from(&inner_form.asset_id)
        .map_err(|_| AppError::new(ErrorKind::InvalidInput, "Invalid asset_id length or format"))?;

    // Validate asset_id format before slicing
    let asset_id_str = asset_id.as_str();
    if asset_id_str.is_empty() || asset_id_str.len() < 2 {
        return Err(AppError::new(ErrorKind::InvalidInput, "Invalid asset_id"));
    }
    // Validate charset - only hex-like or alphanumeric typically; but be defensive
    if !asset_id_str
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(AppError::new(ErrorKind::InvalidInput, "Invalid asset_id"));
    }

    // Look up and gate BEFORE any file write
    let _abstract_data = tokio::task::spawn_blocking({
        let caller_gate = caller.clone();
        let asset_id_gate = inner_form.asset_id.clone();
        move || -> Result<AbstractData, AppError> {
            let abstract_data = asset_store::lookup_abstract_data_by_asset_id(&asset_id_gate)
                .or_raise(|| (ErrorKind::Database, "Failed to fetch DB record"))?
                .ok_or_else(|| AppError::new(ErrorKind::NotFound, "Asset not found"))?;
            if let Some(path) = abstract_data.visibility_path() {
                write_gate(&caller_gate, Some(&path), None).map_err(|_| {
                    AppError::new(ErrorKind::PermissionDenied, "Asset not writable")
                })?;
            }
            Ok(abstract_data)
        }
    })
    .await
    .or_raise(|| (ErrorKind::Internal, "Failed to spawn blocking task"))??;

    let frame_path = inner_form
        .frame
        .path()
        .map(std::path::Path::to_path_buf)
        .ok_or_else(|| AppError::new(ErrorKind::InvalidInput, "Frame file is missing"))?;

    let abstract_data = tokio::task::spawn_blocking(move || -> Result<AbstractData, AppError> {
        let abstract_data = asset_store::lookup_abstract_data_by_asset_id(&inner_form.asset_id)
            .or_raise(|| (ErrorKind::Database, "Failed to fetch DB record"))?
            .ok_or_else(|| AppError::new(ErrorKind::NotFound, "Asset not found"))?;

        let mut abstract_data = abstract_data;

        let frame_bytes = std::fs::read(&frame_path).map_err(|e| {
            AppError::new(
                ErrorKind::IO,
                format!("Failed to read frame {}: {e}", frame_path.display()),
            )
        })?;
        let dyn_img = image::load_from_memory(&frame_bytes).map_err(|e| {
            AppError::new(
                ErrorKind::IO,
                format!("Failed to decode frame {}: {e}", frame_path.display()),
            )
        })?;

        // Both tiers and the hashes describe the replacement frame.
        generate_image_derivatives(&abstract_data, &dyn_img)
            .or_raise(|| (ErrorKind::Internal, "Failed to generate derivatives"))?;
        abstract_data.set_thumbhash(generate_thumbhash(&dyn_img));
        abstract_data.set_phash(generate_phash(&dyn_img));
        abstract_data.update_update_at();

        Ok(abstract_data)
    })
    .await
    .or_raise(|| (ErrorKind::Internal, "Failed to spawn blocking task"))??;

    BATCH_COORDINATOR
        .execute_batch_waiting(FlushTreeTask::insert(vec![abstract_data]))
        .await
        .or_raise(|| (ErrorKind::Internal, "Failed to execute FlushTreeTask"))?;

    info!("Regenerating thumbnail successfully");
    Ok(())
}
