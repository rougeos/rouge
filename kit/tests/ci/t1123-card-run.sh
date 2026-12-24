#!/bin/bash
# Trial only (T1123): what a backdrop blur in a layer that fades or tilts costs on this machine's
# graphics card, with the renderer as on main and with the proposed patch. Off screen: no window, no
# session needed. Everything it writes, the driver's own shader cache too, is under this folder.
set -uo pipefail
cd "$(dirname "$0")" || exit 1
rm -rf "${PWD:?}/cache"; mkdir -p cache
export HOME=$PWD/cache XDG_CACHE_HOME=$PWD/cache RUNE_CPU_FIRST=off
failed=0
say() { timeout 120 "./through_cost-$1" "${@:3}" 2>&1 | sed "s/^/$1 $2 /"; [ "${PIPESTATUS[0]}" = 0 ] || { echo "$1 $2 FAILED"; failed=1; }; }
echo "== first frames (processor ms/whole ms): run 1 with nothing kept from before, then with it"
for b in main patched; do
  rm -rf "${PWD:?}/cache"; mkdir -p cache
  for i in 1 2 3; do say "$b" "$i" start; done
done
echo "== a frame"
for i in 1 2 3; do for b in main patched; do say "$b" "$i" 12; done; done
rm -rf "${PWD:?}/cache"
exit $failed
