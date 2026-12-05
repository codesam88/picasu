import { watchDebounced } from '@vueuse/core'
import { Ref } from 'vue'
import { IsolationId, PrefetchReturn } from '@type/types'
import { prefetch } from '@/api/fetchPrefetch'
import { getIncludePersonal } from '@/script/utils/personalTimelineToggle'
import { useConfigStore } from '@/store/configStore'
import { usePrefetchStore } from '@/store/prefetchStore'
import { useInitializedStore } from '@/store/initializedStore'
import { useTagStore } from '@/store/tagStore'
import { useAlbumStore } from '@/store/albumStore'
import { fetchScrollbar } from '@/api/fetchScrollbar'
import { useShareStore } from '@/store/shareStore'
import { useTokenStore } from '@/store/tokenStore'
import { useFilterStore } from '@/store/filterStore'
import { useQueueStore } from '@/store/queueStore'
import { useRowStore } from '@/store/rowStore'
import { useOffsetStore } from '@/store/offsetStore'
import { RouteLocationNormalizedLoadedGeneric } from 'vue-router'
import { drillInSharer } from '@/script/utils/drillInSharer'

export function usePrefetch(
  filterJsonString: string | null,
  windowWidth: Ref<number>,
  route: RouteLocationNormalizedLoadedGeneric,
  isolationId: IsolationId,
  includePersonalOverride?: boolean
) {
  const stopWatcher = watchDebounced(
    windowWidth,
    async () => {
      if (windowWidth.value > 0) {
        // Note: Check if 'priorityId' vs 'priority_id' matches your route definition in App.vue
        const priorityId =
          typeof route.query.priority_id === 'string' ? route.query.priority_id : ''
        const reverse = typeof route.query.reverse === 'string' ? route.query.reverse : ''
        let locate: string | null = null

        // add locate to query string if user enter view page directly
        if (isolationId === 'mainId' && typeof route.params.assetId === 'string') {
          locate = route.params.assetId
        } else if (typeof route.query.locate === 'string') {
          locate = route.query.locate
        }

        // Parallel Execution: Run Config chain and Prefetch chain simultaneously
        await Promise.all([
          processConfigChain(isolationId),
          processPrefetchChain(
            filterJsonString,
            priorityId,
            reverse,
            locate,
            isolationId,
            route,
            includePersonalOverride
          )
        ])

        stopWatcher() // Stop the watcher after everything is done
      }
    },
    { immediate: true, debounce: 75, maxWait: 1000 }
  )
}

/**
 * Chain 1: Handles Configuration fetching.
 * Independent of prefetch data.
 */
async function processConfigChain(isolationId: IsolationId) {
  const configStore = useConfigStore(isolationId)
  await configStore.fetchConfig()
}

/**
 * Chain 2: Handles Data Prefetching and dependent sequential operations.
 * Flow: Prefetch API -> Sync Store (Token) -> Scrollbar API (needs token) -> Final Trigger
 */
export async function processPrefetchChain(
  filterJsonString: string | null,
  priorityId: string,
  reverse: string,
  locate: string | null,
  isolationId: IsolationId,
  route: RouteLocationNormalizedLoadedGeneric,
  includePersonalOverride?: boolean
) {
  // 1. Fetch main data (Critical step)
  const includePersonal = includePersonalOverride ?? getIncludePersonal()
  const sharer = drillInSharer(route)
  const prefetchReturn = await prefetch(
    filterJsonString,
    priorityId,
    reverse,
    locate,
    includePersonal,
    sharer
  )

  // 2. Sync Store immediately after prefetch returns
  // This updates the Token which fetchScrollbar relies on.
  syncStoreFromPrefetch(prefetchReturn, isolationId)

  // 3. Fetch dependent resources (Scrollbar, Tags, Albums)
  // fetchScrollbar MUST run after syncStoreFromPrefetch because it needs the new Token.
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const dependentPromises: Promise<any>[] = []

  dependentPromises.push(fetchScrollbar(isolationId))

  if (route.meta.baseName !== 'share') {
    const tagStore = useTagStore('mainId')
    if (!tagStore.fetched) {
      dependentPromises.push(tagStore.fetchTags())
    }

    const albumStore = useAlbumStore('mainId')
    if (!albumStore.fetched) {
      dependentPromises.push(albumStore.fetchAlbums())
    }
  }

  // Wait for all dependent fetches in this chain to complete
  await Promise.all(dependentPromises)

  // 4. Trigger the final row fetch to display the grid
  const prefetchStore = usePrefetchStore(isolationId)
  prefetchStore.updateFetchRowTrigger = !prefetchStore.updateFetchRowTrigger
}

/**
 * Helper to update stores with data from prefetch response.
 */
function syncStoreFromPrefetch(prefetchReturn: PrefetchReturn, isolationId: IsolationId) {
  const prefetchStore = usePrefetchStore(isolationId)
  const initializedStore = useInitializedStore(isolationId)
  const tokenStore = useTokenStore(isolationId)
  const shareStore = useShareStore('mainId')

  const { prefetch, token, resolvedShare } = prefetchReturn

  shareStore.resolvedShare = resolvedShare
  prefetchStore.timestamp = prefetch.timestamp

  prefetchStore.updateVisibleRowTrigger = !prefetchStore.updateVisibleRowTrigger
  prefetchStore.calculateLength(prefetch.dataLength)
  prefetchStore.locateTo = prefetch.locateTo
  tokenStore.timestampToken = token

  initializedStore.initialized = true
}

/**
 * Clear gallery caches and re-fetch data after a mutation that changed the
 * server-side index state (e.g. assign album, batch edit tags). Called
 * directly from dialog actions after the backend confirms the operation.
 */
export async function refreshGalleryAfterMutation(
  isolationId: IsolationId,
  route: RouteLocationNormalizedLoadedGeneric
) {
  const prefetchStore = usePrefetchStore(isolationId)
  const filterStore = useFilterStore(isolationId)
  const albumStore = useAlbumStore('mainId')

  if (prefetchStore.filterBasicString === null) return

  const filterJsonString = filterStore.generateFilterJsonString(prefetchStore.filterBasicString)

  // Always refresh the album store after a mutation so the album tree
  // in Modal dialogs (e.g. AssignAlbumModal) shows the updated hierarchy.
  await albumStore.fetchAlbums()

  const forceIncludePersonal =
    route.meta.baseName === 'albums' || route.meta.baseName === 'my-albums' ? true : undefined
  await processPrefetchChain(
    filterJsonString,
    typeof route.query.priority_id === 'string' ? route.query.priority_id : '',
    typeof route.query.reverse === 'string' ? route.query.reverse : '',
    null,
    isolationId,
    route,
    forceIncludePersonal
  )

  // Chain succeeded — clear stale per-row caches so fetchRowInWorker
  // actually re-fetches rows instead of skipping old queue entries.
  useQueueStore(isolationId).clearAll()
  useRowStore(isolationId).clearAll()
  useOffsetStore(isolationId).clearAll()
  // Thumbnail URLs in imgStore survive: they are keyed by asset identity and
  // output box, so tiles whose asset is unchanged keep their URL and only
  // changed/new assets miss and get re-queued.
}
