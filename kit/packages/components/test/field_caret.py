#!/usr/bin/env python3
"""Where a field's caret is, told to the app and given back (T791; crates/backend-rune/src/caret.rs),
in test/app/fieldCaret.tsx, with the session's own keyboard and pointer:

- nothing is told as the fields appear;
- typing, the arrows, Shift with an arrow, a press, Select All and undo each tell the caret or the
  selection, in the units `initialSelection` takes (an emoji is two), `start` never after `end`;
- the text of an edit is told before its caret;
- a secure field tells nothing and answers nothing; a field without the keyboard still answers;
- a long text opens at the offset it is given, in its first frame, and tells how it scrolls;
- another document and back: the text is where it was, and the keyboard goes on at its caret.

Linux, in the shard's session:

    python3 packages/components/test/field_caret.py
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, click, failures, key, node, out, typed, wait_for  # noqa: E402
from kitapp import App, centre, pointer  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "fieldCaret.mjs")
# The caret before "Line 21": twenty lines and their line breaks (test/app/fieldCaret.tsx).
AT = sum(len(f"Line {i} of the text") + 1 for i in range(1, 21))


def says(a, name, want):
    wait_for(lambda: out(a, name) == want)
    return out(a, name)


def scrolled(a):
    """How far the long text is scrolled, from where it is drawn."""
    return round(node(a, "body/box")["bounds"][1] - node(a, "body")["bounds"][1])


def main():
    if not os.path.exists(BUNDLE):
        check("field-caret.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    a = App(bundle=BUNDLE, size="600x620", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        start = {k: out(a, k) for k in ("name", "told", "secret", "selection", "offset")}
        check("field-caret.nothing-told-at-the-start", start == {"name": "none", "told": "0", "secret": "none", "selection": f"{AT}-{AT}", "offset": "300"}, start)
        check("field-caret.body.opens-at-its-offset", abs(scrolled(a) - 300) <= 1, {"scrolled": scrolled(a)})

        # A field opens with its caret at the end of its text: Home first, so that End moves it.
        click(a, "name")
        key("Home")
        got = says(a, "name", "0-0")
        check("field-caret.home", got == "0-0", got)
        key("End")
        got = says(a, "name", "9-9")
        check("field-caret.end", got == "9-9", got)
        typed("ab")
        got = says(a, "name", "11-11")
        check("field-caret.typing", got == "11-11", {"caret": got, "value": node(a, "name").get("value")})
        check("field-caret.the-text-is-told-first", (out(a, "order") or "").endswith("ts"), out(a, "order"))
        key("Left")
        got = says(a, "name", "10-10")
        check("field-caret.left", got == "10-10", got)
        key("shift+Home")
        got = says(a, "name", "0-10")
        check("field-caret.a-selection-made-backwards-is-in-order", got == "0-10", got)
        key("ctrl+a")
        got = says(a, "name", "0-11")
        check("field-caret.select-all", got == "0-11", got)
        key("End", "ctrl+z")
        got = says(a, "name", "9-9")
        check("field-caret.undo", node(a, "name").get("value") == "Book list" and got == "9-9", {"caret": got, "value": node(a, "name").get("value")})
        typed("\U0001F44D")
        got = says(a, "name", "11-11")
        check("field-caret.an-emoji-is-two", got == "11-11", got)
        cx, cy = centre(a, "name")
        pointer("move", int(cx - node(a, "name")["bounds"][2] / 2 + 1), int(cy))
        pointer("click")
        got = says(a, "name", "0-0")
        check("field-caret.a-press", got == "0-0", got)
        told = out(a, "told")
        time.sleep(1.5)
        check("field-caret.at-rest-nothing-is-told", out(a, "told") == told, {"before": told, "after": out(a, "told")})

        click(a, "secret")
        typed("hush")
        click(a, "do-ask")
        got = says(a, "asked", f"0-0 none {AT}-{AT}")
        check("field-caret.asked-by-code", got == f"0-0 none {AT}-{AT}", got)
        check("field-caret.a-secure-field-tells-nothing", out(a, "secret") == "none", out(a, "secret"))

        # The person scrolls a little and puts the caret in a line in view.
        x, y = centre(a, "body/box")
        pointer("move", int(x), int(y))
        pointer("scroll", 60)
        time.sleep(1.0)
        moved = scrolled(a)
        check("field-caret.body.tells-how-it-scrolls", moved > 320 and says(a, "offset", str(moved)) == str(moved), {"scrolled": moved, "told": out(a, "offset")})
        pointer("click")
        key("Home")
        time.sleep(0.3)
        kept, place = out(a, "selection"), scrolled(a)
        a.inspect.act("do-switch")
        other = (says(a, "document", "b"), out(a, "selection"), scrolled(a))
        check("field-caret.another-document-has-its-own", other == ("b", "0-0", 0), other)
        a.inspect.act("do-switch")
        says(a, "document", "a")
        a.inspect.idle(3)
        check("field-caret.back.where-it-was", scrolled(a) == place and out(a, "selection") == kept, {"scrolled": scrolled(a), "was": place, "selection": out(a, "selection"), "kept": kept})
        a.inspect.act("do-focus")
        time.sleep(0.3)
        typed("X")
        at = int(kept.split("-")[0])
        value = wait_for(lambda: "X" in (node(a, "body").get("value") or "") and node(a, "body")["value"]) or ""
        check("field-caret.back.the-keyboard-goes-on-at-its-caret", value[at:at + 1] == "X" and scrolled(a) == place, {"X_at": value.find("X"), "want": at, "scrolled": scrolled(a), "was": place})
        a.inspect.act("do-top")
        got = wait_for(lambda: scrolled(a) == 0)
        check("field-caret.body.scrolled-by-code", got, {"scrolled": scrolled(a), "told": out(a, "offset")})
    finally:
        a.stop()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
