//! Storage and read-time resolution of identity-bound personal user shares.
//!
//! User share rows carry user ids and a stable subject only: no host paths are
//! persisted. Album subjects are resolved to current paths through the dir-
//! album helpers, so a later root-relative path migration needs no rewrite.

// Management helpers (create/revoke/prune/revision) are wired into routes in
// I4/I5; the lib target only consumes the read gate until then. Matches the
// file-level allow style in `auth/users.rs`.
#![allow(dead_code, clippy::must_use_candidate)]

use arrayvec::ArrayString;
use redb::{ReadTransaction, ReadableTable, TableError, WriteTransaction};
use std::collections::BTreeSet;
use std::path::Path;

use crate::auth::users::{user_record, validate_user_id};
use crate::error::{AppError, ErrorKind, ResultExt};
use crate::model::user_share::{UserShare, UserShareSubject};
use crate::process::dir_album::get_dir_path_for_album;
use crate::storage::db::{TREE, USER_SHARES, USER_SHARES_REVISION};
use crate::storage::files::{
    PathClassification, canonicalize_if_exists, classify_path, users_dir_for,
};

/// Length-prefixed key segments: user ids are only bounded by length, so a
/// separator character inside an id must not be able to forge another key.
fn user_share_key(recipient: &str, sharer: &str, subject: &UserShareSubject) -> String {
    format!(
        "{:03}:{}:{:03}:{}:{}",
        recipient.len(),
        recipient,
        sharer.len(),
        sharer,
        subject_key(subject)
    )
}

fn recipient_prefix(recipient: &str) -> String {
    format!("{:03}:{}:", recipient.len(), recipient)
}

fn subject_key(subject: &UserShareSubject) -> String {
    match subject {
        UserShareSubject::Root => "root".to_string(),
        UserShareSubject::Album(asset_id) => format!("album:{asset_id}"),
    }
}

/// Pre-unification external tagging (`"root"` / `{"album": "<id>"}`). Only
/// [`decode_user_share`] accepts it, and only for rows written before the
/// wire shape was unified.
#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum LegacyExternalSubject {
    Root,
    Album(String),
}

/// Stored subject may use the current adjacent tagging (`{"type": ...}`) or
/// the pre-unification external tagging. Trying the canonical form first
/// matters because [`UserShareSubject`]'s tagged deserializer rejects the
/// external string shape.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum LegacySubject {
    Canonical(UserShareSubject),
    External(LegacyExternalSubject),
}

/// Pre-unification row: the old `grantor`/`grantee` key names plus either
/// subject shape. Accepted only by [`decode_user_share`].
#[derive(serde::Deserialize)]
struct LegacyUserShare {
    #[serde(alias = "grantor")]
    sharer: String,
    #[serde(alias = "grantee")]
    recipient: String,
    subject: LegacySubject,
    permission: crate::model::user_share::UserSharePermission,
}

fn decode_user_share(value: &str) -> Result<UserShare, AppError> {
    if let Ok(user_share) = serde_json::from_str::<UserShare>(value) {
        return Ok(user_share);
    }
    // Fall back to the pre-unification forms so an old row degrades to its
    // stored user share instead of failing every listing and prune that scans
    // past it.
    let legacy: LegacyUserShare = serde_json::from_str(value)
        .map_err(|e| AppError::from_err(ErrorKind::Serialization, e.into()))?;
    Ok(UserShare {
        sharer: legacy.sharer,
        recipient: legacy.recipient,
        subject: match legacy.subject {
            LegacySubject::Canonical(subject) => subject,
            LegacySubject::External(LegacyExternalSubject::Root) => UserShareSubject::Root,
            LegacySubject::External(LegacyExternalSubject::Album(id)) => {
                UserShareSubject::Album(id)
            }
        },
        permission: legacy.permission,
    })
}

