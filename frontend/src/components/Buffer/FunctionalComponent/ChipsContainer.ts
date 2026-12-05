import { FunctionalComponent, h, Fragment, PropType } from 'vue'
import ProcessingChip from './ProcessingChip'
import DurationChip from './DurationChip'
import AlbumChip from './AlbumChip'
import FilenameChip from './FilenameChip'
import { EnrichedUnifiedData, DisplayElement } from '@type/types'
import { formatDuration } from '@utils/dater'
import { basename, extname } from 'upath'
import { useConstStore } from '@/store/constStore'
import { useAlbumStore } from '@/store/albumStore'
import { grantedSubPath } from '@/script/utils/userShareGroups'

interface ChipsContainerProps {
  abstractData: EnrichedUnifiedData
  displayElement: DisplayElement
}

/// Location context for a granted album tile: the path below the sharer's
/// root (`pepe/nature` shows as `nature`), omitted for a grantor's own root
/// where the title already names the sharer.
function grantedSubtitle(data: EnrichedUnifiedData): string | null {
  if (data.type !== 'album') return null
  const info = useAlbumStore('mainId').albums.get(data.id)
  if (info?.grantedBy == null) return null
  const subPath = grantedSubPath(info)
  return subPath === '' ? null : subPath
}

const ChipsContainer: FunctionalComponent<ChipsContainerProps> = (props) => {
  const chips = []
  const data = props.abstractData
  const maxWidth = `${(props.displayElement.displayWidth - 16) * 0.75}px`
  const constStore = useConstStore('mainId')

  if (data.type === 'image' || data.type === 'video') {
    if (data.pending) {
      chips.push(h(ProcessingChip))
    }

    // For video, check duration in exif
    // eslint-disable-next-line @typescript-eslint/no-unnecessary-condition
    const duration = data.exif?.duration
    if (duration !== undefined) {
      const formattedDuration = formatDuration(duration)
      chips.push(h(DurationChip, { label: formattedDuration }))
    }

    const file = data.path?.file
    if (constStore.showFilenameChip && file !== undefined) {
      const base = basename(file)
      const filename = basename(base, extname(base))
      chips.push(h(FilenameChip, { label: filename, maxWidth: maxWidth }))
    }

    return h(Fragment, null, chips)
  }

  // Album type
  chips.push(
    h(AlbumChip, {
      label: data.title ?? 'Untitled',
      subtitle: grantedSubtitle(data),
      maxWidth: maxWidth
    })
  )

  // Return all chips wrapped in a Fragment
  return h(Fragment, null, chips)
}

// Define the props for the component with type safety
ChipsContainer.props = {
  abstractData: {
    type: Object as PropType<EnrichedUnifiedData>,
    required: true
  },
  displayElement: {
    type: Object as PropType<DisplayElement>,
    required: true
  }
}

export default ChipsContainer
