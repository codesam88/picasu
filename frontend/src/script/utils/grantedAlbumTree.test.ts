import { describe, expect, test } from 'vitest'
import { buildGrantedAlbumTree, grantedLevelNodes } from './grantedAlbumTree'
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

  test('keeps a granted album and its child grants on the same path', () => {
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

describe('grantedLevelNodes', () => {
  const tree = buildGrantedAlbumTree(
    [album('vault', 'Vault', 'alice/vault'), album('holiday', 'Holiday', 'alice/archive/holiday')],
    'alice'
  )

  test('lists the children of the grantor root', () => {
    expect(grantedLevelNodes(tree, '').map((node) => node.name)).toEqual(['archive', 'vault'])
  })

  test('descends one path level without a separate expansion state', () => {
    expect(grantedLevelNodes(tree, 'archive').map((node) => node.name)).toEqual(['holiday'])
  })

  test('returns no nodes for an unknown or leaf path', () => {
    expect(grantedLevelNodes(tree, 'missing')).toEqual([])
    expect(grantedLevelNodes(tree, 'archive/holiday')).toEqual([])
  })
})
