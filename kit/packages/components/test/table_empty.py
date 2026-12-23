#!/usr/bin/env python3
"""What a table with no rows shows in the place of its text (`emptyContent`, src/table.tsx): a
message and a button, in the table of test/app/tableEmpty.tsx.

- the header, its columns' widths and the table stay where they are as the table goes between rows,
  a fault, no matches and its plain text; the content is centered under the header;
- Tab goes from the table to the button, and Space, which a table takes while it has rows, presses it;
- a button that has the focus gives it to the table as it goes, whatever comes next: a message with
  no button, a text, rows; and as it is disabled. The arrows then work at once;
- the focus elsewhere in the window stays there as the content comes and goes;
- a table without `emptyContent` shows its text.

Linux, in the shard's session:

    python3 packages/components/test/table_empty.py
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import click, key  # noqa: E402
from behaviour import focused, node, out  # noqa: E402
from kitapp import App, find  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "tableEmpty.mjs")
FRAME = ["v", "v-header", "v-h-name", "v-h-size"]


def settle(a):
    a.inspect.idle(5)
    time.sleep(0.3)


def show(a, state):
    """Puts the table in a state without input: the focus stays where it is."""
    a.inspect.act(f"do-{state}")
    settle(a)


def boxes(a):
    return {i: node(a, i)["bounds"] for i in FRAME}


def texts(a):
    return {i: bool(find(a.tree(), i)) for i in ("message", "again", "clear", "v-empty", "v-r0")}


def to_button(a, id):
    """The keyboard's way: from the table to its button."""
    a.inspect.act("v", "focus")
    settle(a)
    key("Tab")
    settle(a)
    return id in focused(a)


def main():
    if not os.path.exists(BUNDLE):
        check("table-empty.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    a = App(bundle=BUNDLE, size="760x420", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        settle(a)
        at_rows = boxes(a)

        # What is shown, and what does not move.
        want = {"fault": ("message", "again"), "opening": ("message",), "noMatches": ("message", "clear"), "openingText": ("v-empty",), "none": ("v-empty",), "rows": ("v-r0",)}
        for state, ids in want.items():
            show(a, state)
            seen = texts(a)
            check(f"table-empty.shows.{state}", {i for i, on in seen.items() if on} == set(ids), seen)
            check(f"table-empty.header-stays.{state}", boxes(a) == at_rows, {"rows": at_rows, state: boxes(a)})
        show(a, "fault")
        t, h, m, b = (node(a, i)["bounds"] for i in ("v", "v-header", "message", "again"))
        top, bottom = h[1] + h[3], t[1] + t[3]
        off = [round(b[0] + b[2] / 2 - (t[0] + t[2] / 2), 2), round((m[1] + b[1] + b[3]) / 2 - (top + bottom) / 2, 2)]
        check("table-empty.centered", max(map(abs, off)) <= 1, {"off": off})

        # The keyboard: Tab to the button, Space presses it, and what comes next has no button.
        check("table-empty.tab-reaches-button", to_button(a, "again"), focused(a))
        key("space")
        settle(a)
        check("table-empty.space-presses", out(a, "tries") == "1" and texts(a)["message"] and not texts(a)["again"], [out(a, "tries"), texts(a)])
        check("table-empty.focus-to-table.message", focused(a) == ["v"], focused(a))
        show(a, "rows")
        check("table-empty.focus-stays.rows-arrive", focused(a) == ["v"], focused(a))
        key("Down")
        settle(a)
        check("table-empty.arrows-after-retry", out(a, "selected") == "r0", out(a, "selected"))

        # A second fault does not take the focus from the table.
        show(a, "fault")
        check("table-empty.fault-leaves-focus", focused(a) == ["v"], focused(a))

        # The button goes for a text, for rows, and stays but is disabled.
        for name, state in (("text", "openingText"), ("rows", "rows"), ("disabled", "busy")):
            show(a, "fault")
            there = to_button(a, "again")
            show(a, state)
            check(f"table-empty.focus-to-table.{name}", there and focused(a) == ["v"], [there, focused(a)])

        # Clear Search, by the pointer: the rows are back and take the arrows.
        show(a, "noMatches")
        click(a, "clear")
        settle(a)
        check("table-empty.clear-by-pointer", texts(a)["v-r0"] and "clear" not in focused(a), [texts(a), focused(a)])

        # Someone who is elsewhere stays there.
        for state in ("fault", "opening", "rows", "noMatches", "rows"):
            a.inspect.act("do-none", "focus")
            settle(a)
            show(a, state)
            check(f"table-empty.elsewhere-stays.{state}", focused(a) == ["do-none"], focused(a))
        # Also one who was on the button and left it.
        show(a, "fault")
        there = to_button(a, "again")
        a.inspect.act("do-none", "focus")
        settle(a)
        show(a, "rows")
        check("table-empty.left-button-stays-left", there and focused(a) == ["do-none"], [there, focused(a)])
    finally:
        a.stop()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
