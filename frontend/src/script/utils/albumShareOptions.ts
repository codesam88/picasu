import type { AlbumInfo } from '@type/types'
import type { UserShareSubject } from '@/api/userShares'

export interface AlbumUserShareOption {
  enabled: boolean
  /// Visible explanation when the option is disabled; null when enabled.
  reason: string | null
  /// The subject a user share minted from this album dialog would carry.
  subject: UserShareSubject
}

/// User sharing is available only for albums inside the caller's own
/// personal tree. Global albums have no owner and belong to Public Share
/// links; granted rows belong to another user and can never be re-shared.
export const albumUserShareOption = (
  album: AlbumInfo | null,
  callerId: string | null
): AlbumUserShareOption => {
  if (album === null) {
    return {
      enabled: false,
      reason: 'Select a single album to share.',
      subject: { type: 'album', albumId: '' }
    }
  }
  const subject: UserShareSubject = { type: 'album', albumId: album.albumId }
  if (album.owner === null) {
    return {
      enabled: false,
      reason: 'Global albums are shared with Public Share links.',
      subject
    }
  }
  if (album.grantedBy != null) {
    return {
      enabled: false,
      reason: 'This album is shared with you; only your own albums can be user-shared.',
      subject
    }
  }
  if (callerId === null || album.owner !== callerId || album.root !== 'personal') {
    return {
      enabled: false,
      reason: 'Only albums in your own personal library can be user-shared.',
      subject
    }
  }
  return { enabled: true, reason: null, subject }
}
