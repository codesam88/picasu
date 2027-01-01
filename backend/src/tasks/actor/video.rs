use crate::model::abstract_data::AbstractData;
use crate::process::atomic_write::StagedFiles;
use crate::process::video::stage_compressed_video;
use anyhow::Result;
use log::debug;

/// Transcode the compressed form for one video asset. Returns the updated
/// record plus the transcode result plus the staged files; the caller commits
/// the staged files through the serial writer on success only.
pub fn video_task(mut abstract_data: AbstractData) -> (AbstractData, Result<()>, StagedFiles) {
    let hash = abstract_data.hash();
    match stage_compressed_video(&abstract_data) {
        Ok(staged) => {
            abstract_data.set_pending(false);
            debug!("transcoded {hash}");
            (abstract_data, Ok(()), staged)
        }
        Err(err) => {
            let err = err.context(format!(
                "video_task: video compression failed for hash: {hash}"
            ));
            (abstract_data, Err(err), StagedFiles::default())
        }
    }
}
