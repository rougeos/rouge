# T041, a trial: builds the native module against the fork at its pin with our proposed patch (patches/rune/README.md).
#   patched.sh OUT [sed expression on the painter's icon.rs]
set -eu
OUT=$1; BREAK=${2:-}; R=/tmp/rune-proposed; PIN=pin-2026-12-23h
[ -d $R/.git ] || git -c advice.detachedHead=false clone -q --depth 1 --branch $PIN https://github.com/rougeos/rune $R
git -C $R -c advice.detachedHead=false checkout -q -f $PIN
git -C $R apply "$PWD/patches/rune/proposed/icons-fitted-at-scale-1.patch"
[ -z "$BREAK" ] || { sed -i "$BREAK" $R/crates/rune-runtime-paint/src/runtime/paint/content/icon.rs; echo "with a break: $BREAK"; }
C=/tmp/rune-proposed.toml
{ echo '[patch."https://github.com/rougeos/rune"]'
  for c in rune rune-core rune-dbus rune-edit rune-gpu rune-image rune-kit-core rune-media-av rune-media-surface \
           rune-present rune-render-core rune-render-fx rune-text rune-transfer rune-window; do
    echo "$c = { path = \"$R/crates/$c\" }"; done; } > $C
cargo build --release -p kit-node-host --config $C > /tmp/patched.log 2>&1 || { grep -E '^error' -A 14 /tmp/patched.log | head -120; exit 1; }
echo "warnings: $(grep -c '^warning' /tmp/patched.log || true)"; grep -A 6 'icons\?\.rs\|content/icon' /tmp/patched.log | head -20 || true
cp target/release/libkit_node_host.so "$OUT"; ls -la "$OUT" | cut -c20-
