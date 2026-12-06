import { describe, expect, test } from 'vitest'
import { ancestorPaths, buildGrantedAlbumTree, visibleGrantedRows } from './grantedAlbumTree'
import { VIRTUAL_GRANTOR_PREFIX } from './userShareGroups'
import type { AlbumInfo } from '@type/types'

const album = (
  albumId: string,
  displayName: string,
  dirPath: string | null,
  grantedBy: string | null = 'alice'
): AlbumInfo => ({
  albumId,
  albumName: displayName,
  shareList: new Map(),
  displayName,
  dirPath,
  root: 'personal',
  owner: grantedBy,
  parentAlbumId: null,
  ...(grantedBy === null ? {} : { grantedBy })
})

describe('buildGrantedAlbumTree', () => {
  test('nests granted albums under ungranted intermediate folders', () => {
    const tree = buildGrantedAlbumTree(
      [
        album('vault', 'Vault', 'alice/vault'),
        album('holiday', 'Holiday', 'alice/archive/holiday'),
        album('deep', 'Deep', 'alice/archive/2024/deep'),
        album('sibling', 'Sibling', 'alice/sibling', null),
        album(`${VIRTUAL_GRANTOR_PREFIX}alice`, 'alice', 'alice')
      ],
      'alice'
    )

    expect(tree.children.map((node) => node.name)).toEqual(['archive', 'vault'])
    const archive = tree.children[0]
    expect(archive?.album).toBeNull()
    expect(archive?.path).toBe('archive')

    const holiday = archive?.children.find((node) => node.name === 'holiday')
    expect(holiday?.album?.albumId).toBe('holiday')
    expect(holiday?.path).toBe('archive/holiday')

    const year = archive?.children.find((node) => node.name === '2024')
    expect(year?.album).toBeNull()
    expect(year?.children[0]?.album?.albumId).toBe('deep')
  })

  test('keeps an album tile and child folders on the same path', () => {
    const tree = buildGrantedAlbumTree(
      [
        album('archive', 'Archive', 'alice/archive'),
        album('holiday', 'Holiday', 'alice/archive/holiday')
      ],
      'alice'
    )

    const archive = tree.children[0]
    expect(archive?.album?.albumId).toBe('archive')
    expect(archive?.children.map((node) => node.name)).toEqual(['holiday'])
  })

  test('ignores rows from other sharers and the virtual root', () => {
    const tree = buildGrantedAlbumTree(
      [
        album('other', 'Other', 'carol/other', 'carol'),
        album(`${VIRTUAL_GRANTOR_PREFIX}alice`, 'alice', 'alice')
      ],
      'alice'
    )

    expect(tree.children).toEqual([])
  })
})

describe('visibleGrantedRows', () => {
  const tree = buildGrantedAlbumTree(
    [album('vault', 'Vault', 'alice/vault'), album('holiday', 'Holiday', 'alice/archive/holiday')],
    'alice'
  )

  test('shows root folders and leaves but hides collapsed children', () => {
    const rows = visibleGrantedRows(tree, new Set())
    expect(rows.map((row) => `${'  '.repeat(row.depth)}${row.node.name}`)).toEqual([
      'archive',
      'vault'
    ])
  })

  test('expands a folder in place', () => {
    const rows = visibleGrantedRows(tree, new Set(['archive']))
    expect(rows.map((row) => `${'  '.repeat(row.depth)}${row.node.name}`)).toEqual([
      'archive',
      '  holiday',
      'vault'
    ])
  })
})

describe('ancestorPaths', () => {
  test('lists every parent path without the path itself', () => {
    expect(ancestorPaths('archive/2024/holiday')).toEqual(['archive/2024', 'archive'])
    expect(ancestorPaths('archive')).toEqual([])
  })
})
