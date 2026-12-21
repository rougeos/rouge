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
    for r in "$S"/rpms/*.rpm; do
      rpm2cpio "$r" >"$S/x.cpio"
      # A newc archive unpacked by hand: the container may have neither bsdtar nor cpio.
      (cd "$S/root" && python3 -I - "$S/x.cpio" <<'PY'
import os, stat, sys
f = open(sys.argv[1], "rb").read(); i = 0
while True:
    h = f[i:i + 110]
    if h[:6] != b"070701":
        break
    g = lambda k: int(h[6 + 8 * k:14 + 8 * k], 16)
    mode, fs, ns = g(1), g(6), g(11)
    name = f[i + 110:i + 110 + ns - 1].decode(); i = (i + 110 + ns + 3) & ~3
    data = f[i:i + fs]; i = (i + fs + 3) & ~3
    if name == "TRAILER!!!":
        break
    p = os.path.normpath(name.lstrip("./"))
    if stat.S_ISDIR(mode):
        os.makedirs(p, exist_ok=True)
    elif stat.S_ISLNK(mode):
        os.makedirs(os.path.dirname(p) or ".", exist_ok=True)
        if os.path.lexists(p):
            os.remove(p)
        os.symlink(data.decode(), p)
    elif stat.S_ISREG(mode):
        os.makedirs(os.path.dirname(p) or ".", exist_ok=True)
        open(p, "wb").write(data)
PY
      )
    done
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

exec python3 tests/bench/shell_memory.py "$@"
