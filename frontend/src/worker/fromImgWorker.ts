import { useImgStore } from '@/store/imgStore'
import { createHandler } from 'typesafe-agent-events'
import { fromImgWorker } from '@/worker/workerApi'
import { IsolationId, MessageColor } from '@type/types'
import { useMessageStore } from '@/store/messageStore'
import { useTokenStore } from '@/store/tokenStore'
const workerHandlerMap = new Map<Worker, (e: MessageEvent) => void>()

export function handleImgWorker(imgWorker: Worker, isolationId: IsolationId) {
  const imgStore = useImgStore(isolationId)
  const messageStore = useMessageStore('mainId')

  const handler = createHandler<typeof fromImgWorker>({
    smallImageProcessed({ assetId, tier, cacheKey, albumMode, url }) {
      imgStore.setImgUrl(assetId, tier, albumMode, cacheKey, url)
    },
    imageProcessed({ index, url }) {
      imgStore.setImgOriginal(index, url)
    },
    tokenExpired: ({ assetId }) => {
      console.info('image worker token expired, renewing asset token')
      void useTokenStore(isolationId).forceRenewAssetToken(assetId)
    },
    notification: function (payload: { text: string; color: MessageColor }): void {
      messageStore.push(payload.text, payload.color)
    }
  })

  const messageHandler = (e: MessageEvent) => {
    handler(e.data as ReturnType<(typeof fromImgWorker)[keyof typeof fromImgWorker]>)
  }

  imgWorker.addEventListener('message', messageHandler)

  workerHandlerMap.set(imgWorker, messageHandler)
}

export function removeHandleImgWorkerReturn(dataWorker: Worker) {
  const messageHandler = workerHandlerMap.get(dataWorker)
  if (messageHandler) {
    dataWorker.removeEventListener('message', messageHandler)
    workerHandlerMap.delete(dataWorker)
  }
}
