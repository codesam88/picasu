import { describe, expect, it } from 'vitest'
import { breadcrumbDisplayItems } from './breadcrumbDisplay'

const labels = (items: ReturnType<typeof breadcrumbDisplayItems<string>>): string[] =>
  items.flatMap((item) => (item.kind === 'crumb' ? [item.crumb] : [`…${item.hidden.length}…`]))

describe('breadcrumbDisplayItems', () => {
  it('renders a short trail in full', () => {
    const trail = ['My Albums', 'alice', 'vault']

    const items = breadcrumbDisplayItems(trail, { head: 2 })

    expect(labels(items)).toEqual(trail)
    expect(items.every((item) => item.kind === 'crumb')).toBe(true)
  })

  it('collapses the middle of a long trail while pinning both head crumbs', () => {
    const trail = ['My Albums', 'alice', 'a', 'b', 'c', 'd', 'e', 'f']

    const items = breadcrumbDisplayItems(trail, { head: 2 })

    expect(labels(items)).toEqual(['My Albums', 'alice', '…3…', 'd', 'e', 'f'])
    expect(items[2]).toEqual({ kind: 'overflow', hidden: ['a', 'b', 'c'] })
  })

  it('keeps the default house head of one crumb', () => {
    const trail = ['root', 'a', 'b', 'c', 'd', 'e']

    const items = breadcrumbDisplayItems(trail)

    expect(labels(items)).toEqual(['root', '…2…', 'c', 'd', 'e'])
  })

  it('never collapses when head and tail already cover the trail', () => {
    const trail = ['My Albums', 'alice', 'a', 'b', 'c']

    const items = breadcrumbDisplayItems(trail, { head: 2, tail: 3 })

    expect(labels(items)).toEqual(trail)
  })
})
