#!/bin/bash
# Trial only (T1123): what a backdrop blur in a layer that fades or tilts costs on this machine's
# graphics card, with the renderer as on main and with the proposed patch. Off screen: no window, no
# session needed. Everything it writes, the driver's own shader cache too, is under this folder.
# It ends after eight minutes at most, whatever it has read by then; what decides comes first.
set -uo pipefail
cd "$(dirname "$0")" || exit 1
fresh() { rm -rf "${PWD:?}/cache"; mkdir -p cache; }
fresh
export HOME=$PWD/cache XDG_CACHE_HOME=$PWD/cache RUNE_CPU_FIRST=off
end=$((SECONDS + ${LIMIT:-480})); failed=0; : >out.txt
# say PROGRAM RUN ARGUMENTS...: one start, a minute at most, and no longer than what is left.
say() {
  local left=$((end - SECONDS)) b=$1 i=$2; shift 2
  if [ "$left" -le 0 ]; then echo "$b $i $*: not read, the time is over"; failed=1; return; fi
  [ "$left" -le 60 ] || left=60
  timeout -k 5 "$left" "./through_cost-$b" "$@" 2>&1 | sed "s/^/$b $i /" | tee -a out.txt
  [ "${PIPESTATUS[0]}" = 0 ] || { echo "$b $i $*: FAILED"; failed=1; }
}
# middle PROGRAM WINDOW: the middle gpu_ms of its three runs.
middle() {
  local v; v=$(grep "^$1 .*\"window\": \"$2\"" out.txt | grep -oE '"gpu_ms": [0-9.]+' | cut -d' ' -f2 | sort -n)
  [ "$(printf '%s\n' "$v" | grep -c .)" = 3 ] && printf '%s\n' "$v" | sed -n 2p || echo "not read"
}
echo "== 1. what decides: a frame of a window that fades, and that tilts"
for i in 1 2 3; do for b in main patched; do for w in fade tilt; do
  say "$b" "$i" 12 "$w"
  if [ "$b$i$w" = main1fade ] && ! grep -q '"on": ' out.txt; then echo "NOTHING READ: the first run gave no figures"; exit 1; fi
  if grep -qiE '"on": "[^"]*(llvmpipe|lavapipe|softpipe|swiftshader)' out.txt; then echo "VOID: drawn by the processor, not by a card"; exit 3; fi
done; done; done
echo "RESULT on $(grep -oE '"on": "[^"]*"' out.txt | sort -u | cut -d'"' -f4 | tr '\n' ' ')"
for w in fade tilt; do echo "RESULT $w, gpu_ms, the middle of three: main $(middle main $w), patched $(middle patched $w)"; done
echo "== 2. a window with no such layer: draws, passes and bytes must be the same in both"
for w in plain rest; do for b in main patched; do say "$b" 1 4 "$w"; done; done
echo "== 3. first frames, processor ms/whole ms: run 1 with no shaders kept from before, then with them"
for b in main patched; do fresh; for i in 1 2 3; do say "$b" "$i" start; done; done
rm -rf "${PWD:?}/cache"
echo "ended after $SECONDS s"
exit $failed
