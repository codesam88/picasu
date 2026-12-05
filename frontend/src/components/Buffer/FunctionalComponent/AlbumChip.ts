import { FunctionalComponent, h } from 'vue'
import { VChip } from 'vuetify/components'

// Define the props interface for AlbumChip
interface AlbumChipProps {
  label: string
  /** Location context for a granted foreign album, e.g. `pepe/nature`. */
  subtitle?: string | null
  maxWidth: string
}

const AlbumChip: FunctionalComponent<AlbumChipProps> = (props) => {
  return h(
    VChip,
    {
      id: 'album-chip',
      density: 'comfortable',
      size: 'small',
      color: 'black',
      variant: 'flat',
      prependIcon: 'mdi-image-album',
      class: 'position-absolute ma-2',
      style: {
        bottom: '0px',
        right: '0px',
        zIndex: 4
      }
    },
    () => [
      h(
        'div',
        {
          class: 'd-flex flex-column',
          style: {
            minWidth: '0'
          }
        },
        [
          h(
            'span',
            {
              class: 'text-truncate',
              style: {
                maxWidth: props.maxWidth
              }
            },
            props.label
          ),
          ...(props.subtitle != null && props.subtitle !== ''
            ? [
                h(
                  'span',
                  {
                    class: 'text-caption text-medium-emphasis text-truncate',
                    style: {
                      maxWidth: props.maxWidth
                    }
                  },
                  props.subtitle
                )
              ]
            : [])
        ]
      )
    ]
  )
}

// Define the props for the component
AlbumChip.props = {
  label: {
    type: String,
    required: true
  },
  subtitle: {
    type: String,
    required: false,
    default: null
  },
  maxWidth: {
    type: String,
    required: true
  }
}

export default AlbumChip
