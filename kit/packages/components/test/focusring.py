"""No focus ring where the selection already shows the focus (T164; the owner, 2026-12-18: "For
item lists that have a very clear keyboard focus state already (the item selection becomes accent
when focused) we don't need the list to have an outline on keyboard focus").

On test/app/focusring.tsx, in light and dark. Each list is drawn twice, both times with the focus
and the same selection: focused by a click on its selected row (the pointer's focus: no ring
anywhere), then driven by the keyboard (Down, Up: the same row selected again, now with the focus
from the keyboard, which the frames confirm). The two pictures differ by the ring, if one is
drawn:
  - gray look (list, table, sidebar): they differ (the ring on the keyboard's row);
  - accent look (list, table, sidebar): they are the same (the accent shows the focus);
  - a list and a table that name no look: the same too, the accent being their own;
  - accent, nothing selected: focused from the keyboard against not focused, they differ: no row
    shows the focus, so the list keeps the ring around itself it had before this change (the
    renderer's default one, not the focus-ring token: put to the owner).
A press on a row of a list and a table without the focus draws the row at once in the accent, in no
frame in the gray of a list without it.
The pictures go to $KIT_PICTURES_OUT when it is set. Used by behaviour.py (the `tables` part)."""
import os
import shutil
import tempfile
import time

from kitapp import App, centre, find, pointer
import rings

HERE = os.path.dirname(os.path.abspath(__file__))
CASES = [  # (id, kind, ring expected)
    ("fl-fill", "list", True), ("ft-fill", "table", True), ("fs-fill", "sidebar", True),
    ("fl-accent", "list", False), ("ft-accent", "table", False), ("fs-accent", "sidebar", False),
    ("fl-default", "list", False), ("ft-default", "table", False),
]
LISTS = [c[0] for c in CASES] + ["fl-none"]


def snap(a, id, path):
    a.inspect.idle(3)
    time.sleep(0.15)
    a.inspect.call("snapshot", path=path, id=id)
    from PIL import Image
    return Image.open(path).convert("RGB")


def differ(x, y):
    """Pixels that differ by more than a little (a ring at half the accent is far above this)."""
    if x.size != y.size:
        return -1
    px, py = x.load(), y.load()
    n = 0
    for j in range(x.height):
        for i in range(x.width):
            p, q = px[i, j], py[i, j]
            if abs(p[0] - q[0]) + abs(p[1] - q[1]) + abs(p[2] - q[2]) > 24:
                n += 1
    return n


def keyboard_visible(a, id, act):
    frames, _ = rings.recorded(a, act, settle=0.4)
    return any(e.get("id") == id for f in frames[-3:] for e in (f.get("focusVisible") or []))


def checks(a, check, out):
    tmp = tempfile.mkdtemp()
    for dark in (False, True):
        mode = "dark" if dark else "light"
        a.inspect.call("appearance", dark=dark)
        time.sleep(0.5)
        for id, kind, want in CASES:
            # Focused by the pointer: a click on its selected row (it stays the one selected).
            x, y = centre(a, f"{id}-r1")
            pointer("move", int(x), int(y))
            pointer("click")
            time.sleep(0.3)
            pa = os.path.join(tmp, f"{id}-{mode}-click.png")
            by_click = snap(a, id, pa)
            # Driven by the keyboard: Down and Up, back on the same row.
            vis = keyboard_visible(a, id, lambda: (rings.key("Down"), rings.key("Up")))
            pb = os.path.join(tmp, f"{id}-{mode}-keys.png")
            by_keys = snap(a, id, pb)
            sel = "selected" in (find(a.tree(), f"{id}-r1") or {}).get("states", [])
            d = differ(by_click, by_keys)
            name = f"ring.selection-look.{id}.{mode}"
            if want:
                check(name, vis and sel and d > 20, {"keyboard_focus": vis, "same_row_selected": sel, "pixels_differ": d, "expect": "a ring"})
            else:
                check(name, vis and sel and d == 0, {"keyboard_focus": vis, "same_row_selected": sel, "pixels_differ": d, "expect": "no ring"})
        for id in ("fl-default", "ft-default"):
            a.action("away", "focus")
            time.sleep(0.3)
            x, y = centre(a, f"{id}-r2")
            pointer("move", int(x), int(y))
            time.sleep(0.2)
            pressed = rings.shades(a, lambda: pointer("click"), f"{id}-r2")
            gray = rings.shades(a, lambda: a.action("away", "focus"), f"{id}-r2")
            check(f"ring.selection-look.{id}.press-is-the-accent-at-once.{mode}",
                  len(pressed) == 2 and len(gray) == 2 and gray[0] == pressed[1] != gray[1], {"pressed": pressed, "the focus leaves": gray})
            x, y = centre(a, f"{id}-r1")
            pointer("move", int(x), int(y))
            pointer("click")
        # Nothing selected: not focused, then focused from the keyboard (Tab from the button
        # before it in the order, by focusing the list and going back and forth).
        a.action("away", "focus")
        time.sleep(0.3)
        pa = os.path.join(tmp, f"fl-none-{mode}-rest.png")
        rest = snap(a, "fl-none", pa)
        a.action("fl-none", "focus")
        vis = keyboard_visible(a, "fl-none", lambda: (rings.key("shift+Tab"), rings.key("Tab")))
        pb = os.path.join(tmp, f"fl-none-{mode}-keys.png")
        keys = snap(a, "fl-none", pb)
        # The ring is drawn outside the list's box: a picture with room around it, to be seen.
        b = (find(a.tree(), "fl-none") or {}).get("bounds")
        if b:
            a.inspect.call("snapshot", path=os.path.join(tmp, f"fl-none-{mode}-keys-around.png"), rect=[b[0] - 8, b[1] - 8, b[2] + 16, b[3] + 16])
        none = not any("selected" in (n.get("states") or []) for n in rings._walk(find(a.tree(), "fl-none") or {}))
        d = differ(rest, keys)
        check(f"ring.selection-look.fl-none.{mode}", vis and none and d > 20,
              {"keyboard_focus": vis, "nothing_selected": none, "pixels_differ": d, "expect": "a ring around the list (no row shows the focus; put to the owner)"})
    a.inspect.call("appearance", dark=None)
    if out:
        os.makedirs(out, exist_ok=True)
        for f in os.listdir(tmp):
            shutil.copy(os.path.join(tmp, f), os.path.join(out, f))
        print(f"REPORT ring.selection-look pictures in {out}", flush=True)


def run(check):
    a = App(bundle=os.path.join(HERE, "app", "dist", "focusring.mjs"), size="900x420", env={"KIT_WATCH_DRAWN": ",".join([*LISTS, "fl-default-r2", "ft-default-r2"])})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        checks(a, check, os.environ.get("KIT_PICTURES_OUT"))
    finally:
        a.stop()
