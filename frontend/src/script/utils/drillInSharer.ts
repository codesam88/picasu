import type { RouteLocationNormalizedLoadedGeneric } from 'vue-router'

/**
 * Sharer named by the My Albums drill-in route, or `null` for every other
 * view. Scoping is keyed on the route param so the same page component backs
 * both the roots grid and the drill-in.
 */
export function drillInSharer(route: RouteLocationNormalizedLoadedGeneric): string | null {
  if (route.meta.baseName !== 'my-albums') return null
  const value = route.params.sharer
  return typeof value === 'string' && value !== '' ? value : null
}
