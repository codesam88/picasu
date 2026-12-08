# Frontend Architecture Reference

## Stack Overview

The frontend is a **Vue 3 single-page application** written in **TypeScript**,
built with **Vite**.

| Layer             | Technology              | Role                                              |
| ----------------- | ----------------------- | ------------------------------------------------- |
| Language          | TypeScript              | Type-safe JS; all `.ts` and `.vue` files          |
| UI framework      | Vue 3 (Composition API) | Reactive component system                         |
| Component library | Vuetify 3               | Pre-built UI widgets (`v-overlay`, `v-btn`, etc.) |
| State management  | Pinia                   | Global reactive stores shared across components   |
| Routing           | Vue Router 4            | URL ↔ component mapping, nested routes            |
| HTTP              | Axios                   | API calls to the Rust backend                     |
| Build             | Vite                    | Dev server + production bundler                   |
| Type checking     | vue-tsc                 | TypeScript checking for `.vue` files              |

---

## How Vue Works (fundamentals)

### Single-File Components (.vue)

Every UI piece is a `.vue` file with three sections:

```
<template>   ← HTML-like markup that Vue renders to the DOM
<script>     ← TypeScript logic (Composition API)
<style>      ← Scoped CSS
```

The `<template>` is **reactive**: any variable from `<script>` that changes
causes the DOM to update automatically. You never call render() manually.

### Reactive Primitives

Three building blocks from Vue:

- **`ref(value)`** — a box holding one value. Read it with `.value`; write to
  `.value` to trigger a re-render.
- **`computed(() => expr)`** — a cached derived value. Recomputes
  automatically when its dependencies change. Read-only unless you define a
  getter+setter.
- **`watch(source, fn)`** — runs a side-effect function whenever `source`
  changes.

### Props and Events

Components communicate downward via **props** (parent passes data to child)
and upward via **emits** (child signals events to parent). In this codebase,
Pinia stores are used heavily instead of prop-drilling for shared state.

---

## How Vue Router Works

Vue Router maps URLs to components. This app uses **nested routes**: a parent
component stays on screen while a child component renders inside it.

### `<router-view>`

A `<router-view>` tag in a component's template is a **slot** where the router
inserts the matched child component.

### `useRoute()` / `useRouter()`

- `useRoute()` — returns the current route object: `.params`, `.query`,
  `.meta`, `.name`. Reactive; updates when the URL changes.
- `useRouter()` — returns the router instance for programmatic navigation.

---

## How Pinia Stores Work

A **store** is a globally shared reactive object. Any component can read or
write it; changes propagate to all components that use it.

In this codebase every store is **keyed by isolationId** so the main grid and
the album grid each get their own independent instance:

```
useDataStore('mainId')  // one store instance for the level-1 page
useDataStore('subId')   // separate store instance for the level-3 album
```

Same store name + same ID = same singleton. Different ID = different instance.

---

## How Vuetify's `v-overlay` Works

`v-overlay` is a full-screen layer that renders **outside the normal component
tree** (Vuetify teleports it to `<body>`). It stacks visually using z-index.
Levels 2, 3, and 4 each render as overlays. Closing the overlay (ESC or back
gesture) calls `router.back()`, which pops the URL back one level.

---

## Route Levels

Every page section (timeline, albums, trash, etc.) shares a 2-level nested
route structure, parameterized by `baseName`:

| Level | URL pattern                 | Route name           | Component                          |
| ----- | --------------------------- | -------------------- | ---------------------------------- |
| 1     | `/{baseName}`               | `{baseName}`         | Page component (e.g. `AlbumsPage`) |
| 2     | `/{baseName}/view/:assetId` | `{baseName}ViewPage` | `ViewPage`                         |

**baseName values with the 2-level structure** (built by `createRoute`):
`timeline`, `trashed`, `albums`, `videos`

**Other routes:**

- `my-albums` — the `createRoute` roots page at `/my-albums`, plus the
  sharer-scoped drill-in `/my-albums/:sharer/:subPath(.*)*` (route name
  `myAlbumsSharer`, repeating path makes every folder level deep-linkable);
  the static `/my-albums/view/:assetId` child outranks the `:sharer` param, so
  a sharer literally named `view` is unreachable
- `album` — 2 levels (`/album/:albumId` and `/album/:albumId/view/:assetId`,
  child name `albumViewPage`); `albumId` is the album's asset ID
