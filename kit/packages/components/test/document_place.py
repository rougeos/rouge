#!/usr/bin/env python3
"""A document opens where the person left it (T791; documentEditor.tsx `place` and `onPlaceChange`,
crates/backend-rune/src/place.rs), in test/app/documentPlace.tsx, with the session's own keyboard
and pointer:

- nothing is told as a document opens, and one without a place is at its start;
- the caret, a selection and a scroll away from the caret are told, and a document has them again
  after another one, in the first frame that draws it, also after switching to and fro at once;
- the keyboard goes on at the caret; a document without a place starts at its start even after a
  scrolled one, and takes what is typed there;
- a move told to the app just before the app is ended, and the next start has it;
- at another width the same line is at the top; a text that lost its end shows its new end; a place
  inside a character is put right; emoji and right-to-left lines hold;
- a selection the app makes after opening wins.

On macOS only what needs no keys and no pointer is run: the places at a start, at another size
and in a shorter text, and the first frame.

    python3 packages/components/test/document_place.py
"""
import json, os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from reading import node, out  # noqa: E402
from kitapp import App, centre, pointer  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "documentPlace.mjs")
FILE = os.path.join(tempfile.mkdtemp(), "places.json")
# Past what a place waits to be told (documentEditor.tsx, QUIET).
TOLD = 1.0


def saved(name=None):
    try:
        all = json.load(open(FILE))
    except FileNotFoundError:
        all = {}
    return all if name is None else all.get(name, {})


def scrolled(a):
    return round(node(a, "doc/box")["bounds"][1] - node(a, "doc")["bounds"][1], 1)


def at_rest(a):
    a.inspect.idle(5)
    time.sleep(0.3)


def show(a, name):
    a.action(f"do-{name}")
    wait_for(lambda: out(a, "open") == name)
    at_rest(a)


def asked(a):
    a.action("do-ask")
    time.sleep(0.3)
    got = out(a, "asked")
    return None if got in (None, "none") else json.loads(got)


def selection(a):
    got = asked(a) or {}
    return {"start": got.get("start"), "end": got.get("end")}


def wheel(a, by):
    x, y = centre(a, "doc/box")
    pointer("move", int(x), int(y))
    pointer("scroll", by)
    time.sleep(0.8)


def off_top(a):
    """Points from the editor's top edge to the middle of the caret's line."""
    rect = (asked(a) or {}).get("rect")
    return rect and round(rect[1] + rect[3] / 2 - node(a, "doc/box")["bounds"][1], 1)


def utf16(s):
    return len(s.encode("utf-16-le")) // 2


def start(n, size="640x600", env=None):
    a = App(bundle=BUNDLE, size=size, n=n, painter="shipped" if sys.platform == "darwin" else "cpu", cwd=KIT,
            env={"PLACES": FILE, "KIT_WATCH_DRAWN": "pane,doc", **(env or {})})
    a.wait_first_frame(30)
    a.wait_sockets()
    at_rest(a)
    return a


def frames(a, name):
    """How far the editor is scrolled in each frame drawn as document `name` is opened."""
    a.inspect.call("lists", record=True)
    show(a, name)
    drawn = [f["nodes"] for f in a.inspect.call("lists", record=False)["drawn"]]
    # The editor fills its pane: how far the text is above the pane's top.
    return [round(f["pane"]["rect"][1] - f["doc"]["rect"][1], 1) for f in drawn if "doc" in f and "pane" in f]


