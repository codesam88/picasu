<template>
  <div v-if="groups.length > 0" class="mt-6">
    <div class="text-h6 px-4 mb-1">Shared with me</div>
    <div v-for="group in groups" :key="group.sharer" class="mb-2">
      <div class="text-subtitle-1 px-4" :data-testid="`shared-with-${group.sharer}`">
        {{ group.sharer }}
      </div>
      <v-list density="compact">
        <v-list-item
          v-for="entry in group.albums"
          :key="entry.album.albumId"
          :title="entry.album.displayName"
          :subtitle="entry.parent ?? undefined"
          prepend-icon="mdi-folder-outline"
          :to="{ name: 'album', params: { albumId: entry.album.albumId } }"
          :data-testid="`shared-album-${entry.album.albumId}`"
        />
      </v-list>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useAlbumStore } from '@/store/albumStore'
import { groupSharedSubAlbums } from '@/script/utils/userShareGroups'

// Entry points for album-scoped user shares: the main grid above lists root
// albums only, so a granted sub-album would otherwise be undiscoverable.
// Root grants are excluded here — the sharer's root album already shows in
// the grid. The album list comes from `albumStore`, populated by the gallery
// prefetch on this page, so no separate fetch is needed.
const albumStore = useAlbumStore('mainId')
const groups = computed(() => groupSharedSubAlbums(albumStore.albums.values()))
</script>
