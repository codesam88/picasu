<template>
  <BaseModal id="create-user-share-modal" v-model="open" title="User Share" width="520">
    <div class="text-body-2 mb-3">
      Share <strong>{{ albumName }}</strong> with another user. Access is read-only.
    </div>

    <v-autocomplete
      v-model="recipient"
      :items="recipientOptions"
      label="Share with (user ID)"
      variant="outlined"
      density="comfortable"
      hide-details
      auto-select-first
      clearable
      data-testid="user-share-dialog-recipient"
    ></v-autocomplete>

    <template #actions>
      <v-btn variant="text" data-testid="user-share-dialog-cancel" @click="open = false">
        Cancel
      </v-btn>
      <v-btn
        color="primary"
        variant="flat"
        :disabled="!canSubmit"
        :loading="saving"
        data-testid="user-share-dialog-submit"
        @click="submit"
      >
        Share
      </v-btn>
    </template>
  </BaseModal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import BaseModal from '@/components/Modal/BaseModal.vue'
import { useModalStore } from '@/store/modalStore'
import { useAlbumStore } from '@/store/albumStore'
import { useMessageStore } from '@/store/messageStore'
import { useCurrentUser } from '@/script/utils/currentUser'
import { listUserIds } from '@/api/users'
import { createUserShare } from '@/api/userShares'
import axios from 'axios'
import { errorDisplay } from '@/script/utils/errorDisplay'

const modalStore = useModalStore('mainId')
const albumStore = useAlbumStore('mainId')
const messageStore = useMessageStore('mainId')
const me = useCurrentUser()

const open = computed({
  get: () => modalStore.showUserShareModal,
  set: (value: boolean) => {
    modalStore.showUserShareModal = value
  }
})

const albumId = computed(() => modalStore.shareAlbumId)
const albumName = computed(() =>
  albumId.value === null ? 'Album' : (albumStore.albums.get(albumId.value)?.displayName ?? 'Album')
)

const recipient = ref<string | null>('')
const recipientOptions = ref<string[]>([])
const saving = ref(false)

const canSubmit = computed(
  () =>
    !saving.value &&
    (recipient.value ?? '').trim() !== '' &&
    recipientOptions.value.includes((recipient.value ?? '').trim())
)

const loadRecipients = async () => {
  const meId = me.value?.id
  recipientOptions.value = (await listUserIds()).filter((id) => id !== meId)
}

watch(
  open,
  (isOpen) => {
    if (!isOpen) return
    recipient.value = ''
    void loadRecipients()
  },
  { immediate: true }
)

const submit = async () => {
  const target = (recipient.value ?? '').trim()
  if (albumId.value === null || target === '') return
  if (!recipientOptions.value.includes(target)) {
    messageStore.error('Select a user from the list.')
    return
  }
  saving.value = true
  try {
    await createUserShare(target, { type: 'album', albumId: albumId.value })
    messageStore.success(`Shared with ${target}`)
    open.value = false
  } catch (error: unknown) {
    if (!axios.isAxiosError(error) || error.response === undefined) {
      messageStore.error(errorDisplay(error))
    }
  } finally {
    saving.value = false
  }
}
</script>
