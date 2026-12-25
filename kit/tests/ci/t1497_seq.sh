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
python3 kit/tests/ci/t1497_rounds.py 120 quiet as-main || failed=1
python3 kit/tests/ci/t1497_rounds.py 80 busy as-main || failed=1

window=$root/kit/target/release/examples/mac_flick
[ -x "$window" ] || { window=$root/kit/target/addon/mac_flick; chmod +x "$window"; }
post=kit/tests/conformance/mac/post_scroll.swift
for variant in spin activity; do
  cp "kit/tests/ci/post_scroll.$variant.swift" "$post"
  noheld=0; passed=0
  for i in $(seq 6); do
    out=$(python3 kit/tests/conformance/mac_flick.py "$window" 2>>"$logs/flick-$variant.log")
    noheld=$((noheld + $(grep -o 'hold no speed' <<<"$out" | wc -l)))
    passed=$((passed + $(grep -c '^PASS' <<<"$out")))
    grep -E '^(FAIL|UNJUDGED)' <<<"$out" | cut -c1-600
  done
  echo "t1497.flick.$variant: $passed of 12 passed, $noheld attempts held no speed"
  grep posted_ms "$logs/flick-$variant.log" | head -12
  grep received_moves "$logs/flick-$variant.log" | head -12
done
exit $failed
