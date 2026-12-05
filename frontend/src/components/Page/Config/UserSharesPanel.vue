<template>
  <div>
    <div class="text-medium-emphasis px-4 pt-2">
      Share albums or your whole library from the Share menu of an album. Revoke access below to
      remove a share immediately.
    </div>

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
    <div v-else class="text-medium-emphasis px-4">You have not shared anything yet</div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import {
  revokeUserShare,
  listOutgoingUserShares,
  type UserShare,
  type UserShareSubject
} from '@/api/userShares'
import { useAlbumStore } from '@/store/albumStore'
import { useMessageStore } from '@/store/messageStore'
import { tryWithMessageStore } from '@/script/utils/try_catch'
import { describeUserShareSubject } from '@/script/utils/userShareDisplay'
import axios from 'axios'
import { errorDisplay } from '@/script/utils/errorDisplay'

const messageStore = useMessageStore('mainId')
const albumStore = useAlbumStore('mainId')

const outgoing = ref<UserShare[]>([])
const saving = ref(false)

const outgoingHeaders = [
  { title: 'User', key: 'recipient' },
  { title: 'Shared item', key: 'subject', sortable: false },
  { title: 'Access', key: 'access', sortable: false },
  { title: 'Actions', key: 'actions', sortable: false, align: 'center' as const }
]

const describeSubject = (subject: UserShareSubject): string =>
  describeUserShareSubject(subject, albumStore.albums)

const refresh = async () => {
  await tryWithMessageStore('mainId', async () => {
    if (!albumStore.fetched) await albumStore.fetchAlbums()
    outgoing.value = await listOutgoingUserShares()
    return true
  })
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
