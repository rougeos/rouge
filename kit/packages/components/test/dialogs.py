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
  - a dialog with `size="regular"` has the regular size in all of those, its cancel, default and
    second-choice buttons included, wide or not, with a default button or with none; one given no
    size stays large (T2953);
  - what opens inside either keeps its own rule: a popover's controls and a menu's rows are regular,
    a select's list takes its trigger's size;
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
from reading import walk  # noqa: E402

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
    a = App(bundle=os.path.join(HERE, "app", "dist", "dialogs.mjs"), size="3000x1300")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        t = a.tree()
        h = {(where, k): height(t, f"{where}-{k}") for where in ("large", "regular", "small", "window", "dialog", "dr", "popover") for k in KINDS}

        apart = {k: [h[("large", k)], h[("regular", k)]] for k in KINDS}
        check("dialogs.sizes-differ", all(v[0] and v[1] and v[0] != v[1] for v in apart.values()), apart)
        for where, size in (("dialog", "large"), ("dr", "regular"), ("popover", "regular"), ("window", "regular")):
            seen = {k: [h[(where, k)], h[(size, k)]] for k in KINDS}
            check(f"dialogs.{where}-controls-{size}", all(v[0] is not None and v[0] == v[1] for v in seen.values()), seen)
        # Each dialog's own buttons, wide with a default and narrow with none.
        for name, dialog, size in (("own-buttons-large", "dlf", "large"), ("own-buttons-regular", "drf", "regular"),
                                   ("no-default-large", "dln", "large"), ("no-default-regular", "drn", "regular")):
            own = [height(t, f"{dialog}-{part}") for part in ("cancel", "confirm", "alternate")]
            check(f"dialogs.{name}", all(v is not None and v == h[(size, "button")] for v in own), own + [h[(size, "button")]])
        for dialog, size in (("dlf", "large"), ("drf", "regular")):
            inner = [height(t, f"{dialog}-inner-field"), h[("regular", "field")]]
            check(f"dialogs.popover-in-{size}-dialog-regular", inner[0] is not None and inner[0] == inner[1], inner)
            menu = [height(t, f"{dialog}-actions-button-menu-a"), h[("regular", "button")]]
            check(f"dialogs.menu-in-{size}-dialog-regular", menu[0] is not None and menu[0] == menu[1], menu)
            rows = [height(t, f"{dialog}-format-list-a"), h[(size, "select")]]
            check(f"dialogs.list-in-{size}-dialog-{size}", rows[0] is not None and rows[0] == rows[1], rows)
        explicit = [height(t, "dialog-explicit"), h[("small", "field")]]
        check("dialogs.explicit-size-wins", explicit[0] is not None and explicit[0] == explicit[1], explicit)

        long_box, short_box = title_box(t, "dl-long", LONG_TITLE), title_box(t, "dl-short", "Rename")
        panel = (find(t, "dl-long") or {}).get("bounds")
        lines = [long_box and round(long_box[3], 2), short_box and round(short_box[3], 2)]
        check("dialogs.title-one-line", bool(long_box and short_box) and lines[0] == lines[1], lines)
        # 20 pt on each side of the panel's content.
        widths = [long_box and round(long_box[2], 2), panel and round(panel[2] - 40, 2)]
        check("dialogs.title-within-panel", bool(long_box and panel) and widths[0] <= widths[1] + 0.01, widths)
        name = (find(t, "dl-long") or {}).get("label")
        check("dialogs.title-whole-in-name", name == LONG_TITLE, name)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
