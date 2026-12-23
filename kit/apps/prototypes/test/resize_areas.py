#!/usr/bin/env python3
"""The window resize areas entry (T448; resize-areas/), driven by a real pointer: in its own window
(test/app/resizeAreas.tsx) in the headless session at scale 1, the virtual pointer presses in each
of the eight resize areas of the middle window, as the compositor's rule places them at the
defaults, drags, and lets go; the window's frame, read back from the inspect tree, has moved the
edges that area names by the pointer's travel and no other. A press 5 points outside each edge,
dragged the same way, moves nothing. A drag of the bar moves the window and resizes nothing.

Linux, in the headless session, after building the test app:

    (cd apps/prototypes/test/app && node ../../../../packages/cli/node/cli.mjs build --entry resizeAreas.tsx --css app.css --out dist/resizeAreas.mjs)
    eval "$(tests/lib/session.sh start 1)"; python3 apps/prototypes/test/resize_areas.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import SESSION, App, find, pointer, window_rect  # noqa: E402
from behaviour import check, failures  # noqa: E402

W = "resize-areas-medium"
BY = (30, 20)


def raw(*cmd):
    with open(os.path.join(SESSION, "vinput"), "w") as f:
        f.write(" ".join(str(c) for c in cmd) + "\n")


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "resizeAreas.mjs"), size="1200x760")
    try:
        a.wait_first_frame()
        a.inspect.idle(5)

        def frame():
            b = find(a.tree(), f"{W}-frame")["bounds"]
            return [round(v) for v in b]

        def settle():
            a.inspect.idle(5)
            time.sleep(0.2)

        def drag(x, y, by, steps=10):
            """Presses at (x, y), window points, moves by `by` in steps, lets go."""
            o = window_rect(a.p.pid)
            sx, sy = o["x"] + x, o["y"] + y
            pointer("move", sx, sy)
            time.sleep(0.05)
            raw("down")
            time.sleep(0.05)
            for i in range(1, steps + 1):
                raw("move", sx + round(by[0] * i / steps), sy + round(by[1] * i / steps))
                time.sleep(0.016)
            time.sleep(0.05)
            raw("up")
            settle()

        def areas(f):
            x0, y0, w, h = f
            x1, y1, mx, my = x0 + w, y0 + h, x0 + w // 2, y0 + h // 2
            # Each area, at a point the rule gives it (test/resize-areas.test.mjs): an edge's middle
            # 2 points outside; a corner 2 points outside its top or bottom edge, 12 along from
            # the corner, and its notch.
            return [
                ("top", {"top"}, (mx, y0 - 2)),
                ("bottom", {"bottom"}, (mx, y1 + 2)),
                ("left", {"left"}, (x0 - 2, my)),
                ("right", {"right"}, (x1 + 2, my)),
                ("top-left", {"top", "left"}, (x0 + 12, y0 - 2)),
                ("top-right", {"top", "right"}, (x1 - 12, y0 - 2)),
                ("bottom-left", {"bottom", "left"}, (x0 + 1, y1 - 1)),
                ("bottom-right", {"bottom", "right"}, (x1 - 1, y1 - 1)),
            ]

        def edges_of(f):
            return {"left": f[0], "top": f[1], "right": f[0] + f[2], "bottom": f[1] + f[3]}

        def moved(before, after):
            b, c = edges_of(before), edges_of(after)
            return {k: c[k] - b[k] for k in b if c[k] != b[k]}

        check("resize-areas.opens", find(a.tree(), f"{W}-hit") is not None, find(a.tree(), f"{W}-hit"))
        for name, names, (x, y) in areas(frame()):
            before = frame()
            # The points again, from where the window is now.
            x, y = dict((n, p) for n, _, p in areas(before))[name]
            drag(x, y, BY)
            after = frame()
            want = {k: (BY[0] if k in ("left", "right") else BY[1]) for k in names}
            check(f"resize-areas.drag-{name}", moved(before, after) == want, {"at": [x, y], "before": before, "after": after, "moved": moved(before, after), "want": want})
            # Back as it was, from the same area, now where the window is.
            x, y = dict((n, p) for n, _, p in areas(after))[name]
            drag(x, y, (-BY[0], -BY[1]))
        f = frame()
        x0, y0, w, h = f
        for name, (x, y) in (("top", (x0 + w // 2, y0 - 5)), ("bottom", (x0 + w // 2, y0 + h + 5)), ("right", (x0 + w + 5, y0 + h // 2))):
            before = frame()
            drag(x, y, BY)
            check(f"resize-areas.five-outside-{name}", frame() == before, {"at": [x, y], "before": before, "after": frame()})
        before = frame()
        drag(x0 + w // 2, y0 + 20, BY)
        after = frame()
        check("resize-areas.bar-moves", after == [before[0] + BY[0], before[1] + BY[1], before[2], before[3]], {"before": before, "after": after})
    finally:
        a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
