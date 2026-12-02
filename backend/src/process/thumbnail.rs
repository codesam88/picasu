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
/// Viewer preview short side.
pub(crate) const PREVIEW_SHORT_SIDE: u32 = 1080;
/// Viewer preview JPEG quality.
const PREVIEW_QUALITY: u8 = 80;

/// Sequence number for temporary thumbnails. Duplicate uploads index the same
/// content-addressed path concurrently, so two writers must never pick the
/// same temporary name.
static TEMP_FILE_SEQ: AtomicU64 = AtomicU64::new(0);

/// Generate a JPEG thumbnail for an **image** asset at the legacy
/// `compressed_path`.
///
/// The rotate mutation still reads and rewrites that path; the index pipeline
/// uses [`generate_image_derivatives`] instead.
#[quint::operation("OP-10")]
pub fn generate_thumbnail_for_image(
    abstract_data: &mut AbstractData,
    dynamic_image: &DynamicImage,
) -> Result<()> {
    let compressed_path = abstract_data.compressed_path();
    write_jpeg_derivative(
        &compressed_path,
        dynamic_image,
        THUMB_SHORT_SIDE,
        THUMB_QUALITY,
    )
    .with_context(|| {
        format!(
            "failed to save JPEG thumbnail to {}",
            compressed_path.display()
        )
    })
}

/// Generate the grid thumbnail and viewer preview for an **image** asset.
///
/// The grid tier is also written to the legacy `compressed_path` so the
/// existing route keeps serving until the thumb route replaces it.
// TODO(step-4): drop the legacy compressed_path write once the thumb route
// serves object/thumb.
pub fn generate_image_derivatives(
    abstract_data: &AbstractData,
    dynamic_image: &DynamicImage,
) -> Result<()> {
    let thumbnail = resized_rgb(dynamic_image, THUMB_SHORT_SIDE);
    let thumbnail_bytes = encode_jpeg(&thumbnail, THUMB_QUALITY)?;

    let thumb_path = abstract_data.thumb_path();
    write_bytes_atomically(&thumb_path, &thumbnail_bytes)
        .with_context(|| format!("failed to save JPEG thumbnail to {}", thumb_path.display()))?;

    let compressed_path = abstract_data.legacy_thumbnail_path();
    write_bytes_atomically(&compressed_path, &thumbnail_bytes).with_context(|| {
        format!(
            "failed to save legacy JPEG thumbnail to {}",
            compressed_path.display()
        )
    })?;

    generate_preview_for_image(abstract_data, dynamic_image)
}

/// Generate the viewer preview for an **image** asset.
///
/// The short side is capped at [`PREVIEW_SHORT_SIDE`] without upscaling and
/// the JPEG is encoded explicitly at 4:2:0 chroma subsampling.
pub fn generate_preview_for_image(
    abstract_data: &AbstractData,
    dynamic_image: &DynamicImage,
) -> Result<()> {
    let preview_path = abstract_data.preview_path();
    write_jpeg_derivative(
        &preview_path,
        dynamic_image,
        PREVIEW_SHORT_SIDE,
        PREVIEW_QUALITY,
    )
    .with_context(|| format!("failed to save JPEG preview to {}", preview_path.display()))
}

/// Resize `dynamic_image` to the requested short side.
fn resized_rgb(dynamic_image: &DynamicImage, short_side: u32) -> RgbImage {
    let (width, height) =
        small_width_height(dynamic_image.width(), dynamic_image.height(), short_side);
    dynamic_image.thumbnail_exact(width, height).to_rgb8()
}

/// Resize `dynamic_image`, encode it, and write the JPEG through
/// [`write_atomically`].
fn write_jpeg_derivative(
    dest: &Path,
    dynamic_image: &DynamicImage,
    short_side: u32,
    quality: u8,
) -> Result<()> {
    let encoded = resized_rgb(dynamic_image, short_side);
    let bytes = encode_jpeg(&encoded, quality)?;
    write_bytes_atomically(dest, &bytes)
}

/// Write JPEG bytes through [`write_atomically`].
fn write_bytes_atomically(dest: &Path, bytes: &[u8]) -> Result<()> {
    let parent_path = dest
        .parent()
        .ok_or_else(|| anyhow!("failed to determine parent directory of {}", dest.display()))?;
    std::fs::create_dir_all(parent_path).context(format!(
        "failed to create directory tree {}",
        parent_path.display()
    ))?;

    write_atomically(dest, |temp_path| {
        std::fs::write(temp_path, bytes).context("failed to write encoded JPEG")
    })
}

/// Encode an RGB buffer as a baseline JPEG with an explicit quality and 4:2:0
/// chroma subsampling.
fn encode_jpeg(image: &RgbImage, quality: u8) -> Result<Vec<u8>> {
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

    Ok(bytes)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::files::DATA_PATH;
    use arrayvec::ArrayString;
    use image::{ImageBuffer, Rgb};

    fn abstract_data(root: &Path, stem: &str, hash_byte: &str) -> (AbstractData, ArrayString<64>) {
        let source = root.join(format!("{stem}.jpg"));
        std::fs::write(&source, b"source placeholder").expect("write source placeholder");
        let hash: ArrayString<64> = hash_byte.repeat(32).parse().expect("64-char hash");
        let data = AbstractData::new(&source, hash).expect("abstract data");
        (data, hash)
    }

    #[test]
    fn preview_tier_caps_short_side_at_1080_and_never_upscales() {
        let dir = tempfile::tempdir().expect("tempdir");
        DATA_PATH
            .set(dir.path().to_path_buf())
            .expect("DATA_PATH must be free for this process");

        let (large, large_hash) = abstract_data(dir.path(), "large", "ab");
        let large_image =
            DynamicImage::ImageRgb8(ImageBuffer::from_pixel(1600, 1200, Rgb([90u8, 60, 30])));
        generate_preview_for_image(&large, &large_image).expect("generate large preview");

        let large_path = large.preview_path();
        assert_eq!(
            large_path,
            dir.path()
                .join(format!("object/preview/ab/{large_hash}.jpg"))
        );
        let decoded = image::open(&large_path).expect("decode large preview");
        assert_eq!(
            (decoded.width(), decoded.height()),
            (1440, 1080),
            "short side is capped at 1080"
        );

        let (small, small_hash) = abstract_data(dir.path(), "small", "cd");
        let small_image =
            DynamicImage::ImageRgb8(ImageBuffer::from_pixel(400, 300, Rgb([30u8, 60, 90])));
        generate_preview_for_image(&small, &small_image).expect("generate small preview");

        let small_path = small.preview_path();
        assert_eq!(
            small_path,
            dir.path()
                .join(format!("object/preview/cd/{small_hash}.jpg"))
        );
        let decoded = image::open(&small_path).expect("decode small preview");
        assert_eq!(
            (decoded.width(), decoded.height()),
            (400, 300),
            "a source below the cap is not upscaled"
        );
    }
}
