#!/usr/bin/env python3
"""The keys of a document's editor that leave it, on macOS (T791; the Linux check is document_tab.py),
in test/app/documentTab.tsx. AppKit keeps Control-Tab for itself unless a view asks, so it reaches the
field only because our renderer hands it on (T991).

Around the editor are two text fields, not buttons: on a Mac, Tab stops at buttons only with "Keyboard
navigation" on in the system's settings, which it is not by default.

- `os.mac.document-tab.typed`: Tab types a tab, and the field keeps the focus.
- `os.mac.document-tab.control-tab`: Control-Tab goes on to the field after it and writes nothing.
- `os.mac.document-tab.shift-tab`: Shift-Tab goes back to the field before it and writes nothing.

    KIT_ADDON=… python3 packages/components/test/document_tab_mac.py   # after building the bundle

Exit status: 1 with a failure, 2 when a check could not be judged, else 0."""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from mac_input import TAB, Stopped, main  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "documentTab.mjs")
NAMES = ("typed", "control-tab", "shift-tab")


def ask(w, verdict):
    def after(focus, *keys):
        """The focus and the text after `keys`, once the focus is `focus`."""
        w.post(*keys)
        return w.until(lambda: (w.focus(), w.said("text")), lambda seen: seen[0] == focus)

    w.press("text")
    w.post("type", "q")
    if "q" not in (w.until(lambda: w.said("text"), lambda text: "q" in (text or "")) or ""):
        raise Stopped("no typed letter reached the field", w.said("text"))
    w.post("key", TAB)
    text = w.until(lambda: w.said("text"), lambda text: "q\t" in text)
    verdict("typed", "q\t" in text and w.focus() == ["text"], {"text": text, "focus": w.focus()})
    for name, field, keys in (("control-tab", "after", ("heldkey", "control", TAB)), ("shift-tab", "before", ("heldkey", "shift", TAB))):
        w.press("text")
        before = w.said("text")
        focus, now = after([field], *keys)
        verdict(name, focus == [field] and now == before, {"focus": focus, "text": now, "text before": before})


if __name__ == "__main__":
    sys.exit(main("os.mac.document-tab", NAMES, BUNDLE, "420x360", ask, env={"DOCUMENT_FIELDS": "1"}))
