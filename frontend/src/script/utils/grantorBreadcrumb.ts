import type { LocationQueryRaw, RouteLocationRaw } from 'vue-router'
import type { AlbumInfo } from '@type/types'
import { grantorEntries } from './userShareGroups'
import { drillInLocation } from './drillInSharer'

/** Test id of the pinned "My Albums" crumb in a grantor trail. */
export const GRANTOR_MY_ALBUMS_CRUMB_TEST_ID = 'granted-breadcrumb-my-albums'

export interface GrantorBreadcrumb {
  label: string
  to: RouteLocationRaw
  testId: string
}

interface GrantorBreadcrumbOptions {
  sharer: string
  /**
   * Grantor-relative path the trail ends at (`archive/holiday`); `''` is the
   * sharer root. The same value drives drill-in levels and album views.
   */
  subPath: string
  albums: Iterable<AlbumInfo>
  query: LocationQueryRaw
  /**
   * The granted album the trail ends at, when the caller knows it. Only used
   * for a whole-root grant, whose empty sub-path has no trailing segment.
   */
  album?: AlbumInfo
}

/**
 * Uniform grantor breadcrumb trail: `My Albums / <username> / <path...>`.
 * Every path segment is resolved against the granted rows: a segment that
 * names a granted album links to its album view, an ungranted intermediate
 * links to the matching drill-in level. The pinned head is the two leading
 * crumbs, so callers shorten with `breadcrumbDisplayItems(crumbs, { head: 2 })`
 * and never lose the sharer while other crumbs remain.
 */
export function buildGrantorBreadcrumbs({
  sharer,
  subPath,
  albums,
  query,
  album
}: GrantorBreadcrumbOptions): GrantorBreadcrumb[] {
  const crumbs: GrantorBreadcrumb[] = [
    {
      label: 'My Albums',
      to: { name: 'my-albums', query },
      testId: GRANTOR_MY_ALBUMS_CRUMB_TEST_ID
    },
    {
      label: sharer,
      to: drillInLocation(sharer, '', query),
      testId: `granted-breadcrumb-${sharer}`
    }
  ]

  const grantedByPath = new Map<string, AlbumInfo>()
  for (const entry of grantorEntries(albums, sharer)) {
    grantedByPath.set(entry.subPath, entry.album)
  }

  let prefix = ''
  for (const segment of subPath.split('/').filter((value) => value !== '')) {
    prefix = prefix === '' ? segment : `${prefix}/${segment}`
    const row = grantedByPath.get(prefix)
    if (row !== undefined) {
      crumbs.push({
        label: row.displayName,
        to: { name: 'album', params: { albumId: row.albumId }, query },
        testId: `granted-breadcrumb-${prefix}`
      })
    } else {
      crumbs.push({
        label: segment,
        to: drillInLocation(sharer, prefix, query),
        testId: `granted-breadcrumb-${prefix}`
      })
    }
  }

  if (prefix === '' && album?.grantedBy === sharer) {
    crumbs.push({
      label: album.displayName,
      to: { name: 'album', params: { albumId: album.albumId }, query },
      testId: `granted-breadcrumb-album-${album.albumId}`
    })
  }

  return crumbs
}
