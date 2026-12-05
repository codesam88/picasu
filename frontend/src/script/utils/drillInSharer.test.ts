import { describe, expect, test } from 'vitest'
import type { RouteLocationNormalizedLoadedGeneric } from 'vue-router'
import { drillInSharer } from './drillInSharer'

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
