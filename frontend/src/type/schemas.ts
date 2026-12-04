// frontend/src/type/schemas.ts
import { z } from 'zod'
import { fixedBigRowHeight } from '@/type/constants'

export const FileEntrySchema = z.object({
  file: z.string(),
  modified: z.number(),
  scanTime: z.number(),
  isTrashed: z.boolean().default(false)
})

export const displayElementSchema = z.object({
  displayWidth: z.number(),
  displayHeight: z.number(),
  displayTopPixelAccumulated: z.number().optional().default(0)
})

export const rowSchema = z.object({
  start: z.number(),
  end: z.number(),
  rowHeight: z.number().optional().default(fixedBigRowHeight),
  displayElements: z.array(displayElementSchema),
  topPixelAccumulated: z.number().default(0),
  rowIndex: z.number(),
  offset: z.number().optional().default(0)
})

export const rowWithOffsetSchema = z.object({
  row: rowSchema,
  offset: z.number(),
  windowWidth: z.number()
})

const BaseObjectRaw = z.object({
  id: z.string(),
  pending: z.boolean(),
  thumbhash: z.array(z.number()).nullable().optional().default(null),
  description: z.string().nullable().optional(),
  tags: z.array(z.string()).default([]),
  exifVec: z.record(z.string(), z.string()).default({}),
  isTrashed: z.boolean().default(false),
  rating: z.number().int().min(0).max(5).nullable().optional().default(null),
  updateAt: z.number().default(0)
})

// 1. Image Schema
const ImageSchemaRaw = BaseObjectRaw.extend({
  type: z.literal('image'),
  width: z.number(),
  height: z.number(),
  ext: z.string(),
  size: z.number(),
  phash: z.array(z.number()).nullable().optional().default([]),
  album: z.string().nullable().optional().default(null),
  path: FileEntrySchema.nullable().default(null)
}).transform((data) => ({
  type: 'image' as const,
  id: data.id,
  width: data.width,
  height: data.height,
  ext: data.ext,
  size: data.size,
  tags: data.tags,
  exif: data.exifVec,
  phash: data.phash,
  thumbhash: data.thumbhash,
  pending: data.pending,
  album: data.album ?? null,
  path: data.path,
  description: data.description,
  isTrashed: data.path?.isTrashed ?? false,
  rating: data.rating,
  updateAt: data.updateAt
}))

// 2. Video Schema
const VideoSchemaRaw = BaseObjectRaw.extend({
  type: z.literal('video'),
  width: z.number(),
  height: z.number(),
  ext: z.string(),
  size: z.number(),
  duration: z.number().default(0),
  album: z.string().nullable().optional().default(null),
  path: FileEntrySchema.nullable().default(null)
}).transform((data) => ({
  type: 'video' as const,
  id: data.id,
  width: data.width,
  height: data.height,
  ext: data.ext,
  size: data.size,
  duration: data.duration,
  tags: data.tags,
  exif: data.exifVec,
  thumbhash: data.thumbhash,
  pending: data.pending,
  album: data.album ?? null,
  path: data.path,
  description: data.description,
  isTrashed: data.path?.isTrashed ?? false,
  rating: data.rating,
  updateAt: data.updateAt
}))

// 3. Album Schema
const AlbumSchemaRaw = BaseObjectRaw.extend({
  type: z.literal('album'),
  title: z.string().nullable(),
  startTime: z.number().nullable(),
  endTime: z.number().nullable(),
  lastModifiedTime: z.number(),
  cover: z.string().nullable(),
  coverHash: z.string().nullable().optional(),
  itemCount: z.number(),
  itemSize: z.number(),
  shareList: z.record(z.string(), z.any()).default({})
}).transform((data) => ({
  type: 'album' as const,
  id: data.id,
  title: data.title,
  startTime: data.startTime,
  endTime: data.endTime,
  lastModifiedTime: data.lastModifiedTime,
  cover: data.cover,
  coverHash: data.coverHash ?? null,
  thumbhash: data.thumbhash,
  tags: data.tags,
  itemCount: data.itemCount,
  itemSize: data.itemSize,
  pending: data.pending,
  description: data.description,
  isTrashed: data.isTrashed,
  rating: data.rating,
  updateAt: data.updateAt,
  shareList: data.shareList
}))

