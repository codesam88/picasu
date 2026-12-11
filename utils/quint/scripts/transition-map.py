#!/usr/bin/env python3
"""Regenerate scripts/transition-map.tsv from an Apalache TransitionFinderPass dump.

The transition index used by `search.transitionFilter` (`1->a..1->b`) is the
position of a `Next$` declaration in the pass output. The pass sorts the
transitions by their internal expression id, which is NOT the source order of
the `any { ... }` branches in `stepCompletion` (the id is assigned during
inlining). So the index -> branch map must be read out of the pass, not derived
from the source.

This script reads:

  * the compiled TLA+ (`quint compile --target tlaplus`), whose
    `stepCompletion` body lists the branches in source order with their source
    line numbers, and
  * the `10_OutTransitionFinderPass.json` intermediate, whose `Next$NNNN`
    declarations carry the source line of the branch they were sliced from,

and emits `index  phase  action  args  batch`.

Building the intermediate needs a patched Apalache jar: the stock
`--write-intermediate=true` dies writing the InlinePass JSON (the inlined
module's JSON exceeds the ~2 GB Java array limit at the 40 GB lane envelope).
`transition-map-patch/` carries the one-class patch and `build-patched-jar.sh`.

Usage:
  python3 scripts/transition-map.py <compiled.tla> <10_OutTransitionFinderPass.json> <out.tsv>
"""
import json
import re
import sys

P = "inductive_proof_pipeline_merged_"

# Branches whose action is a bare conjunction (`all { phase == k, Skip }`,
# `RemoveIdOnly("p1")`, ...) do not carry a `Stay(...)` wrapper and their
# source line is the `q_step` declaration, so they are keyed by hand from the
# pass body. Everything else is resolved through the source line.
BARE = {
    303: (1, "CrashReboot", ""),
    304: (1, "ThumbLossReboot", ""),
    305: (1, "DbLossReboot", ""),
    313: (1, "BeginScan", ""),
    314: (2, "CompleteScan", '"r1"'),
    315: (2, "CompleteScan", '"r2"'),
}


def branch_ranges(lines):
    """Yield (start_line, end_line, text) for each top-level disjunct."""
    sc = next(i for i, l in enumerate(lines) if l.startswith(P + "stepCompletion =="))
    start = sc + 2  # 1-based line of the first body line
    end = start
    for i in range(sc + 1, len(lines)):
        if re.match(r"^%s[A-Za-z0-9_]+ ==" % re.escape(P), lines[i]) or re.match(r"^\(\*", lines[i]):
            end = i + 1
            break
    branches = []
    cur = None
    for ln in range(start, end + 1):
        s = lines[ln - 1]
        is_start = (
            ln == start
            or re.match(r"^\s*\\/ \(%sphase = \d" % re.escape(P), s)
            or re.match(r"^\s*\\/ %s[A-Za-z]" % re.escape(P), s)
        )
        if is_start:
            if cur:
                branches.append(cur)
            cur = {"line": ln, "text": s}
        elif cur is not None:
            cur["text"] += " " + s.strip()
    if cur:
        branches.append(cur)
    return branches


def parse_branch(text):
    ph = re.search(r"phase = (\d)", text)
    ph = int(ph.group(1)) if ph else None
    for pat in (
        r"Stay\(\(\s*%s([A-Za-z0-9_]+)\(([^()]*)\)\)\)" % re.escape(P),
        r"Stay\(\(\s*%s([A-Za-z0-9_]+)\s*\)\)" % re.escape(P),
        r"\\/\s*%s([A-Za-z][A-Za-z0-9_]*)\(([^()]*)\)" % re.escape(P),
        r"\\/\s*%s([A-Za-z][A-Za-z0-9_]*)" % re.escape(P),
        r"/\\\s*%s([A-Za-z][A-Za-z0-9_]*)\(([^()]*)\)" % re.escape(P),
        r"/\\\s*%s([A-Za-z][A-Za-z0-9_]*)\s*\)" % re.escape(P),
    ):
        m = re.search(pat, text)
        if m:
            return ph, m.group(1), m.group(2) if m.lastindex >= 2 else ""
    return ph, None, None


def source_lines(expr, acc):
    if isinstance(expr, dict):
        s = expr.get("source")
        if isinstance(s, dict):
            ln = s.get("from", {}).get("line")
            if ln:
                acc.append(ln)
        for v in expr.values():
            source_lines(v, acc)
    elif isinstance(expr, list):
        for v in expr:
            source_lines(v, acc)


def batch(i):
    return "0:99" if i <= 99 else "100:199" if i <= 199 else "200:299" if i <= 299 else "300:365"


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    tla_path, json_path, out_path = sys.argv[1:4]
    lines = open(tla_path).read().split("\n")
    branches = branch_ranges(lines)
    info = [parse_branch(b["text"]) for b in branches]
    line2b = {}
    for i, b in enumerate(branches):
        line2b[b["line"]] = i
        line2b[b["line"] + 1] = i

    module = json.load(open(json_path))["modules"][0]
    nexts = {d["name"]: d for d in module["declarations"] if d.get("name", "").startswith("Next$")}
    if len(nexts) != 366:
        sys.exit("expected 366 Next$ declarations, found %d" % len(nexts))

    rows = []
    for i in range(366):
        acc = []
        source_lines(nexts["Next$%04d" % i]["body"], acc)
        cand = [l for l in acc if l in line2b]
        if cand:
            ph, act, args = info[line2b[cand[0]]]
        else:
            ph, act, args = BARE[i]
        rows.append((i, ph, act, args, batch(i)))

    with open(out_path, "w") as f:
        f.write("index\tphase\taction\targs\tbatch\n")
        for r in rows:
            f.write("\t".join(map(str, r)) + "\n")
    print("wrote %s (%d transitions)" % (out_path, len(rows)))


if __name__ == "__main__":
    main()
