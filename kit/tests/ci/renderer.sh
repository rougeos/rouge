#!/usr/bin/env bash
# The compiled renderer, carried from one CI run to the next as a workflow artifact (not the
# Actions cache, which the OS builds need). The artifact holds kit/target/release and cargo's
# downloaded sources; its name carries the pinned renderer commit, the toolchain, the architecture
# and a sum of all that says how it is built (`inputs` below), so a run that differs in any of them
# never uses it. Cargo rebuilds whatever is stale in it (always our own crates, whose sources are
# newer in a fresh checkout).
# Run on the runner, not in the container. The macOS job (kit.yml) uses it too, on the macOS
# runner itself: its artifact's name starts kit-renderer-macos-.
#
#   kit/tests/ci/renderer.sh key            # prints the artifact's name
#   kit/tests/ci/renderer.sh find KEY       # prints the newest run id that has it, of this repository's own
#                                           # runs: on a branch from any branch, on main from main or kit/joint-*
#   kit/tests/ci/renderer.sh unpack DIR     # DIR holds renderer.tar.zst
#   kit/tests/ci/renderer.sh pack DIR       # writes DIR/renderer.tar.zst
#
# find needs GH_TOKEN (the workflow's token, with actions: read) and GITHUB_REPOSITORY.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../.." && pwd)
cargo_home=${CARGO_HOME_HOST:-${RUNNER_TEMP:-/tmp}/cargo}
# What the compiled renderer is made from and how, but for comments and empty lines: the pin and the
# profiles (Cargo.toml), the lock, the toolchain, the script that builds it, this one, and for Linux
# the container's image and compilers and the build job's commands. Not the container's other packages
# or the system helper's build, which change for the checks: with them eight of a day's 40 builds were
# cold, and five without (T1394). The features that our own crates ask of the renderer are not here:
# cargo keeps those apart itself. A file or a passage that is missing ends the script.
passage() { sed -n "/$2/,/$3/p" "$1" | grep . || { echo "renderer: $1 has no line $2" >&2; return 1; }; }
inputs() {
  cd "$kit" && cat Cargo.toml Cargo.lock rust-toolchain.toml crates/node-host/build-addon.sh tests/ci/renderer.sh || return 1
  for f in .cargo/config.toml ../.cargo/config.toml; do [ ! -f "$f" ] || cat "$f" || return 1; done
  [ "$(uname -s)" != Darwin ] || return 0
  cat tests/ci/box-base && passage tests/ci/setup-fedora.sh '^\[ -n "$rust" \] && pkgs+=(' ')$' \
    && passage tests/ci/suite.sh '^  stage build "' '^  wait '
}
case "${1:-}" in
key)
  rev=$(grep -m1 -oE 'rougeos/rune", rev = "[0-9a-f]+' "$kit/Cargo.toml" | grep -oE '[0-9a-f]{40}')
  toolchain=$(grep -m1 -oE '^channel = "[^"]+' "$kit/rust-toolchain.toml" | cut -d'"' -f2)
  case "$(uname -m)" in aarch64) arch=arm64 ;; *) arch=$(uname -m) ;; esac
  case "$(uname -s)" in Darwin) arch=macos-$arch ;; esac
  how=$(inputs | grep -vE '^[[:space:]]*(#|$)' | git hash-object --stdin)
  echo "kit-renderer-$arch-${rev:0:12}-rust$toolchain-${how:0:12}"
  ;;
find)
  key=$2
  # A run of main takes no other branch's but the joint tree's, which is what lands on main.
  from=true; [ "${GITHUB_REF_NAME:-main}" != main ] || from='(.workflow_run.head_branch | . == "main" or startswith("kit/joint-"))'
  gh api "repos/$GITHUB_REPOSITORY/actions/artifacts?name=$key&per_page=50" \
    --jq "[.artifacts[] | select(.expired == false
            and .workflow_run.repository_id != null and .workflow_run.head_repository_id == .workflow_run.repository_id
            and $from)]
          | sort_by(.created_at) | last | .workflow_run.id // empty"
  ;;
unpack)
  t=$(date +%s)
  x=$2/x; mkdir -p "$x" "$kit/target" "$cargo_home"
  zstd -dc "$2/renderer.tar.zst" | tar -x -C "$x" -f -
  rm -f "$2/renderer.tar.zst"
  rm -rf "$kit/target/release"; mv "$x/release" "$kit/target/release"
  for d in registry git; do rm -rf "${cargo_home:?}/$d"; mv "$x/cargo/$d" "$cargo_home/$d"; done
  rm -rf "$x"
  echo "renderer: unpacked in $(( $(date +%s) - t )) s; target $(du -sh "$kit/target" | cut -f1), cargo home $(du -sh "$cargo_home" | cut -f1)"
  ;;
pack)
  t=$(date +%s)
  mkdir -p "$2"
  # Our own final outputs are left out, the backend's test program with them (deps/kit_backend_rune-
  # and a hash; its library's name starts with lib): they are rebuilt in every run anyway. GNU tar on Linux,
  # bsdtar (whose -s renames) on macOS.
  if tar --version 2>/dev/null | grep -q GNU; then
    rename=(--transform 's,^registry,cargo/registry,' --transform 's,^git,cargo/git,')
  else
    rename=(-s ',^registry,cargo/registry,' -s ',^git,cargo/git,')
  fi
  tar -c "${rename[@]}" \
      --exclude 'release/examples' --exclude 'release/vinput' --exclude 'release/libkit_node_host.so' \
      --exclude 'release/libkit_node_host.dylib' --exclude 'release/deps/kit_backend_rune-????????????????' \
      -C "$kit/target" release -C "$cargo_home" registry git \
    | zstd -q -T0 -3 -o "$2/renderer.tar.zst"
  echo "renderer: packed $(du -h "$2/renderer.tar.zst" | cut -f1) in $(( $(date +%s) - t )) s"
  ;;
*) echo "usage: $0 key | find KEY | unpack DIR | pack DIR" >&2; exit 2 ;;
esac
