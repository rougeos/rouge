#!/usr/bin/env bash
# T356 probe (never merged): the fallback-fonts check's own rate, N fresh starts without the
# option and N with it (one bad start fails the check; the count of bad starts is the rate).
set -uo pipefail
N=${1:-60}
cd /src/kit/packages/components/test/app
timeout 120 node /src/kit/packages/cli/node/cli.mjs build --entry fallbackFonts.tsx --css app.css --out dist/fallbackFonts.mjs
cd /src/kit
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
echo "=== without the option"
KIT_FALLBACK_STARTS=$N timeout 1800 python3 packages/components/test/fallback_fonts.py
echo "=== with the option"
KIT_T356_BEFORE_DRAWING=1 KIT_FALLBACK_STARTS=$N timeout 1800 python3 packages/components/test/fallback_fonts.py
