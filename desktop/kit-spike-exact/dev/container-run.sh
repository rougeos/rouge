#!/usr/bin/env bash
# Step 9: the demo in a rootless podman container with no devices and no GPU userspace, with only
# the Wayland socket and the binary mounted. First: podman build -t exact-spike-runtime dev/container
#   dev/container-run.sh [EXACT_PAINTER value, empty for Exact's own choice]
set -euo pipefail
. /tmp/exact-session/env
here=$(cd "$(dirname "$0")" && pwd)
BIN=${BIN:-$(cat ~/exact-spike/apps/demo/.bin)}
painter=${1-}
podman rm -f exact-spike >/dev/null 2>&1 || true
podman run -d --name exact-spike \
  --userns=keep-id --security-opt label=disable --network none --cgroups=disabled \
  -e XDG_RUNTIME_DIR=/run/user/wl -e WAYLAND_DISPLAY="$WAYLAND_DISPLAY" -e EXACT_FEEDBACK=0 \
  ${painter:+-e EXACT_PAINTER=$painter} -e HOME=/tmp -e XDG_DATA_HOME=/tmp/data \
  -v "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY:/run/user/wl/$WAYLAND_DISPLAY" \
  -v "$BIN:/app/demo:ro" \
  exact-spike-runtime /app/demo >/dev/null
sleep 4
echo "--- devices in the container: $(podman exec exact-spike ls /dev | tr '\n' ' ')"
echo "--- /dev/dri: $(podman exec exact-spike sh -c 'ls /dev/dri 2>&1')"
echo "--- GPU libraries in the image: $(podman exec exact-spike sh -c 'ls /usr/lib64 | grep -Ei "vulkan|gallium|dri" || echo none' | tr '\n' ' ')"
echo "--- windows: $(swaymsg -t get_tree | jq -r '[.. | objects | select(.pid?) | .name] | join(", ")')"
echo "--- log:"; podman logs exact-spike 2>&1 | grep -v '^$' | head -8
grim "$here/../results/step9-container-${painter:-auto}.png"
podman rm -f exact-spike >/dev/null
