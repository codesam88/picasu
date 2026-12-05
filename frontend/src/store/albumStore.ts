import { AlbumInfo, IsolationId } from '@type/types'
import { albumInfoSchema } from '@type/schemas'
import axios from 'axios'
import { defineStore } from 'pinia'
import { useSessionStore } from '@/store/sessionStore'
import { useConfigStore } from '@/store/configStore'
import { groupSharedBySharer, type SharerGroup } from '@/script/utils/userShareGroups'
import { z } from 'zod'
import { tryWithMessageStore } from '@/script/utils/try_catch'

export const useAlbumStore = (isolationId: IsolationId) =>
  defineStore('albumStore' + isolationId, {
    state: (): {
      albums: Map<string, AlbumInfo> // id -> album
      fetched: boolean
    } => ({
      albums: new Map(),
      fetched: false
    }),
    actions: {
      async fetchAlbums() {
        await tryWithMessageStore('mainId', async () => {
          const response = await axios.get('/get/get-albums')

          if (response.status !== 200) {
            throw new Error('Network response was not ok')
          }

          const albums = z.array(albumInfoSchema).parse(response.data)

          // Full re-sync: the endpoint returns the complete visible set, so
          // rows deleted or unshared since the last fetch must drop out
          // (revoked user shares, permanent deletes) instead of lingering.
          this.albums.clear()
          const currentUserId = useSessionStore('mainId').profile?.userId ?? null
          albums.forEach((album) => {
            // Defensive: never retain another user's personal album unless it
            // carries a live grant marker (the server already filters; this
            // is belt-and-braces). User-shared rows are read-only navigation
            // entries; the shared-with-me section is built in a later increment.
            if (album.owner != null && album.owner !== currentUserId && album.grantedBy == null) {
              return
            }
            this.albums.set(album.albumId, album)
          })

          this.fetched = true
        })
      },
      clearAll() {
        this.albums.clear()
        this.fetched = false
      }
    },
    getters: {
      visibleRoots(): string[] {
        const currentUserId = useSessionStore('mainId').profile?.userId ?? null
        const personalEnabled = useConfigStore('mainId').config?.personalAlbumsEnabled === true
        if (currentUserId === null || !personalEnabled) return ['shared']
        return ['shared', 'personal']
      },
      /// User-shared rows grouped by sharer for the shared-with-me section.
      /// The timeline never merges these (excluded v1); the picker and My
      /// Albums granted roots render them from here.
      sharedWithMe(): SharerGroup[] {
        return groupSharedBySharer(this.albums.values())
      }
    }
  })()
