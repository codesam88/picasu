import * as http from 'http'
import * as fs from 'fs'
import * as path from 'path'
import type { Page, Locator } from '@playwright/test'
import { expect } from '@playwright/test'
import { UiWhenItem, UiAssertItem, UiStep } from './types'
import { GivenContext, qualifyPath } from './executeGiven'
import { CoverageTracer, assertionTarget } from './tracer'

// Tiered action timeouts (ms). The E2E harness sets PICASU_WEAK_PWHASH=1, so
// logins are fast; treat these as safety margins for local UI operations.
// Values chosen from measured green runs; adjust only with stated evidence.
export const SMALL_TIMEOUT_MS = 4000
export const LARGE_TIMEOUT_MS = 8000

/** Ping the backend health endpoint and throw a descriptive error if it is unreachable. */
async function assertBackendAlive(backendUrl: string): Promise<void> {
  await new Promise<void>((resolve, reject) => {
    const req = http.get(`${backendUrl}/get/prefetch`, (res) => {
      res.resume()
      // Any response (even 4xx) means the server is alive.
      resolve()
    })
    req.on('error', (err) => {
      reject(
        new Error(
          `Backend at ${backendUrl} is not reachable (${err.message}). ` +
            `The process may have crashed — check logs for details.`
        )
      )
    })
    req.setTimeout(3000, () => {
      req.destroy()
      reject(new Error(`Backend at ${backendUrl} did not respond within 3 s.`))
    })
    req.end()
  })
}

async function resolveLocator(
  page: Page,
  roleLabel: string,
  vars: Record<string, string>
): Promise<Locator> {
  const resolved = interpolate(roleLabel, vars)
  const slashIdx = resolved.indexOf('/')
  if (slashIdx === -1) {
    const role = resolved as any
    return page.getByRole(role)
  }
  const prefix = resolved.slice(0, slashIdx)
  const name = resolved.slice(slashIdx + 1) || undefined
  // testid/ is not an ARIA role — route to getByTestId instead.
  if (prefix === 'testid' && name) {
    return page.getByTestId(name)
  }
  // Exact accessible-name match first: substring matching makes
  // `textbox/Password` hit both `Password` and `Confirm Password` on
  // RegisterPage (strict-mode violation caught by the first-admin DSL
  // scenario), while `button/3` only matches the rating stars as a
  // substring. Vuetify attaches accessible names asynchronously after
  // mount, so wait briefly for an exact hit before deciding; without the
  // wait a too-early count of zero falls back to substring and throws a
  // spurious strict-mode violation.
  const role = prefix as any
  if (!name) return page.getByRole(role)
  const exact = page.getByRole(role, { name, exact: true })
  try {
    await exact.first().waitFor({ state: 'attached', timeout: 2000 })
  } catch {
    return page.getByRole(role, { name })
  }
  if ((await exact.count()) === 1) return exact
  // More than one exact-name hit (e.g. the same confirm button in a closed
  // dialog and in the open one — Vuetify keeps closed dialog content in the
  // DOM): an action can only land on the visible one, so prefer it when it
  // is unique. Anything still ambiguous falls back to substring matching.
  const visibleExact = exact.filter({ visible: true })
  if ((await visibleExact.count()) === 1) return visibleExact
  return page.getByRole(role, { name })
}

