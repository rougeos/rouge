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
  (cd ../desktop/compositor && cargo build -q --locked --profile checked --bin rouge-compositor) || echo "compositor build failed"
  mkdir -p target/compositor && cp ../desktop/compositor/target/checked/rouge-compositor target/compositor/ 2>/dev/null
fi
npm ci --no-audit --no-fund >/dev/null 2>&1
eval "$(tests/lib/session.sh start 2)"
# shell.overlay: what the window and the button are when the square is placed.
cp packages/components/test/shell.py /tmp/shell.py.orig
python3 - <<'EOF'
p = "packages/components/test/shell.py"
s = open(p).read()
a = '''        x0, y0 = centre(w, "sh-press")
        sq = ((ow - 200) // 2, (oh - 200) // 2)
'''
b = a + '''        import json as _j, subprocess as _sp
        _t = _j.loads(_sp.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True).stdout)
        _st = [_t]
        while _st:
            _n = _st.pop()
            if _n.get("pid") == w.p.pid:
                print("WL overlay node", _j.dumps({k: _n.get(k) for k in ("rect", "window_rect", "geometry", "deco_rect", "type")}), flush=True)
            _st += _n.get("nodes", []) + _n.get("floating_nodes", [])
        print("WL overlay button", find(w.tree(), "sh-press")["bounds"], "output", [ow, oh], "centre", [x0, y0], flush=True)
'''
assert s.count(a) == 1
s = s.replace(a, b)
w = 'env={"SHELL_TEST_MODE": "window", "KIT_APP_ID": APP_ID, **(env or {})})'
assert s.count(w) == 1
s = s.replace(w, 'env={"SHELL_TEST_MODE": "window", "KIT_APP_ID": APP_ID, "WAYLAND_DEBUG": "1", **(env or {})})')
open(p, "w").write(s)
EOF
timeout 400 python3 packages/components/test/shell.py 2>&1 | grep -E '^WL|shell.overlay|shell.bar' | cut -c1-400
cp /tmp/shell.py.orig packages/components/test/shell.py
RUNDIR=$(python3 -c "import sys; sys.path.insert(0,'tests/lib'); import kitapp; print(kitapp.RUN)")
echo "shell window's traffic ($RUNDIR/app-0.err):"
grep -oE '(xdg_toplevel[^ ]*\.(configure|set_maximized|unset_maximized|set_min_size|set_max_size)|xdg_surface[^ ]*\.(configure|ack_configure|set_window_geometry)|zxdg_toplevel_decoration[^ ]*\.[a-z_]+)\([^)]*\)' "$RUNDIR/app-0.err" | uniq -c | head -60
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
