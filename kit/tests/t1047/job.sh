# T1047, a trial: the clipped boxes' check on a native module with the repair and on one without, then every picture of both.
set -u
bad=0; V=crates/backend-rune/src/view.rs
build() { KIT_ADDON=$1 crates/node-host/build-addon.sh > /tmp/build.log 2>&1 || { grep -E '^(error|warning: unused)' -A 14 /tmp/build.log | head -80; exit 1; }; grep -c '^warning' /tmp/build.log; ls -la $1 | cut -c20-; }
build /tmp/after.node
cp $V /tmp/view.rs; sed -i 's/(n.kind == Kind::View).then(|| crate::clip_box/(false).then(|| crate::clip_box/' $V; git diff --stat -- $V; build /tmp/before.node; cp /tmp/view.rs $V
snap() { local w=$1 out=$2; shift 2; KIT_ADDON=/tmp/$w.node timeout --kill-after=10 900 node packages/canvas/node/cli.mjs snapshot "$@" --out "$out" > "$out.log" 2>&1 || { echo "snapshot $out: exit $?"; grep -E 'FAIL|rror' "$out.log" | head -8; bad=1; }; tail -1 "$out.log"; }
for w in after before; do for s in 1 2; do snap $w /tmp/$w-f$s packages/components --only "Shadows: on boxes*" --scale $s; echo "== check, $w, scale $s"; timeout 60 node packages/components/test/clipped-shadow.mjs /tmp/$w-f$s $s > /tmp/c.log 2>&1; r=$?; echo "exit $r, $(grep -c ^PASS /tmp/c.log) pass, $(grep -c ^FAIL /tmp/c.log) fail"; if [ $w = after ]; then cat /tmp/c.log; [ $r = 0 ] || bad=1; else grep ^FAIL /tmp/c.log | head -20; [ $r != 0 ] || bad=1; fi; done; done
mkdir -p "$KIT_JOB_FILES"; cp -r /tmp/after-f2 /tmp/before-f2 "$KIT_JOB_FILES/"
all() { snap $1 /tmp/$1-c packages/components --scale 2; snap $1 /tmp/$1-p apps/prototypes --scale 2; snap $1 /tmp/$1-t apps/tasks --scale 2; snap $1 /tmp/$1-a ../apps --scale 2; snap $1 /tmp/$1-s packages/components --scale 1; }
all before; all after
for p in c p t a s; do
  s=2; [ $p = s ] && s=1
  node packages/components/test/shadows-surfaces.mjs /tmp/before-$p /tmp/after-$p $s "PIC-$p" | tee /tmp/change-$p.txt
  for f in $(sed -n 's/^PIC-[a-z] DIFF \([^:]*\.png\):.*/\1/p' /tmp/change-$p.txt); do mkdir -p "$KIT_JOB_FILES/$p/before" "$KIT_JOB_FILES/$p/after"; cp "/tmp/before-$p/$f" "$KIT_JOB_FILES/$p/before/"; cp "/tmp/after-$p/$f" "$KIT_JOB_FILES/$p/after/"; done
done
for s in 1 2; do d=/tmp/after-c; [ $s = 1 ] && d=/tmp/after-s; for t in checks window-corner toolbar-size shadows-elevation shadows-window-macos; do a="$d $s"; [ $t = checks ] && a=$d; node packages/components/test/$t.mjs $a > /tmp/t.log 2>&1; echo "CHECK $t scale $s: exit $? $(grep -c ^PASS /tmp/t.log) pass"; grep '^FAIL' /tmp/t.log | head -5; done; done
node packages/components/test/checks.mjs /tmp/after-p > /tmp/t.log 2>&1; echo "CHECK checks, prototypes: exit $?"; grep '^FAIL' /tmp/t.log | head -5
echo "== Quick Look's behaviour, with the repair"
KIT_ADDON=/tmp/after.node timeout 400 bash packages/components/test/behaviour.sh --only quick-look > /tmp/ql.log 2>&1; r=$?; echo "exit $r, $(grep -c '^ *PASS' /tmp/ql.log) pass, $(grep -c '^ *FAIL' /tmp/ql.log) fail"; [ $r = 0 ] || { bad=1; grep FAIL /tmp/ql.log | head; tail -5 /tmp/ql.log; }
K=$PWD
if (cd packages/components/test/app && KIT_ADDON=/tmp/after.node timeout 120 node "$K/packages/cli/node/cli.mjs" build --entry clipcost.tsx --css app.css --out dist/clipcost.mjs); then
  sed -e 's/"fade.mjs"/"clipcost.mjs"/' -e 's/"fade" if lid == "fd-tall" else "no fade"/"one box" if lid == "fd-tall" else "two boxes by hand"/' -e 's/1200x900/1200x860/' tests/bench/scroll_fade.py > tests/bench/clip_cost.py
  for s in 1 2; do for w in after before; do ( eval "$(tests/lib/session.sh start $s)"; echo "== cost, $w, scale $s"; KIT_ADDON=/tmp/$w.node timeout 200 python3 tests/bench/clip_cost.py --rounds 14 ) || bad=1; done; done
else bad=1; fi
exit $bad
