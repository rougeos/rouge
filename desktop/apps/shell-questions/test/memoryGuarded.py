#!/usr/bin/env python3
"""The question when memory runs out, with our compositor and a stand-in for the base's guard (T2487, T1485):
the whole way from what the guard says to the order that it gets.

- the program's first frame is told, and the launcher is made with nobody asking, although the compositor
  shows nothing of the question's surface; the launcher also in a program that makes such a surface with its
  first picture (../desktop/apps/shell/test/app/faults.tsx);
- the question is in the middle of the main screen, which is dimmed around it, and no picture of the screen is
  dimmed without the question in it;
- a press in the first half second orders nothing, and one after it does;
- Force Quit ends every unit of the app that it stands beside, and Resume lets all go on;
- one that the guard refuses after a while is said to have failed, and nothing else of it;
- what somebody else who is signed in has open is one line with a size, whatever the guard says of it (T2317);
- it is away behind the lock, and there again after it;
- a program that draws what it is told is not taken for one that hangs, however long the question stands;
- when the desktop's program ends while it stands, the next one shows it and takes the person's order.

What the program alone does is memory.py's; what an app that is paused is sent is the compositor's own check
(test/steps/paused.py), whose guard this is.

    python3 ../desktop/apps/shell-questions/test/memoryGuarded.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, signal, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in ((KIT, "tests", "lib"), (KIT, "packages", "components", "test"), (KIT, "..", "desktop", "apps", "shell-launcher", "test")):
    sys.path.insert(0, os.path.join(*folder))
# (At the end: a step there is named typing.py, which in front would stand for the standard library's.)
sys.path.append(os.path.join(KIT, "..", "desktop", "compositor", "test", "steps"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from pixels import near, pixel, png_rows  # noqa: E402
from paused import Guard  # noqa: E402
from launcher import BUNDLE, FAULTS, HELPER, HELPERS, SCREEN, Desktop, ask_ok  # noqa: E402

SPACE = 57
SIZE = (672, 640)
LEFT, TOP = (SCREEN[0] - SIZE[0]) // 2, (SCREEN[1] - SIZE[1]) // 2
MIB = 1 << 20
# How often the compositor looks at a program that has not drawn: it ends one after four, that has run for
# twelve (paused.rs). As it ships they are 5 s apart.
LOOK = 2
DRAW, MAIL = "org.example.Draw", "org.example.Mail"
THEIRS = "org.example.Diary"
# (id, the unit, its app, its memory.) Two of them are of one app.
UNITS = ((11, "app-org.example.Mail-1.scope", MAIL, 900 * MIB), (12, "app-org.example.Draw-1.scope", DRAW, 700 * MIB), (13, "app-org.example.Draw-2.scope", DRAW, 500 * MIB))
END, GO_ON = "com.rougeos.MemoryGuard.End", "com.rougeos.MemoryGuard.Resume"
# A place on the bare desktop, and one inside the dialog wherever its height ends.
OUTSIDE, INSIDE = (40, 90), (SCREEN[0] // 2, SCREEN[1] // 2 - 24)


class Guarded:
    def __init__(self):
        env = {}

        def prepare(desktop):
            desktop.install(DRAW, "Draw")
            desktop.install(MAIL, "Mail")
            desktop.install(THEIRS, "Diary")
            env.update(ROUGE_COMPOSITOR_TEST_MEMORY=desktop.at("guard"), ROUGE_COMPOSITOR_TEST_MEMORY_LOOK_MS=str(LOOK * 1000))
            self.guard = Guard(desktop.at("guard"))

        self.d = Desktop(BUNDLE, prepare=prepare, compositor_env=env)

    def question(self):
        return self.d.node("memory-question")

    def is_seen(self):
        """The question is drawn, and the screen is dimmed for it."""
        return bool(wait_for(lambda: self.question() and self.dims(), 10, 0.02))

    def outside(self):
        """The bare desktop's color, of a picture read no further than there."""
        return pixel(png_rows(ask(self.d.ctl, {"cmd": "picture"})["png"], OUTSIDE[1] + 1), *OUTSIDE)

    def dims(self):
        return not near(self.outside(), self.plain, 8)

    def first_seen(self, within=2):
        """The pictures of the screen from the guard's word on: how many are dimmed with no question in them,
        and the ms at which the first with it was asked for. All are taken before one is read, since to read
        one takes longer than the question does to come."""
        at, taken, bare = time.monotonic(), [], 0
        self.guard.tell(*UNITS, enough=False)
        while time.monotonic() - at < within:
            taken.append((round((time.monotonic() - at) * 1000), ask(self.d.ctl, {"cmd": "picture"})["png"]))
            time.sleep(0.005)
        for ms, png in taken:
            outside = pixel(png_rows(png, OUTSIDE[1] + 1), *OUTSIDE)
            if near(outside, self.plain, 8):
                continue
            if not near(pixel(png_rows(png, INSIDE[1] + 1), *INSIDE), outside, 8):
                return bare, ms
            bare += 1
        return bare, None

    def press(self, id):
        x, y, w, h = self.d.node(id)["bounds"]
        ask_ok(self.d.ctl, {"cmd": "test_click", "x": round(LEFT + x + w / 2), "y": round(TOP + y + h / 2)})


def said(calls):
    """The method and the id of each call."""
    return [(c["method"], (c.get("parameters") or {}).get("id")) for c in calls if c]


