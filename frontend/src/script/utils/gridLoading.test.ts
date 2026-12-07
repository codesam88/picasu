import { describe, expect, test } from 'vitest'
import { isGridLoading } from './gridLoading'

describe('isGridLoading', () => {
  test('is loading before the prefetch resolves', () => {
    expect(isGridLoading(false, 0, false)).toBe(true)
    expect(isGridLoading(false, 42, false)).toBe(true)
    // Stale tick counts must not hide the pre-prefetch placeholder.
    expect(isGridLoading(false, 42, true)).toBe(true)
  })

  test('is loading once a non-empty snapshot awaits its first row', () => {
    expect(isGridLoading(true, 42, false)).toBe(true)
  })

  test('is not loading after the first row layout returns', () => {
    expect(isGridLoading(true, 42, true)).toBe(false)
  })

  test('an empty initialized view is not loading (empty card shows)', () => {
    expect(isGridLoading(true, 0, false)).toBe(false)
    expect(isGridLoading(true, 0, true)).toBe(false)
  })
})
