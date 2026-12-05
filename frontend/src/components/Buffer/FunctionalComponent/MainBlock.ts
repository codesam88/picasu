import { DisplayElement, IsolationId } from '@type/types'

import { useDataStore } from '@/store/dataStore'
import { FunctionalComponent, h, PropType } from 'vue'
import ChipsContainer from './ChipsContainer'
import SmallImageContainer from './SmallImageContainer'
import ThumbhashImage from './ThumbhashImage'
import AlbumFolderPlaceholder from './AlbumFolderPlaceholder'
import { coverServingIds } from '@utils/getter'
import { useConstStore } from '@/store/constStore'
import { useAlbumStore } from '@/store/albumStore'

interface MainBlockProps {
  index: number
  displayElement: DisplayElement
  isolationId: IsolationId
  mobile: boolean
  onPointerdown: (event: PointerEvent) => void
  onPointerup: (event: PointerEvent) => void
  onPointerleave: () => void
  onClick: (event: MouseEvent) => void
}

const MainBlock: FunctionalComponent<MainBlockProps> = (props) => {
  const dataStore = useDataStore(props.isolationId)
  const constStore = useConstStore('mainId')
  const abstractData = dataStore.data.get(props.index)

  if (!abstractData) {
    return null
  }

  const chips = []

  const albumInfo =
    abstractData.type === 'album'
      ? useAlbumStore(props.isolationId).albums.get(abstractData.id)
      : undefined
  const grantedTileTestId =
    albumInfo?.grantedBy != null ? `virtual-root-album-${abstractData.id}` : undefined

  // An album with neither a resolvable cover nor a thumbhash has no image to
  // show; mark the grey placeholder as a folder so the tile is identifiable.
  const hasCover =
    abstractData.type === 'album' &&
    coverServingIds(abstractData.cover, abstractData.coverHash) !== null
  const hasThumbhash = typeof abstractData.thumbhashUrl === 'string'

  if (abstractData.type === 'album' && !hasCover && !hasThumbhash) {
    chips.push(
      h(AlbumFolderPlaceholder, {
        sizePx: Math.round(
          Math.min(props.displayElement.displayWidth, props.displayElement.displayHeight) * 0.45
        )
      })
    )
  }

  chips.push(
    h(ChipsContainer, {
      abstractData: abstractData,
      displayElement: props.displayElement
    })
  )

  if (!constStore.disableImg) {
    const thumbhashUrl = abstractData.thumbhashUrl

    if (typeof thumbhashUrl === 'string') {
      chips.push(
        h(ThumbhashImage, {
          index: props.index,
          src: thumbhashUrl
        })
      )
    }

    chips.push(
      h(SmallImageContainer, {
        abstractData: abstractData,
        index: props.index,
        displayElement: props.displayElement,
        isolationId: props.isolationId,
        mobile: props.mobile,
        onPointerdown: props.onPointerdown,
        onPointerup: props.onPointerup,
        onPointerleave: props.onPointerleave,
        onClick: props.onClick
      })
    )
  }
  return h(
    'div',
    {
      class: 'w-100 h-100 position-absolute',
      ...(grantedTileTestId !== undefined ? { 'data-testid': grantedTileTestId } : {})
    },
    chips
  )
}

MainBlock.props = {
  displayElement: {
    type: Object as PropType<DisplayElement>,
    required: true
  },
  isolationId: {
    type: String as PropType<IsolationId>,
    required: true
  },
  index: {
    type: Number,
    required: true
  },
  mobile: {
    type: Boolean,
    required: true
  },
  onPointerdown: {
    type: Function as PropType<(event: PointerEvent) => void>,
    required: true
  },
  onPointerup: {
    type: Function as PropType<(event: PointerEvent) => void>,
    required: true
  },
  onPointerleave: {
    type: Function as PropType<() => void>,
    required: true
  },
  onClick: {
    type: Function as PropType<(event: MouseEvent) => void>,
    required: true
  }
}

export default MainBlock
