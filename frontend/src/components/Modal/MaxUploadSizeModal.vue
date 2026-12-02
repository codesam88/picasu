<template>
  <BaseModal
    id="max-upload-size-modal"
    v-model="open"
    title="Max Upload Size"
    width="480"
    content-class="pa-4"
  >
    <p class="text-body-2 mb-3">
      Maximum size for a single file upload. Whole megabytes only; MB and MiB are treated the same.
    </p>

    <v-text-field
      v-model="draft"
      label="Size in MB"
      density="compact"
      variant="outlined"
      placeholder="100"
      suffix="MB"
      hint="Whole MB, at least 1 (e.g. 100, 500, 1024)"
      persistent-hint
      :error-messages="error"
      @update:model-value="error = null"
      @keyup.enter="confirm"
    ></v-text-field>

    <v-alert type="warning" variant="tonal" density="compact" class="mt-3">
      Takes effect after a server restart — the limit is applied when the server boots.
    </v-alert>

    <template #actions>
      <v-spacer />
      <v-btn variant="text" @click="close">Cancel</v-btn>
      <v-btn
        color="primary"
        variant="flat"
        prepend-icon="mdi-content-save"
        class="text-none font-weight-medium"
        :loading="saving"
        :disabled="!canSave"
        @click="confirm"
      >
        Save
      </v-btn>
    </template>
  </BaseModal>
</template>

<script setup lang="ts">
/**
 * Second-level dialog for the max-upload-size setting: whole-MB entry,
 * converted to bytes (MiB) for the API. Explains the restart requirement and
 * blocks confirming while the input is invalid; cancel submits nothing.
 */
import { computed, ref, watch } from 'vue'
import BaseModal from './BaseModal.vue'

const open = defineModel<boolean>({ required: true })

const props = defineProps<{
  currentBytes: number
  saving: boolean
  serverError: string | null
}>()

const emit = defineEmits<{
  confirm: [bytes: number]
}>()

const draft = ref(String(Math.round(props.currentBytes / (1024 * 1024))))
const error = ref<string | null>(null)

watch(open, (isOpen) => {
  if (isOpen) {
    draft.value = String(Math.round(props.currentBytes / (1024 * 1024)))
    error.value = props.serverError
  }
})

watch(
  () => props.serverError,
  (serverError) => {
    if (serverError !== null) error.value = serverError
  }
)

const canSave = computed(() => draft.value.trim().length > 0 && !props.saving)

function validate(value: string): string | null {
  const trimmed = value.trim()
  if (trimmed === '') return 'Enter a size in MB, e.g. 100'
  if (!/^\d+$/.test(trimmed)) return 'Whole MB only, e.g. 100'
  if (Number(trimmed) < 1) return 'At least 1 MB'
  return null
}

function close(): void {
  open.value = false
}

function confirm(): void {
  const problem = validate(draft.value)
  if (problem !== null) {
    error.value = problem
    return
  }
  error.value = null
  emit('confirm', Number(draft.value.trim()) * 1024 * 1024)
}
</script>
