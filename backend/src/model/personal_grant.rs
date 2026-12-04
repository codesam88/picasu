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
///
/// The wire form is adjacently tagged (`{"type": "root"}` /
/// `{"type": "album", "albumId": "<id>"}`): the same shape the grant routes
/// accept and return, so request and response never diverge. Rows written
/// before the unification (external tagging) are still readable through the
/// legacy fallback in `storage::grants::decode_grant`; new rows are always
/// written in this form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "type", content = "albumId", rename_all = "lowercase")]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_shape_is_adjacently_tagged_like_the_grant_routes() {
        assert_eq!(
            serde_json::to_value(GrantSubject::Root).expect("serialize root"),
            serde_json::json!({"type": "root"})
        );
        assert_eq!(
            serde_json::to_value(GrantSubject::Album("a".to_string())).expect("serialize album"),
            serde_json::json!({"type": "album", "albumId": "a"})
        );
        // Request and response bodies share this shape: a response must parse
        // with the request schema and vice versa.
        let response = serde_json::json!({
            "grantor": "alice", "grantee": "bob",
            "subject": {"type": "album", "albumId": "a"},
            "permission": "read",
        });
        let grant: PersonalGrant =
            serde_json::from_value(response).expect("response parses as a grant");
        assert_eq!(grant.subject, GrantSubject::Album("a".to_string()));
    }
}
