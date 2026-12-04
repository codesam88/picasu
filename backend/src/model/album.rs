use arrayvec::ArrayString;
use bitcode::{Decode, Encode};
use chrono::Utc;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::model::abstract_data::AbstractData;
use crate::model::object::ObjectSchema;
use crate::model::response::DatabaseTimestamp;

/// Combined Album data with Object and Metadata
#[derive(Debug, Clone, Serialize, Deserialize, Encode, Decode)]
#[serde(rename_all = "camelCase")]
pub struct AlbumCombined {
    #[serde(flatten)]
    pub object: ObjectSchema,
    #[serde(flatten)]
    pub metadata: AlbumMetadata,
}

/// A helper struct to hold media item info for album calculations
#[allow(dead_code)]
struct MediaItemInfo {
    asset_id: ArrayString<64>,
    size: u64,
    thumbhash: Option<Vec<u8>>,
    timestamp: i64,
}

#[allow(dead_code)]
fn path_is_in_album_or_descendant(path: &str, dir_path: &Path) -> bool {
    let path = Path::new(path);
    path.starts_with(dir_path)
        && path
            .file_name()
            .is_some_and(|name| name != ".__picasu_ph__.jpg")
}

impl AlbumCombined {
    pub fn set_cover(&mut self, cover_data: &AbstractData, asset_id: ArrayString<64>) {
        self.metadata.cover = Some(asset_id);
        self.metadata.manual_cover = Some(asset_id);
        self.object.thumbhash = cover_data.thumbhash().cloned();
    }

    #[allow(dead_code)]
    fn set_cover_from_info(&mut self, info: &MediaItemInfo) {
        self.metadata.cover = Some(info.asset_id);
        self.metadata.manual_cover = None;
        self.object.thumbhash.clone_from(&info.thumbhash);
    }

