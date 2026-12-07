import '@/style/common.scss'
import { describe, expect, it } from 'vitest'
import { page } from 'vitest/browser'
import { render } from 'vitest-browser-vue'
import { defineComponent, h, ref } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter, type RouteMeta, type Router } from 'vue-router'
import GalleryBar from './GalleryBar.vue'
import { createTestVuetify } from '@/components/testing/browserSetup'
import { useAlbumStore } from '@/store/albumStore'
import { useSessionStore } from '@/store/sessionStore'
import type { AlbumInfo } from '@type/types'

const RouteView = defineComponent({
  render() {
    return h('div', { 'data-testid': 'route-view' })
  }
})

const myAlbumsMeta = { level: 1, baseName: 'my-albums' } as RouteMeta
const albumMeta = { level: 1, baseName: 'album' } as RouteMeta

function createTestRouter(): Router {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', name: 'timeline', component: RouteView },
      { path: '/my-albums', name: 'my-albums', component: RouteView, meta: myAlbumsMeta },
      {
        path: '/albums',
        name: 'albums',
        component: RouteView,
        meta: { level: 1, baseName: 'albums' } as RouteMeta
      },
      {
        path: '/my-albums/:sharer/:subPath(.*)*',
        name: 'myAlbumsSharer',
        component: RouteView,
        meta: myAlbumsMeta
      },
      { path: '/album/:albumId', name: 'album', component: RouteView, meta: albumMeta }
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

async function mount(path: string, albums: AlbumInfo[] = [], fetched = true) {
  const pinia = createPinia()
  setActivePinia(pinia)
  useSessionStore('mainId').profile = { userId: 'bob', admin: false }
  const store = useAlbumStore('mainId')
  store.fetched = fetched
  store.albums = new Map(albums.map((entry) => [entry.albumId, entry]))

  const router = createTestRouter()
  await router.push(path)
  await router.isReady()

  await render(GalleryBar, {
    global: {
      plugins: [createTestVuetify(), pinia, router],
      provide: { showNavPanel: ref(true) },
      stubs: { transition: false, 'transition-group': false }
    }
  })

  return { router }
}

describe('GalleryBar', () => {
  it('renders the grantor trail inside the toolbar on the drill-in route', async () => {
    await mount('/my-albums/alice')

    const trail = page.getByTestId('granted-breadcrumb')
    await expect.element(trail).toBeVisible()
    expect(trail.element().closest('.v-toolbar')).not.toBeNull()
    await expect
      .element(page.getByTestId('granted-breadcrumb-my-albums'))
      .toHaveTextContent('My Albums')
    await expect.element(page.getByTestId('granted-breadcrumb-alice')).toHaveTextContent('alice')
    await expect.element(page.getByTestId('page-title')).not.toBeInTheDocument()
  })

  it('keeps the roots view title unchanged', async () => {
    await mount('/my-albums')

    await expect.element(page.getByTestId('page-title')).toHaveTextContent('My Albums')
  })

  it('adds the current drill-in folder to the toolbar trail', async () => {
    await mount('/my-albums/alice/archive', [album('holiday', 'Holiday', 'alice/archive/holiday')])

    await expect.element(page.getByTestId('granted-breadcrumb-alice')).toHaveTextContent('alice')
    await expect
      .element(page.getByTestId('granted-breadcrumb-archive'))
      .toHaveTextContent('archive')
  })

  it('returns to the sharer root from the toolbar trail', async () => {
    const { router } = await mount('/my-albums/alice/archive')

    await page.getByTestId('granted-breadcrumb-alice').click()

    await expect.poll(() => router.currentRoute.value.path).toBe('/my-albums/alice')
  })

  it('collapses a long drill-in trail while pinning My Albums and the sharer', async () => {
    await mount('/my-albums/alice/a/b/c/d/e/f')

    await expect
      .element(page.getByTestId('granted-breadcrumb-my-albums'))
      .toHaveTextContent('My Albums')
    await expect.element(page.getByTestId('granted-breadcrumb-alice')).toHaveTextContent('alice')
    await expect.element(page.getByTestId('granted-breadcrumb-overflow')).toBeVisible()
    await expect.element(page.getByTestId('granted-breadcrumb-a/b/c/d')).toHaveTextContent('d')
    await expect.element(page.getByTestId('granted-breadcrumb-a/b/c/d/e/f')).toHaveTextContent('f')
  })

  it('prefixes a granted album view with My Albums and the sharer', async () => {
    const { router } = await mount('/album/holiday', [
      album('holiday', 'Holiday', 'alice/archive/holiday')
    ])

    // The grantor trail replaces the plain page title, as on the drill-in.
    await expect.element(page.getByTestId('page-title')).not.toBeInTheDocument()
    expect(document.querySelectorAll('[data-testid="granted-breadcrumb"]')).toHaveLength(1)
    expect(document.querySelectorAll('[data-testid="granted-breadcrumb-my-albums"]')).toHaveLength(
      1
    )
    const toolbar = page.getByTestId('granted-breadcrumb').element().closest('.v-toolbar')
    expect(toolbar?.textContent.match(/My Albums/g)).toHaveLength(1)

    await expect
      .element(page.getByTestId('granted-breadcrumb-my-albums'))
      .toHaveTextContent('My Albums')
    await expect.element(page.getByTestId('granted-breadcrumb-alice')).toHaveTextContent('alice')
    await expect
      .element(page.getByTestId('granted-breadcrumb-archive'))
      .toHaveTextContent('archive')
    await expect
      .element(page.getByTestId('granted-breadcrumb-archive/holiday'))
      .toHaveTextContent('Holiday')

    await page.getByTestId('granted-breadcrumb-alice').click()
    await expect.poll(() => router.currentRoute.value.path).toBe('/my-albums/alice')
  })

  it('links an ungranted intermediate to its drill-in level', async () => {
    const { router } = await mount('/album/holiday', [
      album('holiday', 'Holiday', 'alice/archive/holiday')
    ])

    await page.getByTestId('granted-breadcrumb-archive').click()
    await expect.poll(() => router.currentRoute.value.path).toBe('/my-albums/alice/archive')
  })

  it('renders the own-root trail as My Albums / username', async () => {
    await mount('/album/own-root', [ownRootAlbum()])

    // The trail replaces the title, so the root label is not repeated.
    await expect.element(page.getByTestId('page-title')).not.toBeInTheDocument()
    expect(document.querySelectorAll('[data-testid="granted-breadcrumb"]')).toHaveLength(0)
    const text = breadcrumbText()
    expect(text.match(/My Albums/g)).toHaveLength(1)
    expect(text).toContain('bob')
    expect(text.trimStart().startsWith('/')).toBe(false)
    const myAlbums = page.getByRole('link', { name: 'My Albums' })
    await expect.element(myAlbums).toBeVisible()
    expect(myAlbums.element().getAttribute('href')).toBe('/my-albums')
    expect(page.getByRole('link', { name: 'bob' }).element().getAttribute('href')).toBe(
      '/album/own-root'
    )
  })

  it('renders the own sub-album trail without a leading divider', async () => {
    await mount('/album/own-photos', [ownRootAlbum(), ownAlbum()])

    await expect.element(page.getByTestId('page-title')).not.toBeInTheDocument()
    const text = breadcrumbText()
    expect(text.match(/My Albums/g)).toHaveLength(1)
    expect(text).toContain('bob')
    expect(text.match(/Photos/g)).toHaveLength(1)
    expect(text.trimStart().startsWith('/')).toBe(false)
    expect(page.getByRole('link', { name: 'My Albums' }).element().getAttribute('href')).toBe(
      '/my-albums'
    )
    expect(page.getByRole('link', { name: 'bob' }).element().getAttribute('href')).toBe(
      '/album/own-root'
    )
    expect(page.getByRole('link', { name: 'Photos' }).element().getAttribute('href')).toBe(
      '/album/own-photos'
    )
  })

  it('prefixes a global root trail with Albums in place of the title', async () => {
    await mount('/album/global-photos', [globalAlbum()])

    await expect.element(page.getByTestId('page-title')).not.toBeInTheDocument()
    const text = breadcrumbText()
    expect(text.match(/Albums/g)).toHaveLength(1)
    expect(text).toContain('Landscapes')
    expect(text.trimStart().startsWith('/')).toBe(false)
    expect(page.getByRole('link', { name: 'Albums' }).element().getAttribute('href')).toBe(
      '/albums'
    )
    expect(page.getByRole('link', { name: 'Landscapes' }).element().getAttribute('href')).toBe(
      '/album/global-photos'
    )
  })

  it('prefixes a global sub-album trail with Albums and the root', async () => {
    await mount('/album/global-sub', [globalAlbum(), globalSubAlbum()])

    await expect.element(page.getByTestId('page-title')).not.toBeInTheDocument()
    const text = breadcrumbText()
    expect(text.match(/Albums/g)).toHaveLength(1)
    expect(text).toContain('Landscapes')
    expect(text).toContain('Mountains')
    expect(text.trimStart().startsWith('/')).toBe(false)
    expect(page.getByRole('link', { name: 'Albums' }).element().getAttribute('href')).toBe(
      '/albums'
    )
    expect(page.getByRole('link', { name: 'Landscapes' }).element().getAttribute('href')).toBe(
      '/album/global-photos'
    )
    expect(page.getByRole('link', { name: 'Mountains' }).element().getAttribute('href')).toBe(
      '/album/global-sub'
    )
  })

  it('falls back to the album title when the album row is missing', async () => {
    await mount('/album/missing')

    await expect.element(page.getByTestId('page-title')).toHaveTextContent('Albums')
  })

  it('reserves the title slot instead of the fallback title before albums load', async () => {
    await mount('/album/holiday', [], false)

    await expect.element(page.getByTestId('page-title')).not.toBeInTheDocument()
    expect(document.querySelectorAll('.v-breadcrumbs')).toHaveLength(0)
    const placeholder = page.getByTestId('page-title-placeholder')
    await expect.element(placeholder).toBeVisible()
    expect(placeholder.element().getBoundingClientRect().height).toBeGreaterThan(0)
  })

  it('keeps the trail while a navigated-to album awaits its refetch', async () => {
    const { router } = await mount('/album/holiday', [
      album('holiday', 'Holiday', 'alice/archive/holiday'),
      album('vault', 'Vault', 'alice/vault')
    ])
    await expect.element(page.getByTestId('granted-breadcrumb-archive/holiday')).toBeVisible()

    // A gallery unmount marks the set stale but keeps the rows; navigation
    // must resolve the next trail from them instead of flashing the fallback.
    useAlbumStore('mainId').invalidate()
    await router.push('/album/vault')

    await expect.element(page.getByTestId('granted-breadcrumb-alice')).toBeVisible()
    await expect.element(page.getByTestId('page-title')).not.toBeInTheDocument()
    expect(document.querySelectorAll('[data-testid="page-title-placeholder"]')).toHaveLength(0)
  })
})

function breadcrumbText(): string {
  const breadcrumbs = document.querySelector('.v-breadcrumbs')
  if (breadcrumbs === null) throw new Error('breadcrumb trail missing')
  return breadcrumbs.textContent
}

function ownRootAlbum(): AlbumInfo {
  return {
    albumId: 'own-root',
    albumName: 'Bob',
    shareList: new Map(),
    displayName: 'Bob',
    dirPath: 'bob',
    root: 'personal',
    owner: 'bob',
    parentAlbumId: null
  }
}

function globalAlbum(): AlbumInfo {
  return {
    albumId: 'global-photos',
    albumName: 'Landscapes',
    shareList: new Map(),
    displayName: 'Landscapes',
    dirPath: 'landscapes',
    root: 'global',
    owner: null,
    parentAlbumId: null
  }
}

function globalSubAlbum(): AlbumInfo {
  return {
    ...globalAlbum(),
    albumId: 'global-sub',
    albumName: 'Mountains',
    displayName: 'Mountains',
    dirPath: 'landscapes/mountains',
    parentAlbumId: 'global-photos'
  }
}

function ownAlbum(): AlbumInfo {
  return {
    ...ownRootAlbum(),
    albumId: 'own-photos',
    albumName: 'Photos',
    displayName: 'Photos',
    dirPath: 'bob/photos',
    parentAlbumId: 'own-root'
  }
}