export async function executeWhen(
  page: Page,
  when: UiWhenItem[],
  ctx: GivenContext
): Promise<void> {
  page.on('console', (msg) => {
    if (msg.type() === 'log') console.log('[BROWSER]', msg.text())
  })
  for (const step of when) {
    if ('navigate' in step) {
      await page.goto(interpolate(step.navigate, ctx.vars), { timeout: LARGE_TIMEOUT_MS })
    } else if ('click' in step) {
      await (await resolveLocator(page, step.click, ctx.vars)).click()
    } else if ('fill' in step) {
      await (
        await resolveLocator(page, step.fill, ctx.vars)
      ).fill(interpolate(step.value, ctx.vars))
    } else if ('select' in step) {
      await (
        await resolveLocator(page, step.select, ctx.vars)
      ).selectOption(interpolate(step.option, ctx.vars))
    } else if ('submit' in step) {
      await page.keyboard.press('Enter')
    } else if ('keyboard' in step) {
      await page.keyboard.press(step.keyboard)
    } else if ('wait.ms' in step) {
      await page.waitForTimeout(step['wait.ms'])
    } else if ('browser.back' in step) {
      await page.goBack()
    } else if ('click.text' in step) {
      const text = interpolate(step['click.text'], ctx.vars)
      // Wait for the .parent tile containing the text to appear, then
      // dispatch a synthetic click on its #click-handler child.
      // The handler div has pointer-events:none so Playwright cannot
      // click it directly.  Dispatching avoids pointer-event interception
      // from thumbhash placeholders and the hover icon (which enters
      // edit mode instead of navigating).
      const tile = page.locator('.parent').filter({ hasText: text }).first()
      await tile.waitFor({ timeout: 10000 })
      const oldUrl = page.url()
      await tile.locator('#click-handler').dispatchEvent('click')
      // Wait for Vue Router navigation to complete.
      try {
        await page.waitForURL((url) => url.href !== oldUrl, { timeout: LARGE_TIMEOUT_MS })
      } catch {
        // Navigation may not change the URL (e.g. same-page click). Continue.
      }
    } else if ('click.icon' in step) {
      const iconClass = step['click.icon']
      for (let i = 0; i < 5; i++) {
        const btn = page.locator(`button:has(.${iconClass})`)
        if (await btn.isVisible({ timeout: 2000 }).catch(() => false)) {
          await btn.click()
          break
        }
        if (i < 4) {
          // Check backend health before retrying so crashes surface immediately.
          await assertBackendAlive(ctx.backendUrl)
          await page.waitForTimeout(500)
        } else {
          throw new Error(`Icon button with class "${iconClass}" not found after 5 attempts`)
        }
      }
    } else if ('click.first' in step) {
      for (let i = 0; i < 3; i++) {
        await page.locator('.desktop-small-image').first().click()
        try {
          await page.waitForURL(/\/view\//, { timeout: LARGE_TIMEOUT_MS })
          break
        } catch {
          if (i < 2) {
            await page.waitForTimeout(500)
          } else {
            throw new Error('click.first did not navigate to photo detail view')
          }
        }
      }
    } else if ('click.testid' in step) {
      await page.getByTestId(step['click.testid']).click()
    } else if ('click.select_first' in step) {
      // .icon-hover is hidden by `.parent:not(:hover) .child { display:none }` CSS.
      // Playwright's visibility check fires before the mouse moves, so even force:true
      // fails. Dispatch a synthetic click directly to bypass the display:none guard.
      // Tiles unmount/remount during route transitions and prefetch refreshes
      // (BufferRowBlock re-keys on prefetchStore.timestamp), so wait and dispatch in
      // a single browser-side task to avoid a stale-DOM race.
      await page.evaluate(async () => {
        const deadline = Date.now() + 10000
        let icon: HTMLElement | null = null
        while (Date.now() < deadline) {
          icon = document.querySelector<HTMLElement>('.parent .icon-hover')
          if (icon) break
          await new Promise((resolve) => setTimeout(resolve, 100))
        }
        if (!icon) throw new Error('.icon-hover not found in DOM')
        icon.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }))
      })
      // Wait for the edit-mode toolbar (three-dots menu button) to appear
      await page.getByTestId('batch-menu').waitFor({ state: 'visible', timeout: 5000 })
    } else if ('click.select_text' in step) {
      // Same as select_first, but scoped to the `.parent` tile containing
      // the given text. Tile order follows filesystem walk order, so with
      // system folders (e.g. the empty `uploads` dir-album) sharing the grid,
      // first-tile selection can hit the wrong album.
      const text = interpolate(step['click.select_text'], ctx.vars)
      await page.evaluate(async (label: string) => {
        const deadline = Date.now() + 10000
        const needle = label.toLowerCase()
        let icon: HTMLElement | null = null
        while (Date.now() < deadline) {
          const tiles = Array.from(document.querySelectorAll<HTMLElement>('.parent'))
          const tile = tiles.find((t) => t.textContent?.toLowerCase().includes(needle))
          icon = tile?.querySelector<HTMLElement>('.icon-hover') ?? null
          if (icon) break
          await new Promise((resolve) => setTimeout(resolve, 100))
        }
        if (!icon) throw new Error(`.icon-hover not found in tile containing "${label}"`)
        icon.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }))
      }, text)
      // Wait for the edit-mode toolbar (three-dots menu button) to appear
      await page.getByTestId('batch-menu').waitFor({ state: 'visible', timeout: 5000 })
    } else if ('upload.files' in step) {
      const spec = step['upload.files']
      const files = spec.files.map((f) => interpolate(f, ctx.vars))
      const chooserPromise = page.waitForEvent('filechooser')
      await clickTrigger(page, spec.trigger, ctx.vars)
      const chooser = await chooserPromise
      await chooser.setFiles(files)
    } else if ('login' in step) {
      const spec = step['login']
      await page.goto('/login', { timeout: LARGE_TIMEOUT_MS })
      await page.getByPlaceholder('User ID').fill(interpolate(spec.user, ctx.vars))
      await page
        .getByPlaceholder('Password', { exact: true })
        .fill(interpolate(spec.password, ctx.vars))
      await page.getByRole('button', { name: 'Login' }).click()
      await expect(page).toHaveURL(/\/timeline/, { timeout: LARGE_TIMEOUT_MS })
    } else if ('index' in step) {
      const album = interpolate(step['index'], ctx.vars)
      const start = await page.request.post(`${ctx.backendUrl}/post/index/album`, {
        data: { album }
      })
      if (!start.ok()) {
        throw new Error(`Index step failed: ${start.status()} ${await start.text()}`)
      }
      let settled = false
      for (let i = 0; i < 60; i++) {
        const statusRes = await page.request.get(`${ctx.backendUrl}/get/index/status`)
        if (statusRes.ok()) {
          const status = await statusRes.json()
          if (status.state === 'idle' || status.state === 'completed') {
            settled = true
            break
          }
        }
        await page.waitForTimeout(1000)
      }
      if (!settled) throw new Error('Index step did not settle within 60s')
    } else if ('fs_remove' in step) {
      // External delete on the real image home: the e2e backend's watcher
      // observes it and delivers a removal, which the in-process backend
      // harness cannot exercise.
      const qualified = qualifyPath(interpolate(step['fs_remove'], ctx.vars), ctx.namespace)
      fs.rmSync(path.join(ctx.imageHome, qualified), { force: true })
    } else if ('fs_move' in step) {
      const spec = step['fs_move']
      const fromQualified = qualifyPath(interpolate(spec.from, ctx.vars), ctx.namespace)
      const toQualified = qualifyPath(interpolate(spec.to, ctx.vars), ctx.namespace)
      fs.mkdirSync(path.dirname(path.join(ctx.imageHome, toQualified)), { recursive: true })
      fs.renameSync(path.join(ctx.imageHome, fromQualified), path.join(ctx.imageHome, toQualified))
    } else if ('reload' in step) {
      await page.reload()
    } else if ('capture' in step) {
      const spec = step['capture']
      const url = page.url()
      let value = ''
      try {
        const u = new URL(url)
        const segments = u.pathname.split('/').filter(Boolean)
        if (segments.length > 0) {
          value = segments[segments.length - 1]
        }
      } catch {
        value = ''
      }
      ctx.vars[spec.id_as] = value
    } else if ('click.menu' in step) {
      const text = interpolate(step['click.menu'], ctx.vars)
      // Overlay menus (v-menu/v-dialog teleport to body) expose no stable
      // ARIA role for their items, so match the visible text exactly within
      // the overlay layer instead of going through resolveLocator.
      await page.locator('.v-overlay').getByText(text, { exact: true }).first().click()
    } else {
      throw new Error(
        `Unknown when verb in step ${JSON.stringify(step)}. ` +
          `Expected one of: navigate, click, fill, select, submit, keyboard, wait.ms, browser.back, click.text, click.icon, click.first, click.testid, click.select_first, click.select_text, upload.files, login, index, fs_remove, fs_move, reload, capture, click.menu`
      )
    }
  }
}

