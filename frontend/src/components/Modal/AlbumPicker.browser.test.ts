import '@/style/common.scss'
import { describe, expect, it, vi } from 'vitest'
import { page } from 'vitest/browser'
import { render } from 'vitest-browser-vue'
import { defineComponent, h, ref } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import AlbumPicker from './AlbumPicker.vue'
import { createTestVuetify } from '@/components/testing/browserSetup'
import { useAlbumStore } from '@/store/albumStore'
import { useSessionStore } from '@/store/sessionStore'
import { useConfigStore } from '@/store/configStore'
import { useModalStore } from '@/store/modalStore'
import type { AlbumInfo } from '@type/types'

vi.mock('@/db/settingsDb', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/db/settingsDb')>()
  return {
    ...actual,
    getOnConflict: vi.fn().mockResolvedValue(null),
    storeOnConflict: vi.fn().mockResolvedValue(undefined)
  }
})

const RouteView = defineComponent({ render: () => h('div') })

function createTestRouter() {
  return createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', name: 'timeline', component: RouteView }]
  })
}

function defaultAlbums(): Map<string, AlbumInfo> {
  return new Map([
    [
      'gr',
      {
        albumId: 'gr',
        albumName: 'Images',
        shareList: new Map(),
        displayName: 'Images',
        dirPath: '',
        root: 'global',
        owner: null,
        parentAlbumId: null
      }
    ],
    [
      'g1',
      {
        albumId: 'g1',
        albumName: 'Global One',
        shareList: new Map(),
        displayName: 'Global One',
        dirPath: 'Global One',
        root: 'global',
        owner: null,
        parentAlbumId: 'gr'
      }
    ],
    [
      'g2',
      {
        albumId: 'g2',
        albumName: 'Global Two',
        shareList: new Map(),
        displayName: 'Global Two',
        dirPath: 'Global Two',
        root: 'global',
        owner: null,
        parentAlbumId: 'gr'
      }
    ],
    [
      'pr1',
      {
        albumId: 'pr1',
        albumName: 'user1',
        shareList: new Map(),
        displayName: 'user1',
        dirPath: 'user1',
        root: 'personal',
        owner: 'user1',
        parentAlbumId: null
      }
    ],
    [
      'p1',
      {
        albumId: 'p1',
        albumName: 'Personal One',
        shareList: new Map(),
        displayName: 'Personal One',
        dirPath: 'user1/Personal One',
        root: 'personal',
        owner: 'user1',
        parentAlbumId: 'pr1'
      }
    ],
    [
      'pr2',
      {
        albumId: 'pr2',
        albumName: 'user2',
        shareList: new Map(),
        displayName: 'user2',
        dirPath: 'user2',
        root: 'personal',
        owner: 'user2',
        parentAlbumId: null
      }
    ],
    [
      'p2',
      {
        albumId: 'p2',
        albumName: 'Personal Two',
        shareList: new Map(),
        displayName: 'Personal Two',
        dirPath: 'user2/Personal Two',
        root: 'personal',
        owner: 'user2',
        parentAlbumId: 'pr2'
      }
    ]
  ])
}

/** Global root plus `count` direct children; the personal root is seeded by the picker. */
function albumsWithChildren(count: number): Map<string, AlbumInfo> {
  const albums = new Map<string, AlbumInfo>()
  albums.set('gr', {
    albumId: 'gr',
    albumName: 'Images',
    shareList: new Map(),
    displayName: 'Images',
    dirPath: '',
    root: 'global',
    owner: null,
    parentAlbumId: null
  })
  for (let i = 0; i < count; i++) {
    const id = `g${i}`
    albums.set(id, {
      albumId: id,
      albumName: `Global Album ${i}`,
      shareList: new Map(),
      displayName: `Global Album ${i}`,
      dirPath: `Global Album ${i}`,
      root: 'global',
      owner: null,
      parentAlbumId: 'gr'
    })
  }
  return albums
}

