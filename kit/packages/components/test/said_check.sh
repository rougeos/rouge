# TEMPORARY (T2635): the checks of what is announced, green and then with the fault put back. From kit/.
[ "${KIT_BUILT:-}" = yes ] || KIT_ADDON_FEATURES="test-hooks" crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { tail -20 /tmp/addon.log; exit 1; }
[ -x target/release/vinput ] || cargo build -q --release -p vinput
eval "$(tests/lib/session.sh start 1 pixman)"
checks() { bash packages/components/test/behaviour.sh --only "$1" > /tmp/b.log 2>&1; echo "-- $1: exit $?, PASS $(grep -c '^PASS' /tmp/b.log), FAIL $(grep -c '^FAIL' /tmp/b.log), UNJUDGED $(grep -c '^UNJUDGED' /tmp/b.log)"; grep -E "^(FAIL|UNJUDGED)|segmented\.chosen|assistive\.choice" /tmp/b.log | cut -c1-600; }
checks segmented,assistive
echo "-- the fault: the control announces again"
git fetch -q --depth 1 origin kit/joint-74 && git show FETCH_HEAD:kit/packages/components/src/segmentedControl.tsx > packages/components/src/segmentedControl.tsx && git diff --stat
checks segmented
git checkout -q packages/components/src/segmentedControl.tsx
tests/lib/session.sh stop
cd ..
npm test -w @rouge-kit/components > /tmp/unit.log 2>&1; echo "-- unit: exit $?"; grep -E "^(# |ℹ )(tests|pass|fail)|^not ok|✖" /tmp/unit.log | head -30
npm run typecheck > /tmp/types.log 2>&1; echo "-- types: exit $?"; grep -E "error" /tmp/types.log | head
(cd kit && node packages/cli/node/cli.mjs intl check --all > /tmp/intl.log 2>&1; echo "-- translations: exit $?"; tail -3 /tmp/intl.log)
