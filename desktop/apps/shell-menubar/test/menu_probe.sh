#!/usr/bin/env bash
# Trial only (T3192), removed before the branch lands. From kit/.
cli=$PWD/packages/cli/node/cli.mjs
eval "$(tests/lib/session.sh start 2)"
(cd ../desktop/apps/shell && node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs >/dev/null)
(cd packages/components/test/app && node "$cli" build --entry launches.tsx --css app.css --out dist/launches.mjs >/dev/null && node "$cli" build --entry shell.tsx --css app.css --out dist/shell.mjs >/dev/null)
cp -r ../desktop/system ../desktop/system-trial
patch -s -p3 -d ../desktop/system-trial < ../desktop/apps/shell-menubar/test/menu_probe_helper.patch || exit 1
(cd ../desktop/system-trial && CARGO_TARGET_DIR=/tmp/kst cargo build -q --release -p kit-system 2>&1 | tail -15)
test -x /tmp/kst/release/kit-system || exit 1
export KIT_SYSTEM_HELPER=/tmp/kst/release/kit-system
export PYTHONPATH=$PWD/../desktop/apps/shell-menubar/test
probe=../desktop/apps/shell-menubar/test/menu_probe.py
for i in $(seq 1 10); do for early in "" 1; do echo "@@@@ early=$early"; PROBE_EARLY=$early PROBE_LATE_LOAD=32 PROBE_WAIT=0 timeout 300 python3 $probe 0 2; done; done
