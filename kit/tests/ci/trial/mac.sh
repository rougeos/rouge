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
  echo "$1: exit $?, $(( $(date +%s) - t )) s, load $(sysctl -n vm.loadavg), $(grep -c ^PASS r.log) PASS, $(grep -c ^FAIL r.log) FAIL, $(grep -c ^UNJUDGED r.log) UNJUDGED, $(grep -c 'not judged before' r.log) judged at a later start"
  grep -E "^(FAIL|UNJUDGED) " r.log | cut -c1-900
}
for i in 1 2 3 4 5 6; do round "fresh runner, $i" env; done
for n in 6 6 12 12 24 24; do round "beside $n busy processes" python3 tests/ci/trial/busy.py $n; done
exit 0
