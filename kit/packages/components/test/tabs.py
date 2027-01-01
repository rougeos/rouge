#!/usr/bin/env python3
"""The tabs (T2814), in test/app/tabs.tsx, with real pointer and keyboard input.

- `.add`, `.select`, `.arrows`, `.home-end`, `.delete`, `.close`: a tab is added by the New button,
  chosen by a press, by the arrows, Home and End, closed by Delete and by its close button, and the
  selection goes to the neighbor when the selected one closes.
- `.kept`, `.asks`, `.later`: the app may keep a tab it is asked to close, or close it after asking:
  the focus stays on it until it has gone, and is never lost.
- `.last`, `.lone`: the last tab closed, and a lone tab hidden: the focus goes to the New button.
- `.quick`: a close and an add one after the other.
- `.many`, `.scroll`: with more tabs than fit the selected one is in view; the wheel and two fingers
  scroll the row and choose nothing.
- `.resize`: the window narrower and wider, also while a tab grows.
- `.reduced`: with Reduce Motion a tab is added and closed at once.
- `.names`: a long, an empty, an emoji and a right-to-left name.
- `.a11y`, `.atspi`: the tree's roles and names, and what AT-SPI reads.
There is no right-to-left run: the framework does not mirror a layout yet (docs/protocol.md), so
the row stands as in English; a right-to-left name in it is in `.names`.

Linux, in the headless session: python3 tabs.py. Exit status: the number of failures."""
import json, os, subprocess, sys, time, traceback

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find, pointer  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, wait_for  # noqa: E402
from reading import out, walk, focused  # noqa: E402

OUT = os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results", "tabs")
IDS = [f"t{i}" for i in range(1, 6)] + [f"m{i}" for i in range(1, 15)] + [f"n{i}" for i in range(1, 8)] \
    + ["long", "empty", "emoji", "hebrew", "mixed", "plain", "marked", "picture", "bare", "longBare"]
WATCH = ",".join([f"tabs-{i}-{p}" for i in IDS for p in ("place", "title", "leading", "trailing", "cross")] + ["tabs-raised"])
SIZE = (760, 320)


