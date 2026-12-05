import type { AlbumInfo } from '@type/types'

export interface SharedAlbumEntry {
  album: AlbumInfo
  /**
   * Path below the sharer's root, e.g. `archive/holiday` for the relative
   * `dirPath` `joe/archive/holiday`. Shown as the row's location context.
   */
  subPath: string
  /** Containing folders below the sharer's root (`archive` above); null for a direct child. */
  parent: string | null
}

export interface SharedAlbumGroup {
  sharer: string
  albums: SharedAlbumEntry[]
}

/**
 * Granted albums that live below a sharer's root, grouped by sharer for the
 * My Albums "Shared with me" section. Root grants are excluded: the sharer's
 * root album already shows in the main grid. Rows without an owner-prefixed
 * relative `dirPath` are skipped — no host paths are ever derived here.
 * Groups sort by sharer id; albums sort by sub-path so nested albums read
 * in tree order.
 */
export const groupSharedSubAlbums = (albums: Iterable<AlbumInfo>): SharedAlbumGroup[] => {
  const bySharer = new Map<string, SharedAlbumEntry[]>()
  for (const album of albums) {
    const sharer = album.grantedBy
    if (sharer === undefined || sharer === null || sharer === '') continue
    const rel = album.dirPath ?? ''
    const prefix = `${sharer}/`
    // Root grants (`rel === sharer`) and non-prefixed rows have no place in
    // the shared section: the former already render as grantor roots.
    if (rel === sharer || !rel.startsWith(prefix)) continue
    const subPath = rel.slice(prefix.length)
    if (subPath === '') continue
    const slash = subPath.lastIndexOf('/')
    const entry = { album, subPath, parent: slash < 0 ? null : subPath.slice(0, slash) }
    const list = bySharer.get(sharer)
    if (list !== undefined) {
      list.push(entry)
    } else {
      bySharer.set(sharer, [entry])
    }
  }
  return [...bySharer.entries()]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([sharer, list]) => ({
      sharer,
      albums: [...list].sort((x, y) => x.subPath.localeCompare(y.subPath))
    }))
}
