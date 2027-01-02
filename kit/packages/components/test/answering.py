#!/usr/bin/env python3
"""An app of ours whose code is stuck, under our compositor (T662; docs/threads.md, "Busy state"). The
compositor asks whether a client answers when the person acts on its window, and calls it not answering
when nothing comes back within PING_MS (3 s but in this check). The framework answers once the app's code
has turned.

- **answering.stuck**: the app's thread is held and the window pressed. The window is drawn busy and says
  so (`marked`), and after that the compositor finds the app not answering: it draws nothing of its own
  over the window, which stays darkened once and not twice (`is_once`), and the app is told nothing. Let go, the app answers and the window's word goes.
  Stuck again, a press on its close button closes the window while the app is held.
  `.framed`: the same in the compositor's own frame. `.told`, in both: the window's word goes out right
  before a frame, and is taken back so (the app's own requests).
- **answering.two**: an app of two windows: both are found so, and both say it.
- **answering.loading**: code that is still loading behind a window not shown yet is no stuck app; the same
  app, once its window has shown, is.
- **answering.slow**: an app that works for SLOW_MS in pieces, pressed meanwhile, is not found stuck.
- **answering.ended**: an app whose thread has ended is found so too, and its window can be closed.
- **answering.interface**: with the app's JavaScript on the interface thread, which cannot draw while it is
  stuck, the compositor darkens the window; and not one that works.

The app is test/app/lifetime.tsx, and test/app/severalWindows.tsx for two windows. Needs our compositor's
binary, as the painter's check (painter.py): UNJUDGED without it, except where the run must have one.

    python3 packages/components/test/answering.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import shape  # noqa: E402
from checks import check, failures  # noqa: E402
from kitapp import line_call  # noqa: E402
from lifetime import DECLARED, KEPT, PLAIN, Started, count  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from pixels import near, pixel, png_rows  # noqa: E402
from several_windows import Several  # noqa: E402

PING_MS = 1500
# The window is drawn busy well before that.
BUSY = {"KIT_BUSY_MS": "500"}
# How long a compositor that has marked nothing by then never will for that ping.
PAST_PING_S = PING_MS / 1000 + 0.7
# A client is asked once a second at most (the compositor's PING_EVERY).
NEXT_PING_S = 1.1
SLOW_MS = 6000
# The ground of the test apps' windows.
GROUND = (255, 255, 255)


class Ours:
    name = "ours"

    def __init__(self, work):
        os.environ["ROUGE_COMPOSITOR_TEST_PING_MS"] = str(PING_MS)
        self.comp, self.log, self.log_path, rt, self.ctl = shape.start(1, work, "answering")
        self.env = {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": "answering"}
        self.go = os.path.join(work, "go")

    def all(self):
        return ask(self.ctl, {"cmd": "windows"}).get("windows", [])

    def windows(self, _app):
        """The windows on screen by title (severalWindows)."""
        return {w["title"]: w for w in self.all() if w.get("mapped")}

    def shown(self):
        return next((w for w in self.all() if w.get("mapped")), None)

    def click(self, x, y):
        ask(self.ctl, {"cmd": "test_click", "x": int(x), "y": int(y)})

    def press_in(self, w):
        """In the window's left edge, where nothing takes a press."""
        self.click(w["x"] + 10, w["y"] + w["height"] / 2)

    def press_close(self, w):
        x, y = (8, -14) if w["decorated"] else w["shape"]["controls"]
        self.click(w["x"] + x + 7, w["y"] + y)

    def ground(self, w):
        """The color of that edge as it is on screen, below the pointer's picture."""
        rect = [int(w["x"] + 8), int(w["y"] + w["height"] / 2 + 60), 1, 1]
        return pixel(png_rows(ask(self.ctl, {"cmd": "picture", "rect": rect})["png"]), 0, 0)

    def first_ground(self, w):
        """`ground`, once the window is in the picture: the compositor says `mapped` before it has composed
        the frame that shows the window, and a picture is the last frame composed (T1525)."""
        got = wait_for(lambda: (lambda c: c if near(c, GROUND) else None)(self.ground(w)), 5, 0.02)
        if not got:
            raise RuntimeError(f"the window's ground never showed: {self.ground(w)}")
        return got

    def once(self, before):
        """The ground under the framework's busy layer alone: black at 90 of 255 (busy.rs, `layer`)."""
        return [round(c * (1 - 90 / 255)) for c in before]

    def let_go(self):
        open(self.go, "w").close()

    def held_again(self):
        if os.path.exists(self.go):
            os.remove(self.go)

    def none_left(self):
        wait_for(lambda: self.shown() is None, 5, 0.02)
        self.held_again()

    def said_stuck(self):
        """How many times the compositor found a client not answering."""
        return sum("not answering" in l and "ping" in l for l in open(self.log_path, errors="replace"))

    def end(self):
        shape.stop(self.comp, self.log, self.log_path, "answering.log")


