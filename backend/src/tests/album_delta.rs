#![cfg(test)]

//! Cross-route album-delta coverage: membership-mutating writes outside the
//! flush batch (trash toggle, album detach) and a drift guard that walks the
//! mutation sites and checks `ASSET_BY_ALBUM` + album aggregates after each.

use std::path::{Path, PathBuf};

use arrayvec::ArrayString;
use snapfab::{PhotoSpec, generate_batch};

use crate::model::abstract_data::AbstractData;
use crate::storage::asset_path::AssetLocation;
use crate::storage::asset_store;
use crate::tasks::batcher::flush_tree::{flush_tables, sweep_remove_batch};
use crate::tests::bootstrap::{
    TEST_ENV, album_member_ids, assert_album_aggregates_exact, lock, read_album_payload,
    reset_backend_state, test_image_home,
};
use proptest::prelude::*;

fn make_jpeg(dir: &Path, name: &str, side: u32) -> PathBuf {
    generate_batch(&[PhotoSpec {
        output: Some(dir.join(name).to_string_lossy().into_owned()),
        format: Some("jpeg".into()),
        width: Some(side),
        height: Some(side),
        tags: None,
        exif_date: None,
        minimal: false,
    }])
    .expect("generate jpeg");
    dir.join(name)
}

fn hash_file(path: &Path) -> ArrayString<64> {
    let file = std::fs::File::open(path).expect("open generated jpeg");
    crate::process::hash::blake3_hasher(file).expect("hash generated jpeg")
}

fn create_album(dir_name: &str) -> (ArrayString<64>, PathBuf) {
    let dir = test_image_home().join("album_delta_flow").join(dir_name);
    std::fs::create_dir_all(&dir).expect("create album dir");
    let album_id =
        crate::process::dir_album::get_or_create_dir_album(dir.clone()).expect("create dir album");
    (album_id, dir)
}

fn flush_member(dir: &Path, name: &str, side: u32, album_id: ArrayString<64>) -> PathBuf {
    let path = make_jpeg(dir, name, side);
    let hash = hash_file(&path);
    let mut data = AbstractData::new(&path, hash).expect("build member data");
    data.set_album(Some(album_id));
    flush_tables(&[data], &[]).expect("flush album member");
    path
}

fn member_id_at(path: &Path) -> ArrayString<64> {
    asset_store::get_asset_id_by_path(&path.to_string_lossy())
        .expect("read member path")
        .expect("member path exists")
}

#[test]
fn trash_toggle_adds_and_removes_member() {
    let _guard = lock();
    let _ = &*TEST_ENV;
    reset_backend_state();
    let (album_id, dir) = create_album("trash");
    let path = flush_member(&dir, "photo.jpg", 4, album_id);
    let asset_id = member_id_at(&path);
    assert_eq!(
        album_member_ids(album_id.as_str()),
        vec![asset_id.to_string()]
    );

    let view = crate::process::transitor::compose_by_asset_id(asset_id.as_str())
        .expect("compose member")
        .expect("member view exists");
    crate::process::transitor::store_metadata_record(asset_id.as_str(), &view, Some(true))
        .expect("trash member");

    assert_eq!(
        album_member_ids(album_id.as_str()),
        Vec::<String>::new(),
        "trashing must remove the member row"
    );
    let payload = read_album_payload(album_id.as_str());
    assert_eq!(payload.item_count, 0);
    assert_eq!(payload.item_size, 0);
    assert_album_aggregates_exact(album_id.as_str());
    assert!(
        asset_store::get_asset_by_id(asset_id.as_str())
            .expect("read trashed record")
            .expect("record exists")
            .is_trashed
    );

    crate::process::transitor::store_metadata_record(asset_id.as_str(), &view, Some(false))
        .expect("untrash member");

    assert_eq!(
        album_member_ids(album_id.as_str()),
        vec![asset_id.to_string()],
        "untrashing must restore the member row"
    );
    let payload = read_album_payload(album_id.as_str());
    assert_eq!(payload.item_count, 1);
    // Slice B: range/cover are not recomputed on write.
    assert_eq!(payload.cover, None);
    assert!(payload.aggregates_dirty);

    std::fs::remove_dir_all(&dir).ok();
    reset_backend_state();
}

