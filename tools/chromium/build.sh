#!/usr/bin/env bash
# Stage 4 (and the rebuild of stage 7), inside `box`: builds one configured
# target. TARGETS names other goals than the browser.
#
#     tools/chromium/box WORK /scripts/build.sh x64|arm64
set -euo pipefail
out=out/$1
goals=${TARGETS:-chrome chrome_sandbox chrome_crashpad_handler}
export NINJA_STATUS='[%f/%t %es] '
# shellcheck disable=SC2086
third_party/ninja/ninja -C "$out" $goals
