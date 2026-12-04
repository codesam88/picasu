//! Storage and read-time resolution of identity-bound personal grants.
//!
//! Grant rows carry user ids and a stable subject only: no host paths are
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
use crate::model::personal_grant::{GrantSubject, PersonalGrant};
use crate::process::dir_album::get_dir_path_for_album;
use crate::storage::db::{GRANTS_REVISION, PERSONAL_GRANTS, TREE};
use crate::storage::files::{
    PathClassification, canonicalize_if_exists, classify_path, users_dir_for,
};

/// Length-prefixed key segments: user ids are only bounded by length, so a
/// separator character inside an id must not be able to forge another key.
fn grant_key(grantee: &str, grantor: &str, subject: &GrantSubject) -> String {
    format!(
        "{:03}:{}:{:03}:{}:{}",
        grantee.len(),
        grantee,
        grantor.len(),
        grantor,
        subject_key(subject)
    )
}

fn grantee_prefix(grantee: &str) -> String {
    format!("{:03}:{}:", grantee.len(), grantee)
}

fn subject_key(subject: &GrantSubject) -> String {
    match subject {
        GrantSubject::Root => "root".to_string(),
        GrantSubject::Album(asset_id) => format!("album:{asset_id}"),
    }
}

/// Pre-unification external tagging (`"root"` / `{"album": "<id>"}`), accepted
/// only by [`decode_grant`] for rows written before the wire shape was
/// unified. New rows are always written in the canonical adjacently-tagged
/// form.
#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum LegacyGrantSubject {
    Root,
    Album(String),
}

#[derive(serde::Deserialize)]
struct LegacyGrant {
    grantor: String,
    grantee: String,
    subject: LegacyGrantSubject,
    permission: crate::model::personal_grant::GrantPermission,
}

fn decode_grant(value: &str) -> Result<PersonalGrant, AppError> {
    if let Ok(grant) = serde_json::from_str::<PersonalGrant>(value) {
        return Ok(grant);
    }
    // Fall back to the pre-unification external form so an old row degrades
    // to its stored grant instead of failing every listing and prune that
    // scans past it.
    let legacy: LegacyGrant = serde_json::from_str(value)
        .map_err(|e| AppError::from_err(ErrorKind::Serialization, e.into()))?;
    Ok(PersonalGrant {
        grantor: legacy.grantor,
        grantee: legacy.grantee,
        subject: match legacy.subject {
            LegacyGrantSubject::Root => GrantSubject::Root,
            LegacyGrantSubject::Album(id) => GrantSubject::Album(id),
        },
        permission: legacy.permission,
    })
}

/// A missing table holds no rows; every other open failure is a database error.
fn open_grants(
    txn: &ReadTransaction,
) -> Result<Option<redb::ReadOnlyTable<&'static str, &'static str>>, AppError> {
    match txn.open_table(PERSONAL_GRANTS) {
        Ok(table) => Ok(Some(table)),
        Err(TableError::TableDoesNotExist(_)) => Ok(None),
        Err(e) => Err(AppError::from_err(ErrorKind::Database, e.into())),
    }
}

fn bump_revision(txn: &WriteTransaction, grantee: &str) -> Result<u64, AppError> {
    let mut table = txn
        .open_table(GRANTS_REVISION)
        .or_raise(|| (ErrorKind::Database, "Failed to open GRANTS_REVISION"))?;
    let previous = table
        .get(grantee)
        .or_raise(|| (ErrorKind::Database, "Failed to read grant revision"))?;
    let next = previous.map_or(1, |guard| guard.value().wrapping_add(1));
    table
        .insert(grantee, next)
        .or_raise(|| (ErrorKind::Database, "Failed to write grant revision"))?;
    Ok(next)
}

