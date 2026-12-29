import * as fs from 'fs'
import * as path from 'path'
import { spawn } from 'child_process'
import { createHash, createHmac } from 'crypto'
import { GivenItem } from './types'
import type { APIRequestContext } from '@playwright/test'
import { type WorkerPaths } from './paths'
import { copyPinnedFixture } from './pinnedFixtures'
import { CoverageTracer } from './tracer'

let authToken: string | null = null

export function resetAuthToken(): void {
  authToken = null
}

async function ensureAuthenticated(
  request: APIRequestContext,
  backendUrl: string,
  adminId: string,
  adminPassword: string
): Promise<string> {
  if (authToken) return authToken
  const res = await request.post(`${backendUrl}/post/users/authenticate`, {
    data: { userId: adminId, password: adminPassword },
    headers: { 'Content-Type': 'application/json' }
  })
  if (!res.ok()) throw new Error(`Auth failed: ${res.status()}`)
  authToken = sessionTokenFromLogin(res)
  return authToken
}

/// Read the session JWT out of the login response's `Set-Cookie` header.
/// The token travels HttpOnly (R5): the body carries only the profile.
export function sessionTokenFromLogin(res: { headers: () => Record<string, string> }): string {
  const setCookie = res.headers()['set-cookie']
  if (!setCookie) throw new Error('Auth set no session cookie')
  const pair = setCookie.split(';')[0]
  if (!pair || !pair.startsWith('jwt=')) throw new Error('Auth set no jwt cookie')
  return pair.slice('jwt='.length)
}

function authHeaders(token: string): Record<string, string> {
  return {
    Authorization: `Bearer ${token}`,
    'Content-Type': 'application/json',
    Cookie: `jwt=${token}`
  }
}

interface PhotoManifestEntry {
  output: string
  format?: string
  width?: number
  height?: number
  exif_date?: string
  tags?: string[]
  minimal?: boolean
}

export interface GivenContext {
  vars: Record<string, string>
  namespace?: string
  backendUrl: string
  imageHome: string
  /// Browser-driven HTTP responses recorded by the page.on('response')
  /// listener in interpreter.spec.ts (path + status). Used by the
  /// `api.statuses` assert verb. Fresh per scenario.
  httpStatuses: Array<{ pathname: string; status: number }>
}

export function createGivenContext(namespace?: string): GivenContext {
  return { vars: {}, namespace, backendUrl: '', imageHome: '', httpStatuses: [] }
}

function sanitizeNamespace(name: string): string {
  return name
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-|-$/g, '')
}

/// Resolve a scenario-relative image path under the optional namespace prefix.
/// Shared by the `given:` seeding and the mid-scenario `fs_*` verbs so both
/// address the same file.
export function qualifyPath(relativePath: string, ns?: string): string {
  if (!ns) return relativePath
  const prefix = sanitizeNamespace(ns)
  return path.join(prefix, relativePath)
}

function runTestImageBatch(manifest: PhotoManifestEntry[]): Promise<void> {
  return new Promise((resolve, reject) => {
    // Pre-build snapfab once (just frontend-playwright sets SNAPFAB_BINARY)
    // instead of `cargo run` per scenario: avoids the per-spawn cargo check
    // overhead (~23% measured saving).
    const snapfabBinary = process.env.SNAPFAB_BINARY
    const usePrebuilt =
      typeof snapfabBinary === 'string' &&
      snapfabBinary.length > 0 &&
      fs.existsSync(snapfabBinary) &&
      (() => {
        try {
          fs.accessSync(snapfabBinary, fs.constants.X_OK)
          return true
        } catch {
          return false
        }
      })()
    const proc = usePrebuilt
      ? spawn(snapfabBinary as string, ['batch', '-'], { stdio: ['pipe', 'inherit', 'inherit'] })
      : spawn('cargo', ['run', '-p', 'snapfab', '--quiet', '--', 'batch', '-'], {
          stdio: ['pipe', 'inherit', 'inherit']
        })
    proc.on('error', (err) => reject(new Error(`snapfab batch: ${err.message}`)))
    proc.on('exit', (code) => {
      if (code === 0) resolve()
      else reject(new Error(`snapfab batch exited with code ${code}`))
    })
    proc.stdin.write(JSON.stringify(manifest))
    proc.stdin.end()
  })
}

function tracedRequest(base: APIRequestContext, tracer: CoverageTracer): APIRequestContext {
  return new Proxy(base, {
    get(target, prop) {
      const orig = (target as any)[prop]
      if (typeof orig !== 'function') return orig
      if (['fetch', 'post', 'put', 'get', 'delete'].includes(prop as string)) {
        return async (...args: any[]) => {
          const url = typeof args[0] === 'string' ? args[0] : String(args[0])
          const path = new URL(url).pathname
          const method =
            prop === 'fetch' ? ((args[1] as any)?.method ?? 'GET') : (prop as string).toUpperCase()
          tracer.recordAPI(method, path)
          return orig.apply(target, args)
        }
      }
      return orig.bind(target)
    }
  })
}

