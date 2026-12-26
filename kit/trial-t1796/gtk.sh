#!/usr/bin/env bash
# Trials (T1796), from kit/, with the compositor a kit run built.
set -uo pipefail
binary=$PWD/target/compositor/rouge-compositor
ls -l "$binary"
chmod +x "$binary"
echo "######## our field"; (cd packages/components/test/app && node ../../../cli/node/cli.mjs build --entry fieldCaret.tsx --css app.css --out dist/fieldCaret.mjs) | tail -3; (eval "$(tests/lib/session.sh start 1)"; timeout 200 python3 trial-t1796/ours.py); exit 0
sh ../desktop/compositor/test/toolkits/fetch.sh "$PWD/../build/toolkits" | tail -5
timeout 600 python3 trial-t1796/gtk.py "$PWD/../build/toolkits/root" "$binary"
echo "exit $?"