marked = lambda w: ((w or {}).get("shape") or {}).get("marked")


def hold(ours, s):
    line_call(s.sock, {"cmd": "hold", "until": ours.go}, 10)


def with_frames(s):
    """What the window told of itself, each with whether a picture came with the commit after it."""
    asked = shape.requests(s.a.err_path)
    window = next((shape.OBJECT.findall(args)[1][1] for _, _, what, args in asked if what == "get_xdg_surface"), None)
    said, has_picture = [], False
    for kind, id_, what, args in asked:
        if what == "set_own_mark":
            said.append([args, None])
            has_picture = False
        elif (kind, id_, what) == ("wl_surface", window, "attach"):
            has_picture = not args.startswith("nil")
        elif (kind, id_, what) == ("wl_surface", window, "commit") and said and said[-1][1] is None:
            said[-1][1] = has_picture
    return said


def stuck(ours, work, name, kit):
    s = Started(work, name.replace(".", "-"), kit, env={**ours.env, **BUSY, "LIFETIME_CONTROLS": "1", "WAYLAND_DEBUG": "client"}, size=None)
    try:
        w = wait_for(ours.shown, 10, 0.02)
        before = ours.first_ground(w)
        hold(ours, s)
        ours.press_in(w)
        said = wait_for(lambda: (lambda w: w if marked(w) else None)(ours.shown()), 5, 0.02)
        seen = {"framed": w["decorated"] == ("framed" in name), "says_so": bool(said), "first": bool(said) and said["answering"],
                "found": bool(wait_for(lambda: ours.shown()["answering"] is False, 5, 0.02))}
        time.sleep(0.3)
        after = ours.ground(w)
        seen.update(is_once=near(after, ours.once(before)), still_says=marked(ours.shown()) is True)
        ours.let_go()
        seen["back"] = bool(wait_for(lambda: (lambda w: w["answering"] and marked(w) is False)(ours.shown()), 5, 0.02))
        ours.held_again()
        time.sleep(NEXT_PING_S)
        hold(ours, s)
        ours.press_in(w)
        seen["again"] = bool(wait_for(lambda: (lambda w: w["answering"] is False and marked(w))(ours.shown()), 5, 0.02))
        ours.press_close(ours.shown())
        seen["closed"] = bool(wait_for(lambda: ours.shown() is None, 5, 0.02))
        seen["untold"] = count(s, "window-closed") == 0
        ours.let_go()
        seen["told_after"] = bool(wait_for(lambda: count(s, "window-closed") == 1, 5, 0.02))
        seen["alive"] = s.alive()
        check(f"answering.{name}", all(seen.values()), {**seen, "ground": [before, after]})
        told = with_frames(s)
        check(f"answering.{name}.told", told == [["1", True], ["0", True], ["1", True]], {"told": told})
    finally:
        ours.let_go()
        s.stop()
        ours.none_left()


def two(ours, work):
    s = Several(work, ours, "two", ids="a,b", env=BUSY)
    try:
        both = lambda is_stuck: (lambda ws: len(ws) == 2 and all(w["answering"] is not is_stuck and marked(w) in ([True] if is_stuck else [False, None]) for w in ws))(list(s.windows().values()))
        seen = {"opened": bool(s.opened("a", "b"))}
        before = [ours.first_ground(w) for w in s.windows().values()]
        hold(ours, s)
        ours.press_in(s.window("b"))
        seen["found"] = bool(wait_for(lambda: both(True), 5, 0.02))
        time.sleep(0.3)
        after = [ours.ground(w) for w in s.windows().values()]
        seen["are_once"] = len(after) == 2 and all(near(y, ours.once(x)) for x, y in zip(before, after))
        ours.let_go()
        seen["back"] = bool(wait_for(lambda: both(False), 5, 0.02))
        check("answering.two", all(seen.values()), {**seen, "ground": [before, after], "windows": [[w["title"], w["answering"], marked(w)] for w in s.windows().values()]})
    finally:
        ours.let_go()
        s.stop()
        ours.none_left()


