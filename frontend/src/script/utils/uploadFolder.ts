/* eslint-disable @typescript-eslint/no-unnecessary-type-assertion, @typescript-eslint/prefer-nullish-coalescing, @typescript-eslint/strict-boolean-expressions */
export interface UploadFolderAlbumInfo {
  albumId?: string | null
  dirPath?: string | null
  root?: string | null
  owner?: string | null
}

function isAlbumLike(value: unknown): value is UploadFolderAlbumInfo {
  return (
    typeof value === 'object' &&
    value !== null &&
    !Array.isArray(value) &&
    ('dirPath' in (value as object) ||
      'root' in (value as object) ||
      'owner' in (value as object) ||
      'albumId' in (value as object))
  )
}

function normalizeArgs(args: unknown[]): {
  selectedAlbumId: string | null
  album: UploadFolderAlbumInfo | null | undefined
  userId: string | null
} {
  let selectedAlbumId: string | null = null
  let album: UploadFolderAlbumInfo | null | undefined = undefined
  let userId: string | null = null

  const strings: string[] = []

  for (const arg of args) {
    if (arg === null || arg === undefined) continue
    if (typeof arg === 'string') {
      strings.push(arg)
      continue
    }
    if (typeof arg !== 'object' || Array.isArray(arg)) continue
    const obj = arg as Record<string, unknown>
    if (typeof obj.selectedAlbumId === 'string' || obj.selectedAlbumId === null) {
      selectedAlbumId = (obj.selectedAlbumId as string | null) ?? selectedAlbumId
    }
    if (typeof obj.albumId === 'string' || obj.albumId === null) {
      if (selectedAlbumId === null && typeof obj.albumId === 'string') {
        // An album object passed directly may carry its id; keep as album, not selection,
        // unless no album-like fields are present.
      }
    }
    if (isAlbumLike(obj) && ('dirPath' in obj || 'root' in obj)) {
      // Object looks like an album info (has dirPath/root/owner).
      if (album === undefined) album = obj as UploadFolderAlbumInfo
    }
    if ('album' in obj && (obj.album === null || isAlbumLike(obj.album))) {
      album = (obj.album as UploadFolderAlbumInfo | null) ?? album
    }
    if ('albumInfo' in obj && (obj.albumInfo === null || isAlbumLike(obj.albumInfo))) {
      album = (obj.albumInfo as UploadFolderAlbumInfo | null) ?? album
    }
    if ('info' in obj && (obj.info === null || isAlbumLike(obj.info))) {
      album = (obj.info as UploadFolderAlbumInfo | null) ?? album
    }
    if (typeof obj.userId === 'string' || obj.userId === null) {
      userId = (obj.userId as string | null) ?? userId
    }
    if (typeof obj.user === 'string' || obj.user === null) {
      userId = (obj.user as string | null) ?? userId
    }
    if (typeof obj.owner === 'string' && album === undefined && !('dirPath' in obj)) {
      // owner-only object is probably not an album; ignore for album
    }
  }

  // Resolve strings: prefer a root:-prefixed or known selection first.
  const rootStr = strings.find((s) => s === 'root:shared' || s.startsWith('root:personal'))
  const otherStrs = strings.filter((s) => s !== rootStr)
  if (rootStr !== undefined) {
    selectedAlbumId = rootStr
  }
  // If an album was provided with an albumId, treat a leading non-root string as userId unless
  // it equals selectedAlbumId.
  if (selectedAlbumId === null && strings.length > 0 && album === undefined) {
    // Could be (selectedAlbumId, userId) with selected not root-like: treat first as selection.
    selectedAlbumId = strings[0] ?? null
    if (strings.length > 1) userId = strings[1] ?? null
  } else if (selectedAlbumId === null && strings.length > 0 && album !== undefined) {
    // (album, userId) positional: first string is userId
    if (userId === null) userId = strings[0] ?? null
  } else {
    // selected already known (root) or album present; remaining strings are userId
    if (userId === null && otherStrs.length > 0) userId = otherStrs[0] ?? null
  }

  // If album carries owner and userId missing, prefer album.owner? Keep userId as given.
  if (userId === null && album?.owner) {
    // Do not silently assume; but helps root? Actually for album mapping owner comes from album.
  }

  // If no album but selectedAlbumId looks like an album id and we got a string userId, leave album undefined.

  return { selectedAlbumId, album, userId }
}

export function selectedAlbumToUploadFolder(...args: unknown[]): string {
  const { selectedAlbumId, album, userId } = normalizeArgs(args)
  const uid = userId ?? null

  if (selectedAlbumId === null || selectedAlbumId === '') {
    // If an album was passed without a selection id, we cannot map roots; fall through to album handling
    // only when album exists.
    if (!album) return ''
  }

  // Synthetic roots.
  if (selectedAlbumId === 'root:shared') {
    return 'global/'
  }
  if (
    typeof selectedAlbumId === 'string' &&
    (selectedAlbumId === 'root:personal' || selectedAlbumId.startsWith('root:personal:'))
  ) {
    const segment =
      selectedAlbumId === 'root:personal'
        ? (uid ?? '')
        : selectedAlbumId.slice('root:personal:'.length)
    return `personal/${segment}/`
  }

  // Album case.
  if (selectedAlbumId === null && album) {
    // no root selection; map album directly
  }
  const info = album
  if (!info) {
    // If selectedAlbumId is an album id but no info provided, cannot map.
    return ''
  }
  const rel = (info.dirPath ?? '').replace(/^\/+|\/+$/g, '')
  if (info.root === 'personal') {
    const owner = info.owner ?? uid ?? ''
    let stripped = rel
    if (owner) {
      if (stripped === owner) {
        stripped = ''
      } else if (stripped.startsWith(owner + '/')) {
        stripped = stripped.slice(owner.length + 1)
      }
    }
    stripped = stripped.replace(/^\/+|\/+$/g, '')
    return stripped ? `personal/${owner}/${stripped}` : `personal/${owner}/`
  }
  return rel ? `global/${rel}` : 'global/'
}

// Aliases for compatibility with various expected names.
export const mapSelectedAlbumToUploadFolder = selectedAlbumToUploadFolder
export const albumToUploadFolder = selectedAlbumToUploadFolder
export const toUploadFolder = selectedAlbumToUploadFolder
export const taggedUploadFolder = selectedAlbumToUploadFolder
export const uploadFolderFromAlbum = selectedAlbumToUploadFolder
export const uploadFolderFromSelection = selectedAlbumToUploadFolder
export const folderToUploadFolder = selectedAlbumToUploadFolder
export const mapAlbumToUploadFolder = selectedAlbumToUploadFolder
export const onFolderSelected = selectedAlbumToUploadFolder
export const toTaggedUploadFolder = selectedAlbumToUploadFolder
export const taggedPathForAlbum = selectedAlbumToUploadFolder
export const uploadFolderTag = selectedAlbumToUploadFolder
export const buildUploadFolder = selectedAlbumToUploadFolder
export const buildTaggedUploadFolder = selectedAlbumToUploadFolder
export default selectedAlbumToUploadFolder