/// Validate both ids, forbid self-grants, and require an album subject to be
/// an existing dir-album currently classified as the grantor's personal path.
/// Returns a normalized copy (ids trimmed by `validate_user_id`).
fn validate_grant(grant: &PersonalGrant) -> Result<PersonalGrant, AppError> {
    let grantor = validate_user_id(&grant.grantor)?;
    let grantee = validate_user_id(&grant.grantee)?;
    if grantor == grantee {
        return Err(AppError::new(
            ErrorKind::InvalidInput,
            "a user cannot grant to themselves",
        ));
    }
    for id in [&grantor, &grantee] {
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

    if let GrantSubject::Album(asset_id) = &grant.subject {
        let id: ArrayString<64> = asset_id
            .parse()
            .map_err(|_| AppError::new(ErrorKind::NotFound, "album not found"))?;
        let dir = get_dir_path_for_album(id)
            .ok_or_else(|| AppError::new(ErrorKind::NotFound, "album not found"))?;
        if !matches!(
            classify_path(&dir),
            PathClassification::Personal { owner } if owner == grantor
        ) {
            return Err(AppError::new(
                ErrorKind::PermissionDenied,
                "grant subject is not a personal album of the grantor",
            ));
        }
    }

    Ok(PersonalGrant {
        grantor,
        grantee,
        subject: grant.subject.clone(),
        permission: grant.permission,
    })
}

/// Insert a grant. Duplicate rows are an idempotent no-op: no second row and
/// no revision bump. Returns `true` only when a row was inserted.
///
/// # Errors
/// Returns `InvalidInput` for invalid or self-grants, `NotFound` for unknown
/// users or missing albums, `PermissionDenied` for out-of-scope albums, and
/// `Database`/`Serialization` for storage failures.
pub fn create_grant(grant: &PersonalGrant) -> Result<bool, AppError> {
    let grant = validate_grant(grant)?;
    let key = grant_key(&grant.grantee, &grant.grantor, &grant.subject);
    let value = serde_json::to_string(&grant)
        .map_err(|e| AppError::from_err(ErrorKind::Serialization, e.into()))?;

    let txn = TREE
        .in_disk
        .begin_write()
        .or_raise(|| (ErrorKind::Database, "Failed to begin grant write"))?;
    {
        let mut table = txn
            .open_table(PERSONAL_GRANTS)
            .or_raise(|| (ErrorKind::Database, "Failed to open PERSONAL_GRANTS"))?;
        if table
            .get(key.as_str())
            .or_raise(|| (ErrorKind::Database, "Failed to read grant row"))?
            .is_some()
        {
            return Ok(false);
        }
        table
            .insert(key.as_str(), value.as_str())
            .or_raise(|| (ErrorKind::Database, "Failed to insert grant row"))?;
    }
    bump_revision(&txn, &grant.grantee)?;
    txn.commit()
        .or_raise(|| (ErrorKind::Database, "Failed to commit grant write"))?;
    Ok(true)
}

/// Remove one grant. Returns `false` (without a revision bump) when no such
/// row existed; the ids are still validated.
///
/// # Errors
/// Returns `InvalidInput` for invalid ids and `Database` for storage failures.
pub fn revoke_grant(
    grantor: &str,
    grantee: &str,
    subject: &GrantSubject,
) -> Result<bool, AppError> {
    let grantor = validate_user_id(grantor)?;
    let grantee = validate_user_id(grantee)?;
    let key = grant_key(&grantee, &grantor, subject);

    let txn = TREE
        .in_disk
        .begin_write()
        .or_raise(|| (ErrorKind::Database, "Failed to begin grant revoke"))?;
    let removed = {
        let mut table = txn
            .open_table(PERSONAL_GRANTS)
            .or_raise(|| (ErrorKind::Database, "Failed to open PERSONAL_GRANTS"))?;
        if table
            .get(key.as_str())
            .or_raise(|| (ErrorKind::Database, "Failed to read grant row"))?
            .is_some()
        {
            table
                .remove(key.as_str())
                .or_raise(|| (ErrorKind::Database, "Failed to remove grant row"))?;
            true
        } else {
            false
        }
    };
    if removed {
        bump_revision(&txn, &grantee)?;
    }
    txn.commit()
        .or_raise(|| (ErrorKind::Database, "Failed to commit grant revoke"))?;
    Ok(removed)
}

/// All grants held by `grantee`, via a prefix scan over the grantee-keyed table.
///
/// # Errors
/// Returns `InvalidInput` for an invalid id and `Database`/`Serialization`
/// for storage failures.
pub fn list_grants_for_grantee(grantee: &str) -> Result<Vec<PersonalGrant>, AppError> {
    let grantee = validate_user_id(grantee)?;
    let prefix = grantee_prefix(&grantee);
    let txn = TREE
        .in_disk
        .begin_read()
        .or_raise(|| (ErrorKind::Database, "Failed to begin grant read"))?;
    let Some(table) = open_grants(&txn)? else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for row in table
        .range(prefix.as_str()..)
        .or_raise(|| (ErrorKind::Database, "Failed to range scan grants"))?
    {
        let (key, value) = row.or_raise(|| (ErrorKind::Database, "Failed to read grant row"))?;
        if !key.value().starts_with(&prefix) {
            break;
        }
        out.push(decode_grant(value.value())?);
    }
    Ok(out)
}

/// All grants issued by `grantor`. There is no grantor-prefixed index in v1;
/// this full scan is used by management/cleanup paths, not the read gate.
///
/// # Errors
/// Returns `InvalidInput` for an invalid id and `Database`/`Serialization`
/// for storage failures.
pub fn list_grants_by_grantor(grantor: &str) -> Result<Vec<PersonalGrant>, AppError> {
    let grantor = validate_user_id(grantor)?;
    let txn = TREE
        .in_disk
        .begin_read()
        .or_raise(|| (ErrorKind::Database, "Failed to begin grant read"))?;
    let Some(table) = open_grants(&txn)? else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for row in table
        .iter()
        .or_raise(|| (ErrorKind::Database, "Failed to iterate grants"))?
    {
        let (_, value) = row.or_raise(|| (ErrorKind::Database, "Failed to read grant row"))?;
        let grant = decode_grant(value.value())?;
        if grant.grantor == grantor {
            out.push(grant);
        }
    }
    Ok(out)
}

/// The per-grantee revision counter, defaulting to 0 when never written.
///
/// # Errors
/// Returns `InvalidInput` for an invalid id and `Database` for storage failures.
pub fn get_grants_revision(grantee: &str) -> Result<u64, AppError> {
    let grantee = validate_user_id(grantee)?;
    let txn = TREE
        .in_disk
        .begin_read()
        .or_raise(|| (ErrorKind::Database, "Failed to begin revision read"))?;
    match txn.open_table(GRANTS_REVISION) {
        Ok(table) => Ok(table
            .get(grantee.as_str())
            .or_raise(|| (ErrorKind::Database, "Failed to read grant revision"))?
            .map_or(0, |guard| guard.value())),
        Err(TableError::TableDoesNotExist(_)) => Ok(0),
        Err(e) => Err(AppError::from_err(ErrorKind::Database, e.into())),
    }
}

/// Remove every grant issued by `grantor` for `subject`; bump each affected
/// grantee once in the same write. Returns the number of rows removed.
///
/// # Errors
/// Returns `InvalidInput` for an invalid id and `Database`/`Serialization`
/// for storage failures.
pub fn prune_grants_for_subject(grantor: &str, subject: &GrantSubject) -> Result<usize, AppError> {
    let grantor = validate_user_id(grantor)?;
    let txn = TREE
        .in_disk
        .begin_write()
        .or_raise(|| (ErrorKind::Database, "Failed to begin grant prune"))?;
    let (keys, grantees) = {
        let table = txn
            .open_table(PERSONAL_GRANTS)
            .or_raise(|| (ErrorKind::Database, "Failed to open PERSONAL_GRANTS"))?;
        let mut keys = Vec::new();
        let mut grantees = BTreeSet::new();
        for row in table
            .iter()
            .or_raise(|| (ErrorKind::Database, "Failed to iterate grants"))?
        {
            let (key, value) =
                row.or_raise(|| (ErrorKind::Database, "Failed to read grant row"))?;
            let grant = decode_grant(value.value())?;
            if grant.grantor == grantor && &grant.subject == subject {
                keys.push(key.value().to_string());
                grantees.insert(grant.grantee);
            }
        }
        (keys, grantees)
    };
    if !keys.is_empty() {
        let mut table = txn
            .open_table(PERSONAL_GRANTS)
            .or_raise(|| (ErrorKind::Database, "Failed to open PERSONAL_GRANTS"))?;
        for key in &keys {
            table
                .remove(key.as_str())
                .or_raise(|| (ErrorKind::Database, "Failed to remove grant row"))?;
        }
        for grantee in &grantees {
            bump_revision(&txn, grantee)?;
        }
    }
    let count = keys.len();
    txn.commit()
        .or_raise(|| (ErrorKind::Database, "Failed to commit grant prune"))?;
    Ok(count)
}

/// Remove every grant where `user_id` is either side; bump each surviving
/// grantee once in the same write. Returns the number of rows removed.
///
/// # Errors
/// Returns `InvalidInput` for an invalid id and `Database`/`Serialization`
/// for storage failures.
pub fn prune_grants_involving_user(user_id: &str) -> Result<usize, AppError> {
    let user_id = validate_user_id(user_id)?;
    let txn = TREE
        .in_disk
        .begin_write()
        .or_raise(|| (ErrorKind::Database, "Failed to begin grant prune"))?;
    let (keys, grantees) = {
        let table = txn
            .open_table(PERSONAL_GRANTS)
            .or_raise(|| (ErrorKind::Database, "Failed to open PERSONAL_GRANTS"))?;
        let mut keys = Vec::new();
        let mut grantees = BTreeSet::new();
        for row in table
            .iter()
            .or_raise(|| (ErrorKind::Database, "Failed to iterate grants"))?
        {
            let (key, value) =
                row.or_raise(|| (ErrorKind::Database, "Failed to read grant row"))?;
            let grant = decode_grant(value.value())?;
            if grant.grantor == user_id || grant.grantee == user_id {
                keys.push(key.value().to_string());
                grantees.insert(grant.grantee);
            }
        }
        (keys, grantees)
    };
    if !keys.is_empty() {
        let mut table = txn
            .open_table(PERSONAL_GRANTS)
            .or_raise(|| (ErrorKind::Database, "Failed to open PERSONAL_GRANTS"))?;
        for key in &keys {
            table
                .remove(key.as_str())
                .or_raise(|| (ErrorKind::Database, "Failed to remove grant row"))?;
        }
        for grantee in &grantees {
            bump_revision(&txn, grantee)?;
        }
    }
    let count = keys.len();
    txn.commit()
        .or_raise(|| (ErrorKind::Database, "Failed to commit grant prune"))?;
    Ok(count)
}

/// All grants in the table, ordered by grantee key. Used by the admin
/// cleanup view; the read gate never calls this (it scopes by grantee).
///
/// # Errors
/// Returns `Database`/`Serialization` for storage failures.
pub fn list_all_grants() -> Result<Vec<PersonalGrant>, AppError> {
    let txn = TREE
        .in_disk
        .begin_read()
        .or_raise(|| (ErrorKind::Database, "Failed to begin grant read"))?;
    let Some(table) = open_grants(&txn)? else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for row in table
        .iter()
        .or_raise(|| (ErrorKind::Database, "Failed to iterate grants"))?
    {
        let (_, value) = row.or_raise(|| (ErrorKind::Database, "Failed to read grant row"))?;
        out.push(decode_grant(value.value())?);
    }
    Ok(out)
}

/// The distinct grantors holding a row for `subject`. The row key starts
/// with the grantee, so a subject cannot be looked up directly: lifecycle
/// paths that prune by subject (permanent delete, out-of-scope move) derive
/// the grantor set from the rows that exist, then call
/// [`prune_grants_for_subject`] per grantor.
///
/// # Errors
/// Returns `Database`/`Serialization` for storage failures.
pub fn grantors_for_subject(subject: &GrantSubject) -> Result<BTreeSet<String>, AppError> {
    let mut grantors = BTreeSet::new();
    for grant in list_all_grants()? {
        if &grant.subject == subject {
            grantors.insert(grant.grantor);
        }
    }
    Ok(grantors)
}

/// Whether `caller` has a live grant from `owner` covering `path`. Both a
/// root grant and any album grant for the current resolved directory work;
/// a moved/out-of-scope album no longer covers its old or new path.
/// Storage or resolution errors fail closed.
pub fn can_read_personal_path(caller: &str, owner: &str, path: &Path) -> bool {
    if caller == owner {
        return true;
    }
    let Ok(grants) = list_grants_for_grantee(caller) else {
        return false;
    };
    can_read_personal_path_with_grants(caller, owner, path, &grants)
}

/// Batch form of [`can_read_personal_path`]: resolve `path` against a grant
/// list the caller fetched once (e.g. one prefetch or album listing), instead
/// of re-reading storage for every row. The list is a point-in-time snapshot;
/// its freshness is governed by the caller's `grantsRevision` cache key.
///
/// Fail-closed: a grant or resolution error leaves the path unreadable.
pub fn can_read_personal_path_with_grants(
    caller: &str,
    owner: &str,
    path: &Path,
    grants: &[PersonalGrant],
) -> bool {
    if caller == owner {
        return true;
    }
    let path = canonicalize_if_exists(path);
    grants.iter().any(|grant| {
        // The single-path form fetches by grantee; the batch form receives a
        // caller-supplied list, so bind both sides explicitly here.
        if grant.grantee != caller || grant.grantor != owner {
            return false;
        }
        match &grant.subject {
            GrantSubject::Root => {
                let Ok(root) = users_dir_for(&grant.grantor) else {
                    return false;
                };
                path.starts_with(canonicalize_if_exists(&root))
            }
            GrantSubject::Album(asset_id) => {
                let Ok(id) = asset_id.parse::<ArrayString<64>>() else {
                    return false;
                };
                let Some(dir) = get_dir_path_for_album(id) else {
                    return false;
                };
                if !matches!(
                    classify_path(&dir),
                    PathClassification::Personal { owner } if owner == grant.grantor
                ) {
                    return false;
                }
                path.starts_with(canonicalize_if_exists(&dir))
            }
        }
    })
}

#[cfg(test)]
mod decode_tests {
    use super::*;

    fn stored(grantor: &str, grantee: &str, subject: GrantSubject) -> PersonalGrant {
        PersonalGrant {
            grantor: grantor.to_string(),
            grantee: grantee.to_string(),
            subject,
            permission: crate::model::personal_grant::GrantPermission::Read,
        }
    }

    #[test]
    fn decode_accepts_canonical_and_legacy_wire_forms() {
        // Canonical adjacently-tagged form (what new rows store).
        let canonical = serde_json::to_string(&stored("alice", "bob", GrantSubject::Root))
            .expect("serialize canonical");
        assert_eq!(
            decode_grant(&canonical).expect("decode canonical"),
            stored("alice", "bob", GrantSubject::Root)
        );
        // Pre-unification external tagging still reads back to the same grant.
        for legacy in [
            r#"{"grantor":"alice","grantee":"bob","subject":"root","permission":"read"}"#,
            r#"{"grantor":"alice","grantee":"carol","subject":{"album":"a"},"permission":"read"}"#,
        ] {
            let grant = decode_grant(legacy).expect("legacy row must decode");
            assert_eq!(grant.grantor, "alice");
            assert!(matches!(
                grant.subject,
                GrantSubject::Root | GrantSubject::Album(_)
            ));
        }
        assert!(decode_grant(r#"{"grantor":"alice"}"#).is_err());
    }
}
