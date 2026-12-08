import '@/style/common.scss'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { page } from 'vitest/browser'
import { render } from 'vitest-browser-vue'
import { defineComponent, h, ref } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import {
  createMemoryHistory,
  createRouter,
  useRoute,
  type RouteMeta,
  type Router
} from 'vue-router'
import VirtualGrantorRoots from './VirtualGrantorRoots.vue'
import GrantedAlbumTree from './GrantedAlbumTree.vue'
import { createTestVuetify } from '@/components/testing/browserSetup'
import { useAlbumStore } from '@/store/albumStore'
import { useConstStore } from '@/store/constStore'
import type { AlbumInfo, PrefetchReturn } from '@type/types'
import { VIRTUAL_GRANTOR_PREFIX } from '@/script/utils/userShareGroups'
import { albumTileSize } from '@/script/utils/albumTileSize'
import { clearGrantorCoverCache } from '@/script/utils/grantorCover'

const { prefetchMock, getMock } = vi.hoisted(() => ({
  prefetchMock: vi.fn(),
  getMock: vi.fn()
}))

vi.mock('@/api/fetchPrefetch', () => ({ prefetch: prefetchMock }))
vi.mock('axios', async (importOriginal) => {
  const actual = await importOriginal<typeof import('axios')>()
  return { ...actual, default: { ...actual.default, get: getMock } }
})

const prefetchReturn = (locateTo: number | null): PrefetchReturn => ({
  prefetch: { timestamp: 42, dataLength: 1, locateTo },
  token: 'snapshot-token',
  resolvedShare: null
})

const albumRow = (albumId: string) => ({
  abstractData: {
    type: 'album',
    id: albumId,
    title: 'Vault',
    startTime: null,
    endTime: null,
    lastModifiedTime: 0,
    cover: 'cover-asset',
    coverHash: 'cover-hash',
    itemCount: 1,
    itemSize: 1,
    pending: false,
    thumbhash: null,
    description: null,
    tags: [],
    isTrashed: false,
    rating: null,
    updateAt: 0
  },
  timestamp: 42,
  token: 'cover-token',
  assetId: 'cover-asset',
  coverHash: 'cover-hash'
})

const RouteView = defineComponent({
  render() {
    return h('div', { 'data-testid': 'route-view' })
  }
})

function createTestRouter(): Router {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', name: 'timeline', component: RouteView },
      { path: '/my-albums', name: 'my-albums', component: RouteView },
      {
        path: '/my-albums/:sharer/:subPath(.*)*',
        name: 'myAlbumsSharer',
        component: RouteView,
        meta: { level: 1, baseName: 'my-albums' } as RouteMeta
      }
    ]
  })
}

const album = (
  albumId: string,
  displayName: string,
  grantedBy: string | null,
  dirPath: string | null,
  owner: string | null
): AlbumInfo => ({
  albumId,
  albumName: displayName,
  shareList: new Map(),
  displayName,
  dirPath,
  root: owner === null ? 'global' : 'personal',
  owner,
  parentAlbumId: null,
  ...(grantedBy === null ? {} : { grantedBy })
})

const virtualRoot = (sharer: string): AlbumInfo =>
  album(`${VIRTUAL_GRANTOR_PREFIX}${sharer}`, sharer, sharer, sharer, sharer)

async function mount(albums: AlbumInfo[], fetched = true, path = '/my-albums') {
  const pinia = createPinia()
  setActivePinia(pinia)
  const store = useAlbumStore('mainId')
  store.fetched = fetched
  store.albums = new Map(albums.map((entry) => [entry.albumId, entry]))
  const scale = useConstStore('mainId').subRowHeightScale

  const router = createTestRouter()
  await router.push(path)
  await router.isReady()

  // Mirror MyAlbumsPage: the roots view swaps to the drill-in tree once the
  // route carries a sharer, so navigation can be tested without the full grid.
  const Host = defineComponent({
    setup() {
      const route = useRoute()
      return () =>
        route.name === 'myAlbumsSharer'
          ? h(GrantedAlbumTree, { sharer: route.params.sharer as string })
          : h(VirtualGrantorRoots)
    }
  })

  await render(Host, {
    global: {
      plugins: [createTestVuetify(), pinia, router],
      provide: { windowWidth: ref(1024) },
      stubs: { transition: false, 'transition-group': false }
    }
  })

  return { router, scale }
}

beforeEach(() => {
  clearGrantorCoverCache()
  prefetchMock.mockReset()
  getMock.mockReset()
  prefetchMock.mockResolvedValue(prefetchReturn(null))
})

