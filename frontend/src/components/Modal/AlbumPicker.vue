<template>
  <BaseModal
    id="album-picker-modal"
    v-model="open"
    :title="title"
    width="680"
    height="60vh"
    :scrollable="false"
    content-class="pa-0 d-flex flex-column flex-grow-1 min-h-0"
  >
    <template #header>
      <v-card-title class="d-flex align-center gap-2 pt-4 pb-2 px-4">
        <v-icon>mdi-folder-move</v-icon>
        {{ title }}
      </v-card-title>
    </template>

    <div class="album-picker-root d-flex flex-column flex-grow-1 min-h-0">
      <!-- Rigid header zone: tabs and search keep their intrinsic height no
           matter how tall the tree gets, so only .album-list-container below
           may consume space. The tab bar is hidden when the scope locks the
           picker to a single root. -->
      <div class="album-picker-header d-flex flex-column">
        <!-- Tabs -->
        <v-tabs
          v-if="props.scope === 'all'"
          v-model="activeTab"
          color="primary"
          density="compact"
          class="album-picker-tabs px-4"
        >
          <v-tab value="global" data-testid="picker-tab-global">Global Albums</v-tab>
          <v-tab v-if="personalEnabled" value="personal" data-testid="picker-tab-personal"
            >Personal Albums</v-tab
          >
        </v-tabs>

        <!-- Search -->
        <div class="album-picker-search px-4 pt-2 pb-1">
          <v-text-field
            v-model="search"
            density="compact"
            variant="outlined"
            prepend-inner-icon="mdi-magnify"
            label="Search albums"
            clearable
            hide-details
          />
        </div>
      </div>

      <!-- Scroll region -->
      <div class="album-list-container mx-4 mb-2">
        <v-window v-model="activeTab">
          <v-window-item v-if="props.scope === 'all'" value="global">
            <v-treeview
              v-model:opened="opened"
              v-model:selected="selectedIds"
              :items="globalItems"
              item-title="title"
              item-value="id"
              item-children="children"
              selectable
              :select-strategy="'single-independent'"
              open-on-click
              filterable
              :search="search"
              density="compact"
              class="album-tree"
              @click:open="onTreeOpen"
            >
              <template #title="{ item }">
                <span :data-testid="`picker-node-${item.id}`">{{ item.title }}</span>
              </template>
            </v-treeview>
          </v-window-item>
          <v-window-item v-if="personalEnabled" value="personal">
            <v-treeview
              v-model:opened="opened"
              v-model:selected="selectedIds"
              :items="personalItems"
              item-title="title"
              item-value="id"
              item-children="children"
              selectable
              :select-strategy="'single-independent'"
              open-on-click
              filterable
              :search="search"
              density="compact"
              class="album-tree"
              @click:open="onTreeOpen"
            >
              <template #title="{ item }">
                <span :data-testid="`picker-node-${item.id}`">{{ item.title }}</span>
              </template>
            </v-treeview>
          </v-window-item>
        </v-window>
      </div>

      <!-- Create new album (fixed footer) -->
      <div class="album-picker-footer px-4 py-2 d-flex align-center ga-2">
        <div class="text-body-2 text-medium-emphasis text-truncate" style="min-width: 0">
          Create new album under:
          <strong data-testid="picker-selection" :data-id="selectedAlbumId ?? ''">{{
            selectedAlbumId ? (albumTitle(selectedAlbumId) ?? '—') : '— (select a parent above)'
          }}</strong>
        </div>
        <v-spacer />
        <v-btn
          variant="tonal"
          color="primary"
          size="small"
          prepend-icon="mdi-folder-plus"
          :disabled="!canCreate"
          @click="openNewFolder"
        >
          New folder
        </v-btn>
      </div>

      <v-divider class="album-picker-divider" />

      <!-- Conflict resolution mode -->
      <div
        v-if="conflictMode === 'shown'"
        class="album-picker-conflict px-4 py-2 d-flex justify-end"
      >
        <div class="d-flex align-center ga-2">
          <span class="text-caption text-medium-emphasis">
            {{ onConflict === 'rename' ? 'Auto-rename on conflict' : 'Skip existing filenames' }}
          </span>
          <v-switch
            :model-value="onConflict === 'rename'"
            color="primary"
            density="compact"
            hide-details
            @update:model-value="onToggleConflict"
          />
          <v-tooltip location="top" max-width="320">
            <template #activator="{ props: tooltipProps }">
              <v-btn
                v-bind="tooltipProps"
                icon="mdi-information-outline"
                variant="text"
                size="small"
                @click.stop
              />
            </template>
            <div>
              Auto-rename: always move the file, renaming if the name already exists. Skip: leave
              files with matching names untouched.
            </div>
          </v-tooltip>
        </div>
      </div>
    </div>

    <template #actions>
      <v-spacer />
      <v-btn variant="text" data-testid="picker-cancel" @click="cancel">Cancel</v-btn>
      <v-btn
        variant="tonal"
        color="primary"
        :disabled="!selectedAlbumId"
        :loading="submitting"
        @click="handleSubmit"
      >
        {{ action }}
      </v-btn>
    </template>

    <!-- Nested new-folder prompt -->
    <BaseModal
      v-model="newFolderOpen"
      title="New folder"
      width="420"
      :z-index="3000"
      content-class="pa-4"
    >
      <v-text-field
        v-model="newAlbumName"
        density="compact"
        variant="outlined"
        label="Folder name"
        hide-details
        autofocus
        @keyup.enter="handleCreate"
      />
      <template #actions>
        <v-spacer />
        <v-btn variant="text" @click="newFolderOpen = false">Cancel</v-btn>
        <v-btn
          variant="tonal"
          color="primary"
          :disabled="!canCreate || !newAlbumName.trim()"
          :loading="creating"
          @click="handleCreate"
        >
          Create
        </v-btn>
      </template>
    </BaseModal>
  </BaseModal>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch } from 'vue'
