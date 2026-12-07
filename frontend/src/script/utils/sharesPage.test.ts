import { describe, expect, test } from 'vitest'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'

/// The /shares page hosts both outbound sharing surfaces as tabs. Inbound
/// user shares have no list: they surface as granted roots in My Albums.
/// .vue glue has no mount harness under node vitest, so the placement and
/// wiring contracts are pinned structurally (same convention as
/// sharesTable.test.ts and userManagement.test.ts).
const linksPage = readFileSync(
  resolve(import.meta.dirname, '../../components/Page/LinksPage.vue'),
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

describe('shares page tabs', () => {
  test('offers User Shares and Public Shares tabs', () => {
    expect(linksPage).toMatch(/User Shares/)
    expect(linksPage).toMatch(/Public Shares/)
    expect(linksPage).toMatch(/<UserSharesPanel/)
  })

  test('the public-share table lives in the Public Shares window only', () => {
    expect(linksPage).toMatch(
      /value="public-shares"[\s\S]*?<v-data-table[\s\S]*?<\/v-data-table>|value="public-shares"[\s\S]*?v-data-table/
    )
    expect(linksPage).toMatch(/value="user-shares"[\s\S]*?<UserSharesPanel/)
  })

  test('the User Shares tab is outbound-only', () => {
    expect(userSharesPanel).toMatch(/listOutgoingUserShares/)
    expect(userSharesPanel).not.toMatch(/listIncomingUserShares/)
    expect(userSharesPanel).not.toMatch(/Shared with you/)
    expect(userSharesPanel).not.toMatch(/Incoming/)
  })
})

describe('user shares panel', () => {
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
