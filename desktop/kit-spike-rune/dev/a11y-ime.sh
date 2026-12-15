#!/usr/bin/env bash
# Run inside the Linux machine: steps 5 and 6 live at scale 1.5.
#  - the AT-SPI tree as a screen reader sees it (dev/atspi.py), an AT-SPI action by accessible id,
#    and EditableText.setTextContents on a field;
#  - fcitx5 with Pinyin (input-method-v2 in sway, text-input-v3 towards the app): type "nihao" in
#    the IME field, screenshot the preedit and candidate window, commit, read the field back.
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
res=$here/results
work=$HOME/rune-spike/run/a11y; rm -rf "$work"; mkdir -p "$work"; cd "$work"
eval "$("$here/dev/session.sh" start 1.5)"
state=${SESS_STATE:-$HOME/rune-spike/sess}

# fcitx5 first, so the app sees an input method when it starts.
export XDG_CONFIG_HOME=$state/config
mkdir -p "$XDG_CONFIG_HOME/fcitx5"
printf '[Groups/0]\nName=Default\nDefault Layout=us\nDefaultIM=pinyin\n\n[Groups/0/Items/0]\nName=keyboard-us\nLayout=\n\n[Groups/0/Items/1]\nName=pinyin\nLayout=\n\n[GroupOrder]\n0=Default\n' >"$XDG_CONFIG_HOME/fcitx5/profile"
setsid fcitx5 --replace >"$state/fcitx5.log" 2>&1 </dev/null &
echo $! >"$state/fcitx5.pid"
for _ in $(seq 50); do fcitx5-remote >/dev/null 2>&1 && break; sleep 0.1; done
echo "fcitx5 state: $(fcitx5-remote)"

DEMO_DB=$work/demo.db DEMO_TAB=text timeout 120 "$HOME/rune-spike/target/release/rune-demo" --inspect-socket "$work/i.sock" >demo.log 2>&1 &
app=$!
sleep 3

echo "=== AT-SPI tree (Text tab)"
timeout 60 python3 "$here/dev/atspi.py" dump rune >"$res/atspi-text-tab.txt" 2>&1
head -5 "$res/atspi-text-tab.txt"; grep -c . "$res/atspi-text-tab.txt"
grep -n "rtl-field\|ime-field\|tab-basics\|# " "$res/atspi-text-tab.txt" | head

echo "=== AT-SPI: setTextContents on #rtl-field, then action on #tab-basics"
timeout 30 python3 "$here/dev/atspi.py" settext rtl-field "set by AT-SPI" rune 2>&1 | tail -3
sleep 0.5
python3 "$here/dev/rune_inspect.py" "$work/i.sock" find '{"key": "rtl-field"}' 2>/dev/null | cut -c1-400

echo "=== fcitx5 Pinyin in #ime-field"
read -r x y < <(python3 "$here/dev/center.py" "$work/i.sock" ime-field)
"$here/dev/input.sh" click "$x" "$y"
sleep 0.3
fcitx5-remote -o; sleep 0.3; echo "fcitx5 after activate: $(fcitx5-remote) im=$(fcitx5-remote -n)"
"$here/dev/input.sh" type nihao
sleep 0.8
grim "$res/ime-preedit.png"
swaymsg -t get_tree | python3 -c "
import json,sys
def walk(n,d=0):
    if n.get('type') in ('con','floating_con') and (n.get('app_id') or n.get('name')): print('surface', n.get('app_id'), repr(n.get('name')), n['rect'])
    [walk(c,d+1) for c in n.get('nodes',[])+n.get('floating_nodes',[])]
walk(json.load(sys.stdin))"
"$here/dev/input.sh" key space
sleep 0.5
grim "$res/ime-committed.png"
python3 "$here/dev/rune_inspect.py" "$work/i.sock" find '{"key": "ime-field"}' 2>/dev/null | cut -c1-500
echo "--- fcitx5 log"; tail -5 "$state/fcitx5.log"
echo "--- app log"; grep -v "^MESA" demo.log | head -10

echo "=== AT-SPI tree (Tasks tab, after an AT-SPI action on #tab-tasks)"
timeout 30 python3 "$here/dev/atspi.py" act tab-tasks rune 2>&1 | tail -2
sleep 1
timeout 60 python3 "$here/dev/atspi.py" dump rune >"$res/atspi-tasks-tab.txt" 2>&1
tail -2 "$res/atspi-tasks-tab.txt"
kill "$app" 2>/dev/null || true
"$here/dev/session.sh" stop
