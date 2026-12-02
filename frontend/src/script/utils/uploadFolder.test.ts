import { describe, expect, test } from 'vitest'
import { selectedAlbumToUploadFolder } from './uploadFolder'

describe('selectedAlbumToUploadFolder mapping', () => {
  test('root selection: shared root', () => {
    expect(selectedAlbumToUploadFolder('root:shared', null, 'alice')).toBe('global/')
  })

  test('root selection: personal root uses current user segment', () => {
    expect(selectedAlbumToUploadFolder('root:personal', null, 'alice')).toBe('personal/alice/')
  })

  test('root selection: personal segment', () => {
    expect(selectedAlbumToUploadFolder('root:personal:bob', null, 'alice')).toBe('personal/bob/')
  })

  test('null/empty selection maps to empty string', () => {
    expect(selectedAlbumToUploadFolder(null, null, 'alice')).toBe('')
    expect(selectedAlbumToUploadFolder('', null, 'alice')).toBe('')
  })

  test('personal subalbum strips owner segment from dirPath', () => {
    expect(
      selectedAlbumToUploadFolder(
        'album-1',
        { dirPath: 'alice/uploads', root: 'personal', owner: 'alice' },
        'alice'
      )
    ).toBe('personal/alice/uploads')
  })

  test('personal nested subalbum keeps nested path', () => {
    expect(
      selectedAlbumToUploadFolder(
        'album-2',
        { dirPath: 'alice/uploads/nested', root: 'personal', owner: 'alice' },
        'alice'
      )
    ).toBe('personal/alice/uploads/nested')
  })

  test('personal root album (dirPath equals owner) maps to trailing-slash root', () => {
    expect(
      selectedAlbumToUploadFolder(
        'album-root',
        { dirPath: 'alice', root: 'personal', owner: 'alice' },
        'alice'
      )
    ).toBe('personal/alice/')
  })

  test('owner-segment stripping avoids double prefix', () => {
    // dirPath already contains owner; result must not be personal/alice/alice/uploads
    const result = selectedAlbumToUploadFolder(
      'album-3',
      { dirPath: 'alice/uploads', root: 'personal', owner: 'alice' },
      'alice'
    )
    expect(result).not.toBe('personal/alice/alice/uploads')
    expect(result).toBe('personal/alice/uploads')
  })

  test('global subalbum unaffected', () => {
    expect(
      selectedAlbumToUploadFolder(
        'album-g',
        { dirPath: 'photos', root: 'global', owner: null },
        'alice'
      )
    ).toBe('global/photos')
  })

  test('global root maps to trailing-slash root', () => {
    expect(
      selectedAlbumToUploadFolder(
        'album-groot',
        { dirPath: '', root: 'global', owner: null },
        'alice'
      )
    ).toBe('global/')
  })
})