export async function executeGiven(
  baseRequest: APIRequestContext,
  given: GivenItem[],
  ctx: GivenContext,
  tracer: CoverageTracer | undefined,
  overridePaths: WorkerPaths,
  auth?: { userId: string; password: string }
): Promise<GivenContext> {
  const {
    IMAGE_HOME: imageHome,
    BACKEND_URL: backendUrl,
    ADMIN_PASSWORD: pathAdminPassword
  } = overridePaths
  // Admin identity for the internal state-building requests. Specs that
  // enroll their own first admin (differently named) pass that identity
  // here; API writes against an empty running store are refused (offline
  // CLI provisioning is outside the harness), so seeding always follows
  // enrollment.
  const adminId = auth?.userId ?? 'admin'
  const adminPassword = auth?.password ?? pathAdminPassword

  const request = tracer ? tracedRequest(baseRequest, tracer) : baseRequest
  const result: GivenContext = {
    vars: { ...ctx.vars },
    namespace: ctx.namespace,
    backendUrl,
    imageHome,
    httpStatuses: ctx.httpStatuses ?? []
  }
  const ns = ctx.namespace

  type SeedEntry = { type: 'dir_album' | 'photo'; qualifiedPath: string; id_as?: string }
  const seedEntries: SeedEntry[] = []
  const photoManifest: PhotoManifestEntry[] = []
  const postIndexMoves: { from: string; to: string }[] = []
  let knownJwtSecret: string | undefined = undefined
  // Declared index album (given `index:` item). When set, the index runs
  // after all seeding, before steps. Position in the given list is irrelevant.
  let declaredIndex: string | undefined = undefined

  for (const item of given) {
    if ('dir_album' in item && item.dir_album) {
      const ga = item as { dir_album: string; id_as?: string }
      const qualified = qualifyPath(ga.dir_album, ns)
      const dirPath = path.join(imageHome, qualified)
      fs.mkdirSync(dirPath, { recursive: true })
      seedEntries.push({ type: 'dir_album', qualifiedPath: qualified, id_as: ga.id_as })
      if (ga.id_as) {
        const ph = path.join(dirPath, '.__test_ph__.jpg')
        photoManifest.push({ output: ph, minimal: true })
      }
    }

    if ('photo' in item && item.photo) {
      const ph = item as {
        photo: string
        id_as?: string
        format?: string
        width?: number
        height?: number
        tags?: string[]
        exif_date?: string
      }
      const qualified = qualifyPath(ph.photo, ns)
      const filePath = path.join(imageHome, qualified)

      const entry: PhotoManifestEntry = { output: filePath, minimal: true }
      if (ph.format) entry.format = ph.format
      if (ph.width) entry.width = ph.width
      if (ph.height) entry.height = ph.height
      if (ph.tags) entry.tags = ph.tags
      if (ph.exif_date) entry.exif_date = ph.exif_date
      photoManifest.push(entry)
      seedEntries.push({ type: 'photo', qualifiedPath: qualified, id_as: ph.id_as })
    }

    if ('remove' in item && item.remove) {
      const qualified = qualifyPath(item.remove, ns)
      const filePath = path.join(imageHome, qualified)
      try {
        fs.unlinkSync(filePath)
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error
      }
    }

    if ('move' in item) {
      const mv = item as { move: string; to: string }
      const fromQualified = qualifyPath(mv.move, ns)
      const toQualified = qualifyPath(mv.to, ns)
      postIndexMoves.push({ from: fromQualified, to: toQualified })
    }

    if ('index' in item && (item as { index?: string }).index) {
      // Last encounter wins; declared index runs after all seeding (below).
      declaredIndex = (item as { index: string }).index
    }

    if ('user' in item && item.user) {
      const u = item as { user: { user_id: string; password: string; admin?: boolean } }
      // First-user enrollment: the launcher sets PICASU_BOOTSTRAP_ADMIN=true,
      // so the first user is enrolled unauthenticated via the bootstrap
      // route and forced admin. There is no `admin` field on the body (the
      // given's flag, if present, is ignored); later users enroll through
      // register/invite flows, not here.
      const createRes = await request.post(`${backendUrl}/post/users/bootstrap`, {
        data: { userId: u.user.user_id, password: u.user.password }
      })
      if (!createRes.ok()) {
        throw new Error(`User creation failed: ${createRes.status()} ${await createRes.text()}`)
      }
      authToken = null
    }

    if ('invite' in item && item.invite) {
      const inv = item as {
        invite: { username?: string; expires_in_hours?: number }
        id_as?: string
      }
      // Mint via the admin API: the plaintext token returns exactly once and
      // only its hash is stored, so it must be captured here for link
      // interpolation. Requires a non-empty store (the minting `user:` given
      // first); API writes against an empty running store are refused.
      const token = await ensureAuthenticated(request, backendUrl, adminId, adminPassword)
      const headers = authHeaders(token)
      const body: Record<string, unknown> = {
        expiresInHours: inv.invite.expires_in_hours ?? 168
      }
      if (inv.invite.username !== undefined) body['username'] = inv.invite.username
      const res = await request.post(`${backendUrl}/post/invites`, { data: body, headers })
      if (!res.ok()) {
        throw new Error(`Invite creation failed: ${res.status()} ${await res.text()}`)
      }
      const created = (await res.json()) as { token: string }
      if (inv.id_as) result.vars[inv.id_as] = created.token
    }

    if ('config' in item && item.config) {
      const cfg = item as {
        config: {
          read_only_mode?: boolean
          auth_key?: string
          fs_notify_watcher?: boolean
          allow_registration?: boolean
        }
      }
      const token = await ensureAuthenticated(request, backendUrl, adminId, adminPassword)
      const headers = authHeaders(token)

      if (cfg.config.read_only_mode !== undefined) {
        const res = await request.fetch(`${backendUrl}/put/admin/config`, {
          method: 'PUT',
          headers,
          data: { readOnlyMode: cfg.config.read_only_mode }
        })
        if (!res.ok()) {
          throw new Error(`Config update failed: ${res.status()} ${await res.text()}`)
        }
      }

      if (cfg.config.fs_notify_watcher !== undefined) {
        const res = await request.fetch(`${backendUrl}/put/admin/config`, {
          method: 'PUT',
          headers,
          data: { fsNotifyWatcher: cfg.config.fs_notify_watcher }
        })
        if (!res.ok()) {
          throw new Error(`Config update failed: ${res.status()} ${await res.text()}`)
        }
      }

      if (cfg.config.allow_registration !== undefined) {
        const res = await request.fetch(`${backendUrl}/put/admin/config`, {
          method: 'PUT',
          headers,
          data: { allowRegistration: cfg.config.allow_registration }
        })
        if (!res.ok()) {
          throw new Error(`Config update failed: ${res.status()} ${await res.text()}`)
        }
      }
    }

    if ('photo_raw' in item && item.photo_raw) {
      const pr = item as {
        photo_raw: string
        format?: string
        width?: number
        height?: number
      }
      const qualified = qualifyPath(pr.photo_raw, ns)
      const filePath = path.join(imageHome, qualified)
      const entry: PhotoManifestEntry = { output: filePath }
      if (pr.format) entry.format = pr.format
      if (pr.width) entry.width = pr.width
      if (pr.height) entry.height = pr.height
      photoManifest.push(entry)
      // Deliberately NOT added to seedEntries — file is placed on disk but
      // no auto-scan is triggered, leaving it unindexed for scan-flow tests.
    }

    if ('source_file' in item && item.source_file) {
      const sf = item as {
        source_file: string
        fixture?: string
        format?: string
        width?: number
        height?: number
        id_as?: string
      }
      // Written OUTSIDE IMAGE_HOME so the file is never auto-indexed; the
      // scenario uploads it through the browser file chooser instead.
      const sourceDir = path.join(overridePaths.DIR, 'source')
      const sourcePath = path.join(sourceDir, sf.source_file)
      if (sf.fixture) {
        // Pinned manifest bytes, for the formats `snapfab batch` cannot encode.
        copyPinnedFixture(sf.fixture, sourcePath)
      } else {
        const entry: PhotoManifestEntry = { output: sourcePath }
        if (sf.format) entry.format = sf.format
        if (sf.width) entry.width = sf.width
        if (sf.height) entry.height = sf.height
        photoManifest.push(entry)
      }
      if (sf.id_as) result.vars[sf.id_as] = sourcePath
    }
  }

  if (photoManifest.length > 0) {
    await runTestImageBatch(photoManifest)
  }

  if (declaredIndex !== undefined) {
    const albumToIndex = declaredIndex
    const token = await ensureAuthenticated(request, backendUrl, adminId, adminPassword)
    const allHeaders = authHeaders(token)

    const indexRes = await request.fetch(`${backendUrl}/post/index/album`, {
      method: 'POST',
      headers: allHeaders,
      data: { album: albumToIndex }
    })
    if (!indexRes.ok()) {
      throw new Error(`Index failed: ${indexRes.status()} ${await indexRes.text()}`)
    }

    let indexed = false
    for (let i = 0; i < 60; i++) {
      const statusRes = await request.fetch(`${backendUrl}/get/index/status`, {
        headers: allHeaders
      })
      if (statusRes.ok()) {
        const status = await statusRes.json()
        if (status.state === 'idle' || status.state === 'completed') {
          indexed = true
          break
        }
      }
      await new Promise((r) => setTimeout(r, 1000))
    }
    if (!indexed) throw new Error('Index did not complete within 60s')

    const wantsIdAs = seedEntries.some((e) => e.id_as !== undefined)
    if (wantsIdAs) {
      const prefetchRes = await request.fetch(`${backendUrl}/get/prefetch`, {
        method: 'POST',
        headers: { ...allHeaders, 'Content-Type': 'application/json' },
        data: {}
      })
      if (!prefetchRes.ok()) {
        throw new Error(`Prefetch failed: ${prefetchRes.status()} ${await prefetchRes.text()}`)
      }
      const prefetchJson = await prefetchRes.json()
      const dataTimestamp: number = prefetchJson.prefetch.timestamp
      const dataToken: string = prefetchJson.token
      const dataRes = await request.fetch(
        `${backendUrl}/get/get-data?timestamp=${dataTimestamp}&start=0&end=100`,
        { headers: { ...allHeaders, Authorization: `Bearer ${dataToken}` } }
      )
      if (!dataRes.ok()) {
        throw new Error(`Get-data failed: ${dataRes.status()} ${await dataRes.text()}`)
      }
      const data = (await dataRes.json()) as any[]

      for (const entry of seedEntries) {
        if (!entry.id_as) continue
        if (entry.type === 'dir_album') {
          const albumId = await findAlbum(request, allHeaders, backendUrl, entry.qualifiedPath)
          if (albumId) result.vars[entry.id_as] = albumId
        } else if (entry.type === 'photo') {
          const assetId = findPhotoAssetId(entry.qualifiedPath, data)
          if (assetId) result.vars[entry.id_as] = assetId
        }
      }
    }
  }

  for (const mv of postIndexMoves) {
    const fromPath = path.join(imageHome, mv.from)
    const toPath = path.join(imageHome, mv.to)

    const fileBuffer = fs.readFileSync(fromPath)
    const hexHash = createHash('sha256').update(fileBuffer).digest('hex')

    fs.mkdirSync(path.dirname(toPath), { recursive: true })
    try {
      fs.renameSync(fromPath, toPath)
    } catch {
      throw new Error(`Failed to move ${fromPath} to ${toPath}`)
    }

    const token = await ensureAuthenticated(request, backendUrl, adminId, adminPassword)
    if (knownJwtSecret) {
      const ext = path.extname(fromPath).slice(1) || 'jpg'
      const ts = Math.floor(Date.now() / 1000)
      const hashJwt = createHashJwt(
        {
          allowOriginal: true,
          hash: hexHash,
          timestamp: ts,
          exp: ts + 300
        },
        knownJwtSecret!
      )

      const url = `${backendUrl}/object/imported/${hexHash.slice(0, 2)}/${hexHash}.${ext}?updated_at=0`
      const dlRes = await request.fetch(url, {
        headers: {
          Authorization: `Bearer ${hashJwt}`,
          Cookie: `jwt=${token}`
        }
      })
      if (dlRes.ok()) {
        throw new Error(
          `Expected import download to fail after file move, but got ${dlRes.status()} for ${url}`
        )
      }
    }
  }

  return result
}