describe('VirtualGrantorRoots', () => {
  it('renders one native tile per multi-album grantor and opens the drill-in', async () => {
    const { router, scale } = await mount([
      virtualRoot('alice'),
      album('vault', 'Vault', 'alice', 'alice/vault', 'alice'),
      album('holiday', 'Holiday', 'alice', 'alice/holiday', 'alice')
    ])

    await expect.element(page.getByTestId('virtual-root-alice')).toBeVisible()
    const tiles = document.querySelectorAll<HTMLElement>('.virtual-grantor-tile')
    expect(tiles).toHaveLength(1)

    // The entry uses the native album tile at the standard square album size,
    // like a real root tile in the virtualized grid.
    const tileElement = page.getByTestId('virtual-root-alice').element()
    const frame = tiles[0]
    expect(tileElement.classList.contains('native-album-tile')).toBe(true)
    expect(frame).toBeDefined()
    const roots = document.querySelector<HTMLElement>('.virtual-grantor-roots')
    const expected = albumTileSize(1024, scale)
    expect(roots).not.toBeNull()
    expect(frame?.style.width).toBe(`${expected.width}px`)
    expect(frame?.style.height).toBe(`${expected.height}px`)
    expect(frame?.getBoundingClientRect().width).toBe(frame?.getBoundingClientRect().height)

    await page.getByTestId('virtual-root-alice').click()
    await expect.poll(() => router.currentRoute.value.path).toBe('/my-albums/alice')
  })

  it('uses the same tile shape and album count for a single-album grantor', async () => {
    const { router } = await mount([
      virtualRoot('carol'),
      album('cavern', 'Cavern', 'carol', 'carol/cavern', 'carol')
    ])

    await expect.element(page.getByTestId('virtual-root-carol')).toBeVisible()
    expect(document.querySelectorAll('.virtual-grantor-tile')).toHaveLength(1)

    await page.getByTestId('virtual-root-carol').click()
    await expect.poll(() => router.currentRoute.value.path).toBe('/my-albums/carol')
  })

  it('does not duplicate a sharer that already has a real root row', async () => {
    await mount([
      // A real readable grantor root and a virtual row for the same sharer
      // never coexist in a server response; guard against a duplicate fixture.
      album('bob-root', 'bob', 'bob', 'bob', 'bob'),
      virtualRoot('bob'),
      album('bob-sub', 'Sub', 'bob', 'bob/sub', 'bob')
    ])

    await expect.element(page.getByTestId('virtual-root-bob')).not.toBeInTheDocument()
  })

  it('keeps the grantor entries while an album refetch is in flight', async () => {
    // A stale store (fetched=false) with the previous set must still render:
    // the roots grid never drops its entries between fetches.
    await mount(
      [virtualRoot('alice'), album('vault', 'Vault', 'alice', 'alice/vault', 'alice')],
      false
    )

    await expect.element(page.getByTestId('virtual-root-alice')).toBeVisible()
    expect(document.querySelectorAll('.virtual-grantor-tile')).toHaveLength(1)
  })

  it('renders the real cover resolved for the topmost granted album', async () => {
    prefetchMock.mockResolvedValue(prefetchReturn(0))
    // Fixture paths sort so `holiday` is the topmost grant; the located row
    // must match it for the tile to replace its folder mark.
    getMock.mockResolvedValue({ data: [albumRow('holiday')] })

    await mount([
      virtualRoot('alice'),
      album('vault', 'Vault', 'alice', 'alice/vault', 'alice'),
      album('holiday', 'Holiday', 'alice', 'alice/holiday', 'alice')
    ])

    await expect.element(page.getByTestId('virtual-root-alice')).toBeVisible()
    await expect.poll(() => prefetchMock.mock.calls.length).toBe(1)
    // The cover row replaces the folder mark once the shared lookup resolves.
    await expect
      .poll(() =>
        document.querySelector(
          '[data-testid="virtual-root-alice"] [data-testid="album-folder-placeholder"]'
        )
      )
      .toBeNull()
  })

  it('does not run a second cover lookup when the drill-in opens', async () => {
    prefetchMock.mockResolvedValue(prefetchReturn(0))
    getMock.mockResolvedValue({ data: [albumRow('vault')] })

    const { router } = await mount([
      virtualRoot('alice'),
      album('vault', 'Vault', 'alice', 'alice/vault', 'alice'),
      album('holiday', 'Holiday', 'alice', 'alice/holiday', 'alice')
    ])

    await expect.element(page.getByTestId('virtual-root-alice')).toBeVisible()
    await expect.poll(() => prefetchMock.mock.calls.length).toBe(1)

    await page.getByTestId('virtual-root-alice').click()

    await expect.poll(() => router.currentRoute.value.path).toBe('/my-albums/alice')
    await expect.element(page.getByTestId('virtual-root-album-vault')).toBeVisible()
    expect(prefetchMock).toHaveBeenCalledTimes(1)
  })

  it('does not prefetch a cover when the drill-in is opened directly', async () => {
    await mount(
      [
        virtualRoot('alice'),
        album('vault', 'Vault', 'alice', 'alice/vault', 'alice'),
        album('holiday', 'Holiday', 'alice', 'alice/holiday', 'alice')
      ],
      true,
      '/my-albums/alice'
    )

    await expect.element(page.getByTestId('virtual-root-album-vault')).toBeVisible()
    expect(prefetchMock).not.toHaveBeenCalled()
  })
})
