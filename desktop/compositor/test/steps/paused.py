"""Apps that are paused when memory runs out (T1485, paused.rs): what they are sent meanwhile and as they go on, and
what the desktop's question is told and may order (docs/memory-line.md). The guard here is this file's own; an app
is really stopped (SIGSTOP), as the base's guard stops it."""
import collections
import json
import os
import re
import select
import signal
import socket
import subprocess
import time

SECONDS = (42, 34)  # pixman and gles on a hosted runner, as the check prints them

RED, GREEN, PLAIN = (0xCC, 0x22, 0x22), (0x22, 0xAA, 0x44), (0x99, 0x33, 0x66)
QUESTION, SIZE = "question", (300, 200)
MIB = 1 << 20
KEY_A, KEY_LAUNCH = 30, 125


class Guard:
    """The base's memory guard, as far as the compositor has to do with it."""

    def __init__(self, path):
        self.path = path
        self.listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        # (Named once it listens, as the service manager's is there for whoever finds it.)
        self.listener.bind(path + ".new")
        self.listener.listen(8)
        os.rename(path + ".new", path)
        self.watch, self.said = None, None

    def accept(self, within=5):
        if not select.select([self.listener], [], [], within)[0]:
            return None
        s, _ = self.listener.accept()
        s.settimeout(5)
        return s

    @staticmethod
    def call(s):
        """One call of the compositor's; None if it says nothing more."""
        got = b""
        while not got.endswith(b"\0"):
            try:
                more = s.recv(1)
            except OSError:
                return None
            if not more:
                return None
            got += more
        return json.loads(got[:-1])

    def watched(self, within=5):
        """It is asked what is paused: the call."""
        self.watch = self.accept(within)
        self.said = self.watch and self.call(self.watch)
        return self.said

    def tell(self, *units, enough=True, others=None, named=None):
        """`units`: (id, name, app, bytes). `others`: what other people's take. `named`: with the name of an app of
        theirs, which the base's guard never says."""
        told = [{"id": i, "app": app, "name": name, "kind": "app" if app else "scope", "bytes": n, "yours": True} for i, name, app, n in units]
        if others:
            told.append({"id": 0, "app": named, "name": named and f"app-{named}-1.scope", "kind": "others", "bytes": others, "yours": False})
        state = {"paused": bool(told), "units": told, "enough": enough}
        self.watch.sendall(json.dumps({"parameters": state, "continues": True}).encode() + b"\0")

    def orders(self, *answers, within=3):
        """The calls of one press, each answered in turn: with an error's name, or None for done."""
        s = self.accept(within)
        if s is None:
            return []
        calls = []
        for name in answers:
            calls.append(self.call(s))
            if calls[-1] is None:
                break
            says = {"error": f"com.rougeos.MemoryGuard.{name}", "parameters": {}} if name else {"parameters": {}}
            s.sendall(json.dumps(says).encode() + b"\0")
        calls.append(self.call(s))
        s.close()
        return calls


def pieces(rt, probe):
    """The two pieces of the shell here, the bar's and the question's: their folder, and where each comes."""
    folder, listeners = os.path.join(rt, "shell.d"), {}
    os.makedirs(folder, 0o700)
    for name, has in (("bar", "awake = yes\nends = yes"), ("desk", f"memory = {QUESTION}")):
        path = os.path.join(rt, name + ".sock")
        listeners[name] = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listeners[name].bind(path)
        listeners[name].listen(4)
        with open(os.path.join(folder, name + ".shell"), "w") as f:
            f.write(f"command = {probe} --connect {path}\nfeed = yes\n{has}\n")
    return folder, listeners


def last_told(piece, key="memory"):
    """That key of the piece's last state line."""
    got = piece("feed")
    states = [v for v in map(json.loads, json.loads(got)["lines"]) if "focus" in v] if got.startswith("{") else []
    return states[-1].get(key) if states else None


def says(piece, **said):
    piece("feed-write " + (json.dumps(said) + "\n").encode().hex())


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: paused: {what} (T1485)")
    apps_are_paused(hc, say, renderer, target, os.path.join(work, f"{renderer}-paused"))
    its_program_hangs(hc, say, renderer, target, os.path.join(work, f"{renderer}-paused-hangs"))
    # (It is about what is said and taken: each renderer has drawn the question above.)
    if renderer != "gles":
        somebody_behind(hc, renderer, target, os.path.join(work, f"{renderer}-paused-behind"))