async function findAlbum(
  request: APIRequestContext,
  headers: Record<string, string>,
  backendUrl: string,
  qualifiedPath: string
): Promise<string | null> {
  const res = await request.fetch(`${backendUrl}/get/get-albums`, { headers })
  if (!res.ok()) return null
  const albums = (await res.json()) as any[]
  const match = albums.find((a: any) => a.dirPath && a.dirPath.endsWith(qualifiedPath))
  return match ? String(match.albumId) : null
}

/**
 * Locate a photo in a get-data page by its path and return the row's
 * path-primary `assetId` (the API identity).
 *
 * Rows carry the on-disk path at `abstractData.path.file` (singular, see
 * FileEntrySchema) — not a nested per-view path object — and the identity
 * at row-level `assetId`, not a content `hash`.
 */
export function findPhotoAssetId(qualifiedPath: string, data: any[]): string | null {
  const match = data.find((d: any) => {
    const file = d.abstractData?.path?.file
    return file && file.endsWith(qualifiedPath)
  })
  return match ? String(match.assetId) : null
}

function base64urlEncode(data: Buffer): string {
  return data.toString('base64').replace(/=/g, '').replace(/\+/g, '-').replace(/\//g, '_')
}

function createHashJwt(payload: Record<string, unknown>, secret: string): string {
  const header = base64urlEncode(Buffer.from(JSON.stringify({ alg: 'HS256', typ: 'JWT' })))
  const body = base64urlEncode(Buffer.from(JSON.stringify(payload)))
  const signature = createHmac('sha256', secret).update(`${header}.${body}`).digest()
  return `${header}.${body}.${base64urlEncode(signature)}`
}