class Tabs:
    """One run of the app."""

    def __init__(self, prefix):
        self.p = prefix
        env = {"KIT_WATCH_DRAWN": WATCH}
        self.a = App(bundle=os.path.join(HERE, "app", "dist", "tabs.mjs"), size=f"{SIZE[0]}x{SIZE[1]}", env=env)
        self.a.wait_first_frame()
        self.a.wait_sockets()
        self.settle()

    def check(self, name, ok, seen):
        check(f"{self.p}.{name}", bool(ok), seen)

    def settle(self, s=0.8):
        self.a.inspect.idle(5)
        time.sleep(s)

    def node(self, id):
        return find(self.a.tree(), id)

    def box(self, id):
        """Where `id` is drawn, in the window: a scrolled row's tabs too."""
        got = (self.a.inspect.call("drawn", ids=[id]) or {}).get(id)
        return got["bounds"] if got else (self.node(id) or {}).get("bounds")

    def move(self, id):
        from kitapp import window_rect
        b, o = self.box(id), window_rect(self.a.p.pid)
        pointer("move", int(o["x"] + b[0] + b[2] / 2), int(o["y"] + b[1] + b[3] / 2))

    def press(self, id, wait=0.4):
        self.move(id)
        pointer("click")
        time.sleep(wait)

    def tabs(self):
        """The ids of the tabs in the tree, in its order, and their nodes."""
        return [(n["id"][len("tabs-"):], n) for n in walk(self.a.tree()) if n.get("role") == "tab"]

    def ids(self):
        return [i for i, _ in self.tabs()]

    def selected(self):
        return [i for i, n in self.tabs() if n.get("selected") or "selected" in (n.get("states") or [])]

    def focus(self):
        return [str(i).removeprefix("tabs-") for i in focused(self.a)]

    def log(self):
        return [line for line in (out(self.a, "log") or "").split(";") if line]

    def reset(self, name="five", closing="now"):
        self.press(f"set-{name}", 0.2)
        self.press(f"closing-{closing}", 0.2)
        self.press("clear", 0.2)
        self.away()
        self.settle()

    def away(self):
        from kitapp import window_rect
        o = window_rect(self.a.p.pid)
        pointer("move", int(o["x"] + o["width"] / 2), int(o["y"] + o["height"] - 8))

    def shot(self, name):
        for mode, is_dark in (("light", False), ("dark", True)):
            self.a.inspect.call("appearance", dark=is_dark)
            self.settle(0.3)
            self.a.inspect.call("snapshot", path=os.path.join(OUT, f"{self.p}-{name}.{mode}.png"))
        self.a.inspect.call("appearance", dark=False)
        self.settle(0.2)

    def places(self, ids=None):
        """Each tab's place as drawn, [x, width]."""
        ids = ids or self.ids()
        got = self.a.inspect.call("drawn", ids=[f"tabs-{i}-place" for i in ids]) or {}
        return {i: [round(v, 1) for v in (got[f"tabs-{i}-place"]["bounds"][0], got[f"tabs-{i}-place"]["bounds"][2])]
                for i in ids if got.get(f"tabs-{i}-place")}

    def recorded(self, act, wait=1.0, with_raised=False):
        """The tab places in every frame presented while `act` and what follows it play, and with them
        the selected tab's shape where `with_raised`."""
        self.settle(0.3)
        self.a.inspect.call("lists", record=True)
        time.sleep(0.05)
        act()
        time.sleep(wait)
        self.a.inspect.idle(5)
        self.a.inspect.present()
        run = self.a.inspect.call("lists", record=False)
        frames = []
        for f in run.get("drawn") or []:
            row = {k[5:-6]: [round(v["rect"][0], 1), round(v["rect"][2], 1)] for k, v in f["nodes"].items() if k.endswith("-place")}
            if with_raised and "tabs-raised" in f["nodes"]:
                v = f["nodes"]["tabs-raised"]["rect"]
                row["raised"] = [round(v[0], 1), round(v[2], 1)]
            frames.append(row)
        return frames

    def padding(self, name, shape, close):
        """The close button is 3pt from the top, the bottom and the end of the tab's shape."""
        a, b = self.box(shape), self.box(close)
        want, side = 3, a[3] - 6
        gaps = {"top": b[1] - a[1], "bottom": a[1] + a[3] - b[1] - b[3], "end": a[0] + a[2] - b[0] - b[2]}
        ok = abs(b[2] - side) <= 0.6 and abs(b[3] - side) <= 0.6 and all(abs(v - want) <= 0.6 for v in gaps.values())
        self.check(name, ok, {"side": [b[2], b[3]], "want": round(want, 1), **{k: round(v, 1) for k, v in gaps.items()}})

    def in_view(self, name):
        """The selected tab is whole inside the scroll area, and clear of its fade unless the row is at
        that end."""
        self.settle(0.6)
        sel, ids = self.selected(), self.ids()
        if len(sel) != 1:
            return self.check(name, False, {"selected": sel})
        view = self.box("tabs-scroller")
        at = self.places([sel[0], ids[0], ids[-1]])
        left, right = view[0] + 2, view[0] + view[2] - 2
        x, w = at[sel[0]]
        ends = [at[ids[0]], at[ids[-1]]]
        at_left, at_right = min(e[0] for e in ends) >= left - 1, max(e[0] + e[1] for e in ends) <= right + 1
        full = min(40, 0.12 * view[2])
        # Of the tab's drawn shape, 1pt in from its place at each side.
        before, after = x + 1 - view[0], view[0] + view[2] - x - w + 1
        ok = before >= 1.4 and after >= 1.4 and (at_left or before >= full - 0.6) and (at_right or after >= full - 0.6)
        self.check(name, ok, {"selected": sel[0], "before": round(before, 1), "after": round(after, 1), "fade": round(full, 1),
                              "row_at_left": at_left, "row_at_right": at_right})

    def resize(self, width):
        subprocess.run(["swaymsg", f"[pid={self.a.p.pid}]", "resize", "set", "width", str(width), "px"],
                       check=True, capture_output=True, timeout=10)

    def fills(self, name):
        """The tabs share the row equally and fill it (where they fit)."""
        self.settle(0.8)
        view = self.box("tabs-scroller")
        at = self.places()
        widths = [w for _, w in at.values()]
        total = sum(widths)
        ok = max(widths) - min(widths) <= 1.5 and abs(total - max(view[2] - 4, 100 * len(widths))) <= 2
        self.check(name, ok, {"row": view[2] - 4, "widths": widths})

    def stop(self):
        self.a.stop()


