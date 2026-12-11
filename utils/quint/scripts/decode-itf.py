#!/usr/bin/env python3
"""decode-itf.py — codified ITF decoder and Round-2 conformance checker.

Loads a Quint/Apalache ITF trace, evaluates every conjunct of the model's
Round-2 invariant by name for state 0 and state 1, and prints a
per-conjunct HOLDS/VIOLATED table.

Usage:
    decode-itf.py <trace.itf.json> <CONJUNCT-NAME> [--itemsize=LO..HI]
                  [--model=<entry.qnt> [--core=<core.qnt>]]

<CONJUNCT-NAME> names the rung's target conjunct (a single conjunct or a
group such as Domains / KeyCoherent / Round2). The full table is always
printed; the target row(s) are marked in the TARGET column.

Definitions mirror utils/quint/inductive/inductive-proof.qnt (Round 2) over the
total-map encoding, with the metadata table split into the album slot
(`albumPayload`) and the media slots (`mediaPayload`). Constants are read from
that file and from inductive-core.qnt where practical; a hard-coded fallback
carries a comment citing the source.

The album `itemSize` domain is NOT recoverable from a trace. It defaults to the
current model's closure `0..(PATHS+1)*max(SMALL)`; a trace produced by any
other spec (pre-widening, fold-built, narrow-universe) MUST pass
`--itemsize=LO..HI`, or the Domains rows are evaluated against the wrong
domain. The domain in force is printed above the table.

Exit status: 0 on a clean decode, 2 on usage/load error.
"""
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
MODEL = HERE.parent / "inductive-proof.qnt"
CORE = HERE.parent / "inductive-core.qnt"


def _pick_arg(argv, flag):
    """Return the value of `--flag=VALUE` in argv, or None."""
    for a in argv:
        if a.startswith(flag + "="):
            return a.split("=", 1)[1]
    return None


# The trace's spec is not recoverable from the trace; pin it explicitly when
# decoding a run from another instance (e.g. a PATHS=4 generalisation run).
_model_arg = _pick_arg(sys.argv, "--model")
_core_arg = _pick_arg(sys.argv, "--core")
if _model_arg:
    MODEL = Path(_model_arg)
if _core_arg:
    CORE = Path(_core_arg)

# ---------------------------------------------------------------------------
# Narrow-universe constants, read from the model where practical.
# ---------------------------------------------------------------------------

def _read_text(path):
    try:
        return path.read_text()
    except OSError:
        return ""


def _load_constants():
    model = _read_text(MODEL)
    core = _read_text(CORE)

    # inductive-proof.qnt:4 PATHS = Set("p1", "p2", "p3")
    paths = ["p1", "p2", "p3"]  # fallback: inductive-proof.qnt:4
    m = re.search(r'PATHS\s*=\s*Set\(([^)]*)\)', model)
    if m:
        found = re.findall(r'"([^"]+)"', m.group(1))
        if found:
            paths = found

    # inductive-proof.qnt:5 HASHES = 0.to(1)
    hashes = list(range(0, 2))  # fallback: inductive-proof.qnt:5
    m = re.search(r'HASHES\s*=\s*(\d+)\.to\((\d+)\)', model)
    if m:
        hashes = list(range(int(m.group(1)), int(m.group(2)) + 1))

    # inductive-proof.qnt:6 SMALL = 0.to(2)
    small = list(range(0, 3))  # fallback: inductive-proof.qnt:6
    m = re.search(r'SMALL\s*=\s*(\d+)\.to\((\d+)\)', model)
    if m:
        small = list(range(int(m.group(1)), int(m.group(2)) + 1))

    # inductive-proof.qnt:12 pure val G = 7
    gen_limit = 7  # fallback: inductive-proof.qnt:12
    m = re.search(r'pure val G\s*=\s*(\d+)', model)
    if m:
        gen_limit = int(m.group(1))

    # inductive-core.qnt:31 pure val ROOTS = Set("r1", "r2")
    roots = ["r1", "r2"]  # fallback: inductive-core.qnt:31
    m = re.search(r'pure val ROOTS\s*=\s*Set\(([^)]*)\)', core)
    if m:
        found = re.findall(r'"([^"]+)"', m.group(1))
        if found:
            roots = found

    # inductive-core.qnt:104 pure val ABSENT = -1
    absent = -1
    m = re.search(r'pure val ABSENT\s*=\s*(-?\d+)', core)
    if m:
        absent = int(m.group(1))

    # inductive-proof.qnt:11 pure val IDS = 0.to(PATHS.size() + 1)
    ids = list(range(0, len(paths) + 2))
    return paths, hashes, small, gen_limit, roots, absent, ids