import { useRoute } from 'vue-router'
import BaseModal from '@/components/Modal/BaseModal.vue'
import { useModalStore } from '@/store/modalStore'
import { useAlbumStore } from '@/store/albumStore'
import { useSessionStore } from '@/store/sessionStore'
import { useCollectionStore } from '@/store/collectionStore'
import { useDataStore } from '@/store/dataStore'
import { useMessageStore } from '@/store/messageStore'
import { useConstStore } from '@/store/constStore'
import { useConfigStore } from '@/store/configStore'
import { assignAlbum, assignAlbumBatch } from '@/api/assignAlbum'
import { setTrashed } from '@/api/editFlags'
import { createDirAlbum } from '@/api/createDirAlbum'
import { getAssetIndexDataFromRoute, getIsolationIdByRoute } from '@utils/getter'
import { refreshGalleryAfterMutation } from '@/script/hook/usePrefetch'
import type { AlbumInfo } from '@type/types'

const props = defineProps({
  title: { type: String, default: 'Move to Album' },
  action: { type: String, default: 'Move' },
  conflictMode: { type: String as () => 'shown' | 'hidden', default: 'shown' },
  mode: { type: String as () => 'assign' | 'select', default: 'assign' },
  // User-share subject picking: an album shared with the caller is never a
  // valid user-share subject (re-share) — the submit is refused with a
  // message instead. Only set by the user-share panel; other select-mode
  // callers are unaffected.
  forbidUserShared: { type: Boolean, default: false },
  // Root scope of the tree. `own-personal` locks the picker to the caller's
  // own personal root ("My Albums"): no tab bar, no other users' roots.
  // Only the user-share subject picker uses this; every other caller shows
  // all.
  scope: { type: String as () => 'all' | 'own-personal', default: 'all' },
  modelValue: { type: Boolean, default: true }
})

