#!/usr/bin/env python3
"""A change made with `instantly` lands at once, and an ordinary change beside it moves, also when both
reach the renderer in one frame (T2394; docs/protocol.md, "Motion"). The app is test/app/instantly.tsx,
on sway: in each window a box that `instantly` changes, and two that an ordinary change does, one of them
inside the first.

- `instantly.alone`, `.ordinary`: each by itself: the one is never seen on its way, the other is.
- `.before`, `.after`: two batches with nothing between them, the ordinary one first or last, while
  something else in the window moves: most of them share a frame. That is the renderer's timing, so each
  is made RUNS times.
- `.one`, `.turned`: both in one handler, in either order; `.one.press`, `.turned.press`: of a press.
- `.grown`: in one handler, in a commit that the renderer runs the view for more than once: a list in the
  window grows with it.
- `.window.before`, `.window.after`: in the app's second window, which is kept from taking what the first
  batch left for it until the second is there (KIT_TEST_HOLD_SHARES, the checks' build): always one frame.
- `.surface.before`, `.surface.after`: the same in a shell surface.
- `.next`: what `instantly` changed in a frame with an ordinary change moves with the next one of its own.

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import several_surfaces as surfaces  # noqa: E402
import several_windows as several  # noqa: E402
from checks import check, failures  # noqa: E402

several.BUNDLE = os.path.join(HERE, "app", "dist", "instantly.mjs")
KIT = {"id": "com.rougeos.test.Instantly", "titleBar": "hidden", "size": [420, 300]}
ENDS = (100, 300)
BOXES = ("moved", "inside", "beside")
RUNS = 6
# The spring takes half a second: one that moves is seen on its way well within this.
LOOK_S = 0.3


class Trial:
    def __init__(self, work, of):
        self.held = os.path.join(work, "held")
        env = {"KIT_TEST_HOLD_SHARES": self.held, **({"KIT_SHELL": "1"} if of == "surface" else {})}
        self.s = several.Several(work, several.Sway(), of, kit=KIT, ids="a,b", env=env)
        self.at = {"a": ENDS[0], "b": ENDS[0]}
        is_open = surfaces.shown(self.s.a, "a", "b")[0] if of == "surface" else self.s.opened("a", "b")
        if not is_open:
            self.s.stop()
            raise RuntimeError(f"neither {of} opened, or one: " + open(self.s.a.err_path, errors="replace").read()[-1500:])

    def widths(self, id):
        drawn = self.s.a.inspect.call("drawn", ids=[f"{box}-{id}" for box in BOXES], surface=id)
        return {box: drawn[f"{box}-{id}"]["bounds"][2] for box in BOXES}

    def seen(self, id):
        """How often each box is seen on its way, from now on."""
        on_way, end = dict.fromkeys(BOXES, 0), time.time() + LOOK_S
        while time.time() < end:
            for box, width in self.widths(id).items():
                on_way[box] += ENDS[0] + 0.5 < width < ENDS[1] - 0.5
        return on_way

    def turn(self, id):
        self.at[id] = sum(ENDS) - self.at[id]
        return self.at[id]

    def go(self, id, how, to=None):
        self.s.cmd("go", id=id, how=how, to=self.at[id] if to is None else to)

    def made(self, id, act):
        """What is seen once `act` has changed the window's boxes to the other width, and then at rest."""
        self.s.rest("a", "b")
        act(self.turn(id))
        seen = self.seen(id)
        self.s.rest("a", "b")
        return {**seen, "rest": self.widths(id), "to": self.at[id]}

    def level(self, id, how):
        """Brings along the boxes that `how` changes, and waits until all are at one width: a window that
        has not drawn a change yet is at rest too."""
        self.go(id, how)
        if not several.wait_for(lambda: all(abs(w - self.at[id]) < 0.5 for w in self.widths(id).values()), 5, 0.02):
            raise RuntimeError(f"{how}: the boxes did not come level: {self.widths(id)}, to {self.at[id]}")

    def shared(self, first, last):
        """Two batches for `b`, which has not taken the first when the second comes."""
        def act(_):
            open(self.held, "w").close()
            self.go("b", first)
            time.sleep(0.05)
            os.remove(self.held)
            self.go("b", last)
        return act

    def stop(self):
        if os.path.exists(self.held):
            os.remove(self.held)
        self.s.stop()


def lands(name, runs, moves=True):
    """`moved` was never seen on its way and is where it should be; the ordinary ones were seen, if they
    were changed."""
    ok = all(r["moved"] == 0 and r["rest"]["moved"] == r["to"] for r in runs)
    if moves:
        ok = ok and all(r["beside"] and r["inside"] and r["rest"]["beside"] == r["to"] for r in runs)
    check(f"instantly.{name}", ok, {"travelled": sum(r["moved"] > 0 for r in runs), "ordinary_travelled": sum(r["beside"] > 0 for r in runs),
                                    "inside_travelled": sum(r["inside"] > 0 for r in runs), "of": len(runs), "last": runs[-1]})


def further(t, of):
    lands(f"{of}.before", [t.made("b", t.shared("ordinary", "alone")) for _ in range(4)])
    lands(f"{of}.after", [t.made("b", t.shared("alone", "ordinary")) for _ in range(4)])


def main():
    def stirred(how):
        def act(_):
            t.go("a", "stir")
            time.sleep(0.1)
            t.go("a", how)
        return act

    os.makedirs("build", exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="in-", dir="build") as work:
        t = Trial(os.path.abspath(work), "window")
        try:
            # `moved` alone: the ordinary ones are brought along after each.
            runs = []
            for _ in range(3):
                runs.append(t.made("a", lambda to: t.go("a", "alone")))
                t.level("a", "ordinary")
            lands("alone", runs, moves=False)
            runs = []
            for _ in range(3):
                runs.append(t.made("a", lambda to: t.go("a", "ordinary")))
                t.level("a", "alone")
            check("instantly.ordinary", all(r["beside"] and r["inside"] and not r["moved"] for r in runs), {"last": runs[-1]})
            runs = []
            for _ in range(4):
                t.made("a", stirred("before"))
                runs.append(t.made("a", lambda to: t.go("a", "moves")))
                t.level("a", "ordinary")
            check("instantly.next", all(r["moved"] and r["rest"]["moved"] == r["to"] for r in runs), {"last": runs[-1]})
            lands("before", [t.made("a", stirred("before")) for _ in range(RUNS)])
            for how in ("one", "turned"):
                lands(how, [t.made("a", lambda to: t.go("a", how)) for _ in range(RUNS)])
            runs = []
            for _ in range(RUNS):
                t.go("a", "short")
                runs.append(t.made("a", lambda to: t.go("a", "grown")))
            lands("grown", runs)
            runs = []
            for _ in range(RUNS):
                runs.append(t.made("a", stirred("after")))
                t.level("a", "ordinary")
            lands("after", runs, moves=False)
            for how in ("one", "turned"):
                lands(f"{how}.press", [t.made("a", lambda to: t.s.a.inspect.call("act", id=f"{how}-a", action="press", surface="a")) for _ in range(4)])

            further(t, "window")
        finally:
            t.stop()
        t = Trial(os.path.abspath(work), "surface")
        try:
            further(t, "surface")
        finally:
            t.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
