<template>
  <div ref="rootRef" class="granted-album-tree w-100 pa-2" data-testid="granted-album-tree">
    <v-breadcrumbs
      v-if="tree.children.length > 0"
      class="granted-breadcrumb pa-0 mb-2"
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

    <div v-if="tree.children.length === 0" class="text-medium-emphasis pa-2">
      No shared albums here.
    </div>

    <div v-else class="d-flex flex-column">
      <div
        v-for="row in rows"
        :key="`${row.node.path}-${row.node.album?.albumId ?? 'folder'}`"
        class="d-flex flex-wrap align-start"
        :style="{ paddingLeft: `${row.depth * 24}px` }"
      >
        <button
          v-if="row.node.children.length > 0"
          type="button"
          class="granted-folder-row d-flex align-center ga-2 pa-2 my-1"
          :data-testid="`granted-folder-${row.node.path}`"
          :aria-expanded="isExpanded(row.node.path)"
          @click="toggleFolder(row.node.path)"
        >
          <v-icon size="20">
            {{ isExpanded(row.node.path) ? 'mdi-folder-open' : 'mdi-folder' }}
          </v-icon>
          <span class="text-body-2">{{ row.node.name }}</span>
          <v-icon size="18">
            {{ isExpanded(row.node.path) ? 'mdi-chevron-up' : 'mdi-chevron-down' }}
          </v-icon>
        </button>

        <div
          v-if="row.node.album !== null"
          class="ma-1"
          :style="{ width: `${tileWidth}px`, height: `${tileHeight}px` }"
        >
          <NativeAlbumTile
            :abstract-data="albumData(row.node.album)"
            :index="albumIndex(row.node.album.albumId)"
            :test-id="`virtual-root-album-${row.node.album.albumId}`"
            :width="tileWidth"
            :height="tileHeight"
            :activate="() => openAlbum(row.node.album!)"
          />
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { useElementSize } from '@vueuse/core'
import { useRoute, useRouter } from 'vue-router'
import NativeAlbumTile from '@/components/Gallery/NativeAlbumTile.vue'
import { useAlbumStore } from '@/store/albumStore'
import { useConstStore } from '@/store/constStore'
import { useDataStore } from '@/store/dataStore'
import {
  ancestorPaths,
  buildGrantedAlbumTree,
  visibleGrantedRows
} from '@/script/utils/grantedAlbumTree'
import { albumTileFallback } from '@/script/utils/albumTileData'
import { rowBaseHeight } from '@/script/utils/rowHeight'
import type { AlbumInfo, EnrichedUnifiedData } from '@type/types'

const props = defineProps<{ sharer: string }>()

const route = useRoute()
const router = useRouter()
const albumStore = useAlbumStore('mainId')
const dataStore = useDataStore('mainId')
const constStore = useConstStore('mainId')

const rootRef = ref<HTMLElement | null>(null)
const { width: rootWidth } = useElementSize(rootRef)
const tileHeight = computed(() =>
  rowBaseHeight(rootWidth.value > 0 ? rootWidth.value : 1024, constStore.subRowHeightScale)
)
const tileWidth = computed(() => Math.round(tileHeight.value * 1.5))

const tree = computed(() => buildGrantedAlbumTree(albumStore.albums.values(), props.sharer))

const expanded = ref<Set<string>>(new Set())
const focusPath = ref<string[]>([])

const rows = computed(() => visibleGrantedRows(tree.value, expanded.value))

interface Crumb {
  label: string
  path: string
}

const crumbs = computed<Crumb[]>(() => {
  const segments = focusPath.value
  const trail: Crumb[] = [{ label: props.sharer, path: '' }]
  let prefix = ''
  for (const segment of segments) {
    prefix = prefix === '' ? segment : `${prefix}/${segment}`
    trail.push({ label: segment, path: prefix })
  }
  return trail
})

const isExpanded = (path: string): boolean => expanded.value.has(path)

const toggleFolder = (path: string): void => {
  if (expanded.value.has(path)) {
    expanded.value = new Set(ancestorPaths(path))
    const parent = ancestorPaths(path)[0]
    focusPath.value = parent === undefined ? [] : parent.split('/')
    return
  }

  // Accordion: one active branch keeps the breadcrumb unambiguous while
  // folded siblings stay visible as labels.
  expanded.value = new Set([...ancestorPaths(path), path])
  focusPath.value = path.split('/')
}

const goToCrumb = (index: number): void => {
  const crumb = crumbs.value[index]
  if (crumb === undefined) return
  if (crumb.path === '') {
    expanded.value = new Set()
    focusPath.value = []
    return
  }
  expanded.value = new Set([...ancestorPaths(crumb.path), crumb.path])
  focusPath.value = crumb.path.split('/')
}

const albumData = (album: AlbumInfo): EnrichedUnifiedData => {
  const index = dataStore.assetIdMapData.get(album.albumId)
  const data = index === undefined ? undefined : dataStore.data.get(index)
  return data ?? albumTileFallback(album)
}

const albumIndex = (albumId: string): number => {
  const index = dataStore.assetIdMapData.get(albumId)
  if (index !== undefined) return index
  // Stable synthetic slot for the pre-data tile; no image is queued until the
  // real row arrives, so this only keeps the tile identity unique.
  let hash = 0
  for (let i = 0; i < albumId.length; i++) {
    hash = (hash * 31 + albumId.charCodeAt(i)) >>> 0
  }
  return 10_000_000 + (hash % 1_000_000)
}

const openAlbum = (album: AlbumInfo): void => {
  void router.push({ name: 'album', params: { albumId: album.albumId }, query: route.query })
}
</script>

<style scoped>
.granted-folder-row {
  background: transparent;
  border: 0;
  cursor: pointer;
  color: inherit;
  text-align: left;
}

.granted-folder-row:hover {
  color: rgb(var(--v-theme-primary));
}

.granted-breadcrumb-item {
  cursor: pointer;
}
</style>
