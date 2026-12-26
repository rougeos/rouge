#!/usr/bin/env python3
"""TRIAL ONLY (T1584), not a check and not to land: a menu in a surface of its own, opened by a
click and sent a key a set time after its first picture, many times over, and each lost key counted.

    TRIAL_MINUTES=10 TRIAL_NAME=a TRIAL_SCENE=exact|plain python3 trial_lost_key.py

`exact` is the scene that failed (popup_blur.py: scale 1, dark, hidden title bar, the material off
and on again and a menu opened with it off before the judged opening). Gap -1 sends the key right
after the click, before any picture."""
import collections, glob, itertools, os, random, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import popup_blur as blur  # noqa: E402
import kitapp  # noqa: E402
import overlay_surfaces as menus  # noqa: E402
from compositor import ask, wait_for  # noqa: E402

GAPS = [int(g) for g in os.environ.get("TRIAL_GAPS", "-1,0,0,5,10,15,20,30,45,60").split(",")]
# With TRIAL_DEBUG, the app's own wire and hold traces, and what both sides said in the first
# rounds that lost a key, kept as files.
DEBUG = os.environ.get("TRIAL_DEBUG") == "1"
KEPT = collections.Counter()
# The key, and what a menu that got it has picked after Return (None: the key itself closes it).
KEYS = [("escape", menus.ESC, None), ("c", menus.KEY_C, "charlie"), ("down", menus.DOWN, "alpha"), ("return", menus.ENTER, None)]
FORMS = ["tap", "held"]
EXACT = os.environ.get("TRIAL_SCENE", "exact") == "exact"
NAME = os.environ.get("TRIAL_NAME", "t")
MINUTES = float(os.environ.get("TRIAL_MINUTES", "10"))
# The menu in a surface of its own, or (TRIAL_SURFACES=0) drawn in its window: there is no line to
# read then, and a gap is the time since the click (-1 and 0: the key goes with the click).
SURFACES = os.environ.get("TRIAL_SURFACES", "1") == "1"
PER_SCENE = 100


class InWindow:
    """An in-window menu is open while the app's tree holds it."""

    def __init__(self, a):
        self.a, self.tail = a, []

    def is_open(self):
        return menus.is_open(self.a)


class Trace:
    """Which popups the app's trace says are open, read as it grows."""

    def __init__(self, path):
        self.f, self.open, self.tail = open(path, errors="replace"), {}, collections.deque(maxlen=60)

    def is_open(self):
        for l in self.f.read().splitlines():
            self.tail.append(l[:220])
            got = menus.re.search(r"kit: overlay-(step id=(\d+) opened|closed id=(\d+)|dismissed id=(\d+))", l)
            if got:
                self.open[got.group(2) or got.group(3) or got.group(4)] = bool(got.group(2))
        return any(self.open.values())


def send(sc, code, form):
    for state in ([None] if form == "tap" else ["press", "release"]):
        r = ask(sc.ctl, dict({"cmd": "test_key", "code": code}, **({"state": state} if state else {})))
        if not r.get("ok", True):
            raise RuntimeError(f"test_key: {r}")
        if state == "press":
            time.sleep(0.03)


def focus(sc):
    """Whom the compositor has the keyboard on: a grab (the menu's), or a window."""
    grab = ask(sc.ctl, {"cmd": "info"})["grabs"]["keyboard"]
    on = [round(w["width"]) for w in ask(sc.ctl, {"cmd": "windows"})["windows"] if w.get("focused")]
    return f"grab={grab} window={on}"


def shut(sc, trace, seconds=3):
    return bool(wait_for(lambda: not trace.is_open(), seconds, 0.01))


def keep(sc, cell, got, start):
    """What the app and the compositor wrote in a round that lost a key."""
    kind = ("before" if cell[0] < 0 else "after", got.get("focus at send"), got.get("next key"))
    if KEPT[kind] >= 3:
        return
    KEPT[kind] += 1
    with open(os.path.join(os.environ["KIT_JOB_FILES"], f"kept-{NAME}-{sum(KEPT.values())}.txt"), "w") as out:
        out.write(f"{cell} {({k: v for k, v in got.items() if k != 'trace'})}\n")
        for name, path, at in (("APP", sc.a.err_path, start[0]), ("COMPOSITOR", sc.log_path, start[1])):
            with open(path, errors="replace") as f:
                f.seek(at)
                lines = [l for l in f.read().splitlines() if "overlay-window-frame" not in l]
            out.write(f"== {name}\n" + "\n".join(lines[-1500:]) + "\n")