/**
 * Click the element referenced by a `trigger` spec. Supports the same
 * reference forms as the click verbs: `icon/<class>` (retries up to 5×),
 * `testid/<id>`, and `role/name` (role only if no name given).
 */
async function clickTrigger(
  page: Page,
  trigger: string,
  vars: Record<string, string>
): Promise<void> {
  if (trigger.startsWith('icon/')) {
    const iconClass = trigger.slice('icon/'.length)
    for (let i = 0; i < 5; i++) {
      const btn = page.locator(`button:has(.${iconClass})`)
      if (await btn.isVisible({ timeout: 2000 }).catch(() => false)) {
        await btn.click()
        return
      }
      if (i < 4) {
        await page.waitForTimeout(500)
      }
    }
    throw new Error(`Icon button with class "${iconClass}" not found after 5 attempts`)
  }
  if (trigger.startsWith('testid/')) {
    await page.getByTestId(trigger.slice('testid/'.length)).click()
    return
  }
  if (trigger.startsWith('text/')) {
    await page.getByText(trigger.slice('text/'.length), { exact: false }).first().click()
    return
  }
  await (await resolveLocator(page, trigger, vars)).click()
}

export async function executeAssert(
  page: Page,
  assert: UiAssertItem[],
  ctx: GivenContext,
  tracer?: CoverageTracer
): Promise<void> {
  for (const assertion of assert) {
    const target = assertionTarget(assertion)
    if ('ui.visible' in assertion) {
      tracer?.recordUI('ui.visible', target)
      await expect(await resolveLocator(page, assertion['ui.visible'], ctx.vars)).toBeVisible({
        timeout: SMALL_TIMEOUT_MS
      })
    } else if ('ui.hidden' in assertion) {
      tracer?.recordUI('ui.hidden', target)
      await expect(await resolveLocator(page, assertion['ui.hidden'], ctx.vars)).not.toBeVisible()
    } else if ('ui.disabled' in assertion) {
      tracer?.recordUI('ui.disabled', target)
      await expect(await resolveLocator(page, assertion['ui.disabled'], ctx.vars)).toBeDisabled()
    } else if ('ui.enabled' in assertion) {
      tracer?.recordUI('ui.enabled', target)
      await expect(await resolveLocator(page, assertion['ui.enabled'], ctx.vars)).toBeEnabled()
    } else if ('ui.text' in assertion && 'contains' in assertion) {
      tracer?.recordUI('ui.text', target)
      await expect(await resolveLocator(page, assertion['ui.text'], ctx.vars)).toContainText(
        interpolate(assertion.contains, ctx.vars)
      )
    } else if ('ui.route' in assertion) {
      tracer?.recordUI('ui.route', target)
      await expect(page).toHaveURL(new RegExp(interpolate(assertion['ui.route'], ctx.vars)), {
        timeout: LARGE_TIMEOUT_MS
      })
    } else if ('ui.modal' in assertion) {
      tracer?.recordUI('ui.modal', target)
      // Match only ACTIVE overlays: Vuetify keeps closed dialogs in the DOM
      // (their content stays queryable and even passes visibility checks),
      // so a bare role query counts stale dialogs and trips strict mode on
      // back-to-back flows. The --active class follows dialog state
      // synchronously, independent of enter/leave transitions. Stacked
      // dialogs (e.g. Change Password over Settings) can leave more than one
      // active at once, so "open" means any visible dialog and "closed" means
      // none remain.
      const dialog = page.locator('[role="dialog"].v-overlay--active')
      if (assertion['ui.modal'] === 'open') {
        await expect(dialog.first()).toBeVisible({ timeout: SMALL_TIMEOUT_MS })
      } else {
        await expect(dialog).toHaveCount(0, { timeout: SMALL_TIMEOUT_MS })
      }
    } else if ('ui.toast' in assertion) {
      tracer?.recordUI('ui.toast', target)
      const toastSpec = assertion['ui.toast']
      const snackbar = page.getByRole('status').or(page.locator('.v-snackbar'))
      await expect(snackbar.first()).toBeVisible({ timeout: LARGE_TIMEOUT_MS })
      await expect(snackbar.first()).toContainText(interpolate(toastSpec.contains, ctx.vars), {
        timeout: SMALL_TIMEOUT_MS
      })
    } else if ('ui.aria_snapshot' in assertion) {
      tracer?.recordUI('ui.aria_snapshot', target)
      await expect(page.locator('body')).toMatchAriaSnapshot({
        name: assertion['ui.aria_snapshot']
      })
    } else if ('api.response' in assertion) {
      const spec = assertion['api.response']
      const url = interpolate(spec.url, ctx.vars)
      const method = spec.method ?? 'GET'
      const full = url.startsWith('http') ? url : `${ctx.backendUrl}${url}`
      const run = async (): Promise<void> => {
        const response =
          method === 'GET'
            ? await page.request.fetch(full, {
                headers: interpolateDeep(spec.headers, ctx.vars) as any
              })
            : await page.request.fetch(full, {
                method,
                headers: interpolateDeep(spec.headers, ctx.vars) as any,
                data: interpolateDeep(spec.body, ctx.vars) as any
              })
        const expected = Array.isArray(spec.status) ? spec.status : [spec.status]
        expect(expected).toContain(response.status())
        if (spec.header) {
          const value = response.headers()[spec.header.name.toLowerCase()]
          if (value === undefined) {
            throw new Error(
              `api.response: response missing header "${spec.header.name}" (url: ${url})`
            )
          }
          if (spec.header.equals !== undefined) {
            expect(String(value)).toEqual(String(spec.header.equals))
          }
          if (spec.header.gt !== undefined) {
            expect(Number(value)).toBeGreaterThan(spec.header.gt)
          }
        }
        // Lazily parse the body only when a json/json_absent check is present,
        // so status/header-only probes never pay the parse cost or fail on a
        // non-JSON body.
        if (spec.json !== undefined || spec.json_absent !== undefined) {
          let body: unknown
          try {
            body = await response.json()
          } catch (err) {
            throw new Error(
              `api.response: response body is not JSON (url: ${url}): ${String(err)}`,
              { cause: err }
            )
          }
          // Returns found=false when any segment along the path is missing, so
          // callers can distinguish "path absent" from "path present with value
          // null/undefined-ish".
          const navigate = (path: string): { found: boolean; value: unknown } => {
            const segments = path.split('.')
            let current: unknown = body
            let found = true
            for (const seg of segments) {
              if (seg === '') continue
              if (seg.startsWith('[') && seg.endsWith(']')) {
                const idx = Number(seg.slice(1, -1))
                if (!Array.isArray(current) || idx >= current.length) {
                  found = false
                  return { found, value: undefined }
                }
                current = current[idx]
              } else {
                if (
                  current === null ||
                  typeof current !== 'object' ||
                  !Object.prototype.hasOwnProperty.call(current as Record<string, unknown>, seg)
                ) {
                  found = false
                  return { found, value: undefined }
                }
                current = (current as Record<string, unknown>)[seg]
              }
            }
            return { found, value: current }
          }
          const deepEqual = (a: unknown, b: unknown): boolean => {
            if (a === b) return true
            if (typeof a !== typeof b) return false
            if (a === null || b === null) return a === b
            if (Array.isArray(a) || Array.isArray(b)) {
              if (!Array.isArray(a) || !Array.isArray(b)) return false
              if (a.length !== b.length) return false
              return a.every((v, i) => deepEqual(v, b[i]))
            }
            if (typeof a === 'object' && typeof b === 'object') {
              const ka = Object.keys(a as object)
              const kb = Object.keys(b as object)
              if (ka.length !== kb.length) return false
              return ka.every((k) =>
                deepEqual((a as Record<string, unknown>)[k], (b as Record<string, unknown>)[k])
              )
            }
            return false
          }
          if (spec.json) {
            for (const [path, expected] of Object.entries(spec.json)) {
              const resolvedPath = interpolate(path, ctx.vars)
              const result = navigate(resolvedPath)
              if (!result.found) {
                throw new Error(
                  `api.response: response body missing path "${resolvedPath}" (url: ${url})`
                )
              }
              const expectedValue = interpolateDeep(expected, ctx.vars)
              if (!deepEqual(result.value, expectedValue)) {
                throw new Error(
                  `api.response: json mismatch at "${resolvedPath}" (url: ${url}): expected ${JSON.stringify(
                    expectedValue
                  )}, got ${JSON.stringify(result.value)}`
                )
              }
            }
          }
          if (spec.json_absent !== undefined) {
            const resolvedPath = interpolate(spec.json_absent, ctx.vars)
            const result = navigate(resolvedPath)
            if (result.found) {
              throw new Error(
                `api.response: path "${resolvedPath}" must be absent but was present (value: ${JSON.stringify(
                  result.value
                )}) (url: ${url})`
              )
            }
          }
        }
      }
      if (spec.poll) {
        // Asynchronous delivery (a watcher-observed delete pruning a row): a
        // single fetch would race the backend, so retry until it settles.
        const deadline = Date.now() + LARGE_TIMEOUT_MS
        let lastError: unknown
        for (;;) {
          try {
            await run()
            lastError = undefined
            break
          } catch (err) {
            lastError = err
            if (Date.now() >= deadline) break
            await page.waitForTimeout(200)
          }
        }
        if (lastError) throw lastError
      } else {
        await run()
      }
    } else if ('api.statuses' in assertion) {
      const spec = assertion['api.statuses']
      const url = interpolate(spec.url, ctx.vars)
      let targetPath: string
      try {
        targetPath = new URL(url, 'http://localhost').pathname
      } catch {
        targetPath = url
      }
      const readStatuses = () =>
        (ctx.httpStatuses ?? []).filter((r) => r.pathname === targetPath).map((r) => r.status)
      await expect.poll(() => readStatuses(), { timeout: LARGE_TIMEOUT_MS }).toEqual(spec.equals)
    } else if ('ui.text_visible' in assertion) {
      tracer?.recordUI('ui.text_visible', target)
      await expect(
        page.getByText(interpolate(assertion['ui.text_visible'], ctx.vars)).first()
      ).toBeVisible({ timeout: SMALL_TIMEOUT_MS })
    } else if ('ui.text_hidden' in assertion) {
      tracer?.recordUI('ui.text_hidden', target)
      await expect(
        page.getByText(interpolate(assertion['ui.text_hidden'], ctx.vars)).first()
      ).not.toBeVisible()
    } else if ('ui.count' in assertion) {
      tracer?.recordUI('ui.count', target)
      await expect(page.locator(assertion['ui.count'])).toHaveCount(assertion.equals)
    } else if ('ui.sidebar_visible' in assertion) {
      tracer?.recordUI('ui.sidebar_visible', target)
      await expect(page.locator('#abstractData-col')).toContainText(
        interpolate(assertion['ui.sidebar_visible'], ctx.vars),
        { timeout: SMALL_TIMEOUT_MS }
      )
    } else if ('ui.chip_visible' in assertion) {
      tracer?.recordUI('ui.chip_visible', target)
      await expect(
        page
          .locator('[id="album-chip"], [id="filename-chip"]')
          .filter({ hasText: interpolate(assertion['ui.chip_visible'], ctx.vars) })
          .first()
      ).toBeVisible({ timeout: SMALL_TIMEOUT_MS })
    } else if ('ui.input_value' in assertion) {
      tracer?.recordUI('ui.input_value', target)
      await expect(await resolveLocator(page, assertion['ui.input_value'], ctx.vars)).toHaveValue(
        new RegExp(interpolate(assertion.contains, ctx.vars))
      )
    } else if ('file.contains' in assertion) {
      const filePath = path.join(ctx.imageHome, interpolate(assertion['file.contains'], ctx.vars))
      const needle = interpolate(assertion.text, ctx.vars)
      const content = fs.readFileSync(filePath, 'utf-8')
      if (!content.includes(needle)) {
        throw new Error(
          `file.contains: "${filePath}" does not contain "${needle}".\nFile content:\n${content}`
        )
      }
    } else {
      throw new Error(
        `Unknown assert verb in assertion ${JSON.stringify(assertion)}. ` +
          `Expected one of: ui.visible, ui.hidden, ui.disabled, ui.enabled, ui.text, ui.route, ui.modal, ui.toast, ui.aria_snapshot, api.response, api.statuses, ui.text_visible, ui.text_hidden, ui.count, ui.sidebar_visible, ui.chip_visible, ui.input_value, file.contains`
      )
    }
  }
}

export async function executeSteps(
  page: Page,
  steps: UiStep[],
  ctx: GivenContext,
  tracer?: CoverageTracer
): Promise<void> {
  for (const step of steps) {
    await executeWhen(page, step.when, ctx)
    await executeAssert(page, step.assert, ctx, tracer)
  }
}

function interpolate(value: string, vars: Record<string, string>): string {
  return value.replace(/\$\{(\w+)\}/g, (_, key) => vars[`$${key}`] ?? vars[key] ?? '')
}

/// Deep-interpolate `${var}` across a JSON body (objects, arrays, strings).
/// `api.response` posts invite tokens and ids bound during `given:`; passing
/// the body through uninterpolated sends the literal `${name}` text, which the
/// backend reads as an unknown token (404) instead of the minted one.
function interpolateDeep(value: unknown, vars: Record<string, string>): unknown {
  if (typeof value === 'string') return interpolate(value, vars)
  if (Array.isArray(value)) return value.map((item) => interpolateDeep(item, vars))
  if (value !== null && typeof value === 'object') {
    return Object.fromEntries(
      Object.entries(value as Record<string, unknown>).map(([key, item]) => [
        key,
        interpolateDeep(item, vars)
      ])
    )
  }
  return value
}
