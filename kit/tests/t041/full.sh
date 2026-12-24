# T041, a trial: every picture with the patch and without it (the framework's own drawing before), the pictures' checks, the
# cost of a first frame, and two breaks that the check must see.
set -u
bad=0; F=$KIT_JOB_FILES; mkdir -p "$F"; I=crates/backend-rune/src/icons.rs
step() { echo "== $1"; shift; local s=$SECONDS; "$@"; local r=$?; echo "exit $r, $((SECONDS - s)) s"; [ $r = 0 ] || bad=1; return $r; }
[ -f /tmp/after.node ] || step "the module with the patch" bash tests/t041/patched.sh /tmp/after.node || exit 1
snap() { local w=$1 out=$2; shift 2; KIT_ADDON=/tmp/$w.node timeout --kill-after=10 900 node packages/canvas/node/cli.mjs snapshot "$@" --out "$out" > "$out.log" 2>&1 || { echo "snapshot $out: exit $?"; grep -E 'FAIL|rror' "$out.log" | head -8; bad=1; }; }
echo "== the pictures' part, whole"; KIT_ADDON=/tmp/after.node timeout --kill-after=10 1500 bash packages/components/test/snapshots.sh /tmp/part > /tmp/part.log 2>&1; r=$?; echo "exit $r, $(grep -c '^PASS' /tmp/part.log) pass"; grep -E '^FAIL|rror' /tmp/part.log | head -20; [ $r = 0 ] || { bad=1; tail -5 /tmp/part.log; }
[ "${1:-}" = part ] && exit $bad
cp $I /tmp/icons.rs; cp tests/t041/icons-before.rs $I
step "the module before" crates/node-host/build-addon.sh > /tmp/before.log 2>&1; tail -2 /tmp/before.log; cp target/addon/kit_node_host.node /tmp/before.node; cp /tmp/icons.rs $I
for s in 1 1.25 1.5 2; do for w in before after; do snap $w /tmp/$w-$s packages/components --scale $s; done; node tests/t041/same.mjs /tmp/before-$s /tmp/after-$s $s $([ $s = 1 ] && echo "$F/scale-1") > /tmp/same-$s.txt; head -12 /tmp/same-$s.txt; [ $s = 1 ] || grep -q ', 0 changed' /tmp/same-$s.txt || bad=1; done
cp /tmp/same-*.txt "$F/"
K=$PWD
if (cd packages/components/test/app && timeout 120 node "$K/packages/cli/node/cli.mjs" build --entry iconcost.tsx --css app.css --out dist/iconcost.mjs > /tmp/bundle.log 2>&1); then
  mkdir -p tests/run
  for turn in 1 2 3; do ( eval "$(tests/lib/session.sh start 1)"; KIT_ADDON=/tmp/before.node timeout 100 python3 tests/t041/cost.py "before     "; KIT_ADDON=/tmp/after.node KIT_ICON_FIT=0 timeout 100 python3 tests/t041/cost.py "switched off"; KIT_ADDON=/tmp/after.node timeout 100 python3 tests/t041/cost.py "fitted     "; tests/lib/session.sh stop > /dev/null 2>&1 ) || bad=1; done
else tail -5 /tmp/bundle.log; bad=1; fi
exit $bad
