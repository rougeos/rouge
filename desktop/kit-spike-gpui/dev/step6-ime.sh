#!/usr/bin/env bash
# Step 6: input method through Wayland text-input-v3 (app) and input-method-v2 (fcitx5).
# Types "nihao" with Pinyin, captures the preedit and candidate window, then commits.
# Needs: demo running on the Text tab, dev/input.sh start
set -uo pipefail
cd "$(dirname "$0")/.."
. dev/env.sh
I=dev/input.sh
mkdir -p "$HOME/.config/fcitx5"
cp dev/fcitx5/profile "$HOME/.config/fcitx5/profile"
pkill -x fcitx5 2>/dev/null
fcitx5 -d --replace >.logs/fcitx5.log 2>&1
until fcitx5-remote >/dev/null 2>&1; do sleep 0.5; done
sleep 2
# Focus the end of the mixed-direction field, then switch the input method on.
$I move 600 560; $I click; sleep 1
fcitx5-remote -o; sleep 0.5
echo "fcitx5 state (2 = active): $(fcitx5-remote)"
for k in 49 23 35 30 24; do $I key $k; sleep 0.6; done   # n i h a o
sleep 2
grim results/step6-ime-preedit.png
$I key 57; sleep 2                                        # space commits the first candidate
grim results/step6-ime-committed.png
fcitx5-remote -c