def loading(ours, work):
    s = Started(work, "loading", KEPT, env={**ours.env, **BUSY, "LIFETIME_HOLD_LOAD": ours.go}, size=None, wait_ready=False)
    ping = lambda w: ask(ours.ctl, {"cmd": "test_ping", "id": w["id"]}).get("ok")
    try:
        w = wait_for(lambda: next(iter(ours.all()), None), 20, 0.02)
        seen = {"asked": bool(w and ping(w)), "unshown": bool(w) and not w["mapped"]}
        time.sleep(PAST_PING_S)
        now = next(iter(ours.all()), None) or {}
        seen.update(answered=now.get("answering") is True, still_loading=now.get("mapped") is False)
        ours.let_go()
        seen["shown"] = bool(wait_for(ours.shown, 10, 0.02)) and bool(wait_for(lambda: os.path.exists(s.sock), 10, 0.02))
        s.a.wait_first_frame(20)
        ours.held_again()
        hold(ours, s)
        seen["asked_again"] = bool(ping(w))
        seen["found"] = bool(wait_for(lambda: ours.shown()["answering"] is False, 5, 0.02))
        check("answering.loading", all(seen.values()), seen)
    finally:
        ours.let_go()
        s.stop()
        ours.none_left()


def slow(ours, work):
    s = Started(work, "slow", KEPT, env=ours.env, size=None)
    try:
        w = wait_for(ours.shown, 10, 0.02)
        found, wrong, presses = ours.said_stuck(), [], 0
        line_call(s.sock, {"cmd": "pieces", "ms": SLOW_MS}, 10)
        began = time.monotonic()
        is_done = lambda: count(s, "pieces-done") == 1
        while not is_done() and time.monotonic() - began < 4 * SLOW_MS / 1000:
            if time.monotonic() - began > presses * NEXT_PING_S:
                ours.press_in(w)
                presses += 1
            now = ours.shown() or {}
            if now.get("answering") is not True or marked(now):
                wrong.append([round(time.monotonic() - began, 2), now.get("answering"), marked(now)])
            time.sleep(0.05)
        seen = {"done": is_done(), "pressed": presses >= 4, "never": wrong == [] and ours.said_stuck() == found}
        check("answering.slow", all(seen.values()), {**seen, "presses": presses, "wrong": wrong[:4]})
    finally:
        s.stop()
        ours.none_left()


def ended(ours, work):
    s = Started(work, "ended", KEPT, env={**ours.env, **BUSY}, size=None)
    try:
        w = wait_for(ours.shown, 10, 0.02)
        before = ours.first_ground(w)
        s.cmd("throw")
        seen = {"says_so": bool(wait_for(lambda: marked(ours.shown()), 5, 0.02))}
        ours.press_in(w)
        seen["found"] = bool(wait_for(lambda: ours.shown()["answering"] is False, 5, 0.02))
        time.sleep(0.3)
        after = ours.ground(w)
        seen["is_once"] = near(after, ours.once(before))
        ours.press_close(ours.shown())
        code = s.ended(5)
        seen["closed"] = code == 1
        check("answering.ended", all(seen.values()), {**seen, "status": code, "ground": [before, after]})
    finally:
        s.stop()
        ours.none_left()


def interface(ours, work):
    s = Started(work, "interface", PLAIN, env={**ours.env, **BUSY, "KIT_THREAD": "interface"}, size=None)
    try:
        w = wait_for(ours.shown, 10, 0.02)
        before = ours.first_ground(w)
        ours.press_in(w)
        time.sleep(PAST_PING_S)
        seen = {"works": ours.shown()["answering"] is True}
        hold(ours, s)
        ours.press_in(w)
        seen["found"] = bool(wait_for(lambda: ours.shown()["answering"] is False, 5, 0.02))
        seen["darkened"] = bool(wait_for(lambda: not near(ours.ground(w), before, 40), 3, 0.05)) and not marked(ours.shown())
        ours.let_go()
        seen["back"] = bool(wait_for(lambda: ours.shown()["answering"] and near(ours.ground(w), before), 5, 0.05))
        check("answering.interface", all(seen.values()), {**seen, "before": before})
    finally:
        ours.let_go()
        s.stop()
        ours.none_left()


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("answering.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED answering: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)", flush=True)
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-answering-", dir="/tmp")
    ours = Ours(work)
    try:
        for name, run in (("stuck", lambda: stuck(ours, work, "stuck", {**KEPT, **DECLARED})), ("stuck.framed", lambda: stuck(ours, work, "stuck.framed", KEPT)),
                          ("two", lambda: two(ours, work)), ("loading", lambda: loading(ours, work)), ("slow", lambda: slow(ours, work)),
                          ("ended", lambda: ended(ours, work)), ("interface", lambda: interface(ours, work))):
            try:
                run()
            except Exception as e:  # noqa: BLE001
                check(f"answering.{name}", False, repr(e))
    finally:
        ours.end()
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