const emit = defineEmits(['update:modelValue', 'select'])

const open = computed({
  get: () => props.modelValue,
  set: (val: boolean | null) => {
    if (val !== null) emit('update:modelValue', val)
  }
})

const injectedRoute = useRoute() as ReturnType<typeof useRoute> | null
const route = (injectedRoute ?? {
  params: {},
  query: {},
  meta: {},
  path: '/',
  name: undefined
}) as ReturnType<typeof useRoute>
const isolationId = getIsolationIdByRoute(route)

const modalStore = useModalStore('mainId')
const albumStore = useAlbumStore('mainId')
const currentUserId = computed(() => useSessionStore('mainId').profile?.userId ?? null)
const collectionStore = useCollectionStore(isolationId)
const dataStore = useDataStore(isolationId)
const messageStore = useMessageStore('mainId')
const constStore = useConstStore('mainId')
const configStore = useConfigStore('mainId')

const search = ref('')
const activeTab = ref<'global' | 'personal'>('global')
const selectedAlbumId = ref<string | null>(null)
const selectedIds = ref<string[]>([])
const newAlbumName = ref('')
const newFolderOpen = ref(false)
const onConflict = ref<'skip' | 'rename'>('rename')
const submitting = ref(false)
const creating = ref(false)
const opened = ref<string[]>([])

const personalEnabled = computed(() => configStore.config?.personalAlbumsEnabled === true)

const currentAlbumId = computed<string | null>(() => {
  if (props.mode === 'select') return null
  if (modalStore.assignAlbumBatch) return null
  const parsed = getAssetIndexDataFromRoute(route)
  if (!parsed) return null
  const { data } = parsed
  if (data.type !== 'image' && data.type !== 'video') return null
  return data.album
})

// ── Tree building ──────────────────────────────────────────────────────────────

interface PickerItem {
  id: string
  title: string
  children?: PickerItem[]
}

function isRootAlbum(info: AlbumInfo | undefined): boolean {
  if (!info) return false
  if (info.root === 'global') {
    // Only an actual empty (root) dirPath marks the image-home root album.
    // A null dirPath (outside/unknown) must not be mistaken for the root.
    return info.dirPath?.trim() === ''
  }
  if (info.root === 'personal') {
    if (info.dirPath === null) return false
    const rel = info.dirPath.replace(/^\/+|\/+$/g, '')
    const owner = (info.owner ?? '').replace(/^\/+|\/+$/g, '')
    return owner !== '' && rel === owner
  }
  return false
}

function rootAlbumIds(albums: Map<string, AlbumInfo>): Set<string> {
  const out = new Set<string>()
  for (const [id, info] of albums) {
    if (isRootAlbum(info)) out.add(id)
  }
  return out
}

function visibleAlbums(): Map<string, AlbumInfo> {
  const out = new Map<string, AlbumInfo>()
  for (const [id, info] of albumStore.albums) {
    // Never render outside-root albums (host absolute paths).
    if (info.root !== 'global' && info.root !== 'personal') continue
    out.set(id, info)
  }
  return out
}

function childrenOf(parentId: string, albums: Map<string, AlbumInfo>): PickerItem[] {
  const roots = rootAlbumIds(albums)
  const out: PickerItem[] = []
  for (const [id, info] of albums) {
    if (roots.has(id)) continue
    const parent = info.parentAlbumId ?? null
    if (parent === parentId) {
      out.push({
        id,
        title: info.displayName,
        children: childrenOf(id, albums)
      })
    }
  }
  out.sort((a, b) => a.title.localeCompare(b.title))
  return out
}

function rootIdForAlbum(albumId: string): string {
  const info = albumStore.albums.get(albumId)
  if (info?.root !== 'personal') return 'root:shared'
  const owner = info.owner ?? currentUserId.value ?? ''
  return owner === currentUserId.value ? 'root:personal' : `root:personal:${owner}`
}

