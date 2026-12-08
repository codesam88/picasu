#!/usr/bin/env bash
# Build a patched Apalache jar whose intermediate writer emits only the .tla
# files. The stock writer emits .tla then .json; the .json for the inlined
# module exceeds the ~2 GB Java array limit, so `--write-intermediate=true`
# dies at InlinePass before TransitionFinderPass runs. Skipping the .json
# (the patch) lets the pass chain finish and dump 10_OutTransitionFinderPass.tla.
#
# Usage: build-patched-jar.sh [apalache.jar] [out.jar]
#   defaults: the quint-installed stock dist, ./apalache-patched.jar
set -euo pipefail

HERE=$(cd "$(dirname "$0")" && pwd)
SRC="$HERE/PassWithOutputs.scala"
JAR_IN=${1:-$(ls "$HOME"/.quint/apalache-dist-*/apalache/lib/apalache.jar 2>/dev/null | sort | tail -1)}
JAR_OUT=${2:-$HERE/apalache-patched.jar}
[ -n "$JAR_IN" ] && [ -f "$JAR_IN" ] || { echo "no input jar (pass one)"; exit 1; }
[ -f "$SRC" ] || { echo "missing $SRC"; exit 1; }

CS=${HOME}/.cache/coursier/v1/https/repo1.maven.org/maven2/org/scala-lang
SCALA_VER=2.13.18
COMPILER=$(find "$CS/scala-compiler" -name "scala-compiler-$SCALA_VER.jar" | head -1)
LIB=$(find "$CS/scala-library" -name "scala-library-$SCALA_VER.jar" | head -1)
REFLECT=$(find "$CS/scala-reflect" -name "scala-reflect-$SCALA_VER.jar" | head -1)
JAVA=${JAVA:-$HOME/.quint/jre/bin/java}
for f in "$COMPILER" "$LIB" "$REFLECT" "$JAVA"; do
  [ -n "$f" ] && [ -f "$f" ] || { echo "missing tool: $f"; exit 1; }
done

OUT=$(mktemp -d)
trap 'rm -rf "$OUT"' EXIT
mkdir -p "$OUT/classes"
"$JAVA" -cp "$COMPILER:$LIB:$REFLECT" scala.tools.nsc.Main \
  -classpath "$JAR_IN:$LIB" -d "$OUT/classes" "$SRC"

python3 - "$JAR_IN" "$JAR_OUT" "$OUT/classes/at/forsyte/apalache/tla/passes/imp/PassWithOutputs.class" << 'PY'
import sys, zipfile
src, dst, patched = sys.argv[1:4]
data = open(patched, "rb").read()
target = "at/forsyte/apalache/tla/passes/imp/PassWithOutputs.class"
zin = zipfile.ZipFile(src, "r")
zout = zipfile.ZipFile(dst, "w", zipfile.ZIP_DEFLATED)
n = 0
for item in zin.infolist():
    if item.filename == target:
        zout.writestr(item, data)
        n += 1
    else:
        zout.writestr(item, zin.read(item.filename))
zout.close()
zin.close()
assert n == 1, "class not replaced"
print("patched jar:", dst)
PY
