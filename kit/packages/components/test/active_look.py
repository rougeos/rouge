#!/usr/bin/env python3
"""A window's active look follows the display server's word, not the keyboard (T593), on sway and
on our compositor (docs/backend.md, "The active look"). The app of test/app/overlaySurfaces.tsx,
its menus in a surface of their own (KIT_OVERLAY_SURFACES=1). For each compositor:

- `active.<c>.front`: a window that opens in front is active and was never drawn inactive;
- `active.<c>.behind`: a window that opens behind another, and so never had the keyboard, is
  drawn inactive once it is shown, and the one in front stays active. (On sway a `no_focus` rule
  for its process; on ours a button is held on the front window while the other opens.)
- `active.<c>.behind-comes-forward`: made the active window then, it is drawn active;
- `active.<c>.menu-held`: a menu open in its popup, which holds the keyboard: still active, with
  no change of the look on the way;
- `active.<c>.menu-taken`: another app's window takes the keyboard while that menu is open: the
  menu closes and the window is drawn inactive, with nothing else to wake it. (On sway by the
  `focus` command; on ours by a press on the other window with the window modifiers.) The
  window's own keyboard does not change then: without the display server's word it stayed active.

The look is read from the window's last drawn view (the inspect request `window`, `inactive`),
and each change of it from the app's log (KIT_TRACE_WINDOW). Our compositor's binary as for the
painter's check (painter.py); without one its half prints UNJUDGED, except on arm64 in the
workflow, where a missing one is a FAIL. Linux, in the shard's sway session:

    python3 packages/components/test/active_look.py   # after building test/app/overlaySurfaces.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import App, find, pointer, window_rect  # noqa: E402
from overlay_surfaces import is_open, settle  # noqa: E402
from painter import COMPOSITOR, ask, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "active_look.mjs")
SCREEN = (1200, 800)
CTRL, LOGO = 29, 125
# The front window, and a wide low one, which shows past it on both sides.
FRONT, OTHER = "360x240", "900x100"


def inactive(a):
    """The look the window was last drawn with."""
    return a.inspect.call("window").get("inactive")


def told(a, what):
    """The app's log lines of one kind: `look` (each change of it), `activated` (each word of the
    display server's)."""
    out = []
    for line in open(a.err_path, errors="replace"):
        m = re.search(r'\{"event":"trace-window"[^{}]*\}', line)
        if m and (e := json.loads(m.group(0))).get("what") == what:
            out.append(e.get("inactive" if what == "look" else "active"))
    return out


class Sway:
    """The shard's session."""
    name = "sway"

    def app(self, size, n, behind=False):
        a = start(size, n, {})
        if behind:
            # Of this process alone: a rule cannot be taken back, and the session goes on.
            self.say(f"no_focus [pid={a.p.pid}]")
        ready(a)
        return a

    def say(self, command):
        r = subprocess.run(["swaymsg", command], capture_output=True, text=True, timeout=5)
        if r.returncode:
            raise RuntimeError(f"swaymsg {command}: {r.stdout}{r.stderr}")

    def bring(self, a, others=()):
        self.say(f"[pid={a.p.pid}] focus")

    take = bring

    def click(self, a, x, y):
        r = window_rect(a.p.pid)
        pointer("move", int(r["x"] + x), int(r["y"] + y) + 1)
        pointer("move", int(r["x"] + x), int(r["y"] + y))
        time.sleep(0.1)
        pointer("click")

    def end(self):
        pass


class Ours:
    """Our compositor, headless, with its test input."""
    name = "ours"

    def __init__(self, work):
        self.rt = os.path.join(work, "active")
        os.mkdir(self.rt, 0o700)
        env = dict(os.environ, XDG_RUNTIME_DIR=self.rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
        env.pop("WAYLAND_DISPLAY", None)
        env.pop("NOTIFY_SOCKET", None)
        self.log_path = os.path.join(self.rt, "compositor.log")
        self.log = open(self.log_path, "w")
        self.comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{SCREEN[0]}x{SCREEN[1]}", "--scale", "1", "--renderer", "pixman",
                                      "--socket", "active", "--control", "--no-shell-folders"], cwd=KIT, env=env, stdout=self.log, stderr=subprocess.STDOUT)
        self.ctl = os.path.join(self.rt, "active.control")
        self.ids = {}
        if not wait_for(lambda: os.path.exists(self.ctl), 15):
            raise RuntimeError("compositor did not start: " + open(self.log_path, errors="replace").read()[-1500:])

    def ask(self, **request):
        r = ask(self.ctl, request)
        if not r.get("ok", True):
            raise RuntimeError(f"{request}: {r}")
        return r

    def windows(self):
        return [w for w in self.ask(cmd="windows").get("windows", []) if w.get("mapped")]

    def window(self, a):
        return next(w for w in self.windows() if w["id"] == self.ids[a])

    def bare(self, a):
        """The middle of a window's lower edge, where the app has no control."""
        w = self.window(a)
        return w["x"] + w["width"] / 2, w["y"] + w["height"] - 12

    def app(self, size, n, behind=False):
        before = {w["id"] for w in self.windows()}
        if behind:
            # A press held on the front window: a window that opens meanwhile is not brought forward.
            held = self.bare(next(iter(self.ids)))
            self.ask(cmd="test_button", x=held[0], y=held[1], state="press")
        try:
            a = start(size, n, {"XDG_RUNTIME_DIR": self.rt, "WAYLAND_DISPLAY": "active"})
            ready(a)
            w = wait_for(lambda: next((w for w in self.windows() if w["id"] not in before), None), 10)
        finally:
            if behind:
                self.ask(cmd="test_button", x=held[0], y=held[1], state="release")
        if not w:
            raise RuntimeError("our compositor shows no window of the app")
        self.ids[a] = w["id"]
        return a

    def bring(self, a, others=()):
        """A press on a bare part of it that no other window covers (the first click, D213)."""
        x, y = self.bare(a)
        over = [w for w in map(self.window, others) if w["x"] <= x <= w["x"] + w["width"] and w["y"] <= y <= w["y"] + w["height"]]
        if over:
            raise RuntimeError(f"({x}, {y}) is under another window: {over}")
        self.ask(cmd="test_click", x=x, y=y)

    def take(self, a):
        """A press with the window modifiers: it brings its window forward, a menu open or not."""
        w = self.window(a)
        for code in (CTRL, LOGO):
            self.ask(cmd="test_key", code=code, state="press")
        for state in ("press", "release"):
            self.ask(cmd="test_button", x=w["x"] + 20, y=w["y"] + w["height"] / 2, state=state)
        for code in (LOGO, CTRL):
            self.ask(cmd="test_key", code=code, state="release")

    def click(self, a, x, y):
        w = self.window(a)
        self.ask(cmd="test_click", x=w["x"] + x, y=w["y"] + y)

    def end(self):
        self.comp.send_signal(signal.SIGTERM)
        try:
            self.comp.wait(10)
        except subprocess.TimeoutExpired:
            self.comp.kill()
        self.log.close()
        keep(self.log_path, "compositor.log")