const globalItems = computed<PickerItem[]>(() => {
  if (!albumStore.fetched) return []
  const albums = visibleAlbums()
  const roots = rootAlbumIds(albums)
  const sharedTop: PickerItem[] = []
  for (const [id, info] of albums) {
    if (roots.has(id)) continue
    if (info.root !== 'global') continue
    const parent = info.parentAlbumId ?? null
    const isTop = parent === null || !albums.has(parent) || roots.has(parent)
    if (!isTop) continue
    sharedTop.push({
      id,
      title: info.displayName,
      children: childrenOf(id, albums)
    })
  }
  sharedTop.sort((a, b) => a.title.localeCompare(b.title))
  return [{ id: 'root:shared', title: 'Images', children: sharedTop }]
})

const personalItems = computed<PickerItem[]>(() => {
  if (!personalEnabled.value || !albumStore.fetched) return []
  const albums = visibleAlbums()
  const roots = rootAlbumIds(albums)
  const byOwner = new Map<string, PickerItem[]>()
  for (const [id, info] of albums) {
    if (roots.has(id)) continue
    if (info.root !== 'personal') continue
    // User-share subject scope: only the caller's own tree is shareable, so
    // other users' roots never render in this mode.
    if (props.scope === 'own-personal' && info.owner !== currentUserId.value) continue
    const parent = info.parentAlbumId ?? null
    const isTop = parent === null || !albums.has(parent) || roots.has(parent)
    if (!isTop) continue
    const owner = info.owner ?? currentUserId.value ?? ''
    if (!byOwner.has(owner)) byOwner.set(owner, [])
    const ownerNodes = byOwner.get(owner)
    if (ownerNodes) {
      ownerNodes.push({
        id,
        title: info.displayName,
        children: childrenOf(id, albums)
      })
    }
  }
  // Seed the caller's own personal root even when they have no personal
  // albums yet, so a brand-new user can create their first folder. Foreign
  // segments only appear when they actually contain albums.
  const current = currentUserId.value
  if (current !== null && !byOwner.has(current)) {
    byOwner.set(current, [])
  }
  const owners = [...byOwner.keys()]
  owners.sort((a, b) => {
    if (a === currentUserId.value) return -1
    if (b === currentUserId.value) return 1
    return a.localeCompare(b)
  })
  return owners.map((owner) => {
    const nodes = (byOwner.get(owner) ?? []).sort((a, b) => a.title.localeCompare(b.title))
    return {
      id: owner === currentUserId.value ? 'root:personal' : `root:personal:${owner}`,
      title: owner === currentUserId.value ? 'My Albums' : owner,
      children: nodes
    }
  })
})

function topLevelAlbumIds(rootId: string): string[] {
  const source = rootId === 'root:shared' ? globalItems.value : personalItems.value
  const root = source.find((item) => item.id === rootId)
  return (root?.children ?? []).map((child) => child.id)
}

function expandFirstLevelOfRoots(ids: string[]): string[] {
  const out = new Set(ids)
  for (const id of [...out]) {
    if (id === 'root:shared' || id === 'root:personal' || id.startsWith('root:personal:')) {
      out.add(id)
      for (const childId of topLevelAlbumIds(id)) out.add(childId)
    }
  }
  return [...out]
}

function albumTitle(id: string): string | null {
  if (id === 'root:shared') return 'Images'
  if (id === 'root:personal') return 'My Albums'
  if (id.startsWith('root:personal:')) return id.slice('root:personal:'.length)
  return albumStore.albums.get(id)?.displayName ?? null
}

const canCreate = computed(() => selectedAlbumId.value !== null)

// ── Opened (collapsed by default, only source path expanded) ──────────────────

