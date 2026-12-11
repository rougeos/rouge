#!/usr/bin/env bash
# Step 9: run a spike binary in a rootless container with no devices and no network.
# Only the compositor's Wayland socket and the binary are shared in.
# --cgroups=disabled: this machine has no user systemd for crun to create a cgroup through.
# Usage: dev/container/run.sh [binary] [args...]   (inside a dev/session.sh session)
set -euo pipefail
cd "$(dirname "$0")/../.."
. dev/env.sh
bin="${1:-$CARGO_TARGET_DIR/debug/demo}"; shift || true
exec podman run --rm --userns=keep-id --network=none --cgroups=disabled \
  --security-opt=no-new-privileges --cap-drop=all \
  -e XDG_RUNTIME_DIR=/tmp -e WAYLAND_DISPLAY="/run/app/$WAYLAND_DISPLAY" \
  -e RUST_LOG="${RUST_LOG:-warn,gpui_renderer_wgpu=info}" -e SPIKE_TAB="${SPIKE_TAB:-visuals}" \
  -e SPIKE_DB=/tmp/tasks.db \
  -v "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY:/run/app/$WAYLAND_DISPLAY" \
  -v "$bin:/app:ro" \
  gpui-spike-runtime /app "$@"
