#!/usr/bin/env python3
"""The split view (src/splitView.tsx, T822) in test/app/splitView.tsx, with real pointer input and keys,
read from what is drawn. A pane keeps a width or a share, and one takes what is left (the owner,
2026-12-28): `files`, whose last pane keeps its width; `messages`, whose last pane keeps its share;
`mail`, whose last pane grows.

- `split.files.*`, `split.messages.*`, `split.mail.*`: who grows in ten widths of the window; who gives
  way in one too narrow; wide again, all is as before, and the app was told nothing. With the sidebar
  hidden, the first panel is inset from the window's edge.
- `split.drag.*`: a drag goes point for point, changes one pane's one size and tells the app once; the
  least widths and the most hold; past half of the least width the pane is hidden; Escape, and a drag
  that comes back, say nothing. With a busy app every frame is at the pointer, none goes back and no
  two panels come apart.
- `split.kept.*`: what the app was told, given back at the next start, draws the same pixels; a share
  dragged while the room holds it at its least is the width seen at the release.
- `split.slide.*`: hidden and shown by the app or a double press, the panes slide together, one way.
- `split.keys.*`: Tab's order, the arrows, Home and End, Return, what a divider says of itself, and
  where the focus goes when the pane that has it is hidden.
- `split.focus.*` (T2426): beside two lists, the focus of a pane that hides goes to the list the app
  names, and Down moves in it; to the first one with no name, an empty ref, or a name that is not in
  the pane or takes no focus. Hiding a pane without the focus leaves it where it is.
- `split.room.*`: the sidebar's divider is the 10 points between its items and the panel, whatever the
  sidebar holds; while the scroll bar shows it is the bar's; the wheel scrolls there too.
- `split.shares.*` (T3162): three panes, two with shares: they keep their ratios in every width and
  hold their least; a divider between the two shares changes those two in every frame and tells the
  app both, once; the other divider and the keys too, and what a divider says of itself; a window
  of the same width after a restart draws the same pixels. Its figures are for the panes' room: the
  window is `EDGE` wider (T3163).
- `split.even.*` (T3163): a double press on a divider between two panes by share gives each half of
  what the two had, and Return does the same; the other pane stays, the app is told once, nothing
  moves at the first press, and beside a pane with a width nothing changes.
- `split.panels.*` (T3163): equal shares are equal panels as they are seen, without a sidebar, with
  one and with it hidden, in the unified and the divided layout, fresh and after a double press and
  Return; the window's edge comes with the sidebar's slide.
- `split.pointer-shape`: the column-resize shape over both dividers, and not beside them.

Linux, in the headless session: python3 split_view.py, with the names of the functions to run or all of
them (two parts share them: 580, 581). Exit status: the number of failures."""
import json, os, re, sys, tempfile, time
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, pointer, send_input, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, wait_for  # noqa: E402
from reading import bounds, focused, node, out  # noqa: E402

PANES = ("places", "main", "last")
HEIGHT = 600
# useViewSize's `settled`: a size that stayed the same for 200 ms.
SETTLED_S = 0.45
# SLIDE_MS (splitView.tsx) and a frame or two.
SLIDE_S = 0.7
# How long a scroll bar shows after the last scroll, and its fade.
BAR_S = 1.8
# cursor-shape-v1's numbers, in the app's own tracing (cursor_shapes.py).
SHAPE = re.compile(r"wp_cursor_shape_device_v1[@#]\d+\.set_shape\(\d+, (\d+)\)")
COL_RESIZE = 30

raw = lambda *c: send_input(" ".join(str(round(v) if isinstance(v, float) else v) for v in c) + "\n")
near = lambda got, want, by=0.6: len(got) == len(want) and all(abs(g - w) <= by for g, w in zip(got, want))


def rect(a, id):
    return (a.inspect.drawn(id) or {}).get("bounds")


def widths(a):
    return [round((rect(a, f"s-{p}") or [0, 0, 0])[2], 2) for p in PANES]


def told(a):
    return (out(a, "told") or "").split()


def kept(a):
    return json.loads(out(a, "kept"))


class window:
    """The app over the panes `panes`, `width` wide; stopped at the end."""

    def __init__(self, panes, width=1000, **env):
        self.args = {"size": f"{width}x{HEIGHT}", "bundle": os.path.join(HERE, "app", "dist", "splitView.mjs"),
                     "env": {"SPLIT_PANES": panes, "KIT_WATCH_DRAWN": ",".join(f"s-{p}" for p in PANES), **env}}

    def __enter__(self):
        self.a = App(**self.args)
        self.a.wait_first_frame()
        self.a.wait_sockets()
        time.sleep(SETTLED_S)
        return self.a

    def __exit__(self, *exc):
        self.a.stop()


