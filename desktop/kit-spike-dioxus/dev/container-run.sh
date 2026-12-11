#!/usr/bin/env bash
# Step 9: run the release demo on the CPU renderer inside a rootless podman
# container with no devices, no GPU libraries, and only the Wayland socket and
# the binary mounted. Build the image first:
#   podman build -t dx-spike-runtime dev/container
set -euo pipefail
. /tmp/dx-session/env
BIN=${BIN:-$HOME/target/kit-spike-dioxus/release/rouge-dx-demo}
pkill -x rouge-dx-demo 2>/dev/null || true
podman rm -f dx-spike 2>/dev/null || true
podman run -d --name dx-spike \
  --userns=keep-id \
  --security-opt label=disable \
  --network none \
  --cgroups=disabled \
  -e XDG_RUNTIME_DIR=/run/user/wl \
  -e WAYLAND_DISPLAY="$WAYLAND_DISPLAY" \
  -e ROUGE_RENDERER=cpu \
  -e ROUGE_AGENT_SOCKET=/run/user/wl/agent.sock \
  -v "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY:/run/user/wl/$WAYLAND_DISPLAY" \
  -v "$XDG_RUNTIME_DIR:/run/user/wl-host:ro" \
  -v "$BIN:/app/rouge-dx-demo:ro" \
  dx-spike-runtime /app/rouge-dx-demo --db /tmp/demo.sqlite
sleep 3
echo "--- devices visible in the container:"
podman exec dx-spike sh -c 'ls /dev; ls /dev/dri 2>&1 | head -1'
echo "--- GPU/GL/Vulkan libraries in the image:"
podman exec dx-spike sh -c 'ls /usr/lib64 | grep -Ei "vulkan|libGL|libEGL|gallium|lvp|dri" || echo none'
echo "--- container log:"
podman logs dx-spike 2>&1 | grep -v '^frame' | head
