#!/usr/bin/env python3
"""Terminal's columns keep their part of the window (T3162, T3163), drawn: Terminal's own screens
and window state (app/panels.tsx) with a real pointer.

- `terminal-panels.cards.*`: the columns' cards are equally wide, and the gaps beside them as before.
- `terminal-panels.equal`: a window split twice to the right has three equal columns.
- `terminal-panels.drag`: a drag of the first divider changes the two columns beside it.
- `terminal-panels.resize`: wider and narrower, every column keeps its part, and each shell is told
  no more than one size for one size of the window.
- `terminal-panels.even`: a double press on a divider makes the two beside it equally wide.
- `terminal-panels.reopen`: closed and opened again, at the same size and another, the parts are kept.
- `terminal-panels.old`: widths that an older Terminal saved stand as it drew them, and then keep
  their part; closed and opened again, too.

Linux, in the headless session (tests/lib/session.sh).
  python3 panels.py"""
import json, os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.dirname(HERE)
KIT = os.path.abspath(os.path.join(APP, "..", "..", "kit"))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, send_input, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402

ID = "com.rougeos.Terminal"
raw = lambda *c: send_input(" ".join(str(round(v) if isinstance(v, float) else v) for v in c) + "\n")


def until(value, timeout=15):
    end = time.time() + timeout
    while time.time() < end:
        got = value()
        if got:
            return got
        time.sleep(0.05)
    return None


class terminal:
    """Terminal `width` wide, with its window state under `home`; stopped at the end."""

    def __init__(self, home, width, columns, sessions="s0", saved=None):
        folder = os.path.join(home, ID, "reserved")
        os.makedirs(folder, mode=0o700, exist_ok=True)
        self.columns = columns
        self.args = {"size": f"{width}x600", "bundle": os.path.join(HERE, "app", "dist", "panels.mjs"), "cwd": APP,
                     "env": {"KIT_APP_ID": ID, "ROUGE_RESERVED_DIR": folder, "TP_SESSIONS": sessions, "TP_SAVED": saved}}

    def __enter__(self):
        self.a = App(**self.args)
        self.a.wait_first_frame()
        self.a.wait_sockets()
        until(lambda: all(rect(self.a, c) for c in self.columns))
        time.sleep(1)
        return self.a

    def __exit__(self, *exc):
        self.a.stop()


def rect(a, column):
    return (a.inspect.drawn(f"terminal-panes-{column}") or {}).get("bounds")


def widths(a, columns=("s0", "new1", "new2")):
    return [round((rect(a, c) or [0, 0, 0])[2], 2) for c in columns]


def near(got, want, by=1.0):
    return len(got) == len(want) and all(abs(g - w) <= by for g, w in zip(got, want))


def sizes(a):
    return [json.loads(line.split("tp-size: ", 1)[1]) for line in open(a.err_path) if "tp-size: " in line]


def resize(a, width):
    """The window at another width; what each shell was told for it."""
    before = len(sizes(a))
    a.inspect.call("resize", width=width, height=600)
    time.sleep(1)
    told = {}
    for size in sizes(a)[before:]:
        told.setdefault(size["session"], []).append(size["columns"])
    return told


def middle(a, column):
    o, d = window_rect(a.p.pid), rect_of(a, f"terminal-panes-divider-{column}")
    return int(o["x"] + d[0] + d[2] / 2), int(o["y"] + d[1] + d[3] / 2)


def rect_of(a, id):
    return a.inspect.drawn(id)["bounds"]


def drag(a, column, travel):
    x, y = middle(a, column)
    raw("move", x, y)
    time.sleep(0.15)
    raw("down")
    time.sleep(0.15)
    for i in range(1, 11):
        raw("move", x + round(travel * i / 10), y)
        time.sleep(1 / 60)
    time.sleep(0.15)
    raw("up")
    time.sleep(1)


def double_press(a, column):
    x, y = middle(a, column)
    raw("move", x, y)
    time.sleep(0.15)
    for _ in range(2):
        raw("down")
        time.sleep(0.03)
        raw("up")
        time.sleep(0.06)
    time.sleep(1)


# The cards' gaps, which are the same however many columns: at the window's start, between two, at
# its end.
START, BETWEEN, END = 8, 8, 10


def card(a, session):
    return (a.inspect.drawn(f"terminal-pane-{session}") or {}).get("bounds") or [0, 0, 0, 0]


def cards(a, label, width, columns, equal=None):
    """The columns' cards in a window `width` wide: their gaps, and those at `equal` (by their
    places) as wide as each other."""
    drawn = [card(a, c) for c in columns]
    got = [round(d[2], 2) for d in drawn]
    gaps = [round(drawn[0][0], 2)] + [round(b[0] - (p[0] + p[2]), 2) for p, b in zip(drawn, drawn[1:])] \
        + [round(width - drawn[-1][0] - drawn[-1][2], 2)]
    print(f"cards {label}: window {width}, widths {got}, gaps {gaps}", flush=True)
    alike = [got[i] for i in (range(len(got)) if equal is None else equal)]
    check(f"terminal-panels.cards.{label}.equal", max(alike) - min(alike) <= 1, got)
    check(f"terminal-panels.cards.{label}.gaps", near(gaps, [START] + [BETWEEN] * (len(columns) - 1) + [END], 0.6), gaps)
    return got


