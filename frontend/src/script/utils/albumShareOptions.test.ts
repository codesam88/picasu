import { describe, expect, test } from 'vitest'
import { albumUserShareOption } from './albumShareOptions'
import type { AlbumInfo } from '@type/types'

const album = (overrides: Partial<AlbumInfo> = {}): AlbumInfo => ({
  albumId: 'vault',
  albumName: 'Vault',
  shareList: new Map(),
  displayName: 'Vault',
  dirPath: null,
  root: 'personal',
  owner: 'alice',
  parentAlbumId: null,
  ...overrides
})

describe('albumUserShareOption', () => {
  test('enables user sharing for the caller-owned personal album with the album pre-selected', () => {
    const option = albumUserShareOption(album(), 'alice')
    expect(option.enabled).toBe(true)
    expect(option.reason).toBeNull()
    expect(option.subject).toEqual({ type: 'album', albumId: 'vault' })
  })

  test('disables with a reason for a global album', () => {
    const option = albumUserShareOption(album({ root: 'global', owner: null }), 'alice')
    expect(option.enabled).toBe(false)
    expect(option.reason).toMatch(/Public Share/)
  })

  test('disables with a reason for an album shared with the caller', () => {
    const option = albumUserShareOption(album({ owner: 'carol', grantedBy: 'carol' }), 'alice')
    expect(option.enabled).toBe(false)
    expect(option.reason).toMatch(/shared with you/)
  })

  test('disables with a reason for another user’s album without a share marker', () => {
    const option = albumUserShareOption(album({ owner: 'carol' }), 'alice')
    expect(option.enabled).toBe(false)
    expect(option.reason).toMatch(/only .*own/i)
  })

  test('disables when no album is selected', () => {
    const option = albumUserShareOption(null, 'alice')
    expect(option.enabled).toBe(false)
    expect(option.reason).not.toBeNull()
  })
})