def first_run():
    a = start(0)
    try:
        time.sleep(TOLD)
        check("document-place.opens.at-the-start-and-tells-nothing", scrolled(a) == 0 and saved() == {}, {"scrolled": scrolled(a), "saved": saved()})
        click(a, "doc/box")
        key("Home")
        time.sleep(TOLD)
        caret = selection(a)
        check("document-place.caret.is-told", caret["start"] > 0 and saved("long").get("selection") == caret, {"asked": caret, "saved": saved("long")})
        key("shift+End")
        time.sleep(TOLD)
        chosen = selection(a)
        check("document-place.selection.is-told", chosen["end"] > chosen["start"] and saved("long").get("selection") == chosen, {"asked": chosen, "saved": saved("long")})
        wheel(a, 700)
        time.sleep(TOLD)
        place, long_at = saved("long"), scrolled(a)
        check("document-place.scroll.is-told", long_at > 400 and bool(place.get("top")) and place.get("selection") == chosen, {"scrolled": long_at, "saved": place})

        show(a, "mixed")
        time.sleep(TOLD)
        check("document-place.another.starts-at-its-start", scrolled(a) == 0 and saved("mixed") == {}, {"scrolled": scrolled(a), "saved": saved("mixed")})
        click(a, "doc/box")
        key("Down", "Down", "Home", "shift+Right", "shift+Right", "shift+Right", "shift+Right", "shift+Right", "shift+Right")
        wheel(a, 500)
        time.sleep(TOLD)
        other, mixed_at = saved("mixed"), scrolled(a)

        got = frames(a, "long")
        check("document-place.back.where-it-was", abs(scrolled(a) - long_at) <= 1 and selection(a) == chosen, {"scrolled": scrolled(a), "was": long_at, "selection": selection(a), "was chosen": chosen})
        first = next((i for i, f in enumerate(got) if abs(f - long_at) <= 1), None)
        ok = first is not None and all(abs(f - mixed_at) <= 1 for f in got[:first]) and all(abs(f - long_at) <= 1 for f in got[first:])
        check("document-place.back.first-frame", ok, {"frames": got[:6], "want": long_at, "before": mixed_at})

        for name in ("mixed", "long", "mixed", "long", "mixed", "long"):
            a.action(f"do-{name}")
        at_rest(a)
        time.sleep(TOLD)
        kept = (saved("long"), saved("mixed"))
        check("document-place.to-and-fro.each-keeps-its-own", kept == (place, other) and abs(scrolled(a) - long_at) <= 1, {"long": kept[0], "was": place, "mixed": kept[1], "mixed was": other, "scrolled": scrolled(a)})
        show(a, "mixed")
        check("document-place.back.emoji-and-right-to-left", abs(scrolled(a) - mixed_at) <= 1 and selection(a) == other.get("selection"), {"scrolled": scrolled(a), "was": mixed_at, "selection": selection(a), "was chosen": other})

        show(a, "fresh")
        a.action("do-focus")
        time.sleep(0.3)
        typed("Hi")
        wait_for(lambda: node(a, "doc").get("value") == "Hi")
        check("document-place.new.starts-at-its-start", scrolled(a) == 0 and node(a, "doc").get("value") == "Hi", {"scrolled": scrolled(a), "value": node(a, "doc").get("value")})

        show(a, "long")
        a.action("do-focus")
        time.sleep(0.3)
        typed("X")
        value = wait_for(lambda: "X" in (node(a, "doc").get("value") or "") and node(a, "doc")["value"]) or ""
        check("document-place.back.the-keyboard-goes-on-at-its-caret", value.find("X") == chosen["start"], {"at": value.find("X"), "want": chosen["start"]})
        key("ctrl+z")

        # Ended less than the quiet time after a move.
        wheel(a, 300)
        time.sleep(TOLD)
        before = saved("long")
        click(a, "doc/box")
        key("Home")
        caret = selection(a)
        key("Right")
    finally:
        a.stop()
    want = {"start": caret["start"] + 1, "end": caret["start"] + 1}
    check("document-place.ended.the-last-move-is-kept", saved("long").get("selection") == want, {"saved": saved("long"), "want": want, "before": before})
    return saved("long"), saved("mixed")


def second_run(long, mixed):
    a = start(1)
    try:
        time.sleep(TOLD)
        check("document-place.restart.opens-there", scrolled(a) > 400 and saved("long") == long and selection(a) == long.get("selection"), {"scrolled": scrolled(a), "selection": selection(a), "saved": long})
        a.action("do-all")
        time.sleep(TOLD)
        all_of = selection(a)
        check("document-place.a-selection-the-app-makes-wins", all_of["start"] == 0 and saved("long").get("selection") == all_of and all_of != long.get("selection"), {"selection": all_of, "saved": saved("long")})
    finally:
        a.stop()


def line_at_top(n, name, text, at, size, label, env=None):
    """Opens `name` with `at` at the top, half its line above the edge, and the caret on it."""
    json.dump({name: {"selection": {"start": at, "end": at}, "top": {"at": at, "into": 0.5}}}, open(FILE, "w"))
    a = start(n, size, env)
    try:
        if name != "long":
            show(a, name)
        got = off_top(a)
        check(label, got is not None and -4 <= got <= 4, {"middle of the line from the top": got, "scrolled": scrolled(a)})
        return a
    except BaseException:
        a.stop()
        raise


