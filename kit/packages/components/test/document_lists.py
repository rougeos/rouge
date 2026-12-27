#!/usr/bin/env python3
"""The lists of a document's editor (T791; crates/core/src/document.rs, crates/backend-rune/src/document.rs),
in test/app/documentLists.tsx, with the session's own keyboard and pointer. What the app is told is
read after each: the string with the lists' marks.

- `- ` and `1. ` at a line's start begin a list, and `[] ` a task; Return goes on with it, in an
  empty item it ends it, or goes up a level in a nested one; Tab and Shift+Tab nest;
- the dash alone, "-5" and a mark in the title begin nothing;
- a numbered list starts at the number typed, and keeps it when its first item goes; two lists that
  meet are one, which goes on from the upper; a year stays text;
- one undo gives the typed characters back, which stay text as the person types on; Backspace at a
  new item's start gives the plain line back;
- a task's box is turned by a press, and the caret stays;
- the button's edit: the selected lines, again to take it back, and from the title a line under it;
  the field has the focus after it, so the person types on;
- a list copied, cut and pasted is the same list, and the caret is told in the string's units;
- the first line is as tall empty as with words, and the empty lines under it as the text, at scale 1
  and at 1.5;
- a task is a checkbox for an assistive client, with its line as its name, which can press it: the
  right one too after a task of several lines and an empty one, with a title and without.

Linux, in the shard's session:

    python3 packages/components/test/document_lists.py
"""
import json, os, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, click, failures, key, out, typed, wait_for  # noqa: E402
from kitapp import App, pointer, window_rect  # noqa: E402
import atspi  # noqa: E402

# AT-SPI's role of a check box, and its state of one that is checked.
CHECK_BOX, CHECKED = "7", 4

BUNDLE = os.path.join(HERE, "app", "dist", "documentLists.mjs")


def start(a, name="title", at="ctrl+End"):
    before = out(a, "round")
    a.inspect.act(f"do-{name}")
    wait_for(lambda: out(a, "round") != before)
    click(a, "editor")
    key(at)


def write(*parts):
    """Types text, and presses a key where a part is `<key>`."""
    for part in parts:
        if part.startswith("<"):
            key(part[1:-1])
        else:
            typed(part)


def says(a, name, want):
    """That the app has the text `want` (under "Title" unless it starts with a line of its own)."""
    want = want if isinstance(want, list) else ["Title", want]
    want = "\n".join(want)
    wait_for(lambda: json.loads(out(a, "value")) == want)
    got = json.loads(out(a, "value"))
    check(f"document-lists.{name}", got == want, {"value": got, "wanted": want})


def caret(a):
    a.inspect.act("do-ask")
    a.inspect.idle(5)
    place, rect = out(a, "caret").split()
    return place, [float(n) for n in rect.split(",")]


