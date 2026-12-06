import { describe, expect, test } from 'vitest'
import { ALBUM_TILE_ASPECT, albumTileSize } from './albumTileSize'
import { rowBaseHeight } from './rowHeight'

describe('albumTileSize', () => {
  test('renders the square album footprint at the shared row height', () => {
    expect(ALBUM_TILE_ASPECT).toBe(1)
    expect(albumTileSize(1280, 320)).toEqual({ width: 320, height: 320 })
  })

  test('uses the same narrow-window guard as the grid rows', () => {
    expect(albumTileSize(400, 320)).toEqual({
      width: rowBaseHeight(400, 320),
      height: rowBaseHeight(400, 320)
    })
  })

  test('falls back to a wide container before layout is measured', () => {
    expect(albumTileSize(0, 320)).toEqual({ width: 320, height: 320 })
  })
})