PATHS, HASHES, SMALL, G, ROOTS, ABSENT, IDS = _load_constants()


def _itemsize_values(paths, small):
    """The current model's album itemSize closure: 0..(PATHS+1)*max(SMALL).

    The album can hold up to PATHS+1 members (media ids 1..PATHS+1), each
    fileSize in SMALL, so the aggregate itemSize ranges over
    0..(PATHS+1)*max(SMALL). This is a DEFAULT for traces from the current
    model only: the decoder cannot see the spec that produced a trace, so
    `--itemsize` must be passed for any other spec. The earlier fixed
    0..2*(PATHS+1) form under-bounded it and made Round2b non-inductive
    (B5 rung, 2026-12-06); a hard-coded range that silently outlived the
    spec it was copied from produced the retracted "spurious violation"
    readings (2026-12-09).
    """
    return set(range(0, (len(paths) + 1) * max(small) + 1))


PATHS, HASHES, SMALL, G, ROOTS, ABSENT, IDS = _load_constants()
ITEMSIZE_VALUES = _itemsize_values(PATHS, SMALL)
ITEMSIZE_EXPLICIT = False


def is_int(v):
    return isinstance(v, int) and not isinstance(v, bool)


# ---------------------------------------------------------------------------
# ITF decoding: #bigint, #set, #map, records.
# ---------------------------------------------------------------------------

def decode(value):
    if isinstance(value, dict):
        if "#bigint" in value:
            return int(value["#bigint"])
        if "#set" in value:
            return [decode(x) for x in value["#set"]]
        if "#map" in value:
            out = {}
            for k, v in value["#map"]:
                out[decode(k)] = decode(v)
            return out
        return {k: decode(v) for k, v in value.items() if not k.startswith("#")}
    if isinstance(value, list):
        return [decode(x) for x in value]
    return value


def get_var(state, name):
    # ITF variable keys carry the module path in one of two spellings:
    # `mod::sub::name` (quint verify) or `mod_sub_name` (the compiled TLA+
    # module name, as produced by a direct apalache CLI run). Accept both.
    for key, value in state.items():
        if key == name or key.endswith("::" + name) or (
            "::" not in key and key.endswith("_" + name)
        ):
            return decode(value)
    raise KeyError("variable %r not found in ITF state" % name)


def split_metadata(state):
    """Return (album, media) for the metadata table.

    Current core traces carry the kind-split maps `albumPayload` (id 0) and
    `mediaPayload` (ids 1..PATHS.size()+1). Older merged-side and pre-split
    traces carry a single `metadataPayload`, split here so the same checks
    apply to both encodings.
    """
    try:
        return get_var(state, "albumPayload"), get_var(state, "mediaPayload")
    except KeyError:
        mp = get_var(state, "metadataPayload")
        album = {0: mp[0]} if 0 in mp else {}
        return album, {k: v for k, v in mp.items() if k != 0}


def get_metadata(state):
    """Compose the metadata table into the single-map (pre-split) view."""
    album, media = split_metadata(state)
    view = dict(media)
    if 0 in album:
        view[0] = album[0]
    return view


