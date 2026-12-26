#!/bin/bash
# T1729, see README.md. Not to be made public: nothing of out/.
cd "$(dirname "$0")" || exit
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
# With no session there may be none: one of our own, taken away at the end.
if [ ! -w "$XDG_RUNTIME_DIR" ]; then XDG_RUNTIME_DIR=$(mktemp -d /var/tmp/pack.XXXXXX); trap 'rm -rf "${XDG_RUNTIME_DIR:?}"' EXIT; fi
for b in old new; do
  "compositor/target/$b/rouge-compositor" --help >/dev/null 2>start.txt; [ $? -lt 126 ] || { echo "the pack's compositor does not start here:"; cat start.txt; exit 1; }
done
python3 -I compositor/test/pack/run.py "$@"
code=$?; echo "exit $code; send back out/"; exit $code