async function mountPicker(
  buildAlbums: () => Map<string, AlbumInfo> = defaultAlbums,
  theme: 'light' | 'dark' = 'light'
) {
  const pinia = createPinia()
  setActivePinia(pinia)

  const sessionStore = useSessionStore('mainId')
  sessionStore.profile = { userId: 'user1', admin: false }

  const configStore = useConfigStore('mainId')
  configStore.config = {
    limits: {},
    readOnlyMode: false,
    fsNotifyWatcher: true,
    personalAlbumsEnabled: true,
    authKey: null,
    uploadFolder: null,
    maxUploadSize: 104857600,
    autoRenameUploads: true
  }

  const albumStore = useAlbumStore('mainId')
  albumStore.fetched = true
  albumStore.albums = buildAlbums()

  const modalStore = useModalStore('mainId')
  modalStore.assignAlbumBatch = false

  const router = createTestRouter()
  await router.push('/')
  await router.isReady()

  const open = ref(true)
  const selected = ref<string | null>(null)

  const Host = defineComponent({
    setup() {
      return () =>
        h(AlbumPicker, {
          modelValue: open.value,
          title: 'Select Album',
          action: 'Select',
          conflictMode: 'hidden',
          mode: 'select',
          'onUpdate:modelValue': (v: boolean) => {
            open.value = v
          },
          onSelect: (id: string | null) => {
            selected.value = id
          }
        })
    }
  })

  const result = await render(Host, {
    global: {
      plugins: [createTestVuetify({ defaultTheme: theme }), pinia, router],
      stubs: { transition: false, 'transition-group': false }
    }
  })

  return { open, selected, result }
}

function selectedAlbumId() {
  return page.getByTestId('picker-selection').element().getAttribute('data-id') ?? ''
}

describe('AlbumPicker selection', () => {
  it('selects a global album on click', async () => {
    const { result } = await mountPicker()

    await page.getByTestId('picker-node-root:shared').click()
    await page.getByTestId('picker-node-g1').click()

    await expect.poll(() => selectedAlbumId()).toBe('g1')

    await result.unmount()
  })

  it('switches selection across tabs', async () => {
    const { result } = await mountPicker()

    await page.getByTestId('picker-node-root:shared').click()
    await page.getByTestId('picker-node-g1').click()
    await expect.poll(() => selectedAlbumId()).toBe('g1')

    await page.getByTestId('picker-tab-personal').click()
    await page.getByTestId('picker-node-root:personal').click()
    await expect.element(page.getByTestId('picker-node-p1')).toBeVisible()
    await page.getByTestId('picker-node-p1').click()
    await expect.poll(() => selectedAlbumId()).toBe('p1')

    await result.unmount()
  })
})

describe('AlbumPicker tree structure', () => {
  it('expands a synthetic root to reveal its direct children', async () => {
    const { result } = await mountPicker()

    await page.getByTestId('picker-node-root:shared').click()

    await expect.element(page.getByTestId('picker-node-g1')).toBeVisible()
    await expect.element(page.getByTestId('picker-node-g2')).toBeVisible()

    const rootGroup = page.getByTestId('picker-node-root:shared').element().closest('.v-list-group')
    expect(rootGroup?.querySelector('[data-testid="picker-node-g1"]')).not.toBeNull()
    expect(rootGroup?.querySelector('[data-testid="picker-node-g2"]')).not.toBeNull()

    await result.unmount()
  })

  it('attaches top-level albums directly under synthetic roots', async () => {
    const { result } = await mountPicker()

    // Global
    await page.getByTestId('picker-node-root:shared').click()
    const globalRoot = page
      .getByTestId('picker-node-root:shared')
      .element()
      .closest('.v-list-group')
    expect(globalRoot?.querySelector('[data-testid="picker-node-g1"]')).not.toBeNull()
    expect(globalRoot?.querySelector('[data-testid="picker-node-g2"]')).not.toBeNull()

    // Personal
    await page.getByTestId('picker-tab-personal').click()
    await page.getByTestId('picker-node-root:personal').click()
    const personalRoot = page
      .getByTestId('picker-node-root:personal')
      .element()
      .closest('.v-list-group')
    expect(personalRoot?.querySelector('[data-testid="picker-node-p1"]')).not.toBeNull()

    // No intermediate username node under the personal root.
    expect(personalRoot?.querySelector('[data-testid="picker-node-pr1"]')).toBeNull()

    await result.unmount()
  })
})

