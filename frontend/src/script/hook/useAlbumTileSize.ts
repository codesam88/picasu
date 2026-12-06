import { computed, inject, type Ref } from 'vue'
import { useElementSize } from '@vueuse/core'
import { useConstStore } from '@/store/constStore'
import { albumTileSize } from '@/script/utils/albumTileSize'

/**
 * Standard album-tile footprint for components rendered outside the
 * virtualized row layout. Inside `Gallery` the injected `windowWidth` is the
 * same width the row worker uses; the fallback element measurement keeps the
 * composable usable in isolated component tests.
 */
export function useAlbumTileSize(fallbackRef: Ref<HTMLElement | null>) {
  const constStore = useConstStore('mainId')
  const injectedWidth = inject<Ref<number> | null>('windowWidth', null)
  const { width } = useElementSize(fallbackRef)

  const containerWidth = computed(() => {
    if (injectedWidth !== null && injectedWidth.value > 0) return injectedWidth.value
    return width.value
  })

  return computed(() => albumTileSize(containerWidth.value, constStore.subRowHeightScale))
}