def start(size, n, env):
    a = App(bundle=BUNDLE, size=size, n=n, painter="cpu", cwd=KIT,
            env={"KIT_OVERLAY_SURFACES": "1", "KIT_OVERLAY_TRACE": "1", "KIT_TRACE_WINDOW": "1", **env})
    # For `is_open`: a popup's menu is read from the trace.
    a.surfaces = True
    return a


def ready(a):
    a.wait_first_frame(30)
    a.wait_sockets()
    settle(a)


def keep(path, name):
    saved = os.path.join(KIT, "tests", "results", "active-look")
    os.makedirs(saved, exist_ok=True)
    shutil.copy(path, os.path.join(saved, name))


def run(c):
    apps = []
    try:
        a = c.app(FRONT, 0)
        apps.append(a)
        # Long enough for the display server's word on a window that stays behind (its first
        # frame's callback) to have come, were it to.
        time.sleep(0.5)
        settle(a)
        check(f"active.{c.name}.front", inactive(a) is False and True not in told(a, "look"),
              {"inactive": inactive(a), "looks": told(a, "look"), "told": told(a, "activated")})

        b = c.app(OTHER, 1, behind=True)
        apps.append(b)
        drawn = wait_for(lambda: inactive(b) is True, 3)
        check(f"active.{c.name}.behind", bool(drawn) and inactive(a) is False,
              {"inactive": inactive(b), "looks": told(b, "look"), "told": told(b, "activated"), "the front one's": inactive(a)})
        c.bring(b)
        now = wait_for(lambda: inactive(b) is False and inactive(a) is True, 3)
        check(f"active.{c.name}.behind-comes-forward", bool(drawn) and bool(now),
              {"was inactive": bool(drawn), "inactive": inactive(b), "the other's": inactive(a)})

        c.bring(a, [b])
        front = wait_for(lambda: inactive(a) is False and inactive(b) is True, 3)
        settle(a)
        before = len(told(a, "look"))
        x, y, w, h = find(a.tree(), "edge")["bounds"]
        c.click(a, x + w / 2, y + h / 2)
        opened = wait_for(lambda: is_open(a), 5)
        time.sleep(0.3)
        settle(a)
        held = {"in front before": bool(front), "opened": bool(opened), "open": is_open(a), "inactive": inactive(a), "looks": told(a, "look")[before:]}
        check(f"active.{c.name}.menu-held", bool(front and opened) and is_open(a) and inactive(a) is False and not held["looks"], held)

        words = len(told(a, "activated"))
        c.take(b)
        left = wait_for(lambda: not is_open(a) and inactive(a) is True and inactive(b) is False, 3)
        check(f"active.{c.name}.menu-taken", bool(opened) and bool(left),
              {"opened": bool(opened), "open": is_open(a), "inactive": inactive(a), "the other's": inactive(b), "told": told(a, "activated")[words:]})
    finally:
        for i, a in enumerate(apps):
            try:
                a.stop()
            except Exception:
                pass
            keep(a.err_path, f"{c.name}-{i}.err")


def main():
    if not os.path.exists(BUNDLE):
        check("active.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    try:
        run(Sway())
    except Exception as e:
        check("active.sway.run", False, repr(e)[:600])
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("active.ours.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED active.ours: SKIPPED, no compositor at {where} (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-active-", dir="/tmp")
    c = None
    try:
        c = Ours(work)
        run(c)
    except Exception as e:
        check("active.ours.run", False, repr(e)[:600])
    finally:
        if c:
            c.end()
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
