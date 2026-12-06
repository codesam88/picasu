<template>
  <PageTemplate>
    <template #content>
      <div class="d-flex flex-column h-100">
        <GalleryMain
          v-if="sharer === null"
          :key="'roots'"
          class="flex-grow-1 min-h-0"
          :basic-string="basicString"
          :include-personal="true"
        >
          <template #grid-header>
            <VirtualGrantorRoots />
          </template>
        </GalleryMain>
        <GrantedAlbumHierarchy v-else :key="sharer" class="flex-grow-1 min-h-0" :sharer="sharer" />
      </div>
    </template>
  </PageTemplate>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import GalleryMain from '@/components/Gallery/GalleryMain.vue'
import GrantedAlbumHierarchy from '@/components/Gallery/GrantedAlbumHierarchy.vue'
import VirtualGrantorRoots from '@/components/Gallery/VirtualGrantorRoots.vue'
import { drillInSharer } from '@/script/utils/drillInSharer'
import PageTemplate from './PageLayout/PageTemplate.vue'

const route = useRoute()

// The sharer-scoped drill-in lists the granted subtree without the roots
// selector; the top-level view lists roots plus one virtual entry per grantor.
const sharer = computed<string | null>(() => drillInSharer(route))

const basicString = computed(() =>
  sharer.value === null
    ? 'and(type:"album", trashed:false, root_album:true)'
    : 'and(type:"album", trashed:false)'
)
</script>
