<template>
  <v-list-item prepend-icon="mdi-folder-move" value="assign-album" @click="openModal">
    <v-list-item-title class="wrap">{{ label }}</v-list-item-title>
  </v-list-item>
</template>
<script setup lang="ts">
import { useModalStore } from '@/store/modalStore'

const props = withDefaults(
  defineProps<{
    label?: string
    title?: string
    action?: string
    conflictMode?: 'shown' | 'hidden'
  }>(),
  { label: 'Assign Album', title: 'Assign Album', action: 'Move', conflictMode: 'shown' }
)

const modalStore = useModalStore('mainId')

function openModal() {
  modalStore.assignAlbumBatch = false
  modalStore.assignAlbumTitle = props.title
  modalStore.assignAlbumAction = props.action
  modalStore.assignAlbumConflictMode = props.conflictMode
  modalStore.showAssignAlbumModal = true
}
</script>
