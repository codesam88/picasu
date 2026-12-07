<template>
  <div class="w-100 h-100 d-flex flex-column">
    <div class="w-100 flex-grow-0 flex-shrink-0">
      <slot name="home-toolbar"></slot>
    </div>

    <div class="w-100 flex-grow-1 min-h-0 d-flex">
      <div
        id="image-container"
        ref="imageContainerRef"
        class="d-flex flex-wrap position-relative flex-grow-1 min-h-0 h-100 pa-1 pb-2 bg-surface-light"
        :class="
          bodyMode === 'custom'
            ? 'overflow-y-auto'
            : stopScroll
              ? 'overflow-y-hidden'
              : 'overflow-y-scroll'
        "
        @scroll="onContainerScroll"
      >
        <template v-if="bodyMode === 'grid'">
          <div
            v-if="$slots['grid-header']"
            ref="gridHeaderRef"
            class="grid-header w-100"
            :style="{
              transform: `translateY(${-scrollTopStore.scrollTop + bufferHeight / 3}px)`
            }"
          >
            <slot name="grid-header"></slot>
          </div>
          <Buffer
            v-if="initializedStore.initialized && prefetchStore.dataLength > 0"
            :buffer-height="bufferHeight"
            :isolation-id="props.isolationId"
            :header-height="gridHeaderHeight"
          />
          <GalleryLoadingPlaceholder v-if="gridLoading" :top-pixel="scrollTopStore.scrollTop" />
          <GalleryEmptyCard
            v-if="initializedStore.initialized && prefetchStore.dataLength === 0"
            :isolation-id="props.isolationId"
            :style="{ marginTop: `${gridHeaderHeight}px` }"
          />
        </template>
        <slot v-else name="body"></slot>
      </div>

      <div
        v-if="bodyMode === 'grid'"
        class="flex-grow-0 flex-shrink-0 bg-surface-light"
        style="overflow: visible"
      >
        <ScrollBar :isolation-id="props.isolationId" />
      </div>
    </div>

    <!-- ViewPage.vue is a fixed-position modal over the grid above, so the
         grid stays mounted (and visible/dimmed behind it) instead of being
         replaced. -->
    <Transition v-if="route.meta.level >= 2" name="fade">
      <router-view></router-view>
    </Transition>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, computed, provide, onBeforeUnmount, watch } from 'vue'
import { onUserShareRevoked } from '@/axiosInterceptor'
import { useDataStore } from '@/store/dataStore'
import { usePrefetchStore } from '@/store/prefetchStore'
import { useCollectionStore } from '@/store/collectionStore'
import { useFilterStore } from '@/store/filterStore'
import { useInitializedStore } from '@/store/initializedStore'
import { useWorkerStore } from '@/store/workerStore'
import { useQueueStore } from '@/store/queueStore'
import { LocationQueryValue, useRoute } from 'vue-router'
import { useElementSize } from '@vueuse/core'
import { processPrefetchChain, usePrefetch } from '@/script/hook/usePrefetch'
import { handleScroll } from '@/script/hook/useHandleScroll'
import { useInitializeScrollPosition } from '@/script/hook/useInitializeScrollPosition'
import { useImgStore } from '@/store/imgStore'
import Buffer from '@/components/Buffer/Buffer.vue'
import ScrollBar from '@/components/Gallery/GalleryScrollBar.vue'
import { layoutBatchNumber } from '@/type/constants'
import { useOffsetStore } from '@/store/offsetStore'
import { useRowStore } from '@/store/rowStore'
import { useLocationStore } from '@/store/locationStore'
import { fetchRowInWorker } from '@/api/fetchRow'
import GalleryEmptyCard from '@/components/Gallery/GalleryEmptyCard.vue'
import GalleryLoadingPlaceholder from '@/components/Gallery/GalleryLoadingPlaceholder.vue'
import { isGridLoading } from '@/script/utils/gridLoading'
import { useScrollTopStore } from '@/store/scrollTopStore'
import { useOptimisticStore } from '@/store/optimisticUpateStore'
import { IsolationId } from '@type/types'
import { useTagStore } from '@/store/tagStore'
import { useAlbumStore } from '@/store/albumStore'
import { useConstStore } from '@/store/constStore'
import { useScrollbarStore } from '@/store/scrollbarStore'

