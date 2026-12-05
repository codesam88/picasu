<!-- NavBarAppBarEditBarMenuNormal.vue -->
<template>
  <v-tooltip location="top" text="Options">
    <template #activator="{ props: tooltipProps }">
      <v-menu>
        <template #activator="{ props: menuProps }">
          <v-btn
            v-testid="'batch-menu'"
            v-bind="mergeProps(tooltipProps, menuProps)"
            icon="mdi-dots-vertical"
          ></v-btn>
        </template>
        <v-list role="menu">
          <template v-if="isInTrashedPath">
            <ItemRestore :index-list="editModeList" />
            <ItemBatchEditAlbums label="Restore to Album..." title="Restore to Album" />
            <ItemPermanentlyDelete :index-list="editModeList" />
          </template>
          <template v-else>
            <!-- Conditional Set as Cover -->
            <ItemSetAsCover v-if="shouldShowSetAsCover" />

            <v-divider v-if="shouldShowSetAsCover"></v-divider>

            <!-- Album Info: grayed out unless the single selected item is itself an album -->
            <ItemAlbumInfo />

            <!-- Share album: same single-album gating as Album Info -->
            <ItemShareAlbum />

            <v-divider></v-divider>

            <!-- Tag Actions -->
            <ItemBatchEditTags />
            <ItemBatchEditAlbums />

            <v-divider></v-divider>

            <!-- Download Action -->
            <ItemDownload :index-list="editModeList" />

            <v-divider></v-divider>

            <!-- Delete Action -->
            <ItemDelete :index-list="editModeList" />

            <v-divider></v-divider>

            <!-- Scan Action (only when fs_notify_watcher is disabled) -->
            <ItemScanAlbum v-if="!(configStore.config?.fsNotifyWatcher ?? false)" />
          </template>
        </v-list>
      </v-menu>
    </template>
  </v-tooltip>
  <ShareAlbumDialog v-if="modalStore.showShareAlbumOptions && modalStore.shareAlbumId !== null" />
  <CreateUserShareDialog v-if="modalStore.showUserShareModal && modalStore.shareAlbumId !== null" />
  <CreateShareModal
    v-if="modalStore.showShareModal && modalStore.shareAlbumId !== null"
    :album-id="modalStore.shareAlbumId"
  />
</template>

<script lang="ts" setup>
import { mergeProps, computed } from 'vue'
import { useRoute } from 'vue-router'
import { useCollectionStore } from '@/store/collectionStore'
import { useConfigStore } from '@/store/configStore'
import { useModalStore } from '@/store/modalStore'

import ItemSetAsCover from '@Menu/MenuItem/ItemSetAsCover.vue'
import ItemAlbumInfo from '@Menu/MenuItem/ItemAlbumInfo.vue'
import ItemShareAlbum from '@Menu/MenuItem/ItemShareAlbum.vue'
import ItemBatchEditTags from '@Menu/MenuItem/ItemBatchEditTags.vue'
import ItemBatchEditAlbums from '@Menu/MenuItem/ItemBatchEditAlbums.vue'
import ItemDownload from '@Menu/MenuItem/ItemDownload.vue'
import ItemDelete from '@Menu/MenuItem/ItemDelete.vue'
import ItemScanAlbum from '@Menu/MenuItem/ItemScanAlbum.vue'
import CreateShareModal from '@/components/Modal/CreateShareModal.vue'
import ShareAlbumDialog from '@/components/Modal/ShareAlbumDialog.vue'
import CreateUserShareDialog from '@/components/Modal/CreateUserShareDialog.vue'
import ItemRestore from '@Menu/MenuItem/ItemRestore.vue'
import ItemPermanentlyDelete from '@Menu/MenuItem/ItemPermanentlyDelete.vue'

import { getIsolationIdByRoute } from '@utils/getter'

const route = useRoute()
const isolationId = getIsolationIdByRoute(route)
const collectionStore = useCollectionStore(isolationId)
const configStore = useConfigStore('mainId')
// Share creation lives in the main gallery flow: the dialog this menu opens
// is bound to the main store, like the toolbar entry it replaces.
const modalStore = useModalStore('mainId')

const editModeList = computed(() => Array.from(collectionStore.editModeCollection))

const shouldShowSetAsCover = computed(
  () =>
    route.meta.baseName === 'album' &&
    route.meta.level === 1 &&
    collectionStore.editModeCollection.size === 1
)

const isInTrashedPath = computed(() => route.meta.baseName === 'trashed')
</script>