def resize(a, width):
    a.inspect.call("resize", width=width, height=HEIGHT)
    time.sleep(SETTLED_S)


def toggle(a, pane):
    a.action(f"toggle-{pane}")
    time.sleep(SLIDE_S)


def drag(a, pane, travel, back=0, end="up", at=None, step=6):
    """Drags the divider of `pane` by `travel` points, then `back` points of it, and lets go (`up`),
    gives up (`Escape`) or holds (None). `at`: the window's x to press, instead of its middle."""
    o, d = window_rect(a.p.pid), rect(a, f"s-divider-{pane}")
    assert d, f"the pane {pane} is hidden, so it has no divider"
    x, y = int(o["x"] + (d[0] + d[2] / 2 if at is None else at)), int(o["y"] + d[1] + d[3] / 2)
    assert o["x"] <= x < o["x"] + o["width"] and o["y"] <= y < o["y"] + o["height"], (pane, x, y, o)
    raw("move", x, y)
    time.sleep(0.15)
    raw("down")
    # A busy app has answered the press by then: from there on a share is a width too (splitView.tsx).
    time.sleep(0.15)
    for start, way in ((0, travel), (travel, -back if travel > 0 else back)):
        n = abs(way) // step
        for i in range(1, n + 1):
            raw("move", x + start + round(way * i / n), y)
            time.sleep(1 / 60)
    time.sleep(0.15)
    if end == "Escape":
        key("Escape")
    if end:
        raw("up")
        time.sleep(SETTLED_S)


def frames(a, act, wait=SLIDE_S):
    """Each frame drawn while `act` runs and for `wait` after: when it began, and the panes' rects."""
    a.inspect.call("lists", record=True)
    time.sleep(0.05)
    act()
    time.sleep(wait)
    drawn = a.inspect.call("lists", record=False).get("drawn") or []
    return [(f["at"], [f["nodes"][f"s-{p}"]["rect"] for p in PANES]) for f in drawn if all(f"s-{p}" in f["nodes"] for p in PANES)]


def behind(a, drawn, step):
    """The frames that show less travel than the moves handled before they began, `step` points each,
    as the table's check counts it (table_columns.py); `drawn`: when each began, and its travel."""
    inputs = a.inspect.call("drags").get("inputs", [])
    down = max((i for i, m in enumerate(inputs) if m.get("phase") == "down"), default=len(inputs))
    # Moves that reach the window in one frame are merged into the last: the n-th went n steps or more.
    handled = [(m["input"] + m["ui"], step * (k + 1)) for k, m in enumerate(m for m in inputs[down:] if m.get("phase") == "move")]
    late = []
    for at, travel in drawn:
        due = [t for w, t in handled if w < at - 5]
        if due and travel < due[-1] - 0.1:
            late.append([round(travel, 1), due[-1]])
    return len(handled), late


def apart(rects):
    """The frames in which a pane does not begin where the one before it ends; after the sidebar, by
    as much as the window's edge may stand between (T3163)."""
    return [r for r in rects if any(not -0.6 <= q[0] - p[0] - p[2] <= (8.6 if i == 0 else 0.6) for i, (p, q) in enumerate(zip(r, r[1:])))]


def places_of(values):
    return [v for i, v in enumerate(values) if i == 0 or abs(v - values[i - 1]) > 0.05]


