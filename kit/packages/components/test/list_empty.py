#!/usr/bin/env python3
"""A list and an icon grid with no items and `emptyContent` (T2440), in app/listEmpty.tsx. Linux, in
the headless session. Each line is judged for both, `l` the list and `g` the grid.

- `empty-views.shows`: the content is shown in each state that has one, the text "No Items" in the
  one without, the items in theirs; the content is inside the control's room.
- `empty-views.tab`: Tab goes from the control to its button, Space presses it.
- `empty-views.focus-to-view`: the button goes, or is disabled: the control has the focus.
- `empty-views.arrows`: with the items back, an arrow selects the first.
- `empty-views.clear`: Clear Search by the pointer brings the items back and the button is gone.
- `empty-views.elsewhere`: one who is somewhere else stays there.
- `empty-views.read`: assistive technology reads the button and the title inside each control.

    python3 list_empty.py

Exit status: the number of failures."""
import os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from description import linux_reader, until  # noqa: E402
from driving import click, key  # noqa: E402
from reading import focused, out  # noqa: E402
from kitapp import App, find  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "listEmpty.mjs")


def settle(a):
    a.inspect.idle(5)
    time.sleep(0.3)


def show(a, state):
    """Puts both in a state without input: the focus stays where it is."""
    a.inspect.act(f"do-{state}")
    settle(a)


def there(a, id):
    return bool(find(a.tree(), id))


def seen(a, v):
    return {i for i in ("state", "again", "clear", "empty", "r0") if there(a, f"{v}-{i}")}


def box(a, id):
    return (a.inspect.drawn(id) or {}).get("bounds")


def to_button(a, v, id):
    """The keyboard's way: from the control to its button."""
    a.inspect.act(v, "focus")
    settle(a)
    key("Tab")
    settle(a)
    return f"{v}-{id}" in focused(a)


def view(a, v):
    want = {"fault": {"state", "again"}, "noMatches": {"state", "clear"}, "none": {"empty"}, "items": {"r0"}}
    got = {}
    for state in want:
        show(a, state)
        got[state] = seen(a, v)
    show(a, "fault")
    (x, y, w, h), (bx, by, bw, bh) = box(a, v), box(a, f"{v}-again")
    held = bx >= x and by >= y and bx + bw <= x + w and by + bh <= y + h
    check(f"empty-views.shows.{v}", got == want and held, {"got": {k: sorted(s) for k, s in got.items()}, "view": [x, y, w, h], "button": [bx, by, bw, bh]})

    before = int(out(a, "tries"))
    reached = to_button(a, v, "again")
    key("space")
    settle(a)
    check(f"empty-views.tab.{v}", reached and int(out(a, "tries")) == before + 1, [reached, out(a, "tries")])
    check(f"empty-views.focus-to-view.gone.{v}", focused(a) == [v], focused(a))
    show(a, "items")
    key("Down")
    settle(a)
    check(f"empty-views.arrows.{v}", focused(a) == [v] and out(a, v) == "r0", [focused(a), out(a, v)])

    show(a, "fault")
    reached = to_button(a, v, "again")
    show(a, "busy")
    check(f"empty-views.focus-to-view.disabled.{v}", reached and focused(a) == [v], [reached, focused(a)])

    show(a, "noMatches")
    click(a, f"{v}-clear")
    settle(a)
    check(f"empty-views.clear.{v}", there(a, f"{v}-r0") and not there(a, f"{v}-clear"), sorted(seen(a, v)))

    a.inspect.act("do-none", "focus")
    settle(a)
    stayed = []
    for state in ("fault", "busy", "items"):
        show(a, state)
        stayed.append(focused(a) == ["do-none"])
    check(f"empty-views.elsewhere.{v}", all(stayed), [stayed, focused(a)])


def main():
    if not os.path.exists(BUNDLE):
        check("empty-views.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    session = os.path.join(KIT, "tests", "lib", "session.sh")
    subprocess.run([session, "assistive", "on"], check=True, capture_output=True, timeout=10)
    a = None
    try:
        a = App(bundle=BUNDLE, size="760x420", cwd=KIT)
        a.wait_first_frame(30)
        a.wait_sockets()
        settle(a)
        for v in ("l", "g"):
            try:
                view(a, v)
            except Exception as e:
                check(f"empty-views.broken.{v}", False, repr(e))
        show(a, "noMatches")
        read = until(linux_reader(a.p.pid), lambda s: sum(e.name == "Clear Search" for e in s) >= 2)
        names = [e.name for e in read]
        check("empty-views.read", names.count("Clear Search") == 2 and names.count("No Matching Items") >= 2
              and "Files" in names and "Icons" in names, names[:40])
    finally:
        if a:
            a.stop()
        subprocess.run([session, "assistive", "off"], capture_output=True, timeout=10)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
