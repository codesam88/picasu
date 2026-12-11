#!/usr/bin/env python3
"""Check scripts/transition-map.tsv against the rung server logs.

For each of the four campaign batches, the set of `Transition #N is
disabled` lines in the batch's server log must equal the set of map entries
whose guard is constant-false at PATHS = {p1,p2,p3} (every branch carrying a
literal "p4"/"p5" path argument). A mismatch means the map and the rungs
disagree about the transition numbering.

Usage: transition-map-check.py [map.tsv] [lane-log-dir]
"""
import os
import re
import sys

MAP = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), "transition-map.tsv")
LOGDIR = sys.argv[2] if len(sys.argv) > 2 else os.path.expanduser("~/.cache/apalache-lane/logs")

# batch -> the server port of the Round-4 rung that covered it (runs.tsv)
PORTS = {"0:99": 35101, "100:199": 25522, "200:299": 20868, "300:365": 24829}
RANGES = {"0:99": range(0, 100), "100:199": range(100, 200), "200:299": range(200, 300), "300:365": range(300, 366)}


def main():
    rows = [l.rstrip("\n").split("\t") for l in open(MAP)][1:]
    idx = {int(r[0]): r for r in rows}
    bad = 0
    for batch, port in PORTS.items():
        path = os.path.join(LOGDIR, "server-%d.log" % port)
        if not os.path.exists(path):
            print("%s: no log %s (skip)" % (batch, path))
            bad += 1
            continue
        log = open(path, errors="replace").read()
        disabled = set(int(x) for x in re.findall(r"Transition #(\d+) is disabled", log))
        constant_false = set(i for i in RANGES[batch] if re.search(r'"p[45]"', idx[i][3]))
        missing = sorted(constant_false - disabled)
        extra = sorted(disabled - constant_false)
        status = "OK" if not missing and not extra else "MISMATCH"
        if status != "OK":
            bad += 1
        print("%-9s disabled=%3d constant-false=%3d missing=%d extra=%d  %s"
              % (batch, len(disabled), len(constant_false), len(missing), len(extra), status))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
