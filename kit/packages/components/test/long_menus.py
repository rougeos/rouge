#!/usr/bin/env python3
"""A menu or a list longer than its room scrolls (T1543, docs/overlays.md), under our compositor in
a small window, with the app of test/app/longMenus.tsx: in the window, and in a surface of its own.

The inspect tree's bounds do not move with a scroll, so where the rows are is read from what is
drawn: the highlighted row's band in a picture, and which row a press or Return picks.

The same items as a context menu's and a menu bar's, a submenu and a select's list are reached by
each way too, and an assistive
client on the accessibility bus is asked what it has of them.

A press held from the trigger is checked in the window only: a menu in a surface of its own does not
yet hear the moves and the release of such a press (T1550).

    python3 packages/components/test/long_menus.py   # after building test/app/longMenus.tsx"""
import functools, io, json, os, sys, tempfile, time

from PIL import Image, ImageChops

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import overlay_surfaces as o  # noqa: E402
from compositor import ask, wait_for  # noqa: E402
from kitapp import find  # noqa: E402
from verdicts import check, failures, not_judged  # noqa: E402
sys.path.insert(0, os.path.join(HERE, "..", "..", "..", "tests", "lib"))
from atspi import Client  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "long_menus.mjs")
FILES = os.environ.get("KIT_JOB_FILES") or o.OUT
ESC, ENTER, HOME, UP, END, DOWN, RIGHT, KEY_Z = 1, 28, 102, 103, 107, 108, 106, 44
# A row and a strip, and the room above and below the rows: the menu's 1 pt border and py-1.
ROW, PAD = 24, 5
# The room an arrow has at an end of a menu's list, and so how high its mask is (`end_strips`).
STRIP = 28
# The pointer leaves an arrow: how often it is tried in a popup, and by when the row under it has to
# be lit. The list takes 0.2 s to come to rest and the renderer 0.1 s more to light a row there; a
# hosted runner's slowest of 600 tries was 0.53 s, and a row left unlit came 1.3 s after or later,
# one try in seven on x86_64 (T2975).
LEAVES, LEAVE_LIMIT = 40, 0.9


