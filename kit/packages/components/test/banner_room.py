#!/usr/bin/env python3
"""What scrolls under a `Banner` leaves it room (T2784), in app/bannerRoom.tsx, with the session's
keyboard and pointer. Linux, in the headless session. A row is "clear" when it ends above the
banner and starts inside its list.

- `banner-room.<kind>.arrows`: the arrows bring each row they choose, the last one included, wholly
  above the banner (table, list, icon grid, sidebar).
- `banner-room.<kind>.end`, `.pages`: in 2,000 rows End, and in 60 rows Page Down, end with the last
  row clear, no row passed over on the way.
- `banner-room.<kind>.click`: a press on the last row, partly under the banner, brings it clear.
- `banner-room.<kind>.reveal`: a row the app reveals glides to where it is clear.
- `banner-room.<kind>.comes` .. `.goes`: at the end, the banner coming, growing, shrinking, going and
  being taken away by the app leaves the last row clear while it is there and at the list's end once
  it is gone; also with reduced motion.
- `banner-room.<kind>.resize`: in a smaller window, where the words wrap, End still ends clear.
- `banner-room.short`: a list shorter than its window stays where it is.
- `banner-room.bare`: with no words, a list under a Banner is drawn as one with no Banner, pixel for
  pixel.
- `banner-room.sideways`: around a table wider than its pane, the rows end clear and the bar along the
  bottom runs above the banner.
- `banner-room.split`: a sidebar beside what the banner floats over keeps no room.
- `banner-room.editor`: the last line of a `DocumentEditor` is above the banner.
- `banner-room.action`: the banner's action is reached by Tab, runs with Space, and is
  told to assistive technology as a button.

    python3 banner_room.py [kind ...]     # or the kinds in BANNER_ONLY

Exit status: the number of failures."""
import os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import key  # noqa: E402
from reading import bounds, focused, out, walk  # noqa: E402
import png  # noqa: E402
from kitapp import App, pointer, window_rect  # noqa: E402
from atspi import Client  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "bannerRoom.mjs")
PICTURES = os.environ.get("KIT_JOB_FILES") or tempfile.gettempdir()
# The element that scrolls, and the one that takes the keyboard, by kind.
SCROLLS = {"table": "table-list", "list": "list-list", "icons": "icons-list", "sidebar": "sidebar-list", "virtual": "virtual", "page": "page", "editor": "editor"}
NEAR = 0.6


class Under:
    """One control of the app, started."""

    def __init__(self, kind, rows=40, size="600x360", **env):
        self.kind = kind
        env = {"BANNER_KIND": kind, "BANNER_ROWS": str(rows), **{f"BANNER_{k.upper()}": v for k, v in env.items()}}
        self.rows = rows
        self.a = App(bundle=BUNDLE, size=size, cwd=KIT, env=env)
        self.a.wait_first_frame(30)
        self.a.wait_sockets()
        self.settle()

    def settle(self, wait=0.4):
        self.a.inspect.idle(5)
        time.sleep(wait)
        self.a.inspect.idle(5)

    def press(self, button, wait=1.2):
        self.a.action(button)
        self.settle(wait)

    def key(self, name, wait=0.3):
        key(name)
        self.settle(wait)

    def scroll(self, y):
        self.a.inspect.call("scroll", id=SCROLLS[self.kind], y=y)
        self.settle()

    def focus(self):
        self.a.action(self.kind if self.kind != "virtual" else "virtual", "focus")
        self.settle()

    def row(self, i):
        return bounds(self.a, f"{self.kind}-r{i}")

    def last(self):
        return self.row(self.rows - 1)

    def frame(self):
        return bounds(self.a, SCROLLS[self.kind])

    def banner(self):
        return bounds(self.a, "banner")

    def space(self, row):
        """From the row's end to the banner's top, or to the list's end with no banner."""
        if not row:
            return None
        under = self.banner()
        end = under[1] if under else self.frame()[1] + self.frame()[3]
        return round(end - row[1] - row[3], 2)

    def is_clear(self, row):
        space = self.space(row)
        return space is not None and space >= -NEAR and row[1] >= self.frame()[1] - NEAR

    def told(self, row):
        return {"row": row, "banner": self.banner(), "list": self.frame(), "space": self.space(row)}

    def chosen(self):
        return [n["id"] for n in walk(self.a.tree()) if "selected" in (n.get("states") or []) and str(n.get("id", "")).startswith(f"{self.kind}-r")]

    def to_end(self):
        """To the end as a person goes there, with the last row chosen where rows are chosen."""
        if self.kind in ("table", "list", "icons", "sidebar"):
            self.focus()
            self.key("End", 0.8)
        elif self.kind == "editor":
            # The field's bounds are its whole text's, whose middle is out of the window: no click.
            self.focus()
            key("ctrl+End")
            self.settle(0.8)
        else:
            self.scroll(1e7)

    def stop(self):
        self.a.stop()


