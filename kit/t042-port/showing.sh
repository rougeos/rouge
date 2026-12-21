#!/usr/bin/env bash
# T042, temporary: runs showing.py at the tree's pin. Run from kit/ in the workflow's container.
set -u
cd "$(dirname "$0")/.."
npm ci --no-audit --no-fund >/dev/null 2>&1
crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { echo "addon build failed"; exit 1; }
(cd packages/components/test/app && for e in main:app tables:tables; do timeout 120 node ../../../cli/node/cli.mjs build --entry ${e%%:*}.tsx --css app.css --out dist/${e##*:}.mjs >/dev/null 2>&1; done)
eval "$(tests/lib/session.sh start 1)"
tests/lib/session.sh assistive on >/dev/null
timeout 300 python3 t042-port/showing.py 2>&1 | tail -60
tests/lib/session.sh stop >/dev/null 2>&1
