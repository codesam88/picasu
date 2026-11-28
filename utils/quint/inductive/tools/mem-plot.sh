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
# gnuplot -e parses a multi-line string as ONE statement (newlines are
# not separators there) - write the commands to a file instead.
cat > "$LOGDIR/mem-plot.gp" <<EOF
set terminal pngcairo size 1400,480 background rgb "white"
set output "$PNG"
set title "per-server RSS (GB), stacked - $n servers"
set key below center horizontal Left
set style fill solid 0.75 border lc rgb "black"
set grid ytics lc rgb "#dddddd"
set xlabel "time (minute of day)"
set ylabel "RSS (GB)"
set yrange [0:*]
set ytics nomirror
set xtics 10 nomirror
EOF
# clock-time labels on the minute axis
{
  first=$(awk '!/^#/ {print $1; exit}' "$LOGDIR/mem-plot.dat")
  last=$(awk '!/^#/ {v=$1} END{print v}' "$LOGDIR/mem-plot.dat")
  for t in $(seq $((first / 10 * 10)) 10 "$last"); do
    hh=$((t / 60)); mm=$((t % 60))
    printf 'set xtics add ("%02d:%02d" %d)\n' "$hh" "$mm" "$t"
  done
} >> "$LOGDIR/mem-plot.gp"
# one plot line per port, with the port number as its title; explicit
# colors so the key swatches match the areas (filledcurves auto-key
# samples render blank and shift the labels by one)
COLORS=( "#9467bd" "#2ca02c" "#1f77b4" "#ff7f0e" "#d62728" )
{
  plotline=""
  for i in $(seq 1 "$n"); do
    p=$(echo "$ports" | cut -d, -f"$i")
    c=${COLORS[$((i - 1))]}
    if [ "$i" -eq 1 ]; then sep="plot"; else sep=","; fi
    plotline+=" $sep \"$DAT\" using 1:(sum [c=1:$i] column(c+1)):(sum [c=1:$((i + 1))] column(c+1)) with filledcurves lw 0.5 lc rgb \"$c\" title \"server :$p\""
  done
  plotline+=", \"$DAT\" using 1:($n+2) with lines lw 2 lc rgb \"#333333\" title \"available RAM\""
  plotline+=", \"$DAT\" using 1:($n+3) with lines lw 2 dt 2 lc rgb \"#999999\" title \"swap used\""
  echo "$plotline" >> "$LOGDIR/mem-plot.gp"
}
gnuplot "$LOGDIR/mem-plot.gp" || { echo "gnuplot failed"; exit 1; }
echo "wrote $PNG"
