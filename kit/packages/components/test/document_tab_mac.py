#!/usr/bin/env python3
"""The keys that leave the text of a document, on macOS (T791; the Linux check is document_tab.py).

AppKit moves among a window's views with Control-Tab, so the text hears it only because our renderer
hands it on (T991; without that it did nothing there, run 51412095684). With the app of
test/app/documentTab.tsx and input posted through the system (mac_input.py):

- `os.mac.document-tab.described`: the description says Escape and Tab.
- `os.mac.document-tab.typed`: Tab types a tab.
- `os.mac.document-tab.control-tab`: Control-Tab leaves the text for the next control.
- `os.mac.document-tab.shift-control-tab` and `.shift-tab`: each goes back to the title.
- `os.mac.document-tab.escape-then-tab`: Escape, then Tab, leaves the text.

None of the four that leave writes anything.

Tab stops at every control or at text fields alone, as "Keyboard navigation" says in the Mac's
settings. From the text the next stop is then the button or, around the end, the title: both count,
and the line says which it was.

    KIT_ADDON=… python3 packages/components/test/document_tab_mac.py   # after building the bundle

Exit status: 1 with a failure, 2 when a check could not be judged, else 0."""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from mac_input import ESCAPE, TAB, Stopped, main  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "documentTab.mjs")
NAMES = ("described", "typed", "control-tab", "shift-control-tab", "shift-tab", "escape-then-tab")
WAY_OUT = "Press Escape, then Tab, to leave the text."
# The stops Tab has besides the text: the title, and the button with "Keyboard navigation" on.
OTHERS = (["after"], ["title"])


def ask(w, verdict):
    said = w.said("text", "description")
    verdict("described", said == WAY_OUT, said)

    w.press("text")
    w.post("type", "q")
    text = w.until(lambda: w.said("text"), lambda text: "q" in (text or ""))
    if "q" not in (text or ""):
        raise Stopped("no typed letter reached the text", {"text": text})
    w.post("key", TAB)
    text = w.until(lambda: w.said("text"), lambda text: "q\t" in text)
    verdict("typed", "q\t" in text and w.focus() == ["text"], {"text": text, "focus": w.focus()})

    for name, held, wanted in (("control-tab", "control", OTHERS), ("shift-control-tab", "control+shift", (["title"],)), ("shift-tab", "shift", (["title"],))):
        w.press("text")
        before = w.said("text")
        w.post("heldkey", held, TAB)
        focus = w.until(w.focus, lambda focus: focus != ["text"])
        after = w.said("text")
        verdict(name, focus in wanted and after == before, {"focus": focus, "text": after, "text before": before})

    w.press("text")
    before = (w.said("text"), w.said("title"))
    w.post("key", ESCAPE)
    without = w.until(w.focus, lambda focus: focus == [])
    w.post("key", TAB)
    focus = w.until(w.focus, lambda focus: focus in OTHERS)
    after = (w.said("text"), w.said("title"))
    verdict("escape-then-tab", without == [] and focus in OTHERS and after == before, {"after Escape": without, "after Tab": focus, "text and title": after})


if __name__ == "__main__":
    sys.exit(main("os.mac.document-tab", NAMES, BUNDLE, "420x360", ask))
