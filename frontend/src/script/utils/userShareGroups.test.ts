import { describe, expect, test } from 'vitest'
import {
  VIRTUAL_GRANTOR_PREFIX,
  grantedSubPath,
  grantorEntries,
  isVirtualGrantorRoot,
  topmostGrantorEntry
} from './userShareGroups'
import type { AlbumInfo } from '@type/types'

const album = (
  albumId: string,
  displayName: string,
  grantedBy: string | null = null,
  dirPath: string | null = null,
  owner = 'alice'
): AlbumInfo => ({
  albumId,
  albumName: displayName,
  shareList: new Map(),
  displayName,
  dirPath,
  root: 'personal',
  owner,
  parentAlbumId: null,
  ...(grantedBy === null ? {} : { grantedBy })
})

describe('isVirtualGrantorRoot', () => {
  test('recognizes the reserved prefix and only that prefix', () => {
    const virtual = album(`${VIRTUAL_GRANTOR_PREFIX}alice`, 'alice', 'alice', 'alice')
    expect(isVirtualGrantorRoot(virtual)).toBe(true)
    expect(isVirtualGrantorRoot(album('real', 'Real', 'alice', 'alice/vault'))).toBe(false)
  })
})

describe('grantedSubPath', () => {
  test('strips the sharer root and returns the path below it', () => {
    expect(grantedSubPath(album('vault', 'Vault', 'alice', 'alice/vault'))).toBe('vault')
    expect(grantedSubPath(album('holiday', 'Holiday', 'alice', 'alice/archive/holiday'))).toBe(
      'archive/holiday'
    )
    expect(grantedSubPath(album('root', 'Alice', 'alice', 'alice'))).toBe('')
  })

  test('omits rows without a grant marker or a usable relative path', () => {
    expect(grantedSubPath(album('own', 'Mine', null, 'bob/mine', 'bob'))).toBeNull()
    expect(grantedSubPath(album('nodir', 'No Dir', 'alice', null))).toBeNull()
    expect(grantedSubPath(album('foreign', 'Foreign', 'alice', 'carol/x'))).toBeNull()
  })
})

describe('grantorEntries', () => {
  test('lists non-root grants for one sharer in path order', () => {
    const entries = grantorEntries(
      [
        album('vault', 'Vault', 'alice', 'alice/vault'),
        album('holiday', 'Holiday', 'alice', 'alice/archive/holiday'),
        album('root', 'Alice', 'alice', 'alice'),
        album('carol', 'Cavern', 'carol', 'carol/cavern'),
        album('own', 'Mine', null, 'bob/mine', 'bob'),
        album(`${VIRTUAL_GRANTOR_PREFIX}alice`, 'alice', 'alice', 'alice')
      ],
      'alice'
    )
    expect(entries.map((entry) => entry.subPath)).toEqual(['archive/holiday', 'vault'])
    expect(entries.map((entry) => entry.album.albumId)).toEqual(['holiday', 'vault'])
  })
})

describe('topmostGrantorEntry', () => {
  test('prefers the shallowest granted path, then tree order', () => {
    const entries = grantorEntries(
      [
        album('holiday', 'Holiday', 'alice', 'alice/archive/holiday'),
        album('vault', 'Vault', 'alice', 'alice/vault'),
        album('rootish', 'Rootish', 'alice', 'alice/aaa')
      ],
      'alice'
    )
    expect(topmostGrantorEntry(entries)?.album.albumId).toBe('rootish')
    expect(topmostGrantorEntry([])).toBeUndefined()
  })
})