def room_checks():
    """Each way of sharing in ten widths, and in windows too narrow, one after another in one window."""
    wide = [800, 850, 900, 950, 1000, 1050, 1100, 1200, 1300, 1400]
    cases = {
        "files": (lambda w: [200, w - 500, 300], [(740, [200, 260, 280]), (680, [200, 260, 220]), (630, [170, 260, 200])]),
        "messages": (lambda w: [200, *([w - 460, 260] if (w - 200) * 0.4 < 260 else [(w - 200) * 0.6, (w - 200) * 0.4])],
                     [(780, [200, 320, 260]), (760, [200, 300, 260]), (730, [170, 300, 260])]),
        "mail": (lambda w: [200, min(320, w - 500), w - 200 - min(320, w - 500)], [(780, [200, 280, 300]), (720, [200, 220, 300]), (690, [170, 220, 300])]),
    }
    for panes, (want, narrow) in cases.items():
        with window(panes, wide[0]) as a:
            wrong = []
            for w in wide:
                resize(a, w)
                if not near(widths(a), want(w)):
                    wrong.append({"window": w, "want": want(w), "drawn": widths(a)})
            check(f"split.{panes}.ten-widths", not wrong, wrong or [wide, widths(a)])
            wrong = []
            for w, least in narrow:
                resize(a, w)
                if not near(widths(a), least, 1):
                    wrong.append({"window": w, "want": least, "drawn": widths(a)})
            check(f"split.{panes}.gives-way-in-order", not wrong, wrong or narrow)
            if panes == "files":
                resize(a, 680)
                toggle(a, "last")
                without = widths(a)
                toggle(a, "last")
                check("split.files.preview-hidden-and-back-at-680", near(without, [200, 480, 0]) and near(widths(a), [200, 260, 220], 1), [without, widths(a)])
            resize(a, 1000)
            check(f"split.{panes}.wide-again", near(widths(a), want(1000)) and told(a) == [] and kept(a)["sizes"] == {}, [widths(a), told(a), kept(a)])
            starts = [rect(a, "s-main-panel")[0]]
            toggle(a, "places")
            hidden = widths(a)
            starts.append(rect(a, "s-main-panel")[0])
            grown = {"files": [0, 692, 300], "messages": [0, 595.2, 396.8], "mail": [0, 320, 672]}[panes]
            toggle(a, "places")
            check(f"split.{panes}.sidebar-hidden-and-back", near(hidden, grown) and near(widths(a), want(1000)), [hidden, widths(a)])
            # Beside a sidebar its divider is the space; without one the first panel is inset as at the end.
            check(f"split.{panes}.first-panel-inset", near(starts, [200, 8]), starts)


def drag_checks():
    with window("files") as a:
        drag(a, "places", 24)
        check("split.drag.sidebar", near(widths(a), [224, 476, 300], 0.1) and told(a) == ["places=224"], [widths(a), told(a)])
        drag(a, "last", -42)
        check("split.drag.trailing", near(widths(a), [224, 434, 342], 0.1) and told(a)[1:] == ["last=342"], [widths(a), told(a)])
        drag(a, "last", -400)
        check("split.drag.stops-at-the-others-least", near(widths(a), [224, 260, 516], 0.1) and told(a)[2:] == ["last=516"], [widths(a), told(a)])
        # The pointer is 114 points from hiding it all: over half of 200.
        drag(a, "last", 402)
        check("split.drag.stops-at-its-least", near(widths(a), [224, 576, 200], 0.1) and told(a)[3:] == ["last=200"], [widths(a), told(a)])
        before = len(told(a))
        drag(a, "last", 150, end="Escape")
        check("split.drag.escape-restores", near(widths(a), [224, 576, 200], 0.1) and len(told(a)) == before, [widths(a), told(a)])
        drag(a, "last", -60, back=60)
        drag(a, "places", -180, back=180)
        check("split.drag.there-and-back-says-nothing", near(widths(a), [224, 576, 200], 0.1) and len(told(a)) == before, [widths(a), told(a)])
        rects = [r for _, r in frames(a, lambda: drag(a, "last", 150))]
        after = widths(a)
        # Hidden at the release: what was drawn last is what stays, and nothing slides after it.
        steps = places_of([r[2][2] for r in rects])
        check("split.drag.hides-past-half", near(after, [224, 776, 0], 0.1) and told(a)[before:] == ["last:hidden"] and kept(a)["sizes"]["last"] == 200
              and steps[-2:-1] == [200.0], {"widths": after, "told": told(a), "drawn": steps[-4:]})
        toggle(a, "last")
        drag(a, "places", -168)
        check("split.drag.sidebar-hides-past-half", near(widths(a), [0, 792, 200], 0.1) and told(a)[before + 1:] == ["places:hidden"], [widths(a), told(a)])
        toggle(a, "places")
        check("split.drag.back-as-wide-as-it-was", near(widths(a), [224, 576, 200], 0.1), widths(a))
        # Too narrow for what is kept (680): 20 further than its least comes back to where it began.
        resize(a, 640)
        narrow, before = widths(a), len(told(a))
        drag(a, "places", -12, back=12)
        resize(a, 1000)
        check("split.drag.there-and-back-in-a-narrow-window", near(narrow, [180, 260, 200], 1) and near(widths(a), [224, 576, 200], 0.1) and len(told(a)) == before,
              [narrow, widths(a), told(a)])
    with window("mail") as a:
        drag(a, "places", 30)
        check("split.drag.the-pane-between-keeps-its-width", near(widths(a), [230, 320, 450], 0.1) and told(a) == ["places=230"], [widths(a), told(a)])
        drag(a, "main", 180)
        check("split.drag.own-most-and-the-others-least", near(widths(a), [230, 470, 300], 0.1) and told(a)[1:] == ["main=470"], [widths(a), told(a)])
        resize(a, 1300)
        drag(a, "main", 60)
        check("split.drag.own-most", near(widths(a), [230, 480, 590], 0.1) and told(a)[2:] == ["main=480"], [widths(a), told(a)])
        # Its divider is at 710, and half of its least width at 340.
        drag(a, "main", -360)
        held = widths(a)
        drag(a, "main", -120)
        check("split.drag.the-pane-between-hides-past-half", near(held, [230, 220, 850], 0.1) and near(widths(a), [230, 0, 1070], 0.1) and told(a)[3:] == ["main=220", "main:hidden"],
              [held, widths(a), told(a)])
    for panes, pane, travel, edge in (("files", "places", 60, 1), ("files", "last", -90, 2), ("messages", "last", -90, 2)):
        with window(panes, SPLIT_BUSY="1") as a:
            drawn = frames(a, lambda: drag(a, pane, travel, step=3))
            rects = [r for _, r in drawn]
            way = 1 if travel > 0 else -1
            went = [way * (r[edge][0] - rects[0][edge][0]) for r in rects]
            moves, late = behind(a, [(at, w) for (at, _), w in zip(drawn, went)], 3)
            back = [(p, q) for p, q in zip(went, went[1:]) if q < p - 0.1]
            check(f"split.drag.busy-app.{panes}-{pane}", moves > 5 and len(places_of(went)) > 3 and not late and not back and not apart(rects)
                  and abs(went[-1] - abs(travel)) < 0.6,
                  {"moves": moves, "places": len(places_of(went)), "behind": late[:5], "back": back[:5], "apart": apart(rects)[:3], "at the end": went[-1:]})


