# Sourced by the other dev scripts. Keeps every download, toolchain, cache and build output
# inside the main checkout's gitignored build/macos-rune/ folder; nothing goes to the home folder.
#
# The main checkout is the first folder above this one that has a .git directory (a git worktree
# has a .git file instead, so worktrees share the main checkout's build folder).
# Override with SPIKE_BUILD=/some/folder.

SPIKE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")/.." && pwd)"
if [ -z "${SPIKE_BUILD:-}" ]; then
  d="$SPIKE_DIR"
  while [ "$d" != "/" ] && [ ! -d "$d/.git" ]; do d="$(dirname "$d")"; done
  [ -d "$d/.git" ] || { echo "env.sh: no main checkout found above $SPIKE_DIR" >&2; return 1 2>/dev/null || exit 1; }
  SPIKE_BUILD="$d/build/macos-rune"
fi
SPIKE_REPO="$(cd "$SPIKE_BUILD/../.." && pwd)"
export SPIKE_DIR SPIKE_BUILD SPIKE_REPO
# The React layer's proof (branch spike/react-rune), checked out under build/ by react/setup.sh.
export REACT_REV="${REACT_REV:-f3b0694544a59cdb0c3980d0b80631231539d05a}"
export REACT_DIR="$SPIKE_BUILD/react-src/desktop/react-rune-spike"
mkdir -p "$SPIKE_BUILD"/{rustup,cargo,tmp,target,npm-cache,bun-cache}

# Rune revision used by the Linux proof (desktop/kit-spike-rune on spike/kit-rune).
export RUNE_REV=2276b3dec29c5a7b4e03c38ee813e25e446d3348

export RUSTUP_HOME="$SPIKE_BUILD/rustup"
export CARGO_HOME="$SPIKE_BUILD/cargo"
export CARGO_TARGET_DIR="$SPIKE_BUILD/target"
export TMPDIR="$SPIKE_BUILD/tmp"
export npm_config_cache="$SPIKE_BUILD/npm-cache"
export BUN_INSTALL_CACHE_DIR="$SPIKE_BUILD/bun-cache"
# node-gyp (run by fsevents' optional install script) downloads Node's headers into
# ~/Library/Caches/node-gyp unless told otherwise.
export npm_config_devdir="$SPIKE_BUILD/node-gyp"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
# Homebrew's rustup, already installed; its proxies honour RUSTUP_HOME and CARGO_HOME.
export PATH="$CARGO_HOME/bin:/opt/homebrew/opt/rustup/bin:$PATH"
# No telemetry or update checks are known in Rune's runtime; these keep its optional exporters off.
unset OTEL_EXPORTER_OTLP_ENDPOINT RUNE_PERF

# Rune's sources, unpacked from GitHub's tarball of $RUNE_REV, linked where the workspace expects them.
ensure_rune() {
  if [ ! -d "$SPIKE_BUILD/rune/crates/rune" ]; then
    mkdir -p "$SPIKE_BUILD/dl" "$SPIKE_BUILD/unpack"
    curl -sSL -o "$SPIKE_BUILD/dl/rune.tar.gz" "https://codeload.github.com/anomalyco/rune/tar.gz/$RUNE_REV"
    tar -xzf "$SPIKE_BUILD/dl/rune.tar.gz" -C "$SPIKE_BUILD/unpack"
    mv "$SPIKE_BUILD/unpack/"rune-* "$SPIKE_BUILD/rune"
    rmdir "$SPIKE_BUILD/unpack"
  fi
  ln -sfn "$SPIKE_BUILD/rune" "$SPIKE_DIR/rune"
}
