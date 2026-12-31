#!/usr/bin/env python3
"""No frame of a list loses its focused look as the menu of its rows goes, on macOS (T2863; the Linux
check is `kept_focus` in row_menu.py, which cannot see it: there the keyboard is back sooner).

The table of test/app/rowMenu.tsx, with the menu drawn in the window (KIT_SYSTEM_MENUS=0, as under a
canvas's <Preview>; the system's own menu takes the keyboard from nothing), and input posted through
the system. A menu opened on a row that is not the selected one is left by a press on an item, Return,
Escape and a press outside, and the selected row is read in every drawn frame. After "Rename", which
opens a dialog that takes the keyboard, the row loses the look and does not stay lit.

    KIT_ADDON=… python3 packages/components/test/row_menu_mac.py     # after building the bundle

Exit status: 1 with a failure, 2 when not judged (no posted input), else 0."""
import os, sys, time

from mac_input import ESCAPE, HERE, Stopped, find, main

BUNDLE = os.path.join(HERE, "app", "dist", "rowMenu.mjs")
RETURN, DOWN = 36, 125
SELECTED, OTHER, MENU = "t-r1", "t-r5", "area-menu"
# A point of the window that is on no menu.
OUTSIDE = (440, 290)
WAYS = ("item", "return", "escape", "outside")


def ask(win, verdict):
    app = win.app

    def at(id):
        # Left of the middle of a row, so that the menu that opens there leaves OUTSIDE free.
        left, top, w, h = find(app.tree(), id)["bounds"]
        return win.on_screen(left + w * 0.6, top + h / 2)

    def menu():
        return find(app.tree(), MENU) is not None

    def fills(way):
        """The fill of the selected row in every frame from the open menu to rest after `way`."""
        win.post("click", *at(SELECTED))
        time.sleep(0.2)
        app.inspect.idle(5)
        app.inspect.call("lists", record=True)
        win.post("rclick", *at(OTHER))
        if not win.until(menu, bool, 4):
            raise Stopped("no menu opened", {"way": way})
        time.sleep(0.2)
        if way in ("item", "rename"):
            left, top, w, h = find(app.tree(), f"{MENU}-{'act' if way == 'item' else 'rename'}")["bounds"]
            win.post("click", *win.on_screen(left + w / 2, top + h / 2))
        elif way == "return":
            win.post("move", *win.on_screen(*OUTSIDE))
            win.post("key", DOWN)
            time.sleep(0.2)
            win.post("key", RETURN)
        elif way == "escape":
            win.post("key", ESCAPE)
        else:
            win.post("click", *win.on_screen(*OUTSIDE))
        if win.until(menu, lambda there: not there, 4):
            raise Stopped("the menu did not go", {"way": way})
        time.sleep(0.4)
        app.inspect.idle(5)
        drawn = app.inspect.call("lists", record=False).get("drawn", [])
        return [f["nodes"][SELECTED]["shown"] for f in drawn if SELECTED in f["nodes"]]

    for way in WAYS:
        seen = fills(way)
        odd = [i for i, f in enumerate(seen) if f != seen[0]]
        verdict(f"{way}.no-frame-unfocused", len(seen) > 1 and not odd, {"frames": len(seen), "odd": odd, "fills": sorted(set(seen))})
    seen = fills("rename")
    lost = next((i for i, f in enumerate(seen) if f != seen[0]), None)
    verdict("keyboard-elsewhere.not-lit", lost is not None and all(f != seen[0] for f in seen[lost:]), {"frames": len(seen), "lost": lost, "fills": sorted(set(seen))})
    win.post("key", ESCAPE)


if __name__ == "__main__":
    sys.exit(main("os.mac.row-menu", [f"{way}.no-frame-unfocused" for way in WAYS] + ["keyboard-elsewhere.not-lit"], BUNDLE, "460x620", ask,
                  env={"KIT_SYSTEM_MENUS": "0", "KIT_WATCH_DRAWN": SELECTED}))
