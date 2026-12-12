#!/usr/bin/env bash
# Copy this spike's crates into a build workspace made from the Dioxus spike
# (origin/spike/kit-dioxus), so they build against its vendored dioxus-native, its
# Cargo.lock and its existing target directory. Run on the host.
#
#   dev/sync.sh            # WS defaults to <repo>/build/style-spike/src/desktop/kit-spike-dioxus
#
# First run: extract the Dioxus spike with
#   git archive origin/spike/kit-dioxus desktop/kit-spike-dioxus | tar -x -C build/style-spike/src
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
repo=$(cd "$here/../.." && pwd)
ws=${WS:-$repo/build/style-spike/src/desktop/kit-spike-dioxus}
[ -f "$ws/Cargo.toml" ] || { echo "no workspace at $ws"; exit 1; }
for c in kit-style tw style-demo style-min; do
  mkdir -p "$ws/crates/$c"
  rsync -a --delete --exclude target "$here/crates/$c/" "$ws/crates/$c/"
done
if ! grep -q '"crates/kit-style"' "$ws/Cargo.toml"; then
  sed -i.bak 's|"crates/minimal"\]|"crates/minimal", "crates/kit-style", "crates/tw", "crates/style-demo", "crates/style-min"]|' "$ws/Cargo.toml"
  rm -f "$ws/Cargo.toml.bak"
fi
echo "synced into $ws"
