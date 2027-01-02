"""The code example pages move under two fingers from anywhere on them (T159). The owner, on
2026-12-18: "I can't pan in the code example pages, so I can't actually see the code."

The canvas in dev mode, as the owner starts it, in a window of the owner's size (1567 by 935
points), on a code example page, which is larger than the stage both ways. Two fingers move
(vinput's touchpad swipe: 10 moves 16 ms apart, then 0.3 s still, then the lift, so nothing
glides) with the pointer over each part of the page:

- over a margin, over the live result and over a code view whose lines fit: a vertical and a
  horizontal swipe each move the page, on their own axis; a diagonal one over a margin moves it
  both ways (the stage pans freely);
- over a code view with a long line: a horizontal swipe scrolls the line inside the code view
  and leaves the page where it is; a swipe toward the start of a code view that is already at
  its start (nothing to scroll that way) moves the page;
- the whole page is reachable: with the stage scrolled to its end, the page's bottom edge is in
  view (nothing cut by the page's own box).

How far each thing moved is read from the inspect tree: the page's place in the stage and the
code's place in its code view. Run inside a headless session (tests/lib/session.sh), from kit/:

    python3 apps/canvas/test/pan.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, subprocess, sys, tempfile, time

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import line_call, pointer, window_rect  # noqa: E402

NODE = os.environ.get("KIT_NODE", "node")
CANVAS = os.path.join(KIT, "packages", "canvas", "node", "cli.mjs")
WINDOW = (1567, 935)  # the owner's canvas window, in points
PAGE = "Code examples/Select"  # TSX lines that fit, a Rust line longer than its column (100 characters)
ID = "example-select"
SMALL = "Foundations/Focus/Focus ring"  # a small entry sized to its content
STEP, MOVES = 144, 10  # a swipe: 10 moves of 144 points
MOVED = 60  # a swipe moved a thing when it went at least 60 points
STILL = 1.0  # and left a thing where it was within a point
failures = []


def check(name, ok, detail):
    print(("PASS " if ok else "FAIL ") + name + ": " + json.dumps(detail, default=str)[:600], flush=True)
    if not ok:
        failures.append(name)


def walk(n):
    for c in n if isinstance(n, list) else [n]:
        yield c
        yield from walk(c.get("children") or [])


class Canvas:
    def __init__(self, work=None, folders=(KIT,), **more):
        """`work`: the folder of an earlier start, whose settings are kept. `folders`: where the entries
        are. `more`: its environment's."""
        self.work = work or tempfile.mkdtemp(prefix="kit-canvas-pan-")
        self.sock = os.path.join(self.work, "inspect.sock")
        env = dict(os.environ, KIT_CANVAS_RUN=os.path.join(self.work, "run"), KIT_CANVAS_STATE=os.path.join(self.work, "state.json"),
                   KIT_INSPECT=self.sock, KIT_CANVAS_DARK="0")
        for k in ("KIT_CANVAS_MODE", "KIT_CANVAS_CONTROL", "KIT_CANVAS_SESSION", "KIT_CANVAS_SESSION_NAME"):
            env.pop(k, None)
        env.update(more)
        self.log = os.path.join(self.work, "canvas.log")
        self.p = subprocess.Popen([NODE, CANVAS, "dev", *folders, "--size", f"{WINDOW[0]}x{WINDOW[1]}"], cwd=KIT, env=env,
                                  stdout=open(self.log, "w"), stderr=subprocess.STDOUT, start_new_session=True)

    def call(self, op, **kw):
        r = line_call(self.sock, dict(op=op, **kw), 15)
        if "error" in r:
            raise RuntimeError(f"{op}: {r['error']}")
        return r.get("ok")

    def nodes(self):
        return list(walk(self.call("tree") or []))

    def node(self, id, ns=None):
        return next((n for n in (ns or self.nodes()) if n.get("id") == id), None)

    def open(self, label, want):
        e = None
        for _ in range(900):
            try:
                e = next((n for n in self.nodes() if str(n.get("id", "")).startswith("entry:") and n.get("label") == label), None)
                if e:
                    break
            except Exception:
                pass
            time.sleep(0.1)
        if not e:
            raise RuntimeError(f"no entry {label} (log: {self.log})")
        self.call("act", id=e["id"], action="press")
        for _ in range(150):
            time.sleep(0.1)
            try:
                if self.node(want):
                    return
            except Exception:
                pass
        raise RuntimeError(f"{label}: {want} not shown")

    def screen(self, b, x, y):
        o = window_rect(self.p.pid)
        return int(o["x"] + b[0] + x), int(o["y"] + b[1] + y)

    def stop(self):
        try:
            os.killpg(self.p.pid, 15)
        except ProcessLookupError:
            pass
        self.p.wait(10)


