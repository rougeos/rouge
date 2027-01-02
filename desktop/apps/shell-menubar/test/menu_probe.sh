#!/usr/bin/env bash
# Trial only (T3192), removed before the branch lands. From kit/.
cli=$PWD/packages/cli/node/cli.mjs
eval "$(tests/lib/session.sh start 2)"
(cd ../desktop/apps/shell && node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs >/dev/null)
(cd packages/components/test/app && node "$cli" build --entry launches.tsx --css app.css --out dist/launches.mjs >/dev/null && node "$cli" build --entry shell.tsx --css app.css --out dist/shell.mjs >/dev/null)
python3 ../desktop/apps/shell-menubar/test/menu_probe_variants.py || exit 1
export PYTHONPATH=$PWD/../desktop/apps/shell-menubar/test
probe=../desktop/apps/shell-menubar/test/menu_probe.py
for i in $(seq 1 14); do for v in now read nowait; do echo "@@@@ v=$v"; cp /tmp/app-$v.mjs ../desktop/apps/shell/dist/app.mjs; PROBE_LATE_LOAD=32 PROBE_WAIT=0 timeout 300 python3 $probe 0 2; done; done
