import '@/style/common.scss'
import { describe, expect, it } from 'vitest'
import { page } from 'vitest/browser'
import { render } from 'vitest-browser-vue'
import { defineComponent, h } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter, type Router } from 'vue-router'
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

function createTestRouter(): Router {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', name: 'timeline', component: RouteView },
      { path: '/my-albums', name: 'my-albums', component: RouteView },
      { path: '/my-albums/:sharer', name: 'myAlbumsSharer', component: RouteView },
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

async function mount() {
  const pinia = createPinia()
  setActivePinia(pinia)
  const store = useAlbumStore('mainId')
  store.fetched = true
  store.albums = new Map(
    [
      album('vault', 'Vault', 'alice/vault'),
      album('holiday', 'Holiday', 'alice/archive/holiday'),
      {
        ...album(`${VIRTUAL_GRANTOR_PREFIX}alice`, 'alice', 'alice'),
        albumId: `${VIRTUAL_GRANTOR_PREFIX}alice`
      }
    ].map((entry) => [entry.albumId, entry])
  )

  const router = createTestRouter()
  await router.push('/my-albums/alice')
  await router.isReady()

  const Host = defineComponent({
    setup() {
      return () => h(GrantedAlbumTree, { sharer: 'alice' })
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

describe('GrantedAlbumTree', () => {
  it('keeps intermediate folders folded until expanded, then reveals the leaf tile', async () => {
    await mount()

    await expect.element(page.getByTestId('virtual-root-album-vault')).toBeVisible()
    await expect.element(page.getByTestId('virtual-root-album-holiday')).not.toBeInTheDocument()
    await expect.element(page.getByTestId('granted-folder-archive')).toBeVisible()
    await expect.element(page.getByText('Vault')).toBeVisible()

    await page.getByTestId('granted-folder-archive').click()

    await expect.element(page.getByTestId('virtual-root-album-holiday')).toBeVisible()
    await expect.element(page.getByTestId('granted-breadcrumb-archive')).toBeVisible()
    await expect.element(page.getByText('archive/holiday')).toBeVisible()
  })

  it('collapses back to the sharer crumb and hides deeper leaves', async () => {
    await mount()

    await page.getByTestId('granted-folder-archive').click()
    await expect.element(page.getByTestId('virtual-root-album-holiday')).toBeVisible()

    await page.getByTestId('granted-breadcrumb-alice').click()

    await expect.element(page.getByTestId('virtual-root-album-holiday')).not.toBeInTheDocument()
    await expect.element(page.getByTestId('virtual-root-album-vault')).toBeVisible()
  })

  it('links a leaf tile to its album route', async () => {
    const { router } = await mount()

    await page.getByTestId('granted-folder-archive').click()
    await page.getByTestId('virtual-root-album-holiday').click()

    await expect.poll(() => router.currentRoute.value.path).toBe('/album/holiday')
  })
})