def edge_picture(a, folder, name):
    """The window's pixels around the last divider, with the pointer and the focus away from it."""
    return edge_picture_of(a, folder, name, "last")


def edge_picture_of(a, folder, name, pane):
    o, d = window_rect(a.p.pid), rect(a, f"s-divider-{pane}")
    raw("move", o["x"] + 300, o["y"] + 300)
    a.action("toggle-places", "focus")
    time.sleep(0.3)
    path = os.path.join(folder, f"{name}.png")
    a.inspect.call("snapshot", path=path, rect=[int(d[0]) - 12, int(d[1]), 32, int(d[3])])
    return Image.open(path).convert("RGB").tobytes()


def kept_checks():
    folder = tempfile.mkdtemp(prefix="kit-split-")
    for panes, travel in (("files", -37), ("messages", -37), ("messages", 53)):
        with window(panes, 1037) as a:
            drag(a, "last", travel)
            said, seen, was = kept(a), [rect(a, f"s-{p}") for p in PANES], edge_picture(a, folder, "before")
        with window(panes, 1037, SPLIT_KEPT=json.dumps(said)) as a:
            again, now = [rect(a, f"s-{p}") for p in PANES], edge_picture(a, folder, "after")
        whole = seen[2][2]
        check(f"split.kept.same-pixels.{panes}.{travel}", "last" in said["sizes"] and abs(whole - round(whole)) < 0.01 and now == was
              and all(near(p, q, 0.01) for p, q in zip(seen, again)), {"kept": said, "before": seen, "after": again, "same picture": now == was})
    # 0.4 of these 600 points is 240, and the pane is drawn at its least, 260.
    with window("messages", 800) as a:
        first = widths(a)
        xs = [r[2][0] for _, r in frames(a, lambda: drag(a, "last", -24, step=3))]
        went = widths(a)
        share = kept(a)["sizes"].get("last", 0)
        check("split.kept.from-its-least", near(first, [200, 340, 260], 0.1) and near(went, [200, 316, 284], 0.1) and abs(share - 284 / 600) < 1e-6
              and max(xs) <= 540.1 and abs(xs[-1] - 516) < 0.1, {"first": first, "after": went, "share": share, "places": places_of(xs)})
        resize(a, 1200)
        check("split.kept.the-ratio-seen", near(widths(a), [200, 1000 * 316 / 600, 1000 * 284 / 600]), widths(a))
        drag(a, "places", 60)
        check("split.kept.sidebar-drag-keeps-the-ratio", near(widths(a), [260, 940 * 316 / 600, 940 * 284 / 600]) and told(a)[1:] == ["places=260"], [widths(a), told(a)])


def slide(name, a, act, pick, way):
    rects = [r for _, r in frames(a, act)]
    at = places_of([pick(r) for r in rects])
    # Two places on the way at least: a slow machine draws few of them, and a jump has none.
    check(f"split.slide.{name}", len(at) > 3 and all((q - p) * way > 0 for p, q in zip(at, at[1:])) and not apart(rects),
          {"places": [round(v, 1) for v in at], "apart": apart(rects)[:3]})


