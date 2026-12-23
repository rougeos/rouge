#!/usr/bin/env bash
# Trial only, never to land (T1111): first-size alone, with and without load, and with two faults.
cd "$(dirname "$0")/../../.." || exit 1
bash tests/ci/trial/compositor.sh || exit 1
module() { crates/node-host/build-addon.sh >build.log 2>&1 || { tail -30 build.log; exit 1; }; }
counts() { echo "$1: exit $2, $(grep -c ^PASS "$3") PASS, $(grep -c ^FAIL "$3") FAIL, $(grep -c ^UNJUDGED "$3") UNJUDGED, $(grep -c 'not judged before' "$3") judged at a later start"; grep -E "^(FAIL|UNJUDGED) " "$3" | cut -c1-${4:-900} | head -${5:-6}; }
module
for i in 1 2; do packages/components/test/behaviour.sh --only first-size >r.log 2>&1; counts "as it is, $i" $? r.log; done
for n in 8 16 32; do python3 tests/ci/trial/busy.py $n packages/components/test/behaviour.sh --only first-size >r.log 2>&1; counts "beside $n busy processes" $? r.log; done
for f in told-late shown-early; do
  git diff --quiet -- crates || git checkout -q -- crates
  python3 tests/ci/trial/fault.py $f && module
  packages/components/test/behaviour.sh --only first-size >r.log 2>&1; counts "fault $f" $? r.log 700 3
  grep -oE "^(PASS|FAIL|UNJUDGED) first-size.first.\w+" r.log | sort | uniq -c
done
exit 0