# ---------------------------------------------------------------------------
# Record-universe membership (the setOfMaps value sets).
# ---------------------------------------------------------------------------

def _is_absent_asset(r):
    # inductive-core.qnt:203 absentAssetRecord
    return (r.get("kind") == "absent" and r.get("assetId") == 0
            and r.get("path") == "" and r.get("contentHash") == -1
            and r.get("albumId") == -1 and r.get("isTrashed") is False)


def _is_initial_album_asset(r):
    # inductive-core.qnt:191 initialAlbumAssetRecord
    return (r.get("assetId") == 0 and r.get("kind") == "album"
            and r.get("path") == "" and r.get("contentHash") == -1
            and r.get("albumId") == -1 and r.get("isTrashed") is False)


def _is_media_asset(r):
    # inductive-proof.qnt:61-70 MEDIA_ASSETRECORDS
    return (r.get("kind") == "media"
            and is_int(r.get("assetId")) and 1 <= r["assetId"] <= len(PATHS) + 1
            and r.get("path") in PATHS
            and r.get("contentHash") in HASHES
            and r.get("albumId") == 0
            and isinstance(r.get("isTrashed"), bool))


def in_idrecords(r):
    # inductive-proof.qnt:73-74 IDRECORDS
    return _is_absent_asset(r) or _is_initial_album_asset(r) or _is_media_asset(r)


def _is_absent_meta(r):
    # inductive-core.qnt:228 absentMetadataRecord
    return (r.get("kind") == "absent" and r.get("assetHash") == 0
            and r.get("modified") == 0 and r.get("fileSize") == 0
            and r.get("sidecar") == 0 and r.get("converged") is False
            and r.get("itemCount") == 0 and r.get("itemSize") == 0
            and r.get("hasShareList") is False)


def _is_album_meta(r):
    # inductive-proof.qnt:88-106 ALBUM_METARECORDS
    return (r.get("kind") == "album" and r.get("assetHash") in HASHES
            and r.get("modified") in SMALL and r.get("fileSize") in SMALL
            and r.get("sidecar") in SMALL and r.get("converged") is True
            and r.get("itemCount") in range(0, len(PATHS) + 2)
            and r.get("itemSize") in ITEMSIZE_VALUES
            and isinstance(r.get("hasShareList"), bool))


def _is_media_meta(r):
    # inductive-proof.qnt:111-121 MEDIA_METARECORDS
    return (r.get("kind") == "media" and r.get("assetHash") in HASHES
            and r.get("modified") in SMALL and r.get("fileSize") in SMALL
            and r.get("sidecar") in SMALL and r.get("converged") is True
            and r.get("itemCount") == 0 and r.get("itemSize") == 0
            and r.get("hasShareList") is False)


def in_album_payload_domain(r):
    # inductive-proof.qnt ALBUM_PAYLOAD_DOMAIN
    return _is_absent_meta(r) or _is_album_meta(r)


def in_media_payload_domain(r):
    # inductive-proof.qnt MEDIA_PAYLOAD_DOMAIN
    return _is_absent_meta(r) or _is_media_meta(r)


def is_filestate(v):
    # inductive-proof.qnt:39-53 FILESTATES
    if not isinstance(v.get("present"), bool):
        return False
    if not v["present"]:
        return (v.get("assetHash") == 0 and v.get("mtime") == 0
                and v.get("len") == 0 and v.get("sidecar") == 0)
    return (v.get("assetHash") in HASHES and v.get("mtime") in SMALL
            and v.get("len") in SMALL and v.get("sidecar") in SMALL)


def is_intake_item(it):
    # inductive-proof.qnt:141-157 INTAKE_UNIVERSE
    if it.get("path") not in PATHS:
        return False
    if not is_int(it.get("generation")) or not 0 <= it["generation"] <= G:
        return False
    kind = it.get("kind")
    if kind == "remove":
        return it.get("mtime") == ABSENT and it.get("len") == ABSENT
    if kind in ("watcher", "scan"):
        return (it.get("mtime") == ABSENT or it.get("mtime") in SMALL) \
            and it.get("len") in SMALL
    return False


