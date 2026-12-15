#!/usr/bin/env bash
# Run inside the Linux machine. Step 10: the release demo in rootless podman with no devices, no
# network, no GPU libraries, only the Wayland socket and the binary mounted, and Rune's default
# renderer choice (RUNE_CPU_FIRST unset), to see whether it falls back to the CPU painter by itself.
# After the Dioxus spike's dev/container-run.sh.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
res=$here/results
podman image exists rune-spike-runtime || podman build -t rune-spike-runtime "$here/dev/container" >/dev/null
eval "$("$here/dev/session.sh" start 1.5)"
podman rm -f rune-spike >/dev/null 2>&1 || true
podman run -d --name rune-spike --init \
  --userns=keep-id --security-opt label=disable --network none --cgroups=disabled \
  -e XDG_RUNTIME_DIR=/run/user/wl -e WAYLAND_DISPLAY="$WAYLAND_DISPLAY" -e RUNE_GPU_LOG=1 \
  -e DEMO_DB=/tmp/demo.db -e DEMO_TAB=visual \
  -v "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY:/run/user/wl/$WAYLAND_DISPLAY" \
  -v "$XDG_RUNTIME_DIR:/run/user/wl-sock" \
  -v "$HOME/rune-spike/target/release/rune-demo:/app/rune-demo:ro" \
  rune-spike-runtime /app/rune-demo --inspect-socket /run/user/wl-sock/c.sock >/dev/null
sleep 4
{
  echo "--- devices visible in the container:"; podman exec rune-spike sh -c 'ls /dev; ls /dev/dri 2>&1 | head -1'
  echo "--- GPU/GL/Vulkan libraries in the image:"
  podman exec rune-spike sh -c 'ls /usr/lib64 | grep -Ei "vulkan|libGL|libEGL|gallium|lvp|dri" || echo none'
  echo "--- container log:"; podman logs rune-spike 2>&1 | head -20
} | tee "$res/container.txt"
read -r x y < <(python3 "$here/dev/center.py" "$XDG_RUNTIME_DIR/c.sock" tab-basics)
"$here/dev/input.sh" click "$x" "$y"; sleep 0.5
read -r x y < <(python3 "$here/dev/center.py" "$XDG_RUNTIME_DIR/c.sock" inc)
"$here/dev/input.sh" click "$x" "$y"; "$here/dev/input.sh" click "$x" "$y"; sleep 0.5
python3 "$here/dev/rune_inspect.py" "$XDG_RUNTIME_DIR/c.sock" find '{"key": "count"}' 2>/dev/null | grep -o 'Count: [0-9]*' | head -1 | tee -a "$res/container.txt"
grim "$res/container-cpu.png"
podman rm -f rune-spike >/dev/null
"$here/dev/session.sh" stop
