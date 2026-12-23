#!/usr/bin/env python3
"""A dialog's controls and its title (T286; kit/design/components.md, section 13), read from the
accessibility tree of test/app/dialogs.tsx.

The owner, 2026-12-21: "in dialogs (not small popovers), let's use the large controls. Also, let's
have the title stay on one line (fixed)". So:
  - every sized control given no size is the large size in a dialog, the dialog's own buttons
    included: as tall as the same control with `size="large"` written out;
  - in a popover beside it, in a popover opened inside the dialog, and in the window's content,
    the same controls are the regular size, as before;
  - a size written on a control in a dialog wins (`size="small"`);
  - a dialog's title is one line however long: as tall as a short title's, no wider than the
    dialog's content, and the dialog's accessible name is the whole title.
Each control's large and regular heights must differ, or the comparison would prove nothing.
Linux, in the headless session (tests/lib/session.sh).
  python3 dialogs.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402
from behaviour import walk  # noqa: E402

# The controls of test/app/dialogs.tsx, by the suffix of their test ids (a slider by its knob: the
# slider's own box is not in the tree).
KINDS = ["button", "icon", "field", "select", "segments", "check", "radios", "switch", "slider-knob", "area"]
LONG_TITLE = "Move “Quarterly Report, Final Version, Reviewed by Finance and Legal.pdf” to the Trash?"


def height(t, id):
    b = (find(t, id) or {}).get("bounds")
    return round(b[3], 2) if b else None


def title_box(t, dialog, text):
    """The bounds of the title's own text node inside `dialog`."""
    d = find(t, dialog)
    for n in walk(d) if d else []:
        if n is not d and n.get("label") == text and n.get("bounds") and n.get("role") not in ("dialog", "button"):
            return n["bounds"]
    return None


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "dialogs.mjs"), size="1700x1000")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        t = a.tree()
        h = {(where, k): height(t, f"{where}-{k}") for where in ("large", "regular", "small", "window", "dialog", "popover") for k in KINDS}

        apart = {k: [h[("large", k)], h[("regular", k)]] for k in KINDS}
        check("dialogs.sizes-differ", all(v[0] and v[1] and v[0] != v[1] for v in apart.values()), apart)
        for where, size in (("dialog", "large"), ("popover", "regular"), ("window", "regular")):
            seen = {k: [h[(where, k)], h[(size, k)]] for k in KINDS}
            check(f"dialogs.{where}-controls-{size}", all(v[0] is not None and v[0] == v[1] for v in seen.values()), seen)
        own = [height(t, "dlf-cancel"), height(t, "dlf-confirm"), h[("large", "button")]]
        check("dialogs.own-buttons-large", own[0] is not None and own[0] == own[1] == own[2], own)
        inner = [height(t, "inner-field"), h[("regular", "field")]]
        check("dialogs.popover-in-dialog-regular", inner[0] is not None and inner[0] == inner[1], inner)
        explicit = [height(t, "dialog-explicit"), h[("small", "field")]]
        check("dialogs.explicit-size-wins", explicit[0] is not None and explicit[0] == explicit[1], explicit)

        long_box, short_box = title_box(t, "dl-long", LONG_TITLE), title_box(t, "dl-short", "Rename")
        panel = (find(t, "dl-long") or {}).get("bounds")
        lines = [long_box and round(long_box[3], 2), short_box and round(short_box[3], 2)]
        check("dialogs.title-one-line", bool(long_box and short_box) and lines[0] == lines[1], lines)
        # 16 pt on each side of the panel's content.
        widths = [long_box and round(long_box[2], 2), panel and round(panel[2] - 32, 2)]
        check("dialogs.title-within-panel", bool(long_box and panel) and widths[0] <= widths[1] + 0.01, widths)
        name = (find(t, "dl-long") or {}).get("label")
        check("dialogs.title-whole-in-name", name == LONG_TITLE, name)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
