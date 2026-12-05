<template>
  <div v-if="roots.length > 0" class="virtual-grantor-roots px-2 pt-2">
    <div class="d-flex flex-wrap ga-2">
      <v-card
        v-for="root in roots"
        :key="root.sharer"
        class="virtual-grantor-card"
        :data-testid="`virtual-root-${root.sharer}`"
        variant="outlined"
        rounded="lg"
        link
        role="button"
        tabindex="0"
        @click="open(root.sharer)"
        @keydown.enter.prevent="open(root.sharer)"
        @keydown.space.prevent="open(root.sharer)"
      >
        <v-card-item>
          <template #prepend>
            <v-icon size="32" color="primary">mdi-folder-account-outline</v-icon>
          </template>
          <v-card-title class="text-body-1">{{ root.sharer }}</v-card-title>
          <v-card-subtitle>{{ root.subtitle }}</v-card-subtitle>
        </v-card-item>
      </v-card>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { useAlbumStore } from '@/store/albumStore'
import { grantorEntries, isVirtualGrantorRoot } from '@/script/utils/userShareGroups'

interface GrantorRoot {
  sharer: string
  subtitle: string
}

const router = useRouter()
const albumStore = useAlbumStore('mainId')

// Virtual rows carry no tree record, so they cannot be grid items; render one
// card per server-emitted virtual root. The rows exist only for sharers with an
// album-scoped grant, so a real grantor root never coexists with one (server
// dedup); keep the guard so a stale response cannot render two cards.
const roots = computed<GrantorRoot[]>(() => {
  const realRootPaths = new Set(
    [...albumStore.albums.values()]
      .filter((album) => !isVirtualGrantorRoot(album))
      .map((album) => album.dirPath ?? '')
  )
  return [...albumStore.albums.values()]
    .filter(isVirtualGrantorRoot)
    .map((album) => {
      const sharer = album.grantedBy ?? album.owner ?? ''
      if (sharer === '' || realRootPaths.has(sharer)) return null
      const entries = grantorEntries(albumStore.albums.values(), sharer)
      if (entries.length === 0) return null
      const subtitle =
        entries.length === 1 && entries[0] !== undefined
          ? entries[0].subPath
          : `${entries.length} shared albums`
      return { sharer, subtitle }
    })
    .filter((root): root is GrantorRoot => root !== null)
    .sort((a, b) => a.sharer.localeCompare(b.sharer))
})

const open = (sharer: string): void => {
  void router.push({ name: 'myAlbumsSharer', params: { sharer } })
}
</script>

<style scoped>
.virtual-grantor-card {
  width: 190px;
  cursor: pointer;
}
</style>
