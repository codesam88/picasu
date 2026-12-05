import { describe, expect, test } from 'vitest'
import { describeUserShareSubject, userShareKey } from './userShareDisplay'
import type { AlbumInfo } from '@type/types'

const albums = new Map<string, AlbumInfo>([
  [
    'vault',
    {
      albumId: 'vault',
      albumName: 'Vault',
      shareList: new Map(),
      displayName: 'Vault',
      dirPath: null,
      root: 'personal',
      owner: 'alice',
      parentAlbumId: null
    }
  ]
])

describe('describeUserShareSubject', () => {
  test('root subject names the whole personal library', () => {
    expect(describeUserShareSubject({ type: 'root' }, albums)).toBe('Entire personal library')
  })

  test('album subject resolves the display name, falling back to the id', () => {
    expect(describeUserShareSubject({ type: 'album', albumId: 'vault' }, albums)).toBe('Vault')
    expect(describeUserShareSubject({ type: 'album', albumId: 'missing' }, albums)).toBe('missing')
  })
})

describe('userShareKey', () => {
  test('keys a share by sharer, recipient and subject', () => {
    expect(
      userShareKey({
        sharer: 'alice',
        recipient: 'bob',
        subject: { type: 'root' },
        permission: 'read'
      })
    ).toBe('alice/bob/root')
    expect(
      userShareKey({
        sharer: 'alice',
        recipient: 'bob',
        subject: { type: 'album', albumId: 'vault' },
        permission: 'read'
      })
    ).toBe('alice/bob/vault')
  })
})
