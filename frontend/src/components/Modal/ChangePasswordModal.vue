<template>
  <BaseModal id="change-password-modal" v-model="show" title="Change Password" width="500">
    <ChangePassword />
  </BaseModal>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import BaseModal from '@/components/Modal/BaseModal.vue'
import ChangePassword from '@/components/Page/Config/ChangePassword.vue'
import { useModalStore } from '@/store/modalStore'

const modalStore = useModalStore('mainId')

const show = computed({
  get: () => modalStore.showChangePasswordModal,
  set: (val) => {
    modalStore.showChangePasswordModal = val
  }
})
</script>
