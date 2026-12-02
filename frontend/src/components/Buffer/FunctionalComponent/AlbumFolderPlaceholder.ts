import { FunctionalComponent, h } from 'vue'
import { VIcon } from 'vuetify/components'
import { ALBUM_EMPTY_ICON } from '@utils/emptyState'

interface AlbumFolderPlaceholderProps {
  sizePx: number
}

/**
 * Folder mark for an album tile that has no cover to serve. Shares the tile
 * box with the cover image it replaces, so the layout does not move. Uses the
 * album empty-state mark so an empty album reads the same at tile and page
 * level.
 */
const AlbumFolderPlaceholder: FunctionalComponent<AlbumFolderPlaceholderProps> = (props) => {
  return h(
    'div',
    {
      class: 'd-flex align-center justify-center w-100 h-100 position-absolute',
      'data-testid': 'album-folder-placeholder',
      style: {
        zIndex: 1,
        pointerEvents: 'none'
      }
    },
    [h(VIcon, { icon: ALBUM_EMPTY_ICON, size: props.sizePx, color: 'grey' })]
  )
}

AlbumFolderPlaceholder.props = {
  sizePx: {
    type: Number,
    required: true
  }
}

export default AlbumFolderPlaceholder
