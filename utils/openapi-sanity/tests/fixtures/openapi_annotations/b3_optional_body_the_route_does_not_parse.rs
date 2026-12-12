// The failing B3 counterpart for an optional declared body: utoipa derives
// `required: false` from the `Option`, but the schema it advertises is still
// compared with what Rocket parses. Here `EditRatingData` is advertised and
// the route binds `AppConfig`, so every valid body the document describes is
// rejected.

/// Rate an asset.
#[utoipa::path(
        tag = "config",
        request_body = Option<EditRatingData>,
        responses(
            (status = 200, description = "Ok"),
        )
    )
]
#[post("/post/config", format = "json", data = "<json_data>")]
pub fn set_config(json_data: Json<AppConfig>) -> AppResult<Json<()>> {
    let _ = json_data;
    Ok(Json(()))
}