def state(c):
    """Where things are: the stage's box, the page's offset in it ([x, y]: how far the stage is
    scrolled), and each code view's offset (how far its lines are scrolled sideways)."""
    ns = c.nodes()
    stage = c.node("canvas-stage", ns)
    page = c.node("canvas-frame", ns)  # the whole page, as the stage holds it
    out = {"stage": stage and stage["bounds"], "page": page and page["bounds"]}
    if stage and page:
        out["scroll"] = [round(stage["bounds"][0] - page["bounds"][0], 1), round(stage["bounds"][1] - page["bounds"][1], 1)]
    for side in ("tsx", "rust"):
        lines = c.node(f"{ID}-{side}-lines", ns)
        if lines:
            inner = [n["bounds"][0] for n in walk(lines.get("children") or []) if n.get("bounds")]
            out[side] = round(lines["bounds"][0] - min(inner), 1) if inner else None
            out[side + "-box"] = lines["bounds"]
    return out


def swipe(c, at, dx, dy):
    """Two fingers, from the point `at` (window points), DX and DY points a move."""
    pointer("move", *at)
    pointer("move", at[0] + 1, at[1])
    pointer("move", *at)
    time.sleep(0.25)
    before = state(c)
    pointer("swipe2", dx, dy, MOVES, 16, 300)
    time.sleep(1.2)  # the lift, and any return from past an edge
    return before, state(c)


def moved(a, b, key, axis=None):
    if a.get(key) is None or b.get(key) is None:
        return None
    if axis is None:
        return round(abs(b[key] - a[key]), 1)
    return round(abs(b[key][axis] - a[key][axis]), 1)


def room(s, axis):
    """Which way to swipe on an axis so the stage has room: +1 scrolls further, -1 back."""
    stage, page = s["stage"], s["page"]
    size = 2 if axis == 0 else 3
    end = page[size] + 64 - stage[size]  # the stage's own padding, p-8, on both sides
    return 1 if s["scroll"][axis] < end / 2 else -1


