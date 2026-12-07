/// The defensive owner filter in albumStore must keep a foreign personal row
/// when the server marked it with a live grant, while still dropping rows
/// that have no grant marker.
import { beforeEach, describe, expect, test, vi } from 'vitest'
import axios from 'axios'
import { createPinia, setActivePinia } from 'pinia'
import { useSessionStore } from '@/store/sessionStore'
import { useAlbumStore } from './albumStore'

vi.mock('axios')

const row = (
  albumId: string,
  owner: string | null,
  grantedBy: string | null = null,
  dirPath: string | null = null
): Record<string, unknown> => ({
  albumId,
  albumName: albumId,
  shareList: {},
  dirPath,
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

  test('granted rows keep their marker and owner-prefixed path', async () => {
    vi.spyOn(axios, 'get').mockResolvedValue({
      status: 200,
      data: [
        row('own', 'bob', null, 'bob'),
        row('a1', 'alice', 'alice', 'alice/a1'),
        row('a2', 'alice', 'alice', 'alice/a2'),
        row('c1', 'carol', 'carol', 'carol/c1')
      ]
    })

    const store = useAlbumStore('mainId')
    await store.fetchAlbums()

    expect(store.albums.get('a1')?.grantedBy).toBe('alice')
    expect(store.albums.get('a1')?.dirPath).toBe('alice/a1')
    expect(store.albums.get('c1')?.grantedBy).toBe('carol')
  })

  test('an in-flight refetch keeps the previous rows until the new set swaps in', async () => {
    const get = vi.spyOn(axios, 'get').mockResolvedValue({
      status: 200,
      data: [row('own', 'bob')]
    })

    const store = useAlbumStore('mainId')
    await store.fetchAlbums()
    expect([...store.albums.keys()]).toEqual(['own'])

    let resolveFetch!: (value: unknown) => void
    get.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveFetch = resolve
        })
    )
    const pending = store.fetchAlbums()

    // Until the new listing resolves, readers keep seeing the previous set:
    // clearing first would open an interim empty window for the toolbar,
    // grantor entries and drill-in tree.
    expect([...store.albums.keys()]).toEqual(['own'])
    expect(store.albums.get('own')?.albumId).toBe('own')

    resolveFetch({
      status: 200,
      data: [row('own', 'bob'), row('granted', 'alice', 'alice')]
    })
    await pending

    expect([...store.albums.keys()]).toEqual(['own', 'granted'])
    expect(store.fetched).toBe(true)
  })

  test('a failed refetch keeps the previous rows and the fetched flag', async () => {
    const get = vi.spyOn(axios, 'get').mockResolvedValue({
      status: 200,
      data: [row('own', 'bob'), row('granted', 'alice', 'alice')]
    })

    const store = useAlbumStore('mainId')
    await store.fetchAlbums()
    expect([...store.albums.keys()]).toEqual(['own', 'granted'])
    expect(store.fetched).toBe(true)

    get.mockRejectedValueOnce(new Error('offline'))
    await store.fetchAlbums()

    expect([...store.albums.keys()]).toEqual(['own', 'granted'])
    expect(store.fetched).toBe(true)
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
  })

  test('invalidate keeps the last set but marks it for refetch', async () => {
    vi.spyOn(axios, 'get').mockResolvedValue({
      status: 200,
      data: [row('own', 'bob'), row('granted', 'alice', 'alice')]
    })

    const store = useAlbumStore('mainId')
    await store.fetchAlbums()

    store.invalidate()

    expect([...store.albums.keys()]).toEqual(['own', 'granted'])
    expect(store.fetched).toBe(false)
  })

  test('invalidate drops the cached set when the session is gone', async () => {
    vi.spyOn(axios, 'get').mockResolvedValue({
      status: 200,
      data: [row('own', 'bob'), row('granted', 'alice', 'alice')]
    })

    const store = useAlbumStore('mainId')
    await store.fetchAlbums()

    useSessionStore('mainId').clearProfile()
    store.invalidate()

    expect(store.albums.size).toBe(0)
    expect(store.fetched).toBe(false)
  })
})
