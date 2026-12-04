<template>
  <v-col cols="12">
    <SectionCard title="Personal sharing">
      <v-card-text>
        <v-row dense>
          <v-col cols="12" sm="5">
            <v-autocomplete
              v-model="newGrantee"
              :items="grantableUsers"
              label="Share with (user ID)"
              variant="outlined"
              density="comfortable"
              hide-details
              auto-select-first
              clearable
            ></v-autocomplete>
          </v-col>
          <v-col cols="12" sm="5" class="d-flex align-center">
            <v-btn
              variant="outlined"
              block
              data-testid="grant-pick-subject"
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
              :disabled="(newGrantee ?? '').trim() === '' || pendingSubject === null"
              :loading="creating"
              data-testid="grant-create"
              @click="createAction"
            >
              Share
            </v-btn>
          </v-col>
        </v-row>
      </v-card-text>

      <v-card-text v-if="outgoing.length > 0" class="text-subtitle-2">Shared by you</v-card-text>
      <v-sheet v-if="outgoing.length > 0" border rounded="lg" class="mx-4 mb-4 overflow-hidden">
        <template v-for="(grant, i) in outgoing" :key="grantKey(grant)">
          <v-divider v-if="i > 0"></v-divider>
          <v-list-item :title="grant.grantee" :data-testid="`grant-row-${grant.grantee}`">
            <template #subtitle>
              <span>{{ describeSubject(grant.subject) }}</span>
            </template>
            <template #append>
              <v-tooltip location="top" text="Revoke">
                <template #activator="{ props }">
                  <v-btn
                    v-bind="props"
                    icon="mdi-delete-outline"
                    variant="text"
                    color="error"
                    size="small"
                    aria-label="Revoke grant"
                    :disabled="saving"
                    @click="revokeAction(grant)"
                  ></v-btn>
                </template>
              </v-tooltip>
            </template>
          </v-list-item>
        </template>
      </v-sheet>
      <v-card-text v-else class="text-medium-emphasis"
        >You have not shared anything yet</v-card-text
      >

      <v-card-text v-if="incomingGroups.length > 0" class="text-subtitle-2">
        Shared with you
      </v-card-text>
      <v-sheet
        v-for="group in incomingGroups"
        :key="group.grantor"
        border
        rounded="lg"
        class="mx-4 mb-4 overflow-hidden"
      >
        <v-card-text class="text-subtitle-2 py-2">From {{ group.grantor }}</v-card-text>
        <template v-for="(grant, i) in group.grants" :key="grantKey(grant)">
          <v-divider v-if="i > 0"></v-divider>
          <v-list-item
            :title="describeSubject(grant.subject)"
            :data-testid="`incoming-row-${group.grantor}`"
          />
        </template>
      </v-sheet>

      <template v-if="isAdmin">
        <v-card-text class="text-subtitle-2">All grants (admin)</v-card-text>
        <v-sheet v-if="all.length > 0" border rounded="lg" class="mx-4 mb-4 overflow-hidden">
          <template v-for="(grant, i) in all" :key="grantKey(grant)">
            <v-divider v-if="i > 0"></v-divider>
            <v-list-item :title="`${grant.grantor} → ${grant.grantee}`">
              <template #subtitle>
                <span>{{ describeSubject(grant.subject) }}</span>
              </template>
              <template #append>
                <v-tooltip location="top" text="Delete">
                  <template #activator="{ props }">
                    <v-btn
                      v-bind="props"
                      icon="mdi-delete-outline"
                      variant="text"
                      color="error"
                      size="small"
                      aria-label="Delete grant"
                      :disabled="saving"
                      @click="adminDeleteAction(grant)"
                    ></v-btn>
                  </template>
                </v-tooltip>
              </template>
            </v-list-item>
          </template>
        </v-sheet>
        <v-card-text v-else class="text-medium-emphasis">No grants</v-card-text>
      </template>
    </SectionCard>

    <AlbumPicker
      v-if="pickerOpen"
      v-model="pickerOpen"
      title="Choose Personal Album to share..."
      action="Select"
      mode="select"
      conflict-mode="hidden"
      scope="own-personal"
      :forbid-granted="true"
      @select="onPickSubject"
    />
  </v-col>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import SectionCard from '@/components/Page/Config/SectionCard.vue'
