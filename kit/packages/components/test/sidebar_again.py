#!/usr/bin/env python3
"""A press on the sidebar row that is selected already (T2926; `Sidebar` with `onPressSelected`), with
the session's pointer and keyboard and an assistive client's press, in test/app/sidebarAgain.tsx.

- the pointer, Return, Space and assistive technology call it, once each; a held Return once; a double
  press once, and not at all when its first press selected the row;
- the focus arriving, arrows, typing to find (with a space in the name), a secondary press, the
  chevron, an action button, a drag to reorder and a selection the app sets do not;
- `onSelect` is called as before, and a sidebar without the handler is as before: its Return is the
  window's default button's.

Linux, in the shard's session:

    python3 packages/components/test/sidebar_again.py
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from assistive import Client, assistive  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import chord, key, typed, wait_for  # noqa: E402
from kitapp import App, centre, find, pointer, window_rect  # noqa: E402
from reading import bounds, out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "sidebarAgain.mjs")
# Longer than the time in which two presses are a double press, and than typing to find waits.
APART = 1.2


def rest(a):
    time.sleep(0.3)
    a.inspect.idle(5)


def reset(a):
    # Past the last press's run and the last typed name.
    time.sleep(APART)
    a.inspect.act("do-reset")
    wait_for(lambda: out(a, "log") == "")
    rest(a)


def over(a, id):
    x, y = centre(a, id)
    pointer("move", int(x), int(y))
    time.sleep(0.2)


def click(a, id, button="click"):
    over(a, id)
    pointer(button)
    rest(a)


def logged(a, name, want):
    """The calls since the last reset are these and no others."""
    wait_for(lambda: out(a, "log") == want)
    # A call too many would come in a later frame.
    rest(a)
    check(f"sidebar-again.{name}", out(a, "log") == want, {"want": want, "got": out(a, "log")})


def focus(a, row="sb-projects"):
    """The sidebar has the keyboard, on its selected row, and the log is empty."""
    reset(a)
    click(a, row)
    reset(a)


def held(code, seconds):
    pointer("key", code, "down")
    time.sleep(seconds)
    pointer("key", code, "up")


def by_pointer(a):
    reset(a)
    click(a, "sb-projects")
    logged(a, "pointer.the-selected-row", "again:projects")
    time.sleep(APART)
    click(a, "sb-projects")
    logged(a, "pointer.again-later", "again:projects again:projects")
    reset(a)
    click(a, "sb-home")
    logged(a, "pointer.another-row-is-selected", "select:home")
    time.sleep(APART)
    click(a, "sb-home")
    logged(a, "pointer.then-pressed", "select:home again:home")
    reset(a)
    over(a, "sb-projects")
    pointer("click")
    pointer("click")
    logged(a, "double.on-the-selected-row-once", "again:projects")
    reset(a)
    over(a, "sb-home")
    pointer("click")
    pointer("click")
    logged(a, "double.on-another-row-selects-only", "select:home")
    reset(a)
    click(a, "sb-projects", "rclick")
    opened = wait_for(lambda: find(a.tree(), "places-menu"))
    check("sidebar-again.secondary.had-a-menu", bool(opened), opened)
    # The window under an open menu is not read: the log is, once the menu is closed.
    key("Escape")
    wait_for(lambda: not find(a.tree(), "places-menu"))
    logged(a, "secondary.nothing", "")
    reset(a)
    a.inspect.act("do-home")
    logged(a, "app.selects-nothing-called", "")
    click(a, "sb-home")
    logged(a, "app.its-row-is-the-selected-one", "again:home")


def inside_the_row(a):
    reset(a)
    over(a, "sb-projects")
    click(a, "sb-projects-drop")
    logged(a, "action.nothing", "action:projects:drop")
    reset(a)
    # The selected row's spinner turns, so the window is not waited on while it shows.
    over(a, "sb-downloads")
    pointer("click")
    wait_for(lambda: out(a, "log") == "select:downloads")
    time.sleep(APART)
    over(a, "sb-downloads-sync-busy")
    pointer("click")
    time.sleep(0.8)
    check("sidebar-again.action.a-busy-one-nothing", out(a, "log") == "select:downloads", out(a, "log"))
    reset(a)
    click(a, "sb-documents")
    time.sleep(APART)
    over(a, "sb-documents")
    click(a, "sb-documents-disclosure")
    logged(a, "chevron.nothing", "select:documents expanded")


def dragged(a, name, to_row, dy, want):
    reset(a)
    x, y = centre(a, "sb-projects")
    _, top, _, _ = bounds(a, f"sb-{to_row}")
    ty = int(window_rect(a.p.pid)["y"] + top + dy)
    x, y = int(x), int(y)
    pointer("move", x, y)
    pointer("down")
    for i in range(1, 9):
        pointer("move", x, y + (6 if i == 1 else 0) + (ty - y) * i // 8)
        time.sleep(0.03)
    a.inspect.idle(5)
    pointer("up")
    time.sleep(0.4)
    logged(a, name, want)


def drags(a):
    dragged(a, "drag.moves-and-presses-nothing", "documents", 4, "move:projects>documents")
    dragged(a, "drag.back-to-its-place-nothing", "projects", 20, "")


def by_keys(a):
    for name, k in (("return", "Return"), ("space", "space")):
        focus(a)
        key(k)
        logged(a, f"keys.{name}", "again:projects")
    focus(a)
    held(28, 1.5)
    logged(a, "keys.a-held-return-once", "again:projects")
    # The same hold on an arrow comes again, so the key above was held long enough to.
    focus(a, "sb-projects")
    held(108, 1.5)
    rest(a)
    check("sidebar-again.keys.a-held-key-does-repeat", len(out(a, "log").split()) > 1, out(a, "log"))
    focus(a)
    key("Down")
    key("Up")
    key("End")
    key("End")
    logged(a, "keys.arrows-only-select", "select:downloads select:projects select:more")
    focus(a)
    typed("pro")
    logged(a, "typing.the-selected-row-nothing", "")
    reset(a)
    typed("more 3")
    logged(a, "typing.a-space-in-a-name", "select:more")
    time.sleep(APART)
    key("space")
    logged(a, "typing.a-space-later-presses", "select:more again:more")


def by_focus(a):
    reset(a)
    click(a, "plain-projects")
    reset(a)
    chord("shift", "Tab")
    logged(a, "focus.arriving-nothing", "")
    # The sidebar with the handler has the keyboard by now.
    key("Up")
    # Documents, which the chevron's part closed, is the row above.
    logged(a, "focus.had-arrived", "select:documents")


def without(a):
    reset(a)
    click(a, "plain-projects")
    logged(a, "without.pointer-nothing", "")
    key("Return")
    logged(a, "without.return-is-the-default-buttons", "default")
    reset(a)
    key("space")
    logged(a, "without.space-nothing", "")
    click(a, "plain-home")
    logged(a, "without.another-row-as-before", "plain:home")


def by_assistive(a):
    c = Client(a.p.pid)
    time.sleep(1.0)
    for name, row, want in (("the-selected-row", "Projects", "again:projects"), ("another-row", "Home", "select:home")):
        reset(a)
        node = c.find(row)
        actions = node and c.call(node["path"], "org.a11y.atspi.Action.GetActions")
        done = node and c.call(node["path"], "org.a11y.atspi.Action.DoAction", "0")
        logged(a, f"assistive.{name}", want)
        print(f"  {row}: {actions} {done}", flush=True)


def main():
    if not os.path.exists(BUNDLE):
        check("sidebar-again.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    assistive(True)
    a = App(bundle=BUNDLE, size="560x440", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        for part in (by_pointer, inside_the_row, drags, by_keys, by_focus, without, by_assistive):
            try:
                part(a)
            except Exception as e:  # noqa: BLE001
                check(f"sidebar-again.{part.__name__}", False, {"error": repr(e)[:800]})
                pointer("up")
            finally:
                pointer("key-stop")
    finally:
        a.stop()
        assistive(False)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
