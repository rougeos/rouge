#!/usr/bin/env bash
# Trial (T1796), from kit/.
set -euo pipefail
(cd ../desktop/compositor && cargo build -q 2>&1 | tail -30)
binary=$(cd ../desktop/compositor && cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/debug/rouge-compositor
TOOLKITS_EXTRA= sh ../desktop/compositor/test/toolkits/fetch.sh "$PWD/../build/toolkits" | tail -5
python3 trial-t1796/gtk.py "$PWD/../build/toolkits/root" "$binary"