def never_breaks(frames):
    """Frames in which two tabs overlap or have a gap between them."""
    faults = []
    for i, f in enumerate(frames):
        row = sorted((x, w, k) for k, (x, w) in f.items() if w > 0.5)
        for (x1, w1, k1), (x2, _, k2) in zip(row, row[1:]):
            if abs(x1 + w1 - x2) > 1.5:
                faults.append([i, k1, k2, round(x2 - x1 - w1, 1)])
    return faults[:8]


def astray(frames):
    """Frames in which the selected tab's shape is not in one tab: 1pt in from it at each side."""
    faults = []
    for i, f in enumerate(frames):
        if "raised" in f:
            x, w = f["raised"]
            if not any(abs(x - px - 1) <= 1.5 and abs(w - max(pw - 2, 0)) <= 2.5 for k, (px, pw) in f.items() if k != "raised"):
                faults.append([i, f["raised"]])
    return faults[:8]


def widths_between(frames, id):
    """The widths `id` is drawn with over the frames."""
    return sorted({round(f[id][1]) for f in frames if id in f})


def input_checks(t):
    t.reset()
    frames = t.recorded(lambda: t.press("tabs-new", 0.0), with_raised=True)
    t.away()
    t.settle()
    shapes = [f.pop("raised", None) for f in frames]
    # The new tab is the selected one: its shape is in it while it grows.
    last = [dict(f, raised=r) for f, r in zip(frames, shapes) if r]
    t.check("add.selected-in-its-tab", len(last) > 4 and not astray(last), {"frames": len(last), "astray": astray(last)})
    t.check("add.button", t.ids() == ["t1", "t2", "t3", "t4", "t5", "n1"] and t.selected() == ["n1"] and t.log() == ["new"],
            [t.ids(), t.selected(), t.log()])
    t.check("add.moves", len(widths_between(frames, "n1")) > 4 and not never_breaks(frames),
            {"n1_widths": widths_between(frames, "n1"), "breaks": never_breaks(frames)})
    t.shot("six")

    # Another tab selected: its shape is there at once, with no frame between.
    t.reset()
    old = t.box("tabs-raised")
    frames = t.recorded(lambda: t.press("tabs-t4", 0.0), with_raised=True)
    t.away()
    t.settle()
    new = t.box("tabs-raised")
    at = sorted({f["raised"][0] for f in frames if "raised" in f})
    t.check("select.jumps", new[0] - old[0] > 100 and len(frames) > 0 and all(min(abs(x - old[0]), abs(x - new[0])) <= 1 for x in at),
            {"old": old[0], "new": new[0], "seen": at})
    t.move("tabs-t4")
    t.settle(0.4)
    t.padding("close.padding.selected", "tabs-raised", "tabs-t4-close")
    t.shot("pointer-on-selected")
    t.move("tabs-t2-close")
    t.settle(0.4)
    place, close = t.box("tabs-t2-place"), t.box("tabs-t2-close")
    gaps = [round(close[1] - place[1], 1), round(place[1] + place[3] - close[1] - close[3], 1), round(place[0] + place[2] - 1 - close[0] - close[2], 1)]
    want = 3
    t.check("close.padding.other", all(abs(v - want) <= 0.6 for v in gaps), [want, gaps])
    t.shot("pointer-on-close")
    t.away()

    t.reset()
    t.press("tabs-t3")
    t.check("select.press", t.selected() == ["t3"] and t.log() == ["select t3"], [t.selected(), t.log()])
    t.away()
    for name, k, want in (("right", "Right", "t4"), ("left", "Left", "t3")):
        key(k)
        t.settle(0.2)
        t.check(f"arrows.{name}", t.selected() == [want] and t.focus() == [want], [k, t.selected(), t.focus()])
    for name, k, want in (("end", "End", "t5"), ("home", "Home", "t1")):
        key(k)
        t.settle(0.2)
        t.check(f"home-end.{name}", t.selected() == [want] and t.focus() == [want], [k, t.selected(), t.focus()])
    t.shot("keyboard-focus")

    for k in ("Delete", "BackSpace"):
        t.reset()
        t.press("tabs-t3")
        key(k)
        t.settle()
        t.check(f"delete.{k.lower()}", t.ids() == ["t1", "t2", "t4", "t5"] and t.selected() == ["t4"] and t.focus() == ["t4"]
                and t.log() == ["select t3", "close t3 t4"], [t.ids(), t.selected(), t.focus(), t.log()])
    key("Delete")
    t.settle()
    key("Delete")
    t.settle()
    t.check("delete.again", t.ids() == ["t1", "t2"] and t.selected() == ["t2"] and t.focus() == ["t2"],
            [t.ids(), t.selected(), t.focus()])

    t.reset()
    t.press("tabs-t2-close")
    t.settle()
    t.check("close.button", t.ids() == ["t1", "t3", "t4", "t5"] and t.selected() == ["t1"] and t.log() == ["close t2 t3"],
            [t.ids(), t.selected(), t.log()])
    frames = t.recorded(lambda: t.press("tabs-t1-close", 0.0), with_raised=True)
    t.away()
    t.settle()
    t.check("close.selected-in-its-tab", len(frames) > 4 and not astray(frames[2:]), {"frames": len(frames), "astray": astray(frames[2:])})
    t.check("close.selected", t.selected() == ["t3"], [t.ids(), t.selected(), t.log()])
    t.press("tabs-t5")
    t.press("tabs-t5-close")
    t.settle()
    t.check("close.selected-at-the-end", t.selected() == ["t4"], [t.ids(), t.selected(), t.log()])
    # The focused tab closed with the pointer: the focus is on the selected one, or nowhere after a
    # press, as after any press beside it; never on a tab that is gone.
    t.reset()
    t.press("tabs-t2")
    t.press("tabs-t2-close")
    t.settle()
    t.check("close.focused-by-pointer", t.focus() in ([], ["t3"]) and t.selected() == ["t3"], [t.focus(), t.selected()])