describe('AlbumPicker virtual grantor rows', () => {
  it('keeps the virtual grantor root out of the personal tree', async () => {
    const albums = defaultAlbums()
    albums.set('virtual:grantor:alice', {
      albumId: 'virtual:grantor:alice',
      albumName: 'alice',
      shareList: new Map(),
      displayName: 'alice',
      dirPath: 'alice',
      root: 'personal',
      owner: 'alice',
      parentAlbumId: null,
      grantedBy: 'alice'
    })
    albums.set('avault', {
      albumId: 'avault',
      albumName: 'Vault',
      shareList: new Map(),
      displayName: 'Vault',
      dirPath: 'alice/vault',
      root: 'personal',
      owner: 'alice',
      parentAlbumId: null,
      grantedBy: 'alice'
    })
    const { result } = await mountPicker(() => albums)

    await page.getByTestId('picker-tab-personal').click()

    // The virtual row classifies as a root and is skipped; the real granted
    // album still appears under the sharer's synthetic root.
    await expect
      .element(page.getByTestId('picker-node-virtual:grantor:alice'))
      .not.toBeInTheDocument()
    await page.getByTestId('picker-node-root:personal:alice').click()
    await expect.element(page.getByTestId('picker-node-avault')).toBeVisible()

    await result.unmount()
  })
})

describe('AlbumPicker dismissal', () => {
  it('cancels on the global tab', async () => {
    const { open, result } = await mountPicker()

    await page.getByTestId('picker-cancel').click()

    await expect.poll(() => open.value).toBe(false)

    await result.unmount()
  })

  it('cancels on the personal tab', async () => {
    const { open, result } = await mountPicker()

    await page.getByTestId('picker-tab-personal').click()
    await page.getByTestId('picker-cancel').click()

    await expect.poll(() => open.value).toBe(false)

    await result.unmount()
  })
})

interface LayoutMetrics {
  cardW: number
  cardH: number
  cardClientH: number
  cardScrollH: number
  headerH: number
  tabsH: number
  tabButtonH: number
  searchH: number
  listClientH: number
  listScrollH: number
  listOverflowY: string
  tabsToSearchGap: number
  searchToListGap: number
  searchEditable: boolean
}

function query(sel: string): HTMLElement | null {
  return document.querySelector<HTMLElement>(`#album-picker-modal ${sel}`)
}

/**
 * Geometry of the fixed dialog shell and its rigid header zone. Offsets are
 * used instead of rects so the dialog transition's scale transform cannot
 * distort the numbers.
 */
async function measureLayout(): Promise<LayoutMetrics> {
  const card = query('.v-card')
  const header = query('.album-picker-header')
  const tabs = query('.v-tabs')
  const search = query('.album-picker-search')
  const list = query('.album-list-container')
  if (!card || !tabs || !search || !list) {
    throw new Error('AlbumPicker layout elements are missing')
  }

  const tabButtons = [...document.querySelectorAll<HTMLElement>('#album-picker-modal .v-tab')]
  const tabButtonH = tabButtons.reduce((max, el) => Math.max(max, el.offsetHeight), 0)

  const tabsBottom = tabs.offsetTop + tabs.offsetHeight
  const searchTop = search.offsetTop
  const searchBottom = searchTop + search.offsetHeight
  const listTop = list.offsetTop

  const metrics: LayoutMetrics = {
    cardW: card.offsetWidth,
    cardH: card.offsetHeight,
    cardClientH: card.clientHeight,
    cardScrollH: card.scrollHeight,
    headerH: header ? header.offsetHeight : -1,
    tabsH: tabs.offsetHeight,
    tabButtonH,
    searchH: search.offsetHeight,
    listClientH: list.clientHeight,
    listScrollH: list.scrollHeight,
    listOverflowY: getComputedStyle(list).overflowY,
    tabsToSearchGap: searchTop - tabsBottom,
    searchToListGap: listTop - searchBottom,
    searchEditable: false
  }

  // Geometry first: typing filters the tree and would change list heights.
  const searchInput = page.getByLabelText('Search albums')
  await searchInput.fill('probe')
  metrics.searchEditable = (searchInput.element() as HTMLInputElement).value === 'probe'

  return metrics
}

