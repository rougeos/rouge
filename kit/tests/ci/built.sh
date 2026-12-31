#!/usr/bin/env bash
# Which run of kit.yml built what a commit's sources would build: the native module, the system
# helper, the checks' tools and, with them, our compositor. Used by kit-job.yml, for an agent's job,
# and by kit.yml's short path for a change to our apps (T2287), neither of which builds.
#
#   list | kit/tests/ci/built.sh ARCH      # ARCH as a runner names it: ARM64 or X64
#
# `list` is lines of "RUN COMMIT", the newest first. Prints "run=ID compositor=yes|", the first whose
# sources and build commands are those of HEAD and which still has the files. Needs `gh`, signed in,
# and GITHUB_REPOSITORY.
set -euo pipefail
arch=$1
# The key: every file the built ones depend on, compared as git names them. The sources, the files
# that a crate reads from outside its own folder (plan_test.py holds them to this list), the
# toolchain, the container, and the workflow that builds.
sources=(kit/crates desktop/system kit/Cargo.toml kit/Cargo.lock kit/.cargo .cargo
  kit/design/theme.css kit/fonts/files kit/packages/style/utilities.css kit/packages/cli/node/declaration.mjs
  kit/packages/system/test/accounts-next-examples.jsonl
  kit/packages/system/test/key-answers.jsonl
  kit/packages/react/src/reconciler.ts
  kit/tests/tools/vinput kit/tests/tools/web-probe kit/tests/tools/refusing-driver.c
  desktop/compositor/protocols os/accounts os/services/network os/who os/bus
  kit/rust-toolchain.toml kit/tests/ci/box-base kit/tests/ci/setup-fedora.sh kit/tests/ci/box.sh
  kit/tests/ci/renderer.sh .github/workflows/kit.yml kit/docs/proposals/declared-menus.md)
key() { { git ls-tree -r "$1" -- "${@:2}" || echo "unreadable $1"; } | grep -v '\.md$' | sha256sum; }
how() { git show "$1:kit/tests/ci/suite.sh" | sed -n '/^build)/,/;;/p'; } # the commands that build them
list=$(cat)
shas=$(cut -d' ' -f2 <<<"$list" | sort -u)
# Their trees only, no file: enough to compare.
fetch() { git fetch -q --depth 1 --filter=blob:none origin "$@"; }
# shellcheck disable=SC2086 # commit ids, one word each
[ -z "$shas" ] || fetch $shas || for sha in $shas; do fetch "$sha" || true; done
want=$(key HEAD "${sources[@]}")
run= compositor=
while read -r id sha; do
  [ -n "$id" ] && [ "$(key "$sha" "${sources[@]}")" = "$want" ] && [ "$(how "$sha")" = "$(how HEAD)" ] || continue
  names=$(gh api "repos/$GITHUB_REPOSITORY/actions/runs/$id/artifacts?per_page=100" --jq '.artifacts[] | select(.expired == false) | .name') || continue
  grep -qx "kit-bin-$arch" <<<"$names" || continue
  run=$id
  if grep -qx "kit-compositor-$arch" <<<"$names" && [ "$(key "$sha" desktop/compositor desktop/portal desktop/touchpad os/bus)" = "$(key HEAD desktop/compositor desktop/portal desktop/touchpad os/bus)" ]; then compositor=yes; fi
  break
done <<<"$list"
echo "run=$run compositor=$compositor"