def held_rect(rect, surfaces):
    """`rect` as tall as a list too long for it is drawn. A popup's surface is as tall as the
    display server made it, and the list in it ends on a whole row (the padding, the border and
    rows at scale 1, as these are; view.rs, `list_step`): what is left under it is transparent. In the window the rect is
    the list's own."""
    if not rect or not surfaces or rect[3] < 2 * PAD + ROW:
        return rect
    return [rect[0], rect[1], rect[2], 2 * PAD + (rect[3] - 2 * PAD) // ROW * ROW]


# A highlighted row's top, in a list `m`: the first row's place, the last's, and the last's above
# the strip that says there is more, or the first's below it.
def first_row(m):
    return m[1] + PAD


def last_row(m):
    return m[1] + m[3] - PAD - ROW


def above_strip(m):
    return last_row(m) - ROW


def below_strip(m):
    return first_row(m) + ROW


def strip_mark(rect, img, end):
    """Whether the strip at `end` of the list at `rect` shows its mark in the picture `img`, and
    whether anything else is drawn in it."""
    x, y, w, h = rect
    top = y + PAD if end == "top" else y + h - PAD - ROW
    ground = img.getpixel((int(x + w - 12), int(top + ROW / 2)))

    def differs(i, j):
        return sum(abs(c - g) for c, g in zip(img.getpixel((i, j)), ground)) > 60

    lines = range(int(top) + 2, int(top) + ROW - 2)
    has_mark = any(differs(i, j) for j in lines for i in range(int(x + w / 2) - 8, int(x + w / 2) + 8))
    has_row = any(differs(i, j) for j in lines for i in range(int(x) + 8, int(x + w / 2) - 14))
    return has_mark, has_row


class Run:
    def __init__(self, a, ctl, surfaces):
        self.a, self.ctl, self.surfaces = a, ctl, surfaces
        self.w = o.window(ctl)
        self.rect = None

    def send(self, req):
        r = ask(self.ctl, req)
        if not r.get("ok", True):
            raise RuntimeError(f"{req}: {r}")
        return r

    def key(self, code, times=1):
        for _ in range(times):
            self.send({"cmd": "test_key", "code": code})
            self.a.inspect.idle(3)

    def move(self, x, y):
        self.send({"cmd": "test_motion", "x": x, "y": y})

    def button(self, x, y, state):
        self.send({"cmd": "test_button", "x": x, "y": y, "state": state})

    def wheel(self, x, y, notches):
        self.move(x, y)
        for _ in range(abs(notches)):
            d = 1 if notches > 0 else -1
            self.send({"cmd": "test_scroll", "source": "wheel", "dy": 15.0 * d, "v120_y": 120.0 * d})
        time.sleep(0.5)
        o.settle(self.a)

    def trigger(self, id):
        b = find(self.a.tree(), id)["bounds"]
        return self.w["x"] + b[0] + b[2] / 2, self.w["y"] + b[1] + b[3] / 2

    def open(self, id, node, button=None):
        """Opens by a press on `id`, or one of `button`; keeps the list's rect on the screen."""
        before = set(o.opened_ids(self.a))
        if button:
            for state in ("press", "release"):
                self.send({"cmd": "test_button", "x": self.trigger(id)[0], "y": self.trigger(id)[1], "state": state, "button": button})
        else:
            o.click(self.ctl, *self.trigger(id))
        if not wait_for(lambda: o.is_open(self.a, node), 5, 0.05):
            raise RuntimeError(f"{node} did not open")
        time.sleep(0.4)
        o.settle(self.a)
        new = [i for i in o.opened_ids(self.a) if i not in before]
        self.rect = held_rect(o.rect_of(self.a, self.w, self.surfaces, new[0] if new else None, node), self.surfaces)
        return self.rect

    def shut(self, node):
        for _ in range(3):
            if o.is_open(self.a, node):
                self.key(ESC)
                wait_for(lambda: not o.is_open(self.a, node), 2)
        time.sleep(0.4)
        o.settle(self.a)

    def picked(self):
        return o.readout(self.a, "out-picked")

    def picture(self, name=None):
        png = ask(self.ctl, {"cmd": "picture"})["png"]
        if name:
            os.makedirs(FILES, exist_ok=True)
            open(os.path.join(FILES, f"{'surface' if self.surfaces else 'window'}-{o.PAINTER}-{name}.png"), "wb").write(png)
        return Image.open(io.BytesIO(png)).convert("RGB")

    def band(self, rect=None, img=None):
        """The highlighted row's top and bottom on the screen, near the list's end edge."""
        x, y, w, h = rect or self.rect
        img = img or self.picture()
        # The highlight stops 4 pt inside the list's sides: inside it against beside it.
        def lit(j):
            inside, beside = img.getpixel((int(x + w - 14), j)), img.getpixel((int(x + w - 3), j))
            return sum(abs(p - q) for p, q in zip(inside, beside)) > 18

        rows = [j for j in range(max(0, int(y) + PAD), min(img.height, int(y + h) - PAD)) if lit(j)]
        # The longest run: the list's own corners and edges are a few pixels of their own.
        runs = []
        for j in rows:
            if runs and j == runs[-1][1]:
                runs[-1][1] = j + 1
            else:
                runs.append([j, j + 1])
        top, end = max(runs, key=lambda s: s[1] - s[0], default=(0, 0))
        return (top, end) if end - top >= 8 else None

    def mark(self, end, rect=None, img=None):
        return strip_mark(rect or self.rect, img or self.picture(), end)

    def shown(self, rect=None, at=None):
        """The highlighted row's band, asked again until it is whole and clear or 2 s have gone:
        the app being at rest says nothing of the frame the compositor last composed. With it,
        whether it is, how long it took, and how many pictures had no highlight at all. `at`: where
        in the list it has to be too, so that a picture from before the key is not taken for it."""
        start, none = time.time(), 0
        while True:
            img = self.picture()
            band = self.band(rect, img)
            ok = self.is_clear(band, rect, img) and (at is None or abs(band[0] - at(rect or self.rect)) <= 1)
            none += band is None
            if ok or time.time() - start > 2:
                return band, ok, time.time() - start, none
            time.sleep(0.02)

    def is_clear(self, band, rect=None, img=None):
        """The band is a whole row, in the view and under no strip that shows."""
        if not band:
            return False
        x, y, w, h = rect or self.rect
        top = y + PAD + (ROW if self.mark("top", rect, img)[0] else 0)
        bottom = y + h - PAD - (ROW if self.mark("bottom", rect, img)[0] else 0)
        return abs(band[1] - band[0] - ROW) <= 1 and band[0] >= top - 1 and band[1] <= bottom + 1

    def middle(self):
        x, y, w, h = self.rect
        return x + w / 2, y + h / 2

    def second(self):
        """The middle of the second row from the top: a row in the shortest list here, clear of
        both strips' rooms, and before the row with the submenu."""
        x, y, w, h = self.rect
        return x + w / 2, y + PAD + 1.5 * ROW

    def strip(self, end):
        x, y, w, h = self.rect
        # Beside the mark, where the pointer's picture is not read as one.
        return x + w * 0.8, y + PAD + ROW / 2 if end == "top" else y + h - PAD - ROW / 2


def room(r, name, node, floor=200):
    # A menu's and a menu bar's (green without the window's rule too) guard `fit` on their
    # overlay: without it they reach below the window. A select's and a context menu's, that rule.
    x, y, w, h = r.rect
    if r.surfaces:
        check(f"long.{name}.room", y >= 0 and y + h <= o.SCREEN[1] and h < 60 * ROW, f"rect={r.rect}")
    else:
        top = r.w["y"]
        check(f"long.{name}.room", y >= top + 7 and y + h <= top + 300 - 7 and h > floor, f"rect={r.rect} window-top={top}")


def keys(r, path):
    r.open("long", "long-menu")
    # Below its trigger: the room on that side.
    room(r, f"{path}.menu", "long-menu", 100)
    top, bottom = r.mark("top"), r.mark("bottom")
    r.picture("menu-open")
    check(f"long.{path}.strips-open", not top[0] and bottom == (True, False), f"top={top} bottom={bottom}")
    bad, late, blank = [], [], []
    r.key(HOME)
    for code, count in ((DOWN, 59), (UP, 59)):
        for i in range(count):
            r.key(code)
            b, ok, took, missed = r.shown()
            if missed:
                blank.append((code, i, missed))
            if not ok:
                bad.append((code, i, b))
            elif took > 0.2:
                late.append((code, i, round(took, 2)))
    check(f"long.{path}.arrows", not bad, f"{len(bad)} of 118 keys left the highlight out of view, first {bad[:3]}")
    # Past the view's end the list moves as far as it must: the row stays at the end it left by.
    r.key(HOME)
    r.key(DOWN, 30)
    down, ok_down, _, _ = r.shown(at=above_strip)
    r.key(UP, 20)
    up, ok_up, _, _ = r.shown(at=below_strip)
    check(f"long.{path}.arrows-at-the-end", ok_down and ok_up, f"after 30 down: {down} (expected {above_strip(r.rect)}), then 20 up: {up} (expected {below_strip(r.rect)})")
    print(f"MEASURE long.{path}.arrows pictures-without-highlight={sum(b[2] for b in blank)} {blank[:4]} slower-than-200ms={len(late)} {late[:4]}", flush=True)
    for name, code, value, at in (("end", END, "v60", last_row), ("home", HOME, "v1", first_row), ("typed", KEY_Z, "v50", above_strip)):
        r.key(code)
        b, ok, took, missed = r.shown(at=at)
        print(f"MEASURE long.{path}.{name} took={took:.2f}s pictures-without-highlight={missed}", flush=True)
        r.picture(f"menu-{name}")
        r.key(ENTER)
        time.sleep(0.3)
        check(f"long.{path}.{name}", ok and r.picked() == value, f"band={b} rect={r.rect} picked={r.picked()}")
        r.shut("long-menu")
        r.open("long", "long-menu")
    r.shut("long-menu")


def wheel(r, path):
    def press_at(y, notches):
        r.open("long", "long-menu")
        x = r.middle()[0]
        if notches:
            r.wheel(*r.second(), notches)
        at = (x, y(r.rect))
        r.move(*at)
        r.move(at[0] + 1, at[1])
        o.click(r.ctl, *at)
        time.sleep(0.4)
        got = r.picked()
        r.shut("long-menu")
        return got

    second = lambda m: m[1] + PAD + 1.5 * ROW
    first = press_at(second, 0)
    then = press_at(second, 3)
    check(f"long.{path}.wheel", str(then).startswith("v") and then != first and int(then[1:]) > int(first[1:]), f"the second row's place held {first}, after the wheel {then}")
    last = press_at(lambda m: m[1] + m[3] - PAD - ROW / 2, 200)
    check(f"long.{path}.wheel-end", last == "v60", f"the last row's place after the wheel to the end: {last}")


def text(img, rect):
    """Where the list's text is, lit or not: what is much darker than the ground at the end of its
    own line."""
    x, y, w, h = (int(v) for v in rect)
    px = img.convert("L").load()
    return bytes(px[x + w - 14, j] - px[i, j] > 90 for j in range(y + PAD, y + h - PAD) for i in range(x + 8, x + int(w) // 2 - 10))


def leaves(r, path):
    """A renderer's popup that asks for no frame for what its own last frame told it keeps a row's
    hover until something else draws it (T2975): only some tries, so there are many."""
    r.open("long", "long-menu")
    # Off the top first: from here on each rest and leave is in mid-list.
    r.move(*r.strip("bottom"))
    time.sleep(1.5)
    unlit = []
    for n in range(LEAVES):
        x, y = r.strip("bottom" if n % 2 else "top")
        r.move(x, y - 1)
        r.move(x, y)
        time.sleep(0.6)
        x, y = r.middle()
        r.move(x, y)
        time.sleep(LEAVE_LIMIT)
        band = r.band()
        if not (band and band[0] <= y < band[1]):
            unlit.append(n)
    check(f"long.{path}.left-lit", not unlit, f"{len(unlit)} of {LEAVES} left the row under the pointer unlit after {LEAVE_LIMIT} s, tries {unlit}")
    r.shut("long-menu")


def strips(r, path):
    # Read with the menu closed: an open one is modal, and the page behind it is not in the tree.
    before = r.picked()
    r.open("long", "long-menu")
    o.click(r.ctl, *r.strip("bottom"))
    time.sleep(0.4)
    is_open = o.is_open(r.a, "long-menu")
    r.shut("long-menu")
    check(f"long.{path}.strip-press", is_open and r.picked() == before, f"open={is_open} picked={before}->{r.picked()}")

    # A press that is not the pointer's, a screen reader's, chooses while the pointer rests on a strip.
    r.open("long", "long-menu")
    x, y = r.strip("bottom")
    r.move(x, y - 2)
    r.move(x, y)
    r.a.inspect.act("long-menu-v30", "press")
    time.sleep(0.4)
    check(f"long.{path}.reader-press", r.picked() == "v30", f"picked={r.picked()}")
    r.shut("long-menu")

    r.open("long", "long-menu")
    x, y = r.strip("bottom")
    r.move(x, y - 2)
    start = time.time()
    r.move(x, y)
    gone = wait_for(lambda: not r.mark("bottom")[0], 12, 0.1)
    took = time.time() - start
    top = r.mark("top")
    check(f"long.{path}.rest-bottom", bool(gone) and 1.5 < took < 9 and top == (True, False), f"mark gone={bool(gone)} after {took:.1f}s, top={top}")
    r.picture("menu-at-end")
    x, y = r.strip("top")
    r.move(x, y + 2)
    r.move(x, y)
    time.sleep(0.6)
    moving = r.mark("top")[0] and r.mark("bottom")[0]
    r.move(*r.middle())
    # The scroll comes to rest on a row's start; one still going would take seconds to the end.
    # The rows alone are judged here: when the row under the pointer lights is `leaves`'.
    time.sleep(0.8)
    a = r.picture()
    time.sleep(0.5)
    b = r.picture()
    still = text(a, r.rect) == text(b, r.rect)
    # Two pictures whose rows differ are kept, with where they do.
    differ = None if still else ImageChops.difference(a, b).getbbox()
    if not still:
        # In a workflow run only the log folder is uploaded.
        logs = os.path.join(o.KIT, "..", "build", "ci-logs")
        kept = logs if os.path.isdir(logs) else FILES
        os.makedirs(kept, exist_ok=True)
        for when, img in (("first", a), ("second", b)):
            img.save(os.path.join(kept, f"{'surface' if r.surfaces else 'window'}-{o.PAINTER}-left-{when}.png"))
    check(f"long.{path}.rest-top-and-leave", moving and still,
          f"between the ends while resting={moving}, still once left={still}" + ("" if still else f", differing in {differ} of a list at {r.rect}"))
    r.shut("long-menu")

    if r.surfaces:
        leaves(r, path)
        return
    # A press held from the trigger.
    at = r.trigger("long")
    before = r.picked()
    r.button(*at, "press")
    if not wait_for(lambda: o.is_open(r.a, "long-menu"), 5, 0.05):
        raise RuntimeError("the held press opened nothing")
    time.sleep(0.4)
    x, y = r.strip("bottom")
    r.move(x, y - 3)
    r.move(x, y)
    gone = wait_for(lambda: not r.mark("bottom")[0], 12, 0.1)
    r.move(x, r.strip("top")[1])
    time.sleep(0.3)
    r.button(x, r.strip("top")[1], "release")
    time.sleep(0.4)
    is_open = o.is_open(r.a, "long-menu")
    r.shut("long-menu")
    # Read with the menu closed: an open one is modal, and the page behind it is not in the tree.
    check(f"long.{path}.held-strip", bool(gone) and is_open and r.picked() == before, f"reached the end={bool(gone)} open={is_open} picked={r.picked()}")
    r.button(*at, "press")
    wait_for(lambda: o.is_open(r.a, "long-menu"), 5, 0.05)
    time.sleep(0.4)
    r.move(x, y - 3)
    r.move(x, y)
    time.sleep(1.0)
    r.move(x, r.middle()[1])
    time.sleep(0.3)
    r.button(x, r.middle()[1], "release")
    time.sleep(0.4)
    got = r.picked()
    check(f"long.{path}.held-row", got != before and got.startswith("v") and int(got[1:]) > 12, f"picked={got}")
    r.shut("long-menu")


def masked(r, img, say=None):
    """What an end's mask does in the picture `img` of the list at `r.rect`, a dict for "top" and
    "bottom": the mask's height in points from the scroll area's end, and the share of the rows'
    ink it takes there (0 to 1), in all and as the most one line differs from another. The rows
    repeat every `ROW` and all start with "Item ", so each line of pixels near an end is compared
    with the line six rows further in (past a select's chosen row)."""
    x, y, w, h = r.rect
    columns = range(int(x) + 14, int(x) + 40)

    def ink(j):
        ground = img.getpixel((int(x) + 9, j))
        # Against how far black could stand from this ground: a see-through menu's ground differs
        # from the window's part of it to the rest.
        room = max(sum(ground) - 60, 1)
        return sum(abs(c - g) for i in columns for c, g in zip(img.getpixel((i, j)), ground)) / room

    out = {}
    for end, first, step in (("top", int(y + PAD), 1), ("bottom", int(y + h - PAD) - 1, -1)):
        refs = {line: ink(first + step * (line + 6 * ROW)) for line in range(0, 2 * ROW)}
        # Lines with little ink in them (a letter's edge) say nothing sure on a ground that is not
        # one colour.
        lines = {line: (ink(first + step * line), ref) for line, ref in refs.items() if ref > max(1.7, 0.25 * max(refs.values()))}
        gone = [line for line, (i, ref) in lines.items() if i < 0.8 * ref]
        height = max(gone) + 1 if gone else 0
        # How strong it is, clear of the list's own edge, which cuts a row short by itself.
        inside = [v for line, v in lines.items() if 4 <= line < ROW - 1]
        kept = [i / ref for i, ref in inside]
        share = 1 - sum(i for i, _ in inside) / sum(ref for _, ref in inside) if inside else 0.0
        out[end] = (height, share, max(kept) - min(kept) if kept else 0.0)
        if say:
            print(f"MEASURE {say} {end} kept by line " + " ".join(f"{line}:{i / ref:.2f}" for line, (i, ref) in lines.items()), flush=True)
    return out


def arrow(r, img, end):
    """How far the arrow at `end` stands from the ground beside it, in the picture `img`."""
    x, y, w, h = r.rect
    top = int(y + PAD if end == "top" else y + h - PAD - ROW)
    ground = img.getpixel((int(x + w - 12), top + ROW // 2))
    return max(sum(abs(c - g) for c, g in zip(img.getpixel((int(x + w / 2) + i, top + j)), ground))
               for i in range(-8, 9) for j in range(2, ROW - 2))


def drawn(rect, closed, img):
    """`rect` as tall as the picture `img` draws the popup: a select's list in a surface of its own
    is cut to less than it says soon after it opens. Its bottom is the lowest line, at its margin,
    that differs plainly from the picture with nothing open."""
    x, y, w, h = rect
    column = int(x) + 6
    for j in range(min(img.height, int(y + h)) - 1, int(y + h) - 60, -1):
        if sum(abs(p - q) for p, q in zip(img.getpixel((column, j)), closed.getpixel((column, j)))) > 60:
            return [x, y, w, j + 1 - y]
    return rect


def mask(r, path):
    """The mask under an arrow, frame by frame: one arrow area high from the first frame it shows to the
    last, coming in with the arrow in opacity alone over a row of scroll, none at an end."""
    def margin():
        # In the menu's margin at its end edge: scrolls go to the menu, no row is highlighted, and
        # the drawn pointer lies outside the menu, clear of what is read.
        return r.rect[0] + r.rect[2] - 2, r.middle()[1]

    def aside():
        r.move(*margin())
        time.sleep(0.5)
        o.settle(r.a)

    def row(name, n, m, a=None):
        arrows = "" if a is None else f" arrow {a:.2f}"
        print(f"MEASURE long.{path}.mask-{name} {n:>3}: height {m[0]:>2} opacity {m[1]:.2f} spread {m[2]:.2f}{arrows}", flush=True)

    r.open("long", "long-menu")
    aside()
    for end, dy in (("top", 1.0), ("bottom", -1.0)):
        if end == "bottom":
            r.wheel(*margin(), 200)
            aside()
        frames = []
        for n in range(0, ROW + 7):
            if n:
                r.send({"cmd": "test_axis", "source": "finger", "dy": dy})
                time.sleep(0.05)
                o.settle(r.a)
            img = r.picture(f"mask-{end}-{n:02}")
            say = f"long.{path}.mask-{end}-{n}" if n in (0, 12, ROW + 6) else None
            frames.append((n, masked(r, img, say)[end], arrow(r, img, end)))
        r.send({"cmd": "test_axis", "source": "finger", "stop_y": True})
        time.sleep(0.5)
        full = frames[-1][2]
        for n, m, a in frames:
            row(end, n, m, a / full if full else 0)
        tall = [(n, m[0]) for n, m, _ in frames if m[0] > STRIP]
        check(f"long.{path}.mask-{end}-height", not tall and frames[0][1][0] == 0 and frames[-1][1][1] > 0.93,
              f"frames with a mask taller than {STRIP} points (scroll, height): {tall}")
        uneven = [(n, round(m[2], 2)) for n, m, _ in frames if m[2] > 0.12]
        off = [(n, round(m[1], 2), round(a / full, 2)) for n, m, a in frames if full and abs(m[1] - a / full) > 0.2]
        between = [n for n, m, _ in frames if 0.15 < m[1] < 0.85]
        check(f"long.{path}.mask-{end}-fades", not uneven and not off and len(between) >= 8 and frames[-1][1][1] > 0.93,
              f"uneven frames {uneven[:6]}; mask unlike the arrow (scroll, mask, arrow) {off[:6]}; frames part of the way: {len(between)}")
    r.shut("long-menu")

    # Every picture that can be taken while the list moves by itself: each way of scrolling.
    def moving(name, start, count=14):
        r.open("long", "long-menu")
        aside()
        start()
        frames = [masked(r, r.picture(f"mask-{name}-{n:02}")) for n in range(count)]
        for end in ("top", "bottom"):
            for n, m in enumerate(frames):
                row(f"{name}-{end}", n, m[end])
        tall = [(n, end, m[end][0]) for n, m in enumerate(frames) for end in ("top", "bottom") if m[end][0] > STRIP]
        check(f"long.{path}.mask-{name}", not tall, f"pictures with a mask taller than {STRIP} points (picture, end, height): {tall}")
        r.shut("long-menu")

    def by_wheel():
        r.move(*margin())
        r.send({"cmd": "test_scroll", "source": "wheel", "dy": 15.0, "v120_y": 120.0})

    def by_rest():
        r.wheel(*margin(), 3)
        x, y = r.strip("top")
        r.move(x, y - 2)
        r.move(x, y)

    def by_keys():
        r.key(DOWN, 12)

    moving("wheel", by_wheel)
    moving("rest", by_rest)
    moving("keys", by_keys)

    # The first pictures of an opening, taken as fast as they come: the menu, and a select, whose
    # list opens with its chosen row in the middle and so with both arrows.
    for name, id, node in (("long", "long", "long-menu"), ("select", "pick", "pick-list")):
        before = set(o.opened_ids(r.a))
        o.click(r.ctl, *r.trigger(id))
        pictures, until = [], time.monotonic() + 3.0
        while time.monotonic() < until:
            pictures.append(r.picture(f"mask-opening-{name}-{len(pictures):02}"))
        # Where this opening put the list, read once it has: a popup opened by a press is not
        # always as tall as one the check opened before. The first pictures are read against it.
        new = [i for i in o.opened_ids(r.a) if i not in before]
        r.rect = o.rect_of(r.a, r.w, r.surfaces, new[0] if new else None, node)
        frames, said = [], r.rect
        for img in pictures:
            r.rect = drawn(said, pictures[0], img) if r.surfaces else said
            frames.append(masked(r, img))
        r.rect = said
        for end in ("top", "bottom"):
            for n, m in enumerate(frames):
                row(f"opening-{name}-{end}", n, m[end])
        tall = [(n, end, m[end][0]) for n, m in enumerate(frames) for end in ("top", "bottom") if m[end][0] > STRIP]
        ends = ("bottom",) if name == "long" else ("top", "bottom")
        last = frames[-1]
        check(f"long.{path}.mask-opening-{name}", not tall and all(last[e][1] > 0.93 for e in ends),
              f"taller than {STRIP} points (picture, end, height) {tall}; the last one {last}")
        r.shut(node)


def finger(r, dy, count, gap=0.03):
    """Two fingers that move `dy` points `count` times, and stay on the pad."""
    for _ in range(count):
        r.send({"cmd": "test_axis", "source": "finger", "dy": dy})
        time.sleep(gap)


def recorded(at):
    """The recorder's lines past `at` in its file, and the file's end now."""
    path = os.environ.get("KIT_SCROLL_RECORD")
    if not path or not os.path.exists(path):
        return [], 0
    with open(path, "rb") as f:
        f.seek(at)
        read = f.read()
    whole = read[:read.rfind(b"\n") + 1]
    return [json.loads(line) for line in whole.splitlines()], at + len(whole)


def held(r, path):
    """A scroll, then the fingers still on the pad: nothing moves by itself, whatever the pointer
    is over. The fingers stop just as the arrow comes under the pointer, or well after. After the
    lift, a pointer on a strip scrolls on; a mouse wheel's scroll is taken over at once."""
    def case(name, end, dy, count):
        r.open("long", "long-menu")
        if end == "bottom":
            r.wheel(*r.middle(), 200)
        x, y = r.strip(end) if end else r.second()
        r.move(x, y - 2)
        r.move(x, y)
        time.sleep(0.3)
        _, at = recorded(0)
        finger(r, dy, count)
        time.sleep(0.3)
        first = r.picture(f"held-{name}-a")
        time.sleep(3.0)
        second = r.picture(f"held-{name}-b")
        lines, at = recorded(at)
        # The offset in every frame drawn since the last movement, the fingers still down.
        since = max((l["t"] for l in lines if l["k"] == "ev"), default=None)
        frames = [(round(l["t"], 3), round(l["y"].get("long-menu-rows", -1), 1)) for l in lines if l["k"] == "fr"]
        if frames:
            resting = [(round(t - since, 3), y) for t, y in frames if t >= since]
            print(f"MEASURE long.{path}.held-{name} offsets as the fingers moved {[y for t, y in frames if t < since]}", flush=True)
            print(f"MEASURE long.{path}.held-{name} frames with the fingers still: {len(resting)} (seconds, offset) {resting[:8]} .. {resting[-4:]}", flush=True)
        # A scroll of its own may be over before the first picture: the arrow it was heading for
        # has then gone, and in the window the frames since the last movement say every offset.
        moved = sorted({y for t, y in frames if since is not None and t >= since})
        kept = not end or r.mark(end, img=first)[0]
        # The row under the pointer may light after the first picture (15 levels of 255 at the most);
        # a list that moves changes its letters, by 200 and more.
        most = max(high for _, high in ImageChops.difference(first, second).getextrema())
        check(f"long.{path}.held-{name}", most < 40 and kept and len(moved) <= 1,
              f"with two fingers on the pad: the pictures differ by {most} of 255 at the most, arrow kept={kept}, offsets since the last movement {moved[:4]}")
        r.send({"cmd": "test_axis", "source": "finger", "stop_y": True})
        if end:
            gone = wait_for(lambda: not r.mark(end)[0], 12, 0.1)
            check(f"long.{path}.held-{name}-lifted", bool(gone), f"on the {end} strip after the lift, its mark gone={bool(gone)}")
        else:
            time.sleep(1.0)
            third = r.picture(f"held-{name}-c")
            time.sleep(1.0)
            check(f"long.{path}.held-{name}-lifted", third.tobytes() == r.picture(f"held-{name}-d").tobytes(), "off the strips, still after the lift")
        r.shut("long-menu")

    case("middle", None, 2.0, 30)
    for end, dy in (("top", 2.0), ("bottom", -2.0)):
        # The strip comes under the pointer half a row from the end: at the seventh movement.
        case(f"{end}-strip", end, dy, 7)
        case(f"{end}-strip-past", end, dy, 30)

    # The wheel, after fingers that lifted: the strip under the pointer starts at once.
    r.open("long", "long-menu")
    x, y = r.strip("top")
    r.move(x, y - 2)
    r.move(x, y)
    finger(r, 2.0, 3)
    r.send({"cmd": "test_axis", "source": "finger", "stop_y": True})
    r.wheel(*r.strip("bottom"), 4)
    gone = wait_for(lambda: not r.mark("bottom")[0], 12, 0.1)
    check(f"long.{path}.held-then-wheel", bool(gone), f"the pointer on the bottom strip after the wheel: the end reached={bool(gone)}")
    r.shut("long-menu")


def submenu(r, path):
    r.open("long", "long-menu")
    node = "long-menu-v3-menu"
    # From the top: the third row's centre.
    row = (r.middle()[0], r.rect[1] + PAD + 2.5 * ROW)

    def hover():
        before = set(o.opened_ids(r.a))
        r.move(row[0], row[1] - 2)
        r.move(*row)
        opened = wait_for(lambda: (set(o.opened_ids(r.a)) - before) if r.surfaces else find(r.a.tree(), node), 3)
        time.sleep(0.3)
        o.settle(r.a)
        return opened, before

    opened, before = hover()
    new = [i for i in o.opened_ids(r.a) if i not in before]
    sub = held_rect(o.rect_of(r.a, r.w, r.surfaces, new[0] if new else None, node), r.surfaces) if opened else None
    if not sub:
        check(f"long.{path}.submenu", False, "it did not open")
    else:
        r.key(RIGHT)
        r.key(END)
        # A popup of a popup is drawn a little after its parent says it is at rest.
        time.sleep(0.6)
        r.picture("submenu")
        band, ok, _, _ = r.shown(sub, at=last_row)
        r.key(ENTER)
        time.sleep(0.4)
        check(f"long.{path}.submenu", ok and sub[3] < 40 * ROW and r.picked() == "u40", f"rect={sub} band={band} picked={r.picked()}")
    r.shut("long-menu")
    r.open("long", "long-menu")
    opened, _ = hover()
    r.wheel(*row, 8)
    time.sleep(0.8)
    o.settle(r.a)
    check(f"long.{path}.submenu-leaves", bool(opened) and find(r.a.tree(), node) is None, f"opened={bool(opened)} still in the tree={find(r.a.tree(), node) is not None}")
    r.shut("long-menu")


def select(r, path):
    r.open("pick", "pick-list")
    room(r, f"{path}.select", "pick-list")
    band, ok, _, _ = r.shown()
    r.picture("select-open")
    if not r.surfaces:
        y = r.trigger("pick")[1]
        ok = ok and abs((band[0] + band[1]) / 2 - y) <= 2
    check(f"long.{path}.select-open", ok, f"band={band} trigger-y={r.trigger('pick')[1]} rect={r.rect}")
    r.key(UP, 10)
    band, ok, _, _ = r.shown(at=below_strip)
    r.key(ENTER)
    time.sleep(0.4)
    check(f"long.{path}.select-keys", ok and r.picked() == "v15", f"band={band} picked={r.picked()}")


def fits(r, path):
    rect = r.open("short", "short-menu")
    r.picture("menu-fits")
    check(f"long.{path}.fits", abs(rect[3] - (8 * ROW + 2 * PAD)) <= 2.5, f"rect={rect}")
    # The wheel one way and then the other, with a look at the second row's place after each: the
    # first's would be a strip's if the menu scrolled, and a pointer resting there scrolls it back.
    places = []
    for notches in (3, -6):
        if places:
            r.open("short", "short-menu")
        at = (rect[0] + rect[2] / 2, rect[1] + PAD + 1.5 * ROW)
        r.wheel(*at, notches)
        r.move(at[0] + 1, at[1])
        o.click(r.ctl, at[0] + 1, at[1])
        time.sleep(0.4)
        places.append(r.picked())
        r.shut("short-menu")
    check(f"long.{path}.fits-wheel", places == ["s2", "s2"], f"the second row's place after the wheel down, then up: {places}")


def strength(r, end, scale):
    """How strongly the mark at `end` is drawn: its furthest pixel from the strip's ground. A
    picture is in pixels, `scale` to a point."""
    x, y, w, h = r.rect
    top = y + PAD if end == "top" else y + h - PAD - ROW
    img = r.picture()
    at = lambda i, j: img.getpixel((int(i * scale), int(j * scale)))
    ground = at(x + w - 12, top + ROW / 2)
    return max(sum(abs(c - g) for c, g in zip(at(x + w / 2 + i / 2, top + j / 2), ground))
               for i in range(-16, 17) for j in range(4, 2 * ROW - 3))


def ends(r, path, scale=1.0):
    """A list moved a little off an end by a touchpad, past the half row from which an arrow's
    room is a strip (menuList.tsx, `stripAt`): the pointer resting there takes it back to the very
    end, also where a point is not a whole number of pixels."""
    r.open("long", "long-menu")
    for end, other, notches in (("bottom", "top", 200), ("top", "bottom", -200)):
        x, y = r.strip(end)
        # On the second row: a submenu's shadow would fall on the pixel taken for the ground.
        # Well before the mark, which the pointer's picture would cover.
        rest = (r.rect[0] + r.rect[2] * 0.25, r.second()[1])
        r.wheel(*rest, notches)
        full = strength(r, other, scale)
        r.send({"cmd": "test_axis", "source": "finger", "dy": -18.3 if notches > 0 else 18.3})
        r.send({"cmd": "test_axis", "source": "finger", "stop_y": True})
        time.sleep(0.5)
        o.settle(r.a)
        short = strength(r, end, scale)
        r.move(x, y - 2)
        r.move(x, y)
        time.sleep(1.0)
        r.move(*rest)
        time.sleep(0.2)
        after = strength(r, end, scale)
        # Short: the mark is there (the list rests on a whole row, so it may be all there).
        # At the end itself nothing is drawn there, but for the ground's own shades.
        check(f"long.{path}.rest-short-{end}", short > 0.5 * full and after <= 0.02 * full,
              f"the mark's strength {short} of {full} short of the end, {after} after resting there")
    # Within half a row of an end there is no strip: the row showing in the arrow's room is the
    # pointer's, and a press there chooses it. The fingers stay on the pad, so that the list
    # stays where they left it and does not go to a row's start.
    r.shut("long-menu")
    for end, notches, value in (("bottom", 200, "v60"), ("top", -200, "v1")):
        r.open("long", "long-menu")
        if end == "top":
            r.wheel(*r.second(), 200)
        r.wheel(*r.second(), notches)
        r.send({"cmd": "test_axis", "source": "finger", "dy": -6.3 if notches > 0 else 6.3})
        time.sleep(0.5)
        o.settle(r.a)
        x, y, w, h = r.rect
        at = (r.middle()[0], y + h - PAD - ROW / 2 if end == "bottom" else y + PAD + ROW / 2)
        r.move(*at)
        r.move(at[0] + 1, at[1])
        o.click(r.ctl, *at)
        time.sleep(0.4)
        check(f"long.{path}.rest-near-{end}", r.picked() == value, f"the {end} row's place, 6.3 pt short of the end: {r.picked()}")
        r.send({"cmd": "test_axis", "source": "finger", "stop_y": True})
        r.shut("long-menu")


def reach(r, path, kind, open_it, node, floor=200, value="v", count=60, before=()):
    """Another way to a long list: it keeps to its room, and its last row is reached by the wheel,
    by the pointer resting at the end and by End. `open_it` leaves the list open and its rect in
    `r.rect`; `before`: the keys that hand it the keyboard."""
    first, last = f"{value}1", f"{value}{count}"

    def keys(*codes):
        for code in (*before, *codes):
            r.key(code)

    def chosen():
        time.sleep(0.4)
        got = r.picked()
        r.shut(node)
        # Back to the first item, so that the next way has something to change.
        open_it()
        keys(HOME, ENTER)
        time.sleep(0.4)
        back = r.picked()
        r.shut(node)
        return got == last and back == first, f"picked={got}, then by Home {back}"

    def press_last():
        x, y, w, h = r.rect
        at = (r.middle()[0], y + h - PAD - ROW / 2)
        r.move(*at)
        r.move(at[0] + 1, at[1])
        o.click(r.ctl, *at)

    open_it()
    room(r, f"{path}.{kind}", node, floor)
    mark = r.mark("bottom")
    r.picture(f"{kind}-open")
    # A select's list opens at its chosen row, with more on both sides: both marks.
    above = r.mark("top") if kind == "list" else None
    check(f"long.{path}.{kind}.mark", mark == (True, False) and above in (None, (True, False)), f"top={above} bottom={mark}")
    r.wheel(*r.middle(), 200)
    press_last()
    check(f"long.{path}.{kind}.wheel", *chosen())
    open_it()
    x, y = r.strip("bottom")
    r.move(x, y - 2)
    r.move(x, y)
    gone = wait_for(lambda: not r.mark("bottom")[0], 12, 0.1)
    press_last()
    ok, said = chosen()
    check(f"long.{path}.{kind}.rest", bool(gone) and ok, f"mark gone={bool(gone)} {said}")
    open_it()
    keys(END)
    # Enter picks the highlighted item whether or not it is in view: its row is looked for too.
    band, seen, _, _ = r.shown(at=last_row)
    r.picture(f"{kind}-end")
    r.key(ENTER)
    ok, said = chosen()
    check(f"long.{path}.{kind}.end", seen and ok, f"band={band} rect={r.rect} {said}")


def open_submenu(r):
    """The long menu and, by the pointer on its third item, that one's submenu; its rect."""
    node = "long-menu-v3-menu"
    r.open("long", "long-menu")
    row = (r.middle()[0], r.rect[1] + PAD + 2.5 * ROW)
    before = set(o.opened_ids(r.a))
    r.move(row[0], row[1] - 2)
    r.move(*row)
    if not wait_for(lambda: (set(o.opened_ids(r.a)) - before) if r.surfaces else find(r.a.tree(), node), 3):
        raise RuntimeError("the submenu did not open")
    # A popup of a popup is drawn a little after its parent says it is at rest.
    time.sleep(0.6)
    o.settle(r.a)
    new = [i for i in o.opened_ids(r.a) if i not in before]
    r.rect = held_rect(o.rect_of(r.a, r.w, r.surfaces, new[0] if new else None, node), r.surfaces)


def others(r, path):
    reach(r, path, "context", lambda: r.open("ctx", "ctx-menu", 273), "ctx-menu")
    # Below its title: the room on that side.
    reach(r, path, "menubar", lambda: r.open("bar-bar", "bar-bar-menu"), "bar-bar-menu")


def nested(r, path):
    """A submenu and a select's list, by the same three ways."""
    reach(r, path, "sub", lambda: open_submenu(r), "long-menu", value="u", count=40, before=(RIGHT,))
    reach(r, path, "list", lambda: r.open("pick", "pick-list"), "pick-list")


def reader(r, path):
    """What an assistive client has of the long menu."""
    names = ["Zebra" if i == 49 else f"Item {i + 1}" for i in range(60)]
    client = Client(r.a.p.pid)
    attributes = lambda n: client.call(n["path"], "org.a11y.atspi.Accessible.GetAttributes")
    r.open("short", "short-menu")
    short = o.rows_read(client, [f"Row {i + 1}" for i in range(8)])
    of_short = attributes(short[0]) if short else None
    r.shut("short-menu")
    r.open("long", "long-menu")
    rows = o.rows_read(client, names)
    of_long = [attributes(n) for n in (rows[0], rows[-1])] if rows else None
    print(f"MEASURE long.{path}.reader attributes of a row, short menu={of_short} long menu first and last={of_long}", flush=True)
    held = o.holders(client, rows) if rows else []
    check(f"long.{path}.reader.items", [n["name"] for n in rows] == names and held == [("33", "Long")],
          f"{len(rows)} rows, first {[n['name'] for n in rows[:2]]} last {[n['name'] for n in rows[-2:]]}, held by {held}")
    focused = lambda n: o.FOCUSED in client.node(n["path"])["states"]
    lost = []
    if len(rows) == 60:
        r.key(HOME)
        for i in range(60):
            if i:
                r.key(DOWN)
            if not wait_for(lambda: focused(rows[i]), 3, 0.05):
                lost.append(names[i])
        # The last row is far out of the first view: the reader's place followed it there.
        r.key(HOME)
        for code, i in ((END, 59), (HOME, 0)):
            r.key(code)
            if not wait_for(lambda: focused(rows[i]), 3, 0.05):
                lost.append(f"by key {code}: {names[i]}")
    check(f"long.{path}.reader.focus", len(rows) == 60 and not lost, f"not told of the focus: {lost[:5]} ({len(lost)})")
    r.shut("long-menu")


def run(work, surfaces, size, steps, scale="1"):
    path = "surface" if surfaces else "window"
    path += "" if scale == "1" else f"-{scale}"
    # A session's folder is its own: two of one size and scale differ by their first step.
    name = f"-long-{size}-{getattr(steps[0], 'func', steps[0]).__name__}" + ("" if scale == "1" else f"-{scale}")
    comp, log, log_path, ctl, a = o.session(work, surfaces, purpose=name, bundle=BUNDLE, size=size, scale=scale)
    try:
        r = Run(a, ctl, surfaces)
        for step in steps:
            try:
                step(r, path)
            except Exception as e:
                check(f"long.{path}.{getattr(step, 'func', step).__name__}", False, f"stopped: {e!r}")
                for node in ("long-menu", "pick-list", "short-menu"):
                    r.shut(node)
    finally:
        o.end(comp, log, log_path, a, path + name)


def main():
    if not os.path.exists(o.COMPOSITOR):
        not_judged("long", "no compositor", o.COMPOSITOR)
        return 0
    work = tempfile.mkdtemp(prefix="long-menus-")
    for surfaces in (False, True):
        run(work, surfaces, "400x300", (keys, wheel, strips, ends, submenu, select))
        run(work, surfaces, "400x300", (others,))
        run(work, surfaces, "400x300", (nested,))
        # Room for more than six rows of a menu in the window.
        run(work, surfaces, "400x600", (mask,))
        # In the window the recorder says the offset in every frame (a popup's is not recorded).
        if not surfaces:
            os.environ.update(KIT_SCROLL_RECORD=os.path.join(work, "held.jsonl"), KIT_SCROLL_RECORD_KEYS="long-menu-rows")
        run(work, surfaces, "400x300", (held,))
        os.environ.pop("KIT_SCROLL_RECORD", None)
        # A window keeps what it found of an assistive client at its start.
        o.assistive(True)
        try:
            run(work, surfaces, "400x300", (reader,))
        finally:
            o.assistive(False)
        # A window with room for the menu that fits.
        run(work, surfaces, "400x600", (fits,))
        # Where a point is not a whole number of pixels, the end is still reached to the last one.
        for scale in ("1.25", "1.5"):
            run(work, surfaces, "400x300", (functools.partial(ends, scale=float(scale)),), scale)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
