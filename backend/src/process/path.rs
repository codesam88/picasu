use crate::model::abstract_data::AbstractData;
use std::path::Path;

/// Clear the asset path `target` from `data`, touching nothing on disk.
/// Returns `true` if the record still holds its path (and should be
/// persisted), `false` once the path is gone.
///
/// A watcher-observed removal is metadata-only: the filesystem is
/// authoritative and has already changed, so the `.xmp` sidecar is left for
/// a re-created media file to inherit. See `docs/design.md`.
#[quint::operation("OP-12")]
pub fn clear_asset_path(data: &mut AbstractData, target: &Path) -> bool {
    // The wire path is root-relative; compare the rebuilt absolute form to the
    // watcher-observed filesystem path.
    let matches = data
        .absolute_source_path()
        .as_deref()
        .is_some_and(|path| path == target);

    let Some(path_slot) = data.path_mut() else {
        return false;
    };

    if matches {
        *path_slot = None;
    }

    path_slot.is_some()
}
