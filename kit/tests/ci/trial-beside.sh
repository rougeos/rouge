#!/usr/bin/env bash
# A trial (T1127), never landed: the build job's work in three orders, timed on one runner.
#   A  as now: the module, the pointer, the scrolling tool, the backend's tests, the system helper
#   B  the system helper beside the module, the rest after it
#   C  all of them beside the module: the scrolling tool and the tests in a copy of the target folder
# What runs beside the module gives way to it (nice).
set -uo pipefail
cd /src/kit
export KIT_ADDON_FEATURES=test-hooks
out=${KIT_JOB_FILES:-/tmp}; mkdir -p "$out"
now() { date +%s.%N; }
since() { awk -v a="$1" -v b="$(now)" 'BEGIN { printf "%.1f", b - a }'; }
module() { crates/node-host/build-addon.sh && cargo build --release -p vinput; }
scroll() { cargo build --release -p kit-backend-rune --example scroll_trace --config profile.release.package.kit-backend-rune.opt-level=0; }
tests() { cargo test --release --locked -p kit-backend-rune --lib --config profile.release.package.kit-backend-rune.opt-level=0; }
helper() { (cd system && cargo build --release --locked -q); }
part() { # part ORDER ROUND NAME COMMAND: runs it, says how long it took and when it ended
  local s code=0; s=$(now)
  "$4" >"$out/$1$2-$3.log" 2>&1 || code=$?
  echo "$1 $2 $3: took $(since "$s") s, ended at $(since "$t0") s, exit $code, compiled $(grep -c '^ *Compiling rune ' "$out/$1$2-$3.log") times the renderer"
}
du -sh target/release; cp -a target/release target-start
fresh() { rm -rf target/release target/beside system/target; cp -a target-start target/release; sync; }
for round in 1 2; do
  for order in A B C; do
    fresh; t0=$(now); before=$(awk '/^cpu /{print $2+$3+$4}' /proc/stat)
    case $order in
    A) part A $round module module; part A $round scroll scroll; part A $round tests tests; part A $round helper helper ;;
    B) (renice -n 10 $BASHPID >/dev/null; part B $round helper helper) &
       part B $round module module; part B $round scroll scroll; part B $round tests tests; wait ;;
    C) (renice -n 10 $BASHPID >/dev/null; part C $round helper helper) &
       (renice -n 10 $BASHPID >/dev/null; s=$(now); mkdir -p target/beside && cp -a target/release target/beside/release
        echo "C $round copy: took $(since "$s") s"; export CARGO_TARGET_DIR=$PWD/target/beside
        part C $round scroll scroll; part C $round tests tests) &
       part C $round module module; wait ;;
    esac
    echo "$order $round all: $(since "$t0") s, processor time $(awk -v b="$before" '/^cpu /{print ($2+$3+$4-b)/100}' /proc/stat) s, memory now $(free -m | awk '/^Mem:/{print $3}') MB"
    sha256sum target/release/libkit_node_host.so target/release/examples/scroll_trace target/beside/release/examples/scroll_trace 2>/dev/null | sed "s/^/$order $round /"
  done
done
