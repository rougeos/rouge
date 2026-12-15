#!/usr/bin/env bash
# Run inside the Linux machine (through opt/dev/m.sh): build the host addon against a copy of Rune
# with rune-any-thread.patch applied, in its own folder and target directory so the shared Rune
# checkout and its build cache stay untouched. Output: addons/anythread.node.
#   opt/anythread/build.sh [make-patch]
set -euo pipefail
root=$(pwd)                     # ~/rr-opt
at=$root/at
src=$HOME/rune-spike/rune
mkdir -p "$at" "$root/addons"
if [ ! -d "$at/rune" ]; then
  rsync -a --exclude .git "$src/" "$at/rune/"
fi
# Seed the target directory from the shared cache: registry crates are reused, Rune's own
# crates rebuild (their paths differ).
[ -d "$at/target" ] || cp -a --reflink=auto "$HOME/rune-spike/target" "$at/target"
f=crates/rune/src/window/event_loop.rs
if [ "${1:-}" = make-patch ] || [ ! -f "$root/opt/anythread/rune-any-thread.patch" ]; then
  # Write the patch from a scripted edit of a pristine copy of the one file.
  cp "$src/$f" "$at/orig.rs"
  python3 - "$at/orig.rs" "$at/new.rs" <<'EOF'
import sys
s = open(sys.argv[1]).read()
anchor = "    let event_loop = builder.build().inspect_err("
add = """    // Linux: let an embedder run the loop off the process's main thread (winit's
    // `with_any_thread`, which X11 and Wayland support); opt-in through RUNE_ANY_THREAD=1.
    #[cfg(target_os = "linux")]
    if std::env::var_os("RUNE_ANY_THREAD").is_some() {
        use winit::platform::wayland::EventLoopBuilderExtWayland;
        builder.with_any_thread(true);
    }
"""
assert s.count(anchor) == 1
open(sys.argv[2], "w").write(s.replace(anchor, add + anchor))
EOF
  (cd "$at" && diff -u --label "a/$f" --label "b/$f" orig.rs new.rs > "$root/opt/anythread/rune-any-thread.patch" || true)
fi
cp "$src/$f" "$at/rune/$f"
(cd "$at/rune" && patch -p1 --forward < "$root/opt/anythread/rune-any-thread.patch")
rsync -a --delete "$root/host/" "$at/host/"
sed -i 's#\.\./\.\./rune-spike/rune#../rune#g' "$at/host/Cargo.toml"
cd "$at/host"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4} CARGO_TARGET_DIR=$at/target
timeout 3000 cargo build --release 2>&1 | grep -v -E "^\s*Compiling" | grep -E -A12 "^error|Finished" | head -80
cp "$CARGO_TARGET_DIR/release/librune_react_host.so" "$root/addons/anythread.node"
ls -la "$root/addons/anythread.node"
