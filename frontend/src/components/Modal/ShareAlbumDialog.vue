<template>
  <BaseModal id="share-album-dialog" v-model="open" title="Share album" width="520" hide-close>
    <div class="text-body-1 font-weight-medium mb-1">{{ albumName }}</div>
    <div class="text-body-2 text-medium-emphasis mb-4">Choose how this album is shared.</div>

    <v-row dense>
      <v-col cols="12" sm="6">
        <v-card variant="tonal" class="pa-3 h-100 d-flex flex-column">
          <div class="d-flex align-center ga-2 mb-1">
            <v-icon>mdi-account-multiple</v-icon>
            <span class="font-weight-medium">User Share</span>
          </div>
          <div class="text-body-2 text-medium-emphasis flex-grow-1 mb-3">
            Give another user read-only access to this album.
          </div>
          <v-tooltip location="top" :text="option.reason ?? ''" :disabled="option.enabled">
            <template #activator="{ props }">
              <span v-bind="props">
                <v-btn
                  color="primary"
                  variant="flat"
                  block
                  data-testid="share-album-user-share"
                  :disabled="!option.enabled"
                  @click="chooseUserShare"
                >
                  User Share
                </v-btn>
              </span>
            </template>
          </v-tooltip>
          <div
            v-if="!option.enabled"
            class="text-caption text-error mt-2"
            data-testid="user-share-disabled-reason"
          >
            {{ option.reason }}
          </div>
        </v-card>
      </v-col>

      <v-col cols="12" sm="6">
        <v-card variant="tonal" class="pa-3 h-100 d-flex flex-column">
          <div class="d-flex align-center ga-2 mb-1">
            <v-icon>mdi-link-variant</v-icon>
            <span class="font-weight-medium">Public Share</span>
          </div>
          <div class="text-body-2 text-medium-emphasis flex-grow-1 mb-3">
            Mint a bearer link with optional password and expiry.
          </div>
          <v-btn
            color="primary"
            variant="flat"
            block
            data-testid="share-album-public-share"
            @click="choosePublicShare"
          >
            Public Share
          </v-btn>
        </v-card>
      </v-col>
    </v-row>

    <template #actions>
      <v-btn variant="text" data-testid="share-album-cancel" @click="open = false">Cancel</v-btn>
    </template>
  </BaseModal>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import BaseModal from '@/components/Modal/BaseModal.vue'
import { useModalStore } from '@/store/modalStore'
import { useAlbumStore } from '@/store/albumStore'
import { useCurrentUser } from '@/script/utils/currentUser'
import { albumUserShareOption } from '@/script/utils/albumShareOptions'

const modalStore = useModalStore('mainId')
const albumStore = useAlbumStore('mainId')
const me = useCurrentUser()

const open = computed({
  get: () => modalStore.showShareAlbumOptions,
  set: (value: boolean) => {
    modalStore.showShareAlbumOptions = value
  }
})

const album = computed(() =>
  modalStore.shareAlbumId === null ? null : (albumStore.albums.get(modalStore.shareAlbumId) ?? null)
)
const albumName = computed(() => album.value?.displayName ?? 'Album')
const option = computed(() => albumUserShareOption(album.value, me.value?.id ?? null))

const chooseUserShare = () => {
  if (!option.value.enabled) return
  modalStore.showShareAlbumOptions = false
  modalStore.showUserShareModal = true
}

const choosePublicShare = () => {
  modalStore.showShareAlbumOptions = false
  modalStore.showShareModal = true
}
</script>
