#!/usr/bin/env bash
# Step 6: right-to-left editing and an input method (fcitx5 with Pinyin), in the session.
# Starts fcitx5 with a throwaway configuration, restarts the app with GTK_IM_MODULE=fcitx, then
# types through the Wayland virtual keyboard. Results in results/step6-*.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
res=$(cd "$here/.." && pwd)/results
A="$here/run.sh -t 30 -- python3 -W ignore $here/atspi.py"
shot() { "$here/run.sh" -t 20 -- grim -g "0,0 800x600" "$res/$1.png"; }
log() { echo "$*" | tee -a "$res/step6.log"; }
: >"$res/step6.log"

cfg=/tmp/rgtk-fcitx
rm -rf "$cfg"; mkdir -p "$cfg/fcitx5"
cat >"$cfg/fcitx5/profile" <<'EOF'
[Groups/0]
Name=Default
Default Layout=us
DefaultIM=pinyin

[Groups/0/Items/0]
Name=keyboard-us
Layout=

[Groups/0/Items/1]
Name=pinyin
Layout=

[GroupOrder]
0=Default
EOF
export XDG_CONFIG_HOME=$cfg
pkill -x fcitx5; sleep 0.5
setsid "$here/run.sh" -t 900 -- fcitx5 --disable=wayland,waylandim,xim,ibusfrontend >/tmp/rgtk-fcitx.log 2>&1 </dev/null &
sleep 3
GTK_IM_MODULE=fcitx "$here/dev.sh" >/dev/null
sleep 1

log "== right-to-left: Arabic and Hebrew in the filter field"
$A clickxy 145 35; sleep 0.3
$A clickxy 300 140
$A type "مرحبا بالعالم"; sleep 0.4
shot step6-rtl-arabic
log "$($A find fruit-filter)"
# Caret moves in an RTL run: Home goes to the logical start (the right edge); GTK moves the
# caret visually, so Left moves logically forward. Expect X after the second letter.
"$here/run.sh" -t 30 -- wtype -s 300 -k Home -k Left -k Left X; sleep 0.4
shot step6-rtl-insert
log "after Home, Left x2, X: $($A find fruit-filter)"
"$here/run.sh" -t 30 -- wtype -s 300 -k End $(for _ in $(seq 30); do printf -- '-k BackSpace '; done)
$A type "שלום עולם abc 123"; sleep 0.4
shot step6-rtl-hebrew-mixed
log "$($A find fruit-filter)"
log "== input method: fcitx5 Pinyin"
W="$here/run.sh -t 30 -- wtype"
# Clear the field in one wtype session (each wtype call makes a new virtual keyboard, and the
# first key after that is lost; a new keyboard also resets the input method's preedit).
$W -s 300 -k End $(for _ in $(seq 30); do printf -- '-k BackSpace '; done)
$W -s 300 -M ctrl -k space -m ctrl; sleep 0.5          # fcitx5's default trigger key
log "fcitx5-remote state (2 = active): $("$here/run.sh" -t 10 -- fcitx5-remote)"
# One wtype session: type pinyin, hold the preedit for 2 s (screenshot), pick with space, then
# a second word picked with the 1 key.
$W -s 300 nihao -s 2000 -k space -s 300 zhongwen -s 500 -k 1 &
wt=$!
sleep 1.6; shot step6-ime-preedit
wait "$wt"; sleep 0.5
shot step6-ime-committed
log "after nihao + space, zhongwen + 1: $($A find fruit-filter)"
$W -s 300 -M ctrl -k space -m ctrl
log "fcitx5 log tail:"; tail -5 /tmp/rgtk-fcitx.log | tee -a "$res/step6.log"
pkill -x fcitx5 || true
exit 0