/// A missing table holds no rows; every other open failure is a database error.
fn open_user_shares(
    txn: &ReadTransaction,
) -> Result<Option<redb::ReadOnlyTable<&'static str, &'static str>>, AppError> {
    match txn.open_table(USER_SHARES) {
        Ok(table) => Ok(Some(table)),
        Err(TableError::TableDoesNotExist(_)) => Ok(None),
        Err(e) => Err(AppError::from_err(ErrorKind::Database, e.into())),
    }
}

fn bump_revision(txn: &WriteTransaction, recipient: &str) -> Result<u64, AppError> {
    let mut table = txn
        .open_table(USER_SHARES_REVISION)
        .or_raise(|| (ErrorKind::Database, "Failed to open USER_SHARES_REVISION"))?;
    let previous = table
        .get(recipient)
        .or_raise(|| (ErrorKind::Database, "Failed to read user share revision"))?;
    let next = previous.map_or(1, |guard| guard.value().wrapping_add(1));
    table
        .insert(recipient, next)
        .or_raise(|| (ErrorKind::Database, "Failed to write user share revision"))?;
    Ok(next)
}

/// Validate both ids, forbid self-shares, and require an album subject to be
/// an existing dir-album currently classified as the sharer's personal path.
/// Returns a normalized copy (ids trimmed by `validate_user_id`).
fn validate_user_share(user_share: &UserShare) -> Result<UserShare, AppError> {
    let sharer = validate_user_id(&user_share.sharer)?;
    let recipient = validate_user_id(&user_share.recipient)?;
    if sharer == recipient {
        return Err(AppError::new(
            ErrorKind::InvalidInput,
            "a user cannot share with themselves",
        ));
    }
    for id in [&sharer, &recipient] {
        if user_record(id)
            .or_raise(|| (ErrorKind::Database, "Failed to read user store"))?
            .is_none()
        {
            return Err(AppError::new(
                ErrorKind::NotFound,
                format!("unknown user: {id}"),
            ));
        }
    }

    if let UserShareSubject::Album(asset_id) = &user_share.subject {
        let id: ArrayString<64> = asset_id
            .parse()
            .map_err(|_| AppError::new(ErrorKind::NotFound, "album not found"))?;
        let dir = get_dir_path_for_album(id)
            .ok_or_else(|| AppError::new(ErrorKind::NotFound, "album not found"))?;
        if !matches!(
            classify_path(&dir),
            PathClassification::Personal { owner } if owner == sharer
        ) {
            return Err(AppError::new(
                ErrorKind::PermissionDenied,
                "user share subject is not a personal album of the sharer",
            ));
        }
    }

    Ok(UserShare {
        sharer,
        recipient,
        subject: user_share.subject.clone(),
        permission: user_share.permission,
    })
}

/// Insert a user share. Duplicate rows are an idempotent no-op: no second row and
/// no revision bump. Returns `true` only when a row was inserted.
///
/// # Errors
/// Returns `InvalidInput` for invalid or self-directed shares, `NotFound` for unknown
/// users or missing albums, `PermissionDenied` for out-of-scope albums, and
/// `Database`/`Serialization` for storage failures.
pub fn create_user_share(user_share: &UserShare) -> Result<bool, AppError> {
    let user_share = validate_user_share(user_share)?;
    let key = user_share_key(
        &user_share.recipient,
        &user_share.sharer,
        &user_share.subject,
    );
    let value = serde_json::to_string(&user_share)
        .map_err(|e| AppError::from_err(ErrorKind::Serialization, e.into()))?;

    let txn = TREE
        .in_disk
        .begin_write()
        .or_raise(|| (ErrorKind::Database, "Failed to begin user share write"))?;
    {
        let mut table = txn
            .open_table(USER_SHARES)
            .or_raise(|| (ErrorKind::Database, "Failed to open USER_SHARES"))?;
        if table
            .get(key.as_str())
            .or_raise(|| (ErrorKind::Database, "Failed to read user share row"))?
            .is_some()
        {
            return Ok(false);
        }
        table
            .insert(key.as_str(), value.as_str())
            .or_raise(|| (ErrorKind::Database, "Failed to insert user share row"))?;
    }
    bump_revision(&txn, &user_share.recipient)?;
    txn.commit()
        .or_raise(|| (ErrorKind::Database, "Failed to commit user share write"))?;
    Ok(true)
}

