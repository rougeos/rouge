#!/usr/bin/env python3
"""Autocorrect in text fields (T343, stage 3; D216), typed through the session's keyboard into
test/app/autocorrect.tsx and read from each field's value in the accessibility tree.

  - a text area as it is (it corrects) and a text input asked to correct turn "becasue " into
    "because ";
  - Undo right after gives "becasue " back, and so does Backspace right after (the space stays,
    and the field reports the change as any edit: its onChange gets the typed word); a second
    Backspace deletes the space, and typing the space again leaves the restored word alone (not
    again in the same place); after Undo, Backspace and the space again, it is not corrected
    again either;
  - a word given back is remembered by its place: after an edit earlier in the text it is
    corrected again (a known limit, shown so that a change to it is seen);
  - the first word, typed right after the first focus of a field that corrects, is corrected
    (the loads start at that focus and take tens of milliseconds);
  - a slip common in print, which the list knows, is corrected when two letters are swapped
    ("teh"); a right word, and any other word the list knows ("wifi", one letter from "wife"),
    are left alone;
  - nothing is corrected in a text area asked only to check, one turned off, a text input as it is
    (it checks), a password field asked to correct (its text, from the app's readout), or a search
    field.

The rule (kit/crates/autocorrect) asks the platform's checker which words it accepts. The test
container has no dictionary, so the app is given the spelling check's own
(test/fixtures/hunspell) through DICPATH, and the shipped word lists through KIT_AUTOCORRECT_DIR.
Linux, in the headless session (tests/lib/session.sh).
  python3 autocorrect.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, typed  # noqa: E402
from behaviour import walk  # noqa: E402

ENV = {
    "DICPATH": os.path.join(HERE, "fixtures", "hunspell"),
    "KIT_AUTOCORRECT_DIR": os.path.join(KIT, "crates", "autocorrect", "data"),
    "LANGUAGE": "en_US",
    "LANG": "en_US.UTF-8",
    "LC_ALL": "",
    "LC_MESSAGES": "",
}
UNCHANGED = ["area-check", "area-off", "input", "search"]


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
    a = App(bundle=os.path.join(HERE, "app", "dist", "autocorrect.mjs"), size="700x1100", env=ENV)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        # The lists and the dictionary start loading at the first focus of a field that corrects;
        # the first word is typed at once after the click, as a person would.
        click(a, "area")
        typed("becasue ")
        v = settled(lambda: value(a, "area"), "because ")
        check("autocorrect.area.corrects", v == "because ", v)
        key("ctrl+z")
        v = settled(lambda: value(a, "area"), "becasue ")
        check("autocorrect.area.undo-restores", v == "becasue ", v)

        typed("becasue ")
        v = settled(lambda: value(a, "area"), "becasue because ")
        check("autocorrect.area.corrects-again", v == "becasue because ", v)
        key("BackSpace")
        v = settled(lambda: value(a, "area"), "becasue becasue ")
        check("autocorrect.area.backspace-restores", v == "becasue becasue ", v)
        v = settled(lambda: readout(a, "out-area"), "becasue becasue ")
        check("autocorrect.area.backspace-reports-change", v == "becasue becasue ", v)
        key("BackSpace")
        typed(" ")
        v = settled(lambda: value(a, "area"), "becasue becasue ")
        check("autocorrect.area.not-again-in-place", v == "becasue becasue ", v)

        typed("because wifi ")
        want = "becasue becasue because wifi "
        v = settled(lambda: value(a, "area"), want)
        check("autocorrect.area.right-and-known-left", v == want, v)
        typed("teh ")
        want += "the "
        v = settled(lambda: value(a, "area"), want)
        check("autocorrect.area.a-common-slip-corrects", v == want, v)

        click(a, "input-correct")
        typed("becasue ")
        v = settled(lambda: value(a, "input-correct"), "because ")
        check("autocorrect.input-correct.corrects", v == "because ", v)

        click(a, "input-undo")
        typed("becasue ")
        key("ctrl+z")
        key("BackSpace")
        typed(" ")
        v = settled(lambda: value(a, "input-undo"), "becasue ", timeout=1.5)
        check("autocorrect.input-undo.not-again-after-undo", v == "becasue ", v)

        click(a, "input-stale")
        typed("becasue ")
        key("BackSpace")
        key("Home")
        typed("a ")
        key("End")
        key("BackSpace")
        typed(" ")
        v = settled(lambda: value(a, "input-stale"), "a because ")
        check("autocorrect.input-stale.corrected-again-after-an-earlier-edit", v == "a because ", v)

        for id in UNCHANGED:
            click(a, id)
            typed("becasue ")
            v = settled(lambda: value(a, id), "becasue ", timeout=1.5)
            check(f"autocorrect.{id}.unchanged", v == "becasue ", v)

        click(a, "input-secure")
        typed("becasue ")
        v = settled(lambda: readout(a, "out-secure"), "becasue ", timeout=1.5)
        check("autocorrect.input-secure.unchanged", v == "becasue ", v)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
