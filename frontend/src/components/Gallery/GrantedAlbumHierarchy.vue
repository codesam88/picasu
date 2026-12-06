<template>
  <Gallery
    class="w-100 h-100"
    isolation-id="mainId"
    body-mode="custom"
    :basic-string="basicString"
    :search-string="searchString"
    :include-personal="true"
  >
    <template #body>
      <GrantedAlbumTree :sharer="sharer" />
    </template>
  </Gallery>
</template>

<script setup lang="ts">
import { computed, watch } from 'vue'
import { useRoute } from 'vue-router'
import Gallery from '@/components/Gallery/Gallery.vue'
import GrantedAlbumTree from '@/components/Gallery/GrantedAlbumTree.vue'
import { fetchDataInWorker } from '@/api/fetchData'
import { useDataStore } from '@/store/dataStore'
import { useInitializedStore } from '@/store/initializedStore'
import { usePrefetchStore } from '@/store/prefetchStore'
import { batchNumber } from '@/type/constants'

const { sharer } = defineProps<{ sharer: string }>()

const route = useRoute()
const dataStore = useDataStore('mainId')
const initializedStore = useInitializedStore('mainId')
const prefetchStore = usePrefetchStore('mainId')

const basicString = 'and(type:"album", trashed:false)'
const searchString = computed(() => route.query.search)

let loadedTimestamp: number | null = null

// The drill-in snapshot contains only albums granted by this sharer, so the
// hierarchy can load every row without a row-layout pass. Leaf tiles then use
// the same album rows, covers and serving tokens as the native grid.
watch(
  [
    () => initializedStore.initialized,
    () => prefetchStore.timestamp,
    () => prefetchStore.dataLength
  ],
  async ([initialized, timestamp, dataLength]) => {
    if (!initialized || timestamp === null) return
    if (loadedTimestamp !== null && loadedTimestamp !== timestamp) {
      dataStore.clearAll()
    }
    loadedTimestamp = timestamp

    const batchCount = Math.ceil(dataLength / batchNumber)
    for (let batch = 0; batch < batchCount; batch++) {
      if (dataStore.batchFetched.get(batch) !== true) {
        await fetchDataInWorker('batch', batch, 'mainId')
      }
    }
  },
  { immediate: true }
)
</script>