def other_runs():
    long = "\n".join(["Long one"] + [f"Paragraph {i + 1}" for i in range(60)])
    # The offset of "Paragraph 29" in the app's own text, long paragraphs before it.
    paragraphs = [f"Paragraph {i + 1}, a long one that goes on over more than one line at any width the editor has here, so that another width breaks it in other places than this one does."
                  if i % 4 == 3 else f"Paragraph {i + 1}" for i in range(60)]
    at = utf16("\n".join(["Long one"] + paragraphs[:28])) + 1
    a = line_at_top(2, "long", long, at, "640x600", "document-place.restart.the-line-is-at-the-top")
    a.stop()
    a = line_at_top(3, "long", long, at, "440x480", "document-place.another-size.the-same-line-is-at-the-top")
    try:
        # A width that changes under the person moves what is at the top: that is what comes back.
        before = saved("long")
        a.action("do-narrow")
        at_rest(a)
        time.sleep(TOLD)
        narrow, there = saved("long"), scrolled(a)
        show(a, "fresh")
        show(a, "long")
        check("document-place.another-width.what-shows-is-kept-and-comes-back", narrow.get("top") not in (None, before.get("top")) and saved("long") == narrow and abs(scrolled(a) - there) <= 2, {"before": before, "narrow": narrow, "scrolled": scrolled(a), "was": there})
    finally:
        a.stop()

    # Two documents with places, gone between: every frame is at one place or the other, none at a top.
    json.dump({"long": {"selection": {"start": 0, "end": 0}, "top": {"at": at, "into": 0.5}},
               "mixed": {"selection": {"start": 0, "end": 0}, "top": {"at": 600, "into": 0.5}}}, open(FILE, "w"))
    a = start(7)
    try:
        there = scrolled(a)
        show(a, "mixed")
        other = scrolled(a)
        got = frames(a, "long")
        first = next((i for i, f in enumerate(got) if abs(f - there) <= 1), None)
        ok = there > 400 and other > 100 and abs(other - there) > 2 and first is not None and all(abs(f - other) <= 1 for f in got[:first]) and all(abs(f - there) <= 1 for f in got[first:])
        check("document-place.first-frame-of-a-place", ok, {"frames": got[:6], "want": there, "before": other})
    finally:
        a.stop()

    # A right-to-left line, and a place inside its face, which is two units.
    lines = ["Mixed one"] + [[f"Line {i + 1} with a face \U0001F600 and a family \U0001F468\u200D\U0001F469\u200D\U0001F467 in it",
                              f"\u05E9\u05D5\u05E8\u05D4 {i + 1} \u05E9\u05DC \u05D8\u05E7\u05E1\u05D8 \u05D1\u05E2\u05D1\u05E8\u05D9\u05EA \U0001F600",
                              f"- [ ] \u0645\u0647\u0645\u0629 {i + 1}"][i % 3] for i in range(60)]
    rtl = utf16("\n".join(lines[:29])) + 1
    a = line_at_top(4, "mixed", "", rtl, "640x600", "document-place.right-to-left.the-line-is-at-the-top")
    a.stop()
    face = utf16("\n".join(lines[:28])) + 1 + utf16(lines[28].split("\U0001F600")[0]) + 1
    a = line_at_top(5, "mixed", "", face, "640x600", "document-place.inside-a-character.the-line-is-at-the-top")
    try:
        got = selection(a)
        check("document-place.inside-a-character.the-caret-is-before-it", got == {"start": face - 1, "end": face - 1}, {"got": got, "want": face - 1})
    finally:
        a.stop()

    json.dump({"long": {"selection": {"start": 90000, "end": 90010}, "top": {"at": 90000, "into": 0.5}}}, open(FILE, "w"))
    a = start(6, env={"SHORT": "1"})
    try:
        value = node(a, "doc").get("value") or ""
        below = node(a, "doc")["bounds"][3] - node(a, "doc/box")["bounds"][3] - scrolled(a)
        got = selection(a)
        check("document-place.shorter.shows-its-end", scrolled(a) > 100 and below <= 40 and got == {"start": utf16(value), "end": utf16(value)}, {"scrolled": scrolled(a), "below": below, "selection": got, "length": utf16(value)})
    finally:
        a.stop()


def main():
    if not os.path.exists(BUNDLE):
        check("document-place.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    if sys.platform != "darwin":
        long, mixed = first_run()
        second_run(long, mixed)
    other_runs()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