def double_press(a, pane):
    o, d = window_rect(a.p.pid), rect(a, f"s-divider-{pane}")
    raw("move", o["x"] + d[0] + d[2] / 2, o["y"] + d[1] + d[3] / 2)
    time.sleep(0.15)
    for _ in range(2):
        raw("down")
        time.sleep(0.03)
        raw("up")
        time.sleep(0.06)


def slide_checks():
    with window("files") as a:
        start = lambda r: r[1][0]
        slide("sidebar-hidden", a, lambda: a.action("toggle-places"), start, -1)
        slide("sidebar-back", a, lambda: a.action("toggle-places"), start, 1)
        slide("sidebar-double-press", a, lambda: double_press(a, "places"), start, -1)
        check("split.slide.double-press-told", told(a) == ["places:hidden"], told(a))
        toggle(a, "places")
        end = lambda r: r[1][2]
        slide("preview-hidden", a, lambda: a.action("toggle-last"), end, 1)
        slide("preview-back", a, lambda: a.action("toggle-last"), end, -1)
    with window("messages") as a:
        slide("thread-hidden", a, lambda: a.action("toggle-last"), lambda r: r[1][2], 1)
        slide("thread-back", a, lambda: a.action("toggle-last"), lambda r: r[1][2], -1)


def keys_checks():
    at = lambda want: (wait_for(lambda: focused(a) == [want], tries=4), focused(a))[1]

    def tabs(stops, press="Tab"):
        wrong = []
        for want in stops:
            key(press)
            got = at(want)
            if got != [want]:
                wrong.append({"want": want, "got": got})
        return wrong

    says = lambda pane: {k: node(a, f"s-divider-{pane}").get(k) for k in ("role", "label", "value", "min", "max")}
    with window("files") as a:
        a.action("toggle-last", "focus")
        order = ["s-divider-places", "side", "s-divider-last", "items", "inside"]
        wrong = tabs(order) + tabs(order[-2::-1], "shift+Tab")
        check("split.keys.order", not wrong, wrong or order)
        a.action("s-divider-places", "focus")
        first = says("places")
        for k in ("Right", "Right", "Left", "Right"):
            key(k)
        check("split.keys.arrows", near(widths(a), [202, 498, 300], 0.1) and told(a) == [f"places={w}" for w in (201, 202, 201, 202)], [widths(a), told(a)])
        a.action("s-divider-last", "focus")
        second, before = says("last"), len(told(a))
        for k in ("Right", "Right", "Right"):
            key(k)
        third = says("last")
        # The keys move the divider their way, and the pane before it is the one it names.
        check("split.keys.trailing-arrows", near(widths(a), [202, 501, 297], 0.1) and told(a)[before:] == ["last=299", "last=298", "last=297"], [widths(a), told(a)])
        said = [first, second, third]
        number = lambda v: float(re.sub(r"[^\d.]", "", str(v))) if v is not None else None
        check("split.keys.says", [s["role"] for s in said] == ["separator"] * 3 and [s["label"] for s in said] == ["Places Width", "Files Width", "Files Width"]
              and [number(s["value"]) for s in said] == [200, 498, 501], said)
        key("Home")
        least = widths(a)
        key("End")
        check("split.keys.home-end", near(least, [202, 260, 538], 0.1) and near(widths(a), [202, 598, 200], 0.1), [least, widths(a)])
        before = len(told(a))
        key("End")
        check("split.keys.at-the-end-says-nothing", len(told(a)) == before, told(a)[before:])
        key("Return")
        time.sleep(SLIDE_S)
        check("split.keys.return-hides", told(a)[before:] == ["last:hidden"] and near(widths(a), [202, 798, 0], 0.1) and at("items") == ["items"], [told(a), widths(a), focused(a)])
        a.action("toggle-last", "focus")
        wrong = tabs(["s-divider-places", "side", "items", "toggle-places"])
        check("split.keys.hidden-is-passed-over", not wrong, wrong)
        toggle(a, "last")
        a.action("side", "focus")
        toggle(a, "places")
        check("split.keys.focus-leaves-the-hidden-pane", at("items") == ["items"], focused(a))
        toggle(a, "last")
        check("split.keys.focus-stays-elsewhere", focused(a) == ["items"], focused(a))