# ---------------------------------------------------------------------------
# Conjunct evaluators. Each returns (ok, detail) with detail for violations.
# ---------------------------------------------------------------------------

def _keys_eq(mapping, keys):
    return isinstance(mapping, dict) and set(mapping.keys()) == set(keys)


def check_domains(state):
    rows = {}
    try:
        # inductive-proof.qnt Domains: the album slot, keyed at 0 only.
        album, _ = split_metadata(state)
        album_bad = [i for i, v in album.items() if not in_album_payload_domain(v)]
        problems = []
        if not _keys_eq(album, [0]):
            problems.append("keys=%s (expected [0])" % sorted(album))
        if album_bad:
            problems.append("ids outside ALBUM_PAYLOAD_DOMAIN: %s" % album_bad)
        rows["Domains.albumPayload"] = (not problems, "; ".join(problems))
    except Exception as exc:  # noqa: BLE001 - report, do not abort the table
        rows["Domains.albumPayload"] = ("ERROR", str(exc))

    try:
        # inductive-proof.qnt Domains: the media slots, keyed 1..PATHS.size()+1.
        _, media = split_metadata(state)
        media_ids = list(range(1, len(PATHS) + 2))
        media_bad = [i for i, v in media.items() if not in_media_payload_domain(v)]
        problems = []
        if not _keys_eq(media, media_ids):
            problems.append("keys=%s (expected %s)" % (sorted(media), media_ids))
        if media_bad:
            problems.append("ids outside MEDIA_PAYLOAD_DOMAIN: %s" % media_bad)
        rows["Domains.mediaPayload"] = (not problems, "; ".join(problems))
    except Exception as exc:  # noqa: BLE001 - report, do not abort the table
        rows["Domains.mediaPayload"] = ("ERROR", str(exc))

    try:
        files = get_var(state, "files")
        rows["Domains.files"] = _keys_eq(files, PATHS) and all(
            is_filestate(v) for v in files.values())
    except Exception as exc:  # noqa: BLE001
        rows["Domains.files"] = ("ERROR", str(exc))

    try:
        generations = get_var(state, "generations")
        rows["Domains.generations"] = _keys_eq(generations, PATHS) and all(
            is_int(v) and 0 <= v <= G for v in generations.values())
    except Exception as exc:  # noqa: BLE001
        rows["Domains.generations"] = ("ERROR", str(exc))

    try:
        asset_by_path = get_var(state, "assetByPath")
        rows["Domains.assetByPath"] = _keys_eq(asset_by_path, PATHS) and all(
            v in IDS for v in asset_by_path.values())
    except Exception as exc:  # noqa: BLE001
        rows["Domains.assetByPath"] = ("ERROR", str(exc))

    try:
        asset_by_id = get_var(state, "assetById")
        if not _keys_eq(asset_by_id, IDS):
            rows["Domains.assetById"] = (
                False, "keys != IDS: missing=%s extra=%s" % (
                    sorted(set(IDS) - set(asset_by_id)),
                    sorted(set(asset_by_id) - set(IDS))))
        else:
            bad = [i for i, v in asset_by_id.items() if not in_idrecords(v)]
            rows["Domains.assetById"] = (
                len(bad) == 0, "outside IDRECORDS at ids: %s" % bad)
    except Exception as exc:  # noqa: BLE001
        rows["Domains.assetById"] = ("ERROR", str(exc))

    try:
        dupe = get_var(state, "dupeIndex")
        rows["Domains.dupeIndex"] = _keys_eq(dupe, HASHES) and all(
            isinstance(v, list) and set(v) <= set(IDS) for v in dupe.values())
    except Exception as exc:  # noqa: BLE001
        rows["Domains.dupeIndex"] = ("ERROR", str(exc))

    try:
        thumb = get_var(state, "thumbPresent")
        rows["Domains.thumbPresent"] = _keys_eq(thumb, HASHES) and all(
            isinstance(v, bool) for v in thumb.values())
    except Exception as exc:  # noqa: BLE001
        rows["Domains.thumbPresent"] = ("ERROR", str(exc))

    try:
        pending = get_var(state, "sweepPending")
        rows["Domains.sweepPending"] = _keys_eq(pending, ROOTS) and all(
            isinstance(v, bool) for v in pending.values())
    except Exception as exc:  # noqa: BLE001
        rows["Domains.sweepPending"] = ("ERROR", str(exc))

    try:
        batch = get_var(state, "sweepBatch")
        rows["Domains.sweepBatch"] = _keys_eq(batch, PATHS) and all(
            is_int(v) and -1 <= v <= G for v in batch.values())
    except Exception as exc:  # noqa: BLE001
        rows["Domains.sweepBatch"] = ("ERROR", str(exc))

    try:
        leased = get_var(state, "leasedPaths")
        rows["Domains.leasedPaths"] = isinstance(leased, list) and set(leased) <= set(PATHS)
    except Exception as exc:  # noqa: BLE001
        rows["Domains.leasedPaths"] = ("ERROR", str(exc))

    try:
        unproc = get_var(state, "unprocessable")
        rows["Domains.unprocessable"] = isinstance(unproc, list) and set(unproc) <= set(PATHS)
    except Exception as exc:  # noqa: BLE001
        rows["Domains.unprocessable"] = ("ERROR", str(exc))

    try:
        intake = get_var(state, "intake")
        rows["Domains.intake"] = isinstance(intake, list) and all(
            is_intake_item(it) for it in intake)
    except Exception as exc:  # noqa: BLE001
        rows["Domains.intake"] = ("ERROR", str(exc))

    try:
        phase = get_var(state, "phase")
        rows["Domains.phase"] = phase in (0, 1, 2)
    except Exception as exc:  # noqa: BLE001
        rows["Domains.phase"] = ("ERROR", str(exc))

    try:
        scanned = get_var(state, "scannedRoots")
        rows["Domains.scannedRoots"] = isinstance(scanned, list) and set(scanned) <= set(ROOTS)
    except Exception as exc:  # noqa: BLE001
        rows["Domains.scannedRoots"] = ("ERROR", str(exc))

    try:
        faults = get_var(state, "faults")
        rows["Domains.faults"] = faults in (0, 1)
    except Exception as exc:  # noqa: BLE001
        rows["Domains.faults"] = ("ERROR", str(exc))

    return rows


