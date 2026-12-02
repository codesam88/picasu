<template>
  <AlbumPicker v-model="open" v-bind="$attrs" />
</template>

<script setup lang="ts">
import { ref, watch } from 'vue'
import AlbumPicker from '@/components/Modal/AlbumPicker.vue'
import { useModalStore } from '@/store/modalStore'

const modalStore = useModalStore('mainId')
const open = ref(true)

watch(open, (val) => {
  if (!val) modalStore.showAssignAlbumModal = false
})
</script>