def closing_checks(t):
    t.reset(closing="keeps")
    t.press("tabs-t3")
    key("Delete")
    t.settle()
    t.check("kept.focus-stays", t.ids() == ["t1", "t2", "t3", "t4", "t5"] and t.focus() == ["t3"] and t.selected() == ["t3"]
            and t.log() == ["select t3", "close t3 t4"], [t.focus(), t.selected(), t.log()])

    t.reset(closing="later")
    t.press("tabs-t3")
    key("Delete")
    t.check("later.focus-stays", t.focus() == ["t3"] and t.selected() == ["t3"], [t.focus(), t.selected()])
    time.sleep(0.8)
    t.settle()
    t.check("later.focus-moves", t.ids() == ["t1", "t2", "t4", "t5"] and t.focus() == ["t4"] and t.selected() == ["t4"],
            [t.ids(), t.focus(), t.selected()])

    t.reset(closing="asks")
    t.press("tabs-t3")
    key("Delete")
    t.settle()
    t.check("asks.dialog", t.node("ask-cancel") and t.focus() == ["ask-cancel"], [t.focus(), t.selected()])
    key("Escape")
    t.settle()
    t.check("asks.no", t.focus() == ["t3"] and t.selected() == ["t3"] and len(t.ids()) == 5, [t.focus(), t.selected(), t.ids()])
    key("Delete")
    t.settle()
    t.press("ask-confirm")
    t.settle()
    t.check("asks.yes", t.ids() == ["t1", "t2", "t4", "t5"] and t.selected() == ["t4"] and t.focus() == ["t4"],
            [t.ids(), t.focus(), t.selected()])

    # With Reduce Motion the tab is gone before the dialog has.
    t.reset(closing="asks")
    t.press("reduced")
    t.press("tabs-t3")
    key("Delete")
    t.settle()
    t.press("ask-confirm")
    t.settle()
    t.check("asks.yes-at-once", t.ids() == ["t1", "t2", "t4", "t5"] and t.focus() == ["t4"], [t.ids(), t.focus()])
    t.press("reduced")

    t.reset("one", closing="asks")
    t.press("tabs-t1")
    key("Delete")
    t.settle()
    t.press("ask-confirm")
    t.settle()
    t.check("asks.yes-last", t.ids() == [] and t.focus() == ["new"], [t.ids(), t.focus()])

    t.reset("one")
    t.press("tabs-t1")
    key("Delete")
    t.settle()
    t.check("last.delete", t.ids() == [] and t.log()[-1:] == ["close t1 -"] and t.focus() == ["new"], [t.ids(), t.log(), t.focus()])
    key("space")
    t.settle()
    t.check("last.new-again", len(t.ids()) == 1 and t.selected() == t.ids(), [t.ids(), t.selected(), t.log()])

    t.reset("two")
    t.press("hidden")
    t.press("tabs-t1")
    key("Delete")
    t.settle()
    t.check("lone.focus", t.ids() == [] and t.focus() == ["new"], [t.ids(), t.focus()])
    t.press("hidden")

    for wait in (0.1, 0.25):
        t.reset()
        t.press("tabs-t5")

        def act():
            t.press("tabs-t5-close", wait)
            t.press("tabs-new", 0.0)
        frames = t.recorded(act, 1.2)
        t.away()
        t.settle()
        new = t.ids()[-1]
        # The new tab grows beside the one still closing: each settles by its own spring, and nothing
        # moves far between two frames.
        jumps = [[i, k, p[k][0], q[k][0]] for i, (p, q) in enumerate(zip(frames, frames[1:])) for k in set(p) & set(q)
                 if q[k][1] > 0.5 and abs(q[k][0] - p[k][0]) > 30]
        t.check(f"quick.{int(wait * 1000)}ms", t.ids()[:-1] == ["t1", "t2", "t3", "t4"] and t.selected() == [new]
                and not jumps, [t.ids(), t.selected(), jumps[:8]])
        t.fills(f"quick.{int(wait * 1000)}ms.fills")