function pathToAlbum(albumId: string): string[] {
  const path: string[] = []
  const visited = new Set<string>()
  let cur: string | null = albumId
  while (cur && !visited.has(cur)) {
    visited.add(cur)
    const info = albumStore.albums.get(cur)
    if (!info) break
    const parent = info.parentAlbumId ?? null
    const parentInfo = parent !== null ? albumStore.albums.get(parent) : undefined
    const parentIsRoot = isRootAlbum(parentInfo)
    if (parent !== null && albumStore.albums.has(parent) && !parentIsRoot) {
      path.unshift(parent)
      cur = parent
    } else {
      const owner = info.root === 'personal' ? (info.owner ?? currentUserId.value ?? '') : ''
      const rootId =
        info.root === 'personal'
          ? owner === currentUserId.value
            ? 'root:personal'
            : `root:personal:${owner}`
          : 'root:shared'
      path.unshift(rootId)
      break
    }
  }
  return path
}

function initOpened() {
  if (props.scope === 'own-personal') {
    activeTab.value = 'personal'
    opened.value = expandFirstLevelOfRoots(['root:personal'])
    return
  }
  if (props.mode === 'select') {
    activeTab.value = 'global'
    opened.value = expandFirstLevelOfRoots(['root:shared'])
    return
  }
  if (modalStore.assignAlbumBatch) {
    activeTab.value = 'global'
    opened.value = expandFirstLevelOfRoots(['root:shared'])
    return
  }
  const src = currentAlbumId.value
  if (src === null) {
    activeTab.value = 'global'
    opened.value = expandFirstLevelOfRoots(['root:shared'])
    return
  }
  activeTab.value = rootIdForAlbum(src) === 'root:shared' ? 'global' : 'personal'
  opened.value = expandFirstLevelOfRoots(pathToAlbum(src))
}

// ── Click selection (no checkboxes) ───────────────────────────────────────────
// `click:open` payload is { id, value, path, event } where `id` is the item
// id and `value` is the boolean open state. Selection must key off `id`,
// not `value` (which was the original bug: selectedIds became ['true']).
let lastExpandedSelection: string | null = selectedAlbumId.value

function expandPathFor(id: string): string[] {
  if (id === 'root:shared' || id === 'root:personal' || id.startsWith('root:personal:')) {
    return [id, ...topLevelAlbumIds(id)]
  }
  const info = albumStore.albums.get(id)
  if (!info) return []
  const ancestors = pathToAlbum(id)
  return [...ancestors, id]
}

function onTreeOpen(payload: unknown) {
  const p = payload as { id?: unknown; value?: unknown } | null
  const rawId = p?.id ?? p?.value
  if (typeof rawId !== 'string' && typeof rawId !== 'number') return
  const id = String(rawId)
  const previous = selectedAlbumId.value
  selectedIds.value = [id]
  // Auto-expand only when selection actually changes, so an explicit
  // collapse (re-clicking an open row) is not fought by this handler.
  if (id !== previous) {
    queueMicrotask(() => {
      for (const node of expandPathFor(id)) {
        if (!opened.value.includes(node)) opened.value.push(node)
      }
    })
  }
}

// ── Lifecycle ─────────────────────────────────────────────────────────────────
onMounted(async () => {
  if (!albumStore.fetched) {
    await albumStore.fetchAlbums()
  }
  onConflict.value = 'rename'
  await constStore.loadOnConflict()
  onConflict.value = constStore.onConflict
  selectedAlbumId.value = currentAlbumId.value
  selectedIds.value = selectedAlbumId.value !== null ? [selectedAlbumId.value] : []
  initOpened()
})

watch(selectedIds, (ids) => {
  if (ids.length > 0) {
    selectedAlbumId.value = ids[ids.length - 1] ?? null
  } else {
    selectedAlbumId.value = null
  }
})

watch(activeTab, () => {
  queueMicrotask(() => {
    const roots =
      activeTab.value === 'global' ? ['root:shared'] : personalItems.value.map((item) => item.id)
    for (const rootId of roots) {
      if (!opened.value.includes(rootId)) opened.value.push(rootId)
      for (const childId of topLevelAlbumIds(rootId)) {
        if (!opened.value.includes(childId)) opened.value.push(childId)
      }
    }
  })
})

