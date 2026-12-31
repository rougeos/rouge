#!/usr/bin/env bash
# The prototypes' behaviour tests (Linux, inside the build machine): builds the test apps, starts
# a headless session at scale 1, runs test/behaviour.py, stops the session. The components'
# runner (packages/components/test/behaviour.sh) runs these too, after its own; `--build-only`
# builds the apps for it.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
node "$kit/packages/cli/node/fonts.mjs" check "the prototypes' behaviour tests"
cd "$kit/apps/prototypes/test/app"
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry files.tsx --css app.css --out dist/files.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry messages.tsx --css app.css --out dist/messages.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry desktop.tsx --css app.css --out dist/desktop.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry materials.tsx --css app.css --out dist/materials.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry corners.tsx --css app.css --out dist/corners.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry liquidOverlay.tsx --css app.css --out dist/liquidOverlay.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry nowPlaying.tsx --css app.css --out dist/nowPlaying.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry barCenter.tsx --css app.css --out dist/barCenter.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry barRoom.tsx --css app.css --out dist/barRoom.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry appGrid.tsx --css app.css --out dist/appGrid.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry launcher.tsx --css app.css --out dist/launcher.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry notifications.tsx --css app.css --out dist/notifications.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry notificationsOnBlack.tsx --css app.css --out dist/notificationsOnBlack.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry appearance.tsx --css app.css --out dist/appearance.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry focusWithin.tsx --css app.css --out dist/focusWithin.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry lock.tsx --css app.css --out dist/lock.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry combined.tsx --css app.css --out dist/combined.mjs
# The Files and Messages prototypes as windows of their own (T304), from their own folders.
(cd "$kit/apps/prototypes/files" && timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry main.tsx --css ../app.css --out dist/app.mjs)
(cd "$kit/apps/prototypes/messages" && timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry main.tsx --css ../app.css --out dist/app.mjs)
if [ "${1:-}" = "--build-only" ]; then exit 0; fi
cd "$kit"
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
failed=0
timeout 300 python3 apps/prototypes/test/behaviour.py || failed=$((failed + $?))
# The middle of the black bar as one system (T194).
timeout 300 python3 apps/prototypes/test/bar_center.py || failed=$((failed + $?))
# The menu bar's room as its menus change: what plays goes to its place once (T606).
timeout 600 python3 apps/prototypes/test/bar_room.py || failed=$((failed + $?))
# No frame between an action and its settled picture (D70).
timeout 300 python3 apps/prototypes/test/settled.py || failed=$((failed + $?))
exit "$failed"
