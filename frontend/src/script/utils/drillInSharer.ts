import type {
  LocationQueryRaw,
  RouteLocationNormalizedLoadedGeneric,
  RouteLocationRaw
} from 'vue-router'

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

/**
 * Grantor-relative path inside the drill-in (`archive/2024`), empty at the
 * grantor root. Backed by the repeatable route param, so it is read from the
 * URL and every level stays deep-linkable.
 */
export function drillInSubPath(route: RouteLocationNormalizedLoadedGeneric): string {
  if (route.meta.baseName !== 'my-albums') return ''
  const value = route.params.subPath
  const segments = Array.isArray(value) ? value : typeof value === 'string' ? [value] : []
  return segments.filter((segment) => typeof segment === 'string' && segment !== '').join('/')
}

/**
 * Route for a drill-in level: `''` targets the sharer root, any other value
 * the repeatable `subPath` segments. Shared by the toolbar trail, the tree
 * tiles and the grantor breadcrumbs so every level links identically.
 */
export function drillInLocation(
  sharer: string,
  subPath: string,
  query: LocationQueryRaw
): RouteLocationRaw {
  const segments = subPath.split('/').filter((segment) => segment !== '')
  const params = segments.length === 0 ? { sharer } : { sharer, subPath: segments }
  return { name: 'myAlbumsSharer', params, query }
}
