#!/usr/bin/env bash
# The rust-analyzer runs behind README.md, one after the other (run inside the
# OrbStack machine, from desktop/editor-support-check/).
#
#   lsp/run-all.sh DIOXUS_WS GTK_WS
#
# DIOXUS_WS: scratch copy of the Dioxus spike workspace with the style spike's
#            crates added (README.md, "Reproducing").
# GTK_WS:    scratch copy of the gtk-rs spike workspace with lsp/builder_baseline.rs
#            added to its demo crate as src/builder.rs.
set -euo pipefail
dx=$1; gtk=$2
export CARGO_BUILD_JOBS=2 RUSTUP_TOOLCHAIN=1.100.1
logs=$HOME/edcheck/logs; mkdir -p "$logs"

# 1. Everything, rust-analyzer defaults (diagnostics on save from cargo check).
[ -f results/lsp/diagnostics.json ] || \
  CARGO_TARGET_DIR=$HOME/target/kit-spike-dioxus RA_LOG_PATH=$logs/ra-main.log \
  timeout 4800 python3 -I lsp/check.py "$dx" results/lsp

# 2. Completion again (editor-style filtering) and native diagnostics only, defaults.
CARGO_TARGET_DIR=$HOME/target/kit-spike-dioxus RA_LOG_PATH=$logs/ra-native.log NATIVE_ONLY=1 NATIVE_WAIT=10 \
  timeout 2400 python3 -I lsp/check.py "$dx" results/lsp-native --phases completion,diagnostics

# 3. Native diagnostics with rust-analyzer's experimental diagnostics turned on.
CARGO_TARGET_DIR=$HOME/target/kit-spike-dioxus RA_LOG_PATH=$logs/ra-exp.log NATIVE_ONLY=1 NATIVE_WAIT=10 RA_EXPERIMENTAL=1 \
  timeout 2400 python3 -I lsp/check.py "$dx" results/lsp-native-experimental --phases diagnostics

# 4. Builder-style baseline (gtk4-rs, no macro): everything, then native with experimental.
CARGO_TARGET_DIR=$HOME/target/kit-spike-gtk RA_LOG_PATH=$logs/ra-builder.log SUITE=builder \
  timeout 2400 python3 -I lsp/check.py "$gtk" results/lsp-builder
CARGO_TARGET_DIR=$HOME/target/kit-spike-gtk RA_LOG_PATH=$logs/ra-builder-native.log SUITE=builder NATIVE_ONLY=1 NATIVE_WAIT=10 RA_EXPERIMENTAL=1 \
  timeout 2400 python3 -I lsp/check.py "$gtk" results/lsp-builder-native-experimental --phases diagnostics
echo ALL-DONE
