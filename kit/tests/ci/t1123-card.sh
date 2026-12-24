#!/usr/bin/env bash
# Trial only (T1123), on a hosted x86_64 Linux runner, from kit/: builds the two programs that
# t1123-card-run.sh runs on a machine with a graphics card, and runs that script here once.
set -uo pipefail
out=${KIT_JOB_FILES:?}; card=$out/card; mkdir -p "$card"
build() {
  CI=true cargo build --release -p kit-backend-rune --example through_cost >"$out/$1.log" 2>&1 \
    || { grep -E '^error' -A 14 "$out/$1.log" | head -120; exit 1; }
  strip -o "$card/through_cost-$1" target/release/examples/through_cost
}
build main
rev=$(grep -m1 -oE 'rougeos/rune", rev = "[0-9a-f]+' Cargo.toml | grep -oE '[0-9a-f]{40}')
src=$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/git/checkouts/rune-*/"${rev:0:7}"*)
git -C "$src" apply "$PWD/patches/rune/proposed/backdrop-blur-behind-layers.patch" || exit 1
for name in rune-render-core rune-render-fx; do cargo clean --release -p $name; done
build patched
cp tests/ci/t1123-card-run.sh "$card/run.sh"; chmod +x "$card/run.sh"
(cd "$card" && sha256sum through_cost-* >SHA256SUMS && cat SHA256SUMS && ls -la)
echo "libraries:"; ldd "$card/through_cost-patched"
echo "newest glibc symbol: $(objdump -T "$card/through_cost-patched" | grep -oE 'GLIBC_[0-9.]+' | sort -uV | tail -1)"
time timeout 900 bash "$card/run.sh"; echo "run.sh: exit $?"
ls -la "$card"
