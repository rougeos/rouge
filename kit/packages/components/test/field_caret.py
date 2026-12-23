#!/usr/bin/env python3
"""Where a field's caret is, told to the app and given back (T791; crates/backend-rune/src/caret.rs),
in test/app/fieldCaret.tsx, with the session's own keyboard and pointer:

- nothing is told as the fields appear;
- typing, the arrows, Shift with an arrow, a press, Select All and undo each tell the caret or the
  selection, in the units `initialSelection` takes (an emoji is two), `start` never after `end`;
- the text of an edit is told before its caret;
- a secure field tells nothing and answers nothing; a field without the keyboard still answers;
- a long text opens at the offset it is given, in its first frame, and tells how it scrolls;
- another document and back: the text is where it was, and the keyboard goes on at its caret;
- the caret's place in the window: inside its field, at the end of a selection that moves, and of a
  line scrolled out of its box; none for a secure field (T873);
- a text put at the caret by code: over the selection, told as typing is, undone in one step,
  without the keyboard too, on one line in a one-line field, and not in a disabled or a secure one;
  while the session's input method composes, it waits and goes in after the composed text (T873).

Linux, in the shard's session:

    python3 packages/components/test/field_caret.py
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from behaviour import node, out  # noqa: E402
from kitapp import App, centre, pointer, send_input  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "fieldCaret.mjs")
# The caret before "Line 21": twenty lines and their line breaks (test/app/fieldCaret.tsx).
AT = sum(len(f"Line {i} of the text") + 1 for i in range(1, 21))


def says(a, name, want):
    wait_for(lambda: out(a, name) == want)
    return out(a, name)


def scrolled(a):
    """How far the long text is scrolled, from where it is drawn."""
    return round(node(a, "body/box")["bounds"][1] - node(a, "body")["bounds"][1])


def places(a):
    """Where the carets of the one-line field, the secure one and the long text are: `[x, y, w, h]`
    in the window, or None."""
    a.inspect.act("do-places")
    time.sleep(0.2)
    return [None if r == "none" else [float(n) for n in r.split(",")] for r in (out(a, "rects") or "").split()]


def main():
    if not os.path.exists(BUNDLE):
        check("field-caret.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    a = App(bundle=BUNDLE, size="600x720", n=0, painter="cpu", cwd=KIT)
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

        # Where the carets are in the window (T873). The long text's is scrolled out of its box, and
        # it has not the keyboard: its place is still that of its line.
        click(a, "name")
        key("ctrl+a")
        typed("ab")
        key("Home")
        time.sleep(0.2)
        first, secret, body = places(a)
        x, y, w, h = node(a, "name")["bounds"]
        check("field-caret.place.in-its-field", bool(first) and x <= first[0] <= x + 12 and y <= first[1] and first[1] + first[3] <= y + h and first[3] >= 10, {"caret": first, "field": [x, y, w, h]})
        check("field-caret.place.none-for-a-secure-field", secret is None, secret)
        line = (node(a, "body").get("value") or "")[:int(out(a, "selection").split("-")[0])].count("\n")
        box, text = node(a, "body/box")["bounds"], node(a, "body")["bounds"]
        check("field-caret.place.of-a-line-scrolled-out", bool(body) and line > 10 and abs(body[1] - text[1] - 20 * line) <= 3 and body[1] > box[1] + box[3], {"caret": body, "line": line, "box": box, "text": text})
        key("End")
        time.sleep(0.2)
        last = places(a)[0]
        check("field-caret.place.follows-the-caret", bool(last) and last[0] > first[0] + 8 and last[1] == first[1], {"was": first, "now": last})
        key("shift+Home")
        time.sleep(0.2)
        got = places(a)[0]
        check("field-caret.place.is-the-end-that-moves", got == first, {"now": got, "want": first})

        # Text put at the caret by code, as a paste.
        value = lambda id="name": node(a, id).get("value")
        key("End", "Left")
        a.inspect.act("do-insert")
        wait_for(lambda: value() == "a\U0001F44Db")
        got = says(a, "name", "3-3")
        check("field-caret.insert.at-the-caret", value() == "a\U0001F44Db" and got == "3-3", {"value": value(), "caret": got})
        check("field-caret.insert.told-as-typing", (out(a, "order") or "").endswith("ts"), out(a, "order"))
        typed("c")
        wait_for(lambda: value() == "a\U0001F44Dcb")
        after = value()
        key("ctrl+z")
        key("ctrl+z")
        wait_for(lambda: value() == "ab")
        check("field-caret.insert.typing-goes-on-and-one-undo-takes-it", after == "a\U0001F44Dcb" and value() == "ab", {"typed after": after, "undone": value()})
        key("ctrl+a")
        a.inspect.act("do-insert")
        wait_for(lambda: value() == "\U0001F44D")
        check("field-caret.insert.over-a-selection", value() == "\U0001F44D", value())
        a.inspect.act("do-insert-lines")
        wait_for(lambda: value() == "\U0001F44Da b")
        check("field-caret.insert.one-line-stays-one-line", value() == "\U0001F44Da b", value())
        before, at = value("body"), int(out(a, "selection").split("-")[0])
        a.inspect.act("do-insert-body")
        want = before[:at] + "x\ny" + before[at:]
        wait_for(lambda: value("body") == want)
        got = says(a, "selection", f"{at + 3}-{at + 3}")
        typed("d")
        wait_for(lambda: value() == "\U0001F44Da bd")
        check("field-caret.insert.without-the-keyboard", value("body") == want and got == f"{at + 3}-{at + 3}" and value() == "\U0001F44Da bd", {"caret": got, "want": at + 3, "same text": value("body") == want, "the keyboard's field": value()})
        a.inspect.act("do-insert-off")
        time.sleep(0.3)
        check("field-caret.insert.not-in-a-disabled-field", value("off") == "Off", value("off"))
        a.inspect.act("do-insert-secret")
        time.sleep(0.3)
        check("field-caret.insert.not-in-a-secure-field", out(a, "secret-length") == "4", {"typed": 4, "now": out(a, "secret-length")})

        # The input method first, so that the compositor activates it as the field takes the focus.
        send_input("ime-start\n")
        time.sleep(0.3)
        click(a, "secret")
        click(a, "name")
        key("ctrl+a")
        typed("ab")
        key("Left")
        wait_for(lambda: value() == "ab")
        a.inspect.act("do-insert-later")
        send_input("preedit e\n")
        waited = says(a, "inserted", "1")
        time.sleep(0.3)
        during = value()
        send_input("ime \u00e9\n")
        wait_for(lambda: value() == "a\u00e9\U0001F44Db")
        check("field-caret.insert.waits-for-a-composition", waited == "1" and during == "ab" and value() == "a\u00e9\U0001F44Db", {"during": during, "after": value()})
        send_input("ime-stop\n")
    finally:
        a.stop()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
