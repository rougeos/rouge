#!/usr/bin/env bash
# Stage 3, inside `box`: writes the build folder of one target and checks that
# every source the build will read is there, that the build machine can load what
# the programs the build runs are linked with, and that the package's list holds.
#
#     tools/chromium/box WORK /scripts/configure.sh x64|arm64
set -euo pipefail
target=$1
here=$(cd "$(dirname "$0")" && pwd)
out=out/$target
mkdir -p "$out"
# Left alone when it is the same, as in a kept build.
cmp -s "$here/args/$target.gn" "$out/args.gn" || cp "$here/args/$target.gn" "$out/args.gn"
buildtools/linux64/gn gen "$out"
# A source or a tool that the archive or the machine lacks shows now, not well
# into a paid run.
goals=${TARGETS:-chrome chrome_sandbox chrome_crashpad_handler}
# shellcheck disable=SC2086
third_party/ninja/ninja -C "$out" -t commands $goals | python3 -I "$here/libs.py" "$out" $goals
[ -n "${TARGETS:-}" ] || python3 -I "$here/package.py" "$target" --check
