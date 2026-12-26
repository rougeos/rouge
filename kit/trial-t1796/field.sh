#!/usr/bin/env bash
# Trial (T1796), from kit/.
set -euo pipefail
cd trial-t1796/field
CARGO_BUILD_JOBS=4 cargo run -q 2>&1 | tail -60
