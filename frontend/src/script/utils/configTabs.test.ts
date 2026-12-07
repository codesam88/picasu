/// Config tab rearrangement: Server / Users / Invites, Danger Zone in Server tab.
import { describe, expect, test } from 'vitest'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'

const configPage = readFileSync(
  resolve(import.meta.dirname, '../../components/Page/ConfigPage.vue'),
  'utf-8'
)
const advanced = readFileSync(
  resolve(import.meta.dirname, '../../components/Page/Config/AdvancedConfig.vue'),
  'utf-8'
)
const navPanel = readFileSync(
  resolve(import.meta.dirname, '../../components/Page/PageLayout/NavPanel.vue'),
  'utf-8'
)
const galleryBar = readFileSync(
  resolve(import.meta.dirname, '../../components/NavBar/GalleryBars/GalleryBar.vue'),
  'utf-8'
)
const routes = readFileSync(resolve(import.meta.dirname, '../../route/routes.ts'), 'utf-8')

describe('config tab rearrangement', () => {
  test('tabs are Server / Users / Invites with no Administration tab', () => {
    expect(configPage).toMatch(/value="server"/)
    expect(configPage).toMatch(/value="users"/)
    expect(configPage).toMatch(/>Users</)
    expect(configPage).toMatch(/value="invites"/)
    expect(configPage).toMatch(/>Invites</)
    expect(configPage).not.toMatch(/Administration/)
    expect(configPage).not.toMatch(/value="admin"/)
  })

  test('UserManagement renders in users tab, InviteManagement in invites tab', () => {
    expect(configPage).toMatch(/value="users"[\s\S]*?<UserManagement/)
    expect(configPage).toMatch(/value="invites"[\s\S]*?<InviteManagement/)
  })

  test('AdvancedConfig is titled Danger Zone with error styling', () => {
    expect(advanced).toMatch(/text-error">Danger Zone/)
    expect(advanced).not.toMatch(/Advanced Settings/)
  })

  test('Allow Registration lives in Danger Zone, Export Config is a separate Server card', () => {
    expect(advanced).toMatch(/Allow Registration/)
    expect(configPage).not.toMatch(/Allow Registration/)
    expect(configPage).toMatch(/Export Config/)
  })
})

describe('admin nav entry', () => {
  test('config entry is renamed to Admin and hidden from non-admins', () => {
    expect(navPanel).not.toMatch(/title="Config"/)
    // The gate lives on the Admin entry itself, not elsewhere in the panel.
    expect(navPanel).toMatch(/v-if="isAdmin"[\s\S]{0,200}title="Admin"/)
  })

  test('Trash is the last nav entry for everyone', () => {
    const adminIndex = navPanel.indexOf('title="Admin"')
    const trashIndex = navPanel.indexOf('to="/trashed"')
    expect(adminIndex).toBeGreaterThanOrEqual(0)
    expect(trashIndex).toBeGreaterThan(adminIndex)
    // No gate on the Trash row: it renders for admins and users alike.
    const trashLine = navPanel.split('\n').find((line) => line.includes('to="/trashed"')) ?? ''
    expect(trashLine).not.toMatch(/v-if/)
  })

  test('page and document titles call it Admin', () => {
    expect(galleryBar).toMatch(/config:\s*'Admin'/)
    expect(routes).toMatch(/config:\s*'Admin'/)
  })
})

describe('shares moved into the settings modal', () => {
  test('Shares is no longer a nav entry', () => {
    expect(navPanel).toMatch(/to="\/tags"/)
    expect(navPanel).not.toMatch(/title="Shares"/)
    expect(navPanel).not.toMatch(/to="\/shares"/)
    expect(navPanel).not.toMatch(/title="Links"/)
    expect(navPanel).not.toMatch(/title="Sharing"/)
  })

  test('the /shares route and page title are gone', () => {
    expect(routes).toMatch(/tagsRoute/)
    expect(routes).not.toMatch(/sharesRoute/)
    expect(routes).not.toMatch(/shares:\s*'Shares'/)
    expect(galleryBar).not.toMatch(/shares:\s*'Shares'/)
  })

  test('the settings modal hosts the User Shares and Public Shares tabs', () => {
    const settingsModal = readFileSync(
      resolve(import.meta.dirname, '../../components/Modal/UserSettingsModal.vue'),
      'utf-8'
    )
    expect(settingsModal).toMatch(/>User Shares</)
    expect(settingsModal).toMatch(/>Public Shares</)
  })
})

describe('shares tab', () => {
  const shareMgmt = readFileSync(
    resolve(import.meta.dirname, '../../components/Page/Config/ShareManagement.vue'),
    'utf-8'
  )

  test('Shares tab exists for admins', () => {
    expect(configPage).toMatch(/value="shares"/)
    expect(configPage).toMatch(/>Shares</)
  })

  test('ShareManagement renders in the shares window', () => {
    expect(configPage).toMatch(/value="shares"[\s\S]*?<ShareManagement/)
  })

  test('lists every share across albums from the store', () => {
    expect(shareMgmt).toMatch(/for \([^)]*of album\.shareList\)/)
  })

  test('exposes the available share operations', () => {
    expect(shareMgmt).toMatch(/EditShareModal/)
    expect(shareMgmt).toMatch(/ShareDeleteConfirmModal/)
    expect(shareMgmt).toMatch(/\/share\//)
    expect(shareMgmt).toMatch(/copyTextToClipboard/)
    expect(shareMgmt).toMatch(/showCopy/)
    expect(shareMgmt).not.toMatch(/navigator\.clipboard/)
    expect(shareMgmt).not.toMatch(/execCommand/)
  })
})
