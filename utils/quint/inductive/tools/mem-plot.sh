#!/usr/bin/env bash
# Render the stacked per-server memory plot with gnuplot from the
# mem-sample TSVs. Output: mem-plot.png (+ .dat pivot).
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
LOGDIR=${APALACHE_LANE_DIR:-$HOME/.cache/apalache-lane}/logs
mkdir -p "$LOGDIR"
python3 "$HERE/mem-pivot.py" > "$LOGDIR/mem-plot.dat" || exit 1
ports=$(sed -n 's/^# ports: //p' "$LOGDIR/mem-plot.dat")
n=$(echo "$ports" | awk -F, '{print NF}')
DAT="$LOGDIR/mem-plot.dat"
PNG="$LOGDIR/mem-plot.png"
gnuplot -e "
set terminal pngcairo size 1400,480 background rgb 'white'
set output '$PNG'
set title 'per-server RSS (GB), stacked - $n servers'
set key outside right top Left
set style fill solid 0.75 border lc rgb 'black'
set grid ytics lc rgb '#dddddd'
set xlabel 'time (minute of day)'
set ylabel 'RSS (GB)'
plot for [i=1:$n] '$DAT' using 1:(sum [c=1:i] column(c+1)):(sum [c=1:i+1] column(c+1)) \
       with filledcurves fc palette, \
     '$DAT' using 1:($n+2) with lines lw 2 lc rgb '#333333' title 'available RAM', \
     '$DAT' using 1:($n+3) with lines lw 2 dt 2 lc rgb '#999999' title 'swap used'
"
echo "wrote $PNG"
