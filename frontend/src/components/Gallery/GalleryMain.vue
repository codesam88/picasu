<template>
  <Gallery
    class="w-100 h-100"
    isolation-id="mainId"
    :basic-string="props.basicString"
    :search-string="searchString"
    :include-personal="props.includePersonal"
    :body-mode="props.bodyMode"
  >
    <template v-if="$slots['grid-header']" #grid-header>
      <slot name="grid-header" />
    </template>
    <template v-if="$slots.body" #body>
      <slot name="body" />
    </template>
  </Gallery>
</template>

<script setup lang="ts">
import { onBeforeMount, ref } from 'vue'
import Gallery from './Gallery.vue'
import { LocationQueryValue, useRoute } from 'vue-router'

const route = useRoute()
const searchString = ref<LocationQueryValue | LocationQueryValue[] | undefined>(null)

const props = defineProps<{
  basicString: string | null
  includePersonal?: boolean
  bodyMode?: 'grid' | 'custom'
}>()

defineSlots<{
  'grid-header'?: () => unknown
  body?: () => unknown
}>()

onBeforeMount(() => {
  searchString.value = route.query.search
})
</script>
