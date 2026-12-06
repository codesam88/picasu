import type { AlbumInfo, EnrichedUnifiedData } from '@type/types'

type AlbumData = Extract<EnrichedUnifiedData, { type: 'album' }>

function emptyAlbumTile(assetId: string, title: string): AlbumData {
  return {
    type: 'album',
    id: assetId,
    title,
    startTime: null,
    endTime: null,
    lastModifiedTime: 0,
    cover: null,
    coverHash: null,
    thumbhash: null,
    tags: [],
    itemCount: 0,
    itemSize: 0,
    pending: false,
    description: null,
    isTrashed: false,
    rating: null,
    updateAt: 0,
    shareList: {},
    thumbhashUrl: null,
    timestamp: 0,
    assetId
  }
}

/**
 * Stand-in album row used before the snapshot detail arrives (or when it is
 * unavailable). It carries the identity and title the tile needs, with no
 * cover, so the tile renders its folder mark until real data replaces it.
 */
export function albumTileFallback(album: AlbumInfo): AlbumData {
  return emptyAlbumTile(album.albumId, album.displayName)
}

/**
 * Folder-mark tile for a grantor-relative path segment that has no album row
 * of its own. Same album chrome as a standard tile, with no asset identity so
 * the image pipeline queues nothing.
 */
export function folderTileFallback(name: string): AlbumData {
  return emptyAlbumTile('', name)
}

const SYNTHETIC_TILE_INDEX_BASE = 10_000_000
const SYNTHETIC_TILE_INDEX_RANGE = 1_000_000

/**
 * Stable grid slot for a tile that has no snapshot row. The offset keeps
 * synthetic indices clear of snapshot indices; callers namespace their keys
 * (`album:`, `folder:`, `grantor:`) so different tile kinds cannot share a
 * slot within the one documented range.
 */
export function syntheticTileIndex(key: string): number {
  let hash = 0
  for (let i = 0; i < key.length; i++) {
    hash = (hash * 31 + key.charCodeAt(i)) >>> 0
  }
  return SYNTHETIC_TILE_INDEX_BASE + (hash % SYNTHETIC_TILE_INDEX_RANGE)
}
