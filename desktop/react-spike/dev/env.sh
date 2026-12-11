# Source this inside the build machine: `source dev/env.sh`
export PATH=/opt/node-v26.15.0/bin:/opt/bun-v1.4.5:/opt/deno-v2.9.9:/opt/llrt-v0.10.0-beta:$HOME/.cargo/bin:$PATH
# Keep build output on the machine's own disk (faster than the shared folder, and out of git).
export CARGO_TARGET_DIR="$HOME/react-spike-target"
# The machine is shared with other builds; keep Rust builds narrow.
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
# The headless compositor started by dev/compositor.sh
export WAYLAND_DISPLAY=wayland-spike
SWAYSOCK="$(ls -t "$XDG_RUNTIME_DIR"/sway-ipc.*.sock 2>/dev/null | head -1)"; export SWAYSOCK
