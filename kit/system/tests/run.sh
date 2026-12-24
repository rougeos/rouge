#!/usr/bin/env bash
# The helper's whole check (README.md, "How it is built and checked"): build, the value's rules, the
# power family against the stand-in on a private bus, the sound family against stand-ins for the
# sound server's tools, the player family against stand-in players on a private bus (each with 10 s
# at rest), the apps family against folders made for it, the artwork program and the helper's asking
# of it, and the crates against their list with the licences cargo reads. The unit job's stage `system` (tests/ci/suite.sh).
# Prints PASS/FAIL lines; exits non-zero on any failure.
set -uo pipefail
cd "$(dirname "$0")/.."
failed=0
t=$(date +%s)
cargo build --release --locked -q 2>&1 && echo "PASS system.build: kit-system in $(( $(date +%s) - t )) s, $(stat -c %s target/release/kit-system) bytes" \
  || { echo "FAIL system.build"; exit 1; }
cargo test --release --locked -q 2>&1 | grep -E "^test result|FAILED|panicked" ; [ "${PIPESTATUS[0]}" = 0 ] \
  && echo "PASS system.cargo-test" || { echo "FAIL system.cargo-test"; failed=1; }
python3 tests/power.py target/release || failed=1
python3 tests/sound.py target/release || failed=1
python3 tests/player.py target/release || failed=1
python3 tests/units.py target/release || failed=1
python3 tests/apps.py target/release || failed=1
python3 tests/artwork.py target/release || failed=1
python3 tests/licences.py --metadata || failed=1
exit "$failed"
