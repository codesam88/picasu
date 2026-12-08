import { beforeEach, describe, expect, test, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { clearGrantorCoverCache, coverKey, locateGrantedRow } from './grantorCover'
import { useTokenStore } from '@/store/tokenStore'
import type { PrefetchReturn } from '@type/types'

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

beforeEach(() => {
  clearGrantorCoverCache()
  prefetchMock.mockReset()
  getMock.mockReset()
  setActivePinia(createPinia())
})

describe('locateGrantedRow', () => {
  test('resolves the located album row and memoizes one lookup per sharer', async () => {
    prefetchMock.mockResolvedValue(prefetchReturn(0))
    getMock.mockResolvedValue({ data: [albumRow('vault')] })

    const first = locateGrantedRow('alice', 'vault')
    // A later caller can pass a different album id (the drill-in may ask for
    // another row); the sharer-scoped promise must still be reused.
    const second = locateGrantedRow('alice', 'holiday')

    expect(prefetchMock).toHaveBeenCalledTimes(1)
    expect(prefetchMock).toHaveBeenCalledWith(expect.any(String), '', '', 'vault', true, 'alice')

    await expect(first).resolves.toMatchObject({
      albumId: 'vault',
      data: { type: 'album', id: 'vault', cover: 'cover-asset', coverHash: 'cover-hash' }
    })
    await expect(second).resolves.toBe(await first)
  })

  test('keeps the cover serving token for the album tile', async () => {
    prefetchMock.mockResolvedValue(prefetchReturn(0))
    getMock.mockResolvedValue({ data: [albumRow('vault')] })

    await locateGrantedRow('alice', 'vault')

    expect(useTokenStore('mainId').assetTokenMap.get('cover-asset')).toBe('cover-token')
  })

  test('looks up each sharer separately', async () => {
    prefetchMock.mockResolvedValue(prefetchReturn(0))
    getMock.mockResolvedValue({ data: [albumRow('vault')] })

    await locateGrantedRow('alice', 'vault')
    await locateGrantedRow('carol', 'cavern')

    expect(prefetchMock).toHaveBeenCalledTimes(2)
  })

  test('returns null when the located row cannot be found', async () => {
    prefetchMock.mockResolvedValue(prefetchReturn(null))

    await expect(locateGrantedRow('alice', 'vault')).resolves.toBeNull()
    expect(getMock).not.toHaveBeenCalled()
  })

  test('returns null without throwing or logging when the lookup fails', async () => {
    const consoleError = vi.spyOn(console, 'error').mockImplementation(() => undefined)
    prefetchMock.mockRejectedValue(new Error('network down'))

    await expect(locateGrantedRow('alice', 'vault')).resolves.toBeNull()
    expect(consoleError).not.toHaveBeenCalled()
    consoleError.mockRestore()
  })

  test('memoizes the null outcome for a failed lookup', async () => {
    prefetchMock.mockRejectedValue(new Error('network down'))

    await expect(locateGrantedRow('alice', 'vault')).resolves.toBeNull()
    await expect(locateGrantedRow('alice', 'holiday')).resolves.toBeNull()

    expect(prefetchMock).toHaveBeenCalledTimes(1)
  })
})

describe('coverKey', () => {
  test('separates sharers and their albums', () => {
    expect(coverKey('alice', 'vault')).not.toBe(coverKey('bob', 'vault'))
    expect(coverKey('alice', 'vault')).not.toBe(coverKey('alice', 'holiday'))
  })
})
