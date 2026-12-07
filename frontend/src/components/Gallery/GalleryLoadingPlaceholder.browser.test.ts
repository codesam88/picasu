import '@/style/common.scss'
import { describe, expect, it } from 'vitest'
import { page } from 'vitest/browser'
import { render } from 'vitest-browser-vue'
import { defineComponent, h, ref } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import GalleryLoadingPlaceholder from './GalleryLoadingPlaceholder.vue'
import { createTestVuetify } from '@/components/testing/browserSetup'
import { rowBaseHeight } from '@utils/rowHeight'
import { useConstStore } from '@/store/constStore'

async function mount() {
  const pinia = createPinia()
  setActivePinia(pinia)
  const scale = useConstStore('mainId').subRowHeightScale

  const Host = defineComponent({
    setup() {
      return () =>
        h(
          'div',
          { style: 'position: relative; width: 1024px; height: 768px' },
          h(GalleryLoadingPlaceholder)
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
})
