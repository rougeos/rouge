# Shared by the canvas's macOS scripts (open-mac, stop-mac, build-mac, snapshot-mac). Sourced.
#
# Keeps every toolchain, cache, build output and temporary file inside the main checkout's
# gitignored build/ folder: nothing is installed on the Mac and nothing is written to the home
# folder or the Library. The main checkout is the one git worktrees share (`git rev-parse
# --git-common-dir`), so every worktree uses the same toolchain and build output.
#   build/macos-rune/{rustup,cargo}   the Rust toolchain and Cargo's home (shared with the macOS proof)
#   build/kit-mac/target-main         the framework's target directory on macOS for the main checkout
#   build/kit-mac/target              the same for every other worktree (shared between them; its
#                                     addon-<worktree>/ holds each worktree's module)
#   build/kit-mac/target-<worktree>   a worktree's own, cloned from target-main by build-mac on its
#                                     first build (T295); removed by the main checkout's next build
#                                     once the worktree is gone
#   build/kit-mac/{tmp,npm-cache,node-gyp,state,home}     temporary files, npm, the canvas's state, the renderer's cache (HOME)
# Override the root with KIT_MAC_BUILD=/some/folder.

CANVAS_DEV=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
KIT=$(cd "$CANVAS_DEV/../../.." && pwd)

if [[ $(uname -s) != Darwin ]]; then
  echo "this script is for macOS; on Linux use kit/apps/canvas/dev/open (the VM) or kit-canvas directly" >&2
  exit 2
fi

if [[ -z ${KIT_MAC_BUILD:-} ]]; then
  common=$(git -C "$KIT" rev-parse --path-format=absolute --git-common-dir 2>/dev/null) || {
    echo "mac-env.sh: not inside a git checkout; set KIT_MAC_BUILD" >&2
    exit 1
  }
  REPO_MAIN=$(dirname "$common")
  KIT_MAC_BUILD=$REPO_MAIN/build/kit-mac
  # A git worktree other than the main checkout shares the toolchain and cargo's target folder
  # (so dependencies are built once) but gets a native module, a run folder, a state folder and
  # a log of its own, named after it: building or running from a worktree never replaces the
  # module, or stops the canvas, that the main checkout has open.
  top=$(git -C "$KIT" rev-parse --path-format=absolute --show-toplevel)
  [[ $top == "$REPO_MAIN" ]] || MAC_KEY=-$(basename "$top")
  # The main checkout has a target folder to itself (target-main): the worktrees share one
  # (target), and a build from a worktree replaced the workspace's own compiled crates under
  # the main checkout's canvas, which then failed to build or started on a module linked from
  # two checkouts (seen twice on 2026-12-21; build-mac's check of who built last does not see
  # a worktree whose scripts predate it). It costs one more copy of the built dependencies.
  [[ $top == "$REPO_MAIN" ]] && MAC_TARGET=target-main
  MAC_TOOLS=${MAC_TOOLS:-$REPO_MAIN/build/macos-rune}
else
  MAC_TOOLS=${MAC_TOOLS:-$KIT_MAC_BUILD}
fi
# Exported, so the scripts these call (build-mac from open-mac) resolve the same folders.
MAC_KEY=${MAC_KEY:-}
export KIT_MAC_BUILD MAC_TOOLS MAC_KEY
# Exported with the rest: build-mac, started by open-mac, must build into the same folder.
MAC_TARGET=${MAC_TARGET:-target}
export MAC_TARGET
mkdir -p "$KIT_MAC_BUILD"/{$MAC_TARGET,tmp,npm-cache,node-gyp,home} "$KIT_MAC_BUILD/state$MAC_KEY" "$KIT_MAC_BUILD/run$MAC_KEY" "$MAC_TOOLS"/{rustup,cargo}

export RUSTUP_HOME=$MAC_TOOLS/rustup
export CARGO_HOME=$MAC_TOOLS/cargo
export CARGO_TARGET_DIR=$KIT_MAC_BUILD/$MAC_TARGET
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}
export TMPDIR=$KIT_MAC_BUILD/tmp/
export npm_config_cache=$KIT_MAC_BUILD/npm-cache
# node-gyp (run by fsevents' optional install script) downloads Node's headers into
# ~/Library/Caches/node-gyp unless told otherwise.
export npm_config_devdir=$KIT_MAC_BUILD/node-gyp
export npm_config_update_notifier=false
# The canvas's selection and stage settings (default ~/.local/state/kit-canvas/).
export XDG_STATE_HOME=$KIT_MAC_BUILD/state$MAC_KEY
# rustup's proxies (cargo, rustc) honour RUSTUP_HOME and CARGO_HOME and read kit/rust-toolchain.toml.
for d in /opt/homebrew/opt/rustup/bin /usr/local/opt/rustup/bin; do [[ -d $d ]] && PATH=$d:$PATH; done
export PATH=$CARGO_HOME/bin:$PATH
# The main checkout's module is in addon-main/ (not addon/, which scripts from before this
# arrangement write to from any worktree).
# A module with web views (KIT_ADDON_FEATURES, dev/focus-mac) has a folder of its own beside that
# one: here, as each script that sources this file works the path out again.
addon_folder=addon${MAC_KEY:--main}
[[ ",${KIT_ADDON_FEATURES:-}," != *,web,* ]] || addon_folder+=-web
export KIT_ADDON=$CARGO_TARGET_DIR/$addon_folder/kit_node_host.node

# Where open-mac keeps its pid and its inspect socket.
MAC_RUN=$KIT_MAC_BUILD/run$MAC_KEY
# Whether each path is short enough for a socket: macOS takes 103 bytes, and the renderer opens a
# socket of its own beside the inspect socket, named with ".renderer" after it, which leaves 94.
sockets_fit() {
  local path
  for path in "$@"; do (( $(printf %s "$path" | wc -c) <= 94 )) || return 1; done
}
MAC_LOG=$KIT_MAC_BUILD/canvas$MAC_KEY.log
# The canvas's control API keeps its session records and sockets here, not in /tmp.
export KIT_CANVAS_RUN=$MAC_RUN

mlog() { printf '[canvas-mac] %s\n' "$*" >&2; }
mdie() { mlog "$*"; exit 1; }