def many_checks(t):
    t.reset("many")
    t.shot("many-start")
    t.press("select-last")
    t.in_view("many.app-selects-last")
    t.shot("many-end")
    t.press("select-first")
    t.in_view("many.app-selects-first")
    frames = t.recorded(lambda: t.press("tabs-new", 0.0))
    t.away()
    t.in_view("many.added")
    t.check("many.add-no-jump", not never_breaks(frames), never_breaks(frames))
    t.press(f"tabs-{t.ids()[-1]}-close")
    t.in_view("many.closed")
    t.press("select-last")
    t.press(f"tabs-{t.ids()[-1]}")
    t.away()
    key("Home")
    t.in_view("many.home")
    key("End")
    t.in_view("many.end")
    for i in range(6):
        key("Left")
    t.in_view("many.left")

    # The wheel and two fingers, with the pointer on the row.
    for name, lines in (("wheel-down", ["scroll 120"]), ("wheel-across", ["hscroll 120"]),
                        ("fingers-across", ["swipe2 30 0 8 16"]), ("fingers-down", ["swipe 30 8 16"])):
        t.reset("many")
        t.press("select-first")
        t.settle()
        before = t.places(["m1"])["m1"][0]
        t.move("tabs-m3")
        pointer(lines[0])
        t.settle(1.5)
        after = t.places(["m1"])["m1"][0]
        moved = round(after - before, 1)
        t.check(f"scroll.{name}", t.selected() == ["m1"] and t.log() == [] and (moved != 0 if "across" in name else True),
                {"moved": moved, "selected": t.selected(), "log": t.log()})
        t.away()
    t.shot("many-scrolled")


