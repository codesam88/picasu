import { IsolationId } from '@type/types'
import { defineStore } from 'pinia'

// Dialog-visibility flags only — excludes `assignAlbumBatch`, which is a mode
// toggle rather than a dialog, and `showIsolatedHomeModal`, which is dead
// state left over from the removed isolation system.
const dialogKeys = [
  'showEditTagsModal',
  'showBatchEditTagsModal',
  'showAssignAlbumModal',
  'showUploadModal',
  'showUploadOptionsModal',
  'showShareModal',
  'showShareAlbumOptions',
  'showUserShareModal',
  'showEditShareModal',
  'showDeleteShareModal',
  'showShareLoginModal',
  'showAlbumInfoModal',
  'showUserSettingsModal',
  'showChangePasswordModal'
] as const

export const useModalStore = (isolationId: IsolationId) =>
  defineStore('modalStore' + isolationId, {
    state: (): {
      showEditTagsModal: boolean
      showBatchEditTagsModal: boolean
      showAssignAlbumModal: boolean
      assignAlbumBatch: boolean
      assignAlbumTitle: string
      assignAlbumAction: string
      assignAlbumConflictMode: 'shown' | 'hidden'
      showUploadModal: boolean
      showUploadOptionsModal: boolean
      showIsolatedHomeModal: boolean
      showShareModal: boolean
      showShareAlbumOptions: boolean
      showUserShareModal: boolean
      showEditShareModal: boolean
      showDeleteShareModal: boolean
      showShareLoginModal: boolean
      showAlbumInfoModal: boolean
      showUserSettingsModal: boolean
      showChangePasswordModal: boolean
      /// Album the share dialog targets. The dialog boolean is shared, so a
      /// mounted dialog only opens for the album named here.
      shareAlbumId: string | null
    } => ({
      showEditTagsModal: false,
      showBatchEditTagsModal: false,
      showAssignAlbumModal: false,
      assignAlbumBatch: false,
      assignAlbumTitle: 'Move to Album',
      assignAlbumAction: 'Move',
      assignAlbumConflictMode: 'shown',
      showUploadModal: false,
      showUploadOptionsModal: false,
      showIsolatedHomeModal: false,
      showShareModal: false,
      showShareAlbumOptions: false,
      showUserShareModal: false,
      showEditShareModal: false,
      showDeleteShareModal: false,
      showShareLoginModal: false,
      showAlbumInfoModal: false,
      showUserSettingsModal: false,
      showChangePasswordModal: false,
      shareAlbumId: null
    }),
    getters: {
      hasOpenDialog: (state) => dialogKeys.some((key) => state[key])
    },
    actions: {
      // Closes whichever dialog is currently open. Used by the global Escape
      // handler, which must close a dialog rather than falling through to
      // back-navigation or edit-mode-exit.
      closeOpenDialog() {
        for (const key of dialogKeys) this[key] = false
        this.shareAlbumId = null
      }
    }
  })()
