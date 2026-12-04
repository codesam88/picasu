use rocket::get;
use rocket::serde::json::Json;
use serde::{Deserialize, Serialize};

use crate::auth::users;
use crate::openapi_components::Unauthorized;
use crate::router::auth::GuardUser;
use crate::router::{AppError, AppResult, ErrorKind, GuardResult};

/// One entry of `GET /get/users`. An admin caller receives the full record;
/// a non-admin caller receives `userId` only (role-filtered listing).
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UserListEntry {
    pub user_id: String,
    // value_type = bool: the wire never carries null — the field is either a
    // boolean (admin caller) or absent (non-admin caller).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = bool)]
    pub admin: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = bool)]
    pub disabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = bool)]
    pub shares_enabled: Option<bool>,
}

/// List all users ordered by id, role-filtered by the caller.
///
/// An admin receives the full `{userId, admin, disabled, sharesEnabled}`
/// record per user; any other session receives `{userId}` only.
///
/// Password hashes are never exported. Share tokens are rejected with 401.
/// An empty store refuses with the window-aware enrollment hint (401 in all
/// states); enrollment state is served by GET /get/server-info.
///
/// Errors: 401 missing or invalid session, share token, or empty store —
/// 500 storage failure.
#[utoipa::path(
        tag = "auth",
        security(("cookie_jwt" = [])),
        extensions(("x-picasu-auth" = json!({
            "guards": ["GuardUser"],
            "credentials": ["session"],
            "admin": "any",
            "shareScope": "n-a",
            "effects": ["read"],
            "invariants": ["AUTH-11"]
        }))),
        responses(
            (status = 200, description = "User list (admin: full entries; non-admin: userId only)", body = Vec<UserListEntry>),
            (status = 401, response = Unauthorized),
            (status = 403, description = "Forbidden"),
            (status = 500, description = "Internal error"),
        )
    )
]
#[get("/get/users")]
pub fn list_users_handler(auth: GuardResult<GuardUser>) -> AppResult<Json<Vec<UserListEntry>>> {
    // An empty store has no admins: refuse with the window-aware enrollment
    // hint (401) before consulting the guard, whose own empty-store refusal
    // is a privilege-tier 403. This route's contract is 401 in all states
    // (docs/auth.md); enrollment state is served by GET /get/server-info.
    if crate::auth::user_store::count(&users::user_store_path()) == 0 {
        return Err(AppError::new(
            ErrorKind::Auth,
            crate::router::auth::not_enrolled_message(),
        ));
    }
    let auth = auth?;
    let is_admin = auth.claims.is_admin();
    let rows = users::list_users().map_err(|e| AppError::from_err(ErrorKind::Database, e))?;
    Ok(Json(
        rows.into_iter()
            .map(|(user_id, record)| UserListEntry {
                user_id,
                admin: is_admin.then_some(record.admin),
                disabled: is_admin.then_some(record.disabled),
                shares_enabled: is_admin.then_some(record.shares_enabled),
            })
            .collect(),
    ))
}

#[cfg(test)]
mod tests {
    use arrayvec::ArrayString;
    use rocket::http::{Cookie, Status};
    use serde_json::Value;

    use crate::model::album::{ResolvedShare, Share};
    use crate::router::auth::ClaimsSession;
    use crate::router::post::users_register::UserSummary;
    use crate::tests::bootstrap::{cookie, lock, setup};

    #[test]
    fn admin_lists_users_without_hashes() {
        let _g = lock();
        let client = setup();
        crate::auth::users::create_user("s4c-bob", false).expect("seed bob");
        crate::auth::users::create_user("s4c-root", true).expect("seed root");
        let resp = client
            .get("/get/users")
            .cookie(cookie("s4c-root", true))
            .dispatch();
        assert_eq!(resp.status(), Status::Ok);
        let body = resp.into_string().expect("body");
        assert!(
            !body.contains("hash") && !body.contains("salt"),
            "hashes must never be exported: {body}"
        );
        let listed: Vec<UserSummary> = serde_json::from_str(&body).expect("user list body");
        assert_eq!(
            listed,
            vec![
                UserSummary {
                    user_id: "s4c-bob".to_string(),
                    admin: false,
                    disabled: false,
                    shares_enabled: true,
                },
                UserSummary {
                    user_id: "s4c-root".to_string(),
                    admin: true,
                    disabled: false,
                    shares_enabled: true,
                },
            ]
        );
    }

    /// Role-filtered list: a non-admin session is admitted but sees only
    /// `userId` per entry — no `admin`, `disabled` or `sharesEnabled`
    /// fields leak to non-admin callers.
    #[test]
    fn non_admin_list_returns_ids_only() {
        let _g = lock();
        let client = setup();
        crate::auth::users::create_user("s4c-bob", false).expect("seed bob");
        crate::auth::users::create_user("s4c-root", true).expect("seed root");

        let resp = client
            .get("/get/users")
            .cookie(cookie("s4c-bob", false))
            .dispatch();
        assert_eq!(resp.status(), Status::Ok, "non-admin session is admitted");
        let body = resp.into_string().expect("body");
        let listed: Vec<Value> = serde_json::from_str(&body).expect("user list body");
        assert_eq!(listed.len(), 2, "both users listed, got {body}");
        for entry in &listed {
            let obj = entry.as_object().expect("list entry object");
            assert_eq!(
                obj.keys().collect::<Vec<_>>(),
                vec!["userId"],
                "ids only for non-admin, got {body}"
            );
        }
        let ids: Vec<&str> = listed.iter().filter_map(|e| e["userId"].as_str()).collect();
        assert!(
            ids.contains(&"s4c-bob") && ids.contains(&"s4c-root"),
            "got {ids:?}"
        );
    }

    /// Share-role tokens are not session credentials: `GuardUser` rejects
    /// them with 401 regardless of the route's role filter.
    #[test]
    fn share_token_caller_is_401() {
        let _g = lock();
        let client = setup();
        crate::auth::users::create_user("s4c-root", true).expect("seed root");
        let share = Share {
            url: ArrayString::from("share-token-cookie").expect("fits"),
            description: String::new(),
            password: None,
            show_metadata: true,
            show_download: true,
            show_upload: false,
            exp: 0,
            created_by: String::new(),
        };
        let claims = ClaimsSession::new_share(ResolvedShare::new(
            ArrayString::from("album-id").expect("fits"),
            None,
            share,
        ));
        let resp = client
            .get("/get/users")
            .cookie(Cookie::new("jwt", claims.encode()))
            .dispatch();
        assert_eq!(resp.status(), Status::Unauthorized);
    }

    #[test]
    fn unauthenticated_list_is_401() {
        let _g = lock();
        let client = setup();
        crate::auth::users::create_user("s4c-root", true).expect("seed root");
        let resp = client.get("/get/users").dispatch();
        assert_eq!(resp.status(), Status::Unauthorized);
    }

    #[test]
    fn empty_store_with_flag_on_anonymous_is_401() {
        let _g = lock();
        let client = setup();
        assert_eq!(crate::auth::users::user_count().expect("count"), 0);
        // Enrollment state is served by GET /get/server-info; an empty
        // store has no admins, so this admin-only route refuses with the
        // window-aware enrollment hint in the body.
        let resp = client.get("/get/users").dispatch();
        assert_eq!(resp.status(), Status::Unauthorized);
    }
}
