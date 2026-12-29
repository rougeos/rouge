#!/usr/bin/env python3
"""An app of several windows on macOS (T820; the Linux checks are several_windows.py's, with the same
app, test/app/severalWindows.tsx, which here ends with its last window). Each window has its title bar
hidden, so its three buttons lie over its content and the inspect interface says where. Two windows, `a`
the app's first and `b` opened after it; input is posted through the system (CGEvent,
../tools/tasks/test/macpointer.swift):

- `os.mac.several.open`: each is on the screen at its own size, with buttons of its own.
- `os.mac.several.buttons`: `b` that may not be closed has its close button off, and `a` all three on,
  whichever of the two is in front, and after `b` has drawn a change; and once `b` may be closed, both have
  all three.
- `os.mac.several.front`: `bringForward` puts `a` in front of `b`, and `b` in front of `a`.
- `os.mac.several.own-first`: a press on `a`'s close button closes `a` alone, told of `a`. `b` stays, draws
  what changes, and its close button goes off and on as before.
- `os.mac.several.again`: `a` opened again is on the screen at its own size, with its buttons.
- `os.mac.several.early` (T949): a window that asks a question (`d1`) opens over the two and gets the keyboard.
  Return at once confirms nothing, and later it does. `os.mac.several.first-click`: with the keyboard in `a`,
  a click on the question confirms nothing as the pointer has just come to it, and confirms once it has rested there.
- `os.mac.several.last`: a press on the close button of each. `a`'s is told of `a`, and the app ends with the
  last, `b`: with 0 and `closing` `closed`, and no close told of it (docs/app-structure.md).

macOS only, with a display and a session that takes posted input (the workflow's macOS runner).

    KIT_ADDON=… python3 packages/components/test/several_windows_mac.py   # after building the bundle

Exit status: 1 with a failure, 2 when a check could not be judged, else 0."""
import json, os, socket, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures, not_judged, unjudged  # noqa: E402
from kitapp import find, inspect_path, line_call  # noqa: E402

CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
NODE = os.environ.get("KIT_NODE", "node")
BUNDLE = os.path.join(HERE, "app", "dist", "severalWindows.mjs")
POINTER_SRC = os.path.join(KIT, "..", "tools", "tasks", "test", "macpointer.swift")
# As the app has them (severalWindows.tsx).
SIZES = {"a": [420, 300], "b": [520, 360], "d1": [480, 400]}
ALL, NO_CLOSE = [True, True, True], [False, True, True]


def wait_for(f, timeout, step=0.02):
    end = time.time() + timeout
    while time.time() < end:
        v = f()
        if v:
            return v
        time.sleep(step)
    return None


