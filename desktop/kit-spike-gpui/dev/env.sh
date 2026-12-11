# Source this inside the Linux machine: `. dev/env.sh`
# Keeps build output on the machine's own disk (faster than the shared folder).
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/gpui-spike-target}"
export PATH="$HOME/.cargo/bin:$HOME/.local/dx:$PATH"
# The spike ran on a shared, memory-constrained machine: keep builds to 3 jobs.
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
if [ -f "${XDG_RUNTIME_DIR:-/nonexistent}/gpui-spike/wayland" ]; then
  eval "$("$(dirname "${BASH_SOURCE[0]}")/session.sh" env)"
fi
BIN="$CARGO_TARGET_DIR"