def focus_checks():
    def lands(a, list_id):
        """Whether the focus is on the list `list_id`, and Down then moves in it and in no other."""
        wait_for(lambda: focused(a) == [list_id], tries=8)
        got, before = focused(a), len(told(a))
        key("Down")
        wait_for(lambda: len(told(a)) > before, tries=8)
        moved = told(a)[before:]
        return got == [list_id] and len(moved) == 1 and moved[0].startswith(f"{list_id}:"), {"focus": got, "moved": moved}

    def by_the_divider(a, pane="places"):
        a.action(f"s-divider-{pane}", "focus")
        key("Return")
        time.sleep(SLIDE_S)

    with window("lists", SPLIT_TARGET="second") as a:
        by_the_divider(a)
        check("split.focus.to-the-named-list", *lands(a, "second"))
        toggle(a, "places")
        a.action("side", "focus")
        toggle(a, "places")
        check("split.focus.from-inside-the-pane", *lands(a, "second"))
        a.action("inside", "focus")
        toggle(a, "last")
        check("split.focus.from-the-trailing-pane", *lands(a, "second"))
        toggle(a, "places")
        toggle(a, "last")
        a.action("first", "focus")
        toggle(a, "places")
        check("split.focus.hidden-without-it-moves-nothing", *lands(a, "first"))
    for name, target in (("no-name", None), ("an-empty-ref", "empty"), ("a-name-in-another-pane", "elsewhere"), ("a-name-that-takes-no-focus", "bare")):
        with window("lists", SPLIT_TARGET=target) as a:
            by_the_divider(a)
            check(f"split.focus.{name}", *lands(a, "first"))


def sidebar_checks():
    """The window's x of a press, and whether the sidebar follows it 12 points; back by the keys."""
    def follows(a, x):
        before = widths(a)[0]
        drag(a, "places", 12, at=x)
        got = widths(a)[0] - before
        if got:
            drag(a, "places", -12)
        return round(got, 1)

    with window("own") as a:
        got = {x: follows(a, x) for x in (187, 191, 195, 199, 201)}
        check("split.room.any-content", got == {187: 0, 191: 12, 195: 12, 199: 12, 201: 0}, got)
    with window("files", WAYLAND_DEBUG="client") as a:
        got = {x: follows(a, x) for x in (187, 191, 195, 199, 201)}
        check("split.room.between-the-items-and-the-panel", got == {187: 0, 191: 12, 195: 12, 199: 12, 201: 0}, got)
        o = window_rect(a.p.pid)

        def shape_at(x, y):
            raw("move", o["x"] + x, o["y"] + y)
            time.sleep(0.25)
            shapes = SHAPE.findall(open(a.err_path, errors="replace").read())
            return int(shapes[-1]) if shapes else None
        d = rect(a, "s-divider-last")
        shapes = {"row": shape_at(100, 300), "sidebar's divider": shape_at(195, 300), "panel": shape_at(260, 300), "gap": shape_at(d[0] + d[2] / 2, 300),
                  "in the preview": shape_at(d[0] + 40, 300)}
        check("split.pointer-shape", [s == COL_RESIZE for s in shapes.values()] == [False, True, False, True, False] and None not in shapes.values(), shapes)

        def scroll(x):
            raw("move", o["x"] + x, o["y"] + 300)
            time.sleep(0.1)
            y = bounds(a, "side-p6")[1]
            for _ in range(3):
                pointer("scroll", 40)
            time.sleep(0.12)
            return round(y - (bounds(a, "side-p6") or [0, 0])[1], 1)
        over_row = scroll(100)
        time.sleep(BAR_S)
        pointer("scroll", -20000)
        time.sleep(BAR_S)
        over_divider = scroll(195)
        check("split.room.wheel", over_row > 20 and over_divider == over_row, {"over a row": over_row, "over the divider": over_divider})
        # The bar still shows: the press is its own, and pages or drags the list.
        shown = widths(a)[0]
        raw("down")
        for i in range(1, 7):
            raw("move", o["x"] + 195 + 2 * i, o["y"] + 300)
            time.sleep(1 / 60)
        raw("up")
        time.sleep(SETTLED_S)
        during = widths(a)[0]
        raw("move", o["x"] + 100, o["y"] + 300)
        time.sleep(BAR_S)
        check("split.room.a-bar-that-shows-is-the-list-s", during == shown and follows(a, 195) == 12, {"with the bar": [shown, during], "after it": widths(a)})


def sizes_told(entry):
    """One call of onResize: {pane: size}."""
    return {k: float(v) for k, v in (part.split("=") for part in entry.split("+"))}


def close(got, want):
    return set(got) == set(want) and all(abs(got[k] - want[k]) < 1e-6 for k in want)


# The window's edge before the first panel, where no sidebar stands (T3163): a window this much wider
# than the room named gives the panes that room.
EDGE = 8