CASES = [
    ("dash", ["- milk", "<Return>", "bread"], "- milk\n- bread"),
    ("star", ["* milk"], "- milk"),
    ("number", ["1. a", "<Return>", "b", "<Return>", "c"], "1. a\n2. b\n3. c"),
    ("number-with-a-bracket", ["1) a", "<Return>", "b"], "1. a\n2. b"),
    ("return-ends-it", ["- a", "<Return>", "<Return>", "b"], "- a\nb"),
    ("a-number-goes-on", ["1. a", "<Return>", "<Return>", "2. b"], "1. a\n2. b"),
    ("another-number", ["5. a", "<Return>", "b", "<Return>", "c"], "5. a\n6. b\n7. c"),
    ("from-zero", ["0. a", "<Return>", "b"], "0. a\n1. b"),
    ("another-number-undone", ["5. ", "<ctrl+z>", "a"], "\\5. a"),
    ("another-number-in-a-list", ["1. a", "<Return>", "<Return>", "7. b", "<Return>", "c"], "1. a\n7. b\n8. c"),
    ("one-more-above-it", ["1. a", "<Return>", "<Return>", "7. b", "<Up>", "<End>", "<Return>", "c"], "1. a\n2. c\n7. b"),
    ("the-list-reaches-it", ["1. a", "<Return>", "<Return>", "3. b", "<Up>", "<End>", "<Return>", "c", "<Return>", "d"], "1. a\n2. c\n3. d\n4. b"),
    ("the-first-goes", ["5. a", "<Return>", "b", "<Return>", "c", "<Up>", "<Up>", "<End>", "<BackSpace>", "<BackSpace>", "<BackSpace>"], "5. b\n6. c"),
    ("the-first-goes-whole", ["5. a", "<Return>", "b", "<Return>", "c", "<Up>", "<Up>", "<Home>", "<shift+Down>", "<BackSpace>"], "5. b\n6. c"),
    ("the-first-is-back", ["5. a", "<Return>", "b", "<Up>", "<Home>", "<BackSpace>", "<ctrl+z>"], "5. a\n6. b"),
    ("the-first-gets-another", ["5. a", "<Return>", "b", "<Return>", "c", "<Up>", "<Up>", "<Home>", "<BackSpace>", "9. "], "9. a\n10. b\n11. c"),
    ("the-first-nested-and-back", ["5. a", "<Return>", "b", "<Up>", "<Tab>", "<shift+Tab>"], "5. a\n6. b"),
    ("return-before-the-first", ["5. a", "<Home>", "<Return>", "<Up>", "b"], "5. b\n6. a"),
    ("two-lists-meet", ["1. a", "<Return>", "b", "<Return>", "<Return>", "x", "<Return>", "7. c", "<Return>", "d", "<Up>", "<Up>", "<End>", "<BackSpace>", "<BackSpace>"], "1. a\n2. b\n3. c\n4. d"),
    ("task", ["[] a", "<Return>", "b"], "- [ ] a\n- [ ] b"),
    ("task-after-a-dash", ["- [ ] a"], "- [ ] a"),
    ("dash-alone", ["-5", "<Return>", "-", "<Return>", "--"], "-5\n-\n--"),
    ("year", ["2024. A year"], "\\2024. A year"),
    ("undo", ["- ", "<ctrl+z>"], "\\- "),
    ("undo-then-type", ["- ", "<ctrl+z>", "a"], "\\- a"),
    ("undo-and-redo", ["- ", "<ctrl+z>", "<ctrl+shift+z>", "a"], "- a"),
    ("backspace", ["- ", "<BackSpace>", "a"], "a"),
    ("backspace-between-items", ["- a", "<Return>", "<BackSpace>", "b"], "- a\nb"),
    ("tab", ["- a", "<Return>", "<Tab>", "b", "<Return>", "c", "<Return>", "<shift+Tab>", "d"], "- a\n  - b\n  - c\n- d"),
    ("return-goes-up-a-level", ["1. a", "<Return>", "<Tab>", "b", "<Return>", "<Return>", "c", "<Return>", "<Return>", "d"], "1. a\n  1. b\n2. c\nd"),
    ("tab-is-told", ["- a", "<Return>", "b", "<Tab>"], "- a\n  - b"),
    ("tab-in-the-text", ["a", "<Tab>", "b"], "a\tb"),
    ("in-the-middle-of-a-list", ["- a", "<Return>", "c", "<Up>", "<End>", "<Return>", "b"], "- a\n- b\n- c"),
    ("numbers-count-again", ["1. a", "<Return>", "c", "<Up>", "<End>", "<Return>", "b"], "1. a\n2. b\n3. c"),
    ("before-words", ["milk", "<Home>", "- "], "- milk"),
    ("backspace-before-words", ["- milk", "<Home>", "<BackSpace>"], "milk"),
]


def empty_title(a, tag, scale=1):
    """Takes the title's words away, over two empty lines and one with words. No line under it moves,
    and its caret ends within a pixel of where it did: on a line with words it is rounded to the
    display's pixels with the letters."""
    def lines():
        found = []
        for _ in range(4):
            found.append(caret(a)[1])
            write("<Down>")
        write("<ctrl+Home>")
        return found
    before = lines()
    write("<shift+End>", "<BackSpace>")
    says(a, f"no-title{tag}", ["", "", "", "end"])
    after = lines()
    (_, top, _, height), (_, top_after, _, height_after) = before[0], after[0]
    near = 1 / scale + 0.1  # a pixel, and what the read-out's rounding adds
    is_same = abs(top - top_after) <= near and abs(top + height - top_after - height_after) <= near
    check(f"document-lists.an-empty-title-is-as-tall{tag}", is_same and height > 25 and before[1:] == after[1:] and all(l[3] < 19 for l in after[1:]), {"with words": before, "empty": after})
    return before[0]


def swaymsg(*args):
    return subprocess.run(["swaymsg", *args], capture_output=True, text=True, check=True, timeout=5).stdout


def assistive(state):
    subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", state], check=state == "on", capture_output=True, timeout=10)


