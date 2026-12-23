# T490, a trial: every picture of the library, the prototypes and the apps, before and after the change.
set -u
bad=0
snap() { local out=$1; shift; timeout --kill-after=10 900 node packages/canvas/node/cli.mjs snapshot "$@" --out "$out" > "$out.log" 2>&1 || { echo "snapshot $out: exit $?"; grep -E 'FAIL|error' "$out.log" | head -8; bad=1; }; tail -1 "$out.log"; }
all() { snap /tmp/$1-c packages/components --scale 2; snap /tmp/$1-p apps/prototypes --scale 2; snap /tmp/$1-t apps/tasks --scale 2; snap /tmp/$1-a ../apps --scale 2; snap /tmp/$1-s packages/components --scale 1; }
echo "built: ${KIT_BUILT:-no}"
[ "${KIT_BUILT:-no}" = yes ] || crates/node-host/build-addon.sh > /tmp/build0.log 2>&1 || { tail -20 /tmp/build0.log; exit 1; }
all before
bash tests/t490/change.sh /tmp/changed.node || exit 1
KIT_ADDON=/tmp/changed.node; export KIT_ADDON; all after; unset KIT_ADDON
# The same again without the change: what differs by itself.
all again
mkdir -p "$KIT_JOB_FILES"
for p in c p t a s; do
  s=2; [ $p = s ] && s=1
  node packages/components/test/shadows-surfaces.mjs /tmp/before-$p /tmp/again-$p $s "NOISE-$p"
  node packages/components/test/shadows-surfaces.mjs /tmp/before-$p /tmp/after-$p $s "CHANGE-$p" --nodes | tee /tmp/change-$p.txt
  for f in $(sed -n 's/^CHANGE-[a-z] DIFF \([^:]*\.png\):.*/\1/p' /tmp/change-$p.txt); do mkdir -p "$KIT_JOB_FILES/$p/before" "$KIT_JOB_FILES/$p/after"; cp "/tmp/before-$p/$f" "$KIT_JOB_FILES/$p/before/"; cp "/tmp/after-$p/$f" "$KIT_JOB_FILES/$p/after/"; done
done
du -sh "$KIT_JOB_FILES"
exit $bad