def shares_checks():
    folder = tempfile.mkdtemp(prefix="kit-split-")
    with window("three", 1000 + EDGE) as a:
        wrong = []
        for w, want in ((1000, [500, 300, 200]), (1200, [600, 360, 240]), (1400, [700, 420, 280]), (900, [450, 270, 180 + 20]),
                        (800, [375, 225, 200]), (560, [160, 200, 200]), (1000, [500, 300, 200])):
            # At 900 the last one would be 180, under its least: the two with shares divide the other 700.
            want = [437.5, 262.5, 200] if w == 900 else want
            resize(a, w + EDGE)
            if not near(widths(a), want, 1):
                wrong.append({"window": w, "want": want, "drawn": widths(a)})
        check("split.shares.ratios-in-every-width", not wrong and told(a) == [], wrong or told(a))
        rects = [r for _, r in frames(a, lambda: drag(a, "places", 60))]
        said = told(a)
        check("split.shares.two-of-three", near(widths(a), [560, 240, 200], 0.1) and len(said) == 1 and close(sizes_told(said[0]), {"places": 0.56, "main": 0.24})
              and len(places_of([r[0][2] for r in rects])) > 3 and not apart(rects) and all(abs(r[2][0] - EDGE - 800) < 0.6 and abs(r[2][2] - 200) < 0.6 for r in rects),
              {"widths": widths(a), "told": said, "apart": apart(rects)[:3], "third": places_of([r[2][2] for r in rects])})
        drag(a, "places", 200)
        check("split.shares.stops-at-the-neighbor-s-least", near(widths(a), [600, 200, 200], 0.1), widths(a))
        drag(a, "places", -40)
        drag(a, "places", -80)
        # The second divider is before the pane that takes the rest, which is at its least.
        before = len(told(a))
        drag(a, "main", 60)
        check("split.shares.rest-at-its-least", near(widths(a), [480, 320, 200], 0.6) and len(told(a)) == before, [widths(a), told(a)[before:]])
        drag(a, "main", -60)
        said = [sizes_told(t) for t in told(a)[before:]]
        check("split.shares.beside-the-rest", near(widths(a), [480, 260, 260], 0.1) and len(said) == 1 and close(said[0], {"main": 0.26}), [widths(a), said])
        before = len(told(a))
        drag(a, "places", 60, end="Escape")
        check("split.shares.escape", near(widths(a), [480, 260, 260], 0.1) and len(told(a)) == before, [widths(a), told(a)[before:]])
        a.action("s-divider-places", "focus")
        was = node(a, "s-divider-places").get("value")
        key("Right")
        time.sleep(SETTLED_S)
        said = [sizes_told(t) for t in told(a)[before:]]
        now = node(a, "s-divider-places").get("value")
        check("split.shares.keys", near(widths(a), [481, 259, 260], 0.1) and len(said) == 1 and close(said[0], {"places": 0.481, "main": 0.259}) and was != now,
              [widths(a), said, was, now])
        resize(a, 1200 + EDGE)
        check("split.shares.the-new-ratio", near(widths(a), [577.2, 310.8, 312], 1), widths(a))
        resize(a, 1037)
        drag(a, "places", -37)
        said, seen, was = kept(a), [rect(a, f"s-{p}") for p in PANES], edge_picture_of(a, folder, "before", "main")
    with window("three", 1037, SPLIT_KEPT=json.dumps(said)) as a:
        again, now = [rect(a, f"s-{p}") for p in PANES], edge_picture_of(a, folder, "after", "main")
    check("split.shares.same-pixels", now == was and all(near(p, q, 0.01) for p, q in zip(seen, again)),
          {"kept": said, "before": seen, "after": again, "same picture": now == was})


def even_checks():
    with window("three", 1000 + EDGE) as a:
        first = [r for _, r in frames(a, lambda: drag(a, "places", 0), wait=0.1)]
        check("split.even.one-press-moves-nothing", first and all(near(r[i], first[0][i], 0.01) for r in first for i in range(3)) and told(a) == [],
              [first[:1], first[-1:], told(a)])
        rects = [r for _, r in frames(a, lambda: double_press(a, "places"))]
        said = [sizes_told(t) for t in told(a)]
        went = places_of([r[0][2] for r in rects])
        check("split.even.two-of-three", near(widths(a), [400, 400, 200], 0.6) and len(said) == 1 and close(said[0], {"places": 0.4, "main": 0.4})
              and all(q <= p for p, q in zip([500] + went, went)) and not apart(rects) and all(abs(r[2][2] - 200) < 0.6 for r in rects),
              {"widths": widths(a), "told": said, "first pane": went, "apart": apart(rects)[:3]})
        double_press(a, "places")
        time.sleep(SLIDE_S)
        check("split.even.again-says-nothing", near(widths(a), [400, 400, 200], 0.6) and len(told(a)) == 1, [widths(a), told(a)])
        double_press(a, "main")
        time.sleep(SLIDE_S)
        said = [sizes_told(t) for t in told(a)[1:]]
        check("split.even.beside-the-rest", near(widths(a), [400, 300, 300], 0.6) and len(said) == 1 and close(said[0], {"main": 0.3}), [widths(a), said])
        a.action("s-divider-places", "focus")
        was, before = node(a, "s-divider-places").get("value"), len(told(a))
        key("Return")
        time.sleep(SLIDE_S)
        said = [sizes_told(t) for t in told(a)[before:]]
        now = node(a, "s-divider-places").get("value")
        check("split.even.return", near(widths(a), [350, 350, 300], 0.6) and len(said) == 1 and close(said[0], {"places": 0.35, "main": 0.35}) and was != now,
              [widths(a), said, was, now])
    with window("files", SPLIT_FIXED="1") as a:
        double_press(a, "last")
        time.sleep(SLIDE_S)
        a.action("s-divider-last", "focus")
        key("Return")
        time.sleep(SLIDE_S)
        check("split.even.a-width-stays", near(widths(a), [200, 500, 300], 0.1) and told(a) == [], [widths(a), told(a)])


