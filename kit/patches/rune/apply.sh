#!/usr/bin/env bash
# Builds against a patched renderer without committing its source (patches/rune/README.md).
#
#   patches/rune/apply.sh          make kit/.rune/rune: the pinned commit with our patches applied,
#                                  and kit/.cargo/config.toml, which points the dependency at it
#   patches/rune/apply.sh off      remove the redirection (the checkout stays for next time)
#   patches/rune/apply.sh status   say which one a build would use
#
# Both kit/.rune and kit/.cargo are gitignored. While the redirection is on, Cargo.lock records
# the renderer's crates as local paths; `apply.sh off` puts the committed lock file back.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
# The renderer's source and pinned commit, read from the dependency in Cargo.toml.
url=$(sed -n 's/^rune = { git = "\([^"]*\)", rev = "[0-9a-f]*".*/\1/p' "$root/Cargo.toml")
rev=$(sed -n 's/^rune = { git = "[^"]*", rev = "\([0-9a-f]*\)".*/\1/p' "$root/Cargo.toml")
[ -n "$url" ] && [ -n "$rev" ] || { echo "no pinned renderer found in Cargo.toml" >&2; exit 1; }
if [ "${1:-on}" = on ] && ! ls "$here"/[0-9]*.patch >/dev/null 2>&1; then
  echo "no patch files here: the source in Cargo.toml already carries our patches" >&2; exit 0
fi
dst=$root/.rune/rune
cfg=$root/.cargo/config.toml
lock_backup=$root/.rune/Cargo.lock.committed

case "${1:-on}" in
on)
  if [ ! -d "$dst/.git" ]; then
    mkdir -p "$dst"
    git -C "$dst" init -q
    git -C "$dst" remote add origin "$url"
  fi
  if ! git -C "$dst" cat-file -e "$rev^{commit}" 2>/dev/null; then
    git -C "$dst" fetch -q --depth 1 origin "$rev"
  fi
  git -C "$dst" checkout -q --force "$rev"
  git -C "$dst" clean -q -fdx
  for p in "$here"/[0-9]*.patch; do
    git -C "$dst" apply --whitespace=nowarn "$p"
    echo "applied $(basename "$p")"
  done
  [ -f "$lock_backup" ] || cp "$root/Cargo.lock" "$lock_backup"
  mkdir -p "$root/.cargo"
  cat >"$cfg" <<EOF
# Written by patches/rune/apply.sh; not committed. Points the renderer at the patched checkout.
[patch."$url"]
rune = { path = "$dst/crates/rune" }
EOF
  echo "builds now use $dst at $rev with $(ls "$here"/[0-9]*.patch | wc -l) patch(es)"
  ;;
off)
  rm -f "$cfg"
  rmdir "$root/.cargo" 2>/dev/null || true
  if [ -f "$lock_backup" ]; then mv "$lock_backup" "$root/Cargo.lock"; fi
  echo "builds now use the pinned commit from git, unpatched"
  ;;
status)
  if [ -f "$cfg" ]; then echo "patched: $dst"; else echo "unpatched: $url at $rev"; fi
  ;;
*) echo "usage: $0 [on|off|status]" >&2; exit 2 ;;
esac
