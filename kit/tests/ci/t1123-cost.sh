#!/usr/bin/env bash
# Trial only (T1123), on a hosted Linux runner, from kit/: what a frame costs without and with the
# proposed patch, on the GPU painter over the software driver. The draws and bytes are what it is for.
set -uo pipefail
out=${KIT_JOB_FILES:?}; mkdir -p "$out"
build() {
  CI=true cargo build --release -p kit-backend-rune --example through_cost >"$out/$1.log" 2>&1 \
    || { grep -E '^error' -A 14 "$out/$1.log" | head -120; exit 1; }
  cp target/release/examples/through_cost "$out/through_cost-$1"
}
build main
rev=$(grep -m1 -oE 'rougeos/rune", rev = "[0-9a-f]+' Cargo.toml | grep -oE '[0-9a-f]{40}')
src=$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/git/checkouts/rune-*/"${rev:0:7}"*)
git -C "$src" apply "$PWD/patches/rune/proposed/backdrop-blur-behind-layers.patch" || exit 1
python3 tests/ci/t1123-times.py "$src/crates/rune-render-fx/src/backdrop_blur/through.rs" || exit 1
for name in rune-render-core rune-render-fx; do cargo clean --release -p $name; done
build patched
for i in 1 2 3 4; do for b in main patched; do timeout 240 "$out/through_cost-$b" start 2>&1 | sed "s/^/$b $i /"; done; done
for i in ${COST:-}; do for b in main patched; do timeout 240 "$out/through_cost-$b" 2 | sed "s/^/$b $i /"; done; done
rm -f "$out"/through_cost-*
