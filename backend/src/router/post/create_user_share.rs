use rocket::post;
use rocket::serde::json::Json;
use serde::Deserialize;

use crate::auth::users::validate_user_id;
use crate::error::{AppError, ErrorKind};
use crate::model::user_share::{UserShare, UserSharePermission, UserShareSubject};
use crate::openapi_components::Unauthorized;
use crate::router::auth::{GuardMutate, GuardUser};
use crate::router::put::users_password::caller_identity;
use crate::router::{AppResult, GuardResult};
use crate::storage::user_shares::create_user_share;

/// Body for `POST /post/user-shares`. There is deliberately no `sharer`
/// field: the sharer is always the session caller (creation requires
/// caller == sharer), so a caller cannot mint a user share on another user's
/// tree. A body naming `sharer` is rejected by `deny_unknown_fields`.
/// The subject uses the shared [`UserShareSubject`] wire form
/// (`{"type": "root"}` or `{"type": "album", "albumId": "<id>"}`); V1
/// carries no expiry, password, or group flags.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateUserShareRequest {
    pub recipient: String,
    pub subject: UserShareSubject,
}

/// Share the caller-owned personal subject with `recipient` (read-only, v1).
///
/// The sharer is the session caller; the subject must resolve inside the
/// caller's own personal space (a root subject covers the caller's tree, an
/// album subject must name the caller's personal album). A duplicate user
/// share is an idempotent 200 with no revision bump.
///
/// Errors: 400 self-share or invalid `recipient` — 401 missing or invalid
/// credentials — 404 unknown `recipient`, missing album, or an album outside
/// the caller's personal tree (no oracle) — 405 read-only mode — 500
/// storage failure.
#[utoipa::path(
        tag = "auth",
        request_body = CreateUserShareRequest,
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
            (status = 200, description = "User share created (or already present)", body = UserShare),
            (status = 400, description = "Invalid input"),
            (status = 422, description = "Unprocessable entity"),
            (status = 401, response = Unauthorized),
            (status = 403, description = "Forbidden"),
            (status = 404, description = "Unknown recipient or album outside the caller's tree"),
            (status = 405, description = "Read-only mode"),
            (status = 500, description = "Internal error"),
        )
    )
]
#[post("/post/user-shares", data = "<body>")]
pub fn create_user_share_handler(
    auth: GuardResult<GuardUser>,
    mutation: GuardResult<GuardMutate>,
    body: Json<CreateUserShareRequest>,
) -> AppResult<Json<UserShare>> {
    let GuardUser { claims } = auth?;
    let _ = mutation?;
    let (caller, _) = caller_identity(&claims);
    let req = body.into_inner();
    // Normalize before persisting so the stored row and the 200 body agree
    // (validate_user_share trims as well; this keeps the echo identical).
    let user_share = UserShare {
        sharer: caller,
        recipient: validate_user_id(&req.recipient)?,
        subject: req.subject,
        permission: UserSharePermission::Read,
    };
    // An out-of-scope album subject fails closed as `PermissionDenied` in
    // storage; surface it as 404 like share minting, so a non-owner naming
    // another user's album learns nothing about that tree (no oracle).
    match create_user_share(&user_share) {
        Ok(_) => Ok(Json(user_share)),
        Err(e) if e.kind == ErrorKind::PermissionDenied => {
            Err(AppError::new(ErrorKind::NotFound, "Album not found"))
        }
        Err(e) => Err(e),
    }
}
