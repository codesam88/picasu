use crate::{model::abstract_data::AbstractData, process::misc::small_width_height};
use anyhow::{Context, Result, anyhow};
use image::{DynamicImage, RgbImage};
use jpeg_encoder::{ColorType, Encoder, SamplingFactor};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

/// Grid thumbnail short side.
const THUMB_SHORT_SIDE: u32 = 320;
/// Grid thumbnail JPEG quality.
const THUMB_QUALITY: u8 = 75;

/// Sequence number for temporary thumbnails. Duplicate uploads index the same
/// content-addressed path concurrently, so two writers must never pick the
/// same temporary name.
static TEMP_FILE_SEQ: AtomicU64 = AtomicU64::new(0);

/// Generate a JPEG thumbnail for an **image** asset, propagating
/// every error with clear human‑readable context strings.
///
/// The grid only displays tile-sized bytes, so the short side is capped at
/// [`THUMB_SHORT_SIDE`] and the JPEG is encoded explicitly at 4:2:0 chroma
/// subsampling.
#[quint::operation("OP-10")]
pub fn generate_thumbnail_for_image(
    abstract_data: &mut AbstractData,
    dynamic_image: &DynamicImage,
) -> Result<()> {
    let (thumbnail_width, thumbnail_height) = small_width_height(
        abstract_data.width(),
        abstract_data.height(),
        THUMB_SHORT_SIDE,
    );

    let thumbnail_image = dynamic_image
        .thumbnail_exact(thumbnail_width, thumbnail_height)
        .to_rgb8();

    // Resolve parent directory of the compressed path
    let compressed_path = abstract_data.compressed_path();
    let parent_path = compressed_path.parent().ok_or_else(|| {
        anyhow!(
            "failed to determine parent directory of {}",
            compressed_path.display()
        )
    })?;

    // Ensure the directory exists
    std::fs::create_dir_all(parent_path).context(format!(
        "failed to create directory tree {}",
        parent_path.display()
    ))?;

    // Persist the thumbnail as JPEG
    write_atomically(&compressed_path, |temp_path| {
        encode_jpeg(temp_path, &thumbnail_image, THUMB_QUALITY)
    })
    .with_context(|| {
        format!(
            "failed to save JPEG thumbnail to {}",
            compressed_path.display()
        )
    })?;

    Ok(())
}

/// Encode an RGB buffer as a baseline JPEG with an explicit quality and 4:2:0
/// chroma subsampling.
fn encode_jpeg(dest: &Path, image: &RgbImage, quality: u8) -> Result<()> {
    let width = u16::try_from(image.width())
        .map_err(|_| anyhow!("image width {} exceeds JPEG limits", image.width()))?;
    let height = u16::try_from(image.height())
        .map_err(|_| anyhow!("image height {} exceeds JPEG limits", image.height()))?;

    let mut bytes = Vec::new();
    {
        let mut encoder = Encoder::new(&mut bytes, quality);
        encoder.set_sampling_factor(SamplingFactor::R_4_2_0);
        encoder
            .encode(image.as_raw(), width, height, ColorType::Rgb)
            .map_err(|err| anyhow!("JPEG encoding failed: {err}"))?;
    }

    std::fs::write(dest, bytes).context("failed to write encoded JPEG")
}

/// Write `dest` through a temporary sibling and rename it into place.
///
/// The encoder writes the temp file and flushes it before this function
/// renames it into place, so writing `dest` directly would expose an empty or
/// partly written file for as long as the encode runs. The destination is
/// content-addressed and gets regenerated while the server is serving it: the
/// filesystem watcher re-indexes an upload a second or two after the upload
/// handler already indexed it, and rotating an image regenerates its thumbnail.
/// A concurrent `GET /object/compressed/...` would then read the half-written
/// file and answer HTTP 200 with a body that is not a complete JPEG — the
/// browser cannot decode it, and the frontend never retries, so the tile stays
/// blank.
///
/// Renaming within one directory is atomic, so readers only ever observe a
/// complete file: either the previous one or the new one.
///
/// Failures remove the temporary file so a failed write does not leave
/// partials behind next to the thumbnails.
fn write_atomically(dest: &Path, write: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    let file_name = dest.file_name().map_or_else(
        || String::from("thumbnail"),
        |name| name.to_string_lossy().into_owned(),
    );
    let seq = TEMP_FILE_SEQ.fetch_add(1, Ordering::Relaxed);
    let temp_path = dest.with_file_name(format!(".{file_name}.{}.{}.tmp", std::process::id(), seq));

    if let Err(err) = write(&temp_path) {
        let _ = std::fs::remove_file(&temp_path);
        return Err(err);
    }

    if let Err(err) = std::fs::rename(&temp_path, dest) {
        let _ = std::fs::remove_file(&temp_path);
        return Err(err).with_context(|| {
            format!(
                "failed to move JPEG thumbnail into place at {}",
                dest.display()
            )
        });
    }

    Ok(())
}
