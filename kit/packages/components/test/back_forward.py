#!/usr/bin/env python3
"""The mouse's back and forward buttons as the app's Back and Forward (T548), with real button
presses: the app of test/app/backForward.tsx, a window with six places that starts at the third.

- `buttons`: each button goes one place as it goes down, and its release does nothing more;
- `over`: the same with the pointer over a control, and over a field while it has the focus;
- `ends`: at the first place, back does nothing;
- `drag`: neither does anything while the first button holds a drag; after its release they do;
- `keys` (Linux): Alt+Left and Alt+Right do the same with a button focused, and nothing in a field
  that has the focus, empty or with its caret at the start;
- `popover`: with a popover open, back goes nowhere;
- `dialog`: in a dialog with pages and a Back of its own, back turns the page, not the window's
  place.

On Linux under our compositor, headless, with its test input, twice: with popovers drawn in the
window (`back-forward.window.…`) and in surfaces of their own (`back-forward.surface.…`). Its binary
as for the painter's check (painter.py): without one the part prints UNJUDGED, except on arm64 in
the workflow, where a missing one is a FAIL. On macOS (`back-forward.mac.…`) in a real window, with
input posted through the system (../tools/tasks/test/macpointer.swift): UNJUDGED where the session takes
none.

    python3 packages/components/test/back_forward.py   # after building test/app/backForward.tsx

Exit status: the number of failures; on macOS 1 with a failure, 2 when a check could not be judged,
else 0."""
import json, os, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures, not_judged, unjudged  # noqa: E402
from kitapp import Inspect, find, inspect_path  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "backForward.mjs")
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
NODE = os.environ.get("KIT_NODE", "node")
POINTER_SRC = os.path.join(KIT, "..", "tools", "tasks", "test", "macpointer.swift")
IS_MAC = sys.platform == "darwin"
SIZE = "520x320"
# How long the app is watched after a press that must do nothing.
STAYS_S = 0.5


def wait_for(f, timeout, step=0.02):
    end = time.time() + timeout
    while time.time() < end:
        v = f()
        if v:
            return v
        time.sleep(step)
    return None


class Window:
    """The app in its own process, and what its tree says."""

    def __init__(self, work, env):
        # Relative to KIT, the app's folder too: macOS holds a socket's path to 104 bytes.
        self.sock = inspect_path(os.path.relpath(os.path.join(work, "i.sock"), KIT))
        self.err_path = os.path.join(work, "app.err")
        self.p = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--size", SIZE], cwd=KIT,
                                  env=dict(os.environ, KIT_INSPECT=self.sock, **env), stdout=subprocess.DEVNULL, stderr=open(self.err_path, "w"))
        ready = lambda: '"first-frame"' in self.log() and os.path.exists(os.path.join(KIT, self.sock))
        wait_for(lambda: ready() or self.p.poll() is not None, 30, 0.05)
        if self.p.poll() is not None or not ready():
            raise RuntimeError(f"the app did not start ({self.p.poll()}): {self.log()[-1500:]}")
        self.inspect = Inspect(self.sock)
        self.inspect.idle(5)

    def log(self):
        return open(self.err_path, errors="replace").read()

    def node(self, id):
        return find(self.inspect.tree(), id)

    def state(self, name):
        """What the app last said of itself (its log: the tree lacks what is under a popover)."""
        said = [l for l in self.log().split("\n")[:-1] if l.startswith('{"event":"state"')]
        return json.loads(said[-1])[name] if said else None

    def becomes(self, name, want):
        wait_for(lambda: self.state(name) == want, 3)
        return self.state(name)

    def stays(self, name):
        """The state some time after a press that must do nothing."""
        time.sleep(STAYS_S)
        self.inspect.idle(5)
        return self.state(name)

    def middle(self, id):
        x, y, w, h = self.node(id)["bounds"]
        return x + w / 2, y + h / 2

    def stop(self):
        self.p.terminate()
        try:
            self.p.wait(5)
        except subprocess.TimeoutExpired:
            self.p.kill()


