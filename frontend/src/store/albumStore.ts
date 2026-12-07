import { AlbumInfo, IsolationId } from '@type/types'
import { albumInfoSchema } from '@type/schemas'
import axios from 'axios'
import { defineStore } from 'pinia'
import { useSessionStore } from '@/store/sessionStore'
import { useConfigStore } from '@/store/configStore'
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
          // Build the next map locally and swap it in one assignment: readers
          // (toolbar trail, grantor entries, drill-in tree) must never observe
          // an interim empty map between the clear and the repopulation.
          const currentUserId = useSessionStore('mainId').profile?.userId ?? null
          const nextAlbums = new Map<string, AlbumInfo>()
          albums.forEach((album) => {
            // Defensive: never retain another user's personal album unless it
            // carries a live grant marker (the server already filters; this
            // is belt-and-braces). Granted rows back read-only grid tiles and
            // picker nodes.
            if (album.owner != null && album.owner !== currentUserId && album.grantedBy == null) {
              return
            }
            nextAlbums.set(album.albumId, album)
          })

          this.albums = nextAlbums
          this.fetched = true
        })
      },
      /**
       * Mark the cached set stale but keep it for rendering. Used when a view
       * unmounts and another will refetch: the next prefetch swaps in the new
       * complete set atomically, so the toolbar and album tiles never blank
       * out in between. Without a session there is no next viewer to keep the
       * rows for, so they are dropped.
       */
      invalidate() {
        if ((useSessionStore('mainId').profile?.userId ?? null) === null) {
          this.albums.clear()
        }
        this.fetched = false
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
      }
    }
  })()
