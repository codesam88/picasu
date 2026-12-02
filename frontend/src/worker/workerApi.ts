// ================== Imports ==================
import { FetchDataMethod, MessageColor, RowWithOffset, SlicedData, TagInfo } from '@type/types'
import { createActionCreators } from 'typesafe-agent-events'

// ================== Payload Types ==================

// === To ImgWorker Payloads ===
export interface ProcessSmallImagePayload {
  index: number
  /** Content hash — segment of the content-addressed compressed URL (the
   * value GuardHash checks against the serving token's `hash` claim). */
  hash: string
  /** Asset identity — blob-cache key and token-store key. */
  assetId: string
  width: number
  height: number
  devicePixelRatio: number
  albumMode?: boolean
  albumId: null | string
  shareId: null | string
  password: null | string
  timestampToken: string
  hashToken: string
  updatedAt: number
}

export interface ProcessImagePayload {
  index: number
  /** Content hash — segment of the content-addressed compressed URL (the
   * value GuardHash checks against the serving token's `hash` claim). */
  hash: string
  /** Asset identity — blob-cache key and token-store key. */
  assetId: string
  devicePixelRatio: number
  albumId: null | string
  shareId: null | string
  password: null | string
  timestampToken: string
  hashToken: string
  updatedAt: number
}

export interface ProcessAbortPayload {
  index: number
}

// === From ImgWorker Payloads ===
export interface SmallImageProcessedPayload {
  /** Asset identity — the main thread keys thumbnails by it, not by index. */
  assetId: string
  /** Source derivative tier the tile was encoded from. */
  tier: 'thumb' | 'preview'
  /** Output-box key; the main thread only reuses a URL produced for this key. */
  cacheKey: string
  albumMode: boolean
  url: string
}

export interface ImageProcessedPayload {
  index: number
  url: string
}

// === Common Payloads ===
export interface NotificationPayload {
  text: string
  color: MessageColor
}

export interface RefreshTimestampTokenPayload {
  timestampToken: string
}

export interface RefreshHashTokenPayload {
  assetId: string
  hashToken: string
}

// === To DataWorker Payloads ===
export interface FetchDataPayload {
  fetchMethod: FetchDataMethod
  batch: number
  timestamp: number
  timestampToken: string
}

export interface FetchRowPayload {
  index: number
  timestamp: number
  windowWidth: number
  isLastRow: boolean
  timestampToken: string
  subRowHeightScale: number
}

// === From DataWorker Payloads ===
export interface ReturnDataPayload {
  batch: number
  slicedDataArray: SlicedData[]
}

export interface FetchRowReturnPayload {
  rowWithOffset: RowWithOffset
  timestamp: number
  subRowHeightScale: number
}

export interface EditTagsReturnPayload {
  returnedTagsArray: TagInfo[] | undefined
}

// ================== Worker Action Creators ==================

export const toImgWorker = createActionCreators({
  processSmallImage: (payload: ProcessSmallImagePayload) => payload,
  processImage: (payload: ProcessImagePayload) => payload,
  processAbort: (payload: ProcessAbortPayload) => payload
})

export const fromImgWorker = createActionCreators({
  smallImageProcessed: (payload: SmallImageProcessedPayload) => payload,
  imageProcessed: (payload: ImageProcessedPayload) => payload,
  tokenExpired: (payload: { assetId: string }) => payload,
  notification: (payload: NotificationPayload) => payload
})

export const toDataWorker = createActionCreators({
  fetchData: (payload: FetchDataPayload) => payload,
  fetchRow: (payload: FetchRowPayload) => payload
})

export const fromDataWorker = createActionCreators({
  returnData: (payload: ReturnDataPayload) => payload,
  fetchRowReturn: (payload: FetchRowReturnPayload) => payload,
  editTagsReturn: (payload: EditTagsReturnPayload) => payload,
  notification: (payload: NotificationPayload) => payload,
  tokenExpired: () => ({}),
  refreshTimestampToken: (payload: RefreshTimestampTokenPayload) => payload,
  refreshHashToken: (payload: RefreshHashTokenPayload) => payload
})

// ================== Main Thread -> Worker ==================

export interface PostToImgWorker {
  processSmallImage: (payload: ProcessSmallImagePayload) => void
  processImage: (payload: ProcessImagePayload) => void
  processAbort: (payload: ProcessAbortPayload) => void
}

export interface PostToDataWorker {
  fetchData: (payload: FetchDataPayload) => void
  fetchRow: (payload: FetchRowPayload) => void
}

// ================== Worker -> Main Thread ==================

export interface PostFromImgWorker {
  smallImageProcessed: (payload: SmallImageProcessedPayload) => void
  imageProcessed: (payload: ImageProcessedPayload) => void
  tokenExpired: (payload: { assetId: string }) => void
  notification: (payload: NotificationPayload) => void
}

export interface PostFromDataWorker {
  returnData: (payload: ReturnDataPayload) => void
  fetchRowReturn: (payload: FetchRowReturnPayload) => void
  editTagsReturn: (payload: EditTagsReturnPayload) => void
  notification: (payload: NotificationPayload) => void
  tokenExpired: () => void
  refreshTimestampToken: (payload: RefreshTimestampTokenPayload) => void
  refreshHashToken: (payload: RefreshHashTokenPayload) => void
}
