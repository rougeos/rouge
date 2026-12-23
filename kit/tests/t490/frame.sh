# T490, a trial: every picture before and after the window's shadow is on the frame itself (no Rust change).
set -u
bad=0
snap() { local out=$1; shift; timeout --kill-after=10 900 node packages/canvas/node/cli.mjs snapshot "$@" --out "$out" > "$out.log" 2>&1 || { echo "snapshot $out: exit $?"; grep -E 'FAIL|error' "$out.log" | head -8; bad=1; }; tail -1 "$out.log"; }
all() { snap /tmp/$1-c packages/components --scale 2; snap /tmp/$1-p apps/prototypes --scale 2; snap /tmp/$1-t apps/tasks --scale 2; snap /tmp/$1-a ../apps --scale 2; snap /tmp/$1-s packages/components --scale 1; }
echo "built: ${KIT_BUILT:-no}"
[ "${KIT_BUILT:-no}" = yes ] || crates/node-host/build-addon.sh > /tmp/build0.log 2>&1 || { tail -20 /tmp/build0.log; exit 1; }
all before
cp tests/t490/windowFrame.tsx.txt packages/components/src/windowFrame.tsx
all after
mkdir -p "$KIT_JOB_FILES"
for p in c p t a s; do
  s=2; [ $p = s ] && s=1
  node packages/components/test/shadows-surfaces.mjs /tmp/before-$p /tmp/after-$p $s "FRAME-$p" --nodes | tee /tmp/change-$p.txt
  for f in $(sed -n 's/^FRAME-[a-z] DIFF \([^:]*\.png\):.*/\1/p' /tmp/change-$p.txt); do mkdir -p "$KIT_JOB_FILES/$p/before" "$KIT_JOB_FILES/$p/after"; cp "/tmp/before-$p/$f" "$KIT_JOB_FILES/$p/before/"; cp "/tmp/after-$p/$f" "$KIT_JOB_FILES/$p/after/"; done
done
for s in 1 2; do d=/tmp/after-c; [ $s = 1 ] && d=/tmp/after-s; for t in checks window-corner toolbar-size shadows-elevation shadows-window-macos; do a="$d $s"; [ $t = checks ] && a=$d; node packages/components/test/$t.mjs $a > /tmp/t.log 2>&1; echo "CHECK $t scale $s: exit $? $(grep -c ^PASS /tmp/t.log) pass"; grep '^FAIL' /tmp/t.log | head -5; done; done
for s in 1 2 3; do :; done; timeout 300 node packages/components/test/window-edge.mjs /tmp/edge > /tmp/t.log 2>&1; echo "CHECK window-edge: exit $? $(grep -c ^PASS /tmp/t.log) pass"; grep '^FAIL' /tmp/t.log | head
node packages/components/test/window-layout.mjs /tmp/after-p 2 > /tmp/t.log 2>&1; echo "CHECK window-layout: exit $? $(grep -c ^PASS /tmp/t.log) pass"; grep '^FAIL' /tmp/t.log | head -5
exit $bad
