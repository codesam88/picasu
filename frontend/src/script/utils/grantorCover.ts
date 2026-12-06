import axios from 'axios'
import { z } from 'zod'
import { prefetch } from '@/api/fetchPrefetch'
import { databaseTimestampSchema } from '@type/schemas'
import { generateJsonString } from '@/script/lexer/generateJson'
import { enrichWithThumbhash } from '@utils/createData'
import { useTokenStore } from '@/store/tokenStore'
import type { EnrichedUnifiedData } from '@type/types'

export interface GrantorCover {
  data: EnrichedUnifiedData
}

/** One album-type query used to locate an already-granted album row. */
const ALBUM_FILTER = generateJsonString('and(type:"album", trashed:false)')

const cache = new Map<string, Promise<GrantorCover | null>>()

/**
 * Resolve the cover-bearing album row for the first album a grantor shared.
 * The roots response carries album metadata only; its rows have no cover, and
 * the thumbnail pipeline needs the row's serving token plus cover hash. Run
 * the same sharer-scoped prefetch the drill-in uses, locate that album, and
 * read just its row. The token stored here is keyed by the cover asset, which
 * is the identity the image worker uses for album tiles.
 */
export function fetchGrantorCover(sharer: string, albumId: string): Promise<GrantorCover | null> {
  const key = `${sharer}\u0000${albumId}`
  const cached = cache.get(key)
  if (cached !== undefined) return cached

  const pending = loadCover(sharer, albumId).catch((err: unknown) => {
    console.error('Failed to resolve grantor cover:', err)
    return null
  })
  cache.set(key, pending)
  return pending
}

async function loadCover(sharer: string, albumId: string): Promise<GrantorCover | null> {
  const located = await prefetch(ALBUM_FILTER, '', '', albumId, true, sharer)
  const index = located.prefetch.locateTo
  if (index === null) return null

  const response = await axios.get('/get/get-data', {
    params: {
      timestamp: located.prefetch.timestamp,
      start: index,
      end: index + 1
    },
    headers: { Authorization: `Bearer ${located.token}` }
  })
  const rows = z.array(databaseTimestampSchema).parse(response.data)
  const row = rows[0]
  if (row?.abstractData.type !== 'album') return null

  const cover = row.abstractData.cover
  if (typeof cover === 'string' && cover !== '') {
    useTokenStore('mainId').assetTokenMap.set(cover, row.token)
  }

  return {
    data: enrichWithThumbhash({
      ...row.abstractData,
      assetId: row.assetId,
      timestamp: row.timestamp,
      coverHash: row.coverHash ?? null
    })
  }
}

/** Test hook: drop memoized resolutions (e.g. between fixtures). */
export function clearGrantorCoverCache(): void {
  cache.clear()
}
