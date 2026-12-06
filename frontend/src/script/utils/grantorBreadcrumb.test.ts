import { describe, expect, it } from 'vitest'
import type { LocationQueryRaw } from 'vue-router'
import type { AlbumInfo } from '@type/types'
import { buildGrantorBreadcrumbs, GRANTOR_MY_ALBUMS_CRUMB_TEST_ID } from './grantorBreadcrumb'
import { breadcrumbDisplayItems } from './breadcrumbDisplay'

const album = (albumId: string, displayName: string, dirPath: string): AlbumInfo => ({
  albumId,
  albumName: displayName,
  shareList: new Map(),
  displayName,
  dirPath,
  root: 'personal',
  owner: 'alice',
  parentAlbumId: null,
  grantedBy: 'alice'
})

const grantedAlbums = (): AlbumInfo[] => [
  album('vault', 'Vault', 'alice/vault'),
  album('holiday', 'Holiday', 'alice/archive/holiday'),
  album('food', 'Food', 'alice/food'),
  album('dinner', 'Dinner', 'alice/food/dinner')
]

const query: LocationQueryRaw = {}

describe('buildGrantorBreadcrumbs', () => {
  it('prefixes an album view with My Albums and the sharer', () => {
    const holiday = grantedAlbums().find((row) => row.albumId === 'holiday')

    const crumbs = buildGrantorBreadcrumbs({
      sharer: 'alice',
      subPath: 'archive/holiday',
      albums: grantedAlbums(),
      query,
      album: holiday
    })

    expect(crumbs.map((crumb) => crumb.label)).toEqual(['My Albums', 'alice', 'archive', 'Holiday'])
    expect(crumbs[0]).toMatchObject({
      testId: GRANTOR_MY_ALBUMS_CRUMB_TEST_ID,
      to: { name: 'my-albums' }
    })
    expect(crumbs[1]).toMatchObject({
      testId: 'granted-breadcrumb-alice',
      to: { name: 'myAlbumsSharer', params: { sharer: 'alice' } }
    })
    // An ungranted intermediate links to its drill-in level.
    expect(crumbs[2]).toMatchObject({
      testId: 'granted-breadcrumb-archive',
      to: { name: 'myAlbumsSharer', params: { sharer: 'alice', subPath: ['archive'] } }
    })
    // A granted album links to its album view.
    expect(crumbs[3]).toMatchObject({
      testId: 'granted-breadcrumb-archive/holiday',
      to: { name: 'album', params: { albumId: 'holiday' } }
    })
  })

  it('links a granted parent album segment to that album view', () => {
    const dinner = grantedAlbums().find((row) => row.albumId === 'dinner')

    const crumbs = buildGrantorBreadcrumbs({
      sharer: 'alice',
      subPath: 'food/dinner',
      albums: grantedAlbums(),
      query,
      album: dinner
    })

    expect(crumbs.map((crumb) => crumb.label)).toEqual(['My Albums', 'alice', 'Food', 'Dinner'])
    expect(crumbs[2]).toMatchObject({
      testId: 'granted-breadcrumb-food',
      to: { name: 'album', params: { albumId: 'food' } }
    })
    expect(crumbs[3]).toMatchObject({
      testId: 'granted-breadcrumb-food/dinner',
      to: { name: 'album', params: { albumId: 'dinner' } }
    })
  })

  it('keeps a whole-root grant album as the trailing crumb', () => {
    const root = album('alice-root', 'Alice', 'alice')

    const crumbs = buildGrantorBreadcrumbs({
      sharer: 'alice',
      subPath: '',
      albums: [root],
      query,
      album: root
    })

    expect(crumbs.map((crumb) => crumb.label)).toEqual(['My Albums', 'alice', 'Alice'])
    expect(crumbs[2]).toMatchObject({
      testId: 'granted-breadcrumb-album-alice-root',
      to: { name: 'album', params: { albumId: 'alice-root' } }
    })
  })

  it('collapses a long trail in the middle but keeps My Albums, the sharer and the tail', () => {
    const crumbs = buildGrantorBreadcrumbs({
      sharer: 'alice',
      subPath: 'a/b/c/d/e/f',
      albums: [],
      query
    })

    const items = breadcrumbDisplayItems(crumbs, { head: 2 })

    expect(
      items.flatMap((item) =>
        item.kind === 'crumb' ? [item.crumb.label] : [`…${item.hidden.length}…`]
      )
    ).toEqual(['My Albums', 'alice', '…3…', 'd', 'e', 'f'])
  })

  it('renders a short trail in full', () => {
    const vault = grantedAlbums().find((row) => row.albumId === 'vault')

    const crumbs = buildGrantorBreadcrumbs({
      sharer: 'alice',
      subPath: 'vault',
      albums: [vault].filter((row): row is AlbumInfo => row !== undefined),
      query
    })

    const items = breadcrumbDisplayItems(crumbs, { head: 2 })

    expect(items).toHaveLength(3)
    expect(items.every((item) => item.kind === 'crumb')).toBe(true)
  })
})
