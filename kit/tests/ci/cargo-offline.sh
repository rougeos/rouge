#!/usr/bin/env bash
# What the unit job's cargo needs, handed over by the build job, so that the unit job asks the
# network for nothing (T202). A test job's cargo home starts empty: the build job's (carried from
# run to run with the renderer, tests/ci/renderer.sh) never reaches it. To load the workspace,
# cargo there first fetched the renderer's git repository (about 17 s), then the crates.io index
# and the crates the unit job's crates build with.
#
# The file holds, from the build job's cargo home: the git database of every git dependency, the
# registry's index, and the downloaded crates that the unit job's crates (and their tests) build
# with. The unit job unpacks it into its own cargo home and runs cargo with CARGO_NET_OFFLINE.
# Run inside the CI container (tests/ci/suite.sh), where CARGO_HOME is set.
#
#   tests/ci/cargo-offline.sh pack FILE     # in the build job, after the build
#   tests/ci/cargo-offline.sh unpack FILE   # in the unit job, before cargo runs
set -euo pipefail
kit=$(cd "$(dirname "$0")/../.." && pwd)
home=${CARGO_HOME:?CARGO_HOME is not set}
# The crates the unit job tests (tests/ci/suite.sh, unit).
crates=(-p kit-core -p kit-style-resolve -p kit-macros)
case "${1:-}" in
pack)
  t=$(date +%s)
  file=$(realpath -m "$2")
  cd "$kit"
  # Registry packages print as `name vX.Y.Z` (and `(*)` when seen before); path and git ones
  # carry their source in parentheses.
  mapfile -t crates_used < <(cargo tree --offline --locked "${crates[@]}" -e normal,build,dev --prefix none --format '{p}' \
    | awk '$3 == "" || $3 == "(*)" { print $1 "-" substr($2, 2) }' | sort -u)
  cd "$home"
  files=()
  for c in "${crates_used[@]}"; do
    f=$(compgen -G "registry/cache/*/$c.crate" | head -1) || true
    [ -n "$f" ] || { echo "cargo-offline: $c is not in the build's cargo home" >&2; exit 1; }
    files+=("$f")
  done
  tar -c registry/index git/db "${files[@]}" | zstd -q -T0 -3 -o "$file"
  echo "cargo-offline: ${#files[@]} crates, the index and the git databases ($(du -sh registry/index git/db | awk '{print $2 " " $1}' | paste -sd, -)): $(du -h "$file" | cut -f1) in $(( $(date +%s) - t )) s"
  ;;
unpack)
  t=$(date +%s)
  mkdir -p "$home"
  zstd -dc "$2" | tar -x -C "$home" -f -
  echo "cargo-offline: unpacked into $home in $(( $(date +%s) - t )) s"
  ;;
*) echo "usage: $0 pack FILE | unpack FILE" >&2; exit 2 ;;
esac
