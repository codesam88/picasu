---
status: done
type: feature
priority: high
area: backend
---

## Notes

Two-tier derivatives, fresh-install only (no migration, remove old single-file
paths):
- Thumb (grid): short side 320, JPEG q75, 4:2:0, at
  `object/thumb/<hh>/<hash>.jpg`.
- Preview (viewer): short side 1080 no-upscale, JPEG q80, 4:2:0, at
  `object/preview/<hh>/<hash>.jpg`.
- Video poster unified to short 1080 (was 1280), same preview encoder/paths.
  Video mp4 unchanged.
- Explicit JPEG encoder with quality + 4:2:0 (replace `save_with_format`
  default 4:4:4).
- Frontend: `processSmallImage` -> thumb URL, `processImage` -> preview URL;
  cache keys must distinguish tiers.
- Mutations (rotate/regenerate/delete) regenerate/remove both tiers;
  thumbhash/phash from preview.
- Remove dead code: old `compressed_path` single-file scheme, asset-addressed
  regenerate path, 720 assumptions.

## Implementation steps

1. Backend gen: `process/thumbnail.rs` split thumb/preview, explicit encoder,
   keep `write_atomically`; `process/misc.rs` reuse `small_width_height`;
   `process/video.rs` poster 1080 via shared encoder.
2. Paths: `model/abstract_data.rs` `thumb_path()`/`preview_path()`
   (`object/thumb/`, `object/preview/`); drop `compressed_path` for images;
   update parents/helpers.
3. Serving: `router/get/get_img.rs` serve both prefixes under `GuardHash`;
   `router/cache.rs` verify `/object` cover; OpenAPI update.
4. Frontend: `getter.ts` tier param, `toImgWorker.ts` tier URLs + tier-aware
   caches, `SmallImageContainer` vs `Display.vue` wiring, `imgStore.ts` keys.
5. Mutations: rotate from preview, regen both, delete both with `DUPE_INDEX`
   rule.
6. Tests/docs: `torn_thumbnail`, `rotation`, `backend_api`, `authz`, frontend
   getter/worker tests; `docs/design.md`, `docs/frontend.md`.
