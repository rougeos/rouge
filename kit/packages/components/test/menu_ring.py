#!/usr/bin/env python3
"""No focus ring around a menu: its highlighted row shows where the keyboard is.

The renderer draws a ring of its own, blue and 3 points wide, around an element that takes the
focus and says nothing about it, once a key has been pressed. A menu's rows did. No picture of ours
showed it: the canvas draws a menu that has no keyboard focus, and the checks that press keys in a
menu read the tree.

On test/app/menus.tsx, in light and dark: the context menu, a menu, a select's list and a menu
bar's menu are opened by the pointer and their first row hovered, then driven by Down and Up, back
on that row. The two pictures, with room around the menu, are the same. Then the same keys in a
surface (test/app/focusring.tsx, `fw`), which is what a web view is: no ring around it either.

The pictures go to $KIT_PICTURES_OUT when it is set. Each check prints PASS or FAIL with what it
saw; the exit status is the number of failures.

    python3 packages/components/test/menu_ring.py   # after behaviour.sh's builds of the test apps"""
import os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "..", "tests", "lib"))
sys.path.insert(0, HERE)
from PIL import Image  # noqa: E402
from kitapp import App, centre, find, pointer  # noqa: E402
from behaviour import check, failures  # noqa: E402
from focusring import differ  # noqa: E402
import rings  # noqa: E402

# (name, what opens it, the button that does, the menu, its first row)
MENUS = [
    ("context", "ctx", "rclick", "ctx-menu", "ctx-menu-cut"),
    ("menu", "menu", "click", "menu-menu", "menu-menu-undo"),
    ("select", "sel", "click", "sel-list", "sel-list-small"),
    ("menu-bar", "bar-file", "click", "bar-file-menu", "bar-file-menu-new"),
]


def press(a, id, button):
    x, y = centre(a, id)
    pointer("move", int(x), int(y))
    pointer(button)
    time.sleep(0.3)


def picture(a, id, path):
    """The element with 8 points around it: the ring is drawn outside its box."""
    a.inspect.idle(3)
    time.sleep(0.15)
    x, y, w, h = find(a.tree(), id)["bounds"]
    a.inspect.call("snapshot", path=path, rect=[max(0, x - 8), max(0, y - 8), w + 16, h + 16])
    return Image.open(path).convert("RGB")


def same_after_keys(a, name, id, out):
    """Down and Up change nothing in the picture, though the focus is the keyboard's from then on."""
    before = picture(a, id, os.path.join(out, f"{name}-pointer.png"))
    frames, _ = rings.recorded(a, lambda: (rings.key("Down"), rings.key("Up")), settle=0.4)
    after = picture(a, id, os.path.join(out, f"{name}-keys.png"))
    d = differ(before, after)
    check(f"menu-ring.{name}", d == 0 and len(frames) > 0, {"pixels_differ": d, "frames": len(frames), "size": before.size})


def app(bundle, size, act):
    a = App(bundle=os.path.join(HERE, "app", "dist", bundle), size=size)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        for dark in (False, True):
            a.inspect.call("appearance", dark=dark)
            time.sleep(0.5)
            act(a, "dark" if dark else "light")
    finally:
        a.stop()


def main():
    out = os.environ.get("KIT_PICTURES_OUT") or tempfile.mkdtemp()
    os.makedirs(out, exist_ok=True)

    def menus(a, mode):
        for name, opener, button, menu, row in MENUS:
            press(a, opener, button)
            if not find(a.tree(), menu):
                check(f"menu-ring.{name}.{mode}", False, "the menu did not open")
                continue
            x, y = centre(a, row)
            pointer("move", int(x), int(y))
            time.sleep(0.2)
            same_after_keys(a, f"{name}.{mode}", menu, out)
            rings.key("Escape")

    def surface(a, mode):
        press(a, "fw", "click")
        focused = "focused" in (find(a.tree(), "fw").get("states") or [])
        check(f"menu-ring.surface.{mode}.has-the-focus", focused, find(a.tree(), "fw").get("states"))
        same_after_keys(a, f"surface.{mode}", "fw", out)

    app("menus.mjs", "720x520", menus)
    app("focusring.mjs", "760x420", surface)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
