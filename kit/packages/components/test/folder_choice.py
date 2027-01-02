"""`chooseFolder`'s window (T2943): which window the dialog belongs to, and what becomes of the request
as windows go. Under our compositor, headless, which says of each window what it is a dialog of; on a
bus of the check's own, with a pretend portal (packages/system/test/portalStandIn.py). The app is
app/folderChoice.tsx. The handle that the portal is sent is given back to the app, which opens a window
with it as its parent: the compositor then says which window the handle names.

- `choice.keyboard`: the dialog is asked over the window that has the keyboard, whichever that is.
- `choice.app-id`: the app's id is registered with the portal, for the dialog to name it.
- `.other-app`: with the keyboard in another app's window (`.other-app.keyboard` says it is there), over
  the window used last.
- `.closed`: the window it was asked over closes: `canceled`, and the portal is told. Another window of
  the app closing changes nothing.
- `.same-tick`: the app takes the window away in the tick in which it asks: it is answered, or asked
  over a window that stays; nothing is left open.
- `.no-window`: with no window at all, no parent is named, and the request works.

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow,
where a missing one is a FAIL. Linux:

    python3 packages/components/test/folder_choice.py     # after building test/app/folderChoice.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, queue, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import shape  # noqa: E402
from checks import check, failures  # noqa: E402
from kitapp import App, line_call  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from window_parent import Asker  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "folderChoice.mjs")
PORTAL = os.path.join(KIT, "packages", "system", "test", "portalStandIn.py")
SECTION = {"id": "com.rougeos.test.FolderChoice", "runsWithoutWindow": True, "titleBar": "hidden", "size": [300, 220]}


class Portal:
    def __init__(self, env):
        self.p = subprocess.Popen([sys.executable, "-I", PORTAL], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.lines, self.events = queue.Queue(), []
        threading.Thread(target=lambda: [self.lines.put(json.loads(line)) for line in self.p.stdout], daemon=True).start()
        self.next("ready")

    def next(self, key, within=10):
        end = time.time() + within
        while True:
            for i, event in enumerate(self.events):
                if key in event:
                    return self.events.pop(i)[key]
            try:
                self.events.append(self.lines.get(timeout=max(0, end - time.time())))
            except queue.Empty:
                return None

    def say(self, **command):
        self.p.stdin.write(json.dumps(command) + "\n")
        self.p.stdin.flush()
        self.next("done")


class World:
    def __init__(self, work):
        self.bus = subprocess.Popen(["dbus-daemon", "--session", "--nofork", "--print-address"], stdout=subprocess.PIPE, text=True)
        address = self.bus.stdout.readline().strip()
        os.environ["STATE_DIRECTORY"] = os.path.join(work, "state")
        self.comp, self.log, self.log_path, self.rt, self.ctl = shape.start(1, work, "choice")
        self.name = "choice"
        env = {"DBUS_SESSION_BUS_ADDRESS": address, "XDG_RUNTIME_DIR": self.rt, "WAYLAND_DISPLAY": self.name}
        self.portal = Portal({**os.environ, **env})
        with open(os.path.join(work, "package.json"), "w") as f:
            json.dump({"name": "folder-choice", "private": True, "kit": SECTION}, f)
        self.sock, self.out, self.read = os.path.join(work, "app.sock"), os.path.join(work, "out"), 0
        self.app = App(bundle=BUNDLE, size=None, painter="cpu", cwd=work, env={**env, "CHOICE_SOCK": self.sock, "CHOICE_OUT": self.out})
        self.app.wait_first_frame(30)
        self.app.wait_sockets()

    def say(self, **said):
        line_call(self.sock, said, 10)

    def windows(self):
        return [w for w in ask(self.ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]

    def titled(self, title):
        return next((w for w in self.windows() if w["title"] == title), None)

    def has(self, *keys):
        """The app has these windows and no others, each where it is."""
        want = {f"Window {key}" for key in keys}
        wait_for(lambda: {w["title"] for w in self.windows() if w["title"].startswith("Window ")} == want, 5, 0.02)
        time.sleep(0.3)

    def click(self, title):
        """A press on a part of the window that no other covers, which gives it the keyboard."""
        w = self.titled(title)
        others = [o for o in self.windows() if o["id"] != w["id"]]

        def is_covered(x, y):
            return any(o["x"] - 4 <= x < o["x"] + o["width"] + 4 and o["y"] - 4 <= y < o["y"] + o["height"] + 4 for o in others)

        # Below the title bar and in from the corners and edges; first what another window covers least.
        points = [(w["x"] + dx, w["y"] + dy) for dy in range(60, int(w["height"]) - 12, 20) for dx in range(10, int(w["width"]) - 8, 10)]
        x, y = next((point for point in points if not is_covered(*point)), points[-1])
        ask(self.ctl, {"cmd": "test_button", "state": "press", "x": x, "y": y})
        ask(self.ctl, {"cmd": "test_button", "state": "release", "x": x, "y": y})
        wait_for(lambda: self.titled(title)["focused"], 3, 0.02)
        time.sleep(0.3)

    def over(self, handle):
        """The title of the window that `handle` names."""
        self.say(probe=handle)

        def parent():
            seen = {w["id"]: w for w in self.windows()}
            probe = next((w for w in seen.values() if w["title"] == "probe"), None)
            return probe and seen.get(probe["dialog"]["parent"], {}).get("title")

        title = wait_for(parent, 5, 0.02)
        self.say(probe=None)
        wait_for(lambda: not self.titled("probe"), 5, 0.02)
        return title

    def answer(self, within=8):
        def line():
            try:
                lines = open(self.out).read().splitlines()
            except OSError:
                return None
            return json.loads(lines[self.read]) if len(lines) > self.read else None

        answer = wait_for(line, within, 0.02)
        self.read += bool(answer)
        return answer

    def asked(self):
        self.say(ask=True)
        return self.portal.next("call")

    def finish(self):
        self.portal.say(do="respond", code=1)
        return self.answer()

    def end(self):
        self.app.stop()
        self.portal.p.kill()
        shape.stop(self.comp, self.log, self.log_path, "choice.log")
        self.bus.kill()


def checks(world):
    world.say(windows=["a", "b"])
    world.has("a", "b")
    seen = []
    for key in ("a", "b", "a"):
        world.click(f"Window {key}")
        focused = [w["title"] for w in world.windows() if w["focused"]]
        check(f"choice.keyboard.press-{key}", focused == [f"Window {key}"], (focused, [(w["title"], w["x"], w["y"]) for w in world.windows()]))
        call = world.asked()
        named = call and call["parent"].startswith("wayland:")
        seen.append((key, named and world.over(call["parent"]), world.finish()))
    check("choice.keyboard", seen == [(key, f"Window {key}", {"kind": "canceled"}) for key in ("a", "b", "a")], seen)
    registered = world.portal.next("registered", 2)
    check("choice.app-id", registered == SECTION["id"], registered)

    other = Asker(world)
    try:
        other.window("another app's", (200, 150))
        world.click("another app's")
        focused = [w["title"] for w in world.windows() if w["focused"]]
        check("choice.other-app.keyboard", focused == ["another app's"], focused)
        call = world.asked()
        over = call and world.over(call["parent"])
        check("choice.other-app", over == "Window a", (over, world.finish()))
    finally:
        other.close()
    time.sleep(0.3)

    world.click("Window b")
    call = world.asked()
    world.say(windows=["b"])
    world.has("b")
    early = world.answer(1)
    check("choice.closed.another", call and early is None, early)
    world.say(windows=[])
    world.has()
    answer, closed = world.answer(), world.portal.next("closed")
    check("choice.closed", answer == {"kind": "canceled"} and closed == call["path"], (answer, closed))

    world.say(windows=["a", "b"])
    world.has("a", "b")
    world.click("Window b")
    world.say(ask=True, windows=["a"])
    world.has("a")
    call = world.portal.next("call", 3)
    answer = world.answer(2)
    if answer:
        seen = ("answered", answer)
        is_right = answer == {"kind": "canceled"}
    else:
        over = world.over(call["parent"])
        seen = ("asked over", over, world.finish())
        is_right = over == "Window a" and seen[2] == {"kind": "canceled"}
    check("choice.same-tick", is_right, seen)
    print(f"  choice.same-tick: {seen}", flush=True)
    world.portal.events.clear()

    world.say(windows=[])
    world.has()
    call = world.asked()
    check("choice.no-window", bool(call) and call["parent"] == "", call and call["parent"])
    world.portal.say(do="respond", code=0, uris=["file:///home/ada/files/Projects"])
    answer = world.answer()
    check("choice.no-window.answer", answer == {"kind": "chosen", "folder": "/home/ada/files/Projects"}, answer)


def main():
    if not os.path.isfile(COMPOSITOR):
        required = os.path.exists(os.path.join(KIT, "target", "compositor", "required"))
        print(f"{'FAIL' if required else 'UNJUDGED'} choice: no compositor at {COMPOSITOR}", flush=True)
        return 1 if required else 0
    with tempfile.TemporaryDirectory(prefix="kit-choice-") as work:
        world = World(work)
        try:
            checks(world)
        finally:
            world.end()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