const props = defineProps<{
  isolationId: IsolationId
  basicString: string | null
  searchString: LocationQueryValue | LocationQueryValue[] | undefined
  includePersonal?: boolean
  /** `custom` replaces the virtualized grid with the `body` slot. */
  bodyMode?: 'grid' | 'custom'
}>()

const bodyMode = computed(() => props.bodyMode ?? 'grid')

defineSlots<{
  'home-toolbar'?: () => unknown
  'grid-header'?: () => unknown
  body?: () => unknown
}>()

const scrollTopStore = useScrollTopStore(props.isolationId)
const offsetStore = useOffsetStore(props.isolationId)
const rowStore = useRowStore(props.isolationId)
const dataStore = useDataStore(props.isolationId)
const filterStore = useFilterStore(props.isolationId)
const collectionStore = useCollectionStore(props.isolationId)
const prefetchStore = usePrefetchStore(props.isolationId)
const workerStore = useWorkerStore(props.isolationId)
const initializedStore = useInitializedStore(props.isolationId)
const queueStore = useQueueStore(props.isolationId)
const imgStore = useImgStore(props.isolationId)
const locationStore = useLocationStore(props.isolationId)
const optimisticUpateStore = useOptimisticStore(props.isolationId)
const scrollbarStore = useScrollbarStore(props.isolationId)
// The album row set is global to the app (mainId), like every other toolbar,
// picker and tree reader, so gallery isolation does not scope it. On unmount
// it is only marked stale, not emptied, so the next view can render the last
// complete set until its own fetch swaps in the new one.
const albumStore = useAlbumStore('mainId')
const tagStore = useTagStore('mainId')
const constStore = useConstStore('mainId')

const route = useRoute()
const imageContainerRef = ref<HTMLElement | null>(null)
const gridHeaderRef = ref<HTMLElement | null>(null)
const { width: windowWidth, height: windowHeight } = useElementSize(imageContainerRef)
const { height: gridHeaderHeight } = useElementSize(gridHeaderRef)
const clientHeight = ref<number>(0)

const lastScrollTop = ref(0)
const stopScroll = ref(false)

provide('imageContainerRef', imageContainerRef)
provide('windowWidth', windowWidth)
provide('windowHeight', windowHeight)

const { throttledHandleScroll, onWheel } = handleScroll(
  imageContainerRef,
  lastScrollTop,
  stopScroll,
  windowHeight,
  gridHeaderHeight,
  props.isolationId
)

const onContainerScroll = (): void => {
  if (bodyMode.value !== 'grid') return
  if (prefetchStore.locateTo === null && locationStore.pendingLocateTarget === null) {
    throttledHandleScroll()
  }
}

watch([windowWidth, () => constStore.subRowHeightScale], async () => {
  // The custom body is not virtualized: there are no rows to re-layout.
  if (bodyMode.value === 'custom') return
  // Guard against spurious 0-width reports from useElementSize (e.g. during
  // initial layout) — treating one as a real resize wipes rowStore/
  // offsetStore/queueStore for no reason, so the grid comes back empty.
  if (windowWidth.value === 0) return

  locationStore.triggerForResize()
  prefetchStore.windowWidth = Math.round(windowWidth.value)
  prefetchStore.clearForResize()
  rowStore.clearForResize()
  offsetStore.clearAll()
  queueStore.clearAll()
  // Thumbnails are not cleared here: the URL is keyed by the requested output
  // box, so unchanged tiles are reused and only re-sized tiles miss the key.
  const locationRowIndex = Math.floor(locationStore.locationIndex / layoutBatchNumber)

  locationStore.anchor = initializedStore.initialized ? locationRowIndex : null

  scrollTopStore.scrollTop = locationRowIndex * 2400
  await fetchRowInWorker(locationRowIndex, props.isolationId)
})

