/**
 * One rendered breadcrumb slot: either a real crumb or a single overflow
 * marker standing in for the hidden middle of a long trail.
 */
export type BreadcrumbDisplayItem<T> =
  { kind: 'crumb'; crumb: T } | { kind: 'overflow'; hidden: T[] }

export interface BreadcrumbDisplayOptions {
  /** Leading crumbs that stay pinned even when the trail collapses. */
  head?: number
  /** Trailing crumbs that stay visible. */
  tail?: number
  /** Trails at or below this length render in full. */
  max?: number
}

const DEFAULT_MAX = 5
const DEFAULT_TAIL = 3

/**
 * House breadcrumb shortening rule (shared by ServerFilePicker and the
 * grantor trails): a trail longer
 * than `max` keeps `head` leading crumbs and the last `tail` crumbs, folding
 * the middle into one overflow slot. Callers that pin more than one leading
 * crumb (the grantor trail pins "My Albums" and the sharer) pass `head`, so
 * the sharer root is never collapsed away while any sibling crumb remains.
 */
export function breadcrumbDisplayItems<T>(
  crumbs: readonly T[],
  { head = 1, tail = DEFAULT_TAIL, max = DEFAULT_MAX }: BreadcrumbDisplayOptions = {}
): BreadcrumbDisplayItem<T>[] {
  if (crumbs.length <= max || head + tail >= crumbs.length) {
    return crumbs.map((crumb) => ({ kind: 'crumb', crumb }))
  }

  return [
    ...crumbs.slice(0, head).map((crumb) => ({ kind: 'crumb' as const, crumb })),
    { kind: 'overflow' as const, hidden: crumbs.slice(head, crumbs.length - tail) },
    ...crumbs.slice(-tail).map((crumb) => ({ kind: 'crumb' as const, crumb }))
  ]
}