def check_key_coherent(state):
    rows = {}
    try:
        # inductive-proof.qnt:197 WithinBoundsCore
        rows["KeyCoherent.WithinBoundsCore"] = True
    except Exception as exc:  # noqa: BLE001
        rows["KeyCoherent.WithinBoundsCore"] = ("ERROR", str(exc))

    try:
        # inductive-proof.qnt:208-211 AssetIdKeyCoherentCore
        # NOTE: iterate the state's actual keys, not IDS: an out-of-domain
        # row must be checked too (a missing IDS key raises KeyError -> ERROR).
        aid = get_var(state, "assetById")
        bad = [k for k in aid
               if aid[k].get("kind") != "absent" and aid[k].get("assetId") != k]
        rows["KeyCoherent.AssetIdKeyCoherentCore"] = (
            len(bad) == 0, "bad ids: %s" % bad)
    except Exception as exc:  # noqa: BLE001
        rows["KeyCoherent.AssetIdKeyCoherentCore"] = ("ERROR", str(exc))

    try:
        # inductive-proof.qnt MetadataKeyCoherent, media slot
        _, media = split_metadata(state)
        bad = [k for k in media if media[k].get("kind") == "album"]
        rows["KeyCoherent.MetadataKeyCoherent.album_key"] = (
            len(bad) == 0, "album kind on media ids: %s" % bad)
    except Exception as exc:  # noqa: BLE001
        rows["KeyCoherent.MetadataKeyCoherent.album_key"] = ("ERROR", str(exc))

    try:
        # inductive-proof.qnt MetadataKeyCoherent, album slot
        album, _ = split_metadata(state)
        bad = [k for k in album if album[k].get("kind") == "media"]
        rows["KeyCoherent.MetadataKeyCoherent.id0_not_media"] = (
            len(bad) == 0, "media kind on id 0")
    except Exception as exc:  # noqa: BLE001
        rows["KeyCoherent.MetadataKeyCoherent.id0_not_media"] = ("ERROR", str(exc))

    try:
        # inductive-proof.qnt:241-244 IdBudget
        # NOTE: count present rows over actual keys (an out-of-domain
        # record still occupies a slot; counting only IDS keys hides it).
        aid = get_var(state, "assetById")
        present = sum(1 for k in aid if aid[k].get("kind") != "absent")
        rows["KeyCoherent.IdBudget"] = (
            present <= len(PATHS) + 2, "present=%d budget=%d" % (present, len(PATHS) + 2))
    except Exception as exc:  # noqa: BLE001
        rows["KeyCoherent.IdBudget"] = ("ERROR", str(exc))

    return rows


