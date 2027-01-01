use crate::process::atomic_write::StagedFiles;
use crate::process::thumbnail::stage_image_derivatives;
use anyhow::{Context, Result};

use crate::model::abstract_data::AbstractData;
use crate::process::exif::{generate_exif_for_image, generate_exif_for_video};
use crate::process::misc::{
    apply_rotation, decode_image_from_path, fix_image_orientation, fix_image_width_height,
    fix_video_width_height, generate_dynamic_image, generate_image_width_height, generate_phash,
    generate_thumbhash, small_width_height,
};
use crate::process::xmp::extract_xmp_data_from_file;

/// Run the metadata pipeline for one media asset, dispatching on its kind.
///
/// The single entry point for "derive this asset's metadata and its derived
/// data": the EXIF read, the sidecar-precedence XMP read, dimension fix-ups,
/// perceptual hashes and the on-disk thumbnail. Both orchestration modes go
/// through here — the incremental indexer in `crate::workflow`'s index stage
/// and the filesystem rebuild via [`crate::workflow::index_media_file`] — so there is one implementation of
/// that pipeline and no path where a rebuilt asset is described by different
/// rules than an indexed one.
///
/// A video's `pending` flag is deliberately *not* set here: that flag means
/// "the compressed form is not there yet", which is a property of the
/// transcoding step, not of the metadata read; the caller decides whether it
/// is going to transcode.
pub fn process_media_info(abstract_data: &mut AbstractData) -> Result<StagedFiles> {
    if abstract_data.is_image() {
        process_image_info(abstract_data)
    } else {
        process_video_info(abstract_data)
    }
}

/// Analyse the newly‑imported **image** and populate the `AbstractData` record.
pub fn process_image_info(abstract_data: &mut AbstractData) -> Result<StagedFiles> {
    // EXIF metadata extraction (non‑fallible)
    // Generate exif first, then assign it to avoid borrow issues
    let exif_data = generate_exif_for_image(abstract_data);
    if let Some(exif_vec) = abstract_data.exif_vec_mut() {
        *exif_vec = exif_data;
    }

    // Extract XMP metadata from sidecar (preferred) or embedded packet.
    let xmp = extract_xmp_data_from_file(&abstract_data.source_path());
    let xmp_rotation = xmp.rotation;
    abstract_data.tag_mut().extend(xmp.tags);
    if abstract_data.description().is_none() {
        abstract_data.set_description(xmp.description);
    }
    if abstract_data.rating().is_none() {
        abstract_data.set_rating(xmp.rating);
    }
    // Soft-delete state is durable in the sidecar, so an index/rebuild that
    // re-creates records from the filesystem keeps trashed items trashed.
    // It only ever sets the flag: no marker means not trashed, and a rebuild
    // must not silently un-trash what the flag says.
    if xmp.trashed {
        abstract_data.set_trashed(true);
    }

    // Decode image to DynamicImage
    let mut dynamic_image = generate_dynamic_image(abstract_data)
        .context("failed to decode image into DynamicImage")?;

    // Measure & possibly fix width/height
    let (width, height) = generate_image_width_height(&dynamic_image);
    abstract_data.set_width(width);
    abstract_data.set_height(height);
    fix_image_width_height(abstract_data);

    // Adjust orientation if required
    fix_image_orientation(abstract_data, &mut dynamic_image);
    // The sidecar's rotation is applied on top of the EXIF orientation, the
    // same transform the rotate endpoint baked into the compressed image.
    dynamic_image = apply_rotation(abstract_data, dynamic_image, xmp_rotation);

    // Compute perceptual hashes
    abstract_data.set_thumbhash(generate_thumbhash(&dynamic_image));
    abstract_data.set_phash(generate_phash(&dynamic_image));

    // Stage (but do not yet publish) the on-disk grid thumbnail and viewer
    // preview; the caller commits them after the flush gate.
    let staged = stage_image_derivatives(abstract_data, &dynamic_image)
        .context("failed to generate JPEG derivatives for image")?;

    Ok(staged)
}

/// Analyse the newly‑imported **video** and populate the `AbstractData` record.
pub fn process_video_info(abstract_data: &mut AbstractData) -> Result<StagedFiles> {
    // Extract EXIF‑like metadata via ffprobe
    let exif = generate_exif_for_video(abstract_data)
        .context("failed to extract video metadata via ffprobe")?;
    if let Some(exif_vec) = abstract_data.exif_vec_mut() {
        *exif_vec = exif;
    }

    // Extract XMP metadata from sidecar (preferred) or embedded packet.
    let xmp = extract_xmp_data_from_file(&abstract_data.source_path());
    abstract_data.tag_mut().extend(xmp.tags);
    if abstract_data.description().is_none() {
        abstract_data.set_description(xmp.description);
    }
    if abstract_data.rating().is_none() {
        abstract_data.set_rating(xmp.rating);
    }
    // Soft-delete state is durable in the sidecar, so an index/rebuild that
    // re-creates records from the filesystem keeps trashed items trashed.
    // It only ever sets the flag: no marker means not trashed, and a rebuild
    // must not silently un-trash what the flag says.
    if xmp.trashed {
        abstract_data.set_trashed(true);
    }

    // Get logical dimensions and fix if rotated
    let (width, height) = crate::process::video::generate_video_width_height(abstract_data)
        .context("failed to obtain video width/height")?;
    abstract_data.set_width(width);
    abstract_data.set_height(height);
    fix_video_width_height(abstract_data);

    // Extract the first frame at preview resolution for the poster
    // derivatives; the perceptual hash decodes the staged preview temp.
    let (width, height) = (abstract_data.width(), abstract_data.height());
    let (frame_width, frame_height) =
        small_width_height(width, height, crate::process::thumbnail::PREVIEW_SHORT_SIDE);
    let frame = crate::process::video::video_frame_image(
        abstract_data.source_path_string(),
        frame_width,
        frame_height,
    )
    .context("failed to extract the first video frame")?;

    // Stage (but do not yet publish) poster derivatives from the first frame.
    let poster_staged = crate::process::thumbnail::stage_image_derivatives(abstract_data, &frame)
        .context("failed to generate video poster derivatives")?;

    // Preserve the old semantics: the perceptual hash is over the published
    // preview JPEG, so decode the staged preview temp (same bytes the
    // published file will hold) instead of reusing the raw extracted frame.
    let preview_temp = poster_staged
        .temp_for(&abstract_data.preview_path())
        .ok_or_else(|| anyhow::anyhow!("missing staged preview derivative"))?;
    let dynamic_image = decode_image_from_path(preview_temp)
        .context("failed to decode staged preview for hashing")?;

    // Compute perceptual hashes
    abstract_data.set_thumbhash(generate_thumbhash(&dynamic_image));
    abstract_data.set_phash(generate_phash(&dynamic_image));

    Ok(poster_staged)
}