def resize_checks(t):
    t.reset()
    t.press("tabs-t4")
    t.away()
    for width in (460, 1100, SIZE[0]):
        t.resize(width)
        t.settle()
        t.fills(f"resize.{width}")
        t.in_view(f"resize.{width}.selected")
    # A new width is no change of the tabs: each has its new width in the first frame. The room for
    # the row is what changes here (a window resized from outside is drawn at once in any case).
    for name in ("narrower", "wider"):
        old = t.places()
        frames = t.recorded(lambda: t.press("short", 0.0))
        t.away()
        t.settle()
        new = t.places()
        between = [[i, k, f[k][1]] for i, f in enumerate(frames) for k in f
                   if k in new and all(abs(f[k][1] - at[k][1]) > 1.5 for at in (old, new))]
        t.check(f"resize.no-glide.{name}", len(frames) > 0 and abs(new["t1"][1] - old["t1"][1]) > 2 and not between,
                {"frames": len(frames), "between": between[:6], "old": old["t1"], "new": new["t1"]})
    t.resize(460)
    t.settle()
    t.shot("narrow")
    t.press("tabs-new")
    t.in_view("resize.narrow-add")
    t.resize(SIZE[0])
    t.fills("resize.wide-again")
    for width in (1100, 500):
        t.reset()
        t.a.inspect.call("motion_scale", scale=0.1)
        t.press("tabs-new", 0.5)
        t.resize(width)
        time.sleep(0.5)
        t.a.inspect.call("motion_scale", scale=None)
        t.settle(1.5)
        t.fills(f"resize.while-growing-{width}")
        t.in_view(f"resize.while-growing-{width}.selected")
    t.resize(SIZE[0])
    t.settle()


