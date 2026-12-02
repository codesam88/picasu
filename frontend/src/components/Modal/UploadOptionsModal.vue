<template>
  <BaseModal
    id="upload-options-modal"
    v-model="modalStore.showUploadOptionsModal"
    title="Upload Options"
    width="500"
    content-class="pa-2"
  >
    <v-list lines="two" class="bg-transparent pa-0">
      <v-list-item v-for="(file, i) in uploadStore.pendingFiles" :key="`${file.name}-${i}`">
        <template #prepend>
          <v-icon icon="mdi-file-image" class="mr-2" />
        </template>
        <v-list-item-title class="text-truncate">{{ file.name }}</v-list-item-title>
        <v-list-item-subtitle>{{ formatBytes(file.size) }}</v-list-item-subtitle>
      </v-list-item>
      <v-list-item v-if="uploadStore.pendingFiles.length === 0" class="text-medium-emphasis">
        No files selected.
      </v-list-item>
    </v-list>

    <AlbumPicker
      v-model="showTargetPicker"
      title="Select Album"
      action="Select"
      conflict-mode="hidden"
      mode="select"
      @select="onTargetSelected"
    />

    <template #actions>
      <div class="upload-options-footer">
        <v-list-item
          class="px-0"
          density="compact"
          title="Target album"
          subtitle="Optional: choose an album instead of the upload folder"
        >
          <template #append>
            <v-btn variant="tonal" size="small" @click="showTargetPicker = true">Browse</v-btn>
          </template>
        </v-list-item>

        <div class="upload-options-buttons">
          <v-spacer />
          <v-btn variant="text" @click="uploadStore.cancelUploadOptions()">Cancel</v-btn>
          <v-btn
            variant="tonal"
            color="primary"
            :disabled="uploadStore.pendingFiles.length === 0"
            @click="confirmUpload"
          >
            Upload
          </v-btn>
        </div>
      </div>
    </template>
  </BaseModal>
</template>

<script setup lang="ts">
/**
 * Pre-upload confirmation dialog: shows the picked files and their target
 * album before the upload starts. Rendered by App.vue when
 * `modalStore.showUploadOptionsModal` is set (via `uploadStore.prepareUpload`).
 * Filename policy (auto-rename vs reject) is a global server setting now.
 */
import BaseModal from './BaseModal.vue'
import AlbumPicker from './AlbumPicker.vue'
import { useModalStore } from '@/store/modalStore'
import { useUploadStore } from '@/store/uploadStore'
import { formatBytes } from '@/script/utils/formatBytes'
import { ref } from 'vue'

const uploadStore = useUploadStore('mainId')
const modalStore = useModalStore('mainId')
const showTargetPicker = ref(false)

function onTargetSelected(selectedAlbumId: string | null): void {
  uploadStore.pendingAlbumId = selectedAlbumId ?? undefined
}

async function confirmUpload(): Promise<void> {
  await uploadStore.confirmUpload()
}
</script>

<style scoped>
/* Footer holds the settings + buttons below the scrollable file list. */
.upload-options-footer {
  display: flex;
  flex-direction: column;
  width: 100%;
}

.upload-options-buttons {
  display: flex;
  align-items: center;
  width: 100%;
}
</style>