#[test]
fn deleted_album_detach_drops_member_rows() {
    let _guard = lock();
    let _ = &*TEST_ENV;
    reset_backend_state();
    let (album_id, dir) = create_album("detach");
    let path = flush_member(&dir, "photo.jpg", 4, album_id);
    let asset_id = member_id_at(&path);

    let mut album_data = crate::process::transitor::compose_by_asset_id(album_id.as_str())
        .expect("compose album")
        .expect("album view exists");
    // Keep the filesystem cleanup out of this test: its root path is emptied,
    // so only the membership detach runs.
    let AbstractData::Album(album) = &mut album_data else {
        panic!("album view expected");
    };
    album.metadata.dir_path.clear();

    crate::router::delete::cleanup_album_descendants(&[album_data]).expect("detach deleted album");

    assert_eq!(
        album_member_ids(album_id.as_str()),
        Vec::<String>::new(),
        "deleting an album must drop its member rows"
    );
    let record = asset_store::get_asset_by_id(asset_id.as_str())
        .expect("read detached record")
        .expect("detached record exists");
    assert_eq!(
        record.album_id, None,
        "remaining members must be detached from the deleted album"
    );

    std::fs::remove_dir_all(&dir).ok();
    reset_backend_state();
}

/// Drift guard over the membership-mutation sites: every site must leave
/// `ASSET_BY_ALBUM` and the album aggregates exact. A mutation that updates
/// one without the other fails here.
#[test]
fn membership_mutations_leave_members_and_aggregates_exact() {
    let _guard = lock();
    let _ = &*TEST_ENV;
    reset_backend_state();
    let (album_a, dir_a) = create_album("drift_a");
    let (album_b, dir_b) = create_album("drift_b");

    // Site: flush insert.
    let path = flush_member(&dir_a, "photo.jpg", 4, album_a);
    let asset_id = member_id_at(&path);
    assert_eq!(
        album_member_ids(album_a.as_str()),
        vec![asset_id.to_string()]
    );
    assert_album_aggregates_exact(album_a.as_str());

    // Site: flush size change.
    let hash = {
        make_jpeg(&dir_a, "photo.jpg", 16);
        hash_file(&path)
    };
    let mut resized = AbstractData::new(&path, hash).expect("build resized data");
    resized.set_album(Some(album_a));
    flush_tables(&[resized], &[]).expect("flush size change");
    assert_eq!(
        album_member_ids(album_a.as_str()),
        vec![asset_id.to_string()]
    );
    assert_album_aggregates_exact(album_a.as_str());

    // Site: trash toggle (both directions).
    let view = crate::process::transitor::compose_by_asset_id(asset_id.as_str())
        .expect("compose member")
        .expect("member view exists");
    crate::process::transitor::store_metadata_record(asset_id.as_str(), &view, Some(true))
        .expect("trash member");
    assert_eq!(album_member_ids(album_a.as_str()), Vec::<String>::new());
    assert_album_aggregates_exact(album_a.as_str());
    crate::process::transitor::store_metadata_record(asset_id.as_str(), &view, Some(false))
        .expect("untrash member");
    assert_eq!(
        album_member_ids(album_a.as_str()),
        vec![asset_id.to_string()]
    );
    assert_album_aggregates_exact(album_a.as_str());

    // Site: move between albums.
    let mut moved = asset_store::get_asset_by_id(asset_id.as_str())
        .expect("read member")
        .expect("member exists");
    let old_location = moved.location();
    let new_location =
        crate::storage::asset_path::AssetLocation::from_absolute(&dir_b.join("photo.jpg"))
            .expect("destination location");
    moved.path.clone_from(&new_location.rel);
    moved.root = new_location.root.clone();
    moved.album_id = Some(album_b);
    asset_store::move_asset_mapping(&old_location, &new_location, &moved).expect("move member");
    assert_eq!(
        album_member_ids(album_a.as_str()),
        Vec::<String>::new(),
        "source album must lose the member row"
    );
    assert_eq!(
        album_member_ids(album_b.as_str()),
        vec![asset_id.to_string()]
    );
    assert_album_aggregates_exact(album_a.as_str());
    assert_album_aggregates_exact(album_b.as_str());

    // Site: sweep removal.
    let old_path = dir_a.join("photo.jpg");
    let moved_path = dir_b.join("photo.jpg");
    std::fs::rename(&old_path, &moved_path).expect("move file on disk");
    std::fs::remove_file(&moved_path).expect("remove swept file");
    sweep_remove_batch(std::slice::from_ref(&moved_path)).expect("sweep member");
    assert_eq!(album_member_ids(album_b.as_str()), Vec::<String>::new());
    assert_album_aggregates_exact(album_b.as_str());

    std::fs::remove_dir_all(&dir_a).ok();
    std::fs::remove_dir_all(&dir_b).ok();
    reset_backend_state();
}

