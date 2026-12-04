//! Identity-bound grants on a user's personal space. Stored as JSON in the
//! grant table; no host paths are persisted here — subjects are the personal
//! root or a dir-album id, resolved against current paths at read time.

use serde::{Deserialize, Serialize};

/// Access a grant conveys. V1 has exactly one value; a stored write
/// permission cannot be decoded, so it cannot be created or revived.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum GrantPermission {
    Read,
}

/// What a grant covers. `Album` carries the stable dir-album id, never a path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum GrantSubject {
    Root,
    Album(String),
}

/// A durable read permission from `grantor` to `grantee`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PersonalGrant {
    pub grantor: String,
    pub grantee: String,
    pub subject: GrantSubject,
    pub permission: GrantPermission,
}
