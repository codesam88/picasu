<template>
  <GalleryBarTemplate isolation-id="mainId">
    <template #content>
      <v-toolbar v-if="!collectionStore.editModeOn" class="bg-surface">
        <v-tooltip v-if="route.meta.level === 1" location="top" text="Menu">
          <template #activator="{ props }">
            <v-btn v-bind="props" icon="mdi-menu" @click="showNavPanel = !showNavPanel" />
          </template>
        </v-tooltip>
        <v-tooltip v-else location="top" text="Back">
          <template #activator="{ props }">
            <v-btn v-bind="props" icon="mdi mdi-arrow-left" @click="leaveView(route, router)" />
          </template>
        </v-tooltip>

        <template v-if="route.meta.baseName === 'album'">
          <!-- Before the first listing resolves there is nothing to derive a
               trail from: reserve the title slot instead of flashing the
               fallback title, so resolving the trail does not shift layout. -->
          <v-card-title
            v-if="albumLoadPending"
            class="page-title"
            data-testid="page-title-placeholder"
            aria-hidden="true"
            >&nbsp;</v-card-title
          >
          <router-link
            v-else-if="breadcrumbItems.length === 0"
            :to="albumHomeLink.to"
            class="nav-title-link d-flex"
          >
            <v-card-title class="page-title" data-testid="page-title">{{
              albumHomeLink.title
            }}</v-card-title>
          </router-link>
          <v-breadcrumbs
            v-if="!albumLoadPending && breadcrumbItems.length > 0"
            class="pa-0"
            density="compact"
            :data-testid="breadcrumbTrail.granted ? 'granted-breadcrumb' : undefined"
          >
            <template v-for="(item, index) in breadcrumbItems" :key="breadcrumbKey(item, index)">
              <v-breadcrumbs-divider v-if="index > 0" class="mx-1">/</v-breadcrumbs-divider>
              <v-breadcrumbs-item
                v-if="item.kind === 'crumb'"
                :to="item.crumb.to"
                :data-testid="item.crumb.testId"
                class="text-body-1 text-truncate"
              >
                {{ item.crumb.label }}
              </v-breadcrumbs-item>
              <v-breadcrumbs-item
                v-else
                disabled
                class="text-body-1"
                data-testid="granted-breadcrumb-overflow"
                :title="overflowTitle(item)"
              >
                …
              </v-breadcrumbs-item>
            </template>
          </v-breadcrumbs>
        </template>
        <v-breadcrumbs
          v-else-if="drillInTrail !== null"
          class="pa-0"
          density="compact"
          data-testid="granted-breadcrumb"
        >
          <template
            v-for="(item, index) in drillInBreadcrumbItems"
            :key="breadcrumbKey(item, index)"
          >
            <v-breadcrumbs-divider v-if="index > 0" class="mx-1">/</v-breadcrumbs-divider>
            <v-breadcrumbs-item
              v-if="item.kind === 'crumb'"
              :to="item.crumb.to"
              :data-testid="item.crumb.testId"
              class="text-body-1 text-truncate"
            >
              {{ item.crumb.label }}
            </v-breadcrumbs-item>
            <v-breadcrumbs-item
              v-else
              disabled
              class="text-body-1"
              data-testid="granted-breadcrumb-overflow"
              :title="overflowTitle(item)"
            >
              …
            </v-breadcrumbs-item>
          </template>
        </v-breadcrumbs>
        <router-link v-else :to="topLevelPath" class="nav-title-link d-flex">
          <v-card-title class="page-title text-truncate" data-testid="page-title">{{
            pageTitle
          }}</v-card-title>
        </router-link>

        <v-card elevation="0" class="search-card">
          <v-card-text class="pa-0 bg-surface">
            <v-text-field
              id="nav-search-input"
              v-model="searchQuery"
              rounded
              class="mx-3"
              bg-color="surface-light"
              clearable
              persistent-clear
              variant="solo"
              flat
              prepend-inner-icon="mdi-magnify"
              single-line
              hide-details
              @click:prepend-inner="handleSearch"
              @click:clear="handleSearch"
              @keyup.enter="handleSearch"
            >
              <template #label>
                <span class="text-body-small">Search</span>
              </template>
            </v-text-field>
          </v-card-text>
        </v-card>

        <v-tooltip v-if="route.meta.level === 1" location="top" text="Upload">
          <template #activator="{ props }">
            <v-btn
              v-bind="props"
              icon="mdi-upload"
              :loading="loading"
              @click="uploadStore.triggerFileInput(undefined)"
            />
          </template>
        </v-tooltip>
        <v-menu v-if="route.meta.level === 1" location="bottom end">
          <template #activator="{ props }">
            <v-btn v-bind="props" icon="mdi-account-circle" />
          </template>
          <v-list density="compact" class="pa-1">
            <v-list-item
              prepend-icon="mdi-cog"
              title="Settings"
              data-testid="user-menu-settings"
              @click="modalStore.showUserSettingsModal = true"
            />
            <v-list-item prepend-icon="mdi-logout" title="Log out" @click="handleLogout" />
          </v-list>
        </v-menu>
      </v-toolbar>
      <EditBar v-else />
    </template>
  </GalleryBarTemplate>
