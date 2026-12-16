# Sourced in the macOS test VM. Keeps every toolchain, cache and build output under ~/rouge-test.
# Layout:
#   ~/rouge-test/repo               clone of the public repository
#   ~/rouge-test/src-<branch>       worktrees of spike/macos-rune, spike/macos-nsh, spike/react-rune
#   ~/rouge-test/build/rune         SPIKE_BUILD for the Rune spike (rustup, cargo, target, react-src)
#   ~/rouge-test/build/nsh          SPIKE_BUILD for the Native Shell spike
#   ~/rouge-test/tools              Node, Bun
#   ~/rouge-test/bin                small shims (timeout) and our tools
#   ~/rouge-test/results            results of this job
T="$HOME/rouge-test"
export T
export RUNE_SPIKE="$T/src-macos-rune/desktop/macos-rune-spike"
export NSH_SPIKE="$T/src-macos-nsh/desktop/macos-nsh-spike"
export RUNE_BUILD="$T/build/rune" NSH_BUILD="$T/build/nsh"
export RUST_TOOLCHAIN_DIR="$RUNE_BUILD/rustup/toolchains/1.99.1-aarch64-apple-darwin"
export TMPDIR="$T/tmp"
export npm_config_update_notifier=false npm_config_fund=false npm_config_audit=false DO_NOT_TRACK=1
export CLANG_MODULE_CACHE_PATH="$T/build/clang-cache"
export PATH="$T/bin:$T/tools/node/bin:$T/tools/bun:$PATH"
mkdir -p "$T/tmp" "$T/bin" "$T/tools" "$T/results" "$T/logs"
# Source the Rune spike's env with: SPIKE_BUILD=$RUNE_BUILD . $RUNE_SPIKE/dev/env.sh
# Source the NSH spike's env with:  SPIKE_BUILD=$NSH_BUILD . $NSH_SPIKE/dev/env.sh
