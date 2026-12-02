import { describe, expect, test } from 'vitest'
import {
  rowBaseHeight,
  snapThumbnailHeight,
  thumbnailSizeName,
  THUMBNAIL_HEIGHT_DEFAULT
} from './rowHeight'

describe('rowBaseHeight', () => {
  test('the setting is the row height on wide windows', () => {
    expect(rowBaseHeight(1920, 320)).toBe(320)
    expect(rowBaseHeight(900, 384)).toBe(384)
    // guard does not bind at exactly twice the setting
    expect(rowBaseHeight(640, 320)).toBe(320)
  })

  test('rows shrink to half the window width on narrow screens', () => {
    expect(rowBaseHeight(400, 320)).toBe(200)
    expect(rowBaseHeight(0, 320)).toBe(0)
  })

  test('the narrow-screen result is rounded', () => {
    expect(rowBaseHeight(401, 300)).toBe(201)
  })
})

describe('snapThumbnailHeight', () => {
  test('snaps to the nearest stop', () => {
    expect(snapThumbnailHeight(192)).toBe(192)
    expect(snapThumbnailHeight(256)).toBe(256)
    expect(snapThumbnailHeight(320)).toBe(320)
    expect(snapThumbnailHeight(384)).toBe(384)
    expect(snapThumbnailHeight(448)).toBe(448)
    // legacy 250–450 settings migrate to the nearest stop
    expect(snapThumbnailHeight(250)).toBe(256)
    expect(snapThumbnailHeight(450)).toBe(448)
    expect(snapThumbnailHeight(290)).toBe(320)
  })

  test('default is Normal', () => {
    expect(THUMBNAIL_HEIGHT_DEFAULT).toBe(320)
    expect(thumbnailSizeName(320)).toBe('Normal')
    expect(thumbnailSizeName(250)).toBe('Small')
    expect(thumbnailSizeName(448)).toBe('XL')
  })
})