def main():
    if not os.path.exists(BUNDLE):
        check("document-lists.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    assistive("on")  # before the start: a window keeps what it found then
    a = App(bundle=BUNDLE, size="760x420", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        for name, keys, want in CASES:
            start(a)
            write(*keys)
            says(a, name, want)

        start(a, at="ctrl+Home")
        write("- ")
        says(a, "not-in-the-title", ["- Title", ""])

        # The box is in the 20 points before the item's text, on the line under the title.
        start(a)
        (x, y, _, height), window = caret(a)[1], window_rect(a.p.pid)
        click(a, "editor")
        write("<ctrl+End>", "[] abc", "<Left>")
        pointer("move", int(window["x"] + x + 8), int(window["y"] + y + height / 2))
        pointer("click")
        says(a, "a-press-on-the-box", "- [x] abc")
        write("X")
        says(a, "a-press-leaves-the-caret", "- [x] abXc")
        write("<ctrl+z>", "<ctrl+z>")
        says(a, "a-press-is-undone", "- [ ] abc")
        write("<End>", "<Return>", "d")
        says(a, "return-after-a-press", "- [ ] abc\n- [ ] d")

        start(a, "body")
        write("<shift+Up>")
        click(a, "do-tasks")
        says(a, "the-button", "- [ ] one\n- [ ] two")
        click(a, "do-tasks")
        says(a, "the-button-again", "one\ntwo")
        start(a, "body", "ctrl+Home")
        click(a, "do-tasks")
        write("new")
        says(a, "the-button-in-the-title", "- [ ] new\none\ntwo")
        start(a, "empty")
        write("Trip")
        click(a, "do-tasks")
        write("pack")
        says(a, "the-button-in-a-new-document", ["Trip", "- [ ] pack"])

        whole = "1. one\n  - [ ] deep\n2. two\n\nend"
        start(a, "nested")
        write("<ctrl+a>", "<ctrl+x>")
        says(a, "cut", [""])
        write("<ctrl+v>")
        says(a, "pasted", whole)
        write("<ctrl+z>")
        says(a, "a-paste-undone-once", ["Title", "\\1. one", "\\  - [ ] deep", "\\2. two", "", "end"])

        numbers = "5. one\n6. two\n  3. deep\n9. three\n\nend"
        start(a, "numbers")
        write("<ctrl+a>", "<ctrl+x>", "<ctrl+v>")
        says(a, "numbers-pasted", numbers)
        write("<ctrl+Home>", "<Down>", "<Home>", "<shift+Down>", "<shift+End>", "<ctrl+c>", "<ctrl+End>", "<Return>", "<ctrl+v>")
        says(a, "numbers-pasted-below", f"{numbers}\n5. one\n6. two")

        start(a, "nested")
        write("<Up>", "<Up>", "<Home>", "<shift+End>")
        place, _ = caret(a)
        at = "Title\n1. one\n  - [ ] deep\n2. ".encode("utf-16-le")
        want = f"{len(at) // 2}-{len(at) // 2 + 3}"
        check("document-lists.the-caret-in-the-string", place == want, {"caret": place, "wanted": want})

        start(a, "gaps", "ctrl+Home")
        with_words = empty_title(a, "")
        start(a, "empty")
        alone = caret(a)[1]
        check("document-lists.an-empty-document-has-the-titles-caret", abs(alone[3] - with_words[3]) <= 0.6, {"with words": with_words, "empty": alone})

        start(a, "nested")
        reader = atspi.Client(a.p.pid)
        field = reader.find("Note")
        boxes = lambda: [(n["name"], CHECKED in n["states"]) for n in reader.walk() if n["role"] == CHECK_BOX]
        wait_for(lambda: boxes() == [("deep", False)])
        check("document-lists.a-task-is-a-checkbox", boxes() == [("deep", False)], {"check boxes": boxes(), "tree": reader.tree(details=True)})
        text = reader.details(field) if field else ""
        check("document-lists.a-reader-has-the-whole-text", "Title\\none\\ndeep\\ntwo" in text.replace("\\\\", "\\"), text)
        box = reader.find("deep", CHECK_BOX)
        if box:
            reader.call(box["path"], "org.a11y.atspi.Action.DoAction", "0")
        says(a, "a-reader-presses-it", "1. one\n  - [x] deep\n2. two\n\nend")
        wait_for(lambda: boxes() == [("deep", True)])
        check("document-lists.a-reader-is-told", boxes() == [("deep", True)], boxes())

        long = "a task of several lines " * 8
        for text, title in (("several", "Title"), ("untitled", "")):
            start(a, text)
            wait_for(lambda: len(boxes()) == 3)
            check(f"document-lists.each-task-is-one-checkbox-{text}", [(n.strip(), on) for n, on in boxes()] == [(long.strip(), False), ("", False), ("last", False)], boxes())
            for name, want in (("last", (" ", "x")), (long, ("x", "x"))):
                box = next((n for n in reader.walk() if n["role"] == CHECK_BOX and n["name"].strip() == name.strip()), None)
                if box:
                    reader.call(box["path"], "org.a11y.atspi.Action.DoAction", "0")
                says(a, f"a-reader-presses-{'the-last' if name == 'last' else 'the-first'}-{text}", [title, f"- [{want[0]}] {long}", "- [ ] ", f"- [{want[1]}] last"])

        # Last: at another scale the session's pointer is no longer where it says.
        start(a, "gaps", "ctrl+Home")
        output = json.loads(swaymsg("-t", "get_outputs", "-r"))[0]
        try:
            swaymsg("output", output["name"], "scale", "1.5")
            wait_for(lambda: json.loads(swaymsg("-t", "get_outputs", "-r"))[0]["scale"] == 1.5)
            a.inspect.idle(5)
            empty_title(a, "-at-1.5", 1.5)
        finally:
            swaymsg("output", output["name"], "scale", repr(output["scale"]))
    finally:
        a.stop()
        assistive("off")
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
