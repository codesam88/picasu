use rocket::get;
use rocket::serde::json::Json;

use crate::model::user_share::UserShare;
use crate::openapi_components::Unauthorized;
use crate::router::auth::{GuardAdmin, GuardUser};
use crate::router::put::users_password::caller_identity;
use crate::router::{AppResult, GuardResult};
use crate::storage::user_shares::{
    list_all_user_shares, list_user_shares_by_sharer, list_user_shares_for_recipient,
};

/// List the user shares the caller issued (outgoing).
///
/// Errors: 401 missing or invalid credentials — 500 storage failure.
#[utoipa::path(
        tag = "auth",
        security(("cookie_jwt" = [])),
        extensions(("x-picasu-auth" = json!({
            "guards": ["GuardUser"],
            "credentials": ["session"],
            "admin": "any",
            "shareScope": "n-a",
            "effects": ["read"],
            "invariants": ["AUTH-17"]
        }))),
        responses(
            (status = 200, description = "User shares issued by the caller", body = Vec<UserShare>),
            (status = 401, response = Unauthorized),
            (status = 403, description = "Forbidden"),
            (status = 500, description = "Internal error"),
        )
    )
]
#[get("/get/user-shares/outgoing")]
pub fn list_outgoing_user_shares(auth: GuardResult<GuardUser>) -> AppResult<Json<Vec<UserShare>>> {
    let GuardUser { claims } = auth?;
    let (caller, _) = caller_identity(&claims);
    Ok(Json(list_user_shares_by_sharer(&caller)?))
}

/// List the user shares the caller holds (incoming).
///
/// Errors: 401 missing or invalid credentials — 500 storage failure.
#[utoipa::path(
        tag = "auth",
        security(("cookie_jwt" = [])),
        extensions(("x-picasu-auth" = json!({
            "guards": ["GuardUser"],
            "credentials": ["session"],
            "admin": "any",
            "shareScope": "n-a",
            "effects": ["read"],
            "invariants": ["AUTH-17"]
        }))),
        responses(
            (status = 200, description = "User shares held by the caller", body = Vec<UserShare>),
            (status = 401, response = Unauthorized),
            (status = 403, description = "Forbidden"),
            (status = 500, description = "Internal error"),
        )
    )
]
#[get("/get/user-shares/incoming")]
pub fn list_incoming_user_shares(auth: GuardResult<GuardUser>) -> AppResult<Json<Vec<UserShare>>> {
    let GuardUser { claims } = auth?;
    let (caller, _) = caller_identity(&claims);
    Ok(Json(list_user_shares_for_recipient(&caller)?))
}

/// List every user share (admin cleanup view, e.g. for disabled sharers).
///
/// Admin-only: a non-admin, share, or missing credential is denied at
/// dispatch with 401.
///
/// Errors: 401 missing or invalid credentials, non-admin caller, or share
/// credentials — 500 storage failure.
#[utoipa::path(
        tag = "auth",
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
            (status = 200, description = "All user shares", body = Vec<UserShare>),
            (status = 401, response = Unauthorized),
            (status = 500, description = "Internal error"),
        )
    )
]
#[get("/get/admin/user-shares")]
pub fn list_all_user_shares_handler(
    auth: GuardResult<GuardAdmin>,
) -> AppResult<Json<Vec<UserShare>>> {
    let _ = auth?;
    Ok(Json(list_all_user_shares()?))
}
