import '@/style/common.scss'
import { describe, expect, it } from 'vitest'
import { page } from 'vitest/browser'
import { render } from 'vitest-browser-vue'
import { defineComponent, h, onMounted, ref } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import GalleryLoadingPlaceholder from './GalleryLoadingPlaceholder.vue'
import { createTestVuetify } from '@/components/testing/browserSetup'
import { rowBaseHeight } from '@utils/rowHeight'
import { useConstStore } from '@/store/constStore'

async function mount(scrollTop = 0) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const scale = useConstStore('mainId').subRowHeightScale

  // Mirrors the gallery scroll container: the placeholder is a flex child
  // above a tall buffer while the container itself is scrolled.
  const Host = defineComponent({
    setup() {
      const container = ref<HTMLElement | null>(null)
      onMounted(() => {
        if (container.value !== null) container.value.scrollTop = scrollTop
      })
      return () =>
        h(
          'div',
          {
            ref: container,
            'data-testid': 'scroll-container',
            style:
              'position: relative; width: 1024px; height: 768px; overflow-y: scroll; display: flex; flex-wrap: wrap'
          },
          [h(GalleryLoadingPlaceholder), h('div', { style: 'width: 100%; height: 600000px' })]
        )
    }
  })

  await render(Host, {
    global: {
      plugins: [createTestVuetify(), pinia],
      provide: { windowWidth: ref(1024), windowHeight: ref(768) }
    }
  })

  return { scale }
}

describe('GalleryLoadingPlaceholder', () => {
  it('reserves the grid geometry with fixed-size skeleton cells', async () => {
    const { scale } = await mount()

    const placeholder = page.getByTestId('gallery-loading-placeholder')
    await expect.element(placeholder).toBeVisible()

    const cells = document.querySelectorAll<HTMLElement>('.bg-placeholder')
    expect(cells.length).toBeGreaterThan(0)

    // Same row height and 3:2 cell shape as a laid-out row, so resolving the
    // first row swaps in place instead of shifting the grid.
    const height = rowBaseHeight(1024, scale)
    for (const cell of cells) {
      expect(cell.style.width).toBe(`${1.5 * height}px`)
      expect(cell.getBoundingClientRect().height).toBeGreaterThan(0)
    }
  })

  it('stays pinned to the viewport while the container is scrolled', async () => {
    const { scale } = await mount(200_000)

    const placeholder = page.getByTestId('gallery-loading-placeholder')
    await expect.element(placeholder).toBeVisible()

    const container = page.getByTestId('scroll-container').element()
    const rect = placeholder.element().getBoundingClientRect()
    const containerRect = container.getBoundingClientRect()
    expect(Math.abs(rect.top - containerRect.top)).toBeLessThan(2)

    // The skeleton spans the visible viewport rather than sitting at the
    // scrolled-away content origin.
    const height = rowBaseHeight(1024, scale)
    const visibleRows = Math.ceil(768 / height)
    expect(document.querySelectorAll('.bg-placeholder').length).toBeGreaterThanOrEqual(visibleRows)
  })
})