#[test]
fn deleted_album_delta_does_not_resurrect_member_row() {
    let _guard = lock();
    let _ = &*TEST_ENV;
    reset_backend_state();
    let (album_id, dir) = create_album("resurrect");
    let path = flush_member(&dir, "photo.jpg", 4, album_id);
    let asset_id = member_id_at(&path);

    let mut album_data = crate::process::transitor::compose_by_asset_id(album_id.as_str())
        .expect("compose album")
        .expect("album view exists");
    let AbstractData::Album(album) = &mut album_data else {
        panic!("album view expected");
    };
    album.metadata.dir_path.clear();

    crate::router::delete::cleanup_album_descendants(&[album_data]).expect("detach deleted album");

    {
        use crate::storage::db::METADATA_TABLE;
        let txn = crate::storage::db::TREE
            .in_disk
            .begin_write()
            .expect("begin album payload removal");
        {
            let mut table = txn.open_table(METADATA_TABLE).expect("open metadata");
            let _ = table.remove(album_id.as_str());
        }
        txn.commit().expect("commit album payload removal");
    }

    let delta = crate::storage::asset_store::AlbumDelta {
        count_delta: 1,
        member: Some(asset_id),
        is_add: true,
        ..Default::default()
    };
    let txn = crate::storage::db::TREE
        .in_disk
        .begin_write()
        .expect("begin stale delta");
    crate::storage::asset_store::apply_album_delta(&txn, album_id.as_str(), delta)
        .expect("apply stale delta");
    txn.commit().expect("commit stale delta");

    assert_eq!(
        album_member_ids(album_id.as_str()),
        Vec::<String>::new(),
        "a deleted album must not resurrect a member row"
    );

    std::fs::remove_dir_all(&dir).ok();
    reset_backend_state();
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 20, ..Default::default() })]

    #[test]
    fn prop_trash_toggle_interleave_store_level(
        ops in prop::collection::vec(any::<bool>(), 0..=16)
    ) {
        let _guard = lock();
        let _ = &*TEST_ENV;
        reset_backend_state();
        let (album_id, dir) = create_album("trash_prop");
        let path = flush_member(&dir, "photo.jpg", 4, album_id);
        let asset_id = member_id_at(&path);

        let view = crate::process::transitor::compose_by_asset_id(asset_id.as_str())
            .expect("compose member")
            .expect("member view exists");

        let mut trashed = false;
        for want in ops {
            if want != trashed {
                crate::process::transitor::store_metadata_record(asset_id.as_str(), &view, Some(want))
                    .expect("toggle trash");
                trashed = want;
            }
            if trashed {
                assert_eq!(album_member_ids(album_id.as_str()), Vec::<String>::new());
            } else {
                assert_eq!(
                    album_member_ids(album_id.as_str()),
                    vec![asset_id.to_string()]
                );
            }
            let payload = read_album_payload(album_id.as_str());
            if trashed {
                assert_eq!(payload.item_count, 0);
            } else {
                assert_eq!(payload.item_count, 1);
            }
            assert_album_aggregates_exact(album_id.as_str());
        }

        std::fs::remove_dir_all(&dir).ok();
        reset_backend_state();
    }
}

#[test]
fn edit_flags_bulk_trash_uses_single_write_txn() {
    let _guard = lock();
    let _ = &*TEST_ENV;
    reset_backend_state();

    let (album_a, dir_a) = create_album("bulk_txn_a");
    let (album_b, dir_b) = create_album("bulk_txn_b");
    let path_a = flush_member(&dir_a, "a.jpg", 4, album_a);
    let path_b = flush_member(&dir_b, "b.jpg", 4, album_b);
    let asset_a = member_id_at(&path_a);
    let asset_b = member_id_at(&path_b);

    let view_a = crate::process::transitor::compose_by_asset_id(asset_a.as_str())
        .expect("compose a")
        .expect("view a");
    let view_b = crate::process::transitor::compose_by_asset_id(asset_b.as_str())
        .expect("compose b")
        .expect("view b");

    let mut edited_a = view_a;
    edited_a.set_trashed(true);
    let mut edited_b = view_b;
    edited_b.set_trashed(true);

    let items = vec![(asset_a, edited_a), (asset_b, edited_b)];

    crate::router::put::edit_flags::EDIT_FLAGS_WRITE_TXN_COUNT
        .store(0, std::sync::atomic::Ordering::SeqCst);

    crate::process::transitor::store_metadata_records_bulk(&items, Some(true))
        .expect("bulk trash toggle");

    assert_eq!(
        crate::router::put::edit_flags::EDIT_FLAGS_WRITE_TXN_COUNT
            .load(std::sync::atomic::Ordering::SeqCst),
        1,
        "bulk trash toggle store phase must use a single write transaction"
    );

    for album_id in [album_a, album_b] {
        assert_eq!(
            album_member_ids(album_id.as_str()),
            Vec::<String>::new(),
            "trashing must remove member rows"
        );
        let payload = read_album_payload(album_id.as_str());
        assert_eq!(payload.item_count, 0);
        assert_eq!(payload.item_size, 0);
        assert_album_aggregates_exact(album_id.as_str());
    }
    for asset_id in [asset_a, asset_b] {
        assert!(
            crate::storage::asset_store::get_asset_by_id(asset_id.as_str())
                .expect("read trashed record")
                .expect("record exists")
                .is_trashed
        );
    }

    std::fs::remove_dir_all(&dir_a).ok();
    std::fs::remove_dir_all(&dir_b).ok();
    reset_backend_state();
}

