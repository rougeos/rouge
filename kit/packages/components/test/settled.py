#!/usr/bin/env python3
"""Popups open and close with no frame between the action and the settled picture (D70): no
element enters, leaves or moves on its way, and every sampled picture is the one before or the
one after (tests/lib/frames.py, `watch`). A menu, a context menu and a select's list fade as they
close (the owner, 2026-12-23; T760): there, nothing else may move or be drawn in between, and the
fade itself is menu_exit.py's. Real pointer and keyboard input on the components' test app
(test/app/main.tsx), in the headless session.

    packages/components/test/behaviour.sh     # builds the apps, starts a session, runs this too

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, RUN, centre, pointer  # noqa: E402
# Input that returns as soon as it is sent, so the first sample is close to the first frame.
from frames import Window, watch, key, click, landed  # noqa: E402
from behaviour import check, failures  # noqa: E402


def flow(win, name, act, moving=(), least=0.0, known=None, through=False):
    """`through` for a pointer click at a person's pace (frames.py, `click`): sampled through."""
    r = watch(win, act, name, moving, least=least, most=max(3.0, least + 1.5), through=through)
    if r.get("unjudged"):
        print(f"UNJUDGED settled.{name}: never calm after the action's end: {r}", flush=True)
        return
    if known and not r["ok"]:
        # A defect that is known and being fixed (T009): reported, not counted, and a pass is
        # reported loudly so the mark is removed when the fix lands.
        print(f"KNOWN settled.{name}: {known}", flush=True)
        return
    if known:
        print(f"FIXED settled.{name}: passes; remove its known mark", flush=True)
    check(f"settled.{name}", r["ok"], r)


def seeded():
    """The rule can fail (test/app/clickFlash.tsx): a click that shows a block for 150 ms on its
    way, one that goes back to the picture before and then to its result again, one that shows a
    block from the press to the release, and one whose control looks pressed and also shows a mark
    outside itself while held each break it; a plain click, and one on a control whose pressed
    look is all it shows while held, do not. Each on an app of its own, from the same picture."""
    cases = (("flash", "flash-target", False), ("return", "return-target", False),
             ("half", "half-target", False), ("outside", "outside-target", False),
             ("plain", "plain-target", True), ("pressed", "pressed-target", True))
    for name, target, good in cases:
        a = App(bundle=os.path.join(HERE, "app", "dist", "clickFlash.mjs"), size="400x300")
        try:
            a.wait_first_frame()
            a.wait_sockets()
            a.inspect.idle(5)
            time.sleep(0.5)
            win = Window(a.inspect.path, os.path.join(RUN, "settled", "seeded"))
            r = watch(win, lambda: click(a, target), f"seeded.{name}", through=True)
            if good:
                check(f"settled.seeded.{name}-passes", r["ok"], r)
            else:
                check(f"settled.seeded.{name}-fails", not r["ok"] and not r.get("unjudged") and bool(r["bad"]), r)
        finally:
            a.stop()


def main():
    seeded()
    a = App(bundle=os.path.join(HERE, "app", "dist", "app.mjs"), size="720x960")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        win = Window(a.inspect.path, os.path.join(RUN, "settled", "components"))
        flow(win, "menu.opens", lambda: click(a, "menu"), through=True)
        flow(win, "menu.closes", lambda: key("Escape"), moving=("menu-menu",))
        flow(win, "select.opens", lambda: click(a, "sel"), through=True)
        flow(win, "select.closes", lambda: key("Escape"), moving=("sel-list",))

        def rclick():
            x, y = centre(a, "ctx")
            pointer("move", int(x), int(y))
            pointer("rclick")
        flow(win, "context-menu.opens", rclick)
        flow(win, "context-menu.closes", lambda: key("Escape"), moving=("ctx-menu",))

        # The tooltip shows after the pointer rests on its button, and leaves with it.
        def rest():
            x, y = centre(a, "tip-btn")
            pointer("move", int(x), int(y))
        flow(win, "tooltip.shows", rest, least=1.5)
        flow(win, "tooltip.leaves", lambda: pointer("move", 10, 10))
        # The dialog's field takes focus, and its caret blinks.
        flow(win, "dialog.opens", lambda: click(a, "dlg-open"), moving=("dlg-field",), through=True)
        flow(win, "dialog.closes", lambda: key("Escape"), moving=("dlg-field",))
    finally:
        a.stop()
    # A menu bar's open menu gives way to another when the pointer reaches its title, or with
    # Right: the one menu leaves and the other is there in the same frame (test/app/menus.tsx).
    a = App(bundle=os.path.join(HERE, "app", "dist", "menus.mjs"), size="720x520")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        win = Window(a.inspect.path, os.path.join(RUN, "settled", "menus"))
        edit = centre(a, "bar-edit")
        flow(win, "menubar.opens", lambda: click(a, "bar-file"), through=True)
        flow(win, "menubar.pointer-switches", lambda: pointer("move", int(edit[0]), int(edit[1])))
        flow(win, "menubar.right-switches", lambda: key("Right"))
        flow(win, "menubar.closes", lambda: key("Escape"), moving=("bar-file-menu", "bar-edit-menu"))
    finally:
        a.stop()
    # A sidebar group expands and collapses: its rows appear and leave, the rows below move.
    rows = ["sb-home", "sb-docs", "sb-reports", "sb-letters", "sb-inbox", "sb-archive", "sb-starred", "sb-trash"]
    a = App(bundle=os.path.join(HERE, "app", "dist", "desktop.mjs"), size="900x560", env={"KIT_WATCH_DRAWN": ",".join(rows)})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        win = Window(a.inspect.path, os.path.join(RUN, "settled", "desktop"))
        # The pointer rests on the chevron first: it shows only while the pointer is over its row
        # (the owner's hover exception), so the move draws it before the press that is measured.
        x, y = centre(a, "sb-docs-disclosure")
        pointer("move", int(x), int(y))
        a.inspect.idle(5)
        time.sleep(0.5)
        flow(win, "sidebar.expands", lambda: click(a, "sb-docs-disclosure"), through=True)
        flow(win, "sidebar.collapses", lambda: click(a, "sb-docs-disclosure"), through=True)
        # Frame by frame: the rows after the group are at their final place in the first frame
        # that shows the change, both ways.
        for name in ("expands", "collapses"):
            ok, d = landed(a, lambda: pointer("click"))
            check(f"landed.sidebar.{name}", ok, d)
    finally:
        a.stop()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
