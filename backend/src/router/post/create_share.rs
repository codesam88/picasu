use crate::auth::password::hash_share_password;
use crate::error::{AppError, ErrorKind};
use crate::model::album::Share;
use crate::model::metadata_record::MetadataRecord;
use crate::openapi_components::Unauthorized;
use crate::process::dir_album::get_dir_path_for_album;
use crate::router::AppResult;
use crate::router::auth::GuardMutate;
use crate::router::auth::GuardUser;
use crate::router::put::users_password::caller_identity;
use crate::storage::db::TREE;
use crate::storage::files::share_mintable_to;
use crate::{router::GuardResult, storage::db::METADATA_TABLE};

use arrayvec::ArrayString;
use rand::RngExt;
use rand::distr::Alphanumeric;
use redb::{ReadableTable, WriteTransaction};
use rocket::post;
use rocket::serde::json::Json;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[derive(utoipa::ToSchema)]
pub struct CreateShare {
    #[schema(value_type = String)]
    pub album_id: ArrayString<64>,
    pub description: String,
    pub password: Option<String>,
    pub show_metadata: bool,
    pub show_download: bool,
    pub show_upload: bool,
    pub exp: i64,
}

/// Response payload for `POST /post/create_share`: the freshly minted bearer
/// (`link`) plus its non-secret fingerprint (`fingerprint`). The bearer is
/// used to build/show the share link; the fingerprint is the management
/// handle for edit/delete/reveal.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[derive(utoipa::ToSchema)]
pub struct CreateShareResponse {
    pub link: String,
    pub fingerprint: String,
}

/// Create a share for an album and return its generated id.
///
/// `albumId` must name an existing album row. The returned id is a freshly
/// generated 64-character lowercase alphanumeric string that becomes the
/// album's `shareList` key. `exp` is stored verbatim as unix seconds, where
/// `0` marks a share that never expires; `password`, `showMetadata`,
/// `showDownload` and `showUpload` are stored as posted and decide what later
/// requests carrying the share may do.
///
/// Corner cases: The id is generated, never supplied by the caller, so a
/// second share for the same album is a separate entry. Nothing is written
/// unless the album exists. The caller's user id is recorded as the share's
/// owner in the same transaction, which is what per-caller album listings
/// filter on.
///
/// Errors: 400 unusable request body — 401 missing or invalid credentials —
/// 404 `albumId` names no album — 405 read-only mode — 500 storage failure.
#[utoipa::path(
        tag = "albums",
        request_body = CreateShare,
        security(("cookie_jwt" = [])),
        extensions(("x-picasu-auth" = json!({
            "guards": ["GuardUser", "GuardMutate"],
            "credentials": ["session"],
            "admin": "any",
            "shareScope": "n-a",
            "effects": ["write"],
            "invariants": ["AUTH-11", "AUTH-12"]
        }))),
        responses(
            (status = 200, description = "Share link created", body = CreateShareResponse),
            (status = 400, description = "Invalid input"),
            (status = 422, description = "Unprocessable entity"),
            (status = 401, response = Unauthorized),
            (status = 403, description = "Forbidden"),
            (status = 404, description = "Album not found"),
            (status = 405, description = "Read-only mode"),
            (status = 500, description = "Internal error"),
        )
    )
]
#[post("/post/create_share", data = "<create_share>")]
pub async fn create_share(
    auth: GuardResult<GuardUser>,
    mutation: GuardResult<GuardMutate>,
    create_share: Json<CreateShare>,
) -> AppResult<rocket::serde::json::Json<CreateShareResponse>> {
    let GuardUser { claims } = auth?;
    let _ = mutation?;
    let (creator, _) = caller_identity(&claims);
    if let Ok(Some(record)) = crate::auth::users::user_record(&creator)
        && !record.shares_enabled
    {
        return Err(AppError::new(
            ErrorKind::PermissionDenied,
            "Sharing disabled",
        ));
    }
    let create_share_inner = create_share.into_inner();
    // Ownership check on the target album before any write: the album's
    // directory must be manageable by the caller (own personal or public).
    let album_dir = get_dir_path_for_album(create_share_inner.album_id)
        .ok_or_else(|| AppError::new(ErrorKind::NotFound, "Album not found"))?;
    if !share_mintable_to(&creator, &album_dir) {
        return Err(AppError::new(ErrorKind::NotFound, "Album not found"));
    }
    let creator_for_task = creator.clone();
    tokio::task::spawn_blocking(move || {
        let create_share = create_share_inner;
        let txn = TREE
            .in_disk
            .begin_write()
            .map_err(|e| AppError::from_err(ErrorKind::Database, e.into()))?;
        match create_and_insert_share(&txn, create_share, &creator_for_task) {
            Ok(resp) => {
                txn.commit()
                    .map_err(|e| AppError::from_err(ErrorKind::Database, e.into()))?;
                Ok(rocket::serde::json::Json(resp))
            }
            Err(err) => Err(err),
        }
    })
    .await
    .map_err(|e| AppError::from_err(ErrorKind::Internal, e.into()))?
}

fn create_and_insert_share(
    txn: &WriteTransaction,
    create_share: CreateShare,
    creator: &str,
) -> AppResult<CreateShareResponse> {
    let mut metadata_table = txn
        .open_table(METADATA_TABLE)
        .map_err(|e| AppError::from_err(ErrorKind::Database, e.into()))?;

    let album_opt = metadata_table
        .get(&*create_share.album_id)
        .map_err(|e| AppError::from_err(ErrorKind::Database, e.into()))?
        .and_then(|guard| match guard.value() {
            MetadataRecord::Album(album) => Some(album),
            _ => None,
        });

    match album_opt {
        Some(mut album) => {
            let link: String = rand::rng()
                .sample_iter(&Alphanumeric)
                .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
                .take(64)
                .map(char::from)
                .collect();
            let share_id = ArrayString::<64>::from(&link)
                .map_err(|_| AppError::new(ErrorKind::Internal, "Failed to create share ID"))?;
            let share = Share {
                url: share_id,
                description: create_share.description,
                password: create_share.password.map(|p| hash_share_password(&p)),
                show_metadata: create_share.show_metadata,
                show_download: create_share.show_download,
                show_upload: create_share.show_upload,
                exp: create_share.exp,
                created_by: creator.to_string(),
            };
            let fingerprint = share.fingerprint();
            album.share_list.insert(share_id, share);
            metadata_table
                .insert(&*create_share.album_id, MetadataRecord::Album(album))
                .map_err(|e| AppError::from_err(ErrorKind::Database, e.into()))?;
            Ok(CreateShareResponse { link, fingerprint })
        }
        None => Err(AppError::new(ErrorKind::NotFound, "Album not found")),
    }
}
