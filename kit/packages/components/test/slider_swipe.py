#!/usr/bin/env python3
"""Two fingers swiped over a slider (T2900; test/app/sliderSwipe.tsx), under our compositor,
headless with its test input, which sends a stroke as a touchpad's: amounts, then the stop. The
compositor's mapping is set linear, so what is sent is the fingers' travel. The content goes the
fingers' way (natural scrolling), so a finger moving right is a negative amount.

- `slider-swipe.follows`: a sideways swipe moves the value by the fingers' travel over the knob's,
  both ways, tells it as it goes, no more often than there are movements, and says it settled at the
  lift. A stroke that goes on past the end stays at the end, and moves it at once as it turns back.
- `slider-swipe.keeps`: a stroke that began on the slider scrolls nothing, also at its end and when
  it turns up and down.
- `slider-swipe.flick`: a fast swipe lifted at once: nothing coasts, neither the value nor the page.
- `slider-swipe.coasting`: a page flicked up with a slider coming under the pointer as it coasts
  goes on as far as where none comes, and the slider is left alone.
- `slider-swipe.up-and-down`: scrolls the page and leaves the value.
- `slider-swipe.began-elsewhere`: a stroke that was scrolling the page goes on scrolling it when the
  slider comes under the pointer, and sideways then moves nothing.
- `slider-swipe.not-asked`, `slider-swipe.off`: a slider that is not for swiping, and one that is off,
  take nothing, and the page scrolls.
- `slider-swipe.wheel`: a mouse's wheel over the slider scrolls the page as it did, and moves no value.

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from scroll_points import start, stop, the_window  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "sliderSwipe.mjs")
STEP, MOVE_MS, REST_MS = 10.0, 30, 350
# The sliders' width and the page's padding (test/app/sliderSwipe.tsx).
WIDTH, PADDING = 320, 16


class Page:
    def __init__(self, ctl, a):
        self.ctl, self.a = ctl, a
        self.w = wait_for(lambda: the_window(ctl), 10)

    def node(self, id):
        return find(self.a.tree(), id)

    def read(self, id="swiped"):
        """The slider's value, how often it was told a change, and what it last settled on."""
        self.a.inspect.idle(5)
        value, changes, end = self.node(f"{id}-says")["label"].split()
        return float(value), int(changes), None if end == "none" else float(end)

    def place(self):
        """How far down the page is scrolled."""
        self.a.inspect.idle(5)
        return self.node("page")["bounds"][1] - self.node("content")["bounds"][1]

    def knob(self, id):
        self.a.inspect.idle(5)
        found = wait_for(lambda: self.node(f"{id}-knob"), 10)
        if not found:
            raise RuntimeError(f"no {id}-knob in {self.a.tree()}"[:3000])
        return found["bounds"]

    def travel(self, id="swiped"):
        """The knob's travel: the slider's width less the knob."""
        return WIDTH - self.knob(id)[2]

    def point(self, id="swiped", above=0, aside=0):
        """The pointer on the middle of the slider, or `above` points over it."""
        x, y, w, h = self.knob(id)
        # The slider stands at the content's padding; a slider has no node of its own to read.
        px, py = self.w["x"] + PADDING + WIDTH / 2 + aside, self.w["y"] + y + h / 2 - above
        ask(self.ctl, {"cmd": "test_motion", "x": px, "y": py + 1})
        ask(self.ctl, {"cmd": "test_motion", "x": px, "y": py})
        time.sleep(0.2)

    def move(self, dx=0.0, dy=0.0):
        req = {"cmd": "test_scroll", "source": "finger"}
        req.update({k: v for k, v in (("dx", dx), ("dy", dy)) if v})
        r = ask(self.ctl, req)
        if not r.get("ok"):
            raise RuntimeError(f"test_scroll: {r}")
        time.sleep(MOVE_MS / 1000)

    def lift(self, rest=True):
        if rest:
            time.sleep(REST_MS / 1000)
        ask(self.ctl, {"cmd": "test_scroll", "source": "finger", "dx": 0, "dy": 0})
        time.sleep(0.5)

    def swipe(self, dx=0.0, dy=0.0, n=6, rest=True):
        for _ in range(n):
            self.move(dx, dy)
        self.lift(rest)

    def rest(self):
        """Where the page is once it has stopped."""
        was = self.place()
        for _ in range(40):
            time.sleep(0.25)
            now = self.place()
            if abs(now - was) < 0.5:
                break
            was = now
        return now

    def top(self):
        """The page back at its top, by the wheel, so each check starts alike."""
        # By the window, not by a slider: a scrolled page may have carried it out of the window.
        ask(self.ctl, {"cmd": "test_motion", "x": self.w["x"] + PADDING + WIDTH / 2, "y": self.w["y"] + 250})
        time.sleep(0.2)
        for _ in range(60):
            if self.place() < 1:
                break
            ask(self.ctl, {"cmd": "test_scroll", "source": "wheel", "dy": -60, "v120_y": -480})
            time.sleep(0.4)


def near(a, b, by=0.006):
    return abs(a - b) <= by


