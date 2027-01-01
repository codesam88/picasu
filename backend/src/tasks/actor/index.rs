use anyhow::anyhow;
use log::{debug, error, warn};

use crate::process::atomic_write::StagedFiles;
use crate::{model::abstract_data::AbstractData, process::index::process_media_info};

/// The outcome of the index stage: the processed record plus the pipeline
/// result. The caller flushes `data` through the serial writer in both cases
/// — on failure the record is an error-marked placeholder (`pending`) that
/// must still be visible — and then returns `result` to the caller.
pub(crate) struct IndexOutcome {
    pub data: AbstractData,
    pub result: anyhow::Result<()>,
    pub staged: StagedFiles,
}

pub(crate) fn index_task_match(abstract_data: AbstractData) -> IndexOutcome {
    let hash = abstract_data.hash();
    let outcome = index_task(abstract_data);
    let source_gone = !outcome
        .data
        .path()
        .is_some_and(|entry| std::path::Path::new(&entry.file).exists());
    match outcome.result {
        Ok(()) => debug!("indexed {hash}"),
        Err(ref e) if source_gone && crate::error::is_not_found(e) => {
            debug!("index skipped {hash}: source file no longer exists");
        }
        Err(ref e) => error!("indexing failed {hash}: {e:#}"),
    }
    outcome
}

fn index_task(mut abstract_data: AbstractData) -> IndexOutcome {
    let hash = abstract_data.hash();
    // Path-primary records hold a single file entry.
    let Some(path) = abstract_data.path().map(|entry| entry.file.clone()) else {
        return IndexOutcome {
            data: abstract_data,
            result: Err(anyhow!("record has no path for hash: {hash}")),
            staged: StagedFiles::default(),
        };
    };

    if !matches!(abstract_data.ext_type(), "image" | "video") {
        let ext = abstract_data.ext_type().to_string();
        return IndexOutcome {
            data: abstract_data,
            result: Err(anyhow!("unsupported file type: {ext}")),
            staged: StagedFiles::default(),
        };
    }

    debug!("indexing {} {hash}: {path}", abstract_data.ext_type());

    let is_image = abstract_data.is_image();
    // One shared pipeline for both orchestration modes: the incremental index
    // here, the filesystem rebuild in `crate::process::rebuild`.
    let staged = match process_media_info(&mut abstract_data) {
        Ok(staged) => staged,
        Err(e) => {
            if crate::error::is_not_found(&e) && !std::path::Path::new(&path).exists() {
                // The file was moved or deleted after the walk reached it. The
                // record stays unflagged; the sweep prunes the stale path.
                // process_media_info returns StagedFiles only on success; a
                // partial stage drops its own temps on the error path.
                return IndexOutcome {
                    data: abstract_data,
                    result: Err(e),
                    staged: StagedFiles::default(),
                };
            }
            debug!(
                "Failed {} data dump: {abstract_data:#?}",
                abstract_data.ext_type()
            );
            // Keep the file visible as an error-marked placeholder instead of
            // dropping it: identity + a `pending` payload are flushed through
            // the normal store path so the row remains album-filterable and
            // downloadable with a tooltip.
            warn!(
                "indexing failed for {} (hash {}, path {}): {e:#}",
                abstract_data.ext_type(),
                abstract_data.hash(),
                path
            );
            abstract_data.set_pending(true);
            let err = anyhow!(
                "failed to process {} metadata pipeline. Hash: {}, Path: {}: {e:#}",
                abstract_data.ext_type(),
                abstract_data.hash(),
                path
            );
            return IndexOutcome {
                data: abstract_data,
                result: Err(err),
                staged: StagedFiles::default(),
            };
        }
    };

    if !is_image {
        abstract_data.set_pending(true);
    }

    IndexOutcome {
        data: abstract_data,
        result: Ok(()),
        staged,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arrayvec::ArrayString;
    use std::path::Path;
    use std::sync::{LazyLock, Mutex};

    static LOG_LEVELS: LazyLock<Mutex<Vec<log::Level>>> = LazyLock::new(|| Mutex::new(Vec::new()));

    struct CapturingLogger;

    impl log::Log for CapturingLogger {
        fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
            metadata.level() <= log::Level::Warn
        }

        fn log(&self, record: &log::Record<'_>) {
            if self.enabled(record.metadata()) {
                LOG_LEVELS
                    .lock()
                    .expect("log capture poisoned")
                    .push(record.level());
            }
        }

        fn flush(&self) {}
    }

    fn capture_logs() {
        let _ = log::set_boxed_logger(Box::new(CapturingLogger));
        log::set_max_level(log::LevelFilter::Warn);
        LOG_LEVELS.lock().expect("log capture poisoned").clear();
    }

    fn error_logs() -> usize {
        LOG_LEVELS
            .lock()
            .expect("log capture poisoned")
            .iter()
            .filter(|level| **level == log::Level::Error)
            .count()
    }

    fn chain_has_not_found(err: &anyhow::Error) -> bool {
        err.chain().any(|cause| {
            cause
                .downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        })
    }

    fn data_with_path(path: &Path) -> AbstractData {
        let hash: ArrayString<64> = "ab".repeat(32).parse().expect("64-char hash");
        AbstractData::new(path, hash).expect("build abstract data")
    }

    #[test]
    fn missing_source_skips_index_without_pending_or_error_log() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("gone.jpg");
        std::fs::write(&path, b"placeholder").expect("write seed file");
        let data = data_with_path(&path);
        // The file vanished between the walk and the metadata read.
        std::fs::remove_file(&path).expect("remove source");

        capture_logs();
        let outcome = index_task_match(data);

        assert!(
            !outcome.data.pending(),
            "a vanished source must not produce a pending placeholder"
        );
        let err = outcome
            .result
            .expect_err("the ENOENT is reported internally so the caller can skip the flush");
        assert!(
            chain_has_not_found(&err),
            "the skip must be recognizable as ENOENT: {err:#}"
        );
        assert_eq!(
            error_logs(),
            0,
            "ENOENT during a scan must not be logged as ERROR"
        );
    }

    #[test]
    fn decode_failure_keeps_pending_and_error_log() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("corrupt.jpg");
        std::fs::write(&path, b"not an image").expect("write corrupt source");
        let data = data_with_path(&path);

        capture_logs();
        let outcome = index_task_match(data);

        assert!(
            outcome.data.pending(),
            "a real decode failure still needs a placeholder"
        );
        let err = outcome.result.expect_err("a corrupt image must still fail");
        assert!(
            !chain_has_not_found(&err),
            "a decode failure is not a vanished file: {err:#}"
        );
        assert_eq!(
            error_logs(),
            1,
            "a genuine failure must still surface as ERROR"
        );
    }
}