class OursPointer:
    """The compositor's test input, at the window's points."""

    CODES = {"left": 0x110, "back": 0x113, "forward": 0x114}
    KEYS = {"Alt": 56, "Left": 105, "Right": 106, "Tab": 15, "a": 30}

    def __init__(self, ask, window):
        self.ask, self.window, self.at = ask, window, (0, 0)

    def move(self, x, y):
        w = self.window()
        self.at = (w["x"] + x, w["y"] + y)
        self.ask({"cmd": "test_motion", "x": self.at[0], "y": self.at[1]})
        time.sleep(0.05)

    def _button(self, name, state):
        self.ask({"cmd": "test_button", "x": self.at[0], "y": self.at[1], "state": state, "button": self.CODES[name]})

    def down(self, name):
        self._button(name, "press")

    def up(self, name):
        self._button(name, "release")

    def key(self, *names):
        """The last key pressed with the others held."""
        for state, held in (("press", names), ("release", names[::-1])):
            for name in held:
                self.ask({"cmd": "test_key", "code": self.KEYS[name], "state": state})


class MacPointer:
    """Input posted through the system, at the window's points. Each button's events come from a
    process of their own: the system keeps what is held."""

    NUMBERS = {"left": 0, "back": 3, "forward": 4}

    def __init__(self, tool, pid):
        self.tool, self.pid, self.at, self.is_dragging = tool, pid, (0, 0), False

    def run(self, *a):
        return subprocess.run([self.tool, *map(str, a)], capture_output=True, text=True, timeout=30).stdout.strip()

    def move(self, x, y):
        frame = [float(v) for v in self.run("win", self.pid).split()]
        # The content is under the title bar, whose height is what the frame has over the size asked for.
        self.at = (frame[0] + x, frame[1] + frame[3] - int(SIZE.split("x")[1]) + y)
        self.run("dragto" if self.is_dragging else "move", *self.at)
        time.sleep(0.1)

    def down(self, name):
        self.is_dragging = self.is_dragging or name == "left"
        self.run("down", self.NUMBERS[name], *self.at)

    def up(self, name):
        self.is_dragging = self.is_dragging and name != "left"
        self.run("up", self.NUMBERS[name], *self.at)


def click(hand, name):
    hand.down(name)
    time.sleep(0.03)
    hand.up(name)


def judge(a, hand, path):
    said = lambda name, ok, seen: check(f"back-forward.{path}.{name}", ok, seen)
    # Read before anything is open over them.
    at = {id: a.middle(id) for id in ("pad", "field", "pop-open", "dialog-open")}
    x, y, _, h = a.node("page")["bounds"]
    bare = (x + 20, y + h - 20)

    hand.move(*bare)
    seen = {}
    for name, want in (("back", 1), ("forward", 2)):
        hand.down(name)
        seen[name] = [a.becomes("place", want)]
        hand.up(name)
        seen[name].append(a.stays("place"))
    if IS_MAC and seen == {"back": [2, 2], "forward": [2, 2]}:
        hand.move(*at["pop-open"])
        click(hand, "left")
        if not a.becomes("popover", True):
            not_judged(f"back-forward.{path}", "no press reached the window", seen)
            return
    said("buttons", seen == {"back": [1, 1], "forward": [2, 2]}, seen)
    if seen["back"][0] != 1:
        return

    hand.move(*at["dialog-open"])
    click(hand, "back")
    seen = {"button": a.becomes("place", 1)}
    hand.move(*at["field"])
    click(hand, "left")
    seen["focused"] = bool(wait_for(lambda: "focused" in a.node("field")["states"], 3))
    click(hand, "back")
    seen["field"] = a.becomes("place", 0)
    said("over", seen == {"button": 1, "focused": True, "field": 0}, seen)

    click(hand, "back")
    seen = {"first": a.stays("place")}
    click(hand, "forward")
    seen["then forward"] = a.becomes("place", 1)
    said("ends", seen == {"first": 0, "then forward": 1}, seen)

    x, y = at["pad"]
    hand.move(x, y)
    hand.down("left")
    for i in range(1, 6):
        hand.move(x + 4 * i, y)
    seen = {"moves": bool(wait_for(lambda: a.state("drags"), 3))}
    click(hand, "back")
    seen["held"] = a.stays("place")
    hand.up("left")
    seen["released"] = a.stays("place")
    click(hand, "forward")
    seen["after"] = a.becomes("place", 2)
    said("drag", seen == {"moves": True, "held": 1, "released": 1, "after": 2}, seen)

    if not IS_MAC:
        hand.move(*at["field"])
        click(hand, "left")
        wait_for(lambda: "focused" in a.node("field")["states"], 3)
        hand.key("Alt", "Left")
        seen = {"empty": a.stays("place")}
        hand.key("a")
        seen["typed"] = wait_for(lambda: a.node("field").get("value"), 3)
        # The first goes to the start of the word, the second has nowhere to go.
        hand.key("Alt", "Left")
        hand.key("Alt", "Left")
        seen["at its start"] = a.stays("place")
        hand.key("Tab")
        seen["button"] = bool(wait_for(lambda: "focused" in a.node("pop-open")["states"], 3))
        hand.key("Alt", "Left")
        seen["back"] = a.becomes("place", 1)
        hand.key("Alt", "Right")
        seen["forward"] = a.becomes("place", 2)
        said("keys", seen == {"empty": 2, "typed": "a", "at its start": 2, "button": True, "back": 1, "forward": 2}, seen)

    hand.move(*at["pop-open"])
    click(hand, "left")
    seen = {"open": a.becomes("popover", True)}
    a.inspect.idle(5)
    time.sleep(0.3)
    hand.move(*bare)
    click(hand, "back")
    seen["place"] = a.stays("place")
    said("popover", seen == {"open": True, "place": 2}, seen)
    if a.state("popover"):
        click(hand, "left")
        a.becomes("popover", False)
        a.inspect.idle(5)

    hand.move(*at["dialog-open"])
    click(hand, "left")
    seen = {"open": a.becomes("dialog", True)}
    a.inspect.idle(5)
    hand.move(*a.middle("dlg"))
    click(hand, "back")
    seen["page"] = a.becomes("page", 1)
    seen["place"] = a.stays("place")
    said("dialog", seen == {"open": True, "page": 1, "place": 2}, seen)