- `share` — 2 levels (`/share/:albumId-:shareId` and
  `/share/:albumId-:shareId/view/:assetId`, child name `shareViewPage`)
- `tags`, `config`, `links`, `login`, `register` — flat single pages
  (`register` is the first-admin enrollment screen; the boot guard routes
  there only when the anonymous `GET /get/server-info` ping reports
  `enrolled: false` + `enrollmentOpen: true`)

---

## Component Tree

```
App.vue
└── <router-view>  ← renders level 1
    └── {baseName}Page  (e.g. AlbumsPage)
        └── PageTemplate
            └── HomeMain  (isolation-id="mainId")
                └── Home.vue  ← the core grid
                    └── <router-view>  ← renders level 2
                        └── ViewPageMain  (isolation-id="mainId")
                            └── ViewPage.vue  [v-overlay]
                                └── Display.vue
                                    ├── DisplayDesktop / DisplayMobile → media viewer
                                    └── DisplayAlbum.vue
                                        └── <router-view>  ← renders level 3
                                            └── HomeIsolated  [v-overlay]
                                                └── Home.vue  (isolation-id="subId")
                                                    └── <router-view>  ← renders level 4
                                                        └── ViewPageIsolated  (isolation-id="subId")
                                                            └── ViewPage.vue  [v-overlay]
                                                                └── Display.vue
                                                                    ├── DisplayDesktop/DisplayMobile
                                                                    └── DisplayAlbum.vue
                                                                        └── <router-view>  (no level 5)
```

---

## Key Components

### Home.vue

The reusable infinite-scroll photo grid. Used at both level 1 (main page) and
level 3 (inside an album).

- **Props:** `basicString` (filter query), `isolation-id`, `searchString`
- **Contains:** a `<router-view>` that the next overlay level renders into
- **Key behavior:** calls `usePrefetch` on mount to fetch rows from the
  backend

### ViewPage.vue

Full-screen view that shows a single item (photo, video, or album detail).

- Receives `isolation-id` from its parent
- Looks up the route's `:assetId` in `dataStore(isolationId)`
- Renders `Display.vue` which conditionally shows media or album content

### DisplayAlbum.vue

Shown inside `ViewPage.vue` when the current item is an album.

- Shows cover image and metadata card
- Shows an **"Enter Album"** button at level 2, which navigates to level 3
- Contains a `<router-view>` — this is how `HomeIsolated` (level 3) renders on
  top

### HomeIsolated.vue

Level 3 component: a full-screen v-overlay wrapping `Home.vue` with a filter
scoped to one album.

### HomeTemp.vue

A third overlay scope (`isolation-id="tempId"`) used for the move-to-album
selection dialog. Provides a separate grid instance for browsing albums during
item moves.

### AlbumPicker (`Modal/AlbumPicker.vue`)

Shared folder-picker modal used for move/assign/restore, upload target
selection, and the config-page upload-folder browser. It is a `BaseModal`
shell wrapping a Vuetify `v-treeview`; nested items come from `albumStore` via
`parentAlbumId`.

- **Props:** `title` (default `Move to Album`), `action` (default `Move`),
  `conflictMode` (`shown` | `hidden`, default `shown`), `mode` (`assign` |
  `select`, default `assign`), `modelValue`.
- **Tabs:** the picker is split into two tabs, `Global Albums` and (when
  personal albums are enabled) `Personal Albums`. The `Global Albums` tab is
  rooted at `/` (`root:shared`); the `Personal Albums` tab shows one root per
  personal segment, the caller's own first (`My Albums`, `root:personal`)
  followed by any other visible segments. Roots are synthetic: there is no DB
  record for `IMAGE_HOME` or `USERS_HOME/<segment>` itself, and foreign-owned
  personal albums are filtered out. Selecting a root is allowed.
- **Source-tab opening:** when a single source album is known (move/assign on
  one item), the tab containing that source opens and the path to it expands;
  with multi-selection, no source, or select mode, the `Global Albums` tab
  opens and the tree stays fully collapsed.
- **Collapsed by default:** apart from the single-source path above, every
  node starts collapsed.
- **Conflict toggle:** shown only when `conflictMode === 'shown'`; it is a
  compact auto-rename/skip toggle with a persisted per-user default (`rename`
  fallback).
