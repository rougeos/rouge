#!/usr/bin/env bash
# Run inside the Linux machine: the layer-shell panel at scale 1.5 next to a normal window.
# Checks the exclusive zone (the tiled window starts below the panel) and opens the popup by
# clicking the panel's Menu button with sway's own pointer.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
work=$HOME/rune-spike/run/panel; rm -rf "$work"; mkdir -p "$work"; cd "$work"
eval "$("$here/dev/session.sh" start 1.5)"
RUNE_GPU_LOG=1 timeout 60 "$HOME/rune-spike/target/release/rune-panel" --inspect-socket "$work/p.sock" >panel.log 2>&1 &
panel=$!
sleep 2
timeout 60 "$HOME/rune-spike/target/release/rune-min" >min.log 2>&1 &
minapp=$!
sleep 2
echo "--- layer surfaces and usable area"
swaymsg -t get_outputs | python3 -c "import json,sys; o=json.load(sys.stdin)[0]; print('output', o['rect'], 'scale', o['scale'])"
swaymsg -t get_tree | python3 -c "
import json,sys
def walk(n):
    if n.get('app_id') or n.get('name') and n.get('type')=='con': print('window', n.get('app_id'), n.get('name'), n['rect'])
    [walk(c) for c in n.get('nodes',[])+n.get('floating_nodes',[])]
walk(json.load(sys.stdin))"
swaymsg -t get_workspaces | python3 -c "import json,sys; [print('workspace', w['name'], w['rect']) for w in json.load(sys.stdin)]"
grim "$here/results/panel-closed.png"
echo "--- open the popup through the panel's Menu button (accessibility action by key)"
PYTHONPATH="$here/dev" python3 - "$work/p.sock" <<'EOF'
import json, sys
from rune_inspect import call
sock = sys.argv[1]
w, _ = call(sock, "windows")
print("windows:", json.dumps(w)[:700])
for win in [x.get("key") for x in w.get("result", {}).get("windows", [])] or [None]:
    p = {} if win is None else {"window": win}
    t, _ = call(sock, "tree", p)
    if "menu-button" not in json.dumps(t):
        continue
    rev = t["result"].get("revision")
    a, _ = call(sock, "action", dict(p, revision=rev, key="menu-button", action="click"))
    print("click menu-button in", win, "->", json.dumps(a)[:300])
    def find(n):
        if isinstance(n, dict):
            if n.get("key") == "menu-button":
                return n
            for v in n.values():
                r = find(v)
                if r: return r
        if isinstance(n, list):
            for v in n:
                r = find(v)
                if r: return r
    node = find(t)
    print("menu-button node:", json.dumps({k: v for k, v in node.items() if k != "children"})[:400])
    open("menu.json", "w").write(json.dumps(node))
EOF
# The inspect socket refuses actions on overlay windows; click with sway's pointer instead.
read -r mx my < <(python3 -c "
import json; n=json.load(open('menu.json')); r=n.get('rect') or n.get('bounds') or n.get('frame')
print(int(r[0]+r[2]/2) if isinstance(r,list) else int(r['x']+r['w']/2), int(r[1]+r[3]/2) if isinstance(r,list) else int(r['y']+r['h']/2))")
echo "pointer click at $mx,$my"
click() { "$here/dev/input.sh" click "$1" "$2"; sleep 0.3; }
click "$mx" "$my"
echo "also click the normal window's button (logical 81,106)"; click 81 106
sleep 0.5; grim "$here/results/panel-open.png"
echo "click the popup's second item"; click 1160 95
sleep 0.5
python3 "$here/dev/rune_inspect.py" "$work/p.sock" tree '{"window": "rouge-panel-popup"}' | grep -o '"picked[^}]*' | head -2
python3 "$here/dev/rune_inspect.py" "$work/p.sock" tree '{"window": "rouge-panel"}' | grep -o '"clicks[^}]*' | head -2
sleep 1
grim "$here/results/panel-open.png"
python3 "$here/dev/rune_inspect.py" "$work/p.sock" windows | cut -c1-800
echo "--- log"; grep -v "^MESA" panel.log | head -20
kill "$panel" "$minapp" 2>/dev/null || true
"$here/dev/session.sh" stop