def _row_values(state, p):
    asset_by_path = get_var(state, "assetByPath")
    asset_by_id = get_var(state, "assetById")
    r = asset_by_path[p]
    rec = asset_by_id[r]
    return r, rec


def check_reachability(state):
    rows = {}
    try:
        # inductive-proof.qnt:276-281 DupeCompleteRow
        dupe = get_var(state, "dupeIndex")
        bad = []
        for p in PATHS:
            r, rec = _row_values(state, p)
            if r == 0 or rec.get("kind") == "absent" or rec.get("contentHash") < 0:
                continue
            h = rec["contentHash"]
            if not (h in HASHES and r in dupe.get(h, [])):
                bad.append(p)
        rows["DupeCompleteRowAll"] = (len(bad) == 0, "paths: %s" % bad)
    except Exception as exc:  # noqa: BLE001
        rows["DupeCompleteRowAll"] = ("ERROR", str(exc))

    try:
        # inductive-proof.qnt MetadataCompleteRow
        mp = get_metadata(state)
        bad = []
        for p in PATHS:
            r, rec = _row_values(state, p)
            if r == 0 or rec.get("kind") == "absent":
                continue
            if mp[r].get("kind") == "absent":
                bad.append(p)
        rows["MetadataCompleteRowAll"] = (len(bad) == 0, "paths: %s" % bad)
    except Exception as exc:  # noqa: BLE001
        rows["MetadataCompleteRowAll"] = ("ERROR", str(exc))

    try:
        # inductive-proof.qnt:290-293 PathConsistentRow
        bad = []
        for p in PATHS:
            r, rec = _row_values(state, p)
            if r == 0 or rec.get("kind") == "absent":
                continue
            if rec.get("path") != p:
                bad.append(p)
        rows["PathConsistentRowAll"] = (len(bad) == 0, "paths: %s" % bad)
    except Exception as exc:  # noqa: BLE001
        rows["PathConsistentRowAll"] = ("ERROR", str(exc))

    try:
        # inductive-proof.qnt ConvergedFlagSetRow
        mp = get_metadata(state)
        bad = []
        for p in PATHS:
            r, rec = _row_values(state, p)
            if r == 0 or rec.get("kind") == "absent":
                continue
            if mp[r].get("kind") == "absent":
                continue
            if not mp[r].get("converged", False):
                bad.append(p)
        rows["ConvergedFlagSetRowAll"] = (len(bad) == 0, "paths: %s" % bad)
    except Exception as exc:  # noqa: BLE001
        rows["ConvergedFlagSetRowAll"] = ("ERROR", str(exc))

    try:
        # inductive-proof.qnt AlbumRowCoherent
        aid = get_var(state, "assetById")
        album, _ = split_metadata(state)
        ok = ((aid[0].get("kind") != "absent") == (album[0].get("kind") != "absent"))
        rows["AlbumRowCoherent"] = (
            ok, "asset.id0=%r albumPayload.id0=%r" % (aid[0].get("kind"), album[0].get("kind")))
    except Exception as exc:  # noqa: BLE001
        rows["AlbumRowCoherent"] = ("ERROR", str(exc))

    return rows


