#!/usr/bin/env bash
# The compiled renderer, carried from one CI run to the next as a workflow artifact (not the
# Actions cache, which the OS builds need). The artifact holds kit/target/release and cargo's
# downloaded sources; its name carries the pinned renderer commit, the toolchain and the
# architecture, so a run whose pin or toolchain differs never uses it. Cargo rebuilds whatever
# is stale in it (always our own crates, whose sources are newer in a fresh checkout).
# Run on the runner, not in the container. The macOS job (kit.yml) uses it too, on the macOS
# runner itself: its artifact's name starts kit-renderer-macos-.
#
#   kit/tests/ci/renderer.sh key            # prints the artifact's name
#   kit/tests/ci/renderer.sh find KEY       # prints the newest run id that has it (main or this branch, of this
#                                           # repository's own runs)
#   kit/tests/ci/renderer.sh unpack DIR     # DIR holds renderer.tar.zst
#   kit/tests/ci/renderer.sh pack DIR       # writes DIR/renderer.tar.zst
#
# find needs GH_TOKEN (the workflow's token, with actions: read) and GITHUB_REPOSITORY.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../.." && pwd)
cargo_home=${CARGO_HOME_HOST:-${RUNNER_TEMP:-/tmp}/cargo}
case "${1:-}" in
key)
  rev=$(grep -m1 -oE 'rougeos/rune", rev = "[0-9a-f]+' "$kit/Cargo.toml" | grep -oE '[0-9a-f]{40}')
  toolchain=$(grep -m1 -oE '^channel = "[^"]+' "$kit/rust-toolchain.toml" | cut -d'"' -f2)
  case "$(uname -m)" in aarch64) arch=arm64 ;; *) arch=$(uname -m) ;; esac
  case "$(uname -s)" in Darwin) arch=macos-$arch ;; esac
  echo "kit-renderer-$arch-${rev:0:12}-rust$toolchain"
  ;;
find)
  key=$2
  branch=${GITHUB_REF_NAME:-main}
  gh api "repos/$GITHUB_REPOSITORY/actions/artifacts?name=$key&per_page=50" \
    --jq "[.artifacts[] | select(.expired == false
            and .workflow_run.repository_id != null and .workflow_run.head_repository_id == .workflow_run.repository_id
            and (.workflow_run.head_branch == \"main\" or .workflow_run.head_branch == \"$branch\"))]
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
