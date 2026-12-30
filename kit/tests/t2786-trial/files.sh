# T2786 trial. From kit/: N starts each of Files with the repair, without it, and main's app, in turn;
# then the part's check M times with the repair and 5 times without it.
set -e
[ -f target/addon/kit_node_host.node ] || bash crates/node-host/build-addon.sh >/tmp/addon.log 2>&1
build() { (cd ../apps/files && timeout 300 "$OLDPWD/../tools/yarn" run build >/dev/null) ; }
node packages/cli/node/fonts.mjs check "trial"
git fetch -q --depth 1 origin main
git -C .. show FETCH_HEAD --no-patch --format='main is %h %s'
main=$(git rev-parse FETCH_HEAD)
git fetch -q --depth 1 origin kit/joint-81
joint=$(git rev-parse FETCH_HEAD)
dist=$PWD/../apps/files/dist
made=""
for v in fixed unfixed main; do
  git -C .. checkout -q HEAD -- apps/files/src
  case $v in unfixed) git -C .. checkout -q $joint -- apps/files/src ;; main) git -C .. checkout -q $main -- apps/files/src ;; esac
  build; cp $dist/app.mjs $dist/$v.mjs
  made="$made $v=$dist/$v.mjs"
done
git -C .. checkout -q HEAD -- apps/files/src
(cd ../apps/files && ../../tools/yarn run test >/tmp/test.log 2>&1) && echo "FILES TESTS passed: $(grep -E '^# (pass|fail)' /tmp/test.log | tr '\n' ' ')" || { echo "FILES TESTS FAILED"; grep -E '^not ok|✖' /tmp/test.log | head -20; }
(cd .. && tools/yarn vp check apps/files/src/filesWindow.tsx) || echo "VP CHECK FAILED"
# The part's own build, as its file says it.
(cd ../apps/files && timeout 120 node "$OLDPWD/packages/cli/node/cli.mjs" build --entry test/reopen.ts --css src/app.css --out dist/reopen.mjs >/dev/null)
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
TRIAL_KIT=$PWD timeout 900 python3 tests/t2786-trial/measure.py "$1" $made
run() { timeout 120 python3 ../apps/files/test/check.py >/tmp/c.log 2>&1 || true
  echo "CHECK $1 $2: $(grep -c '^PASS' /tmp/c.log) pass $(grep -E '^(FAIL|Traceback)' /tmp/c.log | cut -c1-200 | tr '\n' ' ')"; }
for i in $(seq 1 "$2"); do cp $dist/fixed.mjs $dist/app.mjs; run fixed $i; done
for i in 1 2 3 4 5; do cp $dist/unfixed.mjs $dist/app.mjs; run unfixed $i; done
cp $dist/fixed.mjs $dist/app.mjs
timeout 120 python3 ../apps/files/test/reopen.py 2>&1 | grep -E '^(FAIL|Traceback)|Error' || echo "REOPEN no FAIL line, exit ${PIPESTATUS[0]}"
timeout 120 python3 ../apps/files/test/back.py 2>&1 | grep -E '^(FAIL|Traceback)|Error' || echo "BACK no FAIL line, exit ${PIPESTATUS[0]}"
