<template>
  <v-col cols="12">
    <SectionCard title="Image Library">
      <!-- Image Path (always first) -->
      <v-list-item
        v-if="imagePath"
        title="Image Path"
        :subtitle="imagePath"
        prepend-icon="mdi-folder-open-outline"
        lines="two"
      ></v-list-item>
      <v-empty-state
        v-else
        icon="mdi-folder-open-outline"
        title="No image path set"
        text="Set an image path in config.toml or via PICASU_IMAGE_HOME env var"
      ></v-empty-state>

      <v-divider></v-divider>

      <!-- Users Home Path (read-only) -->
      <v-list-item
        v-if="props.usersHomePath"
        title="Users Home Path"
        :subtitle="props.usersHomePath"
        prepend-icon="mdi-account-multiple-outline"
        lines="two"
      ></v-list-item>
      <v-empty-state
        v-else
        icon="mdi-account-multiple-outline"
        title="No users home path set"
        text="Set a users home path in config.toml or via PICASU_USERS_HOME env var"
      ></v-empty-state>

      <v-divider></v-divider>

      <!-- Filesystem watcher toggle -->
      <v-list-item
        :title="
          fsNotifyWatcher
            ? 'Backend watches filesystem for modifications.'
            : 'Backend filesystem watcher is unavailable / disabled.'
        "
        :subtitle="
          fsNotifyWatcher
            ? 'Scan manually when DB out of sync, e.g. files copied while backend was offline.'
            : 'Album-level manual scan functions enabled. Recommendation to strictly upload to designated upload folder only.'
        "
        lines="two"
      >
        <template #prepend>
          <v-icon
            :icon="fsNotifyWatcher ? 'mdi-folder-network-outline' : 'mdi-folder-network'"
            :color="fsNotifyWatcher ? undefined : 'error'"
            class="mr-4"
          ></v-icon>
        </template>
        <template #append>
          <v-switch
            v-model="fsNotifyWatcher"
            hide-details
            color="primary"
            density="compact"
            aria-label="Filesystem watcher"
          ></v-switch>
        </template>
      </v-list-item>

      <v-divider></v-divider>

      <!-- Scan status (admin-only: index jobs) -->
      <template v-if="isAdmin">
        <v-list-item
          title="Scan Status"
          :subtitle="statusSubtitle"
          :prepend-icon="statusIcon"
          lines="two"
        >
          <template #append>
            <div class="d-flex align-center ga-3">
              <v-btn
                v-if="isScanRunning"
                variant="outlined"
                color="warning"
                prepend-icon="mdi-stop"
                class="text-none"
                :loading="cancelLoading"
                :disabled="status.cancelRequested"
                @click="cancelJob"
              >
                Cancel
              </v-btn>
              <v-btn
                color="primary"
                variant="flat"
                prepend-icon="mdi-magnify-scan"
                class="text-none font-weight-medium"
                :disabled="!imagePath || isScanRunning"
                :loading="scanLoading"
                @click="startScan"
              >
                Scan Now
              </v-btn>
            </div>
          </template>
        </v-list-item>

        <v-row class="ma-0 px-4 pb-4" dense>
          <v-col v-for="counter in counters" :key="counter.label" cols="6" sm="3">
            <v-sheet border rounded class="pa-3">
              <div class="text-caption text-medium-emphasis">{{ counter.label }}</div>
              <div class="text-h6">{{ counter.value }}</div>
            </v-sheet>
          </v-col>
        </v-row>
      </template>

      <v-divider></v-divider>

      <!-- Upload Folder -->
      <v-list-item
        title="Upload Folder"
        :subtitle="displayUploadFolder"
        prepend-icon="mdi-tray-arrow-up"
        lines="two"
      >
        <template #append>
          <v-btn
            color="primary"
            variant="flat"
            prepend-icon="mdi-folder-search-outline"
            class="text-none font-weight-medium"
            :disabled="!imagePath"
            @click="showFolderPicker = true"
          >
            Browse
          </v-btn>
        </template>
      </v-list-item>

      <v-divider></v-divider>

      <!-- Max Upload Size -->
      <v-list-item
        title="Max Upload Size"
        subtitle="Maximum size for a single file upload (e.g. 500MiB, 1GiB)"
        prepend-icon="mdi-upload-lock-outline"
        lines="two"
      >
        <template #append>
          <v-text-field
            v-model="maxUploadSize"
            density="compact"
            variant="outlined"
            hide-details
            placeholder="100MiB"
            style="min-width: 120px; max-width: 220px"
          ></v-text-field>
        </template>
      </v-list-item>

      <template #actions>
        <v-btn
          color="primary"
          variant="flat"
          :loading="saving"
          class="text-none"
          aria-label="Save storage settings"
          @click="save"
        >
          Save Changes
        </v-btn>
      </template>
    </SectionCard>
  </v-col>

  <!-- Upload folder browser -->
  <AlbumPicker
    v-model="showFolderPicker"
    title="Select Album"
    action="Select"
    conflict-mode="hidden"
    mode="select"
    @select="onFolderSelected"
  />
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import SectionCard from '@/components/Page/Config/SectionCard.vue'
import { useConfigStore } from '@/store/configStore'
import { useMessageStore } from '@/store/messageStore'
import {
  cancelAlbumIndex,
  getAlbumIndexStatus,
  startAlbumIndex,
  type AlbumIndexStatus,
  type AlbumIndexState
} from '@/api/fs'
import AlbumPicker from '@/components/Modal/AlbumPicker.vue'
import { useCurrentUser } from '@/script/utils/currentUser'
import { useAlbumStore } from '@/store/albumStore'
import { useSessionStore } from '@/store/sessionStore'
import { selectedAlbumToUploadFolder } from '@/script/utils/uploadFolder'

