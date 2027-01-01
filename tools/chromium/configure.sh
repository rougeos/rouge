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
cp "$here/args/$target.gn" "$out/args.gn"
buildtools/linux64/gn gen "$out"
# Every input of the goals that no step of the build writes: a source or a tool
# that the archive lacks shows now, not two hours into a paid run.
goals=${TARGETS:-chrome chrome_sandbox chrome_crashpad_handler}
# shellcheck disable=SC2086
third_party/ninja/ninja -C "$out" -t inputs $goals > "$out/inputs.txt"
missing=$(cd "$out" && grep '^\.\./\.\./' inputs.txt | while IFS= read -r f; do [ -e "$f" ] || printf '%s\n' "$f"; done)
echo "$target: $(wc -l < "$out/inputs.txt") inputs, $(grep -c '\.o$' "$out/inputs.txt") object files"
if [ -n "$missing" ]; then
  printf 'MISSING SOURCES:\n%s\n' "$missing" | head -50
  exit 1
fi
# shellcheck disable=SC2086
python3 -I "$here/libs.py" "$out" $goals
[ -n "${TARGETS:-}" ] || python3 -I "$here/package.py" "$target" --check
