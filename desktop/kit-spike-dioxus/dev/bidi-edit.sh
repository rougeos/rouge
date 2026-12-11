#!/usr/bin/env bash
# Step 6: bidirectional editing in the LTR field. Sets a mixed value, then
# moves the caret with arrow keys and types a marker, and selects with
# shift+arrows and replaces. Prints the resulting value after each step so the
# logical effect of visual caret movement can be checked, and screenshots.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
dxa=tools/dxa
F=${1:-bidi-input}
val() { $dxa get "$F" | jq -r .value; }

$dxa click tab-text >/dev/null; sleep 0.3
$dxa set "$F" "abc אבג def" >/dev/null
dev/input.sh click-id "$F"; dev/input.sh key End
echo "start:                          $(val)   (caret at end)"
dev/input.sh key Left Left Left Left Left; dev/input.sh type "1"
echo "End, 5x Left, type 1:           $(val)"
dev/shot.sh step6-bidi-caret >/dev/null
dev/input.sh key Home; dev/input.sh key Right Right Right Right Right Right; dev/input.sh type "2"
echo "Home, 6x Right, type 2:         $(val)"
dev/input.sh key End; dev/input.sh key shift+Left shift+Left shift+Left shift+Left shift+Left shift+Left
dev/shot.sh step6-bidi-selection >/dev/null
dev/input.sh type "3"
echo "End, 6x shift+Left, type 3:     $(val)"
dev/input.sh key ctrl+a; dev/input.sh key BackSpace
echo "ctrl+a, BackSpace:              '$(val)'"
