import { describe, expect, test } from 'vitest'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'

/// Share creation lives in the album context menu, not the toolbar: the
/// batch menu owns a "Share album" entry beside "Album Info" with the same
/// single-selected-album gating. Opening it offers User Share (disabled with
/// a reason outside the caller's own personal tree) or the existing Public
/// Share dialog. .vue glue has no mount harness under node vitest, so the
/// placement contract is pinned structurally (same convention as
/// userManagement.test.ts).
const batchMenu = readFileSync(
  resolve(import.meta.dirname, '../../components/Menu/BatchMenu.vue'),
  'utf-8'
)
const galleryBar = readFileSync(
  resolve(import.meta.dirname, '../../components/NavBar/GalleryBars/GalleryBar.vue'),
  'utf-8'
)
const shareItem = readFileSync(
  resolve(import.meta.dirname, '../../components/Menu/MenuItem/ItemShareAlbum.vue'),
  'utf-8'
)
const shareDialog = readFileSync(
  resolve(import.meta.dirname, '../../components/Modal/ShareAlbumDialog.vue'),
  'utf-8'
)
const userShareDialog = readFileSync(
  resolve(import.meta.dirname, '../../components/Modal/CreateUserShareDialog.vue'),
  'utf-8'
)

describe('Share album placement', () => {
  test('batch menu offers Share album beside Album Info', () => {
    expect(batchMenu).toMatch(/ItemShareAlbum/)
    expect(batchMenu).toMatch(/ShareAlbumDialog/)
    expect(batchMenu).toMatch(/CreateShareModal/)
    expect(batchMenu).toMatch(/modalStore\.shareAlbumId/)
  })

  test('the share entry is available to authenticated users and opens the option dialog', () => {
    expect(shareItem).toMatch(/Share album/)
    expect(shareItem).toMatch(/mdi-share-variant/)
    expect(shareItem).toMatch(/useCurrentUser|canShare|me\.value/)
    expect(shareItem).toMatch(/shareAlbumId/)
    expect(shareItem).toMatch(/showShareAlbumOptions = true/)
    expect(shareItem).toMatch(/singleSelectedAlbumId|isSingleAlbumSelected/)
  })

  test('GalleryBar keeps no share button and mounts no share dialog', () => {
    expect(galleryBar).not.toMatch(/mdi-share-variant/)
    expect(galleryBar).not.toMatch(/showShareModal/)
    expect(galleryBar).not.toMatch(/CreateShareModal/)
  })
})

describe('ShareAlbumDialog options', () => {
  test('offers User Share and Public Share', () => {
    expect(shareDialog).toMatch(/User Share/)
    expect(shareDialog).toMatch(/Public Share/)
  })

  test('disables User Share with a visible reason and pre-selects the album', () => {
    expect(shareDialog).toMatch(/albumUserShareOption/)
    expect(shareDialog).toMatch(/option\.enabled/)
    expect(shareDialog).toMatch(/option\.reason/)
    expect(shareDialog).toMatch(/data-testid="user-share-disabled-reason"/)
  })

  test('Public Share hands off to the existing create-link dialog', () => {
    expect(shareDialog).toMatch(/showShareModal = true/)
  })

  test('User Share hands off to the pre-selected user-share dialog', () => {
    expect(shareDialog).toMatch(/showUserShareModal = true/)
    expect(shareDialog).not.toMatch(/listIncomingUserShares/)
  })
})

describe('CreateUserShareDialog', () => {
  test('pre-selects the album subject and uses the recipient autocomplete', () => {
    expect(userShareDialog).toMatch(/type: 'album'/)
    expect(userShareDialog).toMatch(/albumId/)
    expect(userShareDialog).toMatch(/listUserIds/)
    expect(userShareDialog).toMatch(/createUserShare/)
    expect(userShareDialog).not.toMatch(/newGrantee/)
  })
})