    #[allow(dead_code)]
    pub fn self_update_with(&mut self, ref_data: &[DatabaseTimestamp]) {
        let dir_path = Path::new(&self.metadata.dir_path).to_path_buf();

        // Membership is path-based: a file belongs to this album iff its
        // immediate parent directory is this album's directory. Files in
        // sub-directories belong to the corresponding child album instead.
        // A file counts only while its stored path is live (not trashed).
        let belongs_to_album = |file_entry: Option<&crate::model::response::FileEntry>| -> bool {
            file_entry.is_some_and(|a| {
                !a.is_trashed
                    && path_is_in_album_or_descendant(&a.file, &dir_path)
                    && Path::new(&a.file).parent() == Some(dir_path.as_path())
            })
        };

        let mut data_in_album: Vec<MediaItemInfo> = ref_data
            .par_iter()
            .filter_map(
                |database_timestamp| match &database_timestamp.abstract_data {
                    AbstractData::Image(img) => {
                        if belongs_to_album(img.metadata.path.as_ref()) {
                            Some(MediaItemInfo {
                                asset_id: database_timestamp.asset_id,
                                size: img.metadata.size,
                                thumbhash: img.object.thumbhash.clone(),
                                timestamp: database_timestamp.timestamp,
                            })
                        } else {
                            None
                        }
                    }
                    AbstractData::Video(vid) => {
                        if belongs_to_album(vid.metadata.path.as_ref()) {
                            Some(MediaItemInfo {
                                asset_id: database_timestamp.asset_id,
                                size: vid.metadata.size,
                                thumbhash: vid.object.thumbhash.clone(),
                                timestamp: database_timestamp.timestamp,
                            })
                        } else {
                            None
                        }
                    }
                    AbstractData::Album(_) => None,
                },
            )
            .collect();

        if data_in_album.is_empty() {
            let mut descendant_data: Vec<MediaItemInfo> = ref_data
                .par_iter()
                .filter_map(
                    |database_timestamp| match &database_timestamp.abstract_data {
                        AbstractData::Image(img) => img.metadata.path.as_ref().and_then(|file| {
                            (!file.is_trashed
                                && path_is_in_album_or_descendant(&file.file, &dir_path))
                            .then(|| MediaItemInfo {
                                asset_id: database_timestamp.asset_id,
                                size: img.metadata.size,
                                thumbhash: img.object.thumbhash.clone(),
                                timestamp: database_timestamp.timestamp,
                            })
                        }),
                        AbstractData::Video(vid) => vid.metadata.path.as_ref().and_then(|file| {
                            (!file.is_trashed
                                && path_is_in_album_or_descendant(&file.file, &dir_path))
                            .then(|| MediaItemInfo {
                                asset_id: database_timestamp.asset_id,
                                size: vid.metadata.size,
                                thumbhash: vid.object.thumbhash.clone(),
                                timestamp: database_timestamp.timestamp,
                            })
                        }),
                        AbstractData::Album(_) => None,
                    },
                )
                .collect();
            descendant_data.sort_by_key(|info| std::cmp::Reverse(info.timestamp));

            self.metadata.start_time = None;
            self.metadata.end_time = None;
            self.metadata.cover = descendant_data.first().map(|info| info.asset_id);
            self.metadata.manual_cover = None;
            self.object.thumbhash = descendant_data
                .first()
                .and_then(|info| info.thumbhash.clone());
            self.metadata.item_count = 0;
            self.metadata.item_size = 0;
            return;
        }

        data_in_album.sort_by_key(|info| std::cmp::Reverse(info.timestamp));

        self.metadata.start_time = data_in_album.last().map(|info| info.timestamp);
        self.metadata.end_time = data_in_album.first().map(|info| info.timestamp);
        self.metadata.item_count = data_in_album.len();
        self.metadata.item_size = data_in_album.iter().map(|info| info.size).sum();
        self.metadata.last_modified_time = Utc::now().timestamp_millis();

        if self.metadata.cover.is_none() {
            if let Some(first_info) = data_in_album.first() {
                self.set_cover_from_info(first_info);
            }
        } else {
            let current_cover = self.metadata.cover.expect("cover not set");
            let cover_still_in_album = data_in_album
                .iter()
                .any(|info| info.asset_id == current_cover);
            if !cover_still_in_album && let Some(first_info) = data_in_album.first() {
                self.set_cover_from_info(first_info);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::Share;
    use super::path_is_in_album_or_descendant;
    use crate::model::response::FileEntry;
    use arrayvec::ArrayString;

    fn belongs_to_album(file_entry: Option<&FileEntry>, dir_path: &str) -> bool {
        let dir_path = Path::new(dir_path);
        file_entry.is_some_and(|a| Path::new(&a.file).parent() == Some(dir_path))
    }

    fn file_info(path: &str) -> FileEntry {
        FileEntry {
            file: path.to_string(),
            modified: 0,
            scan_time: 0,
            is_trashed: false,
        }
    }

    #[test]
    fn dir_album_matches_file_inside_dir() {
        let a = file_info("/photos/vacation/img.jpg");
        assert!(belongs_to_album(Some(&a), "/photos/vacation"));
    }

    #[test]
    fn dir_album_does_not_match_file_in_subdirectory() {
        let a = file_info("/photos/vacation/day1/img.jpg");
        assert!(!belongs_to_album(Some(&a), "/photos/vacation"));
    }

    #[test]
    fn child_dir_album_matches_its_own_direct_file() {
        let a = file_info("/photos/vacation/day1/img.jpg");
        assert!(belongs_to_album(Some(&a), "/photos/vacation/day1"));
    }

    #[test]
    fn dir_album_does_not_match_sibling_dir() {
        let a = file_info("/photos/other/img.jpg");
        assert!(!belongs_to_album(Some(&a), "/photos/vacation"));
    }

    #[test]
    fn dir_album_does_not_match_partial_name_prefix() {
        let a = file_info("/photos/vacation2/img.jpg");
        assert!(!belongs_to_album(Some(&a), "/photos/vacation"));
    }

    #[test]
    fn missing_path_never_belongs_to_album() {
        assert!(!belongs_to_album(None, "/photos/vacation"));
    }

    #[test]
    fn placeholder_path_is_not_an_album_cover_candidate() {
        assert!(!path_is_in_album_or_descendant(
            "/photos/vacation/.__picasu_ph__.jpg",
            Path::new("/photos/vacation")
        ));
    }

    #[test]
    fn path_in_descendant_directory_is_in_album_or_descendant() {
        assert!(path_is_in_album_or_descendant(
            "/photos/vacation/day1/img.jpg",
            Path::new("/photos/vacation")
        ));
    }

    fn make_share(token: &str) -> Share {
        Share {
            url: ArrayString::from(token).expect("token fits in ArrayString<64>"),
            ..Default::default()
        }
    }

    #[test]
    fn share_fingerprint_is_deterministic() {
        let token = "a".repeat(64);
        let a = make_share(&token);
        let b = make_share(&token);
        assert_eq!(a.fingerprint(), b.fingerprint());
    }

    #[test]
    fn share_fingerprint_shape_is_16_lowercase_hex() {
        let s = make_share(&"a".repeat(64));
        let fp = s.fingerprint();
        assert_eq!(fp.len(), 16, "fingerprint must be 16 chars");
        assert!(
            fp.chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_uppercase()),
            "fingerprint must be lowercase hex: {fp}"
        );
    }

    #[test]
    fn share_fingerprint_differs_for_different_inputs() {
        let tokens = [
            "a".repeat(64),
            "b".repeat(64),
            "0123456789".repeat(6).chars().take(64).collect::<String>(),
            "z".repeat(64),
        ];
        let fps: Vec<String> = tokens.iter().map(|t| make_share(t).fingerprint()).collect();
        for i in 0..fps.len() {
            for j in (i + 1)..fps.len() {
                assert_ne!(fps[i], fps[j], "inputs {i} and {j} collided");
            }
        }
    }

    #[test]
    fn share_fingerprint_carries_no_input_substring() {
        let token: String = (0..64u8).map(|i| (b'a' + (i % 26)) as char).collect();
        assert_eq!(token.len(), 64);
        let fp = make_share(&token).fingerprint();
        assert!(!fp.contains(&token[..8]), "fingerprint leaked input prefix");
    }
}

use std::collections::HashMap;
use std::path::PathBuf;

use crate::storage::asset_path::{AssetLocation, AssetRoot};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Encode, Decode)]
#[serde(rename_all = "camelCase")]
pub struct AlbumMetadata {
    pub id: ArrayString<64>,
    pub title: Option<String>,
    pub created_time: i64,
    pub start_time: Option<i64>,
    pub end_time: Option<i64>,
    pub last_modified_time: i64,
    pub cover: Option<ArrayString<64>>,
    /// Manually chosen cover asset id, persisted in `.albuminfo.xmp`. `Some`
    /// means the user explicitly set the cover; `None` means the cover is
    /// auto-selected from album contents (and `cover` may still be `Some`).
    pub manual_cover: Option<ArrayString<64>>,
    pub aggregates_dirty: bool,
    pub item_count: usize,
    pub item_size: u64,
    pub share_list: HashMap<ArrayString<64>, Share>,
    /// Every album corresponds to a subdirectory under `IMAGE_HOME` (or the
    /// owner's personal root). The wire serves this root-relative; membership
    /// is derived from source file paths: a file belongs to this album iff
    /// its immediate parent directory is `dir_path`.
    pub dir_path: String,
    /// Owning configured root for `dir_path`. Never serialized: the wire
    /// serves the root-relative path, and composition carries the root
    /// alongside so visibility and filesystem touches can rebuild the
    /// absolute form.
    #[serde(skip)]
    pub root: AssetRoot,
    /// The user-set title override, as explicitly written via `PUT
    /// /put/set_album_title` (or hydrated from a pre-existing `.albuminfo.xmp`
    /// sidecar). `None` when the album has never been explicitly titled — in
    /// that case `title` holds a directory-name-derived default that must
    /// NOT be written back to the sidecar, or it would freeze and survive a
    /// later directory rename instead of being re-derived from the new name.
    pub custom_title: Option<String>,
    /// Record-level trash flag for albums. Albums have no stored path, so the
    /// flag lives here rather than on the `FileEntry` file entry used for
    /// images/videos.
    pub is_trashed: bool,
}

