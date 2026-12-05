import { describe, expect, test } from 'vitest'
import { groupSharedSubAlbums } from './userShareGroups'
import type { AlbumInfo } from '@type/types'

const album = (
  albumId: string,
  displayName: string,
  grantedBy?: string | null,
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
  ...(grantedBy === undefined ? {} : { grantedBy })
})

describe('groupSharedSubAlbums', () => {
  test('groups non-root granted albums by sharer with sub-root paths, in path order', () => {
    const groups = groupSharedSubAlbums([
      album('own-root', 'Mine', undefined, 'bob', 'bob'),
      album('alice-root', 'Alice', 'alice', 'alice', 'alice'),
      album('vault', 'Vault', 'alice', 'alice/vault', 'alice'),
      album('holiday', 'Holiday', 'alice', 'alice/archive/holiday', 'alice'),
      album('cavern', 'Cavern', 'carol', 'carol/cavern', 'carol'),
      album('own-sub', 'Own Sub', undefined, 'bob/sub', 'bob'),
      album('no-dir', 'No Dir', 'alice', null, 'alice')
    ])
    expect(groups.map((g) => g.sharer)).toEqual(['alice', 'carol'])
    const alice = groups[0]?.albums ?? []
    // 'archive/holiday' sorts before 'vault'; the root album itself is out.
    expect(alice.map((e) => e.subPath)).toEqual(['archive/holiday', 'vault'])
    expect(alice.map((e) => e.album.albumId)).toEqual(['holiday', 'vault'])
    expect(alice[0]?.parent).toBe('archive')
    expect(alice[1]?.parent).toBeNull()
    expect(groups[1]?.albums.map((e) => e.subPath)).toEqual(['cavern'])
  })

  test('empty input and ungranted rows yield no groups', () => {
    expect(groupSharedSubAlbums([])).toEqual([])
    expect(
      groupSharedSubAlbums([
        album('own', 'Mine', undefined, 'bob', 'bob'),
        album('other', 'Other', undefined, 'alice/x', 'alice')
      ])
    ).toEqual([])
  })
})
