#!/usr/bin/env python3
"""A dialog's second choice (T1664; design/components.md, section 13), in test/app/dialogChoice.tsx,
a window of 680 by 480.

- `.row.*`: with room, the second choice is at the left edge of the panel's content, Cancel and the
  default at its right, all on one line.
- `.wraps.*`: with no room, the second choice is on a line of its own above, at the left, and Cancel
  and the default under it at the right in the same order. A second label longer than the line is
  cut to the line's width, its accessible name the whole of it.
- `.stacks.*`: Cancel and the default that do not fit on a line even by themselves stand one above
  the other at the right, inside the panel, with a second choice above them or without one.
- `.pseudo`: the same rules in the pseudo-language.
- `.opens-on.KIND`: the focus at the opening is on what has it without the second choice.
- `.tab`: Tab goes second choice, Cancel, default.
- `.keys.*`: Return runs the default, also where the loss was chosen, and nothing where it is only
  warned of; Escape cancels; Space runs what has the focus, and a click its button. Cancel is never
  the default (T3097).
- `.disabled.*`: a disabled choice is skipped and runs nothing; the other one still runs.
- `.once`: two keys sent together run one handler.
- `.one-button.*`: with no cancel there is no Cancel, and Return and Escape each press the button, one whose
  loss was chosen too, but Return not one only warned of; on a button that is switched off, neither does anything.

Linux, in the headless session: python3 dialog_choice.py. Exit status: the number of failures."""
import os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, centre, find, pointer  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, wait_for  # noqa: E402
from reading import focused  # noqa: E402

BUTTONS = ("dialog-alternate", "dialog-cancel", "dialog-confirm")
SIDE = 21  # 20 pt of padding and the panel's edge
GAP = 8
NEAR = 0.6  # a place the display's pixels may round
CUT = "Alle Textdokumente dieser Art künftig immer mit dieser Anwendung öffnen"
BUNDLE = os.path.join(HERE, "app", "dist", "dialogChoice.mjs")


def near(a, b):
    return abs(a - b) <= NEAR


def presses(a):
    return (find(a.tree(), "presses") or {}).get("label", "").partition(":")[2]


def closed(a):
    if find(a.tree(), "dialog"):
        key("Escape")
        wait_for(lambda: not find(a.tree(), "dialog"))


def opened(a, kind, which="open"):
    closed(a)
    a.action("clear")
    a.action(f"{which}-{kind}")
    wait_for(lambda: find(a.tree(), "dialog"))
    a.inspect.idle(5)
    time.sleep(0.2)


def places(a, kind):
    """The panel and its buttons; each button's box."""
    opened(a, kind)
    tree = a.tree()
    return find(tree, "dialog")["bounds"], [find(tree, id)["bounds"] for id in BUTTONS]


def edges(panel, alternate, cancel, confirm):
    """What holds in every arrangement: the second choice at the left, the default at the right,
    all inside the panel's content and none over another."""
    left, right = panel[0] + SIDE, panel[0] + panel[2] - SIDE
    inside = all(b[0] >= left - NEAR and b[0] + b[2] <= right + NEAR for b in (alternate, cancel, confirm))
    boxes = (alternate, cancel, confirm)
    apart = all(p[0] + p[2] <= q[0] + NEAR or q[0] + q[2] <= p[0] + NEAR or p[1] + p[3] <= q[1] + NEAR or q[1] + q[3] <= p[1] + NEAR
                for i, p in enumerate(boxes) for q in boxes[i + 1:])
    return inside and apart and near(alternate[0], left) and near(confirm[0] + confirm[2], right)


def arrangement(panel, boxes):
    alternate, cancel, confirm = boxes
    if not edges(panel, *boxes):
        return "wrong"
    pair_in_line = near(cancel[1], confirm[1]) and near(cancel[0] + cancel[2] + GAP, confirm[0])
    if pair_in_line and near(alternate[1], cancel[1]):
        return "row"
    if near(alternate[1] + alternate[3] + GAP, cancel[1]):
        return "wraps" if pair_in_line else "wrong"
    return "wrong"


def layout(a):
    for kind, want in (("fits", "row"), ("choices", "row"), ("wraps", "wraps")):
        panel, boxes = places(a, kind)
        got = arrangement(panel, boxes)
        check(f"dialog-choice.{'row' if want == 'row' else 'wraps'}.{kind}", got == want, {"is": got, "panel": panel, "buttons": boxes})
    panel, boxes = places(a, "cut")
    name = find(a.tree(), "dialog-alternate").get("label", "")
    check("dialog-choice.wraps.cut", arrangement(panel, boxes) == "wraps" and near(boxes[0][2], panel[2] - 2 * SIDE) and name == CUT,
          {"panel": panel, "buttons": boxes, "name": name})


def stacks(a):
    panel, boxes = places(a, "stacks")
    alternate, cancel, confirm = boxes
    right = panel[0] + panel[2] - SIDE
    under = lambda p, q: near(p[1] + p[3] + GAP, q[1])
    check("dialog-choice.stacks.alternate",
          edges(panel, *boxes) and under(alternate, cancel) and under(cancel, confirm) and near(cancel[0] + cancel[2], right),
          {"panel": panel, "buttons": boxes})
    opened(a, "stacks", "plain")
    tree = a.tree()
    panel = find(tree, "dialog")["bounds"]
    cancel, confirm = (find(tree, id)["bounds"] for id in BUTTONS[1:])
    left, right = panel[0] + SIDE, panel[0] + panel[2] - SIDE
    check("dialog-choice.stacks.plain",
          under(cancel, confirm) and all(b[0] >= left - NEAR and near(b[0] + b[2], right) for b in (cancel, confirm)),
          {"panel": panel, "buttons": [cancel, confirm]})


