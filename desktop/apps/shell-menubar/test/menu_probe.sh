#!/usr/bin/env bash
# Trial only (T3192), removed before the branch lands. From kit/.
cli=$PWD/packages/cli/node/cli.mjs
eval "$(tests/lib/session.sh start 2)"
(cd ../desktop/apps/shell && node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs >/dev/null)
(cd packages/components/test/app && node "$cli" build --entry launches.tsx --css app.css --out dist/launches.mjs >/dev/null && node "$cli" build --entry shell.tsx --css app.css --out dist/shell.mjs >/dev/null)
export PYTHONPATH=$PWD/../desktop/apps/shell-menubar/test
probe=../desktop/apps/shell-menubar/test/menu_probe.py
file target/addon/kit_node_host.node
readelf -S target/addon/kit_node_host.node | grep -c symtab
for load in 0 32; do for i in 1 2; do timeout 300 python3 $probe $load; done; done
