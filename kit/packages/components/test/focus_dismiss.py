#!/usr/bin/env python3
"""What closes when the window stops being the focused one (T560), under our compositor, headless
at 1200 by 800 with its test input: the app of test/app/focusDismiss.tsx in a 520 by 320 window.

Each overlay that a press outside closes is opened, then the window loses the focus, and the
overlay must be gone within 3 s with nothing else pressed (the readouts of a pick, a choice, a
count button's presses and the dialog's end unchanged):

- `focus.desktop.<menu|popover|select|context>`: a press on the desktop beside the window; the
  window is shown inactive from that press (`focus.desktop.inactive`: the mark whose width follows
  `inactive:` in the inspect tree);
- `focus.dialog.stays`: a dialog stays open after a press on the desktop (its Cancel and its
  dismissal would both close it); `focus.dialog.select`: a select inside it closes, the dialog
  stays; `focus.dialog.ended-by-escape`: Escape then cancels it, and nothing else changed;
- `focus.window.opens`: a menu open, another window opens and takes the focus;
- `focus.window.press`: a select open, a press on the other window.

Before each opening the window is given the focus back by a press on a bare part of it (the
first click, D213). Our compositor's binary as for the painter's check (painter.py):
KIT_COMPOSITOR, or target/compositor/rouge-compositor; without one the part prints UNJUDGED,
except on arm64 in the workflow, where a missing one is a FAIL.

    python3 packages/components/test/focus_dismiss.py   # after building test/app/focusDismiss.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from waits import at_rest  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "focus_dismiss.mjs")
SCREEN = (1200, 800)
DESK = (SCREEN[0] - 20, SCREEN[1] - 20)
RIGHT = 0x111
ESC, CTRL, LOGO = 1, 29, 125
READOUTS = ("out-picked", "out-size", "out-presses", "out-dialog")


def value(tree, id):
    """A readout's value ("out-x=v" is its label), or None when the tree does not hold it."""
    n = find(tree, id)
    v = n and n.get("label")
    return v.split("=", 1)[1] if isinstance(v, str) and v.startswith(id + "=") else None


def readouts(a):
    """The readouts, from one tree that holds them all: a tree read while the app rebuilds can
    lack nodes for a moment (the state arrives in a later frame than the input that changed it)."""
    seen = {}

    def read():
        t = a.tree()
        seen.update({k: value(t, k) for k in READOUTS})
        return all(v is not None for v in seen.values())
    wait_for(read, 2, 0.05)
    return dict(seen)


def has(a, id):
    return find(a.tree(), id) is not None


def node(a, id):
    """The node once the tree holds it (2 s at most), else None."""
    return wait_for(lambda: find(a.tree(), id), 2, 0.05)


def width(a, id):
    n = node(a, id)
    return n["bounds"][2] if n else None


def settle(a):
    at_rest("focus-dismiss.idle", lambda: a.inspect.idle(3))


class Session:
    """Our compositor, and the app in it."""

    def __init__(self, work):
        name = "focus"
        self.rt = os.path.join(work, name)
        os.mkdir(self.rt, 0o700)
        env = dict(os.environ, XDG_RUNTIME_DIR=self.rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
        env.pop("WAYLAND_DISPLAY", None)
        env.pop("NOTIFY_SOCKET", None)
        self.log_path = os.path.join(self.rt, "compositor.log")
        self.log = open(self.log_path, "w")
        self.comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{SCREEN[0]}x{SCREEN[1]}", "--scale", "1", "--renderer", "pixman",
                                      "--socket", name, "--control", "--no-shell-folders"], cwd=KIT, env=env, stdout=self.log, stderr=subprocess.STDOUT)
        self.ctl = os.path.join(self.rt, name + ".control")
        if not wait_for(lambda: os.path.exists(self.ctl), 15):
            raise RuntimeError("compositor did not start: " + open(self.log_path, errors="replace").read()[-1500:])
        self.app_env = {"XDG_RUNTIME_DIR": self.rt, "WAYLAND_DISPLAY": name}
        self.apps = []

    def app(self, size, n):
        before = {w["id"] for w in self.windows()}
        # Opened as the person opens one: with a token for a press (T511), so it is in front.
        token = ask(self.ctl, {"cmd": "test_token"})["token"]
        a = App(bundle=BUNDLE, size=size, n=n, painter="cpu", cwd=KIT, env={**self.app_env, "XDG_ACTIVATION_TOKEN": token})
        self.apps.append(a)
        a.wait_first_frame(30)
        a.wait_sockets()
        settle(a)
        w = wait_for(lambda: next((w for w in self.windows() if w["id"] not in before and w.get("mapped")), None), 10)
        if not w:
            raise RuntimeError("our compositor shows no window of the app")
        return a, w["id"]

    def windows(self):
        return ask(self.ctl, {"cmd": "windows"}).get("windows", [])

    def window(self, i):
        return next((w for w in self.windows() if w["id"] == i), {})

    def click(self, x, y, button=None):
        # The pointer comes to the point first and rests there a moment, as a person's does: the
        # app then knows where it is before the button goes down.
        ask(self.ctl, {"cmd": "test_motion", "x": x, "y": y + 1})
        ask(self.ctl, {"cmd": "test_motion", "x": x, "y": y})
        time.sleep(0.1)
        # Held as long as a person holds it (T1550).
        for state in ("press", "release"):
            ask(self.ctl, {"cmd": "test_button", "x": x, "y": y, "state": state, **({} if button is None else {"button": button})})
            if state == "press":
                time.sleep(0.1)

    def key(self, code):
        ask(self.ctl, {"cmd": "test_key", "code": code})

    def end(self):
        for a in self.apps:
            try:
                a.stop()
            except Exception:
                pass
        self.comp.send_signal(signal.SIGTERM)
        try:
            self.comp.wait(10)
        except subprocess.TimeoutExpired:
            self.comp.kill()
        self.log.close()
        saved = os.path.join(KIT, "tests", "results", "focus-dismiss")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(self.log_path, os.path.join(saved, "compositor.log"))
        for i, a in enumerate(self.apps):
            shutil.copy(a.err_path, os.path.join(saved, f"app-{i}.err"))


