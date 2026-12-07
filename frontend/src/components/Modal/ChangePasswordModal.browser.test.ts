import { describe, expect, it } from 'vitest'
import { page, userEvent } from 'vitest/browser'
import { render } from 'vitest-browser-vue'
import { createPinia, setActivePinia } from 'pinia'
import ChangePasswordModal from './ChangePasswordModal.vue'
import { createTestVuetify } from '@/components/testing/browserSetup'
import { useModalStore } from '@/store/modalStore'

/// The password form opens on demand from the Settings modal's Frontend tab
/// rather than rendering under every tab. Dialog content is teleported to
/// document.body by Vuetify; `page` locators are body-scoped.
async function mountModal() {
  const pinia = createPinia()
  setActivePinia(pinia)

  const modalStore = useModalStore('mainId')
  modalStore.showChangePasswordModal = true

  const result = await render(ChangePasswordModal, {
    global: {
      plugins: [createTestVuetify(), pinia],
      // VTU stubs transitions by default; Vuetify's dialog focuses its
      // content in the `afterEnter` hook, which a stub never fires.
      stubs: { transition: false, 'transition-group': false }
    }
  })

  return { modalStore, result }
}

describe('ChangePasswordModal', () => {
  it('opens with the current, new and confirm fields', async () => {
    const { result } = await mountModal()

    await expect.element(page.getByRole('dialog')).toBeVisible()
    await expect.element(page.getByLabelText('Current Password')).toBeVisible()
    await expect.element(page.getByLabelText('New Password')).toBeVisible()
    await expect.element(page.getByLabelText('Confirm New Password')).toBeVisible()
    await expect.element(page.getByRole('button', { name: 'Change' })).toBeVisible()

    await result.unmount()
  })

  it('closes from the close button without touching the settings modal', async () => {
    const { modalStore, result } = await mountModal()

    await expect.element(page.getByRole('dialog')).toBeVisible()

    await page.getByTestId('modal-close').click()

    await expect.element(page.getByRole('dialog')).not.toBeInTheDocument()
    expect(modalStore.showChangePasswordModal).toBe(false)

    await result.unmount()
  })

  it('closes on cancel without touching the settings modal', async () => {
    const { modalStore, result } = await mountModal()

    await expect.element(page.getByRole('dialog')).toBeVisible()

    await page.getByRole('button', { name: 'Cancel' }).click()

    await expect.element(page.getByRole('dialog')).not.toBeInTheDocument()
    expect(modalStore.showChangePasswordModal).toBe(false)

    await result.unmount()
  })

  it('closes on Escape', async () => {
    const { modalStore, result } = await mountModal()

    await expect.element(page.getByRole('dialog')).toBeVisible()

    await userEvent.keyboard('{Escape}')

    await expect.element(page.getByRole('dialog')).not.toBeInTheDocument()
    expect(modalStore.showChangePasswordModal).toBe(false)

    await result.unmount()
  })
})