def with_app(kind, name, body, **how):
    u = None
    try:
        u = Under(kind, **how)
        body(u)
    except Exception as e:
        check(f"banner-room.{kind}.{name}", False, repr(e))
    finally:
        if u:
            u.stop()


def arrows(u):
    # From four lines above the end: each press brings its row into view, the last one too.
    u.focus()
    seen = []
    # To the last line: there Down leaves the choice where it is.
    for _ in range(12):
        u.key("Down", 0.5)
        now = u.chosen()
        if not now or (seen and seen[-1][0] == now[0]):
            break
        row = bounds(u.a, now[0])
        seen.append((now[0], u.is_clear(row), u.space(row)))
    # In a grid the last line holds several items: any of them.
    across = 4 if u.kind == "icons" else 1
    check(f"banner-room.{u.kind}.arrows", bool(seen) and int(seen[-1][0].rsplit("-r", 1)[1]) >= u.rows - across and all(ok for _, ok, _ in seen), {"rows": seen, "banner": u.banner()})


def end(u):
    u.focus()
    u.key("End", 1.0)
    check(f"banner-room.{u.kind}.end", u.is_clear(u.last()), u.told(u.last()))


def pages(u):
    u.focus()

    def seen():
        return [i for i in range(u.rows) if u.is_clear(u.row(i))]

    before, gaps, steps = seen(), [], []
    for _ in range(40):
        u.key("Page_Down", 0.6)
        now = seen()
        steps.append((now[:1], now[-1:]))
        if now and before and now[0] > before[-1] + 1:
            gaps.append((before[-1], now[0]))
        if now == before:
            break
        before = now
    check(f"banner-room.{u.kind}.pages", u.is_clear(u.last()) and not gaps, {"passed over": gaps, "steps": steps[-4:], **u.told(u.last())})