class App:
    def __init__(self, work, pointer):
        # Relative to KIT, the app's folder too: macOS holds a socket's path to 104 bytes.
        self.inspect, self.sock = (inspect_path(os.path.relpath(os.path.join(work, n), KIT)) for n in ("i.sock", "a.sock"))
        self.unread = []
        self.err_path, self.out_path, self.pointer = os.path.join(work, "app.err"), os.path.join(work, "out.jsonl"), pointer
        env = dict(os.environ, KIT_INSPECT=self.inspect, SEVERAL_SOCK=self.sock, SEVERAL_OUT=self.out_path, SEVERAL_IDS="a",
                   KIT_TRACE_WINDOW="1")
        # With no `--size`: it would go over the size that the app gives `a`.
        self.p = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--title-bar", "hidden"],
                                  cwd=KIT, env=env, stdout=subprocess.DEVNULL, stderr=open(self.err_path, "w"))

    def log(self):
        return open(self.err_path, errors="replace").read()

    def is_ready(self):
        there = lambda: '"first-frame"' in self.log() and all(os.path.exists(os.path.join(KIT, s)) for s in (self.inspect, self.sock))
        return wait_for(lambda: there() or self.p.poll() is not None, 30, 0.05) and self.p.poll() is None

    def run(self, *a):
        return subprocess.run([self.pointer, *map(str, a)], capture_output=True, text=True, timeout=30).stdout

    def cmd(self, cmd, **more):
        return line_call(self.sock, {"cmd": cmd, **more}, 10)

    def ask(self, cmd, **more):
        """A command that the app answers once the display has confirmed a frame, which a virtual machine's may
        never do (T843): the answer is not read, and what the command does is looked at instead."""
        s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        s.connect(self.sock)
        s.sendall((json.dumps({"cmd": cmd, **more}) + "\n").encode())
        self.unread.append(s)

    def draws_a_change(self, id):
        """The text of that window changes, and it draws a frame."""
        line = lambda: find(self.asked("tree", id), f"line-{id}") or {}
        text = lambda: line().get("value") or line().get("label")
        was, frames = text(), self.asked("frames", id)
        self.ask("tick", id=id)
        return bool(was and wait_for(lambda: text() != was and self.asked("frames", id) > frames, 5))

    def asked(self, op, id):
        r = line_call(self.inspect, {"op": op, "surface": id}, 30)
        if "error" in r:
            raise RuntimeError(f"{op} of {id}: {r['error']}")
        return r["ok"]

    def on_screen(self):
        """Its windows on the screen, front to back: each by its name, told by its size, and its place."""
        found = []
        for line in self.run("own", self.p.pid).splitlines():
            layer, x, y, w, h = (float(n) for n in line.split())
            name = next((i for i, size in SIZES.items() if size == [w, h]), f"{w:.0f}x{h:.0f}")
            if layer == 0:
                found.append((name, x, y))
        return found

    def names(self):
        return [name for name, _, _ in self.on_screen()]

    def buttons(self, *ids):
        return {id: self.asked("window", id)["buttons"] for id in ids}

    def events(self, kind):
        try:
            return [e for e in map(json.loads, open(self.out_path)) if e["event"] == kind]
        except OSError:
            return []

    def orders(self):
        """What was asked of its windows and which had the keyboard, as its trace told it (KIT_TRACE_WINDOW), in
        order: what tells an order that was not run from one that something came after."""
        told = []
        for line in self.log().splitlines():
            if '"trace-window"' in line:
                t = json.loads(line[line.index("{"):])
                if t["what"] in ("bring", "keyboard", "show-window"):
                    told.append([round(t["at"]), t["what"], *(t[k] for k in ("slot", "focused", "window_in_use") if k in t)])
        return told

    def closed(self):
        return [e["id"] for e in self.events("window-closed")]

    def press_close(self, id):
        """A press on the close button of the window in front, which is `id`; why not, when it can not be made."""
        front = (self.on_screen() or [None])[0]
        lights = sorted(self.asked("window", id)["controls"])
        if not front or front[0] != id or len(lights) != 3:
            return {"in front": front, "wanted": id, "buttons": lights}
        x, y = front[1] + lights[0][0] + lights[0][2] / 2, front[2] + lights[0][1] + lights[0][3] / 2
        top = self.run("top", x, y).strip()
        if top != str(self.p.pid):
            return {"at": [x, y], "pid there": top, "ours": self.p.pid}
        self.run("click", x, y)
        return None

    def end(self):
        self.p.terminate()
        try:
            self.p.wait(5)
        except subprocess.TimeoutExpired:
            self.p.kill()


def confirms(app):
    """The answers of the question, `d1`."""
    return [e for e in app.events("confirm") if e["id"] == "d1"]


def answer(app, *input):
    """What the question answered to an input, with when it was posted and when it `began`: the time that the
    rule counts from, the system's own of the input, however late the app came to it."""
    n, sent = len(confirms(app)), time.time() * 1000
    app.run(*input)
    if not wait_for(lambda: len(confirms(app)) > n, 5):
        return None
    lines = [l for l in app.log().splitlines() if '"what":"input"' in l]
    traced = json.loads(lines[-1][lines[-1].index("{"):]) if lines else {}
    return {"isConfirmed": confirms(app)[n]["isConfirmed"], "sent": round(sent), "began": traced.get("began"), "why": traced.get("early")}