</template>

<script setup lang="ts">
import { computed, inject, Ref, ref, watchEffect } from 'vue'
import { LocationQueryValue, useRoute, useRouter, type RouteLocationRaw } from 'vue-router'
import { useCollectionStore } from '@/store/collectionStore'
import { useFilterStore } from '@/store/filterStore'
import { useUploadStore } from '@/store/uploadStore'
import { useAlbumStore } from '@/store/albumStore'
import { useModalStore } from '@/store/modalStore'
import { useSessionStore } from '@/store/sessionStore'
import EditBar from '@/components/NavBar/EditBar.vue'
import GalleryBarTemplate from '@/components/NavBar/GalleryBars/GalleryBarTemplate.vue'
import { leaveView } from '@utils/leaveView'
import { performLogout } from '@utils/logout'
import { grantedSubPath } from '@/script/utils/userShareGroups'
import { drillInSharer, drillInSubPath } from '@/script/utils/drillInSharer'
import { buildGrantorBreadcrumbs, type GrantorBreadcrumb } from '@/script/utils/grantorBreadcrumb'
import {
  breadcrumbDisplayItems,
  type BreadcrumbDisplayItem
} from '@/script/utils/breadcrumbDisplay'
import type { AlbumInfo } from '@type/types'

const showNavPanel = inject('showNavPanel')

const albumStore = useAlbumStore('mainId')
const uploadStore = useUploadStore('mainId')
const filterStore = useFilterStore('mainId')
const modalStore = useModalStore('mainId')

const route = useRoute()
const router = useRouter()
const searchQuery: Ref<LocationQueryValue | LocationQueryValue[] | undefined> = ref(null)
const loading = ref(false)

interface Breadcrumb {
  label: string
  to: RouteLocationRaw
  testId?: string
}

interface BreadcrumbTrail {
  crumbs: Breadcrumb[]
  /** A grantor trail pins the leading two crumbs while shortening. */
  granted: boolean
}

const toBreadcrumb = (crumb: GrantorBreadcrumb): Breadcrumb => ({
  label: crumb.label,
  to: crumb.to,
  testId: crumb.testId
})

/**
 * A granted album reached from a grantor root renders the uniform grantor
 * trail (`My Albums / <username> / <path...>`), derived from the row's
 * grantedBy marker and owner-relative dirPath. Ungranted intermediates link to
 * their drill-in level; granted album segments link to their album view.
 */
const grantedAlbumBreadcrumbs = (info: AlbumInfo): Breadcrumb[] | null => {
  const sharer = info.grantedBy
  if (sharer === undefined || sharer === null || sharer === '') return null
  const subPath = grantedSubPath(info)
  if (subPath === null) return null

  return buildGrantorBreadcrumbs({
    sharer,
    subPath,
    albums: albumStore.albums.values(),
    query: route.query,
    album: info
  }).map(toBreadcrumb)
}

/**
 * The visible album set has not resolved yet. Render a reserved title slot
 * instead of the fallback title or an empty trail; once rows exist the normal
 * trail/fallback logic takes over. A not-fetched store that still holds the
 * previous set (refetch after navigation) resolves a trail immediately.
 */
const albumLoadPending = computed(() => albumStore.albums.size === 0 && !albumStore.fetched)

const breadcrumbTrail = computed<BreadcrumbTrail>(() => {
  if (route.meta.baseName !== 'album') return { crumbs: [], granted: false }

  const albumId = route.params.albumId
  if (typeof albumId !== 'string') return { crumbs: [], granted: false }

  const info = albumStore.albums.get(albumId)
  const grantorTrail = info === undefined ? null : grantedAlbumBreadcrumbs(info)
  if (grantorTrail !== null) return { crumbs: grantorTrail, granted: true }

  const currentUserId = useSessionStore('mainId').profile?.userId ?? null
  const trail: Breadcrumb[] = []
  let isOwnTrail = false
  let isGlobalTrail = false
  let currentId: string | null = albumId

  while (currentId !== null) {
    const row = albumStore.albums.get(currentId)
    if (!row) break
    const parentId = row.parentAlbumId ?? null
    // The caller's own personal root carries the username, mirroring the
    // grantor trail (`My Albums / <username> / …`) below the view crumb.
    const isOwnRoot =
      row.root === 'personal' &&
      parentId === null &&
      row.owner !== null &&
      row.owner === currentUserId
    if (isOwnRoot) isOwnTrail = true
    if (row.root === 'global' && parentId === null) isGlobalTrail = true
    trail.unshift({
      label: isOwnRoot ? (row.owner ?? row.displayName) : row.displayName,
      to: { name: 'album', params: { albumId: currentId } }
    })
    currentId = parentId
  }

  // Own and global albums keep their existing shortened trail. The view crumb
  // (owned or global home) prefixes the result like the grantor trail's pinned
  // head; a walk broken by a missing row gets no prefix.
  const shortened = trail.length > 4 ? trail.slice(trail.length - 4) : trail
  if (isOwnTrail) shortened.unshift({ label: 'My Albums', to: '/my-albums' })
  else if (isGlobalTrail) shortened.unshift({ label: 'Albums', to: '/albums' })

  return { crumbs: shortened, granted: false }
})

