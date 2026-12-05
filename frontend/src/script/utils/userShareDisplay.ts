import type { AlbumInfo } from '@type/types'
import type { UserShare, UserShareSubject } from '@/api/userShares'

/// Human label for a user-share subject. Album names come from the caller's
/// album store; an unknown id falls back to the raw id so old rows stay
/// legible after an album is gone.
export const describeUserShareSubject = (
  subject: UserShareSubject,
  albums: ReadonlyMap<string, AlbumInfo>
): string => {
  if (subject.type === 'root') return 'Entire personal library'
  return albums.get(subject.albumId)?.displayName ?? subject.albumId
}

/// Stable list key for a user share: the full sharer/recipient/subject key.
export const userShareKey = (share: UserShare): string =>
  `${share.sharer}/${share.recipient}/${
    share.subject.type === 'root' ? 'root' : share.subject.albumId
  }`
