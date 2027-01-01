"""The files of the several-item steps, and the moves a person makes."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F401,F403

ODD = "c ünï “q” 'x' ✓ #1 %20.txt"
FIVE = ["a-link", "b-box", ODD, "d.txt", "e.txt"]
TWO = ["b-box", ODD]
FIVE_STAYS = ["y-stay.txt", "z-stay.txt"]
STAYS = [f"0-stay-{i}.txt" for i in range(1, 7)]
FIFTY = ["1-link", "2-box", "3 ünï “q” ✓.txt"] + [f"n-{i:02}.txt" for i in range(47)]
LONG = [f"f-{i:02}.txt" for i in range(90)]

MAKE = r"""
set -e
cd Documents
printf 'kept\n' > keep.txt
printf 'earlier\n' > earlier.txt
box() { mkdir -p "$1/in/deeper"; printf 'child of %s\n' "$1" > "$1/child.txt"; printf 'deep\n' > "$1/in/deeper/deep.bin"; ln -s ../child.txt "$1/in/link"; chmod 750 "$1"; chmod 600 "$1/child.txt"; touch -d '2025-01-02 03:04:05.000000007' "$1/in/deeper/deep.bin" "$1/in/deeper" "$1/in" "$1/child.txt" "$1"; }
mkdir Five Many Long
cd Five
ln -s ../keep.txt a-link
box b-box
printf 'odd name\n' > "c ünï “q” 'x' ✓ #1 %20.txt"; chmod 640 c*
printf 'dee\n' > d.txt; head -c 300000 /dev/urandom > e.txt; chmod 604 e.txt
printf 'stay\n' > y-stay.txt; printf 'stay\n' > z-stay.txt
touch -h -d '2025-03-04 05:06:07.123456789' a-link c* d.txt e.txt
cd ../Many
for i in 1 2 3 4 5 6; do printf 'stay %s\n' $i > 0-stay-$i.txt; done
ln -s ../keep.txt 1-link
box 2-box
printf 'odd\n' > "3 ünï “q” ✓.txt"
for i in $(seq -w 0 46); do printf 'file %s\n' $i > n-$i.txt; touch -d "2025-05-06 07:08:09.0000000$i" n-$i.txt; done
chmod 600 n-0*.txt
cd ../Long
for i in $(seq -w 0 89); do printf 'long %s\n' $i > f-$i.txt; done
"""


def make(d):
    d.sh(MAKE)
    time.sleep(3)


def select(p, count):
    """COUNT items selected as a person would, in the folder now shown."""
    if count == 1:
        p.pick(p.win(), "d.txt")
        want = ["d.txt"]
    elif count == 2:
        p.pick(p.win(), ODD)
        p.pick(p.win(), "b-box", hold="ctrl")
        want = TWO
    else:
        stays, want = (FIVE_STAYS, FIVE) if count == 5 else (STAYS, FIFTY)
        p.pick(p.win(), stays[0])
        p.d.key("ctrl+a")
        time.sleep(1)
        for s in stays:
            p.pick(p.win(), s, hold="ctrl")
    return want


def invoke(p, how, on):
    """Move to Trash by HOW; `on` is a selected row, for its menu. Returns what the menu listed."""
    if how in ("delete", "ctrl+backspace"):
        p.d.key(how)
    elif how == "file menu":
        items, pressed = p.menu("File", "Move to Trash")
        return {"items": items, "pressed": pressed}
    else:
        p.pick(p.win(), on, button="right")
        u = p.until("row menu", lambda u: any((m[2] or "").startswith("Move to Trash") for m in p.menu_items(u)), 10)
        items = p.menu_items(u)
        found = {"items": [m[2] for m in items], "selected": p.said_count(p.front(u))}
        p.d.shot("row-menu")
        p.d.click(*next(m for m in items if m[2].startswith("Move to Trash"))[5])
        return found


def settle(p, good, seconds=12):
    """The disk once `good(disk)` holds, or as it is after SECONDS."""
    end = time.monotonic() + seconds
    time.sleep(1.2)
    while True:
        disk = p.d.disk()
        if good(disk) or time.monotonic() > end:
            return disk
        time.sleep(1)


def dialogs(p):
    u = p.ui()
    return [p.dialog(w) for w in u["wins"]]
