<template>
  <BaseModal id="user-settings-modal" v-model="show" title="Settings" width="900">
    <template #header>
      <v-toolbar color="transparent" density="compact">
        <v-toolbar-title>{{ headerTitle }}</v-toolbar-title>

        <template #append>
          <v-chip
            v-if="currentUser != null"
            :color="currentUser?.isAdmin ? 'primary' : 'default'"
            density="compact"
            class="mr-2"
          >
            {{ currentUser?.isAdmin ? 'Admin' : 'Standard' }}
          </v-chip>
          <v-btn
            data-testid="modal-close"
            icon="mdi-close"
            variant="text"
            density="comfortable"
            @click="show = false"
          />
        </template>
      </v-toolbar>
    </template>

    <v-tabs v-model="activeTab" color="primary" density="compact">
      <v-tab value="frontend">Frontend</v-tab>
      <v-tab value="user-shares">User Shares</v-tab>
      <v-tab value="public-shares">Public Shares</v-tab>
    </v-tabs>

    <v-tabs-window v-model="activeTab">
      <v-tabs-window-item value="frontend">
        <FrontendConfig />
      </v-tabs-window-item>
      <v-tabs-window-item value="user-shares">
        <UserSharesPanel />
      </v-tabs-window-item>
      <v-tabs-window-item value="public-shares">
        <PublicSharesPanel />
      </v-tabs-window-item>
    </v-tabs-window>

    <v-divider class="my-2" />
    <ChangePassword />
  </BaseModal>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { useModalStore } from '@/store/modalStore'
import BaseModal from '@/components/Modal/BaseModal.vue'
import FrontendConfig from '@/components/Page/Config/FrontendConfig.vue'
import UserSharesPanel from '@/components/Page/Config/UserSharesPanel.vue'
import PublicSharesPanel from '@/components/Page/Config/PublicSharesPanel.vue'
import ChangePassword from '@/components/Page/Config/ChangePassword.vue'
import { useCurrentUser } from '@/script/utils/currentUser'

const modalStore = useModalStore('mainId')

const show = computed({
  get: () => modalStore.showUserSettingsModal,
  set: (val) => {
    modalStore.showUserSettingsModal = val
  }
})

const activeTab = ref<'frontend' | 'user-shares' | 'public-shares'>('frontend')

// Read-only identity decoded from the session cookie; null when signed out
// or on a share token — the header falls back to the generic title.
const currentUser = useCurrentUser()

const headerTitle = computed(() => {
  const id = currentUser.value?.id ?? ''
  return id !== '' ? `Settings — ${id}` : 'Settings'
})
</script>