import AlbumPicker from '@/components/Modal/AlbumPicker.vue'
import {
  createGrant,
  revokeGrant,
  listOutgoingGrants,
  listIncomingGrants,
  listAllGrants,
  adminDeleteGrant,
  type PersonalGrant,
  type GrantSubject
} from '@/api/grants'
import { listUserIds } from '@/api/users'
import { useAlbumStore } from '@/store/albumStore'
import { useMessageStore } from '@/store/messageStore'
import { tryWithMessageStore } from '@/script/utils/try_catch'
import { useCurrentUser, canSeeUserPanel } from '@/script/utils/currentUser'
import axios from 'axios'
import { errorDisplay } from '@/script/utils/errorDisplay'

const messageStore = useMessageStore('mainId')
const albumStore = useAlbumStore('mainId')
const me = useCurrentUser()
const isAdmin = computed(() => canSeeUserPanel(me.value))

const outgoing = ref<PersonalGrant[]>([])
const incoming = ref<PersonalGrant[]>([])
const all = ref<PersonalGrant[]>([])
const newGrantee = ref<string | null>('')
const grantableUsers = ref<string[]>([])
const pendingSubject = ref<GrantSubject | null>(null)
const creating = ref(false)
const saving = ref(false)
const pickerOpen = ref(false)

const subjectLabel = computed(() => {
  if (pendingSubject.value === null) return null
  return describeSubject(pendingSubject.value)
})

const incomingGroups = computed(() => {
  const byGrantor = new Map<string, PersonalGrant[]>()
  const sorted = [...incoming.value].sort((a, b) => a.grantor.localeCompare(b.grantor))
  for (const grant of sorted) {
    const list = byGrantor.get(grant.grantor)
    if (list !== undefined) {
      list.push(grant)
    } else {
      byGrantor.set(grant.grantor, [grant])
    }
  }
  return [...byGrantor.entries()].map(([grantor, grants]) => ({ grantor, grants }))
})

const grantKey = (grant: PersonalGrant): string =>
  `${grant.grantor}/${grant.grantee}/${grant.subject.type === 'root' ? 'root' : grant.subject.albumId}`

const describeSubject = (subject: GrantSubject): string => {
  if (subject.type === 'root') return 'Entire personal library'
  return albumStore.albums.get(subject.albumId)?.displayName ?? subject.albumId
}

const refresh = async () => {
  await tryWithMessageStore('mainId', async () => {
    if (!albumStore.fetched) await albumStore.fetchAlbums()
    // Grant targets come from the user list (ids only for non-admins); the
    // caller cannot grant to themselves, so their own id is not offered.
    const meId = me.value?.id
    grantableUsers.value = (await listUserIds()).filter((id) => id !== meId)
    outgoing.value = await listOutgoingGrants()
    incoming.value = await listIncomingGrants()
    if (isAdmin.value) all.value = await listAllGrants()
    return true
  })
}

/// Map a picker selection to a grant subject. Only the caller's own
/// personal tree is shareable: a granted row can never be re-shared, and a
/// foreign or global album is not a valid grant subject.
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
    messageStore.error('Granted albums cannot be re-shared. Only your own albums can be shared.')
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
  const grantee = (newGrantee.value ?? '').trim()
  const subject = pendingSubject.value
  if (grantee === '' || subject === null) return
  if (!grantableUsers.value.includes(grantee)) {
    messageStore.error('Select a user from the list.')
    return
  }
  creating.value = true
  try {
    await createGrant(grantee, subject)
    messageStore.success(`Shared with ${grantee}`)
    newGrantee.value = ''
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

const revokeAction = async (grant: PersonalGrant) => {
  saving.value = true
  try {
    await revokeGrant(grant.grantee, grant.subject)
    messageStore.success(`Revoked access for ${grant.grantee}`)
    await refresh()
  } catch (error: unknown) {
    if (!axios.isAxiosError(error) || error.response === undefined) {
      messageStore.error(errorDisplay(error))
    }
  } finally {
    saving.value = false
  }
}

const adminDeleteAction = async (grant: PersonalGrant) => {
  saving.value = true
  try {
    await adminDeleteGrant(grant.grantor, grant.grantee, grant.subject)
    messageStore.success('Grant deleted')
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