def cards_checks(home):
    """T3163: the cards' edges, fresh from Split Right, after a double press on each divider, in
    other windows, and opened again."""
    two, three = ["s0", "new1"], ["s0", "new1", "new2"]
    with terminal(home, 879, ["s0"]) as a:
        a.action("terminal-split-right")
        until(lambda: rect(a, "new1"))
        time.sleep(1)
        cards(a, "two.fresh", 879, two)
        drag(a, "s0", 60)
        double_press(a, "s0")
        cards(a, "two.even", 879, two)
        resize(a, 1079)
        cards(a, "two.wider", 1079, two)
        resize(a, 701)
        cards(a, "two.narrower", 701, two)
    with terminal(home, 1079, two, "s0,new1") as a:
        cards(a, "two.reopen", 1079, two)
    with tempfile.TemporaryDirectory(prefix="kit-terminal-panels-") as other:
        with terminal(os.path.realpath(other), 879, ["s0"]) as a:
            a.action("terminal-split-right")
            until(lambda: rect(a, "new1"))
            time.sleep(0.5)
            a.action("terminal-split-right")
            until(lambda: rect(a, "new2"))
            time.sleep(1)
            cards(a, "three.fresh", 879, three)
            resize(a, 1079)
            cards(a, "three.wider", 1079, three)
            drag(a, "s0", 60)
            drag(a, "new1", 100)
            before = [card(a, c)[2] for c in three]
            double_press(a, "s0")
            got = cards(a, "three.even-first", 1079, three, equal=(0, 1))
            check("terminal-panels.cards.three.even-first.third-stays", near(got[2:], before[2:], 0.6), [before, got])
            drag(a, "s0", 60)
            before = [card(a, c)[2] for c in three]
            double_press(a, "new1")
            got = cards(a, "three.even-second", 1079, three, equal=(1, 2))
            check("terminal-panels.cards.three.even-second.first-stays", near(got[:1], before[:1], 0.6), [before, got])
            # Panes one above another stand in the same edges.
            a.action("terminal-split-below")
            until(lambda: card(a, "new3")[2])
            time.sleep(1)
            session = next(c for c in three if abs(card(a, c)[0] - card(a, "new3")[0]) < 0.6)
            check("terminal-panels.cards.stacked", abs(card(a, session)[2] - card(a, "new3")[2]) < 0.6
                  and card(a, "new3")[1] > card(a, session)[1], [card(a, session), card(a, "new3")])


def kept_checks(home):
    with terminal(home, 1000, ["s0"]) as a:
        a.action("terminal-split-right")
        until(lambda: rect(a, "new1"))
        time.sleep(0.5)
        a.action("terminal-split-right")
        until(lambda: rect(a, "new2"))
        time.sleep(1)
        # The room of split columns: the window less its insets (T3163).
        third = 990 / 3
        check("terminal-panels.equal", near(widths(a), [third] * 3), widths(a))
        drag(a, "s0", 100)
        moved = [third + 100, third - 100, third]
        check("terminal-panels.drag", near(widths(a), moved), widths(a))
        wrong, told = [], []
        for w in (1400, 760, 1000):
            said = resize(a, w)
            told.append(said)
            want = [m * (w - 10) / 990 for m in moved]
            if not near(widths(a), want):
                wrong.append({"window": w, "want": want, "drawn": widths(a)})
        check("terminal-panels.resize", not wrong, wrong or moved)
        check("terminal-panels.one-size-a-resize", all(len(s) <= 1 for each in told for s in each.values()) and any(told), told)
        double_press(a, "s0")
        check("terminal-panels.even", near(widths(a), [third] * 3), widths(a))
        drag(a, "new1", 80)
        kept = widths(a)
    for width in (1000, 1300):
        with terminal(home, width, ["s0", "new1", "new2"], "s0,new1,new2") as a:
            want = [k * (width - 10) / 990 for k in kept]
            check(f"terminal-panels.reopen.{width}", near(widths(a), want) and near(kept, [third, third + 80, third - 80]),
                  {"kept": kept, "drawn": widths(a)})


def old_checks(home):
    pane = lambda s: {"environment": "web", "session": s}
    saved = json.dumps({"selected": "web:s0", "sessions": [{"id": "web:s0", "environment": "web", "activeTab": "s0", "tabs": [{
        "id": "s0", "activePane": "s0", "columns": [{"id": "s0", "width": 300, "panes": [pane("s0")]}, {"id": "new1", "panes": [pane("new1")]},
                                                   {"id": "new2", "panes": [pane("new2")]}]}]}]})
    names = ["s0", "new1", "new2"]
    with terminal(home, 1000, names, "s0,new1,new2", saved) as a:
        first = [round(card(a, c)[2], 2) for c in names]
        told = sizes(a)
        resize(a, 1500)
        wide = widths(a)
        check("terminal-panels.old.as-before", near(first, [284, 256, 426], 0.6) and len(told) == 3, {"drawn": first, "told": told})
        # Its frames in the room of 990 it was first drawn in, and then in 1490 and 1190.
        frames = lambda room: [w * room / 990 for w in (292, 264, 434)]
        check("terminal-panels.old.then-in-proportion", near(wide, frames(1490)), wide)
    with terminal(home, 1200, names, "s0,new1,new2") as a:
        check("terminal-panels.old.reopen", near(widths(a), frames(1190)), widths(a))


def main():
    for run in (cards_checks, kept_checks, old_checks):
        with tempfile.TemporaryDirectory(prefix="kit-terminal-panels-") as home:
            run(os.path.realpath(home))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
