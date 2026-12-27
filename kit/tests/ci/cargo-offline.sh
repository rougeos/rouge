#!/usr/bin/env bash
# What the unit-rust job's cargo needs, handed over by the build job, so that the unit-rust job asks the
# network for nothing (T202). A test job's cargo home starts empty: the build job's (carried from
# run to run with the renderer, tests/ci/renderer.sh) never reaches it. To load the workspace,
# cargo there first fetched the renderer's git repository (about 17 s), then the crates.io index
# and the crates the unit-rust job's crates build with.
#
# The file holds, from the build job's cargo home: the git database of every git dependency cut to
# its locked commits, the registry's index, and the downloaded crates that the unit-rust job's crates
# (and their tests) build with. The unit-rust job unpacks it into its own cargo home and runs cargo
# with CARGO_NET_OFFLINE.
# Run inside the CI container (tests/ci/suite.sh), where CARGO_HOME is set.
#
#   tests/ci/cargo-offline.sh pack FILE     # in the build job, after the build
#   tests/ci/cargo-offline.sh unpack FILE   # in the unit-rust job, before cargo runs
set -euo pipefail
kit=$(cd "$(dirname "$0")/../.." && pwd)
home=${CARGO_HOME:?CARGO_HOME is not set}
# The crates the unit-rust job tests (tests/ci/suite.sh, unit-rust).
crates=(-p kit-core -p kit-style-resolve -p kit-macros -p kit-autocorrect -p kit-intl -p kit-web)
pack() {
  t=$(date +%s)
  file=$(realpath -m "$1")
  rm -f "$file"
  cd "$kit"
  # Every crate of the lock file for this machine: the build needs no more than it already has,
  # but the unit-rust job's tests need a few the build never downloads (trybuild's). Offline when the
  # carried cargo home holds them; else fetched (about 1 s). If that fails, no file is made and
  # the unit-rust job fetches what it needs itself, as before: the build is not failed for it.
  host=$(rustc -vV | sed -n 's/^host: //p')
  if ! cargo fetch --locked --offline --target "$host" >/dev/null 2>&1 && ! cargo fetch --locked --target "$host"; then
    echo "cargo-offline: the crates could not be fetched; no file made (the unit-rust job fetches them itself)"
    exit 0
  fi
  # The registry crates reachable in Cargo.lock from the unit-rust job's crates. Not `cargo tree`: it
  # resolves features and leaves out optional crates that cargo still downloads (toml's indexmap,
  # for trybuild). Crates of other platforms are in the lock but not in the cache: left out below.
  mapfile -t crates_used < <(python3 -I - Cargo.lock "${crates[@]}" <<'PY'
import sys, tomllib
lock = tomllib.load(open(sys.argv[1], "rb"))["package"]
roots = [a for a in sys.argv[2:] if a != "-p"]
by_name = {}
for p in lock:
    by_name.setdefault(p["name"], []).append(p)
def find(dep):
    name, *rest = dep.split(" ")
    cands = by_name.get(name, [])
    if rest:
        cands = [p for p in cands if p["version"] == rest[0]] or cands
    return cands
seen, todo = set(), [p for r in roots for p in by_name[r]]
while todo:
    p = todo.pop()
    key = (p["name"], p["version"], p.get("source", ""))
    if key in seen:
        continue
    seen.add(key)
    for d in p.get("dependencies", []):
        todo += find(d)
for name, version, source in sorted(seen):
    if source.startswith("registry+"):
        print(f"{name}-{version}")
PY
)
  [ "${#crates_used[@]}" -gt 0 ] || { echo "cargo-offline: no crate found in Cargo.lock" >&2; exit 1; }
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
    [ -n "$f" ] && files+=("$f")   # absent: a crate of another platform, never downloaded here
  done
  tar -c registry/index "${files[@]}" -C "$tmp" git | zstd -q -T0 -3 -o "$file"
  echo "cargo-offline: ${#files[@]} crates, the index ($(du -sh registry/index | cut -f1)) and the git databases cut to the locked commits ($(du -sh "$tmp/git" | cut -f1)): $(du -h "$file" | cut -f1) in $(( $(date +%s) - t )) s"
}
case "${1:-}" in
pack)
  # Whatever goes wrong here leaves no file and does not fail the build: the unit-rust job then
  # fetches what it needs itself, as before.
  # (A process of its own, so that any failing command stops it: `set -e` does not apply in a
  # subshell that is an `if`'s condition.)
  if ! bash "$0" make "$2"; then
    rm -f "$2"
    echo "cargo-offline: the file could not be made; none handed over (the unit-rust job fetches what it needs itself)"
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
