use crate::error::{AppError, ErrorKind, ResultExt};
use crate::openapi_components::Unauthorized;
use crate::process::dir_album::get_or_create_dir_album;
use crate::router::auth::GuardMutate;
use crate::router::auth::GuardUser;
use crate::router::{AppResult, GuardResult};
use crate::tasks::queue::submit_interactive_album;
use arrayvec::ArrayString;
use rocket::serde::{Deserialize, Serialize, json::Json};
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(utoipa::ToSchema)]
pub struct CreateDirAlbumData {
    #[schema(value_type = String)]
    pub parent_album_id: ArrayString<64>,
    /// A single path segment: no separator and no control character.
    #[schema(pattern = r"^[^/\\\x00-\x1F\x7F-\x9F]+$")]
    pub name: String,
}

/// Create `path` as a directory and register it as an album. An existing
/// directory is a client-facing conflict; every other failure is internal.
fn create_dir_and_register(path: &Path) -> Result<ArrayString<64>, AppError> {
    fs::create_dir(path).map_err(|e| {
        let kind = if e.kind() == std::io::ErrorKind::AlreadyExists {
            ErrorKind::Conflict
        } else {
            ErrorKind::Internal
        };
        AppError::new(kind, format!("Failed to create directory: {e}"))
    })?;
    get_or_create_dir_album(path.to_path_buf()).map_err(|e| {
        AppError::new(
            ErrorKind::Internal,
            format!("Failed to register album: {e}"),
        )
    })
}

/// Create a subdirectory under a dir-album and register it as an album.
///
/// `name` is trimmed and must be a single path segment — no separator, no `.`
/// or `..`. The directory is created directly under the existing parent
/// album's own directory, registered as an album, and the parent album is
/// refreshed before the response returns.
///
/// Corner cases: The new album's ID is returned as a string. A failure after
/// the directory was created but before the album was registered leaves the
/// empty directory behind.
///
/// Errors: 400 unusable `name`, or a `parentAlbumId` that names no dir-album —
/// 401 missing or invalid credentials — 405 read-only mode — 409 a directory
/// with that name already exists under the parent — 500 the album was not
/// registered or the parent not refreshed.
#[utoipa::path(
        tag = "albums",
        request_body = CreateDirAlbumData,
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
            (status = 200, description = "New album ID", body = String),
            (status = 400, description = "Invalid input"),
            (status = 404, description = "Not found"),
            (status = 422, description = "Unprocessable entity"),
            (status = 401, response = Unauthorized),
            (status = 403, description = "Forbidden"),
            (status = 405, description = "Read-only mode"),
            (status = 409, description = "A directory with that name already exists"),
            (status = 500, description = "Internal error"),
        )
    )
]
#[post("/post/create_dir_album", format = "json", data = "<json_data>")]
pub async fn create_dir_album(
    auth: GuardResult<GuardUser>,
    mutation: GuardResult<GuardMutate>,
    json_data: Json<CreateDirAlbumData>,
) -> AppResult<String> {
    let GuardUser { claims } = auth?;
    let _ = mutation?;
    let (caller, _) = crate::router::put::users_password::caller_identity(&claims);

    let data = json_data.into_inner();
    let parent_album_id = data.parent_album_id;

    let name = data.name.trim().to_string();
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.contains('/')
        || name.contains('\\')
        || name.chars().any(char::is_control)
    {
        return Err(AppError::new(ErrorKind::InvalidInput, "Invalid album name"));
    }

    let parent_dir =
        crate::process::dir_album::resolve_album_dir_str(parent_album_id.as_str(), &caller)
            .ok_or_else(|| AppError::new(ErrorKind::InvalidInput, "Parent album not found"))?;

    // Write gate: parent must be writable (refuses users_root and other users).
    crate::storage::files::write_gate(&caller, None, Some(&parent_dir))
        .map_err(|_| AppError::new(ErrorKind::PermissionDenied, "Parent album not writable"))?;

    let new_dir = parent_dir.join(&name);

    let new_album_id = tokio::task::spawn_blocking(move || create_dir_and_register(&new_dir))
        .await
        .or_raise(|| (ErrorKind::Internal, "Task failed"))??;

    submit_interactive_album(parent_album_id)
        .await
        .map_err(|e| {
            AppError::new(
                ErrorKind::Internal,
                format!("Failed to update parent album: {e:#}"),
            )
        })?;

    Ok(new_album_id.to_string())
}
