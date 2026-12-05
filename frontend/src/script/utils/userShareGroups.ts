import type { AlbumInfo } from '@type/types'

export interface SharerGroup {
  sharer: string
  albums: AlbumInfo[]
}

/// Group user-shared albums by their `grantedBy` marker for the picker's
/// shared-with-me section and My Albums granted roots. Rows without a marker
/// are the caller's own and never grouped. Groups sort by sharer id; albums
/// sort by display name. Empty input yields no groups.
export const groupSharedBySharer = (albums: Iterable<AlbumInfo>): SharerGroup[] => {
  const bySharer = new Map<string, AlbumInfo[]>()
  for (const album of albums) {
    const sharer = album.grantedBy ?? null
    if (sharer === null || sharer === '') continue
    const list = bySharer.get(sharer)
    if (list !== undefined) {
      list.push(album)
    } else {
      bySharer.set(sharer, [album])
    }
  }
  return [...bySharer.entries()]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([sharer, list]) => ({
      sharer,
      albums: [...list].sort((x, y) => x.displayName.localeCompare(y.displayName))
    }))
}
