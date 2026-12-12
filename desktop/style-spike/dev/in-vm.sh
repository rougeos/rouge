#!/usr/bin/env bash
# Run a command inside the Dioxus OrbStack machine, in the build workspace, with the
# shared target directory and three build jobs.
#
#   dev/in-vm.sh 'cargo build --release -p style-demo'
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
repo=$(cd "$here/../.." && pwd)
ws=${WS:-$repo/build/style-spike/src/desktop/kit-spike-dioxus}
machine=${MACHINE:-rouge-de-dioxus}
exec orb -m "$machine" bash -lc "cd '$ws' && export CARGO_TARGET_DIR=\${CARGO_TARGET_DIR:-\$HOME/target/kit-spike-dioxus} CARGO_BUILD_JOBS=3 SPIKE='$here' && $*"
