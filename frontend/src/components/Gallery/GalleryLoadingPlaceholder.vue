<template>
  <!-- Zero-height sticky slot: the skeleton stays pinned to the viewport top
       at every scroll position, while the Buffer's own coordinate system
       changes between the pre-prefetch and initialized layouts. -->
  <div
    class="gallery-loading-placeholder position-sticky w-100"
    style="top: 0; height: 0; z-index: 4"
  >
    <BufferPlaceholder
      data-testid="gallery-loading-placeholder"
      aria-hidden="true"
      :top-pixel="0"
      :modify-top-pixel="false"
    />
  </div>
</template>

<script setup lang="ts">
import BufferPlaceholder from '@/components/Buffer/BufferPlaceholder.vue'
</script>
