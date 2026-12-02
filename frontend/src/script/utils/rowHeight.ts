/**
 * Gallery row height in pixels.
 *
 * `scale` is the user's thumbnail-size setting and IS the tile display height
 * on a wide window: the result is exactly `scale`. The `windowWidth / 2` term
 * is a narrow-screen guard only — it binds when `windowWidth < 2 * scale`,
 * where rows shrink to half the window width instead of overflowing.
 *
 * Shared by the layout worker (worker/toDataWorker.ts) and the grey placeholder
 * (components/Buffer/BufferPlaceholder.vue) so both sides compute identical
 * geometry from the same inputs.
 */
export function rowBaseHeight(windowWidth: number, scale: number): number {
  return Math.round(Math.min(windowWidth / 2, scale))
}

/**
 * Thumbnail-size slider stops (tile display height in CSS px).
 *
 * Normal (320) matches the server thumb tier short side
 * (`backend/src/process/thumbnail.rs:THUMB_SHORT_SIDE`), so the default grid
 * decodes 1:1 at DPR1. The rest are 60/80/120/140% of Normal.
 */
export const THUMBNAIL_HEIGHT_STEPS = [192, 256, 320, 384, 448] as const

export const THUMBNAIL_HEIGHT_DEFAULT = 320

export type ThumbnailSizeName = 'XS' | 'Small' | 'Normal' | 'Large' | 'XL'

const THUMBNAIL_SIZE_NAMES: Record<number, ThumbnailSizeName> = {
  192: 'XS',
  256: 'Small',
  320: 'Normal',
  384: 'Large',
  448: 'XL'
}

/** Display name for a snapped thumbnail height. */
export function thumbnailSizeName(height: number): ThumbnailSizeName {
  return THUMBNAIL_SIZE_NAMES[snapThumbnailHeight(height)] ?? 'Normal'
}

/**
 * Snap any height (e.g. a legacy 250–450 setting) to the nearest slider stop.
 */
export function snapThumbnailHeight(height: number): number {
  let best = THUMBNAIL_HEIGHT_DEFAULT
  let bestDistance = Math.abs(height - best)
  for (const step of THUMBNAIL_HEIGHT_STEPS) {
    const distance = Math.abs(height - step)
    if (distance < bestDistance) {
      best = step
      bestDistance = distance
    }
  }
  return best
}
