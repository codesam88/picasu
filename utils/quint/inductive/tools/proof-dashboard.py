#!/usr/bin/env python3
"""Proof dashboard: TypeOK preservation verdicts as a conjunct x
transition-batch grid.

Reads every series-*.tsv in the lane log dir (rows: vc, batch, rc, wall,
verdict, inv-line), classifies each (vc, batch) cell by its LATEST row,
renders an SVG grid + prints an ASCII version.

Verdict classes:
  holds     green   — the invariant line says "holds" (cap-truncated rows
                      count: the check-2 verdict was already recorded)
  violated  red     — the invariant line says "violated" (counterexample)
  no-verdict gray  — run ended without a check-2 verdict
  died      dark    — connection dropped / OOM without a check-2 verdict

Usage: proof-dashboard.py [out.svg]
"""
import glob, os, sys
from collections import defaultdict

LOGDIR = os.environ.get("APALACHE_LANE_DIR", os.path.expanduser("~/.cache/apalache-lane")) + "/logs"
OUT = sys.argv[1] if len(sys.argv) > 1 else LOGDIR + "/proof-dashboard.svg"

BATCHES = ["0-99", "100-199", "200-299", "300-371"]
cells = {}  # (vc, batch) -> (cls, wall)
for path in sorted(glob.glob(LOGDIR + "/series-*.tsv")):  # later files override
    for line in open(path):
        parts = line.rstrip("\n").split("\t")
        if len(parts) < 6 or parts[0].startswith("series"):
            continue
        vc, batch, rc, wall, verdict, inv = parts[0], parts[1], parts[2], parts[3], parts[4], parts[5]
        if (vc, batch) in cells and "violated" in cells[(vc, batch)][0]:
            continue  # keep a found counterexample over a later rerun artifact
        try:
            w = int(wall.rstrip("s"))
        except ValueError:
            w = 0
        if "violated" in inv:
            cls = "violated"
        elif "holds" in inv:
            cls = "holds"
        elif verdict in ("Connection dropped", "out of heap", "Unknown"):
            cls = "died"
        else:
            cls = "no-verdict"
        cells[(vc, batch)] = (cls, w)

VCS = sorted({k[0] for k in cells})
STYLE = {
    "holds":     ("#59a14f", "holds"),
    "violated":  ("#e15759", "violated"),
    "no-verdict": ("#cccccc", "no verdict"),
    "died":      ("#333333", "died"),
}
counts = defaultdict(int)
for (vc, b), (cls, _) in cells.items():
    counts[cls] += 1

# ASCII grid (terminal view)
print("TypeOK preservation — conjunct x transition batch (latest attempt per cell)")
print("          " + "".join(f"{b:>12}" for b in BATCHES))
for vc in VCS:
    row = f"  vc={vc:<3}    "
    for b in BATCHES:
        cls, w = cells.get((vc, b), ("", 0))
        sym = {"holds": ".", "violated": "X", "no-verdict": "~", "died": "x", "": " "}[cls]
        row += f"{sym}{w//60:>3}m   "
    print(row + ("  <- divergent class" if vc == 3 else ""))
print("  legend: . holds  X violated  ~ no-verdict/cap  x died   (cell = latest attempt; m = wall minutes)")
print(f"  counts: {dict(counts)}")

# SVG
CW, CH = 110, 34
W = 200 + len(BATCHES) * CW
H = 90 + len(VCS) * CH + 60
svg = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" font-family="monospace" font-size="14">']
svg.append(f'<text x="16" y="24" font-size="16">TypeOK preservation — conjunct x transition batch (latest attempt per cell)</text>')
for j, b in enumerate(BATCHES):
    svg.append(f'<text x="{140 + j*CW + CW//2}" y="58" text-anchor="middle">t {b}</text>')
for i, vc in enumerate(VCS):
    y = 70 + i * CH
    tag = "  ← divergent class" if vc == 3 else ""
    svg.append(f'<text x="16" y="{y+22}">vc {vc}{tag}</text>')
    for j, b in enumerate(BATCHES):
        cls, w = cells.get((vc, b), ("", 0))
        if cls == "":
            continue
        color, _ = STYLE[cls]
        op = "0.55" if cls == "holds" else "0.9"
        svg.append(f'<rect x="{140 + j*CW}" y="{y}" width="{CW-8}" height="{CH-8}" rx="4" fill="{color}" opacity="{op}"/>')
        txt = {"holds": "holds", "violated": "VIOLATED", "no-verdict": f"cap {w//60}m", "died": "died"}[cls]
        tc = "#7a3" if cls == "holds" else "#fff"
        svg.append(f'<text x="{140 + j*CW + (CW-8)//2}" y="{y+21}" text-anchor="middle" fill="{tc}">{txt}</text>')
ly = 70 + len(VCS) * CH + 26
lx = 16
for cls in ("holds", "violated", "no-verdict", "died"):
    color, label = STYLE[cls]
    svg.append(f'<rect x="{lx}" y="{ly}" width="14" height="14" fill="{color}"/>')
    svg.append(f'<text x="{lx+20}" y="{ly+12}">{label} ({counts.get(cls, 0)})</text>')
    lx += 200
svg.append('</svg>')
open(OUT, "w").write("\n".join(svg))
print(f"wrote {OUT} ({len(cells)} cells)")