/// Remove one user share. Returns `false` (without a revision bump) when no such
/// row existed; the ids are still validated.
///
/// # Errors
/// Returns `InvalidInput` for invalid ids and `Database` for storage failures.
pub fn revoke_user_share(
    sharer: &str,
    recipient: &str,
    subject: &UserShareSubject,
) -> Result<bool, AppError> {
    let sharer = validate_user_id(sharer)?;
    let recipient = validate_user_id(recipient)?;
    let key = user_share_key(&recipient, &sharer, subject);

    let txn = TREE
        .in_disk
        .begin_write()
        .or_raise(|| (ErrorKind::Database, "Failed to begin user share revoke"))?;
    let removed = {
        let mut table = txn
            .open_table(USER_SHARES)
            .or_raise(|| (ErrorKind::Database, "Failed to open USER_SHARES"))?;
        if table
            .get(key.as_str())
            .or_raise(|| (ErrorKind::Database, "Failed to read user share row"))?
            .is_some()
        {
            table
                .remove(key.as_str())
                .or_raise(|| (ErrorKind::Database, "Failed to remove user share row"))?;
            true
        } else {
            false
        }
    };
    if removed {
        bump_revision(&txn, &recipient)?;
    }
    txn.commit()
        .or_raise(|| (ErrorKind::Database, "Failed to commit user share revoke"))?;
    Ok(removed)
}

/// All user shares held by `recipient`, via a prefix scan over the recipient-keyed table.
///
/// # Errors
/// Returns `InvalidInput` for an invalid id and `Database`/`Serialization`
/// for storage failures.
pub fn list_user_shares_for_recipient(recipient: &str) -> Result<Vec<UserShare>, AppError> {
    let recipient = validate_user_id(recipient)?;
    let prefix = recipient_prefix(&recipient);
    let txn = TREE
        .in_disk
        .begin_read()
        .or_raise(|| (ErrorKind::Database, "Failed to begin user share read"))?;
    let Some(table) = open_user_shares(&txn)? else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for row in table
        .range(prefix.as_str()..)
        .or_raise(|| (ErrorKind::Database, "Failed to range scan user shares"))?
    {
        let (key, value) =
            row.or_raise(|| (ErrorKind::Database, "Failed to read user share row"))?;
        if !key.value().starts_with(&prefix) {
            break;
        }
        out.push(decode_user_share(value.value())?);
    }
    Ok(out)
}

/// All user shares issued by `sharer`. There is no sharer-prefixed index in v1;
/// this full scan is used by management/cleanup paths, not the read gate.
///
/// # Errors
/// Returns `InvalidInput` for an invalid id and `Database`/`Serialization`
/// for storage failures.
pub fn list_user_shares_by_sharer(sharer: &str) -> Result<Vec<UserShare>, AppError> {
    let sharer = validate_user_id(sharer)?;
    let txn = TREE
        .in_disk
        .begin_read()
        .or_raise(|| (ErrorKind::Database, "Failed to begin user share read"))?;
    let Some(table) = open_user_shares(&txn)? else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for row in table
        .iter()
        .or_raise(|| (ErrorKind::Database, "Failed to iterate user shares"))?
    {
        let (_, value) = row.or_raise(|| (ErrorKind::Database, "Failed to read user share row"))?;
        let user_share = decode_user_share(value.value())?;
        if user_share.sharer == sharer {
            out.push(user_share);
        }
    }
    Ok(out)
}