def asks(app):
    """The question open over the two, with the keyboard. When it had both, or None."""
    n = len(app.events("signal"))
    app.ask("set", ids=["a", "b", "d1"])
    told = lambda: {e["kind"]: e["ms"] for e in app.events("signal")[n:] if e["id"] == "d1"}
    has_both = wait_for(lambda: {"shown", "focus"} <= set(told()), 10, 0.005)
    return max(told()["shown"], told()["focus"]) if has_both else None


def asks_no_more(app):
    app.ask("set", ids=["a", "b"])
    return wait_for(lambda: sorted(app.names()) == ["a", "b"], 5)


def early(app):
    name, tries = "os.mac.several.early", []
    # A key that is slow to reach a busy machine's window is not early: the question is asked again.
    for _ in range(3):
        since = asks(app)
        first = since and answer(app, "key", 36)
        after = first and first["began"] and round(first["began"] - since)
        tries.append({"first": first, "ms after": after})
        if after and after < 500:
            break
        asks_no_more(app)
    else:
        not_judged(name, "no key reached the window in its first half second", {"tries": tries, "windows": app.on_screen()})
        return
    time.sleep(0.8)
    then = answer(app, "key", 36)
    check(name, then and [first["isConfirmed"], then["isConfirmed"]] == [False, True], {"tries": tries, "then": then})
    asks_no_more(app)


def first_click(app):
    name = "os.mac.several.first-click"
    asked = asks(app)
    frames = lambda: {name: (x, y) for name, x, y in app.on_screen()}
    if not wait_for(lambda: {"a", "d1"} <= set(frames()), 5):
        check(name, False, {"asked": asked, "windows": app.on_screen(), "wanted": SIZES})
        return
    # Beside `a`, by its title, so that the button is not under it.
    (x, y), (ax, ay) = frames()["d1"], frames()["a"]
    app.run("drag", x + 240, y + 12, ax + SIZES["a"][0] + 260, ay + 12)
    time.sleep(0.5)
    b = (find(app.asked("tree", "d1"), "save-d1") or {}).get("bounds")
    (x, y), (ax, ay) = frames().get("d1", (0, 0)), frames().get("a", (0, 0))
    if not b or x < ax + SIZES["a"][0]:
        not_judged(name, "the question is not beside the other window", {"button": b, "windows": app.on_screen()})
        return
    save = (x + b[0] + b[2] / 2, y + b[1] + b[3] / 2)

    def in_a():
        """The keyboard in `a`, and the pointer over it."""
        app.run("move", ax + 200, ay + 200)
        app.cmd("bring", id="a")
        return bool(wait_for(lambda: app.names()[:1] == ["a"], 5)) and time.sleep(0.6) is None

    ready = [in_a()]
    came = answer(app, "click", *save)
    ready.append(in_a())
    app.run("move", *save)
    time.sleep(0.8)
    rested = answer(app, "click", *save)
    saw = {"a in front": ready, "just came": came, "rested": rested, "windows": app.on_screen(), "at": save}
    if not all(ready) or not came or not rested:
        not_judged(name, "no press reached the window", saw)
    else:
        check(name, [came["isConfirmed"], rested["isConfirmed"]] == [False, True], saw)


