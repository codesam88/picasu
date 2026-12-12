---
status: open
type: chore
priority: medium
area: testing
---

# Catalog revision (subtask of quint-event-operation-coverage)

## Problem

The tracking catalogs are short of the code after the baseline landing, and
the gaps are printed but never decided:

- OP-10, OP-11 and OP-12 have no `@operation` tag in `pipeline/merged.qnt`.
- OP-8 (`ALBUM_STATS_CASCADE`) carries a property marked `NO TEST`.
- `specs-check` prints four `no-backing` exemptions on every run.
- There is no modelled-scope/exclusions statement tying the known gaps to
  SCOPE/ASS ids.

## Steps

1. For each untagged operation choose: tag it in the model, exempt it with a
   reason, or drop it from the catalog.
2. Close OP-8's `NO TEST` property with a gate test or record it as an
   accepted gap.
3. Give every `no-backing` exemption an owner and reason, or remove it.
4. Write the modelled-scope and exclusions statement with SCOPE/ASS refs; link
   `quint-albums-as-assets.md` for the album boundary.
5. Re-run `just quint check` and regenerate `docs/eventual-consistency.md`.

## Verification

`just quint check` green with no `specs-check` warning, and the scope
statement committed beside the catalogs it describes.
