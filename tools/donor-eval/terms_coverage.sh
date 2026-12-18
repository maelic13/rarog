#!/usr/bin/env bash
# What Stockfish 11's evaluation never executed over one list of positions:
# the terms harness's coverage build run at halfmove clock 0, then gcov.
#
#   terms_coverage.sh <coverage build dir> <fens> <out prefix>
#
# <coverage build dir> is `build_terms.sh <clone> <dir> coverage`'s
# <dir>/cov/src. Writes <out prefix>-lines.txt (the lines never run) and
# <out prefix>-branches.txt (the lines holding a branch never taken, with a
# count line for each source file), and prints the counts. One run at a time
# in a build directory: gcov's counts are files beside the executable.
set -uo pipefail
if [ $# -ne 3 ]; then
  echo "usage: terms_coverage.sh <coverage build dir> <fens> <out prefix>"
  exit 2
fi
HERE=$(cd "$(dirname "$0")" && pwd)
BUILD=$(cd "$1" && pwd) || exit 2
FENS=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
OUT=$(cd "$(dirname "$3")" && pwd)/$(basename "$3")
PY="$HERE/../../.venv/Scripts/python.exe"
[ -x "$PY" ] || PY="$HERE/../../.venv/bin/python"
export PATH=/c/msys64/mingw64/bin:$PATH
cd "$BUILD" || exit 2
rm -f ./*.gcda ./*.gcov
./sf11_terms_cov.exe "$FENS" "$OUT-cov.tsv" 0 > "$OUT-cov.log" 2>&1 || { echo "harness failed"; exit 1; }
rm -f "$OUT-cov.tsv"
for o in sf11_terms pawns material endgame bitbase; do
  gcov -b -c "sf11_terms_cov-$o.gcda" > "$OUT-gcov-$o.log" 2>&1 || { echo "gcov $o failed"; exit 1; }
done
: > "$OUT-lines.txt"
for f in evaluate.cpp pawns.cpp material.cpp endgame.cpp bitbase.cpp; do
  grep -E '^ *#####:' "$f.gcov" | sed -E "s/^ *#####: *([0-9]+):/$f:\1:/" | sort -t: -k2,2n -u >> "$OUT-lines.txt"
done
"$PY" -I "$HERE/parity/branch_gaps.py" evaluate.cpp.gcov pawns.cpp.gcov material.cpp.gcov endgame.cpp.gcov bitbase.cpp.gcov > "$OUT-branches.txt" 2>&1 || { echo "branch report failed"; exit 1; }
cat "$OUT-cov.log"
echo "lines never run: $(wc -l < "$OUT-lines.txt")"
grep '^==' "$OUT-branches.txt"
