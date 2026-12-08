<template>
  <div ref="rootRef" class="granted-album-tree w-100" data-testid="granted-album-tree">
    <div v-if="nodes.length === 0" class="text-medium-emphasis pa-2">No shared albums here.</div>

    <div v-else class="w-100 d-flex flex-wrap no-select">
      <template v-for="node in nodes" :key="node.path">
        <!-- A granted album always renders as its album tile, even when it also
             has granted child albums: the standard album view already exposes
             those children, so a parallel drill-in folder would duplicate the
             same node. Only ungranted intermediates get a folder tile. -->
        <div
          v-if="node.album === null"
          class="ma-1"
          :style="{ width: `${tileSize.width}px`, height: `${tileSize.height}px` }"
        >
          <NativeAlbumTile
            :abstract-data="folderTileFallback(node.name)"
            :index="syntheticTileIndex(`folder:${node.path}`)"
            :chip-label="node.name"
            :test-id="`granted-folder-${node.path}`"
            :width="tileSize.width"
            :height="tileSize.height"
            :activate="() => openFolder(node)"
          />
        </div>

        <div
          v-if="node.album !== null"
          class="ma-1"
          :style="{ width: `${tileSize.width}px`, height: `${tileSize.height}px` }"
        >
          <NativeAlbumTile
            :abstract-data="albumData(node.album)"
            :index="albumIndex(node.album.albumId)"
            :test-id="`virtual-root-album-${node.album.albumId}`"
            :width="tileSize.width"
            :height="tileSize.height"
            :activate="() => openAlbum(node.album!)"
          />
        </div>
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import NativeAlbumTile from '@/components/Gallery/NativeAlbumTile.vue'
import { useAlbumStore } from '@/store/albumStore'
import { useDataStore } from '@/store/dataStore'
import {
  buildGrantedAlbumTree,
  grantedLevelNodes,
  type GrantedAlbumNode
} from '@/script/utils/grantedAlbumTree'
import {
  albumTileFallback,
  folderTileFallback,
  syntheticTileIndex
} from '@/script/utils/albumTileData'
import { drillInLocation, drillInSubPath } from '@/script/utils/drillInSharer'
import { useAlbumTileSize } from '@/script/hook/useAlbumTileSize'
import type { AlbumInfo, EnrichedUnifiedData } from '@type/types'

const props = defineProps<{ sharer: string }>()

const route = useRoute()
const router = useRouter()
const albumStore = useAlbumStore('mainId')
const dataStore = useDataStore('mainId')

const rootRef = ref<HTMLElement | null>(null)
const tileSize = useAlbumTileSize(rootRef)

const tree = computed(() => buildGrantedAlbumTree(albumStore.albums.values(), props.sharer))
const currentPath = computed(() => drillInSubPath(route))
const nodes = computed(() => grantedLevelNodes(tree.value, currentPath.value))

const openFolder = (node: GrantedAlbumNode): void => {
  void router.push(drillInLocation(props.sharer, node.path, route.query))
}

// A level change is a new page of tiles: keep the grid scrolled to its start
// instead of inheriting the previous level's offset.
watch(currentPath, () => {
  const container = rootRef.value?.closest('#image-container')
  if (container instanceof HTMLElement) container.scrollTop = 0
})

const albumData = (album: AlbumInfo): EnrichedUnifiedData => {
  // Drill-in rows come from the level's own snapshot only. Entry-tile cover
  // resolution (grantorCover) is unique to the roots header: calling it here
  // would let a direct drill-in open start a second sharer-scoped prefetch.
  const index = dataStore.assetIdMapData.get(album.albumId)
  const data = index === undefined ? undefined : dataStore.data.get(index)
  return data ?? albumTileFallback(album)
}

const albumIndex = (albumId: string): number => {
  const index = dataStore.assetIdMapData.get(albumId)
  return index ?? syntheticTileIndex(`album:${albumId}`)
}

const openAlbum = (album: AlbumInfo): void => {
  void router.push({ name: 'album', params: { albumId: album.albumId }, query: route.query })
}
</script>
