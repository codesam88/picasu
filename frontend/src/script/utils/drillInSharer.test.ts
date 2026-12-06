import { describe, expect, test } from 'vitest'
import type { RouteLocationNormalizedLoadedGeneric } from 'vue-router'
import { drillInSharer, drillInSubPath } from './drillInSharer'

const route = (
  baseName: unknown,
  params: Record<string, string | string[]> = {}
): RouteLocationNormalizedLoadedGeneric =>
  ({ meta: { baseName }, params }) as unknown as RouteLocationNormalizedLoadedGeneric

describe('drillInSharer', () => {
  test('maps a sharer param on the My Albums drill-in route', () => {
    expect(drillInSharer(route('my-albums', { sharer: 'alice' }))).toBe('alice')
  })

  test('is null for the roots view and every other route', () => {
    expect(drillInSharer(route('my-albums'))).toBeNull()
    expect(drillInSharer(route('my-albums', { sharer: '' }))).toBeNull()
    expect(drillInSharer(route('album', { sharer: 'alice' }))).toBeNull()
    expect(drillInSharer(route(undefined, { sharer: 'alice' }))).toBeNull()
  })
})

describe('drillInSubPath', () => {
  test('joins the repeatable route segments below the sharer', () => {
    expect(
      drillInSubPath(route('my-albums', { sharer: 'alice', subPath: ['archive', '2024'] }))
    ).toBe('archive/2024')
  })

  test('is empty at the grantor root, including a missing or empty param', () => {
    expect(drillInSubPath(route('my-albums', { sharer: 'alice' }))).toBe('')
    expect(drillInSubPath(route('my-albums', { sharer: 'alice', subPath: [] }))).toBe('')
    expect(drillInSubPath(route('my-albums', { sharer: 'alice', subPath: '' }))).toBe('')
  })

  test('ignores paths on every other route', () => {
    expect(drillInSubPath(route('album', { sharer: 'alice', subPath: ['archive'] }))).toBe('')
  })
})
