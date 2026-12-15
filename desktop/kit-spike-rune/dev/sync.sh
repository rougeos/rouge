#!/usr/bin/env bash
# Run inside the Linux machine: copy the spike's app sources from the project into the machine's
# own build folder ($SPIKE_HOME, default ~/rune-spike/app), next to the Rune checkout at
# $SPIKE_HOME/../rune. Builds and hot reload then work on the machine's own disk.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
dst=${SPIKE_HOME:-$HOME/rune-spike/app}
mkdir -p "$dst"
rsync -a --exclude target --exclude Cargo.lock "$here/app/" "$dst/"
