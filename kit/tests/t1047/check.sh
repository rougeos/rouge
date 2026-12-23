# T1047, a trial: the clipped boxes' check on a native module with the repair and on one without.
set -u
bad=0; V=crates/backend-rune/src/view.rs
build() { KIT_ADDON=$1 crates/node-host/build-addon.sh > /tmp/build.log 2>&1 || { grep -E '^(error|warning: unused)' -A 14 /tmp/build.log | head -80; exit 1; }; grep -c '^warning' /tmp/build.log; ls -la $1 | cut -c20-; }
build /tmp/after.node
cp $V /tmp/view.rs; sed -i 's/(n.kind == Kind::View).then(|| crate::clip_box/(false).then(|| crate::clip_box/' $V; git diff --stat -- $V; build /tmp/before.node; cp /tmp/view.rs $V
snap() { local w=$1 out=$2; shift 2; KIT_ADDON=/tmp/$w.node timeout --kill-after=10 900 node packages/canvas/node/cli.mjs snapshot "$@" --out "$out" > "$out.log" 2>&1 || { echo "snapshot $out: exit $?"; grep -E 'FAIL|rror' "$out.log" | head -8; bad=1; }; tail -1 "$out.log"; }
for w in after before; do for s in 1 2; do snap $w /tmp/$w-f$s packages/components --only "Shadows: on boxes*" --scale $s; echo "== check, $w, scale $s"; timeout 60 node packages/components/test/clipped-shadow.mjs /tmp/$w-f$s $s > /tmp/c.log 2>&1; r=$?; echo "exit $r, $(grep -c ^PASS /tmp/c.log) pass, $(grep -c ^FAIL /tmp/c.log) fail"; if [ $w = after ]; then cat /tmp/c.log; [ $r = 0 ] || bad=1; else grep ^FAIL /tmp/c.log | head -20; [ $r != 0 ] || bad=1; fi; done; done
mkdir -p "$KIT_JOB_FILES"; cp -r /tmp/after-f2 /tmp/before-f2 "$KIT_JOB_FILES/"
exit $bad
