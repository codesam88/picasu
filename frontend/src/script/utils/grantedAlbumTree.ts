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

export interface GrantedAlbumRow {
  node: GrantedAlbumNode
  depth: number
}

/**
 * Rows visible at the current expansion state, in tree order: a folder row for
 * every node with children, a leaf row for every granted album, then its
 * children when the folder path is expanded. Indentation is `depth`.
 */
export function visibleGrantedRows(
  tree: GrantedAlbumTree,
  expanded: ReadonlySet<string>
): GrantedAlbumRow[] {
  const rows: GrantedAlbumRow[] = []
  const walk = (nodes: GrantedAlbumNode[], depth: number): void => {
    for (const node of nodes) {
      if (node.children.length > 0) rows.push({ node, depth })
      if (node.album !== null) rows.push({ node, depth })
      if (node.children.length > 0 && expanded.has(node.path)) {
        walk(node.children, depth + 1)
      }
    }
  }
  walk(tree.children, 0)
  return rows
}

/** Ancestor paths of `path`, longest first, excluding `path` itself. */
export function ancestorPaths(path: string): string[] {
  const segments = path.split('/').filter((segment) => segment !== '')
  const out: string[] = []
  for (let length = segments.length - 1; length > 0; length--) {
    out.push(segments.slice(0, length).join('/'))
  }
  return out
}
