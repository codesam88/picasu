<template>
  <PageTemplate>
    <template #content>
      <div class="d-flex flex-column h-100">
        <VirtualGrantorRoots v-if="sharer === null" class="flex-grow-0 flex-shrink-0" />
        <GalleryMain
          :key="sharer ?? 'roots'"
          class="flex-grow-1 min-h-0"
          :basic-string="basicString"
          :include-personal="true"
        />
      </div>
    </template>
  </PageTemplate>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import GalleryMain from '@/components/Gallery/GalleryMain.vue'
import VirtualGrantorRoots from '@/components/Gallery/VirtualGrantorRoots.vue'
import PageTemplate from './PageLayout/PageTemplate.vue'

const route = useRoute()

// The sharer-scoped drill-in lists the granted subtree without the roots
// selector; the top-level view lists roots plus one virtual entry per grantor.
const sharer = computed<string | null>(() => {
  const value = route.params.sharer
  return typeof value === 'string' && value !== '' ? value : null
})

const basicString = computed(() =>
  sharer.value === null
    ? 'and(type:"album", trashed:false, root_album:true)'
    : 'and(type:"album", trashed:false)'
)
</script>
