#!/usr/bin/env bash
# Trial only (T1123), on a hosted Linux runner, from kit/: the windows' page on the GPU painter
# (lavapipe), as main draws it, or with the proposed patch built in.
#   tests/ci/t1123-trial.sh main | patched
set -uo pipefail
out=${KIT_JOB_FILES:?}; mkdir -p "$out" "$KIT_CI_LOGS"
if [ "$1" = patched ]; then
  rev=$(grep -m1 -oE 'rougeos/rune", rev = "[0-9a-f]+' Cargo.toml | grep -oE '[0-9a-f]{40}')
  cargo fetch -q --locked || exit 1
  src=$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/git/checkouts/rune-*/"${rev:0:7}"*)
  git -C "$src" apply "$PWD/patches/rune/proposed/backdrop-blur-behind-layers.patch" || exit 1
  for name in rune-render-core rune-render-fx; do cargo clean --release -p $name; done
  t=$(date +%s)
  if ! CI=true KIT_ADDON_FEATURES=test-hooks crates/node-host/build-addon.sh >"$out/build.log" 2>&1; then
    grep -E '^(error|warning: unused)' -A 14 "$out/build.log" | head -260
    echo "does not build, after $(( $(date +%s) - t )) s"; exit 1
  fi
  echo "built in $(( $(date +%s) - t )) s"
  grep -E '^warning' -A 6 "$out/build.log" | grep -E 'backdrop_blur|hazards|compact|rest\.rs|encode\.rs' -B 2 -A 4 | head -60
fi
ls -la target/addon/kit_node_host.node
[ -x target/release/vinput ] || CI=true cargo build --release -q -p vinput 2>&1 | tail -5
timeout 600 packages/components/test/behaviour.sh --only blur-layers 2>&1 | grep -v "Permission denied" | tail -30
cp -r tests/results/blur-layers "$out/" 2>/dev/null
export RUNE_CPU_FIRST=off
code=0
timeout 600 node packages/canvas/node/cli.mjs snapshot apps/prototypes/windows --only "Held" --out "$out/held" 2>&1 | tail -15
timeout 900 node apps/prototypes/test/window-motion.mjs "$out/window-motion" 2>&1 | tee "$out/window-motion.log" || code=$?
exit $code