def one(sc, trace, line, gap, key, form):
    """One opening and key: None if the menu got it, else what happened."""
    name, code, expected = key
    wait_for(lambda: not ask(sc.ctl, {"cmd": "leaving"})["leaving"]["leaving"], 3, 0.02)
    if SURFACES and sc.wait_state(line, "bare")[0] != "bare":
        return {"setup": "not bare before", "open": trace.is_open(), "reads": sc.read(line), "leaving": ask(sc.ctl, {"cmd": "leaving"})["leaving"]["leaving"]}
    before = menus.readout(sc.a, "out-picked")
    if EXACT and SURFACES:
        sc.material(False)
        blur.open_menu(sc)
        sc.wait_state(line, "opaque")
        blur.close_all(sc)
        sc.material(True)
        sc.wait_state(line, "bare")
        before = menus.readout(sc.a, "out-picked")
    blur.open_menu(sc)
    if not SURFACES:
        time.sleep(max(gap, 0) / 1000)
    elif gap >= 0:
        if not wait_for(lambda: sc.read(line)[0] != "bare", 3, 0.001):
            return {"setup": "no picture", "open": trace.is_open()}
        time.sleep(gap / 1000)
    if EXACT:
        ask(sc.ctl, {"cmd": "hold_leaving", "ms": 0})
    at = focus(sc)
    send(sc, code, form)
    after = focus(sc)
    try:
        if expected is None:
            if shut(sc, trace):
                return None
        else:
            time.sleep(0.15)
            send(sc, menus.ENTER, "tap")
            if shut(sc, trace):
                menus.settle(sc.a)
                got = menus.readout(sc.a, "out-picked")
                if got == expected or got == before == expected:
                    return None
                return {"lost": "key", "picked": got, "before": before, "focus at send": at, "after": after, "next key": "the menu got Return"}
        # Still open. Does the menu get the next key, or is it deaf?
        seen = list(trace.tail)
        send(sc, menus.ESC, "tap")
        next_key = shut(sc, trace, 2)
        return {"lost": "key", "focus at send": at, "after": after, "focus now": focus(sc), "next key": "closed it" if next_key else "DEAF", "trace": seen}
    finally:
        if EXACT:
            ask(sc.ctl, {"cmd": "hold_leaving", "ms": None})


def main():
    # A folder of its own for the apps' sockets and logs: the processes run side by side.
    own = os.path.join(kitapp.ROOT, "tests", "run", NAME)
    os.makedirs(own, exist_ok=True)
    kitapp.run_folder = lambda: own
    tries, lost, setup = collections.Counter(), collections.Counter(), collections.Counter()
    end, scenes, total = time.time() + MINUTES * 60, 0, 0
    plan = list(itertools.product(GAPS, range(len(KEYS)), FORMS))
    rng = random.Random(NAME)
    with tempfile.TemporaryDirectory(prefix="t1584-") as work:
        while time.time() < end:
            scenes += 1
            try:
                sc = blur.Scene(work, f"{NAME}-{scenes}", 1, True, True, surfaces=SURFACES, menu_env={"WAYLAND_DEBUG": "client", "KIT_HOLD_TRACE": "1"} if DEBUG else None)
            except Exception:
                for f in glob.glob(os.path.join(own, "app-*.err"))[:4]:
                    print("    APP", f, open(f, errors="replace").read()[-1500:], flush=True)
                raise
            try:
                trace = Trace(sc.a.err_path) if SURFACES else InWindow(sc.a)
                line = None
                if SURFACES:
                    rect = blur.learn(sc, lambda: blur.open_menu(sc))
                    line = rect and sc.line_of(rect)
                if SURFACES and not line:
                    setup["no line"] += 1
                    continue
                for _ in range(PER_SCENE):
                    if time.time() >= end:
                        break
                    if not plan:
                        plan = list(itertools.product(GAPS, range(len(KEYS)), FORMS))
                    gap, k, form = plan.pop(rng.randrange(len(plan)))
                    start = (os.path.getsize(sc.a.err_path), os.path.getsize(sc.log_path))
                    got = one(sc, trace, line, gap, KEYS[k], form)
                    total += 1
                    cell = (gap, KEYS[k][0], form)
                    if got and "setup" in got:
                        setup[got["setup"]] += 1
                        print("SETUP", cell, got, flush=True)
                        blur.close_all(sc)
                        continue
                    tries[cell] += 1
                    if got:
                        lost[cell] += 1
                        if DEBUG:
                            keep(sc, cell, got, start)
                        print("LOST", cell, {k: v for k, v in got.items() if k != "trace"}, flush=True)
                        if not DEBUG and sum(lost.values()) <= 4:
                            print("\n".join("    " + l for l in got.get("trace", [])[-30:]), flush=True)
                        blur.close_all(sc)
                    if total % 200 == 0:
                        print(f"... {total} rounds, {sum(lost.values())} lost, {sum(setup.values())} setup", flush=True)
            except Exception as e:  # noqa: BLE001
                setup["exception"] += 1
                print("SETUP exception", repr(e)[:400], flush=True)
            finally:
                sc.end()
    for what, i in (("gap", 0), ("key", 1), ("form", 2)):
        by = {}
        for cell, n in tries.items():
            a = by.setdefault(cell[i], [0, 0])
            a[0] += lost[cell]
            a[1] += n
        print(f"BY {what}: " + ", ".join(f"{k}: {v[0]}/{v[1]}" for k, v in sorted(by.items(), key=str)), flush=True)
    print(f"RESULT {NAME} scene={'exact' if EXACT else 'plain'} surfaces={SURFACES} rounds={sum(tries.values())} lost={sum(lost.values())} setup={dict(setup)}", flush=True)


if __name__ == "__main__":
    main()
