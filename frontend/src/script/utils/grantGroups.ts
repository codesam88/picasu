import type { AlbumInfo } from '@type/types'

export interface GrantorGroup {
  grantor: string
  albums: AlbumInfo[]
}

/// Group grant-held albums by their `grantedBy` marker for the picker's
/// shared-with-me section and the Settings incoming list. Rows without a
/// marker are the caller's own and never grouped. Groups sort by grantor id;
/// albums sort by display name. Empty input yields no groups.
export const groupGrantedByGrantor = (albums: Iterable<AlbumInfo>): GrantorGroup[] => {
  const byGrantor = new Map<string, AlbumInfo[]>()
  for (const album of albums) {
    const grantor = album.grantedBy ?? null
    if (grantor === null || grantor === '') continue
    const list = byGrantor.get(grantor)
    if (list !== undefined) {
      list.push(album)
    } else {
      byGrantor.set(grantor, [album])
    }
  }
  return [...byGrantor.entries()]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([grantor, list]) => ({
      grantor,
      albums: [...list].sort((x, y) => x.displayName.localeCompare(y.displayName))
    }))
}
