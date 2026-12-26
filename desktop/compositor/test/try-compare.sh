#!/usr/bin/env bash
# A trial, not for landing (T985): the pass with one screen, the build before against this one.
set -euo pipefail
sed -n '/^"\$GITHUB_WORKSPACE/,/^for _ in/p' desktop/compositor/test/try-screens.sh > /tmp/setup.sh
. /tmp/setup.sh
build() { cargo build --locked --release --features scanout-check --bins --examples >/tmp/build.log 2>&1 || { grep -A8 '^error' /tmp/build.log | head -40; return 1; }; }
build; cp target/release/rouge-compositor /tmp/new
git fetch -q --depth 1 origin 67567cd7eac517e1e89d54dc0bff2d8247b194d2
git checkout -q 67567cd7eac517e1e89d54dc0bff2d8247b194d2 -- src
build; cp target/release/rouge-compositor /tmp/old
git checkout -q HEAD -- src
cd ../..
card=; for c in /dev/dri/card*; do if readlink -f "/sys/class/drm/$(basename "$c")/device" | grep -q vkms; then card=$c; break; fi; done; echo "card: $card"
python3 -I /tmp/compare.py "$card" desktop/compositor/target/release/examples/scanout-probe
