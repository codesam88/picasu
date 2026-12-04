/// The defensive owner filter in albumStore must keep a foreign personal row
/// when the server marked it with a live grant, while still dropping rows
/// that have no grant marker.
import { beforeEach, describe, expect, test, vi } from 'vitest'
import axios from 'axios'
import { createPinia, setActivePinia } from 'pinia'
import { useSessionStore } from '@/store/sessionStore'
import { useAlbumStore } from './albumStore'

vi.mock('axios')

const row = (albumId: string, owner: string | null, grantedBy: string | null = null) => ({
  albumId,
  albumName: albumId,
  shareList: {},
  dirPath: null,
  root: owner === null ? 'global' : 'personal',
  owner,
  parentAlbumId: null,
  grantedBy
})

describe('fetchAlbums foreign-row filter', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.clearAllMocks()
    useSessionStore('mainId').setProfile({ userId: 'bob', admin: false })
  })

  test('keeps a granted foreign row and drops an ungranted one', async () => {
    vi.spyOn(axios, 'get').mockResolvedValue({
      status: 200,
      data: [
        row('own', 'bob'),
        row('granted', 'alice', 'alice'),
        row('ungranted', 'carol'),
        row('global', null)
      ]
    })

    const store = useAlbumStore('mainId')
    await store.fetchAlbums()

    expect([...store.albums.keys()]).toEqual(['own', 'granted', 'global'])
    expect(store.albums.get('granted')?.grantedBy).toBe('alice')
    expect(store.albums.has('ungranted')).toBe(false)
  })

  test('sharedWithMe groups granted rows by grantor, omitting own rows', async () => {
    vi.spyOn(axios, 'get').mockResolvedValue({
      status: 200,
      data: [
        row('own', 'bob'),
        row('a1', 'alice', 'alice'),
        row('a2', 'alice', 'alice'),
        row('c1', 'carol', 'carol')
      ]
    })

    const store = useAlbumStore('mainId')
    await store.fetchAlbums()

    const groups = store.sharedWithMe
    expect(groups.map((g) => g.grantor)).toEqual(['alice', 'carol'])
    expect(groups[0]?.albums.map((a) => a.albumId).sort()).toEqual(['a1', 'a2'])
    expect(groups[1]?.albums.map((a) => a.albumId)).toEqual(['c1'])
  })

  test('re-sync drops rows absent from the latest listing (revoke/delete)', async () => {
    const get = vi.spyOn(axios, 'get').mockResolvedValue({
      status: 200,
      data: [row('own', 'bob'), row('granted', 'alice', 'alice')]
    })

    const store = useAlbumStore('mainId')
    await store.fetchAlbums()
    expect([...store.albums.keys()]).toEqual(['own', 'granted'])

    // The grant is revoked server-side: the next listing omits the row.
    get.mockResolvedValue({ status: 200, data: [row('own', 'bob')] })
    await store.fetchAlbums()

    expect([...store.albums.keys()]).toEqual(['own'])
    expect(store.sharedWithMe).toEqual([])
  })
})
