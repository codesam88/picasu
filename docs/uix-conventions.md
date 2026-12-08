# UI/UX Conventions

Normative rules for album navigation. Component documentation describes how
the rules are implemented and tests pin the exact behavior.

## Breadcrumbs

- Each album-context view renders one trail, shaped
  `<View> / <Owner> / <path…> / <Album>`.
- `<View>` is the owning listing. `<Owner>` is the username for personal
  contexts, including granted albums; it is absent for global contexts.
- A rendered trail replaces the page title. The title is the fallback only
  when no trail builds.
- A collapsed trail pins the view and owner crumbs, overflows the middle, and
  keeps the tail.
- Every crumb navigates to its own level.

## Roots grid (`/my-albums`)

- The grid contains exactly the user's own root plus one entry per grantor.
- Entries are native grid tiles built from the shared components and sizing:
  title-only, without sections or strips.
- Drill-through is uniform regardless of how many albums a grantor shares.
- Entries are server-emitted and access-derived through the same API, auth,
  and response shapes as albums. The row carries no cover; the tile resolves
  its cover client-side from the topmost granted album.

## Drill-in

- Each hierarchy level is one deep-linkable route rendered as a standard album
  grid.
- Folder tiles use the same chrome as album tiles.
- A granted album renders exactly once; its children appear through its album
  view.
- Ungranted intermediate folders navigate within the drill-in scope and never
  to `/album/<id>`.
- Every destination has one navigation path.

## Cross-cutting

- Granted content never merges into the timeline.
- Revoke, trash, and move-out prune granted entries through the existing
  re-sync.
