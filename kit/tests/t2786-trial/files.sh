# T2786 trial. From kit/: the whole Files check M times with the repair, built as a kit run builds.
set -e
[ -f target/addon/kit_node_host.node ] || KIT_ADDON_FEATURES='test-hooks kit-node-host/web' bash crates/node-host/build-addon.sh >/tmp/addon.log 2>&1
node packages/cli/node/fonts.mjs check "trial"
(cd ../apps/files && timeout 300 "$OLDPWD/../tools/yarn" run build >/dev/null &&
  timeout 120 node "$OLDPWD/packages/cli/node/cli.mjs" build --entry test/reopen.ts --css src/app.css --out dist/reopen.mjs >/dev/null)
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
for i in $(seq 1 "$1"); do
  timeout 120 python3 ../apps/files/test/check.py >/tmp/c.log 2>&1 || true
  echo "CHECK $i: $(grep -c '^PASS' /tmp/c.log) pass, $(grep -c '^FAIL' /tmp/c.log) fail $(grep -E '^(FAIL|Traceback)|opens-with' /tmp/c.log | cut -c1-200 | tr '\n' ' ')"
done
for s in reopen back; do
  timeout 120 python3 ../apps/files/test/$s.py >/tmp/c.log 2>&1 && code=0 || code=$?
  echo "CHECK $s: exit $code, $(grep -c '^PASS' /tmp/c.log) pass $(grep -E '^(FAIL|Traceback)' /tmp/c.log | cut -c1-200 | tr '\n' ' ')"
done