const props = defineProps<{
  imagePath: string | null
  usersHomePath?: string | null
}>()
const uploadFolder = defineModel<string | null>('uploadFolder', { required: true })
const maxUploadSize = defineModel<string>('maxUploadSize', { required: true })
const fsNotifyWatcher = defineModel<boolean>('fsNotifyWatcher', { required: true })
const configStore = useConfigStore('mainId')
const isAdmin = computed(() => useCurrentUser().value?.isAdmin === true)
const messageStore = useMessageStore('mainId')
const albumStore = useAlbumStore('mainId')
const currentUserId = computed(() => useSessionStore('mainId').profile?.userId ?? null)

const saving = ref(false)
const scanLoading = ref(false)
const cancelLoading = ref(false)
const showFolderPicker = ref(false)

// Human-readable form of the tagged upload target (global/..,
// personal/<segment>/..): root label plus subpath, never a host path.
const displayUploadFolder = computed(() => {
  const raw = (uploadFolder.value ?? '').trim()
  if (raw === '') return '(image library root)'
  const withoutSlash = raw.endsWith('/') ? raw : `${raw}/`
  if (withoutSlash === 'global/') return 'Images'
  if (withoutSlash.startsWith('personal/')) {
    const rest = withoutSlash.slice('personal/'.length).replace(/\/$/, '')
    const slash = rest.indexOf('/')
    const segment = slash === -1 ? rest : rest.slice(0, slash)
    const sub = slash === -1 ? '' : rest.slice(slash + 1)
    const rootLabel = segment === currentUserId.value ? 'My Albums' : segment
    return sub === '' ? rootLabel : `${rootLabel} / ${sub}`
  }
  const sub = raw.replace(/\/$/, '')
  return sub === '' ? 'Images' : `Images / ${sub}`
})

const onFolderSelected = async (selectedAlbumId: string | null) => {
  const info =
    selectedAlbumId !== null && selectedAlbumId !== ''
      ? albumStore.albums.get(selectedAlbumId)
      : undefined
  const next = selectedAlbumToUploadFolder(selectedAlbumId, info, currentUserId.value)
  uploadFolder.value = next
  // The picker Select action applies immediately; no extra Save click needed.
  const success = await tryWithMsg(async () => {
    await configStore.updateConfig({ uploadFolder: next })
    return true
  })
  if (success === true) {
    messageStore.success('Upload folder updated')
  }
}
const status = ref<AlbumIndexStatus>(emptyStatus())
let pollTimer: ReturnType<typeof setInterval> | undefined