def part_checks(t):
    """What a tab shows at its ends and under the pointer: the mark at the end gives way to the close
    button and stays where the tab cannot be closed, the words and icons brighten, nothing moves and
    nothing else is drawn."""
    from PIL import Image

    def opacity(name):
        got = (t.a.inspect.call("drawn", ids=[f"tabs-{name}"]) or {}).get(f"tabs-{name}")
        return got.get("opacity", 1) if got else 0

    def picture():
        path = os.path.join(OUT, "_part.png")
        t.a.inspect.call("snapshot", path=path)
        image = Image.open(path).convert("L")
        os.remove(path)
        return image, image.width / find(t.a.tree(), "kit-root")["bounds"][2]

    def cropped(image, scale, b):
        return image.crop((int(b[0] * scale), int(b[1] * scale), int((b[0] + b[2]) * scale), int((b[1] + b[3]) * scale)))

    def seen(id, parts):
        """The darkest and the lightest of each part of `id`, its box, and a pixel of the tab's fill."""
        image, scale = picture()
        out = {}
        for part in parts:
            b = t.box(f"tabs-{id}-{part}")
            out[part] = {"box": [round(v, 1) for v in b], "dark": cropped(image, scale, b).getextrema()[0],
                         "seen": opacity(f"{id}-{part}")}
        place = t.box(f"tabs-{id}-place")
        out["fill"] = image.getpixel((int((place[0] + place[2] / 2) * scale), int((place[1] + 2) * scale)))
        return out

    def hovered(id, parts):
        t.away()
        t.settle(0.6)
        rest = seen(id, parts)
        t.move(f"tabs-{id}")
        t.settle(0.6)
        over = seen(id, parts)
        over["cross"] = opacity(f"{id}-cross")
        return rest, over

    def same(rest, over, part):
        return all(abs(a - b) <= 0.5 for a, b in zip(rest[part]["box"], over[part]["box"]))

    t.reset("parts")
    t.press("tabs-plain")
    rest, over = hovered("marked", ("leading", "title", "trailing"))
    t.check("parts.trailing-gives-way", rest["trailing"]["seen"] > 0.9 and over["trailing"]["seen"] < 0.1
            and over["cross"] > 0.9, [rest["trailing"], over["trailing"], over["cross"]])
    t.check("parts.brightens", all(over[p]["dark"] < rest[p]["dark"] - 40 for p in ("leading", "title")),
            {p: [rest[p]["dark"], over[p]["dark"]] for p in ("leading", "title")})
    t.check("parts.nothing-moves", same(rest, over, "title") and same(rest, over, "leading"), [rest, over])
    t.check("parts.no-fill", abs(rest["fill"] - over["fill"]) <= 1, [rest["fill"], over["fill"]])
    t.shot("parts-hover-marked")
    close = t.box("tabs-marked-close")
    b = [close[0] + 1, close[1] + close[3] / 2 - 1, 2, 2]
    image, scale = picture()
    before = cropped(image, scale, b).getextrema()
    t.move("tabs-marked-close")
    t.settle(0.6)
    image, scale = picture()
    after = cropped(image, scale, b).getextrema()
    t.check("parts.button-has-no-hover", before == after, [before, after])
    t.shot("parts-hover-button")
    # There at once, coming and going: with motion ten times slower, a fade would have hardly begun.
    parts = ("leading", "title", "trailing")
    t.away()
    t.settle(0.6)
    t.a.inspect.call("motion_scale", scale=0.1)
    got = {}
    for name, act in (("coming", lambda: t.move("tabs-marked")), ("going", t.away)):
        act()
        time.sleep(0.3)
        t.a.inspect.present()
        got[name] = seen("marked", parts)
        got[name]["cross"] = opacity("marked-cross")
    t.a.inspect.call("motion_scale", scale=None)
    t.settle(0.6)
    for name, want, cross in (("coming", over, 1), ("going", rest, 0)):
        inks = {p: [got[name][p]["dark"], want[p]["dark"]] for p in ("leading", "title")}
        marks = [got[name]["trailing"]["seen"], want["trailing"]["seen"], got[name]["cross"], cross]
        t.check(f"parts.at-once.{name}", all(abs(a - b) <= 2 for a, b in inks.values())
                and abs(marks[0] - marks[1]) < 0.05 and abs(marks[2] - marks[3]) < 0.05, {**inks, "trailing_cross": marks})
    rest, over = hovered("plain", ("title",))
    t.check("parts.selected-unchanged", abs(over["title"]["dark"] - rest["title"]["dark"]) <= 1,
            [rest["title"], over["title"]])
    rest, over = hovered("bare", ("title",))
    t.check("parts.without-trailing", over["cross"] > 0.9 and same(rest, over, "title")
            and over["title"]["dark"] < rest["title"]["dark"] - 40, [rest, over])
    t.shot("parts-hover-bare")
    t.away()
    t.settle()
    # The words have the same room with and without what is at the ends.
    widths = {i: round(t.box(f"tabs-{i}-title")[2], 1) for i in ("long", "longBare")}
    t.check("parts.same-room", abs(widths["long"] - widths["longBare"]) <= 0.5, widths)
    said = {i: n.get("description") for i, n in t.tabs()}
    t.check("parts.said", said.get("marked") == "New Output" and said.get("picture") == "Playing Sound"
            and not said.get("plain"), said)
    t.shot("parts-rest")
    # The box at the end takes no press from the tab, nor from the button that comes over it.
    t.press("tabs-picture-trailing")
    t.settle()
    t.check("parts.press-at-end-closes", "picture" not in t.ids() and t.selected() == ["plain"], [t.ids(), t.selected()])
    t.reset("parts")
    t.press("fixed", 0.2)
    rest, over = hovered("marked", ("trailing",))
    t.check("parts.fixed-keeps-trailing", over["trailing"]["seen"] > 0.9 and over["cross"] < 0.1,
            [rest["trailing"], over["trailing"], over["cross"]])
    t.press("tabs-marked-trailing")
    t.check("parts.press-on-trailing-selects", t.selected() == ["marked"], t.selected())
    t.press("fixed", 0.2)
    # The least width, the row scrolled: nothing touches.
    t.reset("many")
    t.press("short", 0.2)
    t.away()
    t.settle()
    widths = [w for _, w in t.places().values()]
    t.check("parts.least-width", min(widths) >= 99.5 and max(widths) <= 100.5, widths)
    t.press("short", 0.2)


