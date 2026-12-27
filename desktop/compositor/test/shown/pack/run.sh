#!/bin/bash
# See README.md. Not to be made public: nothing of out/.
cd "$(dirname "$0")" || exit
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
# No core file: nothing of one is wanted, and writing it takes a while.
ulimit -c 0
# With no session there may be none: one of our own, taken away at the end.
if [ ! -w "$XDG_RUNTIME_DIR" ]; then XDG_RUNTIME_DIR=$(mktemp -d /var/tmp/pack.XXXXXX); trap 'rm -rf "${XDG_RUNTIME_DIR:?}"' EXIT; fi
"compositor/target/rouge-compositor" --help >/dev/null 2>start.txt; [ $? -lt 126 ] || { echo "the pack's compositor does not start here:"; cat start.txt; exit 1; }
rm -f start.txt
python3 -I compositor/test/shown/pack/run.py "$@" & p=$!
# Ended from outside, or its connection lost: the program ends what it started, and is waited for.
trap 'kill -TERM $p 2>/dev/null' INT TERM HUP
while wait $p; code=$?; kill -0 $p 2>/dev/null; do :; done
echo "exit $code; send back out/"; exit $code