const breadcrumbItems = computed<BreadcrumbDisplayItem<Breadcrumb>[]>(() => {
  const { crumbs, granted } = breadcrumbTrail.value
  if (!granted) return crumbs.map((crumb) => ({ kind: 'crumb' as const, crumb }))
  return breadcrumbDisplayItems(crumbs, { head: 2 })
})

/**
 * The sharer drill-in has no album of its own, so the toolbar renders the
 * grantor trail in place of a plain page title. It is derived from the route
 * and the already-authorized granted rows, with the same targets and collapse
 * rule as the album-view trail.
 */
const drillInTrail = computed<Breadcrumb[] | null>(() => {
  const sharer = drillInSharer(route)
  if (sharer === null) return null
  return buildGrantorBreadcrumbs({
    sharer,
    subPath: drillInSubPath(route),
    albums: albumStore.albums.values(),
    query: route.query
  }).map(toBreadcrumb)
})

const drillInBreadcrumbItems = computed<BreadcrumbDisplayItem<Breadcrumb>[]>(() =>
  breadcrumbDisplayItems(drillInTrail.value ?? [], { head: 2 })
)

const breadcrumbKey = (item: BreadcrumbDisplayItem<Breadcrumb>, index: number): string =>
  item.kind === 'crumb'
    ? (item.crumb.testId ?? `${item.crumb.label}-${index}`)
    : `overflow-${index}`

const overflowTitle = (item: BreadcrumbDisplayItem<Breadcrumb>): string =>
  item.kind === 'overflow' ? item.hidden.map((crumb) => crumb.label).join(' / ') : ''

// The album detail view lives under either home: lead back to the owning
// root listing (My Albums for personal albums, Albums for global ones).
const albumHomeLink = computed(() => {
  const albumId = route.params.albumId
  let id: string | null = typeof albumId === 'string' ? albumId : null
  while (id !== null) {
    const info = albumStore.albums.get(id)
    if (!info) break
    if (info.root === 'personal') {
      // A granted album belongs to the sharer's drill-in, not the top-level
      // roots grid; lead back to that scoped listing.
      if (info.grantedBy != null) {
        return { to: `/my-albums/${info.grantedBy}`, title: 'My Albums' }
      }
      return { to: '/my-albums', title: 'My Albums' }
    }
    if (info.root === 'global') return { to: '/albums', title: 'Albums' }
    id = info.parentAlbumId ?? null
  }
  return { to: '/albums', title: 'Albums' }
})

const baseTitleMap: Record<string, string> = {
  timeline: 'Timeline',
  trashed: 'Trash',
  albums: 'Albums',
  'my-albums': 'My Albums',
  album: 'Album',
  tags: 'Tags',
  config: 'Admin'
}

const pageTitle = computed(() => {
  const baseName = route.meta.baseName
  if (typeof baseName !== 'string') return ''
  if (baseName === 'album') {
    const albumId = route.params.albumId
    if (typeof albumId !== 'string') return 'Album'
    const info = albumStore.albums.get(albumId)
    return info?.displayName ?? 'Album'
  }
  return baseTitleMap[baseName] ?? baseName
})

const topLevelPath = computed(() => {
  const baseName = route.meta.baseName
  if (typeof baseName !== 'string') return '/'
  return baseName === 'album' ? '/albums' : `/${baseName}`
})

const handleSearch = async () => {
  filterStore.searchString = searchQuery.value

  const nextQuery = { ...route.query }
  const v = searchQuery.value
  if (v === null || v === undefined || v === '') {
    delete nextQuery.search
  } else {
    nextQuery.search = v
  }

  await router.replace({
    path: route.path,
    query: nextQuery
  })
}

const handleLogout = async () => {
  await performLogout((location) => router.push(location))
}

watchEffect(() => {
  searchQuery.value = filterStore.searchString
})

const collectionStore = useCollectionStore('mainId')
</script>

<style scoped>
.page-title {
  flex: 0 1 auto;
  min-width: 100px;
  font-size: 1.125rem;
  font-weight: 500;
  line-height: 1.175;
  letter-spacing: 0.0073529412em;
}

.nav-title-link {
  color: inherit;
  text-decoration: none;
}

.search-card {
  flex: 1 1 auto;
}

.v-breadcrumbs-item:not(.v-breadcrumbs-item--disabled) {
  cursor: pointer;
}

.v-breadcrumbs-item {
  max-width: 16rem;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.v-breadcrumbs-item:not(.v-breadcrumbs-item--disabled):hover {
  color: rgb(var(--v-theme-primary));
  text-decoration: underline;
}
</style>