def the_whole_way():
    began, g = time.monotonic(), Guarded()
    d, guard = g.d, g.guard
    try:
        up = {"menu bar": bool(wait_for(lambda: d.node("menu-bar-clock"), 30)), "launcher": bool(d.is_ready()), "guard": bool(guard.watched(10))}
        check("memory-guarded.the-piece-names-its-surface", all(up.values()) and "memory = com.rougeos.Shell.memory" in d.piece, {**up, "piece": d.piece[1:]})
        check("memory-guarded.the-first-frame-is-told", bool(wait_for(lambda: '"event":"first-frame"' in d.text(), 5)), {})
        guard.tell()
        time.sleep(0.5)
        g.plain = g.outside()

        bare, times = 0, []
        for _ in range(5):
            without, ms = g.first_seen()
            bare += without
            times.append(ms)
            guard.tell()
            wait_for(lambda: g.question() is None and not g.dims(), 5, 0.02)
        check("memory-guarded.dimmed-only-with-the-question", None not in times and bare == 0, {"dimmed without it": bare, "ms to the first picture with it": times})

        guard.tell(*UNITS, enough=False)
        # (It has the keyboard from when it is seen, and the check reads that sooner than a picture.)
        seen = bool(wait_for(lambda: "focused" in ((d.node("memory-question-confirm") or {}).get("states") or []), 10, 0.01))
        g.press("memory-question-confirm")
        early = guard.orders(within=1)
        time.sleep(0.6)
        is_quitting = lambda: "disabled" in ((d.node("memory-end-app " + MAIL) or {}).get("states") or [])
        g.press("memory-end-app " + MAIL)
        line = guard.accept()
        call = line and guard.call(line)
        quitting = bool(wait_for(is_quitting, 3, 0.02))
        line and line.sendall(b'{"error":"com.rougeos.MemoryGuard.Failed","parameters":{}}\0')
        told = bool(wait_for(lambda: d.node("memory-failed") and not is_quitting(), 3))
        time.sleep(0.5)
        stands = bool(d.node("memory-failed")) and "Everything is paused" in json.dumps(g.question())
        line and line.close()
        check("memory-guarded.one-refused-late-says-that-alone", said([call]) == [(END, 11)] and quitting and told and stands, {"call": call, "quitting": quitting, "told": told, "stands": stands})
        g.press("memory-end-app " + DRAW)
        ends = said(guard.orders(None, None))
        check("memory-guarded.a-press-at-once-orders-nothing", seen and not early, {"seen": seen, "orders": early})
        # (Pressed where a surface in the middle of the screen has the button.)
        check("memory-guarded.force-quit-ends-every-unit-of-the-app", ends == [(END, 12), (END, 13)], {"calls": ends})
        ending = bool(wait_for(lambda: "disabled" in ((d.node("memory-end-app " + DRAW) or {}).get("states") or []), 3))
        guard.tell(UNITS[0], enough=True, others=3 << 30, named=THEIRS)
        gone = bool(wait_for(lambda: d.node(f"memory-app-app {DRAW}-label") is None, 3))
        check("memory-guarded.it-says-that-the-app-ends", ending and gone and g.question() is not None, {"ending": ending, "gone": gone})

        line = [(d.node(f"memory-others-{part}") or {}).get("label") for part in ("label", "detail", "value")]
        whole = json.dumps(g.question() or {})
        ends = whole.count('"memory-end-')
        check("memory-guarded.somebody-else-s-apps-are-one-line-with-a-size", "3.2" in str(line[2]) and ends == 1 and THEIRS not in whole and "Diary" not in whole, {"line": line, "apps that can be ended": ends})

        ask_ok(d.ctl, {"cmd": "lock"})
        away = bool(wait_for(lambda: g.question() is None, 5, 0.02))
        ask_ok(d.ctl, {"cmd": "unlock"})
        back = g.is_seen()
        check("memory-guarded.away-behind-the-lock", away and back, {"away": away, "back": back})

        first = d.pid()
        time.sleep(max(12 * LOOK - (time.monotonic() - began), 0) + 5 * LOOK)
        check("memory-guarded.one-that-draws-is-not-ended", d.pid() == first and g.question() is not None, {"was": first, "is": d.pid(), "s": round(time.monotonic() - began)})
        os.kill(first, signal.SIGKILL)
        other = bool(wait_for(lambda: d.pid() != first, 20))
        again = other and bool(wait_for(lambda: g.question(), 30)) and g.is_seen()
        time.sleep(0.8)
        d.key(SPACE)
        calls = said(guard.orders(None))
        check("memory-guarded.the-next-program-takes-the-order", again and calls == [(GO_ON, None)], {"another": other, "seen": again, "calls": calls})
        guard.tell()
        check("memory-guarded.goes-when-all-goes-on", bool(wait_for(lambda: g.question() is None and not g.dims(), 5, 0.02)), {"question": g.question() is not None})
    finally:
        d.stop("memory-guarded")


def beside_one_that_is_never_seen():
    def prepare(desktop):
        with open(desktop.at("state.json"), "w") as f:
            json.dump({"unseen": True}, f)
        env["FAULTS_STATE"] = desktop.at("state.json")

    env = {}
    d = Desktop(FAULTS, env, prepare=prepare)
    try:
        up = bool(wait_for(lambda: d.node("menu-bar-clock"), 30))
        time.sleep(1)
        told = '"event":"first-frame"' in d.text()
        # (Not told: so the surface is one that the compositor does not show.)
        check("memory-guarded.the-launcher-waits-for-none-that-is-never-seen", up and not told and bool(d.is_ready()), {"up": up, "first frame told": told, "launcher": d.now()})
    finally:
        d.stop("memory-guarded-unseen")


def main():
    if not os.path.exists(BUNDLE):
        check("memory-guarded.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
    elif not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("memory-guarded.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED memory-guarded: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
    elif HELPER is None:
        check("memory-guarded.system-helper", False, "no system helper, so no app has a name: none at " + ", ".join(HELPERS))
    else:
        the_whole_way()
        beside_one_that_is_never_seen()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
