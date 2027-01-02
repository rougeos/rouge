#!/usr/bin/env bash
# The trial's job (T3191), from kit/: builds what it needs, then ROUNDS presses under LOAD. Removed
# before the branch lands.
set -e
cli=$PWD/packages/cli/node/cli.mjs
eval "$(tests/lib/session.sh start 2)"
(cd ../desktop/apps/shell && node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs >/dev/null)
(cd packages/components/test/app && node "$cli" build --entry launches.tsx --css app.css --out dist/launches.mjs >/dev/null && node "$cli" build --entry shell.tsx --css app.css --out dist/shell.mjs >/dev/null)
if [ "$1" = check ]; then exec timeout 240 python3 ../desktop/apps/shell-menubar/test/menu_key.py; fi
cd ../desktop/apps/shell-menubar/test && timeout 2400 python3 menu_key_repeats.py "$1" "$2"
