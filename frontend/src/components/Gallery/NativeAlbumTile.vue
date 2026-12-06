<template>
  <div
    class="native-album-tile position-relative w-100 h-100 parent"
    :data-testid="testId"
    role="button"
    tabindex="0"
    @click="activate"
    @keydown.enter.prevent="activate"
    @keydown.space.prevent="activate"
  >
    <div class="w-100 h-100 bg-placeholder position-absolute"></div>

    <AlbumFolderPlaceholder v-if="showsFolderMark" :size-px="folderMarkSize" />

    <HoverGradientDiv :mobile="configStore.isMobile" />

    <ThumbhashImage
      v-if="!constStore.disableImg && abstractData.thumbhashUrl !== null"
      :src="abstractData.thumbhashUrl"
    />

    <SmallImageContainer
      v-if="!constStore.disableImg"
      :abstract-data="abstractData"
      :index="index"
      :display-element="displayElement"
      :isolation-id="isolationId"
      :mobile="configStore.isMobile"
      :on-pointerdown="noop"
      :on-pointerup="noop"
      :on-pointerleave="noop"
      :on-click="noop"
    />

    <AlbumChip
      v-if="chipLabel !== null"
      :label="chipLabel"
      :subtitle="chipSubtitle"
      :max-width="maxWidth"
    />
    <ChipsContainer v-else :abstract-data="abstractData" :display-element="displayElement" />
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import AlbumChip from '@/components/Buffer/FunctionalComponent/AlbumChip'
import ChipsContainer from '@/components/Buffer/FunctionalComponent/ChipsContainer'
import SmallImageContainer from '@/components/Buffer/FunctionalComponent/SmallImageContainer'
import ThumbhashImage from '@/components/Buffer/FunctionalComponent/ThumbhashImage'
import AlbumFolderPlaceholder from '@/components/Buffer/FunctionalComponent/AlbumFolderPlaceholder'
import HoverGradientDiv from '@/components/Buffer/FunctionalComponent/HoverGradientDiv'
import { useConstStore } from '@/store/constStore'
import { useConfigStore } from '@/store/configStore'
import { coverServingIds } from '@utils/getter'
import type { DisplayElement, EnrichedUnifiedData, IsolationId } from '@type/types'

const props = withDefaults(
  defineProps<{
    abstractData: EnrichedUnifiedData
    index: number
    isolationId?: IsolationId
    testId?: string
    chipLabel?: string | null
    chipSubtitle?: string | null
    activate?: () => void
    width: number
    height: number
  }>(),
  {
    isolationId: 'mainId',
    testId: undefined,
    chipLabel: null,
    chipSubtitle: null,
    activate: undefined
  }
)

const constStore = useConstStore('mainId')
const configStore = useConfigStore('mainId')

const isolationId = computed<IsolationId>(() => props.isolationId)
const displayElement = computed<DisplayElement>(() => ({
  displayWidth: props.width,
  displayHeight: props.height,
  displayTopPixelAccumulated: 0
}))
const maxWidth = computed(() => `${(props.width - 16) * 0.75}px`)
const folderMarkSize = computed(() => Math.round(Math.min(props.width, props.height) * 0.45))

const showsFolderMark = computed(() => {
  if (props.abstractData.type !== 'album') return false
  const hasCover = coverServingIds(props.abstractData.cover, props.abstractData.coverHash) !== null
  return !hasCover && typeof props.abstractData.thumbhashUrl !== 'string'
})

const noop = (): void => undefined
const activate = (): void => {
  props.activate?.()
}
</script>
