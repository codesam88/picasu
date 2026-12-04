use crate::model::abstract_data::AbstractData;
use crate::model::asset::AssetRecord;
use crate::model::metadata_record::compose_abstract_data;
use crate::openapi_components::Unauthorized;
use crate::router::auth::GuardAdmin;
use crate::router::{AppResult, GuardResult};
use crate::storage::db::{ASSET_BY_ID, METADATA_TABLE, TREE};
use redb::ReadableTable;
use rocket::get;
use rocket::response::stream::ByteStream;
use serde::Serialize;
#[derive(Debug, Serialize)]
pub struct ExportEntry {
    key: String,
    value: AbstractData,
}

/// Export the whole tree as JSON.
///
/// Applies no album, share or trash filtering. Streams a JSON array of
/// `{key, value}` entries — one per stored metadata row composed with its
/// identity record — served as `application/octet-stream`.
///
/// Corner cases: the response starts before iteration, so rows whose identity
/// record is missing or unparsable are skipped silently and the array may be
/// incomplete; a failure to start iterating answers with an `{"error":…}` body
/// instead of the array.
///
/// Errors: 400 invalid input — 401 no valid admin credentials — 500 the tables
/// could not be opened.
#[utoipa::path(
        tag = "timeline",
        security(("cookie_jwt" = [])),
        extensions(("x-picasu-auth" = json!({
            "guards": ["GuardAdmin"],
            "credentials": ["session"],
            "admin": "admin",
            "shareScope": "n-a",
            "effects": ["read"],
            "invariants": ["AUTH-11"]
        }))),
        responses(
            (status = 200, description = "Export data as JSON"),
            (status = 400, description = "Invalid input"),
            (status = 401, response = Unauthorized),
            (status = 500, description = "Internal error"),
        )
    )
]
#[get("/get/get-export")]
pub fn get_export(auth: GuardResult<GuardAdmin>) -> AppResult<ByteStream![Vec<u8>]> {
    let _ = auth?;
    let Ok(read_txn) = TREE.in_disk.begin_read() else {
        return Err(crate::error::AppError::new(
            crate::error::ErrorKind::Database,
            "Failed to begin read transaction",
        ));
    };
    let Ok(metadata_table) = read_txn.open_table(METADATA_TABLE) else {
        return Err(crate::error::AppError::new(
            crate::error::ErrorKind::Database,
            "Failed to open METADATA_TABLE",
        ));
    };
    let Ok(id_table) = read_txn.open_table(ASSET_BY_ID) else {
        return Err(crate::error::AppError::new(
            crate::error::ErrorKind::Database,
            "Failed to open ASSET_BY_ID",
        ));
    };
    let byte_stream = ByteStream! {
        // Open DB and prepare to iterate
        let Ok(iter) = metadata_table.iter() else {
            yield b"{\"error\":\"failed to iterate\"}".to_vec();
            return;
        };

        // Start the JSON array
        yield b"[".to_vec();
        let mut first = true;

        for entry_res in iter {
            let Ok((key, value)) = entry_res else {
                // Skip or handle the error
                continue;
            };

            // Compose each payload with its identity record so the export
            // keeps the full AbstractData shape.
            let Ok(Some(record_json)) = id_table.get(key.value()) else {
                continue;
            };
            let Ok(record) = serde_json::from_str::<AssetRecord>(record_json.value()) else {
                continue;
            };

            // Insert a comma if not the first element
            if !first {
                yield b",".to_vec();
            }
            first = false;

            // Build the ExportEntry. Album entries are censored before
            // serialization: share bearers are replaced with their
            // fingerprints, passwords are dropped, and absolute filesystem
            // paths are reduced to paths relative to the configured roots
            // (or omitted when no root matches).
            let mut value = compose_abstract_data(&record, Some(&value.value()));
            censor_for_export(&mut value);
            let export = ExportEntry {
                key: key.value().to_string(),
                value,
            };

            // Convert it to JSON
            let Ok(json_obj) = serde_json::to_string(&export) else {
                // Skip or handle the error
                continue;
            };

            // Stream it out
            yield json_obj.into_bytes();
        }

        // End the JSON array
        yield b"]".to_vec();
    };
    Ok(byte_stream)
}

/// Redact secrets and host-absolute paths from an exported record.
///
/// Composed views already carry the root-relative form, so a relative path is
/// kept verbatim. An absolute path (a legacy record, or a view built outside
/// the read-path composition) is reduced to its configured-root relative form
/// or omitted when no root matches, so no host path can reach the export.
fn censor_for_export(data: &mut AbstractData) {
    let image_home = crate::model::config::with_config(|c| c.image_home.clone());
    let users_home = crate::storage::files::get_resolved_users_home();

    let relativize = |p: &str| -> String {
        let path = std::path::Path::new(p);
        if !path.is_absolute() {
            return p.to_string();
        }
        for root in [image_home.as_deref(), users_home.as_deref()] {
            if let Some(root) = root
                && let Ok(rel) = path.strip_prefix(root)
            {
                return rel.to_string_lossy().into_owned();
            }
        }
        String::new()
    };

    match data {
        AbstractData::Image(img) => {
            if let Some(entry) = img.metadata.path.as_mut() {
                entry.file = relativize(&entry.file);
            }
        }
        AbstractData::Video(vid) => {
            if let Some(entry) = vid.metadata.path.as_mut() {
                entry.file = relativize(&entry.file);
            }
        }
        AbstractData::Album(alb) => {
            alb.metadata.dir_path = relativize(&alb.metadata.dir_path);
            // Replace share bearers with fingerprints and drop passwords.
            let mut censored = std::collections::HashMap::new();
            for share in alb.metadata.share_list.values() {
                let fp = share.fingerprint();
                let fp_key = arrayvec::ArrayString::<64>::from(&fp)
                    .expect("fingerprint fits in ArrayString<64>");
                let mut c = share.clone();
                c.url = fp_key;
                c.password = None;
                censored.insert(
                    arrayvec::ArrayString::<64>::from(&fp).expect("fingerprint fits"),
                    c,
                );
            }
            alb.metadata.share_list = censored;
        }
    }
}
