import { describe, expect, test } from 'vitest'
import { groupGrantedByGrantor } from './grantGroups'
import type { AlbumInfo } from '@type/types'

const album = (albumId: string, displayName: string, grantedBy?: string | null): AlbumInfo => ({
  albumId,
  albumName: displayName,
  shareList: new Map(),
  displayName,
  dirPath: null,
  root: 'personal',
  owner: 'alice',
  parentAlbumId: null,
  ...(grantedBy === undefined ? {} : { grantedBy })
})

describe('groupGrantedByGrantor', () => {
  test('groups granted rows by grantor, omitting own rows', () => {
    const groups = groupGrantedByGrantor([
      album('own', 'Mine'),
      album('a1', 'Zebra', 'alice'),
      album('a2', 'Apple', 'alice'),
      album('c1', 'Solo', 'carol'),
      album('null-marker', 'Plain', null)
    ])
    expect(groups.map((g) => g.grantor)).toEqual(['alice', 'carol'])
    expect(groups[0]?.albums.map((a) => a.albumId)).toEqual(['a2', 'a1'])
    expect(groups[1]?.albums.map((a) => a.albumId)).toEqual(['c1'])
  })

  test('empty input yields no groups', () => {
    expect(groupGrantedByGrantor([])).toEqual([])
  })
})
