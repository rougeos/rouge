#!/usr/bin/env bash
# Smoke test: one label edit under dx serve --hot-patch; prints time to visible.
source /tmp/kit-env.sh; K=./target/release/kitctl
pkill -x dx; pkill -x kit-demo; pkill -f "linux/app/kit-demo"; sleep 1
(KIT_NO_ATSPI=1 setsid dx serve --hot-patch --bin kit-demo --features hotpatch --platform linux --interactive false > /tmp/kit-hot.log 2>&1 < /dev/null &)
until grep -aq "launching app" /tmp/kit-hot.log; do sleep 0.5; done
until $K ids >/dev/null 2>&1; do sleep 0.5; done; sleep 5
$K click tab-tasks > /dev/null
grep -a -iE "aslr|connect|patch" /tmp/kit-hot.log | tail -5
cp src/bin/kit-demo.rs /tmp/kd.orig
t0=$(date +%s.%N)
sed -i 's/"{} tasks, stored in {}"/"{} tasks (patched), stored in {}"/' src/bin/kit-demo.rs
for i in $(seq 240); do sleep 0.5; if $K tree 2>/dev/null | grep -q "(patched)"; then echo "visible after $(awk -v a=$t0 -v b=$(date +%s.%N) 'BEGIN{print b-a}') s"; break; fi; done
grep -a -iE "patch|panic" /tmp/kit-hot.log | tail -6
cp /tmp/kd.orig src/bin/kit-demo.rs
