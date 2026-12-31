#!/usr/bin/env bash
# T2975, a trial: t2975.sh PATH TRIALS LOADPROCESSES. In a hosted job, from kit/.
set -eu
kit=$PWD
(cd packages/components/test/app && node "$kit/packages/cli/node/cli.mjs" build --entry longMenus.tsx --css app.css --out dist/long_menus.mjs)
eval "$(tests/lib/session.sh start 1)"
for i in $(seq 1 "$3"); do timeout 2400 sh -c 'while :; do :; done' & done
nproc
python3 packages/components/test/t2975_measure.py "$1" "$2" 2100
kill $(jobs -p) 2>/dev/null || true
