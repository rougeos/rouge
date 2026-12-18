#!/usr/bin/env bash
# What the unit job's cargo needs, handed over by the build job, so that the unit job asks the
# network for nothing (T202). A test job's cargo home starts empty: the build job's (carried from
# run to run with the renderer, tests/ci/renderer.sh) never reaches it. To load the workspace,
# cargo there first fetched the renderer's git repository (about 17 s), then the crates.io index
# and the crates the unit job's crates build with.
#
# The file holds, from the build job's cargo home: the git database of every git dependency cut to
# its locked commits, the registry's index, and the downloaded crates that the unit job's crates
# (and their tests) build with. The unit job unpacks it into its own cargo home and runs cargo
# with CARGO_NET_OFFLINE.
# Run inside the CI container (tests/ci/suite.sh), where CARGO_HOME is set.
#
#   tests/ci/cargo-offline.sh pack FILE     # in the build job, after the build
#   tests/ci/cargo-offline.sh unpack FILE   # in the unit job, before cargo runs
set -euo pipefail
kit=$(cd "$(dirname "$0")/../.." && pwd)
home=${CARGO_HOME:?CARGO_HOME is not set}
# The crates the unit job tests (tests/ci/suite.sh, unit).
crates=(-p kit-core -p kit-style-resolve -p kit-macros)
pack() {
  t=$(date +%s)
  file=$(realpath -m "$1")
  rm -f "$file"
  cd "$kit"
  # Every crate of the lock file for this machine: the build needs no more than it already has,
  # but the unit job's tests need a few the build never downloads (trybuild's). Offline when the
  # carried cargo home holds them; else fetched (about 1 s). If that fails, no file is made and
  # the unit job fetches what it needs itself, as before: the build is not failed for it.
  host=$(rustc -vV | sed -n 's/^host: //p')
  if ! cargo fetch --locked --offline --target "$host" >/dev/null 2>&1 && ! cargo fetch --locked --target "$host"; then
    echo "cargo-offline: the crates could not be fetched; no file made (the unit job fetches them itself)"
    exit 0
  fi
  # Registry packages print as `name vX.Y.Z` (with `(*)` when seen before, `(proc-macro)` for a
  # macro crate); path and git ones also carry their source in parentheses, and are left out.
  mapfile -t crates_used < <(cargo tree --offline --locked "${crates[@]}" -e normal,build,dev --prefix none --format '{p}' \
    | awk '/\((\/|https?:|git\+|registry\+)/ { next } NF >= 2 && $2 ~ /^v/ { print $1 "-" substr($2, 2) }' | sort -u)
  [ "${#crates_used[@]}" -gt 0 ] || { echo "cargo-offline: cargo tree listed no crate" >&2; exit 1; }
  # Each git dependency's database, cut to the locked commits: the whole renderer history is 232
  # MB, one commit about 107. Cargo offline needs a database that holds the locked commit.
  revs=$(grep -oE '^source = "git\+[^"]+#[0-9a-f]{40}"' Cargo.lock | grep -oE '[0-9a-f]{40}' | sort -u)
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  for db in "$home"/git/db/*/; do
    db=${db%/} n=$(basename "${db%/}")
    for r in $revs; do
      git -C "$db" cat-file -e "$r^{commit}" 2>/dev/null || continue
      [ -d "$tmp/git/db/$n" ] || git init -q --bare "$tmp/git/db/$n"
      git -C "$tmp/git/db/$n" fetch -q --depth 1 --upload-pack 'git -c uploadpack.allowAnySHA1InWant=true upload-pack' "file://$db" "$r"
    done
  done
  cd "$home"
  files=()
  for c in "${crates_used[@]}"; do
    f=$(compgen -G "registry/cache/*/$c.crate" | head -1) || true
    [ -n "$f" ] || { echo "cargo-offline: $c is not in the build's cargo home" >&2; exit 1; }
    files+=("$f")
  done
  tar -c registry/index "${files[@]}" -C "$tmp" git | zstd -q -T0 -3 -o "$file"
  echo "cargo-offline: ${#files[@]} crates, the index ($(du -sh registry/index | cut -f1)) and the git databases cut to the locked commits ($(du -sh "$tmp/git" | cut -f1)): $(du -h "$file" | cut -f1) in $(( $(date +%s) - t )) s"
}
case "${1:-}" in
pack)
  # Whatever goes wrong here leaves no file and does not fail the build: the unit job then
  # fetches what it needs itself, as before.
  # (A process of its own, so that any failing command stops it: `set -e` does not apply in a
  # subshell that is an `if`'s condition.)
  if ! bash "$0" make "$2"; then
    rm -f "$2"
    echo "cargo-offline: the file could not be made; none handed over (the unit job fetches what it needs itself)"
  fi
  ;;
make)
  pack "$2"
  ;;
unpack)
  t=$(date +%s)
  mkdir -p "$home"
  zstd -dc "$2" | tar -x -C "$home" -f -
  echo "cargo-offline: unpacked into $home in $(( $(date +%s) - t )) s"
  ;;
*) echo "usage: $0 pack FILE | unpack FILE" >&2; exit 2 ;;
esac