def press_row(u):
    # Where the list starts and how far apart its lines are, before it moves.
    first = u.row(0)
    across = next(i for i in range(1, 40) if u.row(i)[1] > first[1] + 1)
    pitch = u.row(across)[1] - first[1]
    u.focus()
    u.key("End", 1.0)
    at_end = u.last()
    offset = first[1] + ((u.rows - 1) // across) * pitch - at_end[1]
    # Back up, so that the banner's top runs through the last row.
    down = u.banner()[1] - at_end[1] - at_end[3] / 2
    u.scroll(offset - down)
    row, under = u.last(), u.banner()
    if not (row and row[1] + 4 < under[1] < row[1] + row[3] - 4):
        check(f"banner-room.{u.kind}.click", False, {"the last row is not across the banner's top": u.told(row), "offset": offset, "down": down})
        return
    window = window_rect(u.a.p.pid)
    pointer("move", int(window["x"] + row[0] + 12), int(window["y"] + (row[1] + under[1]) / 2))
    pointer("click")
    u.settle(1.0)
    check(f"banner-room.{u.kind}.click", u.is_clear(u.last()) and u.chosen() == [f"{u.kind}-r{u.rows - 1}"], {"chosen": u.chosen(), **u.told(u.last())})


def reveal(u):
    u.press("reveal", 3.0)
    check(f"banner-room.{u.kind}.reveal", u.is_clear(u.last()), u.told(u.last()))


def comes_and_goes(u, name=""):
    u.to_end()
    bare = u.last()
    if bare is None:
        check(f"banner-room.{u.kind}.comes{name}", False, "the last row is not in the list at its end")
        return
    seen = {"comes": None, "grows": None, "shrinks": None}
    for step, button in (("comes", "toggle"), ("grows", "long"), ("shrinks", "long")):
        u.press(button)
        row = u.last()
        check(f"banner-room.{u.kind}.{step}{name}", u.is_clear(row), u.told(row))
        seen[step] = u.banner()
    check(f"banner-room.{u.kind}.words{name}", bool(seen["grows"]) and seen["grows"][3] > seen["comes"][3] + 4, seen)
    u.press("toggle", 1.6)
    row = u.last()
    check(f"banner-room.{u.kind}.goes{name}", u.banner() is None and row is not None and abs(row[1] - bare[1]) <= NEAR, {"row": row, "was": bare})
    u.press("toggle")
    u.press("later", 2.0)
    row = u.last()
    check(f"banner-room.{u.kind}.taken{name}", u.banner() is None and row is not None and abs(row[1] - bare[1]) <= NEAR, {"row": row, "was": bare, "banner": u.banner()})


def reduced(u):
    u.a.inspect.call("reduced_motion", on=True)
    comes_and_goes(u, ".reduced")


def resize(u):
    u.to_end()
    u.press("long")
    wide = u.banner()
    u.a.inspect.call("resize", width=360, height=300)
    u.settle(1.2)
    narrow = u.banner()
    u.key("Home", 0.8)
    u.to_end()
    row = u.last()
    check(f"banner-room.{u.kind}.resize", narrow[3] > wide[3] and u.is_clear(row), {"wide": wide, "narrow": narrow, **u.told(row)})


def short(kind):
    def body(u):
        with_banner = [u.row(i) for i in range(3)]
        u.press("toggle")
        without = [u.row(i) for i in range(3)]
        u.press("toggle")
        if kind in ("table", "list"):
            u.focus()
            u.key("End", 0.8)
        u.scroll(1000)
        after = [u.row(i) for i in range(3)]
        check(f"banner-room.short.{kind}", with_banner == without == after and None not in after, {"with": with_banner, "without": without, "after": after})
    with_app(kind, "short", body, rows=3)


def picture(u, name):
    """The window's pixels, row by row."""
    path = os.path.join(PICTURES, f"banner-room-{name}.png")
    u.a.inspect.snapshot(path)
    return png.read(path)[2]


def bare(kind):
    shots = {}
    for how in ("bare", "under"):
        def body(u):
            top = [u.row(i) for i in range(3)], picture(u, f"{kind}-{how}-top")
            u.to_end()
            shots[how] = (*top, u.last(), picture(u, f"{kind}-{how}-end"))
        with_app(kind, "bare", body, **({"bare": "1"} if how == "bare" else {"hidden": "1"}))
    if len(shots) == 2:
        a, b = shots["bare"], shots["under"]
        differ = [sum(1 for x, y in zip(a[i], b[i]) if x != y) for i in (1, 3)]
        check(f"banner-room.bare.{kind}", a[0] == b[0] and a[2] == b[2] and a[2] is not None and differ == [0, 0], {"rows": [a[0], b[0]], "last": [a[2], b[2]], "lines that differ": differ})


def split(u):
    def side():
        return bounds(u.a, "places-r39"), bounds(u.a, "places-list")

    u.a.action("places", "focus")
    u.settle()
    u.key("End", 0.8)
    row, frame = side()
    below = row and frame[1] + frame[3] - row[1] - row[3]
    u.a.action("table", "focus")
    u.settle()
    u.key("End", 0.8)
    table = bounds(u.a, "table-r39")
    under = u.banner()
    ok = row is not None and below <= 16 and row[1] + row[3] > under[1] and table is not None and table[1] + table[3] <= under[1] + NEAR
    check("banner-room.split", bool(ok), {"sidebar row": row, "sidebar": frame, "table row": table, "banner": under})


def editor(u):
    u.to_end()
    rows = picture(u, "editor")
    under = u.banner()
    # The lines are two blocks at the start of each, well clear of the banner beside them. The field's
    # bounds are its whole text's, so the picture is read from the buttons' row down to its end.
    paper = rows[len(rows) - 6][4]
    inked = [y for y in range(40, len(rows) - 4)
             if any(sum(abs(p - q) for p, q in zip(rows[y][x], paper)) > 200 for x in range(20, 48))]
    check("banner-room.editor", bool(inked) and under[0] > 60 and inked[-1] < under[1], {"last inked line": inked[-1:], "banner": under, "picture": len(rows), "field": u.frame()})


def action(u):
    u.focus()
    reached = []
    for _ in range(4):
        u.key("Tab")
        reached.append(focused(u.a))
        if focused(u.a) == ["banner-action"]:
            break
    check("banner-room.action.tab", focused(u.a) == ["banner-action"], reached)
    # Return is the window's default button's (usePressable.ts), so Space runs this one.
    u.key("space", 1.2)
    check("banner-room.action.space", out(u.a, "presses") == "1" and u.banner() is None, [out(u.a, "presses"), u.banner()])
    print(f"banner-room: after the action took the banner away, the focus is on {focused(u.a)}", flush=True)
    u.press("toggle")
    client = Client(u.a.p.pid)
    time.sleep(1.0)
    button = client.find("Dismiss")
    words = [n for n in client.walk() if n["name"].startswith("Not saved")]
    check("banner-room.action.read", button is not None and ("button" in button["role"] or button["role"] == "43") and bool(words), {"button": button, "words": [(n["role"], n["name"]) for n in words]})
    if button:
        client.call(button["path"], "org.a11y.atspi.Action.DoAction", "0")
        u.settle(1.2)
        check("banner-room.action.assistive", out(u.a, "presses") == "2" and u.banner() is None, [out(u.a, "presses"), u.banner()])


def main():
    if not os.path.exists(BUNDLE):
        check("banner-room.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    only = sys.argv[1:] or os.environ.get("BANNER_ONLY", "").split()

    def wants(kind):
        return not only or kind in only

    session = os.path.join(KIT, "tests", "lib", "session.sh")
    subprocess.run([session, "assistive", "on"], check=True, capture_output=True, timeout=10)
    for kind in ("table", "list", "icons", "sidebar"):
        if not wants(kind):
            continue
        with_app(kind, "arrows", arrows, rows=200 if kind == "icons" else 40, selected="r180" if kind == "icons" else "r34")
        if kind != "sidebar":
            with_app(kind, "end", end, rows=2000)
            with_app(kind, "pages", pages, rows=60)
            with_app(kind, "click", press_row, rows=40)
            with_app(kind, "reveal", reveal, rows=200)
        with_app(kind, "comes", comes_and_goes, rows=200, hidden="1")
        with_app(kind, "resize", resize, rows=200)
    for kind in ("virtual", "page"):
        if wants(kind):
            with_app(kind, "comes", comes_and_goes, rows=2000 if kind == "virtual" else 60, hidden="1")
    if wants("table"):
        with_app("table", "reduced", reduced, rows=200, hidden="1")
        for kind in ("table", "list"):
            short(kind)
            bare(kind)
        with_app("split", "split", split, rows=40)
        with_app("table", "action", action, rows=40)
    if wants("editor"):
        with_app("editor", "end", editor, rows=80)
    if wants("sideways"):
        def sideways(u):
            u.kind = "table"
            u.focus()
            u.key("End", 0.8)
            row = u.last()
            check("banner-room.sideways", u.is_clear(row), u.told(row))
            # The bar along the bottom shows at once on a swipe across. Left of the banner, the only
            # long run of one colour under the header is its knob: above the banner's top.
            window = window_rect(u.a.p.pid)
            pointer("move", int(window["x"] + 300), int(window["y"] + 150))
            pointer("swipe2", 8, 0, 6, 16)
            time.sleep(0.1)
            rows, under = picture(u, "sideways"), u.banner()
            paper = rows[len(rows) - 2][2]

            def inked(y):
                return sum(sum(abs(p - q) for p, q in zip(rows[y][x], paper)) > 40 for x in range(20, 120))

            knob = [y for y in range(80, len(rows) - 1) if inked(y) == 100]
            check("banner-room.sideways.bar", bool(knob) and under[1] - 40 < knob[0] and knob[-1] < under[1], {"knob rows": knob, "banner": under, "picture": len(rows)})
        with_app("sideways", "sideways", sideways, rows=40)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