// Auto-expand the selected folder's path (ancestors + itself) whenever the
// shared selection id changes through any path (row click, tab switch,
// programmatic select, new-folder creation).
watch(selectedAlbumId, (newId) => {
  if (newId === null || newId === lastExpandedSelection) return
  lastExpandedSelection = newId
  queueMicrotask(() => {
    for (const node of expandPathFor(newId)) {
      if (!opened.value.includes(node)) opened.value.push(node)
    }
  })
})

watch(
  () => props.modelValue,
  (val) => {
    if (val) {
      search.value = ''
      newFolderOpen.value = false
      if (props.mode === 'select') {
        selectedAlbumId.value = null
        selectedIds.value = []
      } else {
        selectedAlbumId.value = currentAlbumId.value
        selectedIds.value = selectedAlbumId.value !== null ? [selectedAlbumId.value] : []
      }
      initOpened()
    } else {
      newFolderOpen.value = false
      newAlbumName.value = ''
    }
  }
)

watch(newFolderOpen, (val) => {
  if (!val) newAlbumName.value = ''
})

// ── Actions ───────────────────────────────────────────────────────────────────
function cancel() {
  open.value = false
}

function openNewFolder() {
  newAlbumName.value = ''
  newFolderOpen.value = true
}

function onToggleConflict(val: boolean | null) {
  onConflict.value = val === true ? 'rename' : 'skip'
  void constStore.updateOnConflict(onConflict.value)
}

function isDescendantOfAnySelected(albumId: string, selectedAlbumIds: Set<string>): boolean {
  let parent = albumStore.albums.get(albumId)?.parentAlbumId ?? null
  while (parent !== null) {
    if (selectedAlbumIds.has(parent)) return true
    parent = albumStore.albums.get(parent)?.parentAlbumId ?? null
  }
  return false
}

function hasNestedAlbumSelection(indices: number[]): boolean {
  const selectedAlbumIds = new Set<string>()
  for (const idx of indices) {
    const item = dataStore.data.get(idx)
    if (item?.type === 'album') selectedAlbumIds.add(item.id)
  }
  return indices.some((idx) => {
    const item = dataStore.data.get(idx)
    return item?.type === 'album' && isDescendantOfAnySelected(item.id, selectedAlbumIds)
  })
}

async function handleSubmit() {
  if (props.mode === 'select' || props.action === 'Select') {
    if (props.forbidUserShared && selectedAlbumId.value !== null) {
      const info = albumStore.albums.get(selectedAlbumId.value)
      if (info?.grantedBy != null) {
        messageStore.error(
          'Albums shared with you cannot be re-shared. Only your own albums can be shared.'
        )
        return
      }
    }
    emit('select', selectedAlbumId.value)
    cancel()
    return
  }

  if (selectedAlbumId.value === null) return

  // A user-shared row is never a valid move destination: it lives in another
  // user's tree, so refuse with a message instead of a server round-trip.
  if (albumStore.albums.get(selectedAlbumId.value)?.grantedBy != null) {
    messageStore.error('Cannot move into an album shared with you. Choose one of your own albums.')
    return
  }

  const indices = [...collectionStore.editModeCollection]
  if (modalStore.assignAlbumBatch && hasNestedAlbumSelection(indices)) {
    messageStore.error(
      'Cannot move an album together with one of its own sub-albums. Deselect one and try again.'
    )
    return
  }

  submitting.value = true
  try {
    if (modalStore.assignAlbumBatch) {
      const trashedIndices = indices.filter((idx) => {
        const item = dataStore.data.get(idx)
        return item?.isTrashed === true
      })
      if (trashedIndices.length > 0) {
        await setTrashed(trashedIndices, false, isolationId)
      }

      const batch = indices.flatMap((idx) => {
        const item = dataStore.data.get(idx)
        return item === undefined ? [] : [{ assetId: item.assetId, index: idx }]
      })
      await assignAlbumBatch(batch, selectedAlbumId.value, isolationId, onConflict.value)
      collectionStore.leaveEdit()
    } else {
      const parsed = getAssetIndexDataFromRoute(route)
      if (!parsed) return
      const { index } = parsed

      const item = dataStore.data.get(index)
      if (item?.isTrashed === true) {
        await setTrashed([index], false, isolationId)
      }
      if (!item) return
      await assignAlbum(item.assetId, selectedAlbumId.value, index, isolationId, onConflict.value)
    }
    await refreshGalleryAfterMutation(isolationId, route)
  } finally {
    submitting.value = false
    modalStore.showAssignAlbumModal = false
    open.value = false
  }
}

