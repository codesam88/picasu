#!/usr/bin/env python3
"""Pivot mem-sample TSVs (ts, port, rss_kb, swap_kb, avail_mb, sys_swap_mb)
into one row per minute-of-day: minute, rss_gb per port (first-appearance
order, forward-filled), avail_gb, sys_swap_gb. Output feeds mem-plot.gp.

Usage: mem-pivot.py [logfile-day] > mem-plot.dat
"""
import glob, os, sys
from collections import defaultdict

LOGDIR = os.environ.get("APALACHE_LANE_DIR", os.path.expanduser("~/.cache/apalache-lane")) + "/logs"
day = sys.argv[1] if len(sys.argv) > 1 else None
paths = sorted(glob.glob(LOGDIR + "/memsample-*.tsv"))
if day:
    paths = [p for p in paths if day in p]

rows = []  # (minute, port, rss_gb)
for path in paths:
    for line in open(path):
        parts = line.rstrip("\n").split("\t")
        if len(parts) != 6:
            continue
        ts, port, rss, sw, avail, sysw = parts
        h, m = ts.split(":")
        rows.append((int(h) * 60 + int(m), port, int(rss) / 1e6,
                     int(sw) / 1e6, int(avail) / 1e3, int(sysw) / 1e3))
if not rows:
    sys.exit("no samples")

ports = []
for r in sorted(rows, key=lambda r: r[0]):
    if r[1] not in ports:
        ports.append(r[1])
last = {p: 0.0 for p in ports}
last_avail = last_swap = 0.0
by_minute = defaultdict(dict)
sysd = {}
for minute, port, rss, sw, avail, sysw in rows:
    for p in ports:
        by_minute[minute].setdefault(p, last[p])
    by_minute[minute][port] = rss
    last[port] = rss
    sysd[minute] = (avail, sysw)
    last_avail, last_swap = avail, sysw

print(f"# ports: {','.join(ports)}")
print("# minute " + " ".join(f"rss_{p}" for p in ports) + " avail_gb swap_gb")
for minute in sorted(by_minute):
    vals = [by_minute[minute][p] for p in ports]
    avail, sysw = sysd.get(minute, (last_avail, last_swap))
    print(f"{minute} " + " ".join(f"{v:.3f}" for v in vals) + f" {avail:.2f} {sysw:.2f}")
