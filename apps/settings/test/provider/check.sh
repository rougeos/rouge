#!/bin/bash
# From kit/ after building the native module and vinput.
set -euo pipefail
kit=$PWD
trial=$kit/../apps/settings/test/provider
out=$kit/../build/settings-host
mkdir -p "$out"
(
    cd "$trial"
    node "$kit/packages/cli/node/cli.mjs" build --entry host.tsx \
        --css "$kit/packages/components/test/app/app.css" --out "$out/host.mjs"
    node child.mjs --bundle > "$out/child.mjs"
    node --test ./*.test.mjs
)
eval "$(tests/lib/session.sh start 1 assistive)"
trap 'tests/lib/session.sh stop' EXIT
timeout 90 python3 "$trial/check.py" "$out/host.mjs"