/// The per-recipient revision counter, defaulting to 0 when never written.
///
/// # Errors
/// Returns `InvalidInput` for an invalid id and `Database` for storage failures.
pub fn get_user_shares_revision(recipient: &str) -> Result<u64, AppError> {
    let recipient = validate_user_id(recipient)?;
    let txn = TREE
        .in_disk
        .begin_read()
        .or_raise(|| (ErrorKind::Database, "Failed to begin revision read"))?;
    match txn.open_table(USER_SHARES_REVISION) {
        Ok(table) => Ok(table
            .get(recipient.as_str())
            .or_raise(|| (ErrorKind::Database, "Failed to read user share revision"))?
            .map_or(0, |guard| guard.value())),
        Err(TableError::TableDoesNotExist(_)) => Ok(0),
        Err(e) => Err(AppError::from_err(ErrorKind::Database, e.into())),
    }
}

/// Remove every user share issued by `sharer` for `subject`; bump each affected
/// recipient once in the same write. Returns the number of rows removed.
///
/// # Errors
/// Returns `InvalidInput` for an invalid id and `Database`/`Serialization`
/// for storage failures.
pub fn prune_user_shares_for_subject(
    sharer: &str,
    subject: &UserShareSubject,
) -> Result<usize, AppError> {
    let sharer = validate_user_id(sharer)?;
    let txn = TREE
        .in_disk
        .begin_write()
        .or_raise(|| (ErrorKind::Database, "Failed to begin user share prune"))?;
    let (keys, recipients) = {
        let table = txn
            .open_table(USER_SHARES)
            .or_raise(|| (ErrorKind::Database, "Failed to open USER_SHARES"))?;
        let mut keys = Vec::new();
        let mut recipients = BTreeSet::new();
        for row in table
            .iter()
            .or_raise(|| (ErrorKind::Database, "Failed to iterate user shares"))?
        {
            let (key, value) =
                row.or_raise(|| (ErrorKind::Database, "Failed to read user share row"))?;
            let user_share = decode_user_share(value.value())?;
            if user_share.sharer == sharer && &user_share.subject == subject {
                keys.push(key.value().to_string());
                recipients.insert(user_share.recipient);
            }
        }
        (keys, recipients)
    };
    if !keys.is_empty() {
        let mut table = txn
            .open_table(USER_SHARES)
            .or_raise(|| (ErrorKind::Database, "Failed to open USER_SHARES"))?;
        for key in &keys {
            table
                .remove(key.as_str())
                .or_raise(|| (ErrorKind::Database, "Failed to remove user share row"))?;
        }
        for recipient in &recipients {
            bump_revision(&txn, recipient)?;
        }
    }
    let count = keys.len();
    txn.commit()
        .or_raise(|| (ErrorKind::Database, "Failed to commit user share prune"))?;
    Ok(count)
}

/// Remove every user share where `user_id` is either side; bump each surviving
/// recipient once in the same write. Returns the number of rows removed.
///
/// # Errors
/// Returns `InvalidInput` for an invalid id and `Database`/`Serialization`
/// for storage failures.
pub fn prune_user_shares_involving_user(user_id: &str) -> Result<usize, AppError> {
    let user_id = validate_user_id(user_id)?;
    let txn = TREE
        .in_disk
        .begin_write()
        .or_raise(|| (ErrorKind::Database, "Failed to begin user share prune"))?;
    let (keys, recipients) = {
        let table = txn
            .open_table(USER_SHARES)
            .or_raise(|| (ErrorKind::Database, "Failed to open USER_SHARES"))?;
        let mut keys = Vec::new();
        let mut recipients = BTreeSet::new();
        for row in table
            .iter()
            .or_raise(|| (ErrorKind::Database, "Failed to iterate user shares"))?
        {
            let (key, value) =
                row.or_raise(|| (ErrorKind::Database, "Failed to read user share row"))?;
            let user_share = decode_user_share(value.value())?;
            if user_share.sharer == user_id || user_share.recipient == user_id {
                keys.push(key.value().to_string());
                recipients.insert(user_share.recipient);
            }
        }
        (keys, recipients)
    };
    if !keys.is_empty() {
        let mut table = txn
            .open_table(USER_SHARES)
            .or_raise(|| (ErrorKind::Database, "Failed to open USER_SHARES"))?;
        for key in &keys {
            table
                .remove(key.as_str())
                .or_raise(|| (ErrorKind::Database, "Failed to remove user share row"))?;
        }
        for recipient in &recipients {
            bump_revision(&txn, recipient)?;
        }
    }
    let count = keys.len();
    txn.commit()
        .or_raise(|| (ErrorKind::Database, "Failed to commit user share prune"))?;
    Ok(count)
}

