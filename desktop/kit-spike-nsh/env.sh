# Sourced inside the Linux machine: starts (or reuses) one headless sway session for the spike, with
# its own state directory, and exports its environment.
#   source env.sh [WIDTH HEIGHT]
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
export BENCH_STATE=${BENCH_STATE:-$HOME/nsh/session}
export PATH=$HOME/nsh/x/nsh/bin:$PATH RUSTUP_TOOLCHAIN=1.100.0 CARGO_BUILD_JOBS=3
if [ -S "$BENCH_STATE/bus" ] && [ -f "$BENCH_STATE/env" ] && kill -0 "$(cat "$BENCH_STATE/sway.pid" 2>/dev/null)" 2>/dev/null; then
  . "$BENCH_STATE/env"
else
  out=$("$here/../bench/session.sh" start "${1:-1280}" "${2:-800}")
  eval "$out"
  echo "$out" > "$BENCH_STATE/env"
fi
