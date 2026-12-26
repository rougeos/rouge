#!/usr/bin/env bash
# Trials (T1796), from kit/, with the compositor a kit run built.
set -uo pipefail
binary=$PWD/target/compositor/rouge-compositor
ls -l "$binary"
chmod +x "$binary"
echo "######## other makers"
sh ../desktop/compositor/test/toolkits/fetch.sh "$PWD/../build/toolkits" | tail -5
timeout 600 python3 trial-t1796/gtk.py "$PWD/../build/toolkits/root" "$binary"
echo "exit $?"
