# Database

Picasu uses [redb](https://github.com/cberner/redb) (v4), an embedded
key-value store, for all persistence. There is no SQL or external database
server. The data directory (see `get_data_path()` in
`backend/src/storage/files.rs`) contains one persistent DB and three
disposable cache DBs.

---

## Database files

| File                | Purpose                                  | Persistence        |
| ------------------- | ---------------------------------------- | ------------------ |
| `db/index_v5.redb`  | Store of record for all media/album data | Persistent         |
| `db/temp_db.redb`   | Tree snapshot cache (flat sorted view)   | Deleted at startup |
| `db/cache_db.redb`  | Query prefetch cache                     | Deleted at startup |
| `db/expire_db.redb` | Snapshot expiration timestamps           | Deleted at startup |

The three cache databases are intentionally ephemeral — they are deleted
during startup (`initialize_file()` in `backend/src/init.rs`) and rebuilt on
demand. Only `index_v5.redb` carries data that requires backup.

---

## index_v5.redb — store of record

Identity is path-primary: every lookup keys on `asset_id`. Content hash is
used only for duplicate grouping (`DUPE_INDEX`) and compressed-thumbnail
serving — never as record identity.

redb table definitions live in `backend/src/storage/db.rs`:

| Constant         | On-disk name       | Key → value                                | Role                                                                                                                                                                            |
| ---------------- | ------------------ | ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `METADATA_TABLE` | `"asset_metadata"` | `asset_id` → `MetadataRecord`              | Metadata-only payload (tags, description, rating, EXIF, album stats/share/title). Read for detail views, metadata edits, and `TREE` composition; identity is never stored here. |
| `ASSET_BY_PATH`  | `"asset_by_path"`  | encoded `(root, rel)` → `asset_id`         | One row per physical file or directory. Enforces path uniqueness per root; the key is the length-prefixed `AssetLocation` encoding, not a host path.                            |
| `ASSET_BY_ID`    | `"asset_by_id"`    | `asset_id` → JSON-serialized `AssetRecord` | One row per asset: kind, root-relative path, owning root, content hash, size, album membership, trash flag. The sole stored owner of identity.                                  |
| `DUPE_INDEX`     | `"dupe_index"`     | `content_hash` → JSON `Vec<asset_id>`      | Dedup grouping only: asset IDs sharing identical content remain independently addressable. Albums never appear here.                                                            |

`ASSET_BY_PATH` keys are the `AssetLocation::encode_key` form of a
root-relative location: `G:<len>:<rel>` for `IMAGE_HOME`, and
`P:<owner-len>:<owner>:<rel-len>:<rel>` for a personal root. No host absolute
path is persisted. Readers decode the key before comparing; a row whose key is
not a valid encoding (a legacy absolute-path key) is skipped, and a rebuild
drops it rather than converting it.

The `METADATA_TABLE` value is `MetadataRecord`
(`backend/src/model/metadata_record.rs`), a metadata-only payload keyed by
`asset_id`:

```rust
pub enum MetadataRecord {
    Image(ImagePayload),
    Video(VideoPayload),
    Album(AlbumPayload),
}
```

| Group  | Fields                                                                                                                                    |
| ------ | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Object | `tags`, `description`, `rating`, `update_at`, `pending`, `thumbhash`                                                                      |
| Image  | `width`, `height`, `phash`, `exif_vec`                                                                                                    |
| Video  | `width`, `height`, `duration`, `exif_vec`                                                                                                 |
| Album  | `title`, `created_time`, `start_time`, `end_time`, `last_modified_time`, `cover`, `item_count`, `item_size`, `share_list`, `custom_title` |

Identity fields are deliberately absent: no `id`, no asset `path` (neither
`AssetRecord.path` nor the view's `path`/file entry), no
`modified`/`scan_time`/`is_trashed`, no `size`/`ext`, no `album`, no
`dir_path`, no `obj_type`. Readers compose the wire `AbstractData` from
`AssetRecord` + payload via `compose_abstract_data`; writers extract the
payload via `to_metadata_record`. The on-disk table name (`asset_metadata`)
differs from the previous `metadata` table so rows written under the previous
value type are never decoded — there is no migration; a clean rebuild
repopulates the table.

### AbstractData variants (wire/view type)

```rust
pub enum AbstractData {
    Image(ImageCombined),
    Video(VideoCombined),
    Album(AlbumCombined),
}
```

Every variant shares a common `ObjectSchema` plus a type-specific metadata
struct. `AbstractData` is the composed in-memory/wire view — it is not the
stored form of `METADATA_TABLE` rows.

#### ObjectSchema (common to all variants)

Source: `backend/src/model/object.rs`

| Field         | Type              | Description                            |
| ------------- | ----------------- | -------------------------------------- |
| `id`          | `ArrayString<64>` | Content hash (media) or album asset ID |
| `obj_type`    | `ObjectType`      | `Image`, `Video`, or `Album`           |
| `pending`     | `bool`            | Processing-in-progress flag            |
| `thumbhash`   | `Option<Vec<u8>>` | Binary thumbnail hash                  |
| `description` | `Option<String>`  | User-written description               |
| `tags`        | `HashSet<String>` | User-applied tags                      |
| `rating`      | `Option<u8>`      | Star rating, if set                    |
| `update_at`   | `i64`             | Last-updated timestamp (ms)            |

#### ImageMetadata

Source: `backend/src/model/image.rs`

| Field      | Type                       | Description                                                  |
| ---------- | -------------------------- | ------------------------------------------------------------ |
| `size`     | `u64`                      | File size in bytes                                           |
| `width`    | `u32`                      | Pixel width                                                  |
| `height`   | `u32`                      | Pixel height                                                 |
| `ext`      | `String`                   | File extension (e.g. `"jpg"`)                                |
| `phash`    | `Option<Vec<u8>>`          | Perceptual hash                                              |
| `album`    | `Option<ArrayString<64>>`  | Single album membership                                      |
| `exif_vec` | `BTreeMap<String, String>` | EXIF key-value pairs                                         |
| `path`     | `Option<FileEntry>`        | Root-relative source path & timestamps; `None` = pruned/gone |

#### VideoMetadata

Source: `backend/src/model/video.rs`

| Field      | Type                       | Description                                                  |
| ---------- | -------------------------- | ------------------------------------------------------------ |
| `size`     | `u64`                      | File size in bytes                                           |
| `width`    | `u32`                      | Pixel width                                                  |
| `height`   | `u32`                      | Pixel height                                                 |
| `ext`      | `String`                   | File extension (e.g. `"mp4"`)                                |
| `duration` | `f64`                      | Video duration in seconds                                    |
| `album`    | `Option<ArrayString<64>>`  | Single album membership                                      |
| `exif_vec` | `BTreeMap<String, String>` | EXIF key-value pairs                                         |
| `path`     | `Option<FileEntry>`        | Root-relative source path & timestamps; `None` = pruned/gone |

#### AlbumMetadata

Source: `backend/src/model/album.rs`

| Field                | Type                              | Description                                                       |
| -------------------- | --------------------------------- | ----------------------------------------------------------------- |
| `id`                 | `ArrayString<64>`                 | Album asset ID (`object.id`); composed from `AssetRecord`         |
| `title`              | `Option<String>`                  | Display title (directory-name default unless customized)          |
| `created_time`       | `i64`                             | Creation timestamp (ms)                                           |
| `start_time`         | `Option<i64>`                     | Earliest media timestamp (ms)                                     |
| `end_time`           | `Option<i64>`                     | Latest media timestamp (ms)                                       |
| `last_modified_time` | `i64`                             | Last metadata update (ms)                                         |
| `cover`              | `Option<ArrayString<64>>`         | Cover image asset ID                                              |
| `item_count`         | `usize`                           | Number of member media items                                      |
| `item_size`          | `u64`                             | Total member file size                                            |
| `share_list`         | `HashMap<ArrayString<64>, Share>` | Named share configurations                                        |
| `dir_path`           | `String`                          | Root-relative album directory; composed from `AssetRecord.path`   |
| `custom_title`       | `Option<String>`                  | User-set title override; `None` = derived from the directory name |
| `is_trashed`         | `bool`                            | Trash flag; composed from `AssetRecord.is_trashed`                |

Every album is directory-backed: `dir_path` is the album directory's
root-relative location, and a media file belongs to the album whose `dir_path`
matches the file's immediate parent directory. Membership is recorded on each
media asset's `AssetRecord.album_id` and composed onto the view's `album`
field.

#### FileEntry

Source: `backend/src/model/response.rs`

| Field        | Type     | Description                                            |
| ------------ | -------- | ------------------------------------------------------ |
| `file`       | `String` | Root-relative file path (no host prefix)               |
| `modified`   | `i64`    | File modification timestamp (ms)                       |
| `scan_time`  | `i64`    | Last scan timestamp (ms)                               |
| `is_trashed` | `bool`   | Per-path trash flag (buried vs. visible in trash view) |

`FileEntry` is a view type assembled from `AssetRecord` (`path`, `modified`,
`scan_time`, `is_trashed`) at composition time — it is never stored. Each
media record carries it as its single `path: Option<FileEntry>` on the wire;
`None` means the path was pruned and the file is gone. The owning `root` rides
alongside internally in the composed metadata, so the absolute path can be
rebuilt for classification or a filesystem touch without storing it.

#### Share

Source: `backend/src/model/album.rs`

| Field           | Type              | Description                          |
| --------------- | ----------------- | ------------------------------------ |
| `url`           | `ArrayString<64>` | Unique share token                   |
| `description`   | `String`          | Human-readable description           |
| `password`      | `Option<String>`  | Optional access password             |
| `show_metadata` | `bool`            | Allow metadata view                  |
| `show_download` | `bool`            | Allow download                       |
| `show_upload`   | `bool`            | Allow upload                         |
| `exp`           | `i64`             | Expiration timestamp (ms, 0 = never) |

---

## temp_db.redb — tree snapshot

Caches the tree-sorted view of all media, partitioned by timestamp bucket.

Structure: one dynamic table per timestamp value (`i64` as string table name),
each mapping `u64` (sequential index) → `ReducedData`.

```rust
pub struct ReducedData {
    /// Path-primary asset ID.
    pub asset_id: ArrayString<64>,
    pub hash: ArrayString<64>,
    pub width: u32,
    pub height: u32,
    pub date: i64,
    /// Stored `object.update_at` — cache-bust key for image URLs.
    pub update_at: i64,
    /// Stored `object.pending` — thumbnail/frame still generating.
    pub pending: bool,
}
```

Source: `backend/src/storage/cache.rs`

`size_of::<ReducedData>()` is 168 B on the 64-bit targets the server supports,
so a resident 5653-row view holds about 0.95 MB of rows. The tree view it is
built from is `DatabaseTimestamp` at 680 B per row (grown from 584 B by the
album `manual_cover` + `aggregates_dirty` fields, and from 656 B by the owning
`AssetRoot` carried inside the composed view); a rebuild composes that full
row. Both sizes are pinned by a unit test and logged as `observe rows:` when
observer stats are on.

The on-disk DB acts as a backing store when the in-memory `DashMap` evicts
entries.

---

## cache_db.redb — query prefetch

Caches the "locate" result (scroll position + data length) for filtered
queries.

Structure: one dynamic table per `VERSION_COUNT_TIMESTAMP` (string table
name), each mapping `u64` (query hash) → `Prefetch`.

```rust
pub struct Prefetch {
    pub timestamp: i64,
    pub locate_to: Option<usize>,
    pub data_length: usize,
}
```

Source: `backend/src/storage/cache.rs`

The query hash is computed from the filter expression parameters combined with
the current version timestamp.

---

## expire_db.redb — snapshot expiration

Tracks when in-memory snapshots should be expired.

Source: `backend/src/storage/cache.rs`

### Table: `"expire_table"`

Maps `i64` (snapshot timestamp) → `Option<i64>` (expiration timestamp, `None`
= never expires).

The expire-check loop (24h cycle) reads this table and removes expired
snapshot entries from both the in-memory `DashMap` and the on-disk
`temp_db.redb`.

---

## In-memory structures

These supplement the persistent store with fast read-optimized views:

| Structure                  | Type                                  | Content                                                  |
| -------------------------- | ------------------------------------- | -------------------------------------------------------- |
| `TREE.in_memory`           | `Arc<RwLock<Vec<DatabaseTimestamp>>>` | All `AbstractData` records, sorted by computed timestamp |
| `TREE_SNAPSHOT.in_memory`  | `DashMap<i64, Vec<ReducedData>>`      | Bucketed tree views per timestamp                        |
| `QUERY_SNAPSHOT.in_memory` | `DashMap<u64, Prefetch>`              | Query prefetch results                                   |

`DatabaseTimestamp` pairs an `AbstractData` with its path-primary asset ID and
computed sort timestamp:

```rust
pub struct DatabaseTimestamp {
    pub abstract_data: AbstractData,
    pub timestamp: i64,
    /// The path-primary asset ID for this record.
    pub asset_id: ArrayString<64>,
}
```

All three are lazily initialized as module-level statics and rebuilt every
startup (or on demand after config changes).

---

## Per-record schema versioning

Stored enum records (`MetadataRecord` in `index_v5.redb`) are prefixed with a
2-byte header `[0xFF, version]` (implemented via redb's `Value` trait in
`backend/src/storage/ser_de.rs`).

`0xFF` is safe as a magic marker because `MetadataRecord` is a 3-variant enum;
bitcode encodes the discriminant in the lowest 2 bits of the first byte
(values 0, 1, 2). A first byte of `0xFF` has bits `[1:0] = 11` = discriminant
3, which is invalid — so no legitimately encoded record can start with `0xFF`.

Current schema versions: **1** (`SCHEMA_VERSION` for `AbstractData`, which is
no longer written to disk, and `METADATA_SCHEMA_VERSION` for
`MetadataRecord`), both in `ser_de.rs`. The structs in `backend/src/model/`
are the current schema. The tree/query snapshot stores (`ReducedData`,
`Prefetch`) do not embed `AbstractData`, so layout changes to the wire/view
type do not affect them; the previous `metadata` table's rows are unreachable
because `METADATA_TABLE` now uses the `asset_metadata` on-disk name (a clean
rebuild repopulates it — there is no migration).

### Decode policy

When a record is read via the `Value::from_bytes` impl, the version byte
selects the decoder:

```rust
let [0xFF, version, payload @ ..] = data else { rebuild_required(...) };
if version != METADATA_SCHEMA_VERSION {
    rebuild_required(...); // unknown/unsupported version
}
decode::<MetadataRecord>(payload) // current structs, no transform
```

- The current version byte decodes the current structs directly — no `From`
  conversions.
- Any other version byte, or input with no `0xFF` prefix at all, panics via
  `rebuild_required`, which tells the operator to rebuild
  (`POST /post/index/album` with `{\"clear\": true}`) or start with a fresh
  `DATA_HOME`. Prefixless input is rejected rather than treated as the current
  version, because the current version means the _current_ schema — silently
  decoding ancient prefixless bytes against it would corrupt data.

redb 4.2's `Value::from_bytes` returns the decoded value directly (no
associated error type), so a decode failure can only surface as a panic — the
same mechanism the other `Value` impls in `ser_de.rs` use.

### Changing the schema

Migration between schema versions is **not supported**; a clean rebuild is the
only upgrade path. When the schema changes (new fields, removed fields,
reordered variants):

1. Increment the relevant schema version constant.
2. Copy the current structs to frozen `VN` types.
3. Add a match arm in `from_bytes` for the previous version.

---

## Database file formats

Picasu has gone through several on-disk database formats. The current code
opens `index_v5.redb` directly.

| Format       | File            | Storage engine | Schema           |
| ------------ | --------------- | -------------- | ---------------- |
| V2           | `index.redb`    | redb 2.6.x     | Removed          |
| V3           | `index.redb`    | redb 3.x       | Removed          |
| V4           | `index_v4.redb` | redb 3.x       | Removed          |
| V5 (current) | `index_v5.redb` | redb 4.x       | Schema version 1 |

Older formats are not supported and no migration path exists between them (or
between per-record schema versions) — rebuild from the filesystem
(`POST /post/index/album` with `{\"clear\": true}`) or start with a fresh
`DATA_HOME`. A stale `index_v4.redb` file, if present, is simply ignored: the
app opens `index_v5.redb`.
