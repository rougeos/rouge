#!/usr/bin/env bash
# Trial only (T1497): the check's first question with Reduce Motion off, as the flick's step leaves the
# session for every later step of main's macOS job; and the flick's poster waiting in two ways.
set -uo pipefail
root=$(cd "$(dirname "$0")/../../.." && pwd); cd "$root"
logs=${KIT_CI_LOGS:-$root/build/ci-logs}; mkdir -p "$logs"
echo "reduce motion before: $(defaults read com.apple.universalaccess reduceMotion 2>&1 | head -1)"
[ "${RUNNER_ENVIRONMENT:-}" = github-hosted ] && defaults write com.apple.universalaccess reduceMotion -bool false
echo "reduce motion now: $(defaults read com.apple.universalaccess reduceMotion 2>&1 | head -1)"
failed=0
python3 kit/tests/ci/t1497_rounds.py 200 quiet repaired 2>&1 || failed=1
python3 kit/tests/ci/t1497_rounds.py 60 busy repaired 2>&1 || failed=1
python3 kit/packages/components/test/edit_menu.py 2>&1 || failed=1
python3 kit/tests/ci/t1497_rounds.py 150 quiet unrepaired 2>&1
window=$root/kit/target/release/examples/mac_flick
[ -x "$window" ] || { window=$root/kit/target/addon/mac_flick; chmod +x "$window"; }
for i in $(seq 6); do python3 kit/tests/conformance/mac_flick.py "$window" 2>>"$logs/flick.log" | grep -E '^(PASS|FAIL|UNJUDGED)' | cut -c1-400 || failed=1; done
exit $failed
