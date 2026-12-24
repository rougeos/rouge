#!/usr/bin/env bash
# Trial only (T1497): the check after the check before it, as main's macOS job runs them, many times;
# and the flick's check with the poster as on main and as repaired. Prints its counts; exit 1 with any failure.
set -uo pipefail
root=$(cd "$(dirname "$0")/../../.." && pwd); cd "$root"
logs=${KIT_CI_LOGS:-$root/build/ci-logs}; mkdir -p "$logs"
menu() {  # NAME
  out=$(perl -e 'alarm shift; exec @ARGV' 120 python3 kit/packages/components/test/edit_menu.py 2>>"$logs/menu.log")
  runs=$((runs + 1))
  if ! grep -q '^PASS edit-menu.mac.no-field' <<<"$out"; then
    bad=$((bad + 1)); echo "--- $1 run $runs"; grep -E 'no-field|^FAIL|^UNJUDGED' <<<"$out"
  fi
}
failed=0
runs=0; bad=0
for i in $(seq 8); do
  perl -e 'alarm shift; exec @ARGV' 200 python3 kit/packages/components/test/reader_rows_mac.py >>"$logs/rows.log" 2>&1
  menu after-rows
done
echo "$([ $bad = 0 ] && echo PASS || echo FAIL) t1497.menu-after-rows: $bad of $runs failed"; [ $bad = 0 ] || failed=1
runs=0; bad=0
for i in $(seq 25); do menu alone; done
echo "$([ $bad = 0 ] && echo PASS || echo FAIL) t1497.menu-alone: $bad of $runs failed"; [ $bad = 0 ] || failed=1

window=$root/kit/target/release/examples/mac_flick
[ -x "$window" ] || { window=$root/kit/target/addon/mac_flick; chmod +x "$window"; }
[ "${RUNNER_ENVIRONMENT:-}" = github-hosted ] && defaults write com.apple.universalaccess reduceMotion -bool false
post=kit/tests/conformance/mac/post_scroll.swift
cp "$post" "$logs/post.fixed"
for variant in main fixed; do
  if [ $variant = main ]; then cp kit/tests/ci/post_scroll.main.swift "$post"; else cp "$logs/post.fixed" "$post"; fi
  noheld=0; passed=0
  for i in $(seq 8); do
    out=$(python3 kit/tests/conformance/mac_flick.py "$window" 2>>"$logs/flick-$variant.log")
    noheld=$((noheld + $(grep -o 'hold no speed' <<<"$out" | wc -l)))
    passed=$((passed + $(grep -c '^PASS' <<<"$out")))
    grep -E '^(FAIL|UNJUDGED)' <<<"$out" | cut -c1-400
  done
  echo "t1497.flick.$variant: $passed of 16 passed, $noheld attempts held no speed"
  grep posted_ms "$logs/flick-$variant.log" | head -60
done
exit $failed