- **Select mode:** when `mode === 'select'` (or `action === 'Select'`), the
  modal emits `select` with the chosen album id (or `null`) and performs no
  move. The config page (`StorageAndSync.vue`) converts the selection into a
  tagged upload-default string: `global/` or `personal/<segment>/` for a root
  (trailing slash selects the root itself) and `global/<rel>` or
  `personal/<segment>/<rel>` for a sub-album. `UploadOptionsModal.vue` uses
  the same picker for an optional target album.
- **Create folder:** the "new album" input and button stay visible in a fixed
  footer below the scroll region and create under the currently selected album
  (disabled while no album is selected).
- **Wrapper:** `AssignAlbumModal.vue` is a thin pass-through that forwards
  `$attrs` to `AlbumPicker`; callers set `title`/`action`/`conflictMode`
  through `modalStore` (`assignAlbumTitle`, `assignAlbumAction`,
  `assignAlbumConflictMode`) or directly on `AlbumPicker` (config page).
  Typical callers: `ItemEditAlbums.vue` (`Assign Album`),
  `ItemBatchEditAlbums.vue`, the trashed-context menus (`Restore to Album`),
  and `StorageAndSync.vue` (`Select Album`, `conflictMode="hidden"`,
  `mode="select"`).

### User sharing (User Shares)

Identity-bound read-only sharing between two users is a **User Share**; a
bearer link is a **Public Share**. The earlier "Personal Share" working title
is retired. User Shares surface in these places:

- **`grantedBy` marker.** `AlbumInfo.grantedBy` (sharer id or `null`) marks a
  foreign personal album that appears only while a live user share covers it.
  `albumStore` keeps such rows (other foreign personal rows are still dropped
  defensively); own and global albums carry `null`.
- **AlbumPicker.** User-shared rows join the Personal Albums tab as one
  synthetic root per sharer (`root:personal:<sharer>`, listed after
  `My Albums`), built from the same `childrenOf`/`pathToAlbum` tree logic — no
  shape change. A user-shared row is never a valid move/assign destination:
  the submit is refused with a message before any request.
- **My Albums grantor entries and drill-in.** `/my-albums` selects root albums
  (`root_album:true`) with `include_personal=true`. Own roots and whole-root
  grants render as ordinary grid tiles. A sharer with only album-scoped grants
  appears once as a native grantor tile (a server-emitted `get-albums` row
  with its `albumId` prefixed `virtual:grantor:`; testid
  `virtual-root-<sharer>`). The tile sits in the grid's scroll flow above the
  virtualized rows and reuses the standard album tile at the standard square
  album size: the topmost granted album's cover with the sharer as title.
  Entry covers resolve through one memoized, sharer-scoped lookup; the
  drill-in keeps reading its own listing snapshot, so opening it never starts
  another cover prefetch. Every such entry opens the sharer's drill-in
  (`/my-albums/:sharer/...`), never a direct album link. The route reuses
  `MyAlbumsPage` with a sharer-scoped prefetch (`sharer=<id>`,
  `include_personal=true`, no `root_album` selector), which admits only
  live-granted albums owned by that sharer. `GrantedAlbumHierarchy` renders
  each level of the folder tree derived client-side from those granted rows
  with the standard album-grid presentation: granted albums are native album
  tiles (`virtual-root-album-<id>`) linking to `/album/<id>`, and intermediate
  folders are native folder tiles with identical chrome that navigate one
  level deeper via the repeatable route path. Granted tiles keep their real
  covers, titles and counts; ungranted intermediates stay non-target folders,
  never album links. The breadcrumb follows the URL, so every level is
  deep-linkable. The drill-in and a granted album view reached from it share
  one trail contract: it starts `My Albums / <sharer> / …`, a granted album
  segment links to `/album/<id>`, an ungranted intermediate links to its
  drill-in level, and a long trail folds its middle into one overflow marker
  under the house shortening rule (pinned head, last three crumbs) so the
  sharer is never collapsed away while another crumb remains visible. The
  drill-in renders that trail inside the toolbar title area instead of a plain
  page title. Every album view whose trail resolves does the same, granted or
  not; an own trail starts `My Albums / <username> / …`, so no separate
  in-content breadcrumb row exists and the trail never repeats the title; the
  title link remains only as the fallback when the album row is missing from
  the store. Before the first album listing resolves the toolbar reserves the
  title slot with a placeholder instead of flashing that fallback title, so
  resolving the trail does not shift the toolbar layout. Revoking the last
  grant removes the entry and the drill-in rows on the next fetch. Timelines
  never merge granted content.