def opening(a):
    for kind in ("fits", "choices", "field", "text", "chosen", "noConfirm"):
        opened(a, kind, "plain")
        without = focused(a)
        opened(a, kind)
        with_it = focused(a)
        check(f"dialog-choice.opens-on.{kind}", len(without) == 1 and with_it == without, {"without": without, "with": with_it})


def tab(a):
    opened(a, "fits")
    seen = [focused(a)]
    for name in ("shift+Tab", "Tab", "Tab"):
        key(name)
        seen.append(focused(a))
    check("dialog-choice.tab", seen == [["dialog-cancel"], ["dialog-alternate"], ["dialog-cancel"], ["dialog-confirm"]], seen)


def after(a, kind, *keys):
    opened(a, kind)
    for name in keys:
        key(name)
    time.sleep(0.2)
    return presses(a)


def keys(a):
    for name, kind, sent, want in (("return", "fits", ("Return",), "confirm"), ("return-on-alternate", "fits", ("shift+Tab", "Return"), "confirm"),
                                   ("return-chosen", "chosen", ("Return",), "confirm"), ("return-warned", "warned", ("Return",), ""),
                                   ("escape", "fits", ("Escape",), "cancel"), ("escape-chosen", "chosen", ("Escape",), "cancel"),
                                   ("escape-warned", "warned", ("Escape",), "cancel"),
                                   # At the opening Space is on the second choice's neighbour: Cancel where the loss was
                                   # chosen, nothing where it is warned of, the focus resting on the buttons' row.
                                   ("space-chosen", "chosen", ("space",), "cancel"), ("space-warned", "warned", ("space",), ""),
                                   ("tab-warned", "warned", ("Tab", "space"), "alternate"),
                                   ("space", "fits", ("shift+Tab", "space"), "alternate")):
        got = after(a, kind, *sent)
        check(f"dialog-choice.keys.{name}", got == want, got)
    opened(a, "fits")
    x, y = centre(a, "dialog-alternate")
    pointer("move", int(x), int(y))
    time.sleep(0.1)
    pointer("click")
    time.sleep(0.4)
    check("dialog-choice.keys.click", presses(a) == "alternate", presses(a))


def disabled(a):
    opened(a, "noAlternate")
    x, y = centre(a, "dialog-alternate")
    pointer("move", int(x), int(y))
    time.sleep(0.1)
    pointer("click")
    time.sleep(0.4)
    still, seen = bool(find(a.tree(), "dialog")), presses(a)
    key("shift+Tab")
    on = focused(a)
    key("Return")
    check("dialog-choice.disabled.alternate", still and seen == "" and on == ["dialog-confirm"] and presses(a) == "confirm", [still, seen, on, presses(a)])
    opened(a, "noConfirm")
    key("Return")
    still, seen = bool(find(a.tree(), "dialog")), presses(a)
    key("shift+Tab")
    key("space")
    check("dialog-choice.disabled.confirm", still and seen == "" and presses(a) == "alternate", [still, seen, presses(a)])


def once(a):
    opened(a, "fits")
    key("shift+Tab")
    on = focused(a)
    # In one call, with no wait between them.
    subprocess.run(["wtype", "-k", "space", "-k", "Return"], check=True, timeout=10)
    time.sleep(0.5)
    check("dialog-choice.once", on == ["dialog-alternate"] and presses(a) == "alternate", [on, presses(a)])


def one_button(a):
    # One key an opening, and nothing to close in between: where a key does nothing, its own line says so.
    for name in ("Return", "Escape"):
        opened(a, "oneButton", "plain")
        if name == "Return":
            check("dialog-choice.one-button.no-cancel", not find(a.tree(), "dialog-cancel"), find(a.tree(), "dialog"))
        key(name)
        time.sleep(0.2)
        check(f"dialog-choice.one-button.{name.lower()}", presses(a) == "confirm", presses(a))
    for kind, name, want in (("oneButtonChosen", "Return", "confirm"), ("oneButtonWarned", "Escape", "confirm"), ("oneButtonWarned", "Return", "")):
        got = after(a, kind, name)
        check(f"dialog-choice.one-button.{kind}.{name.lower()}", got == want, got)
    # Last: nothing closes this one.
    got = after(a, "oneButtonDisabled", "Return", "Escape")
    check("dialog-choice.one-button.disabled", got == "" and bool(find(a.tree(), "dialog")), got)


def pseudo():
    a = App(bundle=BUNDLE, size="680x480", env={"KIT_LANG": "pseudo-long"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        panel, boxes = places(a, "fits")
        got = arrangement(panel, boxes)
        name = find(a.tree(), "dialog-alternate").get("label", "")
        check("dialog-choice.pseudo", got != "wrong" and name != "Always Open", {"is": got, "name": name, "buttons": boxes})
    finally:
        a.stop()


def main():
    a = App(bundle=BUNDLE, size="680x480")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        for step in (layout, stacks, opening, tab, keys, disabled, once, one_button):
            step(a)
    finally:
        a.stop()
    pseudo()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
