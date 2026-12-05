//! Identity-bound user shares on a user's personal space. Stored as JSON in
//! the user-share table; no host paths are persisted here — subjects are the
//! personal root or a dir-album id, resolved against current paths at read
//! time.

use serde::{Deserialize, Serialize};

/// Access a user share conveys. V1 has exactly one value; a stored write
/// permission cannot be decoded, so it cannot be created or revived.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum UserSharePermission {
    Read,
}

/// What a user share covers. `Album` carries the stable dir-album id, never a
/// path.
///
/// The wire form is adjacently tagged (`{"type": "root"}` /
/// `{"type": "album", "albumId": "<id>"}`): the same shape the user-share
/// routes accept and return, so request and response never diverge. Rows
/// written before the unification (external tagging and/or the old
/// `grantor`/`grantee` key names) are still readable through the legacy
/// fallback in `storage::user_shares::decode_user_share`; new rows are always
/// written in this form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "type", content = "albumId", rename_all = "lowercase")]
pub enum UserShareSubject {
    Root,
    Album(String),
}

/// A durable read permission from `sharer` to `recipient`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct UserShare {
    pub sharer: String,
    pub recipient: String,
    pub subject: UserShareSubject,
    pub permission: UserSharePermission,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_shape_is_adjacently_tagged_like_the_user_share_routes() {
        assert_eq!(
            serde_json::to_value(UserShareSubject::Root).expect("serialize root"),
            serde_json::json!({"type": "root"})
        );
        assert_eq!(
            serde_json::to_value(UserShareSubject::Album("a".to_string()))
                .expect("serialize album"),
            serde_json::json!({"type": "album", "albumId": "a"})
        );
        // Request and response bodies share this shape: a response must parse
        // with the request schema and vice versa.
        let response = serde_json::json!({
            "sharer": "alice", "recipient": "bob",
            "subject": {"type": "album", "albumId": "a"},
            "permission": "read",
        });
        let user_share: UserShare =
            serde_json::from_value(response.clone()).expect("response parses as a user share");
        assert_eq!(user_share.subject, UserShareSubject::Album("a".to_string()));
        // The stored/response shape pins the unified key names and subject
        // form, so a future field rename cannot silently break old clients.
        assert_eq!(
            serde_json::to_value(&user_share).expect("serialize user share"),
            response
        );
    }
}