def run(s):
    a, ia = s.app("520x320", 0)

    def at(id):
        """The middle of an element of the app, on the screen."""
        w, n = s.window(ia), node(a, id)
        if not n:
            raise RuntimeError(f"the tree has no {id}")
        b = n["bounds"]
        return w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2

    def bare():
        """A part of the window that is no control, clear of its corner's grip."""
        w = s.window(ia)
        return w["x"] + w["width"] - 40, w["y"] + w["height"] - 40

    def focused():
        return s.window(ia).get("focused")

    def activate():
        if not focused():
            s.click(*bare())
            wait_for(focused, 3)
        settle(a)

    def open_(what):
        activate()
        if what == "menu":
            s.click(*at("menu"))
        elif what == "popover":
            s.click(*at("pop-trigger"))
        elif what == "select":
            s.click(*at("sel"))
        elif what == "context":
            s.click(*at("ctx-target"), button=RIGHT)
        elif what == "inner":
            s.click(*at("inner"))
        return bool(wait_for(lambda: has(a, shown[what]), 3, 0.05))

    shown = {"menu": "menu-menu", "popover": "pop", "select": "sel-list", "context": "ctx-menu", "inner": "inner-list"}
    activate()
    active_w = width(a, "activation")
    before = readouts(a)

    # A press on the desktop.
    for what in ("menu", "popover", "select", "context"):
        opened = open_(what)
        s.click(*DESK)
        gone = wait_for(lambda: not has(a, shown[what]), 3, 0.05)
        settle(a)
        got = readouts(a)
        check(f"focus.desktop.{what}", opened and bool(gone) and got == before and not focused(),
              {"opened": opened, "closed": bool(gone), "readouts": got, "before": before, "focused": focused()})
        if what == "menu":
            inactive_w = width(a, "activation")
            check("focus.desktop.inactive", active_w is not None and inactive_w is not None and inactive_w > active_w, {"active": active_w, "after the press": inactive_w})
        if has(a, shown[what]):
            activate()
            s.key(ESC)
            wait_for(lambda: not has(a, shown[what]), 2, 0.05)

    # A dialog stays; a select inside it closes.
    activate()
    s.click(*at("dialog-open"))
    opened = bool(wait_for(lambda: has(a, "dlg"), 3, 0.05))
    s.click(*DESK)
    time.sleep(1)
    settle(a)
    # A dialog's Cancel and dismissal both close it (the tree, while it is open, holds only the
    # dialog: the readouts are read once it has closed).
    check("focus.dialog.stays", opened and has(a, "dlg"), {"opened": opened, "open after": has(a, "dlg")})
    opened = open_("inner")
    s.click(*DESK)
    gone = wait_for(lambda: not has(a, "inner-list"), 3, 0.05)
    settle(a)
    check("focus.dialog.select", opened and bool(gone) and has(a, "dlg"), {"opened": opened, "closed": bool(gone), "dialog open": has(a, "dlg")})
    activate()
    s.key(ESC)
    wait_for(lambda: not has(a, "dlg"), 3, 0.05)
    before = readouts(a)
    check("focus.dialog.ended-by-escape", before["out-dialog"] == "cancel" and before["out-size"] == "medium", before)

    # Another window opens and takes the focus.
    opened = open_("menu")
    b, ib = s.app("300x200", 1)
    gone = wait_for(lambda: not has(a, "menu-menu"), 3, 0.05)
    settle(a)
    check("focus.window.opens", opened and bool(gone) and s.window(ib).get("focused") and readouts(a) == before,
          {"opened": opened, "closed": bool(gone), "the other focused": s.window(ib).get("focused"), "readouts": readouts(a)})

    # Moved away (the compositor's modifier drag), then a press on it.
    wb = s.window(ib)
    ask(s.ctl, {"cmd": "test_key", "code": CTRL, "state": "press"})
    ask(s.ctl, {"cmd": "test_key", "code": LOGO, "state": "press"})
    ask(s.ctl, {"cmd": "test_drag", "x": wb["x"] + 150, "y": wb["y"] + 100, "to_x": SCREEN[0] - 200, "to_y": SCREEN[1] - 150})
    ask(s.ctl, {"cmd": "test_key", "code": LOGO, "state": "release"})
    ask(s.ctl, {"cmd": "test_key", "code": CTRL, "state": "release"})
    settle(b)
    opened = open_("select")
    wb = s.window(ib)
    s.click(wb["x"] + wb["width"] - 20, wb["y"] + wb["height"] - 20)
    gone = wait_for(lambda: not has(a, "sel-list"), 3, 0.05)
    settle(a)
    check("focus.window.press", opened and bool(gone) and not focused() and readouts(a) == before,
          {"opened": opened, "closed": bool(gone), "focused": focused(), "readouts": readouts(a), "the other": wb})


def main():
    if not os.path.exists(BUNDLE):
        check("focus.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("focus.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED focus: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-focus-", dir="/tmp")
    s = None
    try:
        s = Session(work)
        run(s)
    except Exception as e:
        check("focus.run", False, repr(e))
    finally:
        if s:
            s.end()
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
