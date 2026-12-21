#!/usr/bin/env bash
# The memory of the desktop's shell pieces (T323), in one command, inside the workflow's container
# (kit/tests/tools/remote run BRANCH -- tests/bench/shell_memory.sh [shell_memory.py's flags]):
# builds the native module, the background and the painter apps, and our compositor (with the
# development files it needs unpacked under build/, the container having only their libraries),
# then runs tests/bench/shell_memory.py.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../.." && pwd)
repo=$(cd "$kit/.." && pwd)
cd "$kit"
export DO_NOT_TRACK=1
log=$kit/build/shell-memory-build.log
mkdir -p "$kit/build"

[ -d node_modules ] || npm ci --no-audit --no-fund >"$log" 2>&1
crates/node-host/build-addon.sh >>"$log" 2>&1 || { tail -40 "$log"; exit 1; }
for a in shell-background shell-painter; do
  (cd "apps/$a" && timeout 300 node ../../packages/cli/node/cli.mjs build >>"$log" 2>&1) || { tail -40 "$log"; exit 1; }
done

if [ -z "${KIT_COMPOSITOR:-}" ]; then
  S=$kit/build/t323-sys
  mkdir -p "$S/rpms" "$S/root"
  if [ ! -f "$S/root/.done" ]; then
    (cd "$S" && dnf download -q --setopt=cachedir="$S/cache" --destdir rpms libseat-devel libinput-devel systemd-devel \
      libdrm-devel mesa-libgbm-devel libglvnd-devel mesa-libEGL-devel libglvnd-core-devel >>"$log" 2>&1)
    for r in "$S"/rpms/*.rpm; do (cd "$S/root" && rpm2cpio "$r" | python3 -I "$kit/tests/bench/shell_memory_cpio.py"); done
    # The .so links point at the container's runtime libraries.
    for l in "$S"/root/usr/lib64/*.so; do t=$(readlink "$l" || true); [ -n "$t" ] && ln -sf "/usr/lib64/$(basename "$t")" "$l"; done
    for pc in "$S"/root/usr/lib64/pkgconfig/*.pc "$S"/root/usr/share/pkgconfig/*.pc; do [ -f "$pc" ] && sed -i "s#^prefix=/usr#prefix=$S/root/usr#" "$pc"; done
    touch "$S/root/.done"
  fi
  export PKG_CONFIG_PATH=$S/root/usr/lib64/pkgconfig:$S/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig
  export LIBRARY_PATH=$S/root/usr/lib64
  (cd "$repo/desktop/compositor" && CARGO_TARGET_DIR=$kit/build/t323-compositor cargo build --locked --profile checked --bin rouge-compositor >>"$log" 2>&1) \
    || { grep -E '^error' -A12 "$log" | head -60; exit 1; }
  export KIT_COMPOSITOR=$kit/build/t323-compositor/checked/rouge-compositor
fi

# heaptrack, for the scenario bg-heaptrack (where the native heap goes): unpacked under build/ with
# the libraries the container lacks, never installed.
if [ "${T323_WITH_HEAPTRACK:-}" = 1 ]; then
  H=$kit/build/t323-heaptrack
  if [ ! -f "$H/.done" ]; then
    mkdir -p "$H/rpms" "$H/root"
    (cd "$H" && dnf download -q --resolve --setopt=cachedir="$H/cache" --destdir rpms heaptrack >>"$log" 2>&1) || { tail -20 "$log"; exit 1; }
    for r in "$H"/rpms/*.rpm; do (cd "$H/root" && rpm2cpio "$r" | python3 -I "$kit/tests/bench/shell_memory_cpio.py"); done
    touch "$H/.done"
  fi
  ls "$H/root/usr/bin" >&2
  export T323_HEAPTRACK="env LD_LIBRARY_PATH=$H/root/usr/lib64 $H/root/usr/bin/heaptrack"
  export T323_HEAPTRACK_PRINT="$H/root/usr/bin/heaptrack_print"
  export T323_HEAPTRACK_LIBS="$H/root/usr/lib64"
fi

exec python3 tests/bench/shell_memory.py "$@"