def panels(a, ids):
    """The panels as they are seen: [x, width] of each."""
    return [[round(v, 2) for v in ((rect(a, f"s-{p}-panel") or [0, 0, 0])[0::2])] for p in ids]


def same(a, ids):
    got = [w for _, w in panels(a, ids)]
    return max(got) - min(got) <= 0.5


def panels_checks():
    """Equal shares are equal panels (T3163), also where the window's edge is before the first one."""
    third = json.dumps({"sizes": {"places": 1 / 3, "main": 1 / 3}, "hidden": {}})
    for name, panes, ids, env in (("two", "two", ("places", "main"), {}),
                                  ("three", "three", ("places", "main", "last"), {"SPLIT_KEPT": third})):
        with window(panes, 1079, **env) as a:
            drawn = panels(a, ids)
            # 8 at the window's start, between two and at its end.
            check(f"split.panels.{name}.fresh", same(a, ids) and abs(drawn[0][0] - 8) < 0.5 and abs(sum(drawn[-1]) - 1071) < 0.5, drawn)
            drag(a, "places", 60)
            double_press(a, "places")
            time.sleep(SLIDE_S)
            check(f"split.panels.{name}.double-press", same(a, ids[:2]), panels(a, ids))
            drag(a, "places", -60)
            a.action("s-divider-places", "focus")
            key("Return")
            time.sleep(SLIDE_S)
            check(f"split.panels.{name}.return", same(a, ids[:2]), panels(a, ids))
            if panes == "three":
                # The second divider leaves out the window's edge, and its two are equal too.
                drag(a, "main", 40)
                double_press(a, "main")
                time.sleep(SLIDE_S)
                check("split.panels.three.beside-the-rest", same(a, ids[1:]), panels(a, ids))
    halves = json.dumps({"sizes": {"last": 0.5}, "hidden": {}})
    with window("messages", SPLIT_KEPT=halves) as a:
        ids = ("main", "last")
        before = panels(a, ids)
        check("split.panels.sidebar.fresh", same(a, ids) and before == [[200, 392], [600, 392]], before)
        # The edge comes with the sidebar's slide, not at its start or end: at every frame it is the
        # part of 8 that the part of the sidebar's 200 that has left makes.
        for name in ("hidden", "back"):
            seen = [r for _, r in frames(a, lambda: a.action("toggle-places"))]
            wrong = [[r[0][0], r[0][2], r[1][0]] for r in seen if abs(r[1][0] - r[0][0] - r[0][2] - 8 * (1 - r[0][2] / 200)) > 0.6 or r[0][0] > 0.01]
            check(f"split.panels.sidebar.slide-{name}", len(places_of([r[1][0] for r in seen])) > 3 and not wrong, wrong[:4] or places_of([r[1][0] for r in seen]))
            if name == "hidden":
                drawn = panels(a, ids)
                check("split.panels.sidebar.hidden", same(a, ids) and abs(drawn[0][0] - 8) < 0.5, drawn)
        check("split.panels.sidebar.shown-again", panels(a, ids) == before, panels(a, ids))
    with window("two", SPLIT_DIVIDED="1") as a:
        drawn = panels(a, ("places", "main"))
        check("split.panels.divided", same(a, ("places", "main")) and drawn[0][0] == 0 and abs(sum(drawn[1]) - 1000) < 0.5, drawn)


def main():
    only = sys.argv[1:]
    for run in (room_checks, drag_checks, kept_checks, slide_checks, keys_checks, focus_checks, sidebar_checks, shares_checks, even_checks, panels_checks):
        if not only or run.__name__ in only:
            t = time.time()
            run()
            print(f"INFO {run.__name__}: {time.time() - t:.0f} s", flush=True)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
