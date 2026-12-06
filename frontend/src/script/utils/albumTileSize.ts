import { rowBaseHeight } from './rowHeight'

/**
 * Album snapshot rows are square: the backend reports both dimensions as 300
 * (`AbstractData::width`/`height`). The grid therefore renders an album tile as
 * a square at the shared row height, and the grantor entry and drill-in tiles
 * use this same helper so their footprint matches a real root album tile.
 */
export const ALBUM_TILE_ASPECT = 1

export interface AlbumTileSize {
  width: number
  height: number
}

export function albumTileSize(containerWidth: number, scale: number): AlbumTileSize {
  const height = rowBaseHeight(containerWidth > 0 ? containerWidth : 1024, scale)
  return { width: Math.round(height * ALBUM_TILE_ASPECT), height }
}
