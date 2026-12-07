<template>
  <BufferPlaceholder
    class="gallery-loading-placeholder"
    data-testid="gallery-loading-placeholder"
    aria-hidden="true"
    :top-pixel="topPixel"
    :modify-top-pixel="false"
  />
</template>

<script setup lang="ts">
import BufferPlaceholder from '@/components/Buffer/BufferPlaceholder.vue'

withDefaults(
  defineProps<{
    /** Virtual grid position to cover; the current scroll offset while refetching. */
    topPixel?: number
  }>(),
  { topPixel: 0 }
)
</script>
