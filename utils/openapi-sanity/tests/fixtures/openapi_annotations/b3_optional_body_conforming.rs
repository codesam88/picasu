// The conforming B3 fixture for an optional declared body. utoipa derives
// `required: false` from the declared `Option`, and B3 unwraps it to compare
// the named schema with the type the route's `Option<Json<T>>` argument binds.
//
// Every other shape B3 states it does not compare stays in `b3_conforming.rs`.

/// Create a directory album with an optional body.
#[utoipa::path(
        tag = "albums",
        request_body = Option<CreateDirAlbumData>,
        responses(
            (status = 200, description = "Ok"),
        )
    )
]
#[post("/post/create_dir_album", format = "json", data = "<json_data>")]
pub fn create_dir_album(json_data: Option<Json<CreateDirAlbumData>>) -> AppResult<String> {
    let _ = json_data;
    Ok(String::new())
}