def main():
    c = Canvas()
    try:
        c.open(PAGE, f"{ID}-rust-lines")
        time.sleep(0.8)
        win = window_rect(c.p.pid)
        s = state(c)
        print("window", win, "start", json.dumps(s), flush=True)
        check("pan.window-size", win and abs(win["width"] - WINDOW[0]) <= 1 and abs(win["height"] - WINDOW[1]) <= 1, win)
        stage, page = s["stage"], s["page"]
        check("pan.page-larger-than-stage", page[2] > stage[2] and page[3] > stage[3], {"stage": stage, "page": page})

        def inside(st, id, x, y):
            """Window coordinates of a point of element `id` (x, y from its left and top, moved
            into the part of it the stage shows)."""
            b, sb = c.node(id)["bounds"], st["stage"]
            px = min(max(b[0] + x, sb[0] + 24), b[0] + b[2] - 8, sb[0] + sb[2] - 24)
            py = min(max(b[1] + y, sb[1] + 24), b[1] + b[3] - 8, sb[1] + sb[3] - 24)
            return c.screen([0, 0], px, py)

        def gap(st):
            b, sb = c.node(f"{ID}-tsx")["bounds"], st["stage"]
            py = min(max(b[1] + 80, sb[1] + 24), b[1] + b[3] - 8, sb[1] + sb[3] - 24)
            return c.screen([0, 0], b[0] + b[2] + 8, py)

        spots = {
            # A margin: the gap between the two code columns (the page's own background).
            "margin": lambda st: gap(st),
            # The live result, clear of the button in its middle.
            "live": lambda st: inside(st, f"{ID}-live", 24, 24),
            "code": lambda st: inside(st, f"{ID}-tsx-lines", 120, 40),
        }
        for where, at in spots.items():
            for axis, name in ((1, "vertical"), (0, "horizontal")):
                s = state(c)
                # On a page taller than one swipe, the live result at the top can be scrolled out
                # of view by the swipes before: bring the stage back to its top first.
                if where == "live" and c.node(f"{ID}-live")["bounds"][1] + 48 > s["stage"][1] + s["stage"][3] or \
                        where == "live" and c.node(f"{ID}-live")["bounds"][1] + c.node(f"{ID}-live")["bounds"][3] < s["stage"][1] + 48:
                    c.call("scroll", id="canvas-stage", y=0)
                    time.sleep(0.6)
                    s = state(c)
                d = room(s, axis) * STEP
                before, after = swipe(c, at(s), d if axis == 0 else 0, d if axis == 1 else 0)
                m = moved(before, after, "scroll", axis)
                other = moved(before, after, "scroll", 1 - axis)
                code = moved(before, after, "tsx")
                ok = m is not None and m >= MOVED and (where != "code" or (code is not None and code <= STILL))
                check(f"pan.{where}-{name}", ok, {"page_moved": m, "page_moved_across": other, "code_moved": code, "before": before.get("scroll"), "after": after.get("scroll")})

        # A diagonal over a margin moves the page both ways: the stage pans freely.
        s = state(c)
        dx, dy = room(s, 0) * STEP, room(s, 1) * STEP // 2
        before, after = swipe(c, spots["margin"](s), dx, dy)
        mx, my = moved(before, after, "scroll", 0), moved(before, after, "scroll", 1)
        check("pan.margin-diagonal", mx is not None and mx >= MOVED and my >= MOVED / 2, {"moved": [mx, my], "before": before.get("scroll"), "after": after.get("scroll")})

        # Not held, said: a diagonal over a code view. The code view scrolls one way only, so
        # the renderer locks the gesture to its main axis (a free pan is only taken by a viewport
        # that scrolls both ways, the innermost under the pointer): the page moves on one axis.
        s = state(c)
        dx, dy = room(s, 0) * STEP, room(s, 1) * STEP // 2
        before, after = swipe(c, spots["code"](s), dx, dy)
        print("INFO pan.code-diagonal: " + json.dumps({"page_moved": [moved(before, after, "scroll", 0), moved(before, after, "scroll", 1)],
                                                        "code_moved": moved(before, after, "tsx")}), flush=True)

        # The Rust column's long line. First, toward its start while it is at its start: nothing
        # to scroll that way in the code view, so the page moves (it needs room that way).
        s = state(c)
        if s["scroll"][0] < 2 * MOVED:
            swipe(c, spots["margin"](s), STEP, 0)
            s = state(c)
        rust_at = lambda st: inside(st, f"{ID}-rust-lines", 120, 40)
        before, after = swipe(c, rust_at(s), -STEP, 0)
        m, code = moved(before, after, "scroll", 0), moved(before, after, "rust")
        check("pan.code-at-start-hands-on", m is not None and m >= MOVED and code is not None and code <= STILL,
              {"page_moved": m, "code_moved": code, "code_before": before.get("rust"), "before": before.get("scroll"), "after": after.get("scroll")})
        # Then away from its start: the line scrolls inside its code view, the page stays.
        s = state(c)
        before, after = swipe(c, rust_at(s), STEP, 0)
        m, code = moved(before, after, "scroll", 0), moved(before, after, "rust")
        check("pan.long-line-scrolls-inside", code is not None and code >= MOVED and m is not None and m <= STILL,
              {"code_moved": code, "page_moved": m, "code": [before.get("rust"), after.get("rust")]})

        # The whole page is reachable: at the stage's end, the page's bottom edge is in view.
        try:
            c.call("scroll", id="canvas-stage", y=100000)
        except RuntimeError as e:
            check("pan.whole-page", False, str(e))
        else:
            time.sleep(0.8)
            s = state(c)
            stage, page = s["stage"], s["page"]
            bottom, seen = page[1] + page[3], stage[1] + stage[3]
            check("pan.whole-page", bottom <= seen + 0.5 and bottom >= seen - 64.5, {"page_bottom": bottom, "stage_bottom": seen, "page_height": page[3]})

        # A small entry sized to its content keeps its place: centred across the stage, at its top.
        c.open(SMALL, "canvas-frame")
        time.sleep(0.8)
        ns = c.nodes()
        stage, frame = c.node("canvas-stage", ns)["bounds"], c.node("canvas-frame", ns)["bounds"]
        off = (frame[0] + frame[2] / 2) - (stage[0] + stage[2] / 2)
        check("pan.small-entry-centred", abs(off) <= 1 and abs(frame[1] - stage[1]) <= 1, {"stage": stage, "frame": frame, "off_centre": off})
    finally:
        c.stop()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
