import { describe, expect, it, vi } from 'vitest'
import { render } from 'vitest-browser-vue'
import { defineComponent, h } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import MainBlock from './MainBlock'
import { createTestVuetify } from '@/components/testing/browserSetup'
import { useDataStore } from '@/store/dataStore'
import { useImgStore } from '@/store/imgStore'
import { useAlbumStore } from '@/store/albumStore'
import { thumbnailCacheKey } from '@/worker/imgCache'
import { ALBUM_EMPTY_ICON } from '@utils/emptyState'
import type { AlbumInfo, DisplayElement, EnrichedUnifiedData } from '@type/types'

const displayElement: DisplayElement = {
  displayWidth: 240,
  displayHeight: 180,
  displayTopPixelAccumulated: 0
}

type AlbumData = Extract<EnrichedUnifiedData, { type: 'album' }>

function album(cover: string | null, coverHash: string | null): AlbumData {
  return {
    type: 'album',
    id: 'album-1',
    title: 'Trip',
    startTime: null,
    endTime: null,
    lastModifiedTime: 0,
    cover,
    coverHash,
    thumbhash: null,
    tags: [],
    itemCount: 0,
    itemSize: 0,
    pending: false,
    description: null,
    isTrashed: false,
    rating: null,
    updateAt: 0,
    shareList: {},
    thumbhashUrl: null,
    timestamp: 0,
    assetId: 'album-1'
  }
}

function albumInfo(data: AlbumData, overrides: Partial<AlbumInfo>): AlbumInfo {
  return {
    albumId: data.id,
    albumName: data.title,
    shareList: new Map(),
    displayName: data.title ?? 'Untitled',
    dirPath: null,
    root: 'personal',
    owner: null,
    parentAlbumId: null,
    ...overrides
  }
}

async function mountTile(data: AlbumData, coverUrl?: string, info: Partial<AlbumInfo> = {}) {
  const pinia = createPinia()
  setActivePinia(pinia)

  const dataStore = useDataStore('mainId')
  dataStore.data.set(0, data)
  useAlbumStore('mainId').albums.set(data.id, albumInfo(data, info))

  if (coverUrl !== undefined && data.cover !== null) {
    const imgStore = useImgStore('mainId')
    const cacheKey = thumbnailCacheKey({
      assetId: data.cover,
      tier: 'thumb',
      width: displayElement.displayWidth,
      height: displayElement.displayHeight,
      devicePixelRatio: window.devicePixelRatio,
      albumMode: true
    })
    imgStore.setImgUrl(data.cover, 'thumb', true, cacheKey, coverUrl)
  }

  const Host = defineComponent({
    render: () =>
      h(MainBlock, {
        index: 0,
        displayElement,
        isolationId: 'mainId',
        mobile: false,
        onPointerdown: vi.fn(),
        onPointerup: vi.fn(),
        onPointerleave: vi.fn(),
        onClick: vi.fn()
      })
  })

  return render(Host, { global: { plugins: [createTestVuetify(), pinia] } })
}

const folderPlaceholder = (container: HTMLElement): Element | null =>
  container.querySelector('[data-testid="album-folder-placeholder"]')

const placeholderIcon = (container: HTMLElement): Element | null =>
  folderPlaceholder(container)?.querySelector('.v-icon') ?? null

describe('MainBlock album tile placeholder', () => {
  it('renders the album empty-state folder mark when the album has no cover', async () => {
    const result = await mountTile(album(null, null))

    expect(folderPlaceholder(result.container)).not.toBeNull()
    expect(placeholderIcon(result.container)?.classList.contains(ALBUM_EMPTY_ICON)).toBe(true)
    expect(result.container.querySelector('img.desktop-small-image')).toBeNull()

    await result.unmount()
  })

  it('renders the cover instead of the folder placeholder when the album has one', async () => {
    const coverUrl = 'data:image/gif;base64,R0lGODlhAQABAAAAACw='
    const result = await mountTile(album('cover-asset', 'cover-hash'), coverUrl)

    expect(folderPlaceholder(result.container)).toBeNull()
    expect(result.container.querySelector('img.desktop-small-image')).not.toBeNull()

    await result.unmount()
  })

  it('shows the grantor-relative path on a granted album tile', async () => {
    const result = await mountTile(album(null, null), undefined, {
      owner: 'alice',
      grantedBy: 'alice',
      dirPath: 'alice/nature'
    })

    expect(result.container.textContent).toContain('Trip')
    expect(result.container.textContent).toContain('nature')
    expect(
      result.container.querySelector('[data-testid="virtual-root-album-album-1"]')
    ).not.toBeNull()

    await result.unmount()
  })

  it('omits the path context for a granted root, which the title already names', async () => {
    const result = await mountTile(album(null, null), undefined, {
      owner: 'alice',
      grantedBy: 'alice',
      dirPath: 'alice'
    })

    expect(result.container.textContent).not.toContain('alice')

    await result.unmount()
  })
})
