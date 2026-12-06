import type { AlbumInfo } from '@type/types'

/**
 * Reserved id prefix the backend uses for one virtual grantor-root row per
 * sharer in `get-albums`. Real album ids are lowercase alphanumeric hashes,
 * so the `:` separator cannot collide; the virtual id resolves in no album
 * lookup and grants no access.
 */
export const VIRTUAL_GRANTOR_PREFIX = 'virtual:grantor:'

/** Whether a row is the server-emitted virtual root for a grantor. */
export const isVirtualGrantorRoot = (album: AlbumInfo): boolean =>
  album.albumId.startsWith(VIRTUAL_GRANTOR_PREFIX)

/**
 * Path of a granted album below its sharer's root, e.g. `archive/holiday`
 * for the relative `dirPath` `joe/archive/holiday`. `null` when the row is not
 * a grant or carries no owner-prefixed relative path. A grantor's own root
 * (`dirPath` equals the sharer id) yields an empty string.
 */
export const grantedSubPath = (album: AlbumInfo): string | null => {
  const sharer = album.grantedBy
  if (sharer === undefined || sharer === null || sharer === '') return null
  const rel = album.dirPath ?? ''
  if (rel === '') return null
  if (rel === sharer) return ''
  const prefix = `${sharer}/`
  if (!rel.startsWith(prefix)) return null
  return rel.slice(prefix.length)
}

export interface GrantorEntry {
  album: AlbumInfo
  /** Path below the sharer's root; the sharer id itself is not repeated. */
  subPath: string
}

/**
 * Granted albums that live below a sharer's root. Root grants and virtual root
 * rows are excluded: the sharer's root already serves as the entry. Entries
 * sort by sub-path so nested albums read in tree order.
 */
export const grantorEntries = (albums: Iterable<AlbumInfo>, sharer: string): GrantorEntry[] => {
  const entries: GrantorEntry[] = []
  for (const album of albums) {
    if (album.grantedBy !== sharer || isVirtualGrantorRoot(album)) continue
    const subPath = grantedSubPath(album)
    if (subPath === null || subPath === '') continue
    entries.push({ album, subPath })
  }
  return entries.sort((a, b) => a.subPath.localeCompare(b.subPath))
}

/**
 * The granted album closest to the sharer root: fewest path segments, then
 * tree order. Its cover stands in for the grantor entry tile.
 */
export const topmostGrantorEntry = (entries: GrantorEntry[]): GrantorEntry | undefined => {
  let best: GrantorEntry | undefined
  let bestDepth = Number.POSITIVE_INFINITY
  for (const entry of entries) {
    const depth = entry.subPath.split('/').filter((segment) => segment !== '').length
    if (depth < bestDepth) {
      best = entry
      bestDepth = depth
    }
  }
  return best
}