def its_program_hangs(hc, say, renderer, target, rt):
    """The program that asks the question does not draw it: it is ended after four looks at it, here 0.15 s apart, and
    not before it has run for twelve."""
    folder, listeners = pieces(rt, os.path.abspath(os.path.join(target, "examples", "probe-client")))
    guard = Guard(os.path.join(rt, "memory"))
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-hangs-{renderer}", {
        "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_MEMORY_LOOK_MS": "150",
        "ROUGE_COMPOSITOR_TEST_MEMORY": guard.path}, ("--shell-folders", folder))
    mid, side = (hc.SIZE[0] // 2, hc.SIZE[1] // 2), (hc.SIZE[0] - 5, 15)
    running = []

    def ask(**req):
        return hc.told_to(ctl, req)

    def click(x, y):
        ask(cmd="test_motion", x=x, y=y)
        ask(cmd="test_click", x=x, y=y)

    def program(name):
        p = hc.ShellProbe(listeners[name])
        running.append(p)
        return p, int(p("pid").split()[1])

    def runs(pid):
        return os.path.exists(f"/proc/{pid}")

    def asks(piece, after=0):
        """The number of the state that it is to draw, once that is a later one."""
        n = lambda: (last_told(piece) or {}).get("n", 0)
        hc.wait_for(lambda: n() > after, 4)
        return n()

    def ends(pid, within=8):
        """How long until it has ended."""
        at = time.monotonic()
        hc.wait_for(lambda: not runs(pid), within, 0.02)
        return time.monotonic() - at

    try:
        bar, _ = program("bar")
        bar("layer bar top 800 28 336699 anchor=tlr exclusive=28 keyboard=none")
        desk, pid = program("desk")
        desk(f"layer {QUESTION} overlay {SIZE[0]} {SIZE[1]} 993366 anchor=t keyboard=none")
        guard.watched()
        guard.tell((1, "app-x-1.scope", "org.example.X", MIB))
        first = asks(desk)
        says(desk, memory="drawn", n=first)
        desk(f"layer-keyboard {QUESTION} exclusive")
        had = bar("pointer")
        time.sleep(12 * 0.15 + 0.4)
        click(*mid)
        pressed = asks(desk, first)
        says(desk, memory="drawn", n=pressed)
        time.sleep(6 * 0.15)
        say(0 < first < pressed and runs(pid), f"a program that draws the question is left alone, and is asked anew by a press: {first}, {pressed}, {runs(pid)}")

        os.kill(pid, signal.SIGSTOP)
        time.sleep(6 * 0.15)
        stands = runs(pid)
        click(*side)
        kept = bar("pointer") == had
        click(*mid)
        took = ends(pid)
        click(*side)
        free = hc.wait_for(lambda: bar("pointer") != had, 2)
        say(stands and kept and 0.4 < took < 4 and free, f"one that hangs is ended after a press, and the rest of the screen takes one again: {stands}, {kept}, after {took:.1f} s, {had}, {bar('pointer')}")

        desk, pid = program("desk")
        again = asks(desk, pressed)
        units = [u["app"] for u in last_told(desk)["units"]]
        took = ends(pid)
        # (The press that the last one did not hear had a number of its own.)
        say(again > pressed + 1 and units == ["org.example.X"] and 1.2 < took < 6, f"the next one has the question, and longer to draw it as it starts: {again}, {units}, {took:.1f} s")

        desk, pid = program("desk")
        ask(cmd="lock")
        hc.stage_is(ctl, "locked")
        time.sleep(16 * 0.15)
        locked = runs(pid)
        ask(cmd="unlock")
        took = ends(pid)
        say(locked and 0.4 < took < 5, f"nobody waits for it behind the lock, and from then on it has its time anew: {locked}, {took:.1f} s")
        say(comp.poll() is None, "the compositor runs on, with a program that hangs")
    finally:
        for p in running:
            p.close()
        hc.stop(comp, log)
        guard.listener.close()
        for listener in listeners.values():
            listener.close()


def somebody_behind(hc, renderer, target, rt):
    """Two people are signed in as memory runs out (T2317; docs/proposals/several-people.md, section 7). This is the
    desktop of one of them: in front, then behind the other's, and in front again. A program that does not draw the
    question is ended after four looks at it, 0.3 s apart here, once it has run for twelve."""
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: paused, with two people signed in: {what} (T2317)")
    folder, listeners = pieces(rt, os.path.abspath(os.path.join(target, "examples", "probe-client")))
    guard = Guard(os.path.join(rt, "memory"))
    comp, ctl, _, log = hc.lock_start(renderer, target, rt, "wayland-paused-behind", extra_env={
        "ROUGE_COMPOSITOR_TEST_MEMORY_LOOK_MS": "300", "ROUGE_COMPOSITOR_TEST_MEMORY": guard.path}, extra_args=("--shell-folders", folder))
    mid, theirs, shut, looks = (hc.SIZE[0] // 2, hc.SIZE[1] // 2), "org.example.Diary", {"locked": True}, 16 * 0.3
    desk = bar = None

    def ask(**req):
        return hc.told_to(ctl, req)

    def mine(*mib):
        return [(n + 1, f"app-org.example.{name}-1.scope", f"org.example.{name}", m * MIB) for n, (name, m) in enumerate(zip("AB", mib))]

    def told():
        return last_told(desk)

    def becomes(want, what):
        hc.wait_for(lambda: what() == want, 4)
        return what()

    def apps():
        return [u["app"] for u in (told() or {}).get("units", [])]

    def refusals():
        return sum(json.loads(line).get("memory") == "refused" for line in json.loads(desk("feed"))["lines"])

    def is_seen():
        hc.caught_up(ctl)
        return hc.close(hc.pixel(hc.png_rgba(ask(cmd="picture")["png"])[2], mid[0] - 10, mid[1] - 10), PLAIN)

    def go_on():
        """A press on the question's place, and its program's order for that. What the guard is asked."""
        for state in ("press", "release"):
            ask(cmd="test_button", x=mid[0], y=mid[1], state=state)
        says(desk, memory="goOn")
        return guard.orders(None, within=0.4)

    def draws():
        """Its program says that it has drawn what it is told by now, which is what it was told."""
        now = told() or {}
        says(desk, memory="drawn", n=now.get("n", 0))
        return now

    def runs():
        return os.path.exists(f"/proc/{pid}")

    try:
        ask(cmd="unlock")
        assert hc.lock_opened(ctl), "the desktop is open"
        desk, bar = hc.ShellProbe(listeners["desk"]), hc.ShellProbe(listeners["bar"])
        pid = int(desk("pid").split()[1])
        desk(f"layer {QUESTION} overlay {SIZE[0]} {SIZE[1]} 993366 anchor=t keyboard=exclusive")
        bar("feed")
        guard.watched()

        guard.tell(others=5000 * MIB, named=theirs)
        time.sleep(0.3)
        alone = told(), is_seen()
        guard.tell(*mine(300, 200), others=5000 * MIB, named=theirs)
        ok = becomes(["org.example.A", "org.example.B"], apps) == ["org.example.A", "org.example.B"]
        first = draws()
        say(alone == (None, False), f"nobody is asked while only the other one's apps are paused: {alone}")
        say(ok and is_seen() and first["others"] == 5000 * MIB, f"one is asked about one's own apps, and is told a size for the other one's: {first}")

        # The other one comes to the front, with the question unanswered, and just pressed: its program owes a picture.
        time.sleep(0.6)
        for state in ("press", "release"):
            ask(cmd="test_button", x=mid[0], y=mid[1], state=state)
        ask(cmd="test_lock", event="away")
        gone = becomes(shut, told)
        guard.tell(*mine(100), others=6000 * MIB, named=theirs)
        says(desk, memory="goOn")
        refused = becomes(1, refusals)
        time.sleep(looks)
        say(gone == told() == shut and refused == 1 and guard.orders(None, within=0.3) == [] and runs(),
            f"behind the other's desktop it is told that the screen is locked and no more, its order for a press from before is refused, and nobody waits for its picture: {gone}, {told()}, {refused}")
        ask(cmd="test_lock", event="front")
        calls = go_on()
        say(told() == shut and not is_seen() and calls == [], f"in front again there is the locked screen first, and a press where the question was orders nothing: {told()}, {calls}")

        # (It is told as the screen begins to open, and has its time to draw from then on.)
        ask(cmd="unlock")
        ok = becomes(["org.example.A"], apps) == ["org.example.A"]
        back = draws()
        early = go_on()
        draws()
        ok = hc.lock_opened(ctl) and is_seen() and ok
        time.sleep(0.6)
        calls = go_on()
        draws()
        say(ok and runs() and back["n"] > first["n"] and back["others"] == 6000 * MIB, f"with the password the question is there, with what is paused by now: {back}, {runs()}")
        say(early == [] and calls == [{"method": "com.rougeos.MemoryGuard.Resume"}, None], f"and takes an order, but for a press as it comes: {early}, {calls}")

        # The other one answers for all.
        ask(cmd="test_lock", event="away")
        becomes(shut, told)
        guard.tell()
        over = becomes(None, told)
        ask(cmd="test_lock", event="front")
        ask(cmd="unlock")
        say(hc.lock_opened(ctl) and over is None and told() is None and not is_seen() and runs(), f"where all went on meanwhile nobody is asked: {over}, {told()}")

        log.flush()
        with open(log.name, errors="replace") as f:
            said = {"the log": f.read(), "the question's program": desk("feed"), "the bar": bar("feed")}
        say("org.example.A" in said["the log"] and not [where for where, text in said.items() if theirs in text],
            f"the name of an app of the other one's is nowhere, though the guard says it here: {[where for where, text in said.items() if theirs in text]}")
        say(comp.poll() is None, "the compositor runs on")
    finally:
        for p in filter(None, (desk, bar)):
            p.close()
        hc.stop(comp, log)
        guard.listener.close()
        for listener in listeners.values():
            listener.close()


def apps_are_paused(hc, say, renderer, target, rt):
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    folder, listeners = pieces(rt, probe)
    base = os.path.join(rt, "base")
    # The guard's folder is not there yet, nor its socket.
    open(os.path.join(rt, "org.example.C.desktop"), "w").close()
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-paused-{renderer}", {
        "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PING_MS": "400",
        # (The pieces here read their lines when they are asked, and draw nothing by themselves. Whether the bar has read
        # them is looked at each second: else each look comes after twice the time, and the line below on what keeps
        # the screen on waits for the next one.)
        "ROUGE_COMPOSITOR_TEST_TAKEN_MS": "1000", "ROUGE_COMPOSITOR_TEST_MEMORY_LOOK_MS": "60000",
        "ROUGE_COMPOSITOR_TEST_MEMORY": os.path.join(base, "memory")}, ("--shell-folders", folder))
    W, H = hc.SIZE
    apps, desk, bar = {}, None, None

    def ask(**req):
        return hc.told_to(ctl, req)

    class App(hc.Probe):
        """A program of one unit, whose messages are written down."""

        def __init__(self, name):
            ask(cmd="test_units", entries=rt, group=f"/user.slice/user-1000.slice/user@1000.service/app.slice/{unit(name)}/inner")
            self.name, self.path = name, os.path.join(rt, name + ".said")
            with open(self.path, "w") as said:
                self.p = subprocess.Popen([probe], env=dict(cenv, WAYLAND_DEBUG="1"), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=said, text=True, bufsize=1)
            self.frozen, self.from_ = False, 0
            self("sync")  # (It is of the unit that is said as it connects.)
            apps[name] = self

        def stop(self):
            self("sync")  # (it has read all that was sent)
            self.from_ = os.path.getsize(self.path)
            os.kill(self.p.pid, signal.SIGSTOP)

        def goes_on(self):
            os.kill(self.p.pid, signal.SIGCONT)

        def heard(self):
            """What it was sent since it was stopped, but for its own answers."""
            with open(self.path, errors="replace") as f:
                f.seek(self.from_)
                said = f.read()
            named = (m for m in re.finditer(r" <- (\w+)@\d+\.(\w+)", said))
            return collections.Counter(f"{m[1]}.{m[2]}" for m in named if m[1] not in ("wl_callback", "wl_display", "wl_buffer"))

    def unit(name):
        return f"app-{name}-1.scope"

    def listed(*names):
        return [(n + 1, unit(name), name, (n + 1) * 100 * MIB) for n, name in enumerate(names)]

    def window(name):
        return hc.window(ctl, name) or {}

    def focused():
        return [w["app_id"] for w in ask(cmd="windows")["windows"] if w["focused"]]

    def becomes(want, what, within=4):
        hc.wait_for(lambda: what() == want, within)
        return what()

    def told(key="memory"):
        """That key of its piece's last state line."""
        return last_told(desk if key == "memory" else bar, key)

    def refusals():
        return sum(json.loads(line).get("memory") == "refused" for line in json.loads(desk("feed"))["lines"])

    def order(**said):
        says(desk if "memory" in said else bar, **said)

    def button(state, x, y):
        ask(cmd="test_button", x=x, y=y, state=state)

    def click(x, y):
        button("press", x, y)
        button("release", x, y)

    def pixel(x, y):
        """Once nothing moves on the screen any more; above and left of the point, as the pointer may be on it."""
        hc.caught_up(ctl)
        return hc.pixel(hc.png_rgba(ask(cmd="picture")["png"])[2], x - 10, y - 10)

    def middle(name):
        w = window(name)
        return w["x"] + w["width"] // 2, w["y"] + w["height"] // 2

    def pause(*names):
        for name in names:
            apps[name].stop()
        guard.tell(*listed(*names))
        return hc.wait_for(lambda: all(window(name).get("paused") for name in names), 4)

    def go_on(*names):
        """The guard lets them go on, and says so then."""
        for name in names:
            apps[name].goes_on()
        guard.tell()
        hc.wait_for(lambda: not any(window(name).get("paused") for name in names), 4)
        for name in names:
            apps[name]("sync")

    try:
        desk, bar = hc.ShellProbe(listeners["desk"]), hc.ShellProbe(listeners["bar"])
        bar("layer bar top 800 28 336699 anchor=tlr exclusive=28 keyboard=none")
        bar("feed")
        a, b = App("org.example.A"), App("org.example.B")
        for p, color, size in ((a, "cc2222", "300 200"), (b, "22aa44", "200 150")):
            p("clipboard")
            p(f"toplevel {size} {color} server app={p.name}")
        hc.wait_for(lambda: window(a.name) and window(b.name), 5)
        # (Neither covers the other.)
        w = window(b.name)
        ask(cmd="test_drag", x=w["x"] + 100, y=w["y"] - 14, to_x=120, to_y=H - 180)
        say(told() is None and not window(a.name)["paused"], f"without a guard nothing is paused: {told()}")

        os.mkdir(base, 0o700)
        guard = Guard(os.path.join(base, "memory"))
        first = guard.watched()
        say(first == {"method": "com.rougeos.MemoryGuard.Watch", "more": True}, f"the guard's socket comes, and it is asked what is paused: {first}")
        guard.tell()

        # One app stands still with the keyboard, the pointer over it and something of it copied; the other goes on.
        ask(cmd="test_focus", id=window(a.name)["id"])
        x, y = middle(a.name)
        click(x, y)
        a("copy what is copied")
        ask(cmd="test_key", code=KEY_A)
        had = focused()
        paused = pause(a.name)
        say(had == [a.name] and paused and not window(b.name)["paused"] and becomes([], focused) == [],
            f"the app of a unit that is paused has the keyboard no more, and no other is taken for paused: {had}, {focused()}, {window(b.name).get('paused')}")
        seen = pixel(x, y)
        n = 0
        for i in range(400):
            ask(cmd="test_motion", x=x - 50 + i % 100, y=y)
        for i in range(60):
            ask(cmd="test_motion", x=x, y=y)
            ask(cmd="test_motion", x=2, y=H - 2)
            ask(cmd="test_key", code=KEY_A)
        for i in range(20):
            ask(cmd="test_scroll", source="finger", dy=4)
            for name in (b.name, a.name):
                ask(cmd="test_focus", id=window(name)["id"])
            n += focused() != []
        for i in range(8):
            for scale in (1.5, 1):
                ask(cmd="set_scale", scale=scale)
        for state in ("lock", "unlock") * 2:
            ask(cmd=state)
            hc.stage_is(ctl, "locked" if state == "lock" else "open")
        click(*middle(a.name))
        say(n == 0 and becomes([], focused) == [], f"it is not given the keyboard, whoever asks for it: {n} times, {focused()}")
        # Its windows are moved and laid out as any, and closed by a word that waits.
        w = window(a.name)
        for times in range(6):
            click(w["x"] + w["width"] // 2, w["y"] - 14)
            click(w["x"] + w["width"] // 2, w["y"] - 14)
            time.sleep(0.45)
            w = window(a.name)
        modes = [window(a.name)["mode"]]
        for times in range(3):
            ask(cmd="close", id=w["id"])
        time.sleep(0.6)
        say(window(a.name).get("answering") is True and hc.close(seen, RED) and hc.close(pixel(*middle(a.name)), RED),
            f"it is not called hung, and its last picture stays as it was: {window(a.name).get('answering')}, {seen}, {pixel(*middle(a.name))}")

        # What it copied is not there for the others meanwhile, and nobody waits for it.
        ask(cmd="test_focus", id=window(b.name)["id"])
        ask(cmd="test_key", code=KEY_A)
        at = time.monotonic()
        asked = b("paste")
        got, took = b("pasted"), time.monotonic() - at
        say((asked, got) == ("asked", "text") and took < 2, f"what a paused app copied is an empty answer at once: {asked}, {got!r} in {took:.1f} s")

        ask(cmd="test_focus", id=window(a.name)["id"])
        go_on(a.name)
        back = becomes([a.name], focused)
        time.sleep(0.3)
        a("sync")
        heard = a.heard()
        # It is told that the keyboard and the pointer leave, as it stops; then once how all is.
        most = {"wl_pointer.enter": 2, "wl_pointer.leave": 1, "wl_pointer.motion": 2, "wl_pointer.axis": 0, "wl_pointer.button": 0, "wl_keyboard.enter": 1, "wl_keyboard.leave": 1,
                "wl_keyboard.key": 0, "xdg_toplevel.configure": 2, "xdg_toplevel.close": 1, "xdg_wm_base.ping": 1, "wl_surface.preferred_buffer_scale": 1}
        say(back == [a.name] and all(heard[k] <= n for k, n in most.items()) and heard["wl_keyboard.enter"] == heard["xdg_toplevel.close"] == 1 and heard["xdg_toplevel.configure"] >= 1,
            f"as it goes on it has the keyboard, and is told how all is, once: {back}, {dict(heard)}, {modes}")
        say(sum(heard.values()) <= 20, f"and no more than that: {sum(heard.values())} events for some 600 acts of the person's")
        ask(cmd="test_key", code=KEY_A)
        b_gets = (ask(cmd="test_focus", id=window(b.name)["id"]), ask(cmd="test_key", code=KEY_A), b("paste"), a("told-types"), b("pasted"))
        say(b_gets[-1] == "text what is copied", f"what it copied is there again: {b_gets[-1]!r}")

        # A menu of its that is open as it stops: it holds nobody up, and is told to go.
        ask(cmd="test_focus", id=window(a.name)["id"])
        x, y = middle(a.name)
        click(x, y)
        a("popup 80 60 4444cc grab last")
        in_menu = a("kfocus")
        pause(a.name)
        click(*middle(b.name))
        other = becomes([b.name], focused)
        go_on(a.name)
        done = a("popup-done")
        a("popup-destroy")
        say(in_menu == "kfocus popup" and other == [b.name] and done.startswith("done 1"), f"its menu is over, and a press goes to the window it is on: {in_menu}, {other}, {done}")

        # A button that is down as it stops.
        ask(cmd="test_focus", id=window(a.name)["id"])
        x, y = middle(a.name)
        click(x, y)
        button("press", x, y)
        pause(a.name)
        for i in range(1500):
            ask(cmd="test_motion", x=x - 50 + i % 100, y=y)
        button("release", x, y)
        go_on(a.name)
        heard = a.heard()
        say(heard["wl_pointer.motion"] <= 3 and heard["wl_pointer.button"] <= 1, f"with a button down it is told of the release and of the last place, not of the way there: {dict(heard)}")

        # One that was called hung before it was paused is not while it is, and is again if it still says nothing.
        a("nopong on")
        # (It is asked once a second at most.)
        hung = bool(hc.wait_for(lambda: ask(cmd="test_ping", id=window(a.name)["id"]) and not window(a.name)["answering"], 5))
        pause(a.name)
        meanwhile = window(a.name)["answering"]
        time.sleep(0.6)
        still = window(a.name)["answering"]
        go_on(a.name)
        at = time.monotonic()
        after = becomes(False, lambda: window(a.name)["answering"])
        a("nopong off")
        say((hung, meanwhile, still, after) == (True, True, True, False), f"called hung, not while it is paused, and again after its time as it goes on: {hung}, {meanwhile}, {still}, {after}")
        a.close()
        hc.wait_for(lambda: not window(a.name), 5)

        # The scale that is so as it goes on.
        s = App("org.example.S")
        s(f"toplevel 200 120 cc2222 fractional app={s.name}")
        hc.wait_for(lambda: window(s.name), 5)
        pause(s.name)
        for scale in (1.5, 1, 1.25, 1, 1.5):
            ask(cmd="set_scale", scale=scale)
        go_on(s.name)
        scales, now = s.heard()["wp_fractional_scale_v1.preferred_scale"], s("scale-told")
        ask(cmd="set_scale", scale=1)
        s.close()
        say(scales == 1 and now.endswith("fractional 180"), f"it is told the scale that is so by then, once: {scales}, {now}")

        # What keeps the screen on, and what an end waits for.
        c = App("org.example.C")
        c(f"toplevel 260 180 cc2222 server app={c.name}")
        c("awake-ask org.example.C")
        c("keep-awake on")
        hc.wait_for(lambda: window(c.name), 5)
        keeps = lambda: c.name in json.dumps(told("awake"))
        kept = becomes(True, keeps)
        pause(c.name)
        say(kept and becomes(False, keeps) is False, f"it does not keep the screen on: {kept}, {told('awake')}")
        click(10, 10)
        order(end="begins")
        left = becomes(True, lambda: any(l.get("paused") for l in (told("ending") or {}).get("left", [])))
        waits = told("ending")
        order(end="back")
        becomes(None, lambda: told("ending"))
        go_on(c.name)
        closes = c("pings")
        say(left and closes.endswith("closes 0"), f"an end is told which app is paused, and one that is taken back asks it nothing as it goes on: {waits}, {closes}")

        # Another comes while its unit is on the list: it is answered, and has no keyboard until it goes on.
        c.stop()
        late = "org.example.D"
        guard.tell(*listed(c.name, late))
        d = App(late)
        d(f"toplevel 220 160 cc2222 server app={late}")
        shown = bool(hc.wait_for(lambda: window(late), 5))
        state = (window(late).get("paused"), focused())
        c.goes_on()
        guard.tell()
        say(shown and state == (True, []) and becomes([late], focused) == [late], f"an app that starts meanwhile has its window, and the keyboard as it goes on: {shown}, {state}, {focused()}")

        # The question. Its surface stands empty, and is not there for anybody.
        mid = (W // 2, H // 2)
        b_at = window(b.name)
        ask(cmd="test_motion", x=2, y=H - 2)
        before = pixel(*mid)
        desk(f"layer {QUESTION} overlay {SIZE[0]} {SIZE[1]} 993366 anchor=t keyboard=none")
        rest = pixel(*mid)
        paced = int(desk(f"layer-frames {QUESTION} 500").split()[1])
        say(rest == before and becomes([late], focused) == [late] and paced >= 5, f"at rest the question's surface is not seen, and can be drawn at the screen's pace: {before}, {rest}, {paced} frames in 0.5 s")
        pause(b.name, c.name, late)
        want = {"id": "1", "app": b.name, "name": unit(b.name), "kind": "app", "windows": 1, "bytes": 100 * MIB}
        is_told = becomes(3, lambda: len((told() or {}).get("units", [])))
        guard.tell(*listed(b.name, c.name, late), enough=False, others=7 * MIB)
        becomes(False, lambda: (told() or {}).get("enough"))
        now = told()
        say(is_told == 3 and now["units"][0] == want and now["others"] == 7 * MIB, f"its piece is told what is paused: {now}")
        ask(cmd="lock")
        hidden = becomes({"locked": True}, told)
        ask(cmd="unlock")
        say(hidden == {"locked": True} and becomes(3, lambda: len((told() or {}).get("units", []))) == 3, f"and behind the lock nothing of it: {hidden}")
        corner = (W - 5, 25)  # (On the bar.)
        plain = pixel(*corner)
        order(memory="goOn")
        say(becomes(1, refusals) == 1, f"an order with no question to press is refused: {refusals()}")

        desk(f"layer-keyboard {QUESTION} exclusive")
        time.sleep(0.05)
        click(*mid)
        order(memory="goOn")
        time.sleep(0.1)
        dimmed = tuple(int(v * 0.75) for v in plain[:3])
        say(hc.close(pixel(*mid), PLAIN) and hc.close(pixel(*corner), dimmed, 3), f"it stands in the middle, over all else, which is dimmed: {pixel(*mid)}, {pixel(*corner)} for {plain}")
        # (Then the picture is composed larger than the screen: scale.rs, `Way`.)
        ask(cmd="set_scale", scale=1.25, way="shrink")
        at_scale = pixel(*corner)
        ask(cmd="set_scale", scale=1, way="exact")
        say(hc.close(at_scale, dimmed, 3), f"and dimmed to the last corner at 1.25 too: {at_scale}")
        say(refusals() == 1 and guard.orders(None, within=0.3) == [], f"a press right after it came is nothing, and is not called refused: {refusals()}")
        time.sleep(0.4)
        had = bar("pointer")
        click(20, 10)
        order(memory="goOn")
        say(becomes(2, refusals) == 2 and guard.orders(None, within=0.3) == [] and bar("pointer") == had, f"a press beside it is none, and nobody else gets it: {refusals()}, {had}, {bar('pointer')}")
        bar("layer later overlay 400 300 2266aa keyboard=none")
        say(hc.close(pixel(*mid), PLAIN), f"it is over what is shown later: {pixel(*mid)}")

        click(*mid)
        order(memory="end", ids=["1", "2", "99"])
        ends = guard.orders(None, "Failed")
        say(ends == [{"method": "com.rougeos.MemoryGuard.End", "parameters": {"id": 1}}, {"method": "com.rougeos.MemoryGuard.End", "parameters": {"id": 2}}, None],
            f"a press ends those it names: {ends}")
        ending = becomes([True, None, None], lambda: [u.get("ending") for u in told()["units"]])
        say(ending == [True, None, None] and becomes(3, refusals) == 3, f"its piece is told which one is ending, and that one was refused: {ending}, {refusals()}")
        order(memory="end", ids=["3"])
        say(becomes(4, refusals) == 4 and guard.orders(None, within=0.3) == [], f"one press is one order: {refusals()}")
        guard.tell(*listed(b.name, c.name, late)[1:])
        say(becomes([None, None], lambda: [u.get("ending") for u in told()["units"]]) == [None, None], f"one that has ended is not on the list any more: {told()}")

        # The program ends while the question stands: the next one is told all, and a press from before is none of its.
        click(*mid)
        desk.close()
        desk = hc.ShellProbe(listeners["desk"])
        clear = becomes(True, lambda: hc.close(pixel(*corner), plain, 3))
        came = becomes(2, lambda: len((told() or {}).get("units", [])))
        desk(f"layer {QUESTION} overlay {SIZE[0]} {SIZE[1]} 993366 anchor=t keyboard=exclusive")
        order(memory="goOn")
        say(clear and came == 2 and becomes(1, refusals) == 1 and guard.orders(None, within=0.3) == [], f"its program starts again, and the question comes back with what is so now: {clear}, {came}, {refusals()}")
        time.sleep(0.6)
        click(*mid)
        order(memory="goOn")
        calls = guard.orders(None)
        say(calls == [{"method": "com.rougeos.MemoryGuard.Resume"}, None], f"a press lets all go on: {calls}")

        # The guard ends, and all go on as it does: it is looked for again.
        for name in (b.name, c.name, late):
            apps[name].goes_on()
        guard.watch.close()
        gone = becomes([False] * 3, lambda: [window(name).get("paused") for name in (b.name, c.name, late)])
        at = time.monotonic()
        again = guard.watched()
        say(gone == [False] * 3 and told() is None and again == first and hc.close(pixel(*corner), plain, 3),
            f"the guard ends, nothing is paused, and it is asked again after {time.monotonic() - at:.1f} s: {gone}, {told()}, {again}")
        guard.watch.sendall(b"what is this\0")
        say(guard.watched() == first, "a guard that says what is not known is asked anew")
        guard.tell()
        desk(f"layer-keyboard {QUESTION} none")

        # An app that stands still by itself, and is sent more than is kept: it is cut off, and its window goes then,
        # with no other app that speaks.
        e = App("org.example.E")
        e(f"toplevel 240 170 cc2222 server app={e.name}")
        hc.wait_for(lambda: window(e.name), 5)
        ask(cmd="test_focus", id=window(e.name)["id"])
        e.stop()
        keys = 0
        while keys < 4000 and window(e.name):
            for i in range(40):
                ask(cmd="test_key", code=KEY_A)
            keys += 40
        say(300 < keys < 4000, f"an app that does not read is cut off by {keys} keys, and its window goes at once")
        say(comp.poll() is None, "the compositor runs on")
    finally:
        for p in apps.values():
            if p.p.poll() is None:
                p.goes_on()
            p.close()
        for piece in (desk, bar):
            if piece is not None:
                piece.close()
        hc.stop(comp, log)
        for listener in listeners.values():
            listener.close()