- **Settings modal (`UserSettingsModal.vue`, opened from the user menu).**
  Tabs **Frontend | User Shares | Public Shares**. Frontend hosts the
  `FrontendConfig` preferences. User Shares (`UserSharesPanel.vue`) and Public
  Shares (`PublicSharesPanel.vue`) are plain per-entry tables with no
  collapsing groups: the former lists the caller's outgoing grants (recipient,
  shared item, read-only access, revoke), and creation lives in the album
  Share dialog; the latter lists the bearer's own links (album, description,
  access flags, expiry, edit/delete). Frontend also carries a **Change
  Password** action that opens `ChangePasswordModal.vue` over the settings
  dialog; the password form no longer renders inline under the tabs.
- **Album Share dialog (`ShareAlbumDialog.vue`).** Two options, **User Share |
  Public Share**. User Share is disabled with a visible reason outside the
  caller's own personal tree (global albums and granted albums included) and
  hands off to `CreateUserShareDialog.vue` with the album pre-selected plus a
  scope choice (this album vs. the whole personal library).
- **`/config` → Grants tab.** Admin-only `AdminUserSharesPanel.vue`: list
  every user share and delete per row (`GET /get/admin/user-shares`,
  `DELETE /delete/admin/user-shares`). Non-admin `/config` shows the Server
  tab only.

---

## Data Stores (Pinia, keyed by isolationId)

| Store             | Key              | Contents                                                                                  |
| ----------------- | ---------------- | ----------------------------------------------------------------------------------------- |
| `dataStore`       | `mainId`         | Grid items (photos/videos/albums) matching the level-1 page filter                        |
| `dataStore`       | `subId`          | Grid items matching the current album filter (level 3)                                    |
| `albumStore`      | `mainId`         | **All** albums from `/get/get-albums` — keyed by `albumId`. Shared across all components. |
| `prefetchStore`   | `mainId`/`subId` | Scroll/prefetch state for each grid                                                       |
| `collectionStore` | `mainId`/`subId` | Selected items (edit mode)                                                                |

`albumStore('mainId')` is fetched once per session and contains every album
including sub-albums. `dataStore` only contains what the current page's
`basicString` filter returns.

The cached album set is replaced atomically once a fetch parses and filters
the response, and a gallery unmount only marks it stale rather than emptying
it. The toolbar trail, grantor entries and drill-in tree therefore keep
rendering the previous set until the new one lands; a session teardown drops
it.

`albumStore` keeps the backend's `root` (`global`/`personal`) and `owner`
fields; foreign-owned personal albums are dropped on fetch and again in the
picker. Its `visibleRoots` getter returns `['shared']` (or
`['shared', 'personal']` when signed in) and drives which picker tabs are
shown. `parentAlbumId` builds the nested tree; the synthetic tab roots
(`root:shared`, `root:personal`, `root:personal:<segment>`) are not album
records.

Additional stores exist for configuration (`configStore`), messages
(`messageStore`), uploads (`uploadStore`), tags (`tagStore`), and other
concerns — ~28 stores total.

---

## Isolation IDs

| ID       | Used in                          | Scope                         |
| -------- | -------------------------------- | ----------------------------- |
| `mainId` | Levels 1–2 (main grid + viewer)  | Top-level page                |
| `subId`  | Levels 3–4 (album grid + viewer) | Inside an open album          |
| `tempId` | `HomeTemp`                       | Move-to-album selection modal |

---

## Navigation Rules

| From level       | Click on             | Navigates to                     | Route name                  |
| ---------------- | -------------------- | -------------------------------- | --------------------------- |
| 1 (grid)         | photo/video          | level 2 viewer                   | `{baseName}ViewPage`        |
| 1 (grid)         | album (any page)     | level 3 album grid               | **always `albumsReadPage`** |
| 2 (DisplayAlbum) | "Enter Album" button | level 3 album grid               | `{baseName}ReadPage`        |
| 3 (album grid)   | photo/video          | level 4 viewer                   | `{baseName}ReadViewPage`    |
| 3 (album grid)   | sub-album            | level 3 album grid for sub-album | **always `albumsReadPage`** |
| any              | back gesture / ESC   | one level up                     | `router.back()`             |

---

## Filter System

Filters are string expressions parsed by the Chevrotain lexer (`lexer.ts`).
Each page sets a `basicString` that determines what `dataStore` contains:

| Page         | basicString                                                 |
| ------------ | ----------------------------------------------------------- |
| HomePage     | `and(not(type:"album"), trashed:false)`                     |
| AllPage      | `trashed:false`                                             |
| TrashedPage  | `trashed:true`                                              |
| AlbumsPage   | `and(type:"album", trashed:false, root_album:true)`         |
| VideosPage   | `and(type:"video", trashed:false)`                          |
| HomeIsolated | `and(trashed:false, or(album:"<id>", parent_album:"<id>"))` |

`parent_album:"<id>"` matches album objects whose directory parent is the
given album. It is always false for images/videos.

---

## Config Page (`/config`)

The config page at `ConfigPage.vue` contains:

| Section           | Component              | Features                                                                                                                                                                                                                                                           |
| ----------------- | ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Display           | `FrontendConfig`       | Frontend-only UI preferences (light/dark mode, chips, etc.). Also holds the "Include personal items in timeline" opt-in switch (off by default, remembered per browser): it governs the timeline route only.                                                       |
| Sharing           | `AdminUserSharesPanel` | Admin-only (admin tab): every user share across accounts with per-row delete for cleanup; user shares carry no adjustable permission. Non-admins do not see the tab.                                                                                               |
| Image Paths       | `StorageAndSync`       | Monitored path display, Scan Now button, scan status with counters (scanned/matched/processed/failed), Cancel button. Also has editable `maxUploadSize` and `uploadFolder` fields. Save writes to `PUT /put/admin/config`.                                         |
| Advanced Settings | `AdvancedConfig`       | Read-only mode toggle, disable image processing, JWT auth key                                                                                                                                                                                                      |
| User Management   | `UserManagement`       | Admin-only (admin tab): list users, create a standard user (username + initial password), elevate/demote via `PUT /put/users/admin`, delete users, set another user's password (prompts for the admin's password for re-auth). Non-admin sessions see no controls. |
| Invites           | `InviteManagement`     | Admin-only (admin tab): create an invite (expiry hours + optional username binding), the one-time link is shown once, list invites with status (unused/used/expired), revoke an invite.                                                                            |
| Registration      | (inline card)          | Read-only display of the host-managed `allowRegistration` value (set via `PICASU_ALLOW_REGISTRATION` or `config.toml`, then restart); the panel never writes it.                                                                                                   |

---

## API Calls (frontend → backend)

| Endpoint              | Used by                             | Returns                        |
| --------------------- | ----------------------------------- | ------------------------------ |
| `/get/config`         | `configStore.fetchConfig()`         | Public config (camelCase JSON) |
| `/put/admin/config`   | `configStore.updateConfig()`        | —                              |
| `/put/users/password` | `ChangePassword`                    | —                              |
| `/get/get-albums`     | `albumStore.fetchAlbums()`          | All albums                     |
| `/get/prefetch`       | `usePrefetch`                       | Row layout + dataLength        |
| `/get/get-data`       | grid worker (`toDataWorker.ts`)     | Batch of grid items            |
| `/get/get-rows`       | grid worker (`toDataWorker.ts`)     | Row layout calculation         |
| `/get/get-tags`       | `tagStore.fetchTags()`              | All tags                       |
| `/get/index/status`   | `StorageAndSync.vue` (scan polling) | Album index status             |
| `/post/index/album`   | `StorageAndSync.vue` (scan trigger) | —                              |
| `/post/index/cancel`  | `StorageAndSync.vue` (cancel scan)  | —                              |

The grid uses a Web Worker (`toDataWorker.ts`) to fetch item batches via
`/get/get-data` without blocking the UI. The layout calculation
(`/get/get-rows`) runs first and determines how many rows exist; the worker
then fills them in on demand as the user scrolls.

## Theme Hygiene (tokens only)

Nothing in the frontend pins a theme or hardcodes a color: components inherit
the app theme, and styling goes through Vuetify theme tokens
(`color="primary"`, `rgba(var(--v-theme-on-surface), 0.12)`). Two checks
enforce it:

- ESLint bans static `theme="dark"`/`theme="light"` attributes
  (`vue/no-restricted-static-attribute` in `frontend/eslint.config.mjs`).
- The `theme hygiene` test in
  `frontend/src/components/designStructure.test.ts` scans `src/components/**`
  and `src/style/**` for hex/`rgb()`/`hsl()` literals and bare `white`/`black`
  in style positions. Literals that are fixed by design (photo scrims,
  overlays on imagery, per-theme branches) are listed with a reason in
  `frontend/src/components/designStructure.allowlist.json`; every entry must
  match a current offender, so stale entries fail the test.
