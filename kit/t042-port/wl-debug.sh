#!/usr/bin/env bash
# T042, temporary (removed before landing): the Wayland group at the tree's pin.
# Prints, for shell.overlay, the app window as sway holds it and the button's bounds; for
# shape's zoom, the client's configure, ack and geometry traffic around the double press.
# Run from kit/ in the workflow's container, after the native module is built.
set -u
cd "$(dirname "$0")/.."
echo "pin: $(grep -m1 -oE 'rev = "[0-9a-f]{12}' Cargo.toml)"
if [ ! -x target/compositor/rouge-compositor ]; then
  dnf install -y -q systemd-devel libseat-devel libinput-devel libdrm-devel mesa-libgbm-devel \
    libxkbcommon-devel pixman-devel wayland-devel >/dev/null 2>&1 || echo "dnf failed"
  export PKG_CONFIG_PATH=$(bash t042-port/pc-shim.sh /tmp/pcshim | tail -1)
  (cd ../desktop/compositor && cargo build -q --locked --profile checked --bin rouge-compositor 2>&1 | grep -E "^error|could not find|not found" | head -8) ; [ -x ../desktop/compositor/target/checked/rouge-compositor ] || echo "compositor build failed"
  mkdir -p target/compositor && cp ../desktop/compositor/target/checked/rouge-compositor target/compositor/ 2>/dev/null
fi
npm ci --no-audit --no-fund >/dev/null 2>&1
eval "$(tests/lib/session.sh start 2)"
# shape: the client's Wayland traffic (configure, ack, geometry, maximize) around the zoom.
cp packages/components/test/shape.py /tmp/shape.py.orig
sed -i 's/env = dict(XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY=display, \*\*(extra_env or {}))/env = dict(XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY=display, WAYLAND_DEBUG="1", **(extra_env or {}))/' packages/components/test/shape.py
grep -c 'WAYLAND_DEBUG' packages/components/test/shape.py
timeout 400 python3 packages/components/test/shape.py > /tmp/shape.out 2>&1
grep -E '^(PASS|FAIL|UNJUDGED)' /tmp/shape.out | cut -c1-300
cp /tmp/shape.py.orig packages/components/test/shape.py
# The app's stderr (where WAYLAND_DEBUG writes) is in kitapp's RUN folder, app-N.err.
RUNDIR=$(python3 -c "import sys; sys.path.insert(0,'tests/lib'); import kitapp; print(kitapp.RUN)")
ls -t "$RUNDIR"/app-*.err | head -3
f=$(grep -l 'xdg_toplevel' "$RUNDIR"/app-*.err 2>/dev/null | head -1)
echo "debug file: $f"
[ -n "$f" ] && grep -oE '(xdg_toplevel[^ ]*\.(configure|set_maximized|unset_maximized|set_min_size|set_max_size)|xdg_surface[^ ]*\.(configure|ack_configure|set_window_geometry)|zxdg_toplevel_decoration[^ ]*\.[a-z_]+)\([^)]*\)' "$f" | uniq -c | tail -40
ls tests/results/shape/ 2>/dev/null | head
for f in tests/results/shape/*; do echo "== $f"; grep -iE 'maxim|zoom|configure|mode' "$f" | tail -15 | cut -c1-250; done
