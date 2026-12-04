use rocket::post;
use rocket::serde::json::Json;
use serde::Deserialize;

use crate::auth::users::validate_user_id;
use crate::error::{AppError, ErrorKind};
use crate::model::personal_grant::{GrantPermission, GrantSubject, PersonalGrant};
use crate::openapi_components::Unauthorized;
use crate::router::auth::{GuardMutate, GuardUser};
use crate::router::put::users_password::caller_identity;
use crate::router::{AppResult, GuardResult};
use crate::storage::grants::create_grant;

/// Wire form of a grant subject: `{ "type": "root" }` for the grantor's
/// whole personal tree, or `{ "type": "album", "albumId": "<id>" }` for one
/// personal sub-album. V1 carries no expiry, password, or group flags.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(tag = "type", rename_all = "lowercase")]
pub(crate) enum GrantSubjectRequest {
    Root,
    Album {
        #[serde(rename = "albumId")]
        album_id: String,
    },
}

impl From<GrantSubjectRequest> for GrantSubject {
    fn from(req: GrantSubjectRequest) -> Self {
        match req {
            GrantSubjectRequest::Root => GrantSubject::Root,
            GrantSubjectRequest::Album { album_id } => GrantSubject::Album(album_id),
        }
    }
}

/// Body for `POST /post/grants`. There is deliberately no `grantor` field:
/// the grantor is always the session caller (creation requires
/// caller == grantor), so a caller cannot mint a grant on another user's
/// tree. A body naming `grantor` is rejected by `deny_unknown_fields`.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateGrantRequest {
    pub grantee: String,
    pub subject: GrantSubjectRequest,
}

/// Grant the caller-owned personal subject to `grantee` (read-only, v1).
///
/// The grantor is the session caller; the subject must resolve inside the
/// caller's own personal space (a root grant covers the caller's tree, an
/// album grant must name the caller's personal album). A duplicate grant is
/// an idempotent 200 with no revision bump.
///
/// Errors: 400 self-grant or invalid `grantee` — 401 missing or invalid
/// credentials — 404 unknown `grantee`, missing album, or an album outside
/// the caller's personal tree (no oracle) — 405 read-only mode — 500
/// storage failure.
#[utoipa::path(
        tag = "auth",
        request_body = CreateGrantRequest,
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
            (status = 200, description = "Grant created (or already present)", body = PersonalGrant),
            (status = 400, description = "Invalid input"),
            (status = 422, description = "Unprocessable entity"),
            (status = 401, response = Unauthorized),
            (status = 403, description = "Forbidden"),
            (status = 404, description = "Unknown grantee or album outside the caller's tree"),
            (status = 405, description = "Read-only mode"),
            (status = 500, description = "Internal error"),
        )
    )
]
#[post("/post/grants", data = "<body>")]
pub fn create_grant_handler(
    auth: GuardResult<GuardUser>,
    mutation: GuardResult<GuardMutate>,
    body: Json<CreateGrantRequest>,
) -> AppResult<Json<PersonalGrant>> {
    let GuardUser { claims } = auth?;
    let _ = mutation?;
    let (caller, _) = caller_identity(&claims);
    let req = body.into_inner();
    // Normalize before persisting so the stored row and the 200 body agree
    // (validate_grant trims as well; this keeps the echo identical).
    let grant = PersonalGrant {
        grantor: caller,
        grantee: validate_user_id(&req.grantee)?,
        subject: req.subject.into(),
        permission: GrantPermission::Read,
    };
    // An out-of-scope album subject fails closed as `PermissionDenied` in
    // storage; surface it as 404 like share minting, so a non-owner naming
    // another user's album learns nothing about that tree (no oracle).
    match create_grant(&grant) {
        Ok(_) => Ok(Json(grant)),
        Err(e) if e.kind == ErrorKind::PermissionDenied => {
            Err(AppError::new(ErrorKind::NotFound, "Album not found"))
        }
        Err(e) => Err(e),
    }
}
