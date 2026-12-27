#!/usr/bin/env bash
# Every format in fourteen languages against what the `Intl` of the Node at hand says of the same
# values, by hand: another release of Unicode's data writes some of them another way, so no run of
# the checks does this.
#
#   crates/intl/tests/against-intl.sh     # prints each that differs; read it
set -euo pipefail
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)/kit"
mkdir -p ../build
node crates/intl/tests/againstIntl.mjs ../build/intl-cases.json
KIT_INTL_CASES=$PWD/../build/intl-cases.json cargo test --locked -p kit-intl --test formats -- --ignored --nocapture as_the_platform_s_intl