def checks(p):
    travel = p.travel()
    p.point()
    at, n0, _ = p.read()
    place = p.place()

    # The fingers go right, 60 points: the content's way, so negative amounts.
    p.swipe(dx=-STEP)
    right, n1, end1 = p.read()
    p.swipe(dx=STEP, n=3)
    left, _, end2 = p.read()
    check("slider-swipe.follows.distance", near(right - at, 60 / travel) and near(left - right, -30 / travel),
          {"from": at, "right": right, "left": left, "travel": travel})
    check("slider-swipe.follows.told", 0 < n1 - n0 <= 6 and end1 is not None and near(end1, right, 0.001) and near(end2, left, 0.001),
          {"changes": n1 - n0, "movements": 6, "settled": [end1, end2]})

    # Past the end by far, then back 30 points: the value leaves the end by as much.
    for _ in range(10):
        p.move(dx=-60)
    at_end = p.read()[0]
    p.move(dx=30)
    back = p.read()[0]
    p.move(dy=40)
    p.move(dy=-80)
    p.lift()
    check("slider-swipe.follows.end", near(at_end, 1, 0.001) and near(back, 1 - 30 / travel), {"at end": at_end, "30 back": back})
    check("slider-swipe.keeps", abs(p.place() - place) < 0.5 and near(p.read()[0], back, 0.001), {"page": [place, p.place()], "value": p.read()[0]})

    before = p.read()[0]
    p.swipe(dx=25, n=5, rest=False)
    soon = p.read()[0]
    time.sleep(1.0)
    check("slider-swipe.flick", near(soon - before, -125 / travel) and p.read()[0] == soon and abs(p.place() - place) < 0.5,
          {"before": before, "at lift": soon, "later": p.read()[0], "page": [place, p.place()]})

    value = p.read()
    p.swipe(dy=STEP, n=4)
    went = p.place() - place
    check("slider-swipe.up-and-down", went > 20 and p.read()[:2] == value[:2], {"page moved": went, "value": [value, p.read()]})

    # The fingers take the page 240 points; the far slider comes under the pointer after 330 or so, coasting.
    went = {}
    for where, aside in (("over", 0), ("aside", 220)):
        p.top()
        p.point(above=50, aside=aside)
        value, place = p.read("far"), p.place()
        _, ky, _, kh = p.knob("far")
        under = ky + kh / 2 - (p.knob("swiped")[1] + kh / 2 - 50)
        p.swipe(dy=40, n=6, rest=False)
        went[where] = p.rest() - place
    # `under`: how far the page had to go for the slider to reach the pointer, more than the fingers took it.
    check("slider-swipe.coasting", 240 < under < went["over"] and went["over"] > 0.8 * went["aside"] > 0 and p.read("far")[:2] == value[:2],
          {"page went": went, "slider under after": under, "value": [value, p.read("far")]})

    p.top()
    value, place = p.read(), p.place()
    # Over the page above the slider: fingers up, the content goes up and the slider comes under.
    p.point(above=60)
    for _ in range(6):
        p.move(dy=STEP)
    midway = p.place()
    for _ in range(6):
        p.move(dx=-STEP, dy=2)
    p.lift()
    check("slider-swipe.began-elsewhere", midway - place > 40 and p.place() > midway and p.read()[:2] == value[:2],
          {"page": [place, midway, p.place()], "value": [value, p.read()]})

    for name, id in (("not-asked", "plain"), ("off", "off")):
        p.top()
        p.point(id)
        value, place = p.read(id), p.place()
        p.swipe(dx=-STEP, dy=0)
        sideways = p.read(id)
        p.swipe(dy=STEP)
        check(f"slider-swipe.{name}", sideways[:2] == value[:2] and p.read(id)[:2] == value[:2] and p.place() - place > 40,
              {"value": [value, sideways, p.read(id)], "page moved": p.place() - place})

    p.top()
    p.point()
    value, place = p.read(), p.place()
    ask(p.ctl, {"cmd": "test_scroll", "source": "wheel", "dy": 15, "v120_y": 120})
    time.sleep(0.8)
    check("slider-swipe.wheel", p.place() - place > 60 and p.read()[:2] == value[:2], {"page moved": p.place() - place, "value": [value, p.read()]})


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("slider-swipe.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED slider-swipe: SKIPPED, no compositor at {where}")
        return 0
    if not os.path.exists(BUNDLE):
        check("slider-swipe.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)}")
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-slider-swipe-", dir="/tmp")
    comp, log, log_path, rt, ctl = start(1, work, "slider-swipe")
    a = None
    try:
        a = App(bundle=BUNDLE, size="600x500", painter="cpu", env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": "slider-swipe"}, cwd=KIT)
        a.wait_first_frame(30)
        a.wait_sockets()
        r = ask(ctl, {"cmd": "set_scrolling", "gain": 1, "v_half": 0, "top": 1})
        if not r.get("ok"):
            raise RuntimeError(f"set_scrolling: {r}")
        checks(Page(ctl, a))
    finally:
        if a:
            a.stop()
        stop(comp, log, log_path, "slider-swipe.log")
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