def reduced_checks(t):
    t.reset()
    t.press("reduced")
    frames = t.recorded(lambda: t.press("tabs-new", 0.0))
    t.away()
    t.settle()
    new = t.ids()[-1]
    t.check("reduced.add", len(widths_between(frames, new)) <= 1, widths_between(frames, new))
    frames = t.recorded(lambda: t.press(f"tabs-{new}-close", 0.0))
    seen = {k: widths_between(frames, k) for k in ("t1", new)}
    t.check("reduced.close", len(seen["t1"]) <= 2 and len(seen[new]) <= 1, seen)
    t.press("reduced")


def name_checks(t):
    t.reset("names")
    at = t.places()
    widths = [w for _, w in at.values()]
    t.check("names.equal", len(at) == 5 and max(widths) - min(widths) <= 1, at)
    out_of = []
    for i in t.ids():
        title, place = t.box(f"tabs-{i}-title"), t.box(f"tabs-{i}-place")
        if title and (title[0] < place[0] - 0.5 or title[0] + title[2] > place[0] + place[2] + 0.5
                      or title[1] < place[1] - 0.5 or title[1] + title[3] > place[1] + place[3] + 0.5):
            out_of.append([i, title, place])
    t.check("names.inside", not out_of, out_of)
    xs = [at[i][0] for i in t.ids()]
    t.check("names.order", xs == sorted(xs), xs)
    t.shot("names")
    t.press("tabs-empty")
    t.check("names.empty-selects", t.selected() == ["empty"], t.selected())
    t.shot("names-empty-selected")


def a11y_checks(t):
    t.reset()
    t.press("tabs-t2")
    nodes = walk(t.a.tree())
    lists = [n for n in nodes if n.get("role") == "tablist"]
    tabs = [n for n in nodes if n.get("role") == "tab"]
    close = [n for n in nodes if str(n.get("id", "")).endswith("-close")]
    print("A11Y", json.dumps([{k: v for k, v in n.items() if k != "children"} for n in lists + tabs[:2] + close[:2]]), flush=True)
    t.check("a11y.roles", len(lists) == 1 and lists[0].get("label") == "Sessions" and [n.get("label") for n in tabs]
            == [f"Shell {i}" for i in range(1, 6)] and t.selected() == ["t2"], [[n.get("label") for n in lists], [n.get("label") for n in tabs], t.selected()])
    t.check("a11y.close-named", len(close) == 5 and all(n.get("label") == "Close Tab" and n.get("description") == f"Shell {i + 1}"
            for i, n in enumerate(close)), [[n.get("label"), n.get("description")] for n in close])


def atspi_checks(t):
    from atspi import Client
    client = Client(t.a.p.pid)
    nodes = client.walk()
    for line in client.tree():
        print("ATSPI", line, flush=True)
    at = next((i for i, n in enumerate(nodes) if n["role"] in ("page tab list", "38")), None)
    if at is None:
        return t.check("atspi.tablist", False, sorted({n["role"] for n in nodes}))
    children = [c for c in client.children(nodes[at]["path"])]
    roles = [client.node(p)["role"] for _, p in children]
    # A reader counts "2 of 5" among the tabs beside one another.
    t.check("atspi.tabs-are-siblings", nodes[at]["name"] == "Sessions" and sum(r in ("page tab", "37") for r in roles) == 5, [nodes[at]["name"], roles])


def main():
    os.makedirs(OUT, exist_ok=True)
    session = os.path.join(KIT, "tests", "lib", "session.sh")

    def run(t, checks):
        try:
            for c in checks:
                try:
                    c(t)
                except Exception as e:  # say it and go on with the rest
                    traceback.print_exc()
                    t.check(f"{c.__name__}.stopped", False, repr(e))
        finally:
            t.stop()

    run(Tabs("tabs"), (input_checks, closing_checks, many_checks, resize_checks, part_checks, reduced_checks, name_checks, a11y_checks))
    subprocess.run([session, "assistive", "on"], check=True)
    try:
        run(Tabs("tabs"), (a11y_checks, atspi_checks))
    finally:
        subprocess.run([session, "assistive", "off"], check=True)


if __name__ == "__main__":
    main()
    sys.exit(len(failures))
