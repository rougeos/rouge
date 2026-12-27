#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
(cd desktop/portal && cargo build --locked --profile checked -q && cp target/checked/rouge-portal /tmp/with)
git -c safe.directory="$PWD" fetch -q --depth 1 origin kit/joint-43c
git -c safe.directory="$PWD" checkout -q FETCH_HEAD -- desktop/portal/src
(cd desktop/portal && cargo build --locked --profile checked -q && cp target/checked/rouge-portal /tmp/without)
git -c safe.directory="$PWD" checkout -q HEAD -- desktop/portal/src
for v in without with; do echo "######## $v the repair"; python3 trial-t2124/retell.py /tmp/$v || echo "script ended $?"; done
echo "######## the unit tests"
(cd desktop/portal && cargo test --locked --profile checked -q 2>&1 | grep -E "test result|FAIL|panic|^error" )