async function handleCreate() {
  const parentId = selectedAlbumId.value
  if (parentId === null || !canCreate.value || newAlbumName.value.trim() === '') return
  creating.value = true
  try {
    const newId = await createDirAlbum(parentId, newAlbumName.value.trim())
    if (newId !== undefined) {
      selectedAlbumId.value = newId
      selectedIds.value = [newId]
      newAlbumName.value = ''
      newFolderOpen.value = false
    }
  } finally {
    creating.value = false
  }
}
</script>

<style scoped>
.album-picker-root {
  min-height: 0;
}

/* Rigid zones: the header (tabs + search), the footer, the divider and the
   conflict row all keep their intrinsic height, so an overflowing tree can
   only shrink .album-list-container. Without this the flex algorithm crushes
   .v-tabs (its VSlideGroup root is a scroll container, so its automatic
   minimum height is 0) against the search field, which is floored at its
   content height. */
.album-picker-header,
.album-picker-tabs,
.album-picker-search,
.album-picker-footer,
.album-picker-divider,
.album-picker-conflict {
  flex: none;
}

/* The search row fills the header width and shrinks instead of pushing its
   siblings when the dialog narrows. */
.album-picker-search {
  min-width: 0;
}

/* Sole scroller: bounded by the fixed dialog shell through its flex parent. */
.album-list-container {
  flex: 1 1 auto;
  min-height: 0;
  overflow-y: auto;
  border: 1px solid rgba(var(--v-theme-on-surface), 0.12);
  border-radius: 8px;
  background-color: rgba(var(--v-theme-on-surface), 0.03);
  padding: 4px;
  scrollbar-width: thin;
  scrollbar-color: rgba(var(--v-theme-on-surface), 0.4) transparent;
}

.album-list-container::-webkit-scrollbar {
  width: 8px;
}

.album-list-container::-webkit-scrollbar-track {
  background: rgba(var(--v-theme-on-surface), 0.05);
  border-radius: 4px;
}

.album-list-container::-webkit-scrollbar-thumb {
  background: rgba(var(--v-theme-on-surface), 0.35);
  border-radius: 4px;
}

.album-list-container::-webkit-scrollbar-thumb:hover {
  background: rgba(var(--v-theme-on-surface), 0.55);
}

/* Hide checkboxes; selection is by row click */
:deep(.album-tree .v-checkbox-btn) {
  display: none !important;
}

/* Denser rows */
:deep(.album-tree .v-treeview-item) {
  min-height: 28px;
}

:deep(.album-tree .v-list-item) {
  min-height: 28px;
  padding-top: 2px;
  padding-bottom: 2px;
}

/* Compact horizontal gaps between expand chevron and label */
:deep(.album-tree .v-list-item__prepend) {
  gap: 0;
  margin-inline-end: 1px;
}

:deep(.album-tree .v-treeview-item .v-btn) {
  margin-inline-end: 1px;
}
</style>

<style>
#album-picker-modal .v-overlay__content {
  max-height: 60vh !important;
  height: 60vh !important;
}

#album-picker-modal .v-card {
  overflow: hidden !important;
  max-height: 60vh !important;
}
</style>
