<template>
  <PageTemplate>
    <template #content>
      <GalleryMain :basic-string="basicString" :include-personal="false" />
    </template>
  </PageTemplate>
</template>

<script setup lang="ts">
import GalleryMain from '@/components/Gallery/GalleryMain.vue'
import PageTemplate from './PageLayout/PageTemplate.vue'
// The global root is presentation-only (no album record), so list its
// direct children via the synthetic root id, resolved authoritatively by
// the backend regardless of stored path forms or root-record existence.
const basicString = 'and(type:"album", trashed:false, parent_album:"root:shared")'
</script>