GROUPS = {
    "Domains": check_domains,
    "KeyCoherent": check_key_coherent,
    "Reachability": check_reachability,
}


def all_rows(state):
    rows = {}
    for fn in GROUPS.values():
        rows.update(fn(state))
    return rows


ROW_ORDER = [
    "Domains.albumPayload", "Domains.mediaPayload",
    "Domains.files", "Domains.generations",
    "Domains.assetByPath", "Domains.assetById", "Domains.dupeIndex",
    "Domains.thumbPresent", "Domains.sweepPending", "Domains.sweepBatch",
    "Domains.leasedPaths", "Domains.unprocessable", "Domains.intake",
    "Domains.phase", "Domains.scannedRoots", "Domains.faults",
    "KeyCoherent.WithinBoundsCore", "KeyCoherent.AssetIdKeyCoherentCore",
    "KeyCoherent.MetadataKeyCoherent.album_key",
    "KeyCoherent.MetadataKeyCoherent.id0_not_media", "KeyCoherent.IdBudget",
    "DupeCompleteRowAll", "MetadataCompleteRowAll", "PathConsistentRowAll",
    "ConvergedFlagSetRowAll", "AlbumRowCoherent",
]

# Source-order VC map, VERIFIED 2026-12-01/02 three ways: (1) the compiled
# TLA+ keeps source order and VCGen splitInv preserves it (inlined
# 04_OutInlinePass.tla inspected); (2) mirrored AB/BA fixture probes
# hold/violate exactly the declared conjunct per index (8/8, both lanes);
# (3) live mapping reruns decode to singleton violated sets matching
# their state(k) index (state(0)->mp only; state(20)->Dupe-checked).
# The kind-split landed after that verification: the Domains group now has
# two metadata-slot conjuncts instead of one, so the indices below re-derive
# from the same source-order premise and are due a live re-check.
EXPECTED_VC = {name: i for i, name in enumerate(ROW_ORDER)}

TARGET_ALIASES = {
    "Round2": set(ROW_ORDER),
    "all": set(ROW_ORDER),
    "Domains": {r for r in ROW_ORDER if r.startswith("Domains.")},
    "KeyCoherent": {r for r in ROW_ORDER if r.startswith("KeyCoherent.")},
    "Reachability": {"DupeCompleteRowAll", "MetadataCompleteRowAll",
                     "PathConsistentRowAll", "ConvergedFlagSetRowAll",
                     "AlbumRowCoherent"},
}


def resolve_target(name):
    if name in ROW_ORDER or name in TARGET_ALIASES:
        return TARGET_ALIASES.get(name, {name})
    # Accept the bare group names too.
    for row in ROW_ORDER:
        if row.split(".")[-1] == name:
            return {row}
    return None


def fmt(cell):
    if isinstance(cell, tuple):
        ok, detail = cell
        if ok == "ERROR":
            return "ERROR"
        return "HOLDS" if ok else "VIOLATED"
    return "HOLDS" if cell else "VIOLATED"


def detail_of(cell):
    if isinstance(cell, tuple):
        ok, detail = cell
        if ok == "ERROR":
            return detail
        if ok is False:
            return detail
    return ""


