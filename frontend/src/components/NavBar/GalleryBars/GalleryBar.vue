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
          <router-link :to="albumHomeLink.to" class="nav-title-link d-flex">
            <v-card-title class="page-title">{{ albumHomeLink.title }}</v-card-title>
          </router-link>
          <v-breadcrumbs v-if="breadcrumbs.length > 0" class="pa-0" density="compact">
            <template v-for="crumb in breadcrumbs" :key="crumb.id">
              <v-breadcrumbs-divider class="mx-1">/</v-breadcrumbs-divider>
              <v-breadcrumbs-item
                :to="{ name: 'album', params: { albumId: crumb.id } }"
                class="text-body-1"
              >
                {{ crumb.name }}
              </v-breadcrumbs-item>
            </template>
          </v-breadcrumbs>
        </template>
        <router-link v-else :to="topLevelPath" class="nav-title-link d-flex">
          <v-card-title class="page-title text-truncate">{{ pageTitle }}</v-card-title>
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
import { LocationQueryValue, useRoute, useRouter } from 'vue-router'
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
  name: string
  id: string
}

const breadcrumbs = computed<Breadcrumb[]>(() => {
  if (route.meta.baseName !== 'album') return []

  const albumId = route.params.albumId
  if (typeof albumId !== 'string') return []

  const currentUserId = useSessionStore('mainId').profile?.userId ?? null
  const trail: Breadcrumb[] = []
  let currentId: string | null = albumId

  while (currentId !== null) {
    const info = albumStore.albums.get(currentId)
    if (!info) break
    // The caller's own personal root renders as "My Albums", matching the
    // picker and the My Albums view, instead of the raw username.
    const isOwnRoot =
      info.root === 'personal' &&
      (info.parentAlbumId ?? null) === null &&
      info.owner !== null &&
      info.owner === currentUserId
    trail.unshift({ name: isOwnRoot ? 'My Albums' : info.displayName, id: currentId })
    currentId = info.parentAlbumId ?? null
  }

  if (trail.length > 4) {
    return trail.slice(trail.length - 4)
  }

  return trail
})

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
  shares: 'Shares',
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
  const sharer = route.params.sharer
  if (baseName === 'my-albums' && typeof sharer === 'string' && sharer !== '') {
    return sharer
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

.v-breadcrumbs-item:not(.v-breadcrumbs-item--disabled):hover {
  color: rgb(var(--v-theme-primary));
  text-decoration: underline;
}
</style>