def judge(app):
    at = "os.mac.several"
    seen = lambda **more: {**more, "log": app.log()[-1500:]}
    if not app.is_ready():
        check(f"{at}.open", False, seen(status=app.p.poll()))
        return
    app.ask("set", ids=["a", "b"])
    both = wait_for(lambda: sorted(app.names()) == ["a", "b"], 5)
    places = {id: len(app.asked("window", id)["controls"]) for id in "ab"}
    first = app.buttons("a", "b")
    check(f"{at}.open", both and places == {"a": 3, "b": 3} and first == {"a": ALL, "b": ALL},
          {"on_screen": app.on_screen(), "controls": places, "buttons": first})

    fronts, held, drawn, lost = {}, {}, [], []
    app.cmd("fixed", id="b", to=True)
    for id in "aba":
        app.cmd("bring", id=id)
        fronts[f"{len(fronts)} {id}"] = bool(wait_for(lambda: app.names()[:1] == [id], 5))
        if not all(fronts.values()) and not lost:
            lost = app.orders()[-40:]
        drawn.append(app.draws_a_change("b"))
        held[f"{len(held)} {id} in front"] = app.buttons("a", "b")
    app.cmd("fixed", id="b", to=False)
    freed = wait_for(lambda: app.buttons("a", "b") == {"a": ALL, "b": ALL}, 5)
    check(f"{at}.buttons", all(v == {"a": ALL, "b": NO_CLOSE} for v in held.values()) and all(drawn) and freed,
          {"b not closable": held, "b drew": drawn, "freed": app.buttons("a", "b")})
    check(f"{at}.front", all(fronts.values()), {**fronts, "trace": lost} if lost else fronts)

    # `a`, the app's first, is in front.
    stopped = app.press_close("a")
    gone = wait_for(lambda: app.names() == ["b"], 5)
    if stopped or not (gone or app.closed()):
        not_judged(f"{at}.own-first", "no press reached the window", {"stopped": stopped, "on_screen": app.on_screen()})
        return
    goes_on = app.draws_a_change("b")
    app.cmd("fixed", id="b", to=True)
    off = wait_for(lambda: app.buttons("b") == {"b": NO_CLOSE}, 5)
    app.cmd("fixed", id="b", to=False)
    on = wait_for(lambda: app.buttons("b") == {"b": ALL}, 5)
    check(f"{at}.own-first", gone and app.closed() == ["a"] and not app.events("closing") and goes_on and off and on,
          {"on_screen": app.on_screen(), "b drew": goes_on, "closed": app.closed(), "closing": app.events("closing"), "off": bool(off), "on": bool(on)})

    app.ask("set", ids=["a", "b"])
    back = wait_for(lambda: sorted(app.names()) == ["a", "b"], 5)
    check(f"{at}.again", back and app.buttons("a", "b") == {"a": ALL, "b": ALL}, {"on_screen": app.on_screen(), "buttons": app.buttons("a", "b")})

    for name, step in (("early", early), ("first-click", first_click)):
        try:
            step(app)
        except Exception as e:
            check(f"{at}.{name}", False, seen(error=f"{type(e).__name__}: {e}"[:600], windows=app.on_screen()))
    asks_no_more(app)

    for id in "ab":
        app.cmd("bring", id=id)
        wait_for(lambda: app.names()[:1] == [id], 5)
        stopped = stopped or app.press_close(id)
        wait_for(lambda: app.p.poll() is not None or id not in app.names(), 5)
    code = None if stopped else wait_for(lambda: app.p.poll() is not None, 5) and app.p.returncode
    if stopped or (code is None and app.closed() == ["a"]):
        not_judged(f"{at}.last", "no press reached the window", {"stopped": stopped, "closed": app.closed()})
        return
    reasons = [e["reason"] for e in app.events("closing")]
    check(f"{at}.last", code == 0 and app.closed() == ["a", "a"] and reasons == ["closed"], seen(status=code, closed=app.closed(), closing=reasons))


def main():
    if sys.platform != "darwin":
        print("UNJUDGED os.mac.several: SKIPPED, macOS only", flush=True)
        return 0
    os.chdir(KIT)
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="sm-", dir=os.path.join(KIT, "build")) as work:
        pointer = os.path.join(work, "macpointer")
        built = subprocess.run(["swiftc", "-O", "-o", pointer, POINTER_SRC], capture_output=True, text=True)
        if built.returncode != 0:
            check("os.mac.several.helper", False, {"swiftc": built.returncode, "error": built.stderr[-1500:]})
            return 1
        app = App(work, pointer)
        try:
            judge(app)
        except Exception as e:
            check("os.mac.several.ran", False, {"error": f"{type(e).__name__}: {e}"[:600], "log": app.log()[-1500:]})
        finally:
            app.end()
    return 1 if failures else 2 if unjudged else 0


if __name__ == "__main__":
    sys.exit(main())
