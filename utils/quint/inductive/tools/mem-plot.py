#!/usr/bin/env python3
"""Stacked per-server memory plot from mem-sample TSVs.

Reads $APALACHE_LANE_DIR/logs/memsample-*.tsv (ts, port, rss_kb, swap_kb,
avail_mb, sys_swap_mb) and writes a stacked-area SVG: one area per
server's RSS (GB), the system available-RAM line and the system
swap-used line on top. Dependency-free.

Usage: mem-plot.py [out.svg]
"""
import glob, os, sys
from collections import defaultdict

LOGDIR = os.environ.get("APALACHE_LANE_DIR", os.path.expanduser("~/.cache/apalache-lane")) + "/logs"
OUT = sys.argv[1] if len(sys.argv) > 1 else LOGDIR + "/mem-plot.svg"

rows = []
for path in sorted(glob.glob(LOGDIR + "/memsample-*.tsv")):
    for line in open(path):
        parts = line.rstrip("\n").split("\t")
        if len(parts) != 6:
            continue
        ts, port, rss, sw, avail, sysw = parts
        h, m = ts.split(":")
        minutes = int(h) * 60 + int(m)
        rows.append((minutes, port, int(rss) / 1e6, int(sw) / 1e6, int(avail) / 1e3, int(sysw) / 1e3))
if not rows:
    sys.exit("no samples yet")

# series per port, plus system series; forward-fill ports so a stacked
# area stays continuous while a server idles between samples
ports = sorted({r[1] for r in rows}, key=int)
tmin, tmax = min(r[0] for r in rows), max(r[0] for r in rows)
last = {p: 0.0 for p in ports}
series = defaultdict(dict)  # minute -> port -> rss_gb
sys_avail, sys_swap = {}, {}
for minutes, port, rss, sw, avail, sysw in rows:
    for p in ports:
        series[minutes].setdefault(p, last[p])
    series[minutes][port] = rss
    last[port] = rss
    sys_avail[minutes] = avail
    sys_swap[minutes] = sysw

times = sorted(series)
W, H, ML, MR, MT, MB = 1400, 480, 60, 20, 30, 40
PW, PH = W - ML - MR, H - MT - MB
YMAX = max(max(v for p in ports for v in [series[t][p]]) for t in times)
YMAX = max(YMAX, max(sys_avail.values()), max(sys_swap.values())) * 1.15

def X(t): return ML + (t - tmin) / max(1, tmax - tmin) * PW
def Y(v): return MT + PH - v / YMAX * PH

svg = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" font-family="monospace" font-size="12">']
svg.append(f'<text x="{ML}" y="18">per-server RSS (GB), stacked — {len(ports)} servers, samples {len(rows)}, window {tmax-tmin} min</text>')
colors = ["#4e79a7", "#f28e2b", "#e15759", "#76b7b2", "#59a14f"]
# gridlines
for g in range(0, int(YMAX) + 1, max(1, int(YMAX) // 8)):
    y = Y(g)
    svg.append(f'<line x1="{ML}" y1="{y:.0f}" x2="{W-MR}" y2="{y:.0f}" stroke="#ddd"/>')
    svg.append(f'<text x="{ML-8}" y="{y+4:.0f}" text-anchor="end">{g}</text>')
# stacked areas: cumulative sums over the sorted time axis
cum = {p: 0.0 for p in ports}
prev = None
for i, p in enumerate(ports):
    pts = []
    lo, hi = [], []
    base = 0.0
    top_prev = None
    for t in times:
        base += 0  # placeholder; compute cumulative below
    # cumulative per port in time order
    acc = defaultdict(float)
    cum_series = []
    for t in times:
        below = sum(series[t][q] for q in ports[:i])
        top = below + series[t][p]
        cum_series.append((t, below, top))
    # polygon: top edge forward, bottom edge backward
    up = " ".join(f"{X(t):.1f},{Y(top):.1f}" for t, below, top in cum_series)
    down = " ".join(f"{X(t):.1f},{Y(below):.1f}" for t, below, top in reversed(cum_series))
    svg.append(f'<polygon points="{up} {down}" fill="{colors[i % len(colors)]}" opacity="0.85"/>')
    svg.append(f'<rect x="{ML+i*140}" y="{H-24}" width="12" height="12" fill="{colors[i % len(colors)]}"/>')
    svg.append(f'<text x="{ML+i*140+16}" y="{H-14}">server :{p}</text>')
# system lines
for key, data, color, label in (
    ("avail", sys_avail, "#333", "available RAM"),
    ("swap", sys_swap, "#999", "swap used"),
):
    pts = " ".join(f"{X(t):.1f},{Y(v):.1f}" for t, v in sorted(data.items()))
    svg.append(f'<polyline points="{pts}" fill="none" stroke="{color}" stroke-width="2" stroke-dasharray="4,2"/>')
    svg.append(f'<rect x="{W-MR-360+len(key)*0}" y="{H-24}" width="12" height="12" fill="none" stroke="{color}" stroke-width="2"/>')
    svg.append(f'<text x="{W-MR-340}" y="{H-14}" fill="{color}">{label}</text>')
# axes
svg.append(f'<line x1="{ML}" y1="{MT+PH}" x2="{W-MR}" y2="{MT+PH}" stroke="#333"/>')
svg.append(f'<line x1="{ML}" y1="{MT}" x2="{ML}" y2="{MT+PH}" stroke="#333"/>')
svg.append('</svg>')
open(OUT, "w").write("\n".join(svg))
print(f"wrote {OUT} ({len(rows)} samples, {len(ports)} servers, window {tmax-tmin} min)")
