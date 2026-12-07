import { describe, expect, test } from 'vitest'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'

/// The Settings modal hosts both outbound sharing surfaces as tabs. Inbound
/// user shares have no list: they surface as granted roots in My Albums.
/// .vue glue has no mount harness under node vitest, so the placement and
/// wiring contracts are pinned structurally (same convention as
/// sharesTable.test.ts and userManagement.test.ts).
const settingsModal = readFileSync(
  resolve(import.meta.dirname, '../../components/Modal/UserSettingsModal.vue'),
  'utf-8'
)
const frontendConfig = readFileSync(
  resolve(import.meta.dirname, '../../components/Page/Config/FrontendConfig.vue'),
  'utf-8'
)
const publicPanel = readFileSync(
  resolve(import.meta.dirname, '../../components/Page/Config/PublicSharesPanel.vue'),
  'utf-8'
)
const userSharesPanel = readFileSync(
  resolve(import.meta.dirname, '../../components/Page/Config/UserSharesPanel.vue'),
  'utf-8'
)
const adminPanel = readFileSync(
  resolve(import.meta.dirname, '../../components/Page/Config/AdminUserSharesPanel.vue'),
  'utf-8'
)
const configPage = readFileSync(
  resolve(import.meta.dirname, '../../components/Page/ConfigPage.vue'),
  'utf-8'
)

describe('settings modal shares tabs', () => {
  test('offers Frontend, User Shares and Public Shares tabs', () => {
    expect(settingsModal).toMatch(/>Frontend</)
    expect(settingsModal).toMatch(/>User Shares</)
    expect(settingsModal).toMatch(/>Public Shares</)
  })

  test('hosts the shares panels in their windows', () => {
    expect(settingsModal).toMatch(/value="user-shares"[\s\S]*?<UserSharesPanel/)
    expect(settingsModal).toMatch(/value="public-shares"[\s\S]*?<PublicSharesPanel/)
  })

  test('launches Change Password from the Frontend tab, not inline', () => {
    expect(settingsModal).not.toMatch(/<ChangePassword/)
    expect(frontendConfig).toMatch(/data-testid="frontend-change-password"/)
    expect(frontendConfig).toMatch(/showChangePasswordModal = true/)
    expect(frontendConfig).toMatch(/>\s*Change Password\s*</)
  })

  test('no longer imports the removed shares page', () => {
    expect(settingsModal).toMatch(/<PublicSharesPanel/)
    expect(settingsModal).not.toMatch(/LinksPage/)
  })
})

describe('public shares panel', () => {
  test('lives in its own component with the links table', () => {
    expect(publicPanel).toMatch(/<v-data-table/)
    expect(publicPanel).toMatch(/title: 'Access'/)
    expect(publicPanel).toMatch(/<EditShareModal/)
  })
})

describe('user shares panel', () => {
  test('is outbound-only', () => {
    expect(userSharesPanel).toMatch(/listOutgoingUserShares/)
    expect(userSharesPanel).not.toMatch(/listIncomingUserShares/)
    expect(userSharesPanel).not.toMatch(/Shared with you/)
    expect(userSharesPanel).not.toMatch(/Incoming/)
  })

  test('is overview-only: lists and revokes, creation lives in the album dialog', () => {
    expect(userSharesPanel).toMatch(/revokeUserShare/)
    expect(userSharesPanel).toMatch(/listOutgoingUserShares/)
    expect(userSharesPanel).not.toMatch(/createUserShare/)
    expect(userSharesPanel).not.toMatch(/newRecipient/)
    expect(userSharesPanel).not.toMatch(/AlbumPicker/)
  })

  test('renders one flat row per share with a stable testid', () => {
    expect(userSharesPanel).toMatch(/user-share-row-\$\{/)
    expect(userSharesPanel).not.toMatch(/v-list-item/)
  })
})

describe('config Grants tab', () => {
  test('is admin-only and hosts the admin cleanup panel', () => {
    expect(configPage).toMatch(/v-if="isAdmin"[\s\S]{0,120}value="grants"/)
    expect(configPage).toMatch(/value="grants"[\s\S]*?<AdminUserSharesPanel/)
    expect(configPage).not.toMatch(/GrantManagement/)
    expect(configPage).not.toMatch(/<UserSharesPanel/)
  })

  test('sits after Invites and is labelled Grants', () => {
    const invitesIndex = configPage.indexOf('>Invites<')
    const grantsIndex = configPage.indexOf('>Grants<')
    expect(invitesIndex).toBeGreaterThanOrEqual(0)
    expect(grantsIndex).toBeGreaterThan(invitesIndex)
    expect(configPage).not.toMatch(/>Sharing</)
  })

  test('non-admins are left on the Server tab', () => {
    expect(configPage).toMatch(/<v-tab value="server">Server<\/v-tab>/)
    expect(configPage).not.toMatch(/activeTab\.value = 'sharing'/)
  })

  test('admin panel lists and deletes every user share', () => {
    expect(adminPanel).toMatch(/listAllUserShares/)
    expect(adminPanel).toMatch(/adminDeleteUserShare/)
    expect(adminPanel).toMatch(/sharer/)
    expect(adminPanel).toMatch(/recipient/)
  })

  test('admin panel is a table with grantee, grantor, path, access and actions', () => {
    expect(adminPanel).toMatch(/<v-table/)
    expect(adminPanel).toMatch(/>Grantee</)
    expect(adminPanel).toMatch(/>Grantor</)
    expect(adminPanel).toMatch(/>Relative path</)
    expect(adminPanel).toMatch(/>Access</)
    expect(adminPanel).toMatch(/grant-row-\$\{/)
  })
})
