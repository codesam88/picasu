import { useMessageStore } from '@/store/messageStore'
import { errorDisplay } from './errorDisplay'
import type { IsolationId } from '@/type/types'
import axios from 'axios'

/**
 * Utility function to handle try-catch with automatic error handling using messageStore

 * @param tryFn - The function to execute in the try block
 * @param isolationId - The isolation ID for the message store (defaults to 'mainId')
 * @returns Promise<T> - Returns the result of tryFn if successful, undefined if error occurs
 */
export async function tryWithMessageStore<T>(
  isolationId: IsolationId = 'mainId',
  tryFn: () => Promise<T>
): Promise<T | undefined> {
  const messageStore = useMessageStore(isolationId)

  try {
    return await tryFn()
  } catch (error: unknown) {
    // If it's an Axios error, let the global interceptor handle the display.
    if (axios.isAxiosError(error)) {
      return undefined
    }

    messageStore.error(errorDisplay(error))
    return undefined
  }
}