impl AlbumMetadata {
    /// Absolute directory rebuilt lexically from the internal `(root,
    /// dir_path)`. Views built from a raw absolute path (scripts, tests) keep
    /// that path unchanged.
    pub fn absolute_dir_path(&self) -> PathBuf {
        let path = PathBuf::from(&self.dir_path);
        if path.is_absolute() {
            return path;
        }
        AssetLocation {
            root: self.root.clone(),
            rel: self.dir_path.clone(),
        }
        .absolute_path()
        .unwrap_or(path)
    }
}

#[derive(
    Debug,
    Clone,
    Deserialize,
    Default,
    Serialize,
    Decode,
    Encode,
    PartialEq,
    Eq,
    Hash,
    utoipa::ToSchema,
)]
#[serde(rename_all = "camelCase")]
pub struct Share {
    #[schema(value_type = String)]
    pub url: ArrayString<64>,
    pub description: String,
    /// Share password: an argon2id PHC string for passwords set through the
    /// API, or a legacy plaintext value for rows written before hashing.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub password: Option<String>,
    pub show_metadata: bool,
    pub show_download: bool,
    pub show_upload: bool,
    pub exp: i64,
    /// User id that created the share. Server-assigned on create and
    /// preserved on edit — never taken from the client, so listings can
    /// scope shares to their creator. Defaults empty for payloads that
    /// predate the field; every write path overwrites it.
    #[serde(default)]
    pub created_by: String,
}