export const BackendDataParser = z.union([ImageSchemaRaw, VideoSchemaRaw, AlbumSchemaRaw])

export const prefetchSchema = z.object({
  timestamp: z.number(),
  dataLength: z.number(),
  locateTo: z.number().nullable()
})

// Share entries as album reads serve them: policy plus password presence.
// The stored secret never crosses an album read; the capability shape below
// (prefetch resolved share, create/edit request bodies) still carries it.
export const ShareInfoSchema = z.object({
  keyFingerprint: z.string().max(64),
  description: z.string(),
  hasPassword: z.boolean(),
  showMetadata: z.boolean(),
  showDownload: z.boolean(),
  showUpload: z.boolean(),
  exp: z.number()
})

export const ShareSchema = z.object({
  url: z.string().max(64),
  description: z.string(),
  password: z.string().nullable(),
  showMetadata: z.boolean(),
  showDownload: z.boolean(),
  showUpload: z.boolean(),
  exp: z.number()
})

export const ResolvedShareSchema = z.object({
  share: ShareSchema,
  albumId: z.string().max(64),
  albumTitle: z.string().nullable()
})

export const prefetchReturnSchema = z
  .object({
    prefetch: prefetchSchema,
    token: z.string(),
    resolvedShareOpt: ResolvedShareSchema.nullable()
  })
  .transform((data) => ({
    prefetch: data.prefetch,
    token: data.token,
    resolvedShare: data.resolvedShareOpt
  }))

export const scrollbarDataSchema = z.object({
  index: z.number(),
  year: z.number(),
  month: z.number()
})

export const tagInfoSchema = z.object({
  tag: z.string(),
  number: z.number()
})

export const albumInfoSchema = z
  .object({
    albumId: z.string(),
    albumName: z.string().nullable(),
    shareList: z.record(z.string(), ShareInfoSchema),
    dirPath: z.string().nullable().optional(),
    root: z.string().nullable().optional(),
    owner: z.string().nullable().optional(),
    parentAlbumId: z.string().nullable().optional(),
    grantedBy: z.string().nullable().optional()
  })
  .transform((albumData) => ({
    albumId: albumData.albumId,
    albumName: albumData.albumName,
    shareList: new Map(Object.entries(albumData.shareList)),
    displayName: albumData.albumName ?? 'Untitled',
    dirPath: albumData.dirPath ?? null,
    root: albumData.root ?? null,
    owner: albumData.owner ?? null,
    parentAlbumId: albumData.parentAlbumId ?? null,
    // Optional in the parsed shape so existing AlbumInfo fixtures stay valid;
    // only grant-bearing rows carry the marker from the backend.
    ...(albumData.grantedBy !== undefined ? { grantedBy: albumData.grantedBy } : {})
  }))

export const databaseTimestampSchema = z.object({
  abstractData: BackendDataParser,
  timestamp: z.number(),
  token: z.string(),
  assetId: z.string(),
  coverHash: z.string().nullable().optional()
})

export const SubRowSchema = z.object({
  displayElements: z.array(displayElementSchema)
})

export const PublicConfigSchema = z.object({
  limits: z.record(z.string(), z.string()), // HashMap<String, String>
  uploadFolder: z.string(),
  maxUploadSize: z.number(),
  readOnlyMode: z.boolean(),
  fsNotifyWatcher: z.boolean()
})

export const TokenResponseSchema = z.object({
  token: z.string()
})

export const serverErrorSchema = z.object({
  kind: z.string().optional(),
  message: z.string().optional(),
  context: z.array(z.string()).optional(),
  error: z.string().optional(),
  chain: z.array(z.string()).optional()
})
