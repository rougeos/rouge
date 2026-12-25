"""Keys and presses posted through the system (CGEvent, apps/tasks/test/macpointer.swift) to an app's
window on macOS, for the checks that ask what the system gives a window (`control_tab_mac.py`, `edit_menu.py`).

Nothing is posted while another app is in front. What could not be asked is UNJUDGED, with why.
macOS only, with a display and a session that takes posted input (the workflow's macOS runner)."""
import os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures, not_judged, unjudged  # noqa: E402
from kitapp import App, find  # noqa: E402

POINTER_SRC = os.path.join(KIT, "apps", "tasks", "test", "macpointer.swift")
# The keys' codes on every Mac keyboard.
TAB, ESCAPE = 48, 53


class Stopped(RuntimeError):
    """The rest cannot be asked: why, and what was seen."""

    def __init__(self, why, seen):
        super().__init__(why)
        self.seen = seen


class Window:
    """The app and the input posted to it."""

    def __init__(self, app, pointer):
        self.app, self.pointer = app, pointer

    def run(self, *args):
        return subprocess.run([self.pointer, *map(str, args)], capture_output=True, text=True, timeout=30)

    def post(self, *args):
        front = self.run("front").stdout.strip()
        if front != str(self.app.p.pid):
            raise Stopped("another app is in front", {"front": front, "ours": self.app.p.pid, "not posted": args})
        done = self.run(*args)
        if done.stdout.strip():
            self.printed = getattr(self, "printed", []) + [(time.time() * 1000, f"pointer {args[0]}: {done.stdout.strip()}")]
        if done.returncode != 0:
            raise RuntimeError(f"macpointer {args}: {done.stdout.strip()} {done.stderr.strip()[-300:]}")

    def focus(self):
        """The ids of what has the keyboard focus."""
        ids, nodes = [], [self.app.tree()]
        while nodes:
            n = nodes.pop()
            nodes += n.get("children") or []
            if "focused" in (n.get("states") or []):
                ids.append(n.get("id"))
        return ids

    def said(self, id, what="value"):
        return (find(self.app.tree(), id) or {}).get(what)

    def until(self, look, holds, timeout=2.0):
        """What `look()` gives once `holds` of it is true, or after `timeout` seconds."""
        end = time.time() + timeout
        while True:
            seen = look()
            if holds(seen) or time.time() > end:
                return seen
            time.sleep(0.05)

    def on_screen(self, x, y):
        """Where a point of the window's content is on the screen, with the app's window on top there."""
        frame = self.run("win", self.app.p.pid)
        if frame.returncode != 0:
            raise Stopped("the app's window is not on screen", {"windows": self.run("windows", self.app.p.pid).stdout.splitlines()[:16]})
        left, top, _, h = (float(v) for v in frame.stdout.split())
        # The window's frame has its title bar above the content.
        x, y = left + x, top + h - self.app.tree()["bounds"][3] + y
        top = self.run("top", x, y).stdout.strip()
        if top != str(self.app.p.pid):
            raise Stopped("another window is over the app's", {"at": [x, y], "pid there": top, "ours": self.app.p.pid})
        return x, y

    def press(self, id):
        """A press in the middle of the field `id`: the focus."""
        left, top, w, h = find(self.app.tree(), id)["bounds"]
        x, y = self.on_screen(left + w / 2, top + h / 2)
        self.run("click", x, y)
        got = self.until(self.focus, lambda focus: focus == [id])
        if got != [id]:
            raise Stopped(f"no press reached {id}", {"at": [x, y], "focus": got})


def judge(part, names, window, ask):
    """`ask(window, verdict)` gives `verdict(name, ok, seen)` for each of `names`; the ones it could
    not reach are UNJUDGED."""
    left = list(names)

    def verdict(name, ok, seen):
        left.remove(name)
        check(f"{part}.{name}", ok, seen)

    try:
        ask(window, verdict)
    except Stopped as e:
        for name in left:
            not_judged(f"{part}.{name}", str(e), e.seen)


def main(part, names, bundle, size, ask, env=None):
    """Runs a check's app, with `env` added to its environment, and its questions. The exit status: 1 with a failure, 2 when one could
    not be judged, else 0."""
    if sys.platform != "darwin":
        print(f"UNJUDGED {part}: SKIPPED, macOS only", flush=True)
        return 0
    with tempfile.TemporaryDirectory(prefix="mi-") as work:
        pointer = os.path.join(work, "macpointer")
        built = subprocess.run(["swiftc", "-O", "-o", pointer, POINTER_SRC], capture_output=True, text=True)
        if built.returncode != 0:
            check(f"{part}.helper", False, {"swiftc": built.returncode, "error": built.stderr[-1500:]})
            return 1
        app = App(bundle=bundle, size=size, painter="shipped", env=env)
        try:
            app.wait_first_frame(30)
            app.wait_sockets()
            app.inspect.idle(5)
            window = Window(app, pointer)
            window.run("activate", app.p.pid)
            judge(part, names, window, ask)
        finally:
            app.stop()
    return 1 if failures else 2 if unjudged else 0
