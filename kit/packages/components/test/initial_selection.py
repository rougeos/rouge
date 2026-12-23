#!/usr/bin/env python3
"""A text field that opens with part of its text selected (`initialSelection`, T639), typed into
through the session's keyboard in test/app/initialSelection.tsx and read from each field's value
in the accessibility tree.

  - a rename field focused as it appears, "Book list.txt" with "Book list" selected: typing
    replaces the name and keeps ".txt";
  - reached with Tab, a range that ends inside an emoji sequence takes the whole sequence, one
    that ends before a combining mark takes the mark, an empty range is a caret there, and a
    range past the end runs to the end, and an end of -1 (`lastIndexOf` finding no dot) is the
    text's start;
  - a field rendered again every 100 ms with a new range object keeps the selection the person
    made (End, then typing appends);
  - a field whose text the app gives after it is made selects in that text;
  - a field whose text the app changes after its first focus is not selected again;
  - a field focused by a click on the range's own text takes the click's caret, not the range.

Linux, in the headless session (tests/lib/session.sh). Not run on macOS (no session there for
the behaviour parts): the same steps by hand in the macOS test VM, or in the canvas's entry
"Text input: initial selection".
  python3 initial_selection.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, centre, find, pointer  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, typed  # noqa: E402
from behaviour import walk  # noqa: E402

NAME = "Book list.txt"


def value(a, id):
    """The text of the field `id` (its node or the first inside it that has one)."""
    n = find(a.tree(), id)
    for x in walk(n) if n else []:
        if "value" in x:
            return x["value"]
    return None


def readout(a, id):
    n = find(a.tree(), id)
    label = (n or {}).get("label") or ""
    return label[len(id) + 1:] if label.startswith(f"{id}=") else None


def settled(read, want, timeout=3.0):
    """`read()` once it equals `want`, or its last value at the timeout."""
    end = time.time() + timeout
    while True:
        v = read()
        if v == want or time.time() > end:
            return v
        time.sleep(0.1)


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "initialSelection.mjs"), size="600x900")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)

        # Focused as it appears.
        typed("Notes")
        v = settled(lambda: value(a, "name"), "Notes.txt")
        check("initial-selection.autofocus.replaces-the-name", v == "Notes.txt", v)

        # Reached with Tab, one after the other in tree order.
        cases = [
            ("family", "X", "X trip.txt"),
            ("accent", "Tea", "Tea.txt"),
            ("empty", "X", "BookX list.txt"),
            ("past", "X", "Book X"),
            ("nodot", "X", "XMakefile"),
        ]
        names = {
            "family": "an-emoji-sequence-whole",
            "accent": "a-combining-mark-whole",
            "empty": "an-empty-range-is-a-caret",
            "past": "a-range-past-the-end-is-clamped",
            "nodot": "an-end-of-minus-one-is-the-start",
        }
        for id, text, want in cases:
            key("Tab")
            typed(text)
            v = settled(lambda: value(a, id), want)
            check(f"initial-selection.{id}.{names[id]}", v == want, v)

        # Rendered again every 100 ms: the person's own selection stays.
        key("Tab")
        t0 = readout(a, "out-tick")
        key("End")
        time.sleep(0.8)
        t1 = readout(a, "out-tick")
        typed("X")
        v = settled(lambda: value(a, "rerender"), NAME + "X")
        check("initial-selection.rerender.keeps-the-persons-selection", v == NAME + "X", {"value": v, "renders": [t0, t1]})
        check("initial-selection.rerender.was-rendered-again", t0 is not None and t1 is not None and int(t1) > int(t0), [t0, t1])

        # Its text given by the app after it was made.
        key("Tab")
        typed("Notes")
        v = settled(lambda: value(a, "later"), "Notes.txt")
        check("initial-selection.later.selects-in-the-apps-text", v == "Notes.txt", v)

        # Its text changed by the app (at Return) after its first focus: the range is spent, and
        # the caret is where any new text leaves it, at the end.
        key("Tab")
        key("Return")
        other = settled(lambda: value(a, "replaced"), "Other list.txt")
        typed("X")
        v = settled(lambda: value(a, "replaced"), "Other list.txtX")
        check("initial-selection.replaced.is-not-selected-again", other == "Other list.txt" and v == "Other list.txtX", [other, v])

        # Focused by a click on the range's own text ("Book list", 20 points into the field): the
        # click's caret, inside the name, with nothing replaced.
        x, y = centre(a, "clicked")
        width = find(a.tree(), "clicked")["bounds"][2]
        pointer("move", round(x - width / 2 + 20), round(y))
        time.sleep(0.1)
        pointer("click")
        time.sleep(0.25)
        typed("X")
        v = settled(lambda: value(a, "clicked"), None, timeout=1.0)
        ok = v is not None and v.replace("X", "", 1) == NAME and 0 < v.find("X") < len("Book list")
        check("initial-selection.clicked.the-clicks-caret-wins", ok, v)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
