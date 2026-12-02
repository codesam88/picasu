<template>
  <v-dialog
    :id="id"
    v-model="internalValue"
    :max-width="width"
    :z-index="zIndex"
    variant="flat"
    persistent
    :scrollable="scrollable"
    :fullscreen="fullscreen"
    :transition="transition"
  >
    <v-card rounded="lg" class="d-flex flex-column" elevation="12" :style="cardStyle">
      <slot name="header">
        <v-toolbar color="transparent" density="compact">
          <v-toolbar-title>
            {{ title }}
          </v-toolbar-title>

          <template #append>
            <v-tooltip v-if="!hideClose" location="top" text="Close">
              <template #activator="{ props: btnProps }">
                <v-btn
                  v-bind="btnProps"
                  data-testid="modal-close"
                  icon="mdi-close"
                  variant="text"
                  density="comfortable"
                  :disabled="loading"
                  @click="internalValue = false"
                />
              </template>
            </v-tooltip>
          </template>
        </v-toolbar>
      </slot>

      <v-progress-linear
        v-if="loading"
        indeterminate
        color="primary"
        height="2"
      ></v-progress-linear>
      <v-divider v-else class="border-opacity-25"></v-divider>

      <v-card-text :class="['custom-scrollbar', contentClass]">
        <slot></slot>
      </v-card-text>

      <template v-if="$slots.actions">
        <v-card-actions>
          <slot name="actions"></slot>
        </v-card-actions>
      </template>
    </v-card>
  </v-dialog>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, watch } from 'vue'

import { openModals, stackState } from './baseModalStack'

const props = defineProps({
  modelValue: { type: Boolean, required: true },
  title: { type: String, default: '' },
  width: { type: [String, Number], default: 450 },
  height: { type: [String, Number], default: undefined },
  scrollable: { type: Boolean, default: true },
  zIndex: { type: [String, Number], default: undefined },
  /** External control of inner padding. Default: 'pa-4' (Standard) */
  contentClass: { type: String, default: 'pa-4' },
  loading: { type: Boolean, default: false },
  hideClose: { type: Boolean, default: false },
  fullscreen: { type: Boolean, default: false },
  transition: { type: String, default: 'dialog-transition' },
  id: { type: String, default: undefined }
})

const emit = defineEmits(['update:modelValue'])

defineSlots<{
  header?: () => unknown
  default?: () => unknown
  actions?: () => unknown
}>()

const internalValue = computed({
  get: () => props.modelValue,
  set: (val) => {
    emit('update:modelValue', val)
  }
})

const cardStyle = computed(() =>
  props.height === undefined
    ? undefined
    : {
        height: props.height,
        maxHeight: props.height,
        '--v-card-height': props.height
      }
)

const modalId = Symbol(`BaseModal-${Math.random().toString(36).slice(2, 8)}`)

const parsedZIndex = computed(() => {
  const z = props.zIndex
  const n = Number(z ?? 0)
  return Number.isFinite(n) ? n : 0
})

function isTopmostOpen(): boolean {
  const entry = openModals.get(modalId)
  if (!entry) return false
  let topSeq = -1
  let topZ = -Infinity
  for (const e of openModals.values()) {
    if (e.zIndex > topZ || (e.zIndex === topZ && e.seq > topSeq)) {
      topZ = e.zIndex
      topSeq = e.seq
    }
  }
  return entry.seq === topSeq && entry.zIndex === topZ
}

function trackOpenState(isOpen: boolean) {
  if (isOpen) {
    if (!openModals.has(modalId)) {
      stackState.counter += 1
      openModals.set(modalId, { seq: stackState.counter, zIndex: parsedZIndex.value })
    } else {
      const entry = openModals.get(modalId)
      if (entry !== undefined) entry.zIndex = parsedZIndex.value
    }
  } else {
    openModals.delete(modalId)
  }
}

// An open dialog owns Escape: close it unless a close is disallowed, and stop
// the event from reaching the page-level handlers in PageTemplate/ViewPage so
// they do not also exit edit mode or navigate back. Listening in the capture
// phase is what makes stopPropagation effective against those window-level
// bubble listeners. While loading or with `hideClose`, the dialog stays open
// but still swallows Escape, otherwise those same page handlers would close
// the store-tracked dialog behind the guard.
//
// Only the topmost open dialog reacts: nested dialogs (e.g. the new-folder
// prompt inside AlbumPicker, or AlbumPicker inside UploadOptionsModal) register
// a later/higher open sequence, so a parent dialog ignores Escape while a child
// is open instead of closing itself and killing both.
const handleKeydown = (event: KeyboardEvent) => {
  if (event.key !== 'Escape' || !props.modelValue) return

  if (!openModals.has(modalId)) trackOpenState(true)
  if (!isTopmostOpen()) return

  event.stopImmediatePropagation()

  if (props.loading || props.hideClose) return

  internalValue.value = false
}

watch(
  () => props.modelValue,
  (val) => {
    trackOpenState(val)
  },
  { immediate: true }
)
watch(parsedZIndex, (z) => {
  const entry = openModals.get(modalId)
  if (entry) entry.zIndex = z
})

onMounted(() => {
  window.addEventListener('keydown', handleKeydown, { capture: true })
  trackOpenState(props.modelValue)
})

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown, { capture: true })
  openModals.delete(modalId)
})
</script>

<style scoped>
.custom-scrollbar::-webkit-scrollbar {
  width: 4px;
}
.custom-scrollbar::-webkit-scrollbar-track {
  background: transparent;
}
.custom-scrollbar::-webkit-scrollbar-thumb {
  background-color: rgba(var(--v-theme-on-surface), 0.2);
  border-radius: 4px;
}
</style>