#[test]
fn move_onto_ghost_retracts_displaced_row_and_album_delta() {
    let _guard = lock();
    let _ = &*TEST_ENV;
    reset_backend_state();
    let (ghost_album, dest_dir) = create_album("ghost_dest");
    let (source_album, source_dir) = create_album("ghost_source");

    // The ghost: indexed as a destination-album member, then its file is
    // deleted outside the delete/sweep path so the row stays behind.
    let ghost_path = flush_member(&dest_dir, "photo.jpg", 4, ghost_album);
    let ghost_id = member_id_at(&ghost_path);
    let ghost_hash = hash_file(&ghost_path);
    assert_eq!(
        album_member_ids(ghost_album.as_str()),
        vec![ghost_id.to_string()]
    );
    assert_album_aggregates_exact(ghost_album.as_str());
    assert!(
        crate::process::transitor::load_metadata_record(ghost_id.as_str())
            .expect("read ghost metadata")
            .is_some(),
        "ghost must hold a metadata payload before the move"
    );
    std::fs::remove_file(&ghost_path).expect("delete ghost file without the delete path");

    // The mover: a real asset in another album, moved onto the ghost's path.
    let source_path = flush_member(&source_dir, "photo.jpg", 8, source_album);
    let mover_id = member_id_at(&source_path);
    let mover_hash = hash_file(&source_path);
    let mut moved = asset_store::get_asset_by_id(mover_id.as_str())
        .expect("read mover record")
        .expect("mover record exists");
    let old_location = moved.location();
    let new_path = ghost_path.clone();
    std::fs::rename(&source_path, &new_path).expect("move mover file onto ghost path");
    let new_location = AssetLocation::from_absolute(&new_path).expect("dest location");
    moved.path = new_location.rel.clone();
    moved.root = new_location.root.clone();
    moved.album_id = Some(ghost_album);
    asset_store::move_asset_mapping(&old_location, &new_location, &moved)
        .expect("move onto ghost path");

    // The destination now names the mover, whose record and payload survive.
    let moved_path_str = new_path.to_string_lossy().into_owned();
    assert_eq!(
        asset_store::get_asset_id_by_path(&moved_path_str).expect("read destination path"),
        Some(mover_id),
        "destination mapping must name the mover"
    );
    let stored = asset_store::get_asset_by_id(mover_id.as_str())
        .expect("read mover record")
        .expect("mover record exists");
    assert_eq!(
        stored.path, new_location.rel,
        "mover record path must be the destination"
    );
    assert!(
        crate::process::transitor::load_metadata_record(mover_id.as_str())
            .expect("read mover metadata")
            .is_some(),
        "mover metadata payload must survive"
    );
    assert!(
        asset_store::get_dupe_ids(mover_hash.as_str())
            .expect("read mover dupe group")
            .contains(&mover_id),
        "mover dupe membership must survive"
    );

    // The displaced ghost is retracted from every table.
    assert!(
        asset_store::get_asset_by_id(ghost_id.as_str())
            .expect("read ghost record")
            .is_none(),
        "the displaced record must leave ASSET_BY_ID"
    );
    assert!(
        crate::process::transitor::load_metadata_record(ghost_id.as_str())
            .expect("read ghost metadata")
            .is_none(),
        "the displaced payload must leave METADATA_TABLE"
    );
    assert!(
        !asset_store::get_dupe_ids(ghost_hash.as_str())
            .expect("read ghost dupe group")
            .contains(&ghost_id),
        "the displaced id must leave DUPE_INDEX"
    );
    assert_eq!(
        album_member_ids(ghost_album.as_str()),
        vec![mover_id.to_string()],
        "the ghost member row must be retracted before the mover joins"
    );
    let payload = read_album_payload(ghost_album.as_str());
    assert_eq!(
        payload.item_count, 1,
        "the ghost must not remain in the album aggregate"
    );
    assert_album_aggregates_exact(ghost_album.as_str());
    assert_album_aggregates_exact(source_album.as_str());

    std::fs::remove_dir_all(&dest_dir).ok();
    std::fs::remove_dir_all(&source_dir).ok();
    reset_backend_state();
}
