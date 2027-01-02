#!/usr/bin/env bash
# The helper's whole check (README.md, "How it is built and checked"): build and the value's rules;
# then, side by side, the power family against the stand-in on a private bus, the sound family
# against stand-ins for the sound server's tools, the player family against stand-in players on a
# private bus, the units family against a stand-in manager, the apps family against folders made for
# it, the storage and notices families against files written as the account service writes them, the appearance,
# and wallpaper families against account folders made for them, the display family with the compositor's file of the screens, the accent that follows the
# wallpaper with both, the computer family against stand-in locale and time
# services and lists written as the base writes them, the session family against a stand-in login
# service, the status icons against stand-in apps on a private bus, the artwork program with the helper's asking of it,
# and the menus program against stand-in apps on a private bus;
# and last the crates against their list with the licences cargo reads.
# The unit job's stage `system` (tests/ci/suite.sh).
# Prints PASS/FAIL lines; exits non-zero on any failure.
set -uo pipefail
cd "$(dirname "$0")/.."
failed=0
t=$(date +%s)
cargo build --release --locked -q 2>&1 && echo "PASS system.build: kit-system in $(( $(date +%s) - t )) s, $(stat -c %s target/release/kit-system) bytes" \
  || { echo "FAIL system.build"; exit 1; }
cargo test --release --locked -q 2>&1 | grep -E "^test result|FAILED|panicked" ; [ "${PIPESTATUS[0]}" = 0 ] \
  && echo "PASS system.cargo-test" || { echo "FAIL system.cargo-test"; failed=1; }
# The families' checks, side by side, each with a bus and folders of its own, their time being mostly
# waits (T1247). A new one is a name here; its lines begin `PASS name.`.
parts=(power sound levels player units apps storage appearance displays wallpaper accent computer notices session status_icons artwork menus)
logs=$(mktemp -d)
trap 'rm -rf "$logs"' EXIT
pids=()
for p in "${parts[@]}"; do
  python3 -u "tests/$p.py" target/release >"$logs/$p" 2>&1 &
  pids+=($!)
done
# Printed in this order, each whole; the one waited for as it goes, so that one that hangs shows
# how far it came.
for i in "${!parts[@]}"; do
  p=${parts[i]}
  tail -n +1 -s 0.1 --pid="${pids[i]}" -f "$logs/$p"
  code=0; wait "${pids[i]}" || code=$?
  passed=$(grep -c "^PASS $p\." "$logs/$p")
  [ "$code" = 0 ] && [ "$passed" -gt 0 ] && continue
  echo "FAIL system.$p: tests/$p.py exit $code, $passed lines passed"
  failed=1
done
python3 tests/licences.py --metadata || failed=1
exit "$failed"
