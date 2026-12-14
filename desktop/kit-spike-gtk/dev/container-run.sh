#!/usr/bin/env bash
# Step 9: the release demo in a rootless podman container with no devices and no GPU userspace,
# with only the Wayland socket and the binary mounted. First: podman build -t gtk-spike-runtime dev/container
#   dev/container-run.sh [GSK_RENDERER value, empty for GTK's own choice]
set -euo pipefail
. /tmp/gtk-session/env
here=$(cd "$(dirname "$0")" && pwd)
BIN=${BIN:-${CARGO_TARGET_DIR:-$HOME/target/kit-spike-gtk}/release/gtk-rs-demo}
renderer=${1-cairo}
podman rm -f gtk-spike >/dev/null 2>&1 || true
podman run -d --name gtk-spike \
  --userns=keep-id --security-opt label=disable --network none --cgroups=disabled \
  -e XDG_RUNTIME_DIR=/run/user/wl -e WAYLAND_DISPLAY="$WAYLAND_DISPLAY" \
  -e GSK_RENDERER="$renderer" -e GSK_DEBUG=renderer -e GDK_DEBUG=no-portals -e APP_DB=/tmp/demo.sqlite \
  -v "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY:/run/user/wl/$WAYLAND_DISPLAY" \
  -v "$BIN:/app/gtk-rs-demo:ro" \
  gtk-spike-runtime /app/gtk-rs-demo >/dev/null
sleep 4
echo "--- devices in the container: $(podman exec gtk-spike ls /dev | tr '\n' ' ')"
echo "--- /dev/dri: $(podman exec gtk-spike sh -c 'ls /dev/dri 2>&1')"
echo "--- GPU libraries in the image: $(podman exec gtk-spike sh -c 'ls /usr/lib64 | grep -Ei "vulkan_|gallium|dri" || echo none' | tr '\n' ' ')"
echo "--- windows: $(swaymsg -t get_tree | jq -r '[.. | objects | select(.pid?) | .name] | join(", ")')"
echo "--- log:"; podman logs gtk-spike 2>&1 | grep -v '^$' | head -8
grim "$here/../results/step9-container-${renderer:-auto}.png"
podman rm -f gtk-spike >/dev/null
