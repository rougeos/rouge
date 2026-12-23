#!/usr/bin/env python3
"""Spelling in text fields (T317, D216), read from the accessibility tree of test/app/spelling.tsx:
each field's `misspelled` words, as the platform's checker marked them (docs/backend.md, "tree").

  - a field that checks marks the misspelled word and only it: a text area as it is (it corrects,
    which marks as checking does until the rule exists), a text area asked only to check, a text
    input as it is (it checks), a text input asked to correct; a text area of right words marks
    none;
  - no mark where spelling is off or not allowed: a text area and a text input given `off` (a
    field of one token), a password field asked to correct (never checked, whatever it is given),
    a search field, and a host input that is secure and asks for checking (the core refuses it);
  - turning a text area's spelling off takes its marks away, and back to its default brings them
    back.

The checker on Linux reads Hunspell dictionaries; the test container has none, so the app is
given the check's own (test/fixtures/hunspell, eight words written for it) through DICPATH, and
English as its language. The marks come from the checker's own thread, a frame or a few after the
first, so the tree is read until the first marked fields are marked (10 s at most).
Linux, in the headless session (tests/lib/session.sh).
  python3 spelling.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402
from behaviour import walk  # noqa: E402

WRONG = ["wrnog"]
MARKED = ["area", "area-check", "input", "input-correct"]
UNMARKED = ["area-right", "area-off", "input-off", "input-secure", "search", "host-secure"]
ENV = {
    "DICPATH": os.path.join(HERE, "fixtures", "hunspell"),
    "LANGUAGE": "en_US",
    "LANG": "en_US.UTF-8",
    "LC_ALL": "",
    "LC_MESSAGES": "",
}


def marked(t, id):
    """The misspelled words in the field `id` (its node and what is inside it); None without it."""
    n = find(t, id)
    if n is None:
        return None
    return [w for x in walk(n) for w in x.get("misspelled", [])]


def read_until(a, ids, want, timeout=10.0):
    """The tree once every field of `ids` has `want` as its marks, or the last one at the timeout."""
    end = time.time() + timeout
    while True:
        t = a.tree()
        if all(marked(t, i) == want for i in ids) or time.time() > end:
            return t
        time.sleep(0.2)


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "spelling.mjs"), size="700x1000", env=ENV)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        t = read_until(a, MARKED + ["area-toggled"], WRONG)
        for i in MARKED:
            check(f"spelling.marked.{i}", marked(t, i) == WRONG, marked(t, i))
        for i in UNMARKED:
            check(f"spelling.unmarked.{i}", marked(t, i) == [], marked(t, i))
        # A secure field's text is not in the tree at all.
        secure = [find(t, i) or {} for i in ("input-secure", "host-secure")]
        check("spelling.secure-text-hidden", all("wrnog" not in (n.get("value") or "") for n in secure), [n.get("value") for n in secure])

        check("spelling.toggled.on", marked(t, "area-toggled") == WRONG, marked(t, "area-toggled"))
        a.action("toggle")
        t = read_until(a, ["area-toggled"], [])
        check("spelling.toggled.off", marked(t, "area-toggled") == [], marked(t, "area-toggled"))
        a.action("toggle")
        t = read_until(a, ["area-toggled"], WRONG)
        check("spelling.toggled.on-again", marked(t, "area-toggled") == WRONG, marked(t, "area-toggled"))
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
