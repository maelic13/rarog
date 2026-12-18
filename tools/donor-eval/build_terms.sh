#!/usr/bin/env bash
# Build the parity harness for the evaluation port: Stockfish 11's own
# evaluation with its per-term trace (README.md, The port's parity table).
# The harness includes the tag's evaluate.cpp, so it is built with Stockfish
# and is not tracked: it is read from local/tools/donor-eval/ and must have
# the bytes recorded here.
# Usage: build_terms.sh <stockfish clone> <out dir> [coverage]
#   coverage: unoptimised, assertions on, gcov counts written beside the
#   objects in <out dir>/cov when the harness exits.
set -euo pipefail
SF=$1; OUT=$(mkdir -p "$2" && cd "$2" && pwd); MODE=${3:-release}
HERE=$(cd "$(dirname "$0")" && pwd)
export PATH=/c/msys64/mingw64/bin:$PATH
TAG=sf_11
COMMIT=c3483fa9a7d7c0ffa9fcc32b467ca844cfb63790
SUM=3fdb0222b2ea819265aad855adf7abbd29d6a98b81f963a6c37be104101297a4
HARNESS="$HERE/../../local/tools/donor-eval/sf11_terms.cpp"
[ -f "$HARNESS" ] || { echo "missing $HARNESS: see tools/donor-eval/README.md" >&2; exit 2; }
[ "$(sha256sum "$HARNESS" | cut -d' ' -f1)" = "$SUM" ] \
  || { echo "$HARNESS is not the recorded harness (SHA-256 $SUM)" >&2; exit 2; }
[ "$(git -C "$SF" rev-parse "$TAG^{commit}")" = "$COMMIT" ] \
  || { echo "$SF: $TAG is not $COMMIT" >&2; exit 2; }
case $MODE in
  release)  WORK=$(mktemp -d); trap 'rm -rf "$WORK"' EXIT
            FLAGS="-O3 -DNDEBUG"; EXE="$OUT/sf11_terms.exe" ;;
  # The sources stay beside the counts: gcov reads both.
  coverage) WORK="$OUT/cov"; rm -rf "$WORK"; mkdir -p "$WORK"
            FLAGS="-O0 --coverage"; EXE="$WORK/src/sf11_terms_cov.exe" ;;
  *) echo "unknown mode $MODE" >&2; exit 2 ;;
esac
# The repository's own bytes (LF), unpatched.
git -C "$SF" -c core.autocrlf=false archive "$COMMIT" src | tar -x -C "$WORK"
cp "$HARNESS" "$WORK/src/sf11_terms.cpp"
cd "$WORK/src"
# evaluate.cpp is compiled inside the harness, main.cpp not at all.
FILES=$(ls *.cpp syzygy/*.cpp | grep -v -e '^main.cpp$' -e '^evaluate.cpp$')
g++ --version | head -1
g++ -std=c++11 $FLAGS -DIS_64BIT -DUSE_POPCNT -DUSE_PEXT -msse -msse3 -mpopcnt -mbmi2 \
    -fno-exceptions -static -static-libgcc -static-libstdc++ \
    -o "$EXE" $FILES
echo "built $EXE from $TAG $COMMIT ($MODE)"
