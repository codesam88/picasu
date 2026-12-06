import type { AlbumInfo } from '@type/types'
import { grantorEntries } from './userShareGroups'

export interface GrantedAlbumNode {
  /** Path segment shown for this level. */
  name: string
  /** Full path below the sharer, e.g. `archive/holiday`. */
  path: string
  /** Granted album at this path; `null` for an ungranted intermediate. */
  album: AlbumInfo | null
  children: GrantedAlbumNode[]
}

export interface GrantedAlbumTree {
  sharer: string
  children: GrantedAlbumNode[]
}

interface MutableNode {
  name: string
  path: string
  album: AlbumInfo | null
  children: Map<string, MutableNode>
}

function toNodes(nodes: Map<string, MutableNode>): GrantedAlbumNode[] {
  return [...nodes.values()]
    .sort((a, b) => a.name.localeCompare(b.name))
    .map((node) => ({
      name: node.name,
      path: node.path,
      album: node.album,
      children: toNodes(node.children)
    }))
}

/**
 * Build the grantor-relative hierarchy from the already-authorized granted
 * rows. Intermediate path segments that carry no granted album stay folder
 * nodes with `album: null`; they never become link targets. Only rows emitted
 * by `get-albums` for this sharer take part, so no ungranted album can appear.
 */
export function buildGrantedAlbumTree(
  albums: Iterable<AlbumInfo>,
  sharer: string
): GrantedAlbumTree {
  const roots = new Map<string, MutableNode>()
  for (const entry of grantorEntries(albums, sharer)) {
    const segments = entry.subPath.split('/').filter((segment) => segment !== '')
    if (segments.length === 0) continue

    let level = roots
    let prefix = ''
    for (const segment of segments) {
      prefix = prefix === '' ? segment : `${prefix}/${segment}`
      let node = level.get(segment)
      if (node === undefined) {
        node = { name: segment, path: prefix, album: null, children: new Map() }
        level.set(segment, node)
      }
      if (prefix === entry.subPath) node.album = entry.album
      level = node.children
    }
  }
  return { sharer, children: toNodes(roots) }
}

/**
 * Nodes rendered at the drill-in level named by `path` (empty for the
 * grantor root). Each node is either a granted album, a folder with deeper
 * grants, or both. An unknown or leaf path yields no nodes.
 */
export function grantedLevelNodes(tree: GrantedAlbumTree, path: string): GrantedAlbumNode[] {
  let nodes = tree.children
  for (const segment of path.split('/').filter((part) => part !== '')) {
    const next = nodes.find((node) => node.name === segment)
    if (next === undefined) return []
    nodes = next.children
  }
  return nodes
}