/// All user shares in the table, ordered by recipient key. Used by the admin
/// cleanup view; the read gate never calls this (it scopes by recipient).
///
/// # Errors
/// Returns `Database`/`Serialization` for storage failures.
pub fn list_all_user_shares() -> Result<Vec<UserShare>, AppError> {
    let txn = TREE
        .in_disk
        .begin_read()
        .or_raise(|| (ErrorKind::Database, "Failed to begin user share read"))?;
    let Some(table) = open_user_shares(&txn)? else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for row in table
        .iter()
        .or_raise(|| (ErrorKind::Database, "Failed to iterate user shares"))?
    {
        let (_, value) = row.or_raise(|| (ErrorKind::Database, "Failed to read user share row"))?;
        out.push(decode_user_share(value.value())?);
    }
    Ok(out)
}

/// The distinct sharers holding a row for `subject`. The row key starts
/// with the recipient, so a subject cannot be looked up directly: lifecycle
/// paths that prune by subject (permanent delete, out-of-scope move) derive
/// the sharer set from the rows that exist, then call
/// [`prune_user_shares_for_subject`] per sharer.
///
/// # Errors
/// Returns `Database`/`Serialization` for storage failures.
pub fn sharers_for_subject(subject: &UserShareSubject) -> Result<BTreeSet<String>, AppError> {
    let mut sharers = BTreeSet::new();
    for user_share in list_all_user_shares()? {
        if &user_share.subject == subject {
            sharers.insert(user_share.sharer);
        }
    }
    Ok(sharers)
}

/// Whether `caller` has a live user share from `owner` covering `path`. Both a
/// root user share and any album user share for the current resolved directory work;
/// a moved/out-of-scope album no longer covers its old or new path.
/// Storage or resolution errors fail closed.
pub fn can_read_personal_path(caller: &str, owner: &str, path: &Path) -> bool {
    if caller == owner {
        return true;
    }
    let Ok(user_shares) = list_user_shares_for_recipient(caller) else {
        return false;
    };
    can_read_personal_path_with_user_shares(caller, owner, path, &user_shares)
}

/// Batch form of [`can_read_personal_path`]: resolve `path` against a user share
/// list the caller fetched once (e.g. one prefetch or album listing), instead
/// of re-reading storage for every row. The list is a point-in-time snapshot;
/// its freshness is governed by the caller's user-shares revision cache key
/// (the signed `grantsRev` claim).
///
/// Fail-closed: a user share or resolution error leaves the path unreadable.
pub fn can_read_personal_path_with_user_shares(
    caller: &str,
    owner: &str,
    path: &Path,
    user_shares: &[UserShare],
) -> bool {
    if caller == owner {
        return true;
    }
    let path = canonicalize_if_exists(path);
    user_shares.iter().any(|user_share| {
        // The single-path form fetches by recipient; the batch form receives a
        // caller-supplied list, so bind both sides explicitly here.
        if user_share.recipient != caller || user_share.sharer != owner {
            return false;
        }
        match &user_share.subject {
            UserShareSubject::Root => {
                let Ok(root) = users_dir_for(&user_share.sharer) else {
                    return false;
                };
                path.starts_with(canonicalize_if_exists(&root))
            }
            UserShareSubject::Album(asset_id) => {
                let Ok(id) = asset_id.parse::<ArrayString<64>>() else {
                    return false;
                };
                let Some(dir) = get_dir_path_for_album(id) else {
                    return false;
                };
                if !matches!(
                    classify_path(&dir),
                    PathClassification::Personal { owner } if owner == user_share.sharer
                ) {
                    return false;
                }
                path.starts_with(canonicalize_if_exists(&dir))
            }
        }
    })
}

