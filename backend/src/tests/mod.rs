#[cfg(test)]
pub mod bootstrap;

#[cfg(test)]
mod backstop;

#[cfg(test)]
pub(crate) mod fixtures;

#[cfg(test)]
mod backend_api;

#[cfg(test)]
mod capabilities;

#[cfg(test)]
mod auth_users;

#[cfg(test)]
mod share_secrets;

#[cfg(test)]
pub(crate) mod share_ownership;

#[cfg(test)]
mod personal_reads;

#[cfg(test)]
mod user_shares;

#[cfg(test)]
mod user_share_lifecycle;

#[cfg(test)]
mod user_share_routes;

#[cfg(test)]
mod user_writes;

#[cfg(test)]
mod album_delta;

#[cfg(test)]
mod album_reindex_race;

#[cfg(test)]
mod enroll_gate;

#[cfg(test)]
mod register;

#[cfg(test)]
mod authz;

#[cfg(test)]
mod scenario_schema;

#[cfg(test)]
mod seeds;

#[cfg(test)]
mod torn_thumbnail;

#[cfg(test)]
mod lifecycle;

#[cfg(test)]
mod scan_abort;

#[cfg(test)]
mod staged_derivatives;

#[cfg(test)]
mod missing_source;

#[cfg(test)]
mod rotation;

#[cfg(test)]
mod root_relative_paths;

#[cfg(test)]
mod rebuild_home_move;

#[cfg(test)]
mod wire_paths;

#[cfg(test)]
mod matrix_negatives;

#[cfg(test)]
mod model_properties;

#[cfg(test)]
mod eventual_consistency_stateful;

#[cfg(test)]
mod openapi_contract;

#[cfg(test)]
mod openapi_parity;

#[cfg(test)]
mod r6_session_revocation;

#[cfg(test)]
mod architecture;

#[cfg(test)]
mod image_roots_backend;
