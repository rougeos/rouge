#!/usr/bin/env python3
"""The Quick Look panel in the room there is (T2324), in test/app/quickLook.tsx with QL_ROOM: a list
between a title bar and a row of buttons, 48 points each, and the panel over it on a damaged file.

`window`: an app's panel, drawn over the window. `container`: a preview's, drawn in place. The room of
both is as high as what they are rendered in, here the part of the window between the bars.

- `.WHERE.SIZE.in-room`: the panel lies in that room and keeps 16 points of it free on every side.
- `.WHERE.SIZE.whole`: its header is 38 points high, and the header's parts and the reason why there
  is no picture lie in the panel.
- `.WHERE.SIZE.buttons`: no button of the window lies under it.
- `.problem`, `.filter`, `.both`: the same with the save dialog's rows at the bottom (T659): a line
  under the name, a menu above, or both. Judged only where the rows are as high as there.
- `.bars-grow`: the rows go and come back while the panel is open, and then the line under the name
  wraps: the panel is clear of them each time, higher without them, and as it was with them back.
- `.WHERE.SIZE.place`: with room, it stands in the middle of the window and of the room, 360 by 238.

Linux, in the headless session: python3 quick_look_room.py [PICTURES], a folder that then gets a
picture of each window, light and dark. Exit status: the number of failures."""
import os, shutil, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, wait_for  # noqa: E402
from reading import bounds  # noqa: E402

HEADER, STAGE, WIDTH = 38, 200, 360
GAP = 16
NEAR = 0.6  # a place the display's pixels may round
# The rows under the list, in points: a row of buttons, or the save dialog's.
BARS = {None: 48, "problem": 66, "filter": 80, "both": 102}
BUTTONS = ("above", "filter", "cancel", "attach")
WINDOWS = {  # size: whether there is room for the panel at its own place, by where it is laid out
    (680, 360): {"window": False, "container": False},
    (480, 600): {"window": True, "container": True},
    (980, 600): {"window": True, "container": True},
    (1400, 900): {"window": True, "container": True},
}


def inside(b, room, gap=0.0):
    return (b[0] >= room[0] + gap - NEAR and b[1] >= room[1] + gap - NEAR
            and b[0] + b[2] <= room[0] + room[2] - gap + NEAR and b[1] + b[3] <= room[1] + room[3] - gap + NEAR)


def apart(a, b):
    return a[0] + a[2] <= b[0] or b[0] + b[2] <= a[0] or a[1] + a[3] <= b[1] or b[1] + b[3] <= a[1]


def room_of(a, size):
    """The room of the panel: as wide as the window, as high as what the panel is rendered in."""
    b = bounds(a, "room")
    return [0, b[1], size[0], b[3]]


def text(node, says):
    """Where the text `says` is drawn in `node`."""
    if node.get("label") == says:
        return node["bounds"]
    return next((b for c in node.get("children", []) if (b := text(c, says))), None)


def looked_at(where, size, has_room, pictures, bars=None):
    name = f"quick-look-room.{where}.{size[0]}x{size[1]}" + (f".{bars}" if bars else "")
    work = tempfile.mkdtemp(prefix="kit-quick-look-")
    a = App(bundle=os.path.join(HERE, "app", "dist", "quick_look_room.mjs"), size=f"{size[0]}x{size[1]}",
            env={"QL_DIR": work, "QL_ROOM": where, "QL_LATE": "0", **({"QL_BARS": bars} if bars else {})})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        key("space")
        shown = wait_for(lambda: find(a.tree(), "ql-failure"))
        a.inspect.idle(5)
        window, room = bounds(a, "page"), room_of(a, size)
        # The window has the size asked for and the rows their height, or the rest would be of another.
        low = window[3] - room[1] - room[3]
        check(f"{name}.shown", bool(shown) and [round(v) for v in window[2:]] == list(size) and abs(low - BARS[bars]) <= NEAR,
              {"window": window, "shown": bool(shown), "rows": low})
        if not shown:
            return
        panel = bounds(a, "ql")
        check(f"{name}.in-room", inside(panel, room, GAP), {"panel": panel, "room": room})
        parts = {id: bounds(a, f"ql-{id}") for id in ("close", "failure")}
        parts["name"] = text(find(a.tree(), "ql"), "Picture 0.png")
        middle = panel[1] + HEADER / 2
        level = abs(parts["close"][1] + parts["close"][3] / 2 - middle) <= NEAR
        check(f"{name}.whole", level and all(b and inside(b, panel) for b in parts.values()) and parts["failure"][1] >= panel[1] + HEADER,
              {"panel": panel, **parts})
        buttons = {id: b for id in BUTTONS if (b := bounds(a, id))}
        check(f"{name}.buttons", all(apart(panel, b) and inside(b, window) for b in buttons.values()), {"panel": panel, **buttons})
        if has_room:
            want = [(size[0] - WIDTH) / 2, room[1] + (room[3] - HEADER - STAGE) / 2, WIDTH, HEADER + STAGE]
            check(f"{name}.place", all(abs(g - w) <= NEAR for g, w in zip(panel, want)), {"panel": panel, "want": want})
        for look in ("light", "dark") if pictures else ():
            a.inspect.call("appearance", dark=look == "dark")
            a.inspect.idle(5)
            a.inspect.call("snapshot", path=os.path.join(pictures, f"{where}-{size[0]}x{size[1]}{'-' + bars if bars else ''}-{look}.png"))
        if bars == "both":
            grown(a, size, panel)
    finally:
        a.stop()
        shutil.rmtree(work, ignore_errors=True)


def grown(a, size, first):
    seen = []
    for rows in (44, BARS["both"], BARS["both"] + 16):  # the last: a second line under the name
        a.action("above")
        wait_for(lambda: abs(size[1] - room_of(a, size)[1] - room_of(a, size)[3] - rows) <= NEAR)
        a.inspect.idle(5)
        panel, room = bounds(a, "ql"), room_of(a, size)
        low = size[1] - room[1] - room[3]
        seen.append({"rows": low, "panel": panel, "room": room, "ok": bool(panel) and abs(low - rows) <= NEAR and inside(panel, room, GAP)})
    check("quick-look-room.bars-grow", all(s["ok"] for s in seen) and seen[0]["panel"][3] > first[3] + 1 and seen[1]["panel"] == first
          and seen[2]["panel"][3] < first[3] - 1, {"first": first, "then": seen})


def main():
    pictures = os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else None
    for where in ("window", "container"):
        for size, has_room in WINDOWS.items():
            looked_at(where, size, has_room.get(where, False), pictures)
    for bars in ("problem", "filter", "both"):
        looked_at("window", (680, 360), False, pictures, bars)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
