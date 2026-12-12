// A9's failing fixture: top-level spellings utoipa's own grammar accepts
// that this crate's parser does not model. `path.rs` in utoipa-gen matches
// `method`, `tags` and `context_path` alongside the spellings section A
// reads, so each of these is legal in a compiling annotation — and each
// reaches no rule unless the parser records what it skipped. The body
// spelling once here is now modeled by B3.

/// Get the album.
#[utoipa::path(
        tag = "albums",
        method(GET),
        tags(["albums"]),
        context_path = "/api",
        responses(
            (status = 200, description = "Ok"),
        )
    )
]
#[get("/get/album")]
pub fn get_album() -> AppResult<String> {
    Ok(String::new())
}
