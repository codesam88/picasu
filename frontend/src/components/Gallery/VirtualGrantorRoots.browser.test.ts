import '@/style/common.scss'
import { describe, expect, it, vi } from 'vitest'
import { page } from 'vitest/browser'
import { render } from 'vitest-browser-vue'
import { defineComponent, h, ref } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter, type RouteMeta, type Router } from 'vue-router'
import VirtualGrantorRoots from './VirtualGrantorRoots.vue'
import { createTestVuetify } from '@/components/testing/browserSetup'
import { useAlbumStore } from '@/store/albumStore'
import { useConstStore } from '@/store/constStore'
import type { AlbumInfo } from '@type/types'
import { VIRTUAL_GRANTOR_PREFIX } from '@/script/utils/userShareGroups'
import { albumTileSize } from '@/script/utils/albumTileSize'

vi.mock('@/script/utils/grantorCover', () => ({
  fetchGrantorCover: vi.fn().mockResolvedValue(null)
}))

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

async function mount(albums: AlbumInfo[], fetched = true) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const store = useAlbumStore('mainId')
  store.fetched = fetched
  store.albums = new Map(albums.map((entry) => [entry.albumId, entry]))
  const scale = useConstStore('mainId').subRowHeightScale

  const router = createTestRouter()
  await router.push('/my-albums')
  await router.isReady()

  const Host = defineComponent({
    setup() {
      return () => h(VirtualGrantorRoots)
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
})
