#!/usr/bin/env bash
# The dictionaries the floors (floors.rs) check with: LibreOffice's en_US and de_DE_frami, as the
# bench measured them (tests/bench/autocorrect), pinned by commit and SHA-256. They are fetched for
# the test only and never committed: de_DE_frami is under the GPL. A fetch that fails, or a file
# that differs, fails the step (a skipped floor proves nothing).
#
#   bash crates/autocorrect/tests/fetch-dictionaries.sh DIR
#   KIT_AUTOCORRECT_DICTIONARIES=DIR cargo test -p kit-autocorrect --test floors -- --ignored
set -euo pipefail
dir=${1:?usage: fetch-dictionaries.sh DIR}
commit=79195b017e6d70151337856c59e7d13d311d6630
mkdir -p "$dir"
while read -r sum path; do
  out="$dir/${path##*/}"
  if ! { [ -f "$out" ] && echo "$sum  $out" | sha256sum -c --quiet - 2>/dev/null; }; then
    # Two minutes a try, and four more, 15 s apart: the server at times answers "unavailable" for a moment.
    curl -fsSL --max-time 120 --retry 4 --retry-delay 15 --retry-all-errors -o "$out" \
      "https://raw.githubusercontent.com/LibreOffice/dictionaries/$commit/$path"
    echo "$sum  $out" | sha256sum -c --quiet - || { echo "FAIL $path: not the pinned file"; exit 1; }
  fi
  echo "PASS $path"
done <<'EOF'
e746c882dd6f303c2c46e7452804b9201115a6942cfeb15f18f8edf774d2e24e en/en_US.aff
f0b1a234bd178bdd01875b2a392a9647f888b8fe879f79c52aae62c2759b3647 en/en_US.dic
646bf3333ac69c23e9d794533ee5241d6f755c359e8fe10a648f87613743d594 de/de_DE_frami.aff
4ca3c958b0e5545910999bc246f668840bf8ede3df8e5e6790d05edd5a586c38 de/de_DE_frami.dic
EOF
