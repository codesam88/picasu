use rocket::get;
use rocket::serde::json::Json;

use crate::model::personal_grant::PersonalGrant;
use crate::openapi_components::Unauthorized;
use crate::router::auth::{GuardAdmin, GuardUser};
use crate::router::put::users_password::caller_identity;
use crate::router::{AppResult, GuardResult};
use crate::storage::grants::{list_all_grants, list_grants_by_grantor, list_grants_for_grantee};

/// List the grants the caller issued (outgoing).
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
            (status = 200, description = "Grants issued by the caller", body = Vec<PersonalGrant>),
            (status = 401, response = Unauthorized),
            (status = 403, description = "Forbidden"),
            (status = 500, description = "Internal error"),
        )
    )
]
#[get("/get/grants/outgoing")]
pub fn list_outgoing_grants(auth: GuardResult<GuardUser>) -> AppResult<Json<Vec<PersonalGrant>>> {
    let GuardUser { claims } = auth?;
    let (caller, _) = caller_identity(&claims);
    Ok(Json(list_grants_by_grantor(&caller)?))
}

/// List the grants the caller holds (incoming).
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
            (status = 200, description = "Grants held by the caller", body = Vec<PersonalGrant>),
            (status = 401, response = Unauthorized),
            (status = 403, description = "Forbidden"),
            (status = 500, description = "Internal error"),
        )
    )
]
#[get("/get/grants/incoming")]
pub fn list_incoming_grants(auth: GuardResult<GuardUser>) -> AppResult<Json<Vec<PersonalGrant>>> {
    let GuardUser { claims } = auth?;
    let (caller, _) = caller_identity(&claims);
    Ok(Json(list_grants_for_grantee(&caller)?))
}

/// List every grant (admin cleanup view, e.g. for disabled grantors).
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
            (status = 200, description = "All grants", body = Vec<PersonalGrant>),
            (status = 401, response = Unauthorized),
            (status = 500, description = "Internal error"),
        )
    )
]
#[get("/get/admin/grants")]
pub fn list_all_grants_handler(
    auth: GuardResult<GuardAdmin>,
) -> AppResult<Json<Vec<PersonalGrant>>> {
    let _ = auth?;
    Ok(Json(list_all_grants()?))
}
