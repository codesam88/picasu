import { describe, expect, it, vi } from 'vitest'
import { page, userEvent } from 'vitest/browser'
import { render } from 'vitest-browser-vue'
import { defineComponent, h } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import UploadOptionsModal from './UploadOptionsModal.vue'
import { createTestVuetify } from '@/components/testing/browserSetup'
import { useAlbumStore } from '@/store/albumStore'
import { useSessionStore } from '@/store/sessionStore'
import { useConfigStore } from '@/store/configStore'
import { useModalStore } from '@/store/modalStore'
import { useUploadStore } from '@/store/uploadStore'

vi.mock('@/db/settingsDb', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/db/settingsDb')>()
  return {
    ...actual,
    getOnConflict: vi.fn().mockResolvedValue(null),
    storeOnConflict: vi.fn().mockResolvedValue(undefined)
  }
})

const RouteView = defineComponent({ render: () => h('div') })

function createTestRouter() {
  return createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', name: 'timeline', component: RouteView }]
  })
}

async function mountUploadOptions() {
  const pinia = createPinia()
  setActivePinia(pinia)

  const sessionStore = useSessionStore('mainId')
  sessionStore.profile = { userId: 'user1', admin: false }

  const configStore = useConfigStore('mainId')
  configStore.config = {
    limits: {},
    readOnlyMode: false,
    fsNotifyWatcher: true,
    personalAlbumsEnabled: false,
    authKey: null,
    uploadFolder: null,
    maxUploadSize: 104857600,
    autoRenameUploads: true
  }

  const albumStore = useAlbumStore('mainId')
  albumStore.fetched = true
  albumStore.albums = new Map([
    [
      'gr',
      {
        albumId: 'gr',
        albumName: 'Images',
        shareList: new Map(),
        displayName: 'Images',
        dirPath: '',
        root: 'global',
        owner: null,
        parentAlbumId: null
      }
    ]
  ])

  const modalStore = useModalStore('mainId')
  modalStore.showUploadOptionsModal = true

  const uploadStore = useUploadStore('mainId')
  uploadStore.pendingFiles = []

  const router = createTestRouter()
  await router.push('/')
  await router.isReady()

  const Host = defineComponent({
    setup() {
      return () => h(UploadOptionsModal)
    }
  })

  const result = await render(Host, {
    global: {
      plugins: [createTestVuetify(), pinia, router],
      stubs: { transition: false, 'transition-group': false }
    }
  })

  return { modalStore, result }
}

describe('UploadOptionsModal nested Escape', () => {
  it('Escape with the new-folder prompt open closes the prompt only', async () => {
    const { result } = await mountUploadOptions()

    await expect.element(page.getByText('Upload Options')).toBeVisible()

    // Open the target album picker.
    await page.getByText('Browse').click()
    await expect.element(page.getByTestId('picker-cancel')).toBeVisible()

    // Select the root so "New folder" is enabled, then open the nested prompt.
    await page.getByTestId('picker-node-root:shared').click()
    await expect.element(page.getByText('New folder')).toBeEnabled()
    await page.getByText('New folder').click()
    await expect.element(page.getByText('Create')).toBeVisible()

    await userEvent.keyboard('{Escape}')

    // Prompt closes...
    await expect.element(page.getByText('Create')).not.toBeInTheDocument()
    // ...picker stays open...
    await expect.element(page.getByTestId('picker-cancel')).toBeVisible()
    // ...outer UploadOptions modal stays open.
    await expect.element(page.getByText('Upload Options')).toBeVisible()

    await result.unmount()
  })

  it('Escape with no prompt open closes the picker only', async () => {
    const { result } = await mountUploadOptions()

    await expect.element(page.getByText('Upload Options')).toBeVisible()

    await page.getByText('Browse').click()
    await expect.element(page.getByTestId('picker-cancel')).toBeVisible()

    await userEvent.keyboard('{Escape}')

    await expect.element(page.getByTestId('picker-cancel')).not.toBeInTheDocument()
    await expect.element(page.getByText('Upload Options')).toBeVisible()

    await result.unmount()
  })
})
