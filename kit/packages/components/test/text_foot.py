#!/usr/bin/env python3
"""A press under the last line of a text goes to the end of the text, wherever it is along the line
(T901; kit/docs/caret.md, "A press under the text"), in test/app/textFoot.tsx:

- in the empty foot of a text area, at its left, under the last line's letters and at its right; with a line break at the end of
  the text, on the empty last line; right to left; and in the padding under a text that fills its area;
- a drag from the foot up to the text's start, and one from the start down into the foot, take the
  whole text; a double click in the foot takes the last word;
- a press on the last line itself still goes to the pointer's place.

Each case presses with the pointer, types one letter and reads the text: the letter is where the
caret was, or in the place of what was selected.

Linux, in the shard's session:

    python3 packages/components/test/text_foot.py
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import typed, wait_for  # noqa: E402
from behaviour import node, out  # noqa: E402
from caret_height import line_boxes  # noqa: E402
from kitapp import App, pointer, window_rect  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "textFoot.mjs")
LINES = {"two": 6, "blank": 6, "rtl": 6, "full": 2}
FIRST = {"two": "First line|last one", "blank": "First line|last one|",
         "rtl": "\u05e9\u05dc\u05d5\u05dd \u05e2\u05d5\u05dc\u05dd|\u05d0\u05d7\u05d3 \u05e9\u05ea\u05d9\u05d9\u05dd", "full": "First line|last one"}
APART_S = 0.6  # longer than the time of a double click


def main():
    if not os.path.exists(BUNDLE):
        check("text-foot.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    a = App(bundle=BUNDLE, size="900x360", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()

        def place(id, along, row):
            """A point of area `id`, on the display: `along` its width (0 to 1, kept inside its padding's edge), on
            line `row`, or under its lines in the padding (`foot`)."""
            x, y, w, h = node(a, id)["bounds"]
            window = window_rect(a.p.pid)
            top, bottom = line_boxes("regular", LINES[id], False, h, 1)[row if row != "foot" else -1]
            at = y + (top + bottom) / 2 if row != "foot" else y + (bottom + h) / 2
            return round(window["x"] + x + 5 + along * (w - 10)), round(window["y"] + at)

        def case(name, id, want, *steps):
            a.inspect.act("do-reset")
            wait_for(lambda: out(a, id) == FIRST[id])
            time.sleep(APART_S)
            for verb, *point in steps:
                if point:
                    pointer("move", *place(id, *point))
                if verb != "move":
                    pointer(verb)
            time.sleep(0.25)
            typed("x")
            wait_for(lambda: out(a, id) not in (FIRST[id], None))
            got = out(a, id)
            check(f"text-foot.{name}", got == want, {"text": got, "expect": want})

        two, end = FIRST["two"], FIRST["two"] + "x"
        for where, along in (("left", 0), ("inside", 0.12), ("right", 1)):
            case(f"press.{where}", "two", end, ("click", along, 4))
        case("press.just-under", "two", end, ("click", 0, 2))
        case("press.padding", "full", end, ("click", 0, "foot"))
        case("press.blank-last-line", "blank", FIRST["blank"] + "x", ("click", 0.3, 4))
        for where, along in (("left", 0), ("right", 1)):
            case(f"press.right-to-left.{where}", "rtl", FIRST["rtl"] + "x", ("click", along, 4))
        case("press.on-the-last-line", "two", two.replace("last", "xlast"), ("click", 0, 1))
        case("drag.up-from-the-foot", "two", "x", ("down", 0, 4), ("move", 0, 2), ("up", 0, 0))
        case("drag.down-to-the-foot", "two", "x", ("down", 0, 0), ("move", 0, 2), ("up", 0, 4))
        case("double-click", "two", "First line|last x", ("click", 0, 4), ("click",))
    finally:
        a.stop()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
