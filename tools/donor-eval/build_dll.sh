#!/usr/bin/env bash
# Build one donor's evaluation DLL: the Stockfish tag or commit, its bridge patch,
# MSYS2's MinGW g++, statically linked so it needs no MinGW DLLs. The patch
# is Stockfish's code and is not tracked: it is read from
# local/tools/donor-eval/ and must have the bytes recorded here (README.md).
# Usage: build_dll.sh <sf11|sf9587|sf16> <stockfish clone> <out dir>
set -euo pipefail
V=$1; SF=$2; OUT=$(mkdir -p "$3" && cd "$3" && pwd)
HERE=$(cd "$(dirname "$0")" && pwd)
export PATH=/c/msys64/mingw64/bin:$PATH
case $V in
  sf11) TAG=sf_11; STD=c++11; EXTRA=""; SUM=c7cff4eb6a51e7666c0a5bec5e35296b11e774016c59d4255f308ad1482dd0eb ;;
  # The last master before the network was merged, 2020-07-30.
  sf9587) TAG=9587eeeb; STD=c++17; EXTRA=""; SUM=91cc7fc6b116a7308637fcefdb23e6e1a8339e87e3393310aee3c0fee8bb7ce2 ;;
  # The network is never evaluated: not embedded, its SIMD paths only compiled.
  sf16) TAG=sf_16; STD=c++17; EXTRA="-DNNUE_EMBEDDING_OFF -DUSE_SSE41 -DUSE_SSSE3 -DUSE_SSE2 -DUSE_AVX2 -mavx2 -msse4.1 -mssse3"; SUM=292f5c7e1b61b587d57211ebbcad1a3800c81ca0e215a3fc1c8db5173c6d3c8d ;;
  *) echo "unknown donor $V" >&2; exit 2 ;;
esac
PATCH="$HERE/../../local/tools/donor-eval/$V-bridge.patch"
[ -f "$PATCH" ] || { echo "missing $PATCH: see tools/donor-eval/README.md, The patches" >&2; exit 2; }
[ "$(sha256sum "$PATCH" | cut -d' ' -f1)" = "$SUM" ] \
  || { echo "$PATCH is not the recorded patch (SHA-256 $SUM)" >&2; exit 2; }
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
# The repository's own bytes (LF), which the patch is made against.
git -C "$SF" -c core.autocrlf=false archive "$TAG" src | tar -x -C "$WORK"
(cd "$WORK" && git apply "$PATCH")
cd "$WORK/src"
FILES=$(ls *.cpp syzygy/*.cpp $( [ -d nnue ] && echo nnue/*.cpp nnue/features/*.cpp ) | grep -v '^main.cpp$')
g++ --version | head -1
g++ -std=$STD -O3 -DNDEBUG -DIS_64BIT -DUSE_POPCNT -DUSE_PEXT -msse -msse3 -mpopcnt -mbmi2 $EXTRA \
    -fno-exceptions -flto -shared -static -static-libgcc -static-libstdc++ \
    -o "$OUT/${V}_eval.dll" $FILES
echo "built $OUT/${V}_eval.dll from $TAG $(git -C "$SF" rev-parse "$TAG^{commit}")"
