# Sourced by the other dev scripts. Keeps every download, toolchain, cache and build output inside
# the main checkout's gitignored build/macos-nsh/ folder; nothing goes to the home folder.
#
# The main checkout is the first folder above this one that has a .git directory (a git worktree
# has a .git file instead, so worktrees share the main checkout's build folder).
# Override with SPIKE_BUILD=/some/folder.

SPIKE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")/.." && pwd)"
if [ -z "${SPIKE_BUILD:-}" ]; then
  d="$SPIKE_DIR"
  while [ "$d" != "/" ] && [ ! -d "$d/.git" ]; do d="$(dirname "$d")"; done
  [ -d "$d/.git" ] || { echo "env.sh: no main checkout found above $SPIKE_DIR" >&2; return 1 2>/dev/null || exit 1; }
  SPIKE_BUILD="$d/build/macos-nsh"
fi
SPIKE_REPO="$(cd "$SPIKE_BUILD/../.." && pwd)"
export SPIKE_DIR SPIKE_BUILD SPIKE_REPO
mkdir -p "$SPIKE_BUILD"/{cargo,tmp,target,npm-cache,bun-cache,node-gyp,home,dl,bin,run}

export NSH_VERSION=0.9.0

# Rust: the toolchain the Rune job installed (build/macos-rune/rustup), used read-only by putting
# its bin folder first on the PATH, so rustup never runs and never writes there.
RUST_TOOLCHAIN_DIR="${RUST_TOOLCHAIN_DIR:-$SPIKE_REPO/build/macos-rune/rustup/toolchains/1.99.1-aarch64-apple-darwin}"
export CARGO_HOME="$SPIKE_BUILD/cargo"
export CARGO_TARGET_DIR="$SPIKE_BUILD/target"
export TMPDIR="$SPIKE_BUILD/tmp"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
export npm_config_cache="$SPIKE_BUILD/npm-cache"
export npm_config_devdir="$SPIKE_BUILD/node-gyp"
export npm_config_update_notifier=false npm_config_fund=false npm_config_audit=false
export BUN_INSTALL_CACHE_DIR="$SPIKE_BUILD/bun-cache"
export DO_NOT_TRACK=1
export CLANG_MODULE_CACHE_PATH="$SPIKE_BUILD/clang-cache"
# The NSH CLI keeps its own state under NSH_HOME (default ~/.nsh): toolchain components, the
# linker, TypeScript for `nsh check`. Kept inside build/.
export NSH_HOME="$SPIKE_BUILD/nsh-home"
export PATH="$SPIKE_BUILD/nsh/bin:$RUST_TOOLCHAIN_DIR/bin:$CARGO_HOME/bin:$PATH"
