#!/usr/bin/env bash
# The trial's job (T3191), from kit/. Removed before the branch lands.
cli=$PWD/packages/cli/node/cli.mjs
eval "$(tests/lib/session.sh start 2)"
(cd ../desktop/apps/shell && node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs >/dev/null)
(cd packages/components/test/app && node "$cli" build --entry launches.tsx --css app.css --out dist/launches.mjs >/dev/null && node "$cli" build --entry shell.tsx --css app.css --out dist/shell.mjs >/dev/null)
menubar=../desktop/apps/shell-menubar
if [ "$1" = faults ]; then
  src=$menubar/src/useSystemMenu.ts
  cp $src /tmp/whole.ts
  for fault in long-wait no-helper both; do
    cp /tmp/whole.ts $src
    [ $fault != no-helper ] && sed -i 's/^const WORK_WAIT_MS = 100;/const WORK_WAIT_MS = 300;/' $src
    [ $fault != long-wait ] && sed -i '/useSystemValue(loginSession.sleep);/d' $src
    (cd ../desktop/apps/shell && node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs >/dev/null)
    echo "=== fault: $fault"
    timeout 240 python3 $menubar/test/menu_key.py | cut -c1-200
  done
  exit 0
fi
bad=0
for i in 1 2 3 4 5 6; do echo "=== run $i"; timeout 240 python3 $menubar/test/menu_key.py | cut -c1-200 || true; done