/// Whether `recipient` holds a whole-root user share from `sharer` in the
/// supplied snapshot. The My Albums roots view uses this to keep a grantor's
/// own root tile as the single entry: when the root is readable, its albums
/// are reached by navigating the root, not flattened into the roots grid.
pub fn has_root_user_share(recipient: &str, sharer: &str, user_shares: &[UserShare]) -> bool {
    user_shares.iter().any(|user_share| {
        user_share.recipient == recipient
            && user_share.sharer == sharer
            && matches!(user_share.subject, UserShareSubject::Root)
    })
}

#[cfg(test)]
mod decode_tests {
    use super::*;

    fn stored(sharer: &str, recipient: &str, subject: UserShareSubject) -> UserShare {
        UserShare {
            sharer: sharer.to_string(),
            recipient: recipient.to_string(),
            subject,
            permission: crate::model::user_share::UserSharePermission::Read,
        }
    }

    #[test]
    fn root_share_detection_binds_recipient_sharer_and_subject() {
        let shares = vec![
            stored("alice", "bob", UserShareSubject::Root),
            stored("alice", "bob", UserShareSubject::Album("id".to_string())),
        ];
        assert!(has_root_user_share("bob", "alice", &shares));
        assert!(!has_root_user_share("carol", "alice", &shares));
        assert!(!has_root_user_share("bob", "carol", &shares));

        let album_only = vec![stored(
            "alice",
            "bob",
            UserShareSubject::Album("id".to_string()),
        )];
        assert!(!has_root_user_share("bob", "alice", &album_only));
    }

    #[test]
    fn decode_accepts_canonical_and_legacy_wire_forms() {
        // Canonical adjacently-tagged form (what new rows store).
        let canonical = serde_json::to_string(&stored("alice", "bob", UserShareSubject::Root))
            .expect("serialize canonical");
        assert_eq!(
            decode_user_share(&canonical).expect("decode canonical"),
            stored("alice", "bob", UserShareSubject::Root)
        );
        // Pre-unification rows: old external subject tagging, and/or the old
        // `grantor`/`grantee` key names. Every combination reads back.
        for (legacy, expected) in [
            (
                r#"{"sharer":"alice","recipient":"bob","subject":"root","permission":"read"}"#,
                stored("alice", "bob", UserShareSubject::Root),
            ),
            (
                r#"{"sharer":"alice","recipient":"carol","subject":{"album":"a"},"permission":"read"}"#,
                stored("alice", "carol", UserShareSubject::Album("a".to_string())),
            ),
            (
                r#"{"grantor":"alice","grantee":"bob","subject":"root","permission":"read"}"#,
                stored("alice", "bob", UserShareSubject::Root),
            ),
            (
                r#"{"grantor":"alice","grantee":"carol","subject":{"album":"a"},"permission":"read"}"#,
                stored("alice", "carol", UserShareSubject::Album("a".to_string())),
            ),
            (
                r#"{"grantor":"alice","grantee":"bob","subject":{"type":"root"},"permission":"read"}"#,
                stored("alice", "bob", UserShareSubject::Root),
            ),
        ] {
            assert_eq!(
                decode_user_share(legacy).expect("legacy row must decode"),
                expected,
                "legacy form: {legacy}"
            );
        }
        assert!(decode_user_share(r#"{"sharer":"alice"}"#).is_err());
    }
}
