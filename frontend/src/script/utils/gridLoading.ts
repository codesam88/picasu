/**
 * A grid snapshot has no renderable frame while the prefetch is still pending,
 * and again after the snapshot length is known but its first row layout has
 * not returned. Both windows would otherwise render an empty container; the
 * grid shows a fixed-geometry placeholder instead. An empty view
 * (`initialized && dataLength === 0`) is not loading and keeps its empty card.
 */
export function isGridLoading(
  initialized: boolean,
  dataLength: number,
  firstRowFetched: boolean
): boolean {
  if (!initialized) return true
  return dataLength > 0 && !firstRowFetched
}
