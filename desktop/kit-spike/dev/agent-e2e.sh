#!/usr/bin/env bash
# Step 6 end to end: read the tree, click the counter by id, read the tree again,
# set a text field by id. Run inside the test session with kit-demo running.
set -euo pipefail
K=${KITCTL:-./target/release/kitctl}
label() { $K tree | jq -r '.. | objects | select(.id? == "counter-label") | .name'; }
echo "before: $(label)"
$K click counter-button >/dev/null
$K click counter-button >/dev/null
$K click counter-button >/dev/null
echo "after 3 clicks by id: $(label)"
$K set single-line "set by agent: مرحبا 你好" >/dev/null
echo "single-line value: $($K tree | jq -r '.. | objects | select(.id? == "single-line") | .value')"
