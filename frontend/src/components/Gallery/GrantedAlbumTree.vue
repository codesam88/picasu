<template>
  <div ref="rootRef" class="granted-album-tree w-100" data-testid="granted-album-tree">
    <v-breadcrumbs
      class="granted-breadcrumb w-100 pa-0 mb-2 px-1"
      density="compact"
      data-testid="granted-breadcrumb"
    >
      <v-breadcrumbs-item
        v-for="(crumb, index) in crumbs"
        :key="crumb.path"
        :data-testid="`granted-breadcrumb-${crumb.path === '' ? sharer : crumb.path}`"
        class="granted-breadcrumb-item text-body-2"
        @click="goToCrumb(index)"
      >
        {{ crumb.label }}
      </v-breadcrumbs-item>
      <template #divider>
        <v-breadcrumbs-divider class="mx-1">/</v-breadcrumbs-divider>
      </template>
    </v-breadcrumbs>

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
            :index="syntheticIndex(node.path)"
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
import { useRoute, useRouter, type RouteLocationRaw } from 'vue-router'
import NativeAlbumTile from '@/components/Gallery/NativeAlbumTile.vue'
import { useAlbumStore } from '@/store/albumStore'
import { useDataStore } from '@/store/dataStore'
import {
  buildGrantedAlbumTree,
  grantedLevelNodes,
  type GrantedAlbumNode
} from '@/script/utils/grantedAlbumTree'
import { albumTileFallback, folderTileFallback } from '@/script/utils/albumTileData'
import { drillInSubPath } from '@/script/utils/drillInSharer'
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

interface Crumb {
  label: string
  path: string
}

const crumbs = computed<Crumb[]>(() => {
  const segments = currentPath.value.split('/').filter((segment) => segment !== '')
  const trail: Crumb[] = [{ label: props.sharer, path: '' }]
  let prefix = ''
  for (const segment of segments) {
    prefix = prefix === '' ? segment : `${prefix}/${segment}`
    trail.push({ label: segment, path: prefix })
  }
  return trail
})

const pathSegments = (path: string): string[] => path.split('/').filter((segment) => segment !== '')

const drillInLocation = (path: string): RouteLocationRaw => {
  const params =
    path === '' ? { sharer: props.sharer } : { sharer: props.sharer, subPath: pathSegments(path) }
  return { name: 'myAlbumsSharer', params, query: route.query }
}

const openFolder = (node: GrantedAlbumNode): void => {
  void router.push(drillInLocation(node.path))
}

const goToCrumb = (index: number): void => {
  const crumb = crumbs.value[index]
  if (crumb !== undefined) void router.push(drillInLocation(crumb.path))
}

// A level change is a new page of tiles: keep the grid scrolled to its start
// instead of inheriting the previous level's offset.
watch(currentPath, () => {
  const container = rootRef.value?.closest('#image-container')
  if (container instanceof HTMLElement) container.scrollTop = 0
})

const albumData = (album: AlbumInfo): EnrichedUnifiedData => {
  const index = dataStore.assetIdMapData.get(album.albumId)
  const data = index === undefined ? undefined : dataStore.data.get(index)
  return data ?? albumTileFallback(album)
}

const syntheticIndex = (key: string): number => {
  let hash = 0
  for (let i = 0; i < key.length; i++) {
    hash = (hash * 31 + key.charCodeAt(i)) >>> 0
  }
  // Stable slot for a tile with no snapshot row; no image is queued for a
  // folder, so this only keeps the component identity unique.
  return 10_000_000 + (hash % 1_000_000)
}

const albumIndex = (albumId: string): number => {
  const index = dataStore.assetIdMapData.get(albumId)
  return index ?? syntheticIndex(albumId)
}

const openAlbum = (album: AlbumInfo): void => {
  void router.push({ name: 'album', params: { albumId: album.albumId }, query: route.query })
}
</script>

<style scoped>
.granted-breadcrumb-item {
  cursor: pointer;
}
</style>
