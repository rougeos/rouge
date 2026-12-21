#!/usr/bin/env bash
# T356 probe (never merged): the proposed patch's port copy type-checks on the port's tip
# (patched-2026-12-21 of the fork): `cargo check` of the renderer's library, no tests.
set -euo pipefail
dst=/tmp/t356-port
rm -rf "$dst"
git clone -q --depth 1 -b patched-2026-12-21 https://github.com/rougeos/rune "$dst"
cd "$dst"
git log --oneline -1
git apply --whitespace=nowarn /src/kit/t356-probe/port.diff
git diff --stat | tail -1
CARGO_TARGET_DIR=/cargo/t356-port-target cargo check -q -p rune --lib 2>&1 | grep -E "^(error|warning: unused)" -A6 | head -60
echo "PORT CHECK exit ${PIPESTATUS[0]}"
