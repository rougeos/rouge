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
python3 kit/tests/ci/t1497_rounds.py 150 quiet as-main no-hold || failed=1

exit $failed
