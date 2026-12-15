#!/usr/bin/env bash
# What rustfmt and dx fmt (through dxfmt/, the same library calls) do to rsx!.
#
#   lsp/format-check.sh BASICS_RS DXFMT_BINARY OUT_DIR
#
# Makes a messy copy of basics.rs: one Rust statement and one rsx! element are
# mis-indented and mis-spaced. Then records the diff each formatter produces.
set -euo pipefail
src=$1; dxfmt=$2; out=$3
work=$(mktemp -d /tmp/edcheck-fmt.XXXX)
python3 -I - "$src" "$work/messy.rs" <<'EOF'
import sys
s = open(sys.argv[1], encoding="utf-8").read()
s = s.replace("    let mut count = use_signal(|| 0);", "    let mut count   =   use_signal(||   0);", 1)
s = s.replace('            button {\n                id: "counter-button",\n                class: "primary",',
              '            button {\n  id: "counter-button",\n                                class:    "primary"   ,', 1)
s = s.replace('        h1 { "Basics" }', '        h1 {     "Basics"   }', 1)
open(sys.argv[2], "w", encoding="utf-8").write(s)
EOF
cp "$work/messy.rs" "$work/rustfmt.rs"
rustfmt --edition 2024 "$work/rustfmt.rs"
{ echo "### rustfmt (diff messy -> formatted)"; diff -u "$work/messy.rs" "$work/rustfmt.rs" | sed "s|$work/||g" || true; } > "$out/format-rustfmt.diff"
"$dxfmt" "$work/messy.rs" > "$work/dxfmt.rs" 2> "$out/format-dxfmt.stderr" || true
{ echo "### dx fmt library calls (diff messy -> formatted)"; diff -u "$work/messy.rs" "$work/dxfmt.rs" | sed "s|$work/||g" || true; } > "$out/format-dxfmt.diff"
# dx fmt on the untouched original: does it agree with the file as written?
"$dxfmt" "$src" > "$work/orig-dxfmt.rs" 2>/dev/null || true
{ echo "### dx fmt on the unmodified basics.rs"; diff -u "$src" "$work/orig-dxfmt.rs" | sed "s|$(dirname "$src")/||g" || true; } > "$out/format-dxfmt-original.diff"
rm -rf "$work"
wc -l "$out"/format-*.diff
