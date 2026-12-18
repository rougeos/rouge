#!/usr/bin/env bash
# The components' behaviour and accessibility tests (Linux, inside the build machine): builds the
# test apps, starts a headless session at scale 1, runs test/behaviour.py and then the
# prototypes' flows (apps/prototypes/test/behaviour.py) in the same session, stops the session.
# The exit status is the number of failures of both.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
node "$kit/packages/react/node/fonts.mjs" check "the behaviour tests"
cd "$kit/packages/components/test/app"
timeout 120 node "$kit/packages/react/node/cli.mjs" build --entry main.tsx --css app.css --out dist/app.mjs
timeout 120 node "$kit/packages/react/node/cli.mjs" build --entry desktop.tsx --css app.css --out dist/desktop.mjs
timeout 120 node "$kit/packages/react/node/cli.mjs" build --entry tables.tsx --css app.css --out dist/tables.mjs
timeout 120 node "$kit/packages/react/node/cli.mjs" build --entry lists.tsx --css app.css --out dist/lists.mjs
timeout 120 node "$kit/packages/react/node/cli.mjs" build --entry caret.tsx --css app.css --out dist/caret.mjs
"$kit/apps/prototypes/test/behaviour.sh" --build-only
cd "$kit"
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
failed=0
timeout 300 python3 packages/components/test/behaviour.py || failed=$((failed + $?))
[ -z "${KIT_ONLY:-}" ] || [[ ",$KIT_ONLY," == *,prototypes,* ]] && { timeout 300 python3 apps/prototypes/test/behaviour.py || failed=$((failed + $?)); }
# No frame between an action and its settled picture (D70): the popups, then the prototypes.
[ -z "${KIT_ONLY:-}" ] && { timeout 300 python3 packages/components/test/settled.py || failed=$((failed + $?)); }
[ -z "${KIT_ONLY:-}" ] && { timeout 300 python3 apps/prototypes/test/settled.py || failed=$((failed + $?)); }
# Every kind of list lands an added, removed or moved row in one frame, at rest and gliding (T044).
[ -z "${KIT_ONLY:-}" ] || [[ ",$KIT_ONLY," == *,lists,* ]] && { timeout 600 python3 packages/components/test/lists.py || failed=$((failed + $?)); }
[ -z "${KIT_ONLY:-}" ] || [[ ",$KIT_ONLY," == *,caret,* ]] && { timeout 300 python3 packages/components/test/caret_height.py || failed=$((failed + $?)); }
# A window that loses focus with the pointer resting over it still scrolls, and cancels a held
# press (T071). Last: it takes the session's keyboard away and gives it back.
[ -z "${KIT_ONLY:-}" ] || [[ ",$KIT_ONLY," == *,blur,* ]] && { timeout 300 python3 packages/components/test/blur.py || failed=$((failed + $?)); }
exit "$failed"