async function measureFor(
  buildAlbums: () => Map<string, AlbumInfo>,
  theme: 'light' | 'dark',
  waitForOverflow = false
): Promise<LayoutMetrics> {
  const { result } = await mountPicker(buildAlbums, theme)
  if (waitForOverflow) {
    // The open group animates to its full height; measuring mid-transition
    // would report a non-scrolling tree.
    await expect
      .poll(() => {
        const list = query('.album-list-container')
        return list !== null && list.scrollHeight > list.clientHeight
      })
      .toBe(true)
  }
  const metrics = await measureLayout()
  await result.unmount()
  return metrics
}

describe('AlbumPicker layout stability', () => {
  it('keeps the header zone and dialog size independent of tree content', async () => {
    const narrow = await measureFor(() => albumsWithChildren(0), 'light')
    const overflow = await measureFor(() => albumsWithChildren(200), 'light', true)
    const overflowDark = await measureFor(() => albumsWithChildren(200), 'dark', true)

    // Outer dialog dimensions are identical for narrow and overflowing content,
    // and identical across themes.
    expect({ w: overflow.cardW, h: overflow.cardH }).toEqual({
      w: narrow.cardW,
      h: narrow.cardH
    })
    expect({ w: overflowDark.cardW, h: overflowDark.cardH }).toEqual({
      w: overflow.cardW,
      h: overflow.cardH
    })

    // Single header height that never changes with row count, in both themes.
    expect(narrow.headerH).toBeGreaterThan(0)
    expect(overflow.headerH).toBe(narrow.headerH)
    expect(overflowDark.headerH).toBe(narrow.headerH)

    // Tabs keep their intrinsic size: the tab bar is never squeezed below its
    // own buttons, and its height does not depend on tree content.
    expect(narrow.tabsH).toBeGreaterThanOrEqual(narrow.tabButtonH)
    expect(overflow.tabsH).toBe(narrow.tabsH)
    expect(overflow.tabsH).toBeGreaterThanOrEqual(overflow.tabButtonH)
    expect(overflowDark.tabsH).toBe(narrow.tabsH)

    // Search field height is stable too.
    expect(overflow.searchH).toBe(narrow.searchH)
    expect(overflowDark.searchH).toBe(narrow.searchH)

    // The tree container is the sole scroller; the dialog shell never
    // overflows its fixed height.
    expect(overflow.listOverflowY).toBe('auto')
    expect(overflow.listScrollH).toBeGreaterThan(overflow.listClientH)
    expect(overflow.cardScrollH).toBeLessThanOrEqual(overflow.cardClientH)
    expect(narrow.cardScrollH).toBeLessThanOrEqual(narrow.cardClientH)
    expect(overflowDark.cardScrollH).toBeLessThanOrEqual(overflowDark.cardClientH)

    // No overlap between the stacked header rows and the tree, in both themes.
    for (const metrics of [narrow, overflow, overflowDark]) {
      expect(metrics.tabsToSearchGap).toBeGreaterThanOrEqual(-1)
      expect(metrics.searchToListGap).toBeGreaterThanOrEqual(-1)
    }

    // Search field stays usable regardless of tree content.
    expect(narrow.searchEditable).toBe(true)
    expect(overflow.searchEditable).toBe(true)
    expect(overflowDark.searchEditable).toBe(true)
  })
})
