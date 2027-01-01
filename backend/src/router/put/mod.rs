// src/router/put/mod.rs
use rocket::Route;

pub mod admin_config;
#[cfg(test)]
pub mod album_reindex_gate;
pub mod assign_album;
pub mod edit_album;
pub mod edit_description;
pub mod edit_flags;
pub mod edit_rating;
pub mod edit_share;
pub mod edit_tag;
pub mod regenerate_thumbnail;
pub mod rotate_image;
pub mod users_admin;
pub mod users_disabled;
pub mod users_password;
pub mod users_sharing;
pub fn generate_put_routes() -> Vec<Route> {
    let r = routes![
        assign_album::assign_album,
        edit_album::set_album_cover,
        edit_album::set_album_title,
        edit_description::set_user_defined_description,
        edit_flags::edit_flags,
        edit_rating::edit_rating,
        edit_share::edit_share,
        edit_share::delete_share,
        edit_tag::edit_tag,
        regenerate_thumbnail::regenerate_thumbnail_with_frame,
        admin_config::update_admin_config_handler,
        users_password::set_user_password_handler,
        users_admin::set_user_admin_handler,
        users_disabled::set_user_disabled_handler,
        users_sharing::set_user_sharing_handler,
        rotate_image::rotate_image
    ];
    r
}
