#!/usr/bin/env bash
# Trial only, never to land (T1111): first-size on macOS 27, on a fresh runner and beside busy processes.
root=$PWD
npm ci --no-audit --no-fund >npm.log 2>&1 || { tail npm.log; exit 1; }
(cd kit/packages/components/test/app && node ../../../cli/node/cli.mjs build --entry firstSize.tsx --css app.css --out dist/firstSize.mjs) | tail -1
export KIT_ADDON=$root/kit/target/mac-checks/kit_node_host.node
cd kit || exit 1
sw_vers -productVersion
round() {
  t=$(date +%s)
  "${@:2}" python3 packages/components/test/first_size.py >r.log 2>&1
  echo "$1: exit $?, $(( $(date +%s) - t )) s, $(grep -c ^PASS r.log) PASS, $(grep -c ^FAIL r.log) FAIL, $(grep -c ^UNJUDGED r.log) UNJUDGED, $(grep -c 'not judged before' r.log) judged at a later start; big and late: $(grep -oE 'told.(big|late).mac: .*' r.log | grep -oE '"box": .*' | tr -d '\n')"
  grep -E "^(FAIL|UNJUDGED) " r.log | cut -c1-1300
}
for i in 1 2 3 4 5 6 7 8; do round "fresh runner, $i" env; done
for i in 1 2 3 4 5 6; do round "beside 12 busy processes, $i" python3 tests/ci/trial/busy.py 12; done
for f in told-late shown-early; do
  for i in 1 2 3; do round "fault $f, $i" env KIT_ADDON=$root/kit/target/mac-checks/$f.node; done
  round "fault $f beside 12 busy processes" env KIT_ADDON=$root/kit/target/mac-checks/$f.node python3 tests/ci/trial/busy.py 12
done
exit 0