def ours(work, path, surfaces):
    """The app under our compositor."""
    from compositor import COMPOSITOR, ask

    rt = os.path.join(work, path)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", "bf",
                             "--control", "--no-shell-folders"], cwd=KIT, env=env, stdout=open(log_path, "w"), stderr=subprocess.STDOUT)
    ctl, a = os.path.join(rt, "bf.control"), None
    try:
        if not wait_for(lambda: os.path.exists(ctl), 15):
            raise RuntimeError("the compositor did not start: " + open(log_path, errors="replace").read()[-1500:])
        a = Window(rt, {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": "bf", "KIT_OVERLAY_SURFACES": "1" if surfaces else "0", "RUNE_CPU_FIRST": "only"})
        window = lambda: next(w for w in ask(ctl, {"cmd": "windows"})["windows"] if w.get("mapped"))
        judge(a, OursPointer(lambda req: ask(ctl, req), window), path)
    except Exception as e:
        check(f"back-forward.{path}.run", False, {"error": repr(e), "app": a and a.log()[-800:]})
    finally:
        if a:
            a.stop()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()


def on_mac(work):
    tool = os.path.join(work, "macpointer")
    built = subprocess.run(["swiftc", "-O", "-o", tool, POINTER_SRC], capture_output=True, text=True)
    if built.returncode != 0:
        check("back-forward.mac.helper", False, {"swiftc": built.returncode, "error": built.stderr[-1500:]})
        return
    a = None
    try:
        a = Window(work, {})
        hand = MacPointer(tool, a.p.pid)
        hand.run("activate", a.p.pid)
        judge(a, hand, "mac")
    except Exception as e:
        check("back-forward.mac.run", False, {"error": repr(e), "app": a and a.log()[-800:]})
    finally:
        if a:
            a.stop()


def main():
    if not os.path.exists(BUNDLE):
        check("back-forward.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return 1
    os.chdir(KIT)
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    work = tempfile.mkdtemp(prefix="bf-", dir=os.path.join(KIT, "build") if IS_MAC else "/tmp")
    try:
        if IS_MAC:
            on_mac(work)
        else:
            from compositor import COMPOSITOR
            if os.access(COMPOSITOR, os.X_OK):
                ours(work, "window", False)
                ours(work, "surface", True)
            elif os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
                check("back-forward.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
            else:
                print(f"UNJUDGED back-forward: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return (1 if failures else 2 if unjudged else 0) if IS_MAC else len(failures)


if __name__ == "__main__":
    sys.exit(main())
