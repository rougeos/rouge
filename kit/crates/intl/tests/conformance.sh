#!/usr/bin/env bash
# Unicode's own cases for MessageFormat 2, run against this crate by hand: no run of the checks
# fetches them, and they are not in this repository (they are Unicode's, under Unicode-3.0).
#
#   crates/intl/tests/conformance.sh     # prints how each case went; read it
#
# They are fetched into build/mf2-conformance at the commit below, the release LDML48.2. The
# commit is the checksum too: git checks everything it fetches against it.
set -euo pipefail
commit=7f142fb4f1f5ea6ab1eb34ce2b87e918ca9fd331
top=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
folder=$top/build/mf2-conformance
mkdir -p "$folder"
cd "$folder"
[ -d .git ] || git init -q
git cat-file -e "$commit^{commit}" 2>/dev/null || git fetch -q --depth 1 https://github.com/unicode-org/message-format-wg "$commit"
git checkout -q "$commit" -- test
cd "$top/kit"
KIT_MF2_TESTS=$folder/test/tests cargo test --locked -p kit-intl -- --ignored --nocapture unicode_s_own_cases