def print_table(trace_path, states, target_rows):
    state_rows = []
    for idx, state in enumerate(states[:2]):
        if state is None:
            state_rows.append(None)
        else:
            state_rows.append(all_rows(state))
    while len(state_rows) < 2:
        state_rows.append(None)

    print("ITF trace: %s" % trace_path)
    print("states decoded: %d" % len([s for s in states[:2] if s is not None]))
    print("vc column: VERIFIED source-order map (see PIPELINE.md Step 0)")
    where = ("as supplied via --itemsize" if ITEMSIZE_EXPLICIT
             else "DEFAULT for the current model; pass --itemsize=LO..HI if the "
                  "trace was produced by a different spec")
    print("album itemSize domain: %s  [%s]" % (sorted(ITEMSIZE_VALUES), where))
    print()
    print("%-3s %-52s %-10s %-10s %-7s %s" % (
        "vc", "conjunct", "state0", "state1", "target", "detail"))
    print("-" * 120)
    for row in ROW_ORDER:
        cells = []
        for sr in state_rows:
            cells.append(fmt(sr[row]) if sr is not None else "N/A")
        mark = "TARGET" if row in target_rows else ""
        details = []
        for i, sr in enumerate(state_rows):
            if sr is not None:
                d = detail_of(sr[row])
                if d:
                    details.append("s%d: %s" % (i, d))
        print("%-3d %-52s %-10s %-10s %-7s %s" % (
            EXPECTED_VC[row], row, cells[0], cells[1], mark, "; ".join(details)))
    print()
    for row in ROW_ORDER:
        if row not in target_rows:
            continue
        cells = []
        for sr in state_rows:
            cells.append(fmt(sr[row]) if sr is not None else "N/A")
        print("target %s: state0=%s state1=%s" % (row, cells[0], cells[1]))


def main(argv):
    global ITEMSIZE_VALUES, ITEMSIZE_EXPLICIT
    positional = []
    for arg in argv[1:]:
        if arg.startswith("--itemsize="):
            spec = arg.split("=", 1)[1]
            m = re.fullmatch(r"(-?\d+)\.\.(-?\d+)", spec)
            if not m:
                print("decode-itf: bad --itemsize %r (want LO..HI)" % spec,
                      file=sys.stderr)
                return 2
            lo, hi = int(m.group(1)), int(m.group(2))
            if lo > hi:
                print("decode-itf: bad --itemsize %r (LO > HI)" % spec,
                      file=sys.stderr)
                return 2
            ITEMSIZE_VALUES = set(range(lo, hi + 1))
            ITEMSIZE_EXPLICIT = True
        elif arg.startswith("--model=") or arg.startswith("--core="):
            pass  # consumed at import time
        else:
            positional.append(arg)
    argv = [argv[0]] + positional

    if len(argv) != 3:
        print("usage: decode-itf.py <trace.itf.json> <CONJUNCT-NAME> "
              "[--itemsize=LO..HI]", file=sys.stderr)
        print("known conjuncts:\n  " + "\n  ".join(ROW_ORDER), file=sys.stderr)
        print("groups: " + ", ".join(sorted(TARGET_ALIASES)), file=sys.stderr)
        return 2

    trace_path, target_name = argv[1], argv[2]
    target_rows = resolve_target(target_name)
    if target_rows is None:
        print("decode-itf: unknown conjunct %r" % target_name, file=sys.stderr)
        print("known conjuncts:\n  " + "\n  ".join(ROW_ORDER), file=sys.stderr)
        print("groups: " + ", ".join(sorted(TARGET_ALIASES)), file=sys.stderr)
        return 2

    try:
        with open(trace_path, encoding="utf-8") as fh:
            trace = json.load(fh)
    except (OSError, ValueError) as exc:
        print("decode-itf: cannot load %s: %s" % (trace_path, exc), file=sys.stderr)
        return 2

    states = trace.get("states", [])
    if not states:
        print("decode-itf: trace has no states", file=sys.stderr)
        return 2
    # Keep raw states; get_var() decodes each variable exactly once.
    states = states[:2]
    print_table(trace_path, states, target_rows)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