const bufferHeight = computed(() => {
  return 600000
})

// The grid container has no rows to show while the snapshot (re)loads: the
// prefetch is unresolved, or its length is known but the first row layout has
// not returned. Show the fixed-geometry placeholder instead of an empty area.
const gridLoading = computed(() =>
  isGridLoading(initializedStore.initialized, prefetchStore.dataLength, rowStore.firstRowFetched)
)

// Remove the locate query param after the two-step jump fully completes,
// so refreshing won't re-trigger the jump.
// Uses history.replaceState instead of router.replace to avoid changing
// the reactive route object, which would alter routeKey and remount the page.
watch(
  () => locationStore.highlightedIndex,
  (val) => {
    if (val !== null) {
      const url = new URL(window.location.href)
      if (url.searchParams.has('locate')) {
        url.searchParams.delete('locate')
        window.history.replaceState(history.state, '', url)
      }
    }
  }
)

/// A revoked grant invalidates the snapshot behind the current grid, and the
/// album tree that listed the granted rows. Re-run the same query to re-seed
/// tokens and rows and re-sync the tree; the session stays signed in.
let refetchingAfterUserShareRevoke = false
const refetchAfterUserShareRevoke = async () => {
  if (refetchingAfterUserShareRevoke) return
  refetchingAfterUserShareRevoke = true
  try {
    const basicString = prefetchStore.filterBasicString
    if (basicString === null) return
    await useAlbumStore('mainId').fetchAlbums()
    await processPrefetchChain(
      filterStore.generateFilterJsonString(basicString),
      typeof route.query.priority_id === 'string' ? route.query.priority_id : '',
      typeof route.query.reverse === 'string' ? route.query.reverse : '',
      null,
      props.isolationId,
      route,
      route.meta.baseName === 'timeline' ? undefined : props.includePersonal
    )
  } finally {
    refetchingAfterUserShareRevoke = false
  }
}
const stopUserShareRevokedListener = onUserShareRevoked(() => {
  void refetchAfterUserShareRevoke()
})

onMounted(() => {
  prefetchStore.filterBasicString = props.basicString
  filterStore.searchString = props.searchString
  // The timeline honors the user's "include personal" toggle (localStorage);
  // every other view passes an explicit value. Vue coerces a missing boolean
  // prop to `false`, so the route — not the (possibly coerced) prop — decides.
  const includePersonalOverride =
    route.meta.baseName === 'timeline' ? undefined : props.includePersonal
  usePrefetch(
    filterStore.generateFilterJsonString(props.basicString),
    windowWidth,
    route,
    props.isolationId,
    includePersonalOverride
  )
  if (bodyMode.value === 'grid') {
    useInitializeScrollPosition(
      imageContainerRef,
      bufferHeight,
      lastScrollTop,
      clientHeight,
      windowWidth,
      props.isolationId
    )
    const el = imageContainerRef.value
    if (el) {
      el.addEventListener('wheel', onWheel, { passive: false })
    }
  }
})

onBeforeUnmount(() => {
  stopUserShareRevokedListener()
  const el = imageContainerRef.value
  if (el) {
    el.removeEventListener('wheel', onWheel)
  }
  workerStore.terminateWorker()
  initializedStore.initialized = false
  dataStore.clearAll()
  prefetchStore.clearAll()
  queueStore.clearAll()
  filterStore.searchString = null
  collectionStore.editModeCollection.clear()
  imgStore.clearAll()
  offsetStore.clearAll()
  rowStore.clearAll()
  scrollbarStore.clearAll()
  locationStore.clearAll()
  optimisticUpateStore.clearAll()
  tagStore.clearAll()
  albumStore.invalidate()
})
</script>

<style scoped>
#image-container {
  -ms-overflow-style: none;
  scrollbar-width: none;
}

#image-container::-webkit-scrollbar {
  display: none;
}

.grid-header {
  position: absolute;
  top: 0;
  left: 0;
  z-index: 5;
  will-change: transform;
}

img {
  transition: border 0.1s linear;
}

.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.15s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
