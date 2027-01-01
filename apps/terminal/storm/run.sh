#!/usr/bin/env bash
# T2916: a resize storm on the sessions' real holder and the real terminal engine. Linux only.
#
#   bash apps/terminal/storm/run.sh as-is      # the holder as it is
#   bash apps/terminal/storm/run.sh proposed   # with proposed.patch
#
# Ten runs of each case. Fails if any replay is not what was shown live. KIT_VT_PREFIX, if set,
# names a built libghostty-vt; else it is built (kit/tests/ci/terminal-engine.sh).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../.." && pwd)
mode=${1:?as-is or proposed}
work=$root/build/t2916/$mode
holder=os/services/environments/src
# The holder that keeps sizes (T2917): the checkout's once it is there, else that commit's.
from=18aa1b6a87
mkdir -p "$work/src/session"
if ! grep -q 'const MARKS' "$root/$holder/session/screen.rs"; then
  git -C "$root" cat-file -e "$from^{commit}" 2>/dev/null ||
    git -C "$root" fetch -q --depth=200 origin base/fdsdk-next
fi
mkdir -p "$work/src/session/screen"
for file in frame.rs session/main.rs session/keeper.rs session/screen.rs session/screen/tests.rs; do
  if grep -q 'const MARKS' "$root/$holder/session/screen.rs"; then
    cp "$root/$holder/$file" "$work/src/$file"
  else
    git -C "$root" show "$from:$holder/$file" >"$work/src/$file"
  fi
done
if [[ $mode == proposed ]]; then
  sed -i 's/^pub const MARKS: usize = 64;/pub const MARKS: usize = 1024;/' "$work/src/session/screen.rs"
  grep -q 'const MARKS: usize = 1024;' "$work/src/session/screen.rs"
fi
cp "$here/storm.rs" "$work/src/storm.rs"
cp "$here/Cargo.toml.in" "$work/Cargo.toml"
[[ -n ${KIT_VT_PREFIX:-} ]] || eval "$(bash "$root/kit/tests/ci/terminal-engine.sh")"
# The work folder is outside kit/, whose toolchain this is built with.
if command -v rustup >/dev/null; then
  RUSTUP_TOOLCHAIN=$(cd "$root/kit" && rustup show active-toolchain | cut -d' ' -f1)
  export RUSTUP_TOOLCHAIN
fi
(cd "$work" && cargo build --release -q)
# The holder's own tests, with what is proposed.
if [[ $mode == proposed ]]; then (cd "$work" && cargo test --release -q --bin rouge-session 2>&1 | tail -15); fi
long='someone@environment:/workspaces/project/with/a/rather/long/folder/name/in/it# '
failed=0
for case in bare long; do
  if [[ $case == bare ]]; then set -- --term nocaps; else set -- --ps1 "$long"; fi
  pids=()
  for run in 1 2 3 4 5 6 7 8 9 10; do
    "$work/target/release/storm" --drags 28 "$@" >"$work/$case-$run.log" 2>&1 &
    pids+=($!)
    # Half at a time: a loaded machine is part of what is tried.
    if ((run % 5 == 0)); then
      for pid in "${pids[@]}"; do wait "$pid" || failed=$((failed + 1)); done
      pids=()
    fi
  done
  for run in 1 2 3 4 5 6 7 8 9 10; do echo "$case run $run: $(grep -E 'told live|live/replay' "$work/$case-$run.log" | tr '\n' ' ')"; done
done
echo "$mode $(uname -m): $failed of 20 runs differ"
((failed == 0))
