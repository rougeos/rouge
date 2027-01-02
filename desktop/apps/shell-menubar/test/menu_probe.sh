#!/usr/bin/env bash
# Trial only (T3192), removed before the branch lands. From kit/. `check`: menu_key.py against the
# old and the new useSystemMenu.ts, and repeated; `probe`: presses and costs, old against new.
cli=$PWD/packages/cli/node/cli.mjs
eval "$(tests/lib/session.sh start 2)"
bar=../desktop/apps/shell-menubar
src=$bar/src/useSystemMenu.ts
build() { (cd ../desktop/apps/shell && node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs >/dev/null); }
(cd packages/components/test/app && node "$cli" build --entry launches.tsx --css app.css --out dist/launches.mjs >/dev/null && node "$cli" build --entry shell.tsx --css app.css --out dist/shell.mjs >/dev/null)
cp $src /tmp/new.ts
cp $bar/test/menu_probe_old.txt $src; build; cp ../desktop/apps/shell/dist/app.mjs /tmp/app-old.mjs
cp /tmp/new.ts $src; build; cp ../desktop/apps/shell/dist/app.mjs /tmp/app-new.mjs
export PYTHONPATH=$PWD/$bar/test
if [ "$1" = oldload ]; then
  cp $bar/test/menu_probe_oldcheck.txt $bar/test/menu_key_old.py
  for p in $(seq 1 16); do (while :; do :; done) & done
  for i in 1 2 3 4 5 6 7 8; do echo "=== old, loaded $i"; cp /tmp/app-old.mjs ../desktop/apps/shell/dist/app.mjs; timeout 280 python3 $bar/test/menu_key_old.py | grep -o '^[A-Z]* menu-key[^:]*\|.*failures.*\|"starts": [0-9]*'; done
  kill $(jobs -p)
  exit 0
fi
if [ "$1" = check ]; then
  for i in 1 2 3; do echo "=== old $i"; cp /tmp/app-old.mjs ../desktop/apps/shell/dist/app.mjs; timeout 240 python3 $bar/test/menu_key.py | cut -c1-200; done
  cp /tmp/app-new.mjs ../desktop/apps/shell/dist/app.mjs
  for i in 1 2 3 4 5 6; do echo "=== new $i"; timeout 240 python3 $bar/test/menu_key.py | cut -c1-200; done
  for p in $(seq 1 16); do (while :; do :; done) & done
  for i in 1 2 3 4; do echo "=== new, loaded $i"; timeout 280 python3 $bar/test/menu_key.py | cut -c1-300; done
  kill $(jobs -p)
  exit 0
fi
for i in $(seq 1 14); do for v in old new; do echo "@@@@ v=$v"; cp /tmp/app-$v.mjs ../desktop/apps/shell/dist/app.mjs; PROBE_LATE_LOAD=32 PROBE_WAIT=0 timeout 300 python3 $bar/test/menu_probe.py 0 2; done; done
for i in 1 2 3 4; do for v in old new; do echo "@@@@ v=idle-$v"; cp /tmp/app-$v.mjs ../desktop/apps/shell/dist/app.mjs; PROBE_WAIT=3 timeout 300 python3 $bar/test/menu_probe.py 0 2; done; done