impl Share {
    /// Non-secret handle for this share: blake3 of the bearer token (`url`),
    /// truncated to the first 16 lowercase hex characters (64 bits).
    /// Deterministic and non-reversible; carries no bearer material.
    pub fn fingerprint(&self) -> String {
        let hex = blake3::hash(self.url.as_str().as_bytes())
            .to_hex()
            .to_string();
        hex[..16].to_string()
    }
}

#[derive(Debug, Clone, Deserialize, Default, Serialize, Decode, Encode, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
#[derive(utoipa::ToSchema)]
pub struct ResolvedShare {
    pub share: Share,
    #[schema(value_type = String)]
    pub album_id: ArrayString<64>,
    pub album_title: Option<String>,
}

impl ResolvedShare {
    pub fn new(album_id: ArrayString<64>, album_title: Option<String>, share: Share) -> Self {
        Self {
            share,
            album_id,
            album_title,
        }
    }
}

#[cfg(test)]
mod self_update_stats_tests {
    use super::*;
    use crate::model::abstract_data::AbstractData;
    use crate::model::image::{ImageCombined, ImageMetadata};
    use crate::model::object::{ObjectSchema, ObjectType};
    use crate::model::response::{DatabaseTimestamp, FileEntry};
    use arrayvec::ArrayString;

    fn make_album(dir: &str) -> AlbumCombined {
        AlbumCombined {
            object: ObjectSchema::new(
                ArrayString::from("album-id").expect("id fits"),
                ObjectType::Album,
            ),
            metadata: AlbumMetadata {
                id: ArrayString::from("album-id").expect("id fits"),
                dir_path: dir.to_string(),
                ..Default::default()
            },
        }
    }

    fn make_image_row(path: &str, size: u64, ts: i64, asset: &str) -> DatabaseTimestamp {
        let mut meta = ImageMetadata::new(size, 10, 10, "jpg".to_string());
        meta.path = Some(FileEntry {
            file: path.to_string(),
            modified: 0,
            scan_time: ts,
            is_trashed: false,
        });
        let img = ImageCombined {
            object: ObjectSchema::new(
                ArrayString::from(asset).expect("id fits"),
                ObjectType::Image,
            ),
            metadata: meta,
        };
        DatabaseTimestamp {
            abstract_data: AbstractData::Image(img),
            timestamp: ts,
            asset_id: ArrayString::from(asset).expect("id fits"),
        }
    }

    #[test]
    fn self_update_with_computes_counts_sizes_and_cover() {
        let mut album = make_album("/photos/vacation");
        let rows = vec![
            make_image_row("/photos/vacation/a.jpg", 10, 100, "img-a"),
            make_image_row("/photos/vacation/b.jpg", 20, 200, "img-b"),
        ];
        album.self_update_with(&rows);
        assert_eq!(album.metadata.item_count, 2);
        assert_eq!(album.metadata.item_size, 30);
        assert_eq!(
            album.metadata.cover,
            Some(ArrayString::from("img-b").expect("id fits"))
        );
        assert_eq!(album.metadata.start_time, Some(100));
        assert_eq!(album.metadata.end_time, Some(200));
    }
}
