#!/usr/bin/env bash
# Step 6: bidirectional editing in the "text.bidi" field (first line "abc אבג 123 def").
# Moves the caret one key at a time, selects with shift, types Hebrew, and saves a
# cropped, enlarged image of the field after each stage.
# Needs: demo running on the Text tab, dev/input.sh start
set -uo pipefail
cd "$(dirname "$0")/.."
. dev/env.sh
I=dev/input.sh
crop() { grim /tmp/gpui-spike-full.png; magick /tmp/gpui-spike-full.png -crop 540x80+200+475 -scale 200% "results/step6-bidi-$1.png"; }
key() { for k in "$@"; do $I key $k; sleep "${KEY_DELAY:-0.4}"; done; }
# Click into line 1, go to its start.
$I move 600 493; $I click; sleep 0.5
key 102                      # Home
crop 0-home
key 106 106 106 106          # Right x4: past "abc "
crop 1-right4
key 106 106                  # Right x2: two letters into the Hebrew run
crop 2-right6
key "42 106" "42 106" "42 106" "42 106" "42 106"  # Shift+Right x5: select across the run boundary
crop 3-shift-select
key 107                      # End
wtype " שלום"; sleep 1
crop 4-typed-hebrew
key 105 105 105              # Left x3 inside the newly typed Hebrew
crop 5-left3
