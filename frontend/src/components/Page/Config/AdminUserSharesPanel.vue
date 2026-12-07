<template>
  <SectionCard
    title="User Shares (admin)"
    description="Every user share across accounts. Delete stale rows left by disabled sharers; user shares carry no adjustable permission."
  >
    <v-card-text v-if="all.length > 0" class="text-subtitle-2">All user shares</v-card-text>
    <v-sheet v-if="all.length > 0" border rounded="lg" class="mx-4 mb-4 overflow-hidden">
      <v-table density="compact">
        <thead>
          <tr>
            <th class="text-left">Grantee</th>
            <th class="text-left">Grantor</th>
            <th class="text-left">Relative path</th>
            <th class="text-left">Access</th>
            <th class="text-left"><span class="sr-only">Actions</span></th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="share in all"
            :key="userShareKey(share)"
            :data-testid="`grant-row-${userShareKey(share)}`"
          >
            <td>{{ share.recipient }}</td>
            <td>{{ share.sharer }}</td>
            <td>{{ relativePath(share) }}</td>
            <td class="text-capitalize">{{ share.permission }}</td>
            <td class="text-right">
              <v-tooltip location="top" text="Delete">
                <template #activator="{ props }">
                  <v-btn
                    v-bind="props"
                    icon="mdi-delete-outline"
                    variant="text"
                    color="error"
                    size="small"
                    aria-label="Delete user share"
                    :disabled="saving"
                    @click="deleteAction(share)"
                  ></v-btn>
                </template>
              </v-tooltip>
            </td>
          </tr>
        </tbody>
      </v-table>
    </v-sheet>
    <v-card-text v-else class="text-medium-emphasis">No user shares</v-card-text>
  </SectionCard>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import SectionCard from '@/components/Page/Config/SectionCard.vue'
import { adminDeleteUserShare, listAllUserShares, type UserShare } from '@/api/userShares'
import { useAlbumStore } from '@/store/albumStore'
import { useMessageStore } from '@/store/messageStore'
import { tryWithMessageStore } from '@/script/utils/try_catch'
import { describeUserShareSubject, userShareKey } from '@/script/utils/userShareDisplay'
import axios from 'axios'
import { errorDisplay } from '@/script/utils/errorDisplay'
import type { UserShareSubject } from '@/api/userShares'

const messageStore = useMessageStore('mainId')
const albumStore = useAlbumStore('mainId')

const all = ref<UserShare[]>([])
const saving = ref(false)

// Users-home-relative path of the granted album (e.g. `pepe/nature`), or
// the grantor id for a whole-library grant. Unknown albums fall back to the
// display label so old rows stay legible after an album is gone.
const relativePath = (share: UserShare): string => {
  const subject: UserShareSubject = share.subject
  if (subject.type === 'root') return share.sharer
  const dirPath = albumStore.albums.get(subject.albumId)?.dirPath
  return dirPath ?? describeUserShareSubject(subject, albumStore.albums)
}

const refresh = async () => {
  await tryWithMessageStore('mainId', async () => {
    if (!albumStore.fetched) await albumStore.fetchAlbums()
    all.value = await listAllUserShares()
    return true
  })
}

const deleteAction = async (share: UserShare) => {
  saving.value = true
  try {
    await adminDeleteUserShare(share.sharer, share.recipient, share.subject)
    messageStore.success('User share deleted')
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
