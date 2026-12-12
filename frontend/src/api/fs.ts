import axios from 'axios'

export type AlbumIndexState = 'idle' | 'running' | 'completed' | 'canceled' | 'failed'

export interface AlbumIndexStatus {
  state: AlbumIndexState
  root: string | null
  scanned: number
  matched: number
  processed: number
  failed: number
  startedAt: number | null
  finishedAt: number | null
  cancelRequested: boolean
}

export const startAlbumIndex = async (album?: string): Promise<void> => {
  await axios.post('/post/index/album', { album: album ?? '/' })
}

export const getAlbumIndexStatus = async (): Promise<AlbumIndexStatus> => {
  const response = await axios.get<AlbumIndexStatus>('/get/index/status')
  return response.data
}

export const cancelAlbumIndex = async (): Promise<void> => {
  await axios.post('/post/index/cancel')
}
