<template>
  <div v-if="roots.length > 0" ref="rootRef" class="virtual-grantor-roots d-flex flex-wrap pa-1">
    <div
      v-for="root in roots"
      :key="root.sharer"
      class="virtual-grantor-tile ma-1"
      :style="{ width: `${tileWidth}px`, height: `${tileHeight}px` }"
    >
      <NativeAlbumTile
        :abstract-data="root.data"
        :index="root.index"
        :chip-label="root.sharer"
        :chip-subtitle="root.subtitle"
        :test-id="`virtual-root-${root.sharer}`"
        :width="tileWidth"
        :height="tileHeight"
        :activate="() => open(root.sharer)"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import { useElementSize } from '@vueuse/core'
import { useRouter } from 'vue-router'
import NativeAlbumTile from '@/components/Gallery/NativeAlbumTile.vue'
import { useAlbumStore } from '@/store/albumStore'
import { useConstStore } from '@/store/constStore'
import {
  grantorEntries,
  isVirtualGrantorRoot,
  topmostGrantorEntry
} from '@/script/utils/userShareGroups'
import { albumTileFallback } from '@/script/utils/albumTileData'
import { fetchGrantorCover } from '@/script/utils/grantorCover'
import { rowBaseHeight } from '@/script/utils/rowHeight'
import type { EnrichedUnifiedData } from '@type/types'

/**
 * Synthetic tile indices live above any snapshot length so image-worker
 * queue slots stay unique without colliding with grid rows.
 */
const ENTRY_TILE_INDEX_BASE = 10_000_000

interface GrantorRoot {
  sharer: string
  subtitle: string
  data: EnrichedUnifiedData
  index: number
  firstAlbumId: string
}

const router = useRouter()
const albumStore = useAlbumStore('mainId')
const constStore = useConstStore('mainId')
const coverData = reactive(new Map<string, EnrichedUnifiedData>())

const coverKey = (sharer: string, albumId: string): string => `${sharer}\u0000${albumId}`

const rootRef = ref<HTMLElement | null>(null)
const { width: rootWidth } = useElementSize(rootRef)
const tileHeight = computed(() =>
  rowBaseHeight(rootWidth.value > 0 ? rootWidth.value : 1024, constStore.subRowHeightScale)
)
const tileWidth = computed(() => Math.round(tileHeight.value * 1.5))

// Virtual rows carry no tree record, so they cannot be grid items. Render one
// native tile per server-emitted virtual root instead, using the topmost
// granted album's cover so the entry reads like the granted albums it opens.
// The rows exist only for sharers with an album-scoped grant, so a real
// grantor root never coexists with one (server dedup); keep the guard so a
// stale response cannot render two entries.
const roots = computed<GrantorRoot[]>(() => {
  const realRootPaths = new Set(
    [...albumStore.albums.values()]
      .filter((album) => !isVirtualGrantorRoot(album))
      .map((album) => album.dirPath ?? '')
  )
  const emitted = new Map<string, GrantorRoot>()
  let syntheticIndex = 0
  for (const album of albumStore.albums.values()) {
    if (!isVirtualGrantorRoot(album)) continue
    const sharer = album.grantedBy ?? album.owner ?? ''
    if (sharer === '' || realRootPaths.has(sharer)) continue
    const entries = grantorEntries(albumStore.albums.values(), sharer)
    const first = topmostGrantorEntry(entries)
    if (first === undefined) continue
    emitted.set(sharer, {
      sharer,
      firstAlbumId: first.album.albumId,
      subtitle: entries.length === 1 ? '1 shared album' : `${entries.length} shared albums`,
      data: coverData.get(coverKey(sharer, first.album.albumId)) ?? albumTileFallback(first.album),
      index: ENTRY_TILE_INDEX_BASE + syntheticIndex
    })
    syntheticIndex += 1
  }
  return [...emitted.values()].sort((a, b) => a.sharer.localeCompare(b.sharer))
})

watch(
  () => roots.value.map((root) => `${root.sharer}\u0000${root.firstAlbumId}`).join('|'),
  () => {
    for (const root of roots.value) {
      const key = coverKey(root.sharer, root.firstAlbumId)
      if (coverData.has(key)) continue
      void fetchGrantorCover(root.sharer, root.firstAlbumId).then((cover) => {
        if (cover !== null) coverData.set(key, cover.data)
      })
    }
  },
  { immediate: true }
)

const open = (sharer: string): void => {
  void router.push({ name: 'myAlbumsSharer', params: { sharer } })
}

defineExpose({ roots })
</script>
