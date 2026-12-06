import '@/style/common.scss'
import { describe, expect, it } from 'vitest'
import { page } from 'vitest/browser'
import { render } from 'vitest-browser-vue'
import { defineComponent, h, ref } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter, type RouteMeta, type Router } from 'vue-router'
import GrantedAlbumTree from './GrantedAlbumTree.vue'
import { createTestVuetify } from '@/components/testing/browserSetup'
import { useAlbumStore } from '@/store/albumStore'
import type { AlbumInfo } from '@type/types'
import { VIRTUAL_GRANTOR_PREFIX } from '@/script/utils/userShareGroups'

const RouteView = defineComponent({
  render() {
    return h('div', { 'data-testid': 'route-view' })
  }
})

const myAlbumsMeta = { level: 1, baseName: 'my-albums' } as RouteMeta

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
        meta: myAlbumsMeta
      },
      { path: '/album/:albumId', name: 'album', component: RouteView }
    ]
  })
}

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

async function mount(path = '/my-albums/alice') {
  const pinia = createPinia()
  setActivePinia(pinia)
  const store = useAlbumStore('mainId')
  store.fetched = true
  store.albums = new Map(
    [
      album('vault', 'Vault', 'alice/vault'),
      album('holiday', 'Holiday', 'alice/archive/holiday'),
      album('food', 'Food', 'alice/food'),
      album('dinner', 'Dinner', 'alice/food/dinner'),
      {
        ...album(`${VIRTUAL_GRANTOR_PREFIX}alice`, 'alice', 'alice'),
        albumId: `${VIRTUAL_GRANTOR_PREFIX}alice`
      }
    ].map((entry) => [entry.albumId, entry])
  )

  const router = createTestRouter()
  await router.push(path)
  await router.isReady()

  const Host = defineComponent({
    setup() {
      return () => h(GrantedAlbumTree, { sharer: 'alice' })
    }
  })

  await render(Host, {
    global: {
      plugins: [createTestVuetify(), pinia, router],
      provide: { windowWidth: ref(1024) },
      stubs: { transition: false, 'transition-group': false }
    }
  })

  return { router }
}

const rect = (testId: string): DOMRect => page.getByTestId(testId).element().getBoundingClientRect()

describe('GrantedAlbumTree', () => {
  it('renders the grantor root level with album and folder tiles', async () => {
    const { router } = await mount()

    await expect.element(page.getByTestId('virtual-root-album-vault')).toBeVisible()
    await expect.element(page.getByTestId('granted-folder-archive')).toBeVisible()
    await expect.element(page.getByTestId('virtual-root-album-holiday')).not.toBeInTheDocument()
    await expect.element(page.getByText('Vault')).toBeVisible()
    expect(router.currentRoute.value.path).toBe('/my-albums/alice')
  })

  it('navigates one level deeper from a folder tile and breadcrumbs back', async () => {
    const { router } = await mount()

    await page.getByTestId('granted-folder-archive').click()

    await expect.poll(() => router.currentRoute.value.path).toBe('/my-albums/alice/archive')
    await expect.element(page.getByTestId('virtual-root-album-holiday')).toBeVisible()
    await expect.element(page.getByText('archive/holiday')).toBeVisible()
    await expect.element(page.getByTestId('virtual-root-album-vault')).not.toBeInTheDocument()

    await page.getByTestId('granted-breadcrumb-alice').click()

    await expect.poll(() => router.currentRoute.value.path).toBe('/my-albums/alice')
    await expect.element(page.getByTestId('virtual-root-album-holiday')).not.toBeInTheDocument()
    await expect.element(page.getByTestId('virtual-root-album-vault')).toBeVisible()
  })

  it('opens a deep-linked folder level directly', async () => {
    await mount('/my-albums/alice/archive')

    await expect.element(page.getByTestId('virtual-root-album-holiday')).toBeVisible()
    await expect.element(page.getByTestId('granted-breadcrumb-archive')).toBeVisible()
    await expect.element(page.getByTestId('virtual-root-album-vault')).not.toBeInTheDocument()
  })

  it('uses identical square tile chrome for folders and granted albums', async () => {
    await mount()

    const folder = rect('granted-folder-archive')
    const leaf = rect('virtual-root-album-vault')

    expect(folder.width).toBe(folder.height)
    expect(leaf.width).toBe(leaf.height)
    expect(folder.width).toBe(leaf.width)
    expect(folder.height).toBe(leaf.height)
  })

  it('renders a granted album with child albums as only its album tile', async () => {
    const { router } = await mount()

    await expect.element(page.getByTestId('virtual-root-album-food')).toBeVisible()
    await expect.element(page.getByTestId('virtual-root-album-dinner')).not.toBeInTheDocument()
    await expect.element(page.getByTestId('granted-folder-food')).not.toBeInTheDocument()

    await page.getByTestId('virtual-root-album-food').click()

    await expect.poll(() => router.currentRoute.value.path).toBe('/album/food')
  })

  it('links a leaf tile to its album route', async () => {
    const { router } = await mount()

    await page.getByTestId('virtual-root-album-vault').click()

    await expect.poll(() => router.currentRoute.value.path).toBe('/album/vault')
  })
})
