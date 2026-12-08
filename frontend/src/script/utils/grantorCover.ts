import axios from 'axios'
import { z } from 'zod'
import { prefetch } from '@/api/fetchPrefetch'
import { databaseTimestampSchema } from '@type/schemas'
import { generateJsonString } from '@/script/lexer/generateJson'
import { enrichWithThumbhash } from '@utils/createData'
import { useTokenStore } from '@/store/tokenStore'
import type { EnrichedUnifiedData } from '@type/types'

export interface GrantorCover {
  /** Album id of the located row, which is the entry's topmost granted album. */
  albumId: string
  data: EnrichedUnifiedData
}

/** One album-type query used to locate an already-granted album row. */
const ALBUM_FILTER = generateJsonString('and(type:"album", trashed:false)')

/** Reactive-slot key for one sharer's entry cover. */
export function coverKey(sharer: string, albumId: string): string {
  return `${sharer}\u0000${albumId}`
}

// One resolution per sharer, not per (sharer, album): the entry tile and any
// repeat caller share the same lookup, so navigation cannot start a second
// prefetch. The located album id is returned so callers can detect a different
// topmost album and fall back instead of displaying the wrong cover.
const cache = new Map<string, Promise<GrantorCover | null>>()

/**
 * Resolve the cover-bearing album row for the first album a grantor shared.
 * The roots response carries album metadata only; its rows have no cover, and
 * the thumbnail pipeline needs the row's serving token plus cover hash. Run
 * the same sharer-scoped prefetch the drill-in uses, locate the caller-known
 * topmost album, and read just its row. The token stored here is keyed by the
 * cover asset, which is the identity the image worker uses for album tiles.
 *
 * Resolution is best-effort: a missing cover leaves the standard folder mark,
 * so failures resolve to `null` instead of surfacing an error.
 */
export function locateGrantedRow(sharer: string, albumId: string): Promise<GrantorCover | null> {
  const cached = cache.get(sharer)
  if (cached !== undefined) return cached

  const pending = loadRow(sharer, albumId).catch(() => null)
  cache.set(sharer, pending)
  return pending
}

async function loadRow(sharer: string, albumId: string): Promise<GrantorCover | null> {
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
    albumId: row.abstractData.id,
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
