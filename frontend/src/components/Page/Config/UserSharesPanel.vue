<template>
  <SectionCard title="User Shares" description="Share your personal library with another user.">
    <v-card-text>
      <v-row dense>
        <v-col cols="12" sm="5">
          <v-autocomplete
            v-model="newRecipient"
            :items="recipientOptions"
            label="Share with (user ID)"
            variant="outlined"
            density="comfortable"
            hide-details
            auto-select-first
            clearable
            data-testid="user-share-recipient"
          ></v-autocomplete>
        </v-col>
        <v-col cols="12" sm="5" class="d-flex align-center">
          <v-btn
            variant="outlined"
            block
            data-testid="user-share-pick-subject"
            @click="pickerOpen = true"
          >
            {{ subjectLabel ?? 'Choose subject…' }}
          </v-btn>
        </v-col>
        <v-col cols="12" sm="2" class="d-flex align-center">
          <v-btn
            color="primary"
            variant="flat"
            block
            :disabled="(newRecipient ?? '').trim() === '' || pendingSubject === null"
            :loading="creating"
            data-testid="user-share-create"
            @click="createAction"
          >
            Share
          </v-btn>
        </v-col>
      </v-row>
    </v-card-text>

    <v-card-text v-if="outgoing.length > 0" class="text-subtitle-2">Shared by you</v-card-text>
    <v-data-table
      v-if="outgoing.length > 0"
      :headers="outgoingHeaders"
      :items="outgoing"
      :items-per-page="-1"
      :sort-by="[{ key: 'recipient', order: 'asc' }]"
      hide-default-footer
      density="compact"
      class="mx-4 mb-4"
    >
      <template #item="{ item }">
        <tr :data-testid="`user-share-row-${item.recipient}`">
          <td>{{ item.recipient }}</td>
          <td>{{ describeSubject(item.subject) }}</td>
          <td>Read only</td>
          <td class="text-center">
            <v-tooltip location="top" text="Revoke">
              <template #activator="{ props }">
                <v-btn
                  v-bind="props"
                  icon="mdi-delete-outline"
                  variant="text"
                  color="error"
                  size="small"
                  aria-label="Revoke user share"
                  :disabled="saving"
                  @click="revokeAction(item)"
                />
              </template>
            </v-tooltip>
          </td>
        </tr>
      </template>
    </v-data-table>
    <v-card-text v-else class="text-medium-emphasis">You have not shared anything yet</v-card-text>

    <AlbumPicker
      v-if="pickerOpen"
      v-model="pickerOpen"
      title="Choose Personal Album to share..."
      action="Select"
      mode="select"
      conflict-mode="hidden"
      scope="own-personal"
      :forbid-user-shared="true"
      @select="onPickSubject"
    />
  </SectionCard>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import SectionCard from '@/components/Page/Config/SectionCard.vue'
import AlbumPicker from '@/components/Modal/AlbumPicker.vue'
import {
  createUserShare,
  revokeUserShare,
  listOutgoingUserShares,
  type UserShare,
  type UserShareSubject
} from '@/api/userShares'
import { listUserIds } from '@/api/users'
import { useAlbumStore } from '@/store/albumStore'
import { useMessageStore } from '@/store/messageStore'
import { tryWithMessageStore } from '@/script/utils/try_catch'
import { useCurrentUser } from '@/script/utils/currentUser'
import { describeUserShareSubject } from '@/script/utils/userShareDisplay'
import axios from 'axios'
import { errorDisplay } from '@/script/utils/errorDisplay'

const messageStore = useMessageStore('mainId')
const albumStore = useAlbumStore('mainId')
const me = useCurrentUser()

const outgoing = ref<UserShare[]>([])
const newRecipient = ref<string | null>('')
const recipientOptions = ref<string[]>([])
const pendingSubject = ref<UserShareSubject | null>(null)
const creating = ref(false)
const saving = ref(false)
const pickerOpen = ref(false)

const outgoingHeaders = [
  { title: 'User', key: 'recipient' },
  { title: 'Shared item', key: 'subject', sortable: false },
  { title: 'Access', key: 'access', sortable: false },
  { title: 'Actions', key: 'actions', sortable: false, align: 'center' as const }
]

const subjectLabel = computed(() => {
  if (pendingSubject.value === null) return null
  return describeSubject(pendingSubject.value)
})

const describeSubject = (subject: UserShareSubject): string =>
  describeUserShareSubject(subject, albumStore.albums)

const refresh = async () => {
  await tryWithMessageStore('mainId', async () => {
    if (!albumStore.fetched) await albumStore.fetchAlbums()
    // Share targets come from the user list (ids only for non-admins); the
    // caller cannot share with themselves, so their own id is not offered.
    const meId = me.value?.id
    recipientOptions.value = (await listUserIds()).filter((id) => id !== meId)
    outgoing.value = await listOutgoingUserShares()
    return true
  })
}

/// Map a picker selection to a user-share subject. Only the caller's own
/// personal tree is shareable: a granted row can never be re-shared, and a
/// foreign or global album is not a valid user-share subject.
const onPickSubject = (albumId: string | null) => {
  if (albumId === null) {
    pendingSubject.value = null
    return
  }
  if (albumId === 'root:personal') {
    pendingSubject.value = { type: 'root' }
    return
  }
  const album = albumStore.albums.get(albumId)
  if (album === undefined || album.grantedBy != null) {
    messageStore.error(
      'Albums shared with you cannot be re-shared. Only your own albums can be shared.'
    )
    pendingSubject.value = null
    return
  }
  if (album.root !== 'personal' || album.owner !== me.value?.id) {
    messageStore.error('Only your own personal albums can be shared.')
    pendingSubject.value = null
    return
  }
  pendingSubject.value = { type: 'album', albumId }
}

const createAction = async () => {
  const recipient = (newRecipient.value ?? '').trim()
  const subject = pendingSubject.value
  if (recipient === '' || subject === null) return
  if (!recipientOptions.value.includes(recipient)) {
    messageStore.error('Select a user from the list.')
    return
  }
  creating.value = true
  try {
    await createUserShare(recipient, subject)
    messageStore.success(`Shared with ${recipient}`)
    newRecipient.value = ''
    pendingSubject.value = null
    await refresh()
  } catch (error: unknown) {
    if (!axios.isAxiosError(error) || error.response === undefined) {
      messageStore.error(errorDisplay(error))
    }
  } finally {
    creating.value = false
  }
}

const revokeAction = async (share: UserShare) => {
  saving.value = true
  try {
    await revokeUserShare(share.recipient, share.subject)
    messageStore.success(`Revoked access for ${share.recipient}`)
    await refresh()
  } catch (error: unknown) {
    if (!axios.isAxiosError(error) || error.response === undefined) {
      messageStore.error(errorDisplay(error))
    }
  } finally {
    saving.value = false
  }
}

onMounted(refresh)
</script>