const isScanRunning = computed(() => status.value.state === 'running')

const counters = computed(() => [
  { label: 'Scanned', value: status.value.scanned },
  { label: 'Matched', value: status.value.matched },
  { label: 'Processed', value: status.value.processed },
  { label: 'Failed', value: status.value.failed }
])

const stateLabel: Record<AlbumIndexState, string> = {
  idle: 'Idle',
  running: 'Running',
  completed: 'Completed',
  canceled: 'Canceled',
  failed: 'Failed'
}

const statusIcon = computed(() => {
  if (status.value.state === 'running') return 'mdi-progress-clock'
  if (status.value.state === 'completed') return 'mdi-check-circle-outline'
  if (status.value.state === 'canceled') return 'mdi-cancel'
  if (status.value.state === 'failed') return 'mdi-alert-circle-outline'
  return 'mdi-timer-sand-empty'
})

const formatTime = (value: number | null) => {
  if (value === null) return ''
  return new Date(value).toLocaleString()
}

const statusSubtitle = computed(() => {
  const root = status.value.root
  const label = stateLabel[status.value.state]
  if (status.value.state === 'idle') return 'No index has run yet'
  if (status.value.state === 'running') {
    return status.value.cancelRequested ? `Canceling ${root ?? ''}` : `Scanning ${root ?? ''}`
  }
  const finished = formatTime(status.value.finishedAt)
  return finished ? `${label} at ${finished}` : label
})

function emptyStatus(): AlbumIndexStatus {
  return {
    state: 'idle',
    root: null,
    scanned: 0,
    matched: 0,
    processed: 0,
    failed: 0,
    startedAt: null,
    finishedAt: null,
    cancelRequested: false
  }
}

const stopPolling = () => {
  if (pollTimer !== undefined) {
    clearInterval(pollTimer)
    pollTimer = undefined
  }
}

const startPolling = () => {
  if (pollTimer !== undefined) return
  pollTimer = setInterval(() => {
    void refreshStatus()
  }, 1500)
}

const refreshStatus = async () => {
  const result = await tryWithMsg(getAlbumIndexStatus)
  if (result === undefined) return
  status.value = result
  if (result.state === 'running') {
    startPolling()
  } else {
    stopPolling()
  }
}

const startScan = async () => {
  if (props.imagePath === null) {
    messageStore.error('Set an Image Path before scanning')
    return
  }
  scanLoading.value = true
  const success = await tryWithMsg(async () => {
    await startAlbumIndex()
    return true
  })
  if (success === true) {
    messageStore.success('Album index started')
    await refreshStatus()
  }
  scanLoading.value = false
}

const cancelJob = async () => {
  cancelLoading.value = true
  const success = await tryWithMsg(async () => {
    await cancelAlbumIndex()
    return true
  })
  if (success === true) {
    messageStore.info('Index cancel requested')
    await refreshStatus()
  }
  cancelLoading.value = false
}

const save = async () => {
  saving.value = true
  const success = await configStore.updateConfig({
    uploadFolder: uploadFolder.value,
    maxUploadSize: maxUploadSize.value,
    fsNotifyWatcher: fsNotifyWatcher.value
  })
  if (success === true) {
    messageStore.success('Path settings saved successfully')
  }
  saving.value = false
}

async function tryWithMsg<T>(fn: () => Promise<T>): Promise<T | undefined> {
  const { tryWithMessageStore } = await import('@/script/utils/try_catch')
  return tryWithMessageStore('mainId', fn)
}

onMounted(() => {
  if (isAdmin.value) void refreshStatus()
})

onBeforeUnmount(() => {
  stopPolling()
})
</script>
