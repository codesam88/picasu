import '@/style/common.scss'
import { describe, expect, it, vi } from 'vitest'
import { page } from 'vitest/browser'
import { render } from 'vitest-browser-vue'
import { defineComponent, h } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter, type Router } from 'vue-router'
import VirtualGrantorRoots from './VirtualGrantorRoots.vue'
import { createTestVuetify } from '@/components/testing/browserSetup'
import { useAlbumStore } from '@/store/albumStore'
import type { AlbumInfo } from '@type/types'
import { VIRTUAL_GRANTOR_PREFIX } from '@/script/utils/userShareGroups'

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
      { path: '/my-albums/:sharer', name: 'myAlbumsSharer', component: RouteView }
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

async function mount(albums: AlbumInfo[]) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const store = useAlbumStore('mainId')
  store.fetched = true
  store.albums = new Map(albums.map((entry) => [entry.albumId, entry]))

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
      stubs: { transition: false, 'transition-group': false }
    }
  })

  return { router }
}

describe('VirtualGrantorRoots', () => {
  it('renders one native tile per multi-album grantor and opens the drill-in', async () => {
    const { router } = await mount([
      virtualRoot('alice'),
      album('vault', 'Vault', 'alice', 'alice/vault', 'alice'),
      album('holiday', 'Holiday', 'alice', 'alice/archive/holiday', 'alice')
    ])

    await expect.element(page.getByTestId('virtual-root-alice')).toBeVisible()
    await expect.element(page.getByText('2 shared albums')).toBeVisible()
    expect(document.querySelectorAll('.virtual-grantor-tile')).toHaveLength(1)

    await page.getByTestId('virtual-root-alice').click()
    await expect.poll(() => router.currentRoute.value.path).toBe('/my-albums/alice')
  })

  it('uses the same tile shape and album count for a single-album grantor', async () => {
    const { router } = await mount([
      virtualRoot('carol'),
      album('cavern', 'Cavern', 'carol', 'carol/cavern', 'carol')
    ])

    await expect.element(page.getByTestId('virtual-root-carol')).toBeVisible()
    await expect.element(page.getByText('1 shared album')).toBeVisible()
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
})
