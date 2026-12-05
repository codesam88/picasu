// src/router/get/mod.rs
use rocket::Route;

pub mod admin_config;
pub mod get_album_index;
pub mod get_config;
pub mod get_data;
pub mod get_export;
pub mod get_fs_completion;
pub mod get_img;
pub mod get_list;
pub mod get_metadata;
pub mod get_page;
pub mod get_prefetch;
pub mod get_share_token;
pub mod invites;
pub mod invites_limits;
pub mod self_profile;
pub mod user_shares;
// The probe handlers are registered only in test builds (see
// `generate_get_routes`); outside them they stay compiled — `#[utoipauto]` names
// their `__path_*` items unconditionally — but nothing mounts or calls them.
#[cfg_attr(not(test), allow(dead_code))]
pub mod get_test_probe;
pub mod server_info;
pub mod users;

/// The GET route table Rocket mounts.
///
/// The `/get/test/` probes are appended only in test builds: `routes!` takes
/// paths alone, so the gate is a `#[cfg(test)]`-gated extension of the list
/// rather than a `#[cfg]` on an entry. Handlers and annotations stay
/// unconditional so `#[utoipauto]` can name their `__path_*` items; the probe
/// paths are stripped from the published document afterwards.
pub fn generate_get_routes() -> Vec<Route> {
    #[cfg_attr(not(test), allow(unused_mut))]
    let mut routes = routes![
        get_list::get_tags,
        get_list::get_albums,
        get_data::get_data,
        get_data::get_rows,
        get_data::get_scroll_bar,
        get_metadata::get_metadata,
        get_img::thumb_file,
        get_img::preview_file,
        get_img::compressed_file,
        get_img::imported_file,
        get_page::redirect_to_photo,
        get_page::login,
        get_page::register,
        get_page::redirect_to_login,
        get_page::unauthorized,
        get_page::timeline,
        get_page::timeline_view,
        get_page::tags,
        get_page::albums,
        get_page::albums_view,
        get_page::my_albums,
        get_page::my_albums_view,
        get_page::album_page,
        get_page::share,
        get_page::shares,
        get_page::config,
        get_page::trashed,
        get_page::trashed_view,
        get_page::setting,
        get_page::favicon,
        get_page::videos,
        get_page::videos_view,
        get_page::service_worker,
        get_page::sregister_sw,
        get_page::spa_fallback,
        get_prefetch::prefetch,
        get_share_token::get_share_token,
        user_shares::list_outgoing_user_shares,
        user_shares::list_incoming_user_shares,
        user_shares::list_all_user_shares_handler,
        get_export::get_export,
        get_config::get_config_handler,
        get_config::export_config_handler,
        admin_config::get_admin_config_handler,
        admin_config::get_admin_config_export_handler,
        get_fs_completion::get_fs_completion,
        get_album_index::get_album_index_status,
        users::list_users_handler,
        server_info::server_info_handler,
        invites::list_invites_handler,
        invites_limits::invite_limits_handler,
        self_profile::get_self_profile_handler,
    ];

    #[cfg(test)]
    routes.extend(routes![
        get_test_probe::probe_record,
        get_test_probe::probe_dupe_group,
    ]);

    routes
}

#[cfg(test)]
mod tests {
    use super::generate_get_routes;

    /// The favorite/archived page routes were removed with the flags they
    /// exposed; no GET route may keep serving them.
    #[test]
    fn no_favorite_or_archived_page_routes() {
        let routes = generate_get_routes();
        let paths: Vec<&str> = routes.iter().map(|route| route.uri.path()).collect();

        for path in paths {
            assert!(
                !path.starts_with("/favorite"),
                "removed route re-registered: {path}"
            );
            assert!(
                !path.starts_with("/archived"),
                "removed route re-registered: {path}"
            );
        }
    }

    /// The trash view is the flag-based page that survives, so its routes
    /// must still be registered.
    #[test]
    fn trashed_page_routes_are_retained() {
        let routes = generate_get_routes();
        let paths: Vec<&str> = routes.iter().map(|route| route.uri.path()).collect();

        assert!(paths.contains(&"/trashed"), "/trashed must stay registered");
        assert!(
            paths.iter().any(|p| p.starts_with("/trashed/view")),
            "/trashed/view must stay registered"
        );
    }
}
