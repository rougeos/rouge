"""rouge-menus against stand-in apps on a private bus (T741).

    python3 tests/menus.py TARGET_DIR

TARGET_DIR holds the programs of kit-system-fake-menus (cargo's release folder). The
control groups of the apps' processes are a file (KIT_FAKE_GROUPS). Prints one PASS or FAIL line a
case, and exits non-zero on any FAIL.
"""
import json, os, queue, resource, signal, socket, subprocess, sys, tempfile, threading, time
from concurrent.futures import ThreadPoolExecutor

from gi.repository import Gio, GLib

target = sys.argv[1]
failed = 0
REGISTRAR = "com.canonical.AppMenu.Registrar"
READER = "com.rougeos.Menus"
DENIED = "org.freedesktop.DBus.Error.AccessDenied"
# The declared menus' file in a package, under its files (menus/src/package.rs).
PACKAGE_FILE = "share/desktop-menus/menus.json"


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} menus.{name}{': ' + str(detail)[:400] if detail != '' else ''}", flush=True)
    failed += not ok


class Lines:
    """A process's lines, in and out."""

    def __init__(self, args, env, stderr=None):
        self.proc = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=stderr, env=env)
        # Read all along, as the shell does: a full pipe would hold the process up.
        self.lines = queue.SimpleQueue()
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        for line in self.proc.stdout:
            self.lines.put(line.decode().rstrip("\n"))
        self.lines.put(None)

    def next(self, timeout=10.0):
        """The next line, or None when none comes in time, or it has ended."""
        try:
            line = self.lines.get(timeout=max(timeout, 0))
        except queue.Empty:
            return None
        if line is None:
            self.lines.put(None)
        return line

    def say(self, message):
        self.proc.stdin.write((json.dumps(message) + "\n").encode())
        self.proc.stdin.flush()

    def end(self):
        self.proc.stdin.close()
        return self.proc.wait(5)


state = tempfile.mkdtemp(prefix="t741-menus-")
groups = os.path.join(state, "groups")
open(groups, "w").close()
SLICE = f"/user.slice/user-{os.getuid()}.slice/user@{os.getuid()}.service/app.slice"
log = os.path.join(state, "log")
apps = []


class Bus:
    """A private bus, with the limits that a session's has. `limits`: others."""

    LIMITS = {"max_message_size": 128 << 20, "max_incoming_bytes": 10**9, "max_outgoing_bytes": 10**9, "max_completed_connections": 10**5, "max_connections_per_user": 10**5,
              "max_names_per_connection": 50000, "max_match_rules_per_connection": 50000, "max_replies_per_connection": 50000}

    def __init__(self, name, limits=None):
        self.address = f"unix:path={state}/{name}"
        self.config = os.path.join(state, name + ".conf")
        self.limit(limits or {})
        daemon = subprocess.run(["dbus-daemon", f"--config-file={self.config}", "--fork", "--print-address=1", "--print-pid=1"],
                                capture_output=True, text=True, check=True)
        self.pid = int(daemon.stdout.split()[1])
        self.env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=self.address, XDG_RUNTIME_DIR=state, KIT_FAKE_GROUPS=groups, KIT_FAKE_MENUS=os.path.join(state, "image"), MALLOC_ARENA_MAX="2")

    def limit(self, limits):
        with open(self.config, "w") as f:
            f.write(f"<busconfig><type>session</type><listen>{self.address}</listen><policy context='default'>"
                    "<allow send_destination='*' eavesdrop='true'/><allow eavesdrop='true'/><allow own='*'/></policy>"
                    + "".join(f"<limit name='{name}'>{n}</limit>" for name, n in (self.LIMITS | limits).items()) + "</busconfig>")


class Relay:
    """Between one program and the bus, so that a connection of it, by its number, can hear nothing for a while."""

    def __init__(self, on, name):
        self.bus, self.env = on.address, dict(on.env, DBUS_SESSION_BUS_ADDRESS=f"unix:path={state}/{name}")
        self.gates, self.words = {}, {}
        # All that the bus has said to its programs.
        self.said = bytearray()
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(f"{state}/{name}")
        self.listener.listen()
        threading.Thread(target=self.accept, daemon=True).start()

    def accept(self):
        while True:
            program, bus = self.listener.accept()[0], socket.socket(socket.AF_UNIX)
            bus.connect(self.bus.removeprefix("unix:path="))
            n = len(self.gates) // 2
            for way, source, sink in ((n, bus, program), (~n, program, bus)):
                self.gates[way] = threading.Event()
                self.gates[way].set()
                threading.Thread(target=self.pump, args=(way, source, sink), daemon=True).start()

    def pump(self, way, source, sink):
        def passes(got, files=()):
            if way in self.words and self.words[way] in got:
                self.gates[way].clear()
            self.gates[way].wait()
            if way >= 0:
                self.said += got
            socket.send_fds(sink, [got], files)
            [os.close(fd) for fd in files]

        try:
            if way >= 0:
                self.whole_messages(source, passes)
            else:
                # (A program here sends no files.)
                while got := source.recv(1 << 16):
                    passes(got)
            sink.shutdown(socket.SHUT_WR)
        except OSError:
            pass

    def whole_messages(self, source, passes):
        """What the bus says, each message with the files that came with it. Passed on as it was read, two that had
        waited together went as one, with the second one's file at the first: a program then had no process of who it
        asked about (T3012)."""

        read = lambda n: socket.recv_fds(source, n, 16)[:2]

        # The bus first answers in lines, none of which begins as a message does.
        at_start = True
        while True:
            got, files = read(1)
            if not got or at_start and got in (b"l", b"B"):
                break
            passes(got, files)
            at_start = got == b"\n"
        while got:
            while len(got) < 16:
                more, came = read(16 - len(got))
                if not more:
                    return
                got, files = got + more, files + came
            number = lambda at: int.from_bytes(got[at:at + 4], "little" if got[:1] == b"l" else "big")
            # (The body, and the header's fields, which end at a multiple of 8.)
            left = number(4) + (number(12) + 7) // 8 * 8
            passes(got, files)
            while left:
                got, files = read(min(left, 1 << 16))
                if not got:
                    return
                left -= len(got)
                passes(got, files)
            got, files = read(16)

    def hears_nothing(self, n):
        """From now on: what the bus says to it waits."""
        self.gates[n].clear()

    def is_not_heard(self, n, word):
        """What it says to the bus waits, from this word on."""
        self.words[~n] = word

    def go_on(self):
        self.words.clear()
        [gate.set() for gate in self.gates.values()]


def connection(on):
    """One of this program's own."""
    return Gio.DBusConnection.new_for_address_sync(on.address, Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION, None, None)


class App(Lines):
    """A stand-in app. `calls` is what it was asked since the last look."""

    def __init__(self, menu, on=None):
        super().__init__([os.path.join(target, "kit-system-fake-menu-app")], (on or bus).env)
        _, self.name, pid = self.next().split()
        self.pid, self.heard = int(pid), []
        apps.append(self)
        self.tell({"menu": menu})

    def tell(self, message):
        """What it says of it, but for the calls it got meanwhile."""
        self.say(message)
        return self.told()

    def told(self):
        said = []
        while (line := self.next()) != "set":
            assert line is not None, "a stand-in does not answer"
            (self.heard if line.split()[0] in ("GetLayout", "AboutToShow", "Event") else said).append(line)
        return said

    def calls(self, quiet=0.3):
        while (line := self.next(quiet)) is not None:
            self.heard.append(line)
        heard, self.heard = self.heard, []
        return heard

    def readings(self, call, seconds, first=None, then=None):
        """When it got this call, while it says all along that something changed. At the first call of `first`: `then`."""
        at, sent, answered, say_at, end = [], 0, 0, 0, time.monotonic() + seconds
        while (now := time.monotonic()) < end or (answered < sent and now < end + 5):
            if say_at <= now < end:
                self.say({"signals": 1})
                sent, say_at = sent + 1, now + 0.06
            line = self.next(0.01)
            answered += line == "set"
            if line == call:
                at.append(time.monotonic())
            if line is not None and line == first:
                first = then()
        return at

    def end(self):
        apps.remove(self)
        return super().end()


def item(id, label, children=None, **more):
    return {"id": id, "label": label, **({} if children is None else {"children": children}), **more}


class Program(Lines):
    """rouge-menus. `binding` is the last one of each window, `table` what the shell would keep, and `unknown` who was said to
    have gone and was not in it."""

    def __init__(self, on=None):
        with open(log, "a") as err:
            super().__init__([os.path.join(target, "kit-system-fake-menus")], (on or bus).env, err)
        self.first, self.binding, self.table, self.unknown = self.next(), {}, {}, []

    def keep(self, name, menus):
        """What the shell kept, as it says it to a program that starts."""
        self.table[name] = menus
        self.say({"registered": {"name": name, "menus": [{"window": w, "path": p} for w, p in menus.items()]}})

    def line(self, timeout):
        line = self.next(timeout)
        if line is None:
            return None
        line = json.loads(line)
        if "press" not in line and "binding" in line:
            self.binding[line["window"]] = line["binding"]
        if of := line.get("registered"):
            if self.table.pop(of["name"], None) is None and not of["menus"]:
                self.unknown.append(of["name"])
            if of["menus"]:
                self.table[of["name"]] = {m["window"]: m["path"] for m in of["menus"]}
        return line

    def until(self, wanted, timeout=5.0):
        """The first line that `wanted` takes, or None."""
        end = time.monotonic() + timeout
        while (left := end - time.monotonic()) > 0 and (line := self.line(left)) is not None:
            if wanted(line):
                return line
        return None

    def rest(self, quiet=0.4):
        lines = []
        while (line := self.line(quiet)) is not None:
            lines.append(line)
        return lines

    def keeps(self, wanted, timeout=5.0):
        """Whether what is registered comes to be this."""
        self.table == wanted or self.until(lambda l: self.table == wanted, timeout)
        return self.table == wanted

    def front(self, window, client, service=None, path="/menu/1", is_only=True, **more):
        """A window comes to the front: what is said of its top menus."""
        menus = {} if service is None else {"menus": {"service": service, "path": path}}
        self.say({"front": {"window": window, "client": client, "title": "t", "isOnly": is_only, **menus, **more}})
        return self.top(window)

    def top(self, window, timeout=5.0):
        return self.until(lambda l: is_top(l, window), timeout)

    def ask(self, window, binding=None, **ask):
        self.say({"window": window, "binding": self.binding.get(window, 0) if binding is None else binding, **ask})


def is_top(line, window):
    return line.get("window") == window and not {"menu", "all", "press"} & line.keys()


def titles(line):
    return [i.get("title") for i in (line or {}).get("items", [])]


def state_of(line):
    return (line or {}).get("state")


def is_process(app):
    return {"process": app.pid}


def sandbox(instance, app_id="org.example.Boxed", engine="org.flatpak"):
    return {"sandbox": {"engine": engine, "app": app_id, "instance": str(instance)}}


def put_in(instance, app, app_id="org.example.Boxed", facts=True, files=None):
    """Puts the app's process in a sandbox's own control group, with the sandbox's facts."""
    scope = f"{SLICE}/app-flatpak-{app_id}-{instance}.scope"
    if facts:
        folder = os.path.join(state, ".flatpak", str(instance))
        os.makedirs(folder)
        for name, content in (("info", f"[Application]\nname={app_id}\n" + (f"\n[Instance]\napp-path={files}\n" if files else "")), ("pid", str(app.pid))):
            with open(os.path.join(folder, name), "w") as f:
                f.write(content)
    with open(groups, "a") as f:
        f.write(f"{app.pid} {scope}\n")


MENU = [item(1, "_File", [item(5, "SecretOpen"), item(6, "Save", shortcut=[["Control", "S"]])]),
        item(2, "Recent", [item(7, "SecretOne"), item(8, "More", [item(9, "Deep")], isLazy=True)], isLazy=True)]
TOP = ["File", "Recent"]


def whose_menu(desk, a, b, boxed, twin, bare):
    """Nothing of another program's is ever read or called."""
    got = desk.front(12, is_process(a), a.name)
    calls = a.calls()
    report(titles(got) == TOP and "items" not in got["items"][0] and calls == ["GetLayout 0 1"], "a-windows-own", f"{got}, {calls}")
    b.calls()
    got = desk.front(13, is_process(a), b.name)
    for ask in ({"open": 1}, {"all": 1}, {"press": 5}):
        desk.ask(13, **ask)
    calls = b.calls()
    report(state_of(got) == "none" and calls == [], "another-programs", f"{got}, it was called {calls}")
    took = b.tell({"take": "org.example.Other"}), a.tell({"take": "org.example.Mine"})
    got = desk.front(14, is_process(a), "org.example.Other")
    desk.ask(14, press=5)
    calls = b.calls()
    report(took == (["took"], ["took"]) and state_of(got) == "none" and calls == [], "another-programs-by-its-name", f"{got}, it was called {calls}")
    got = desk.front(15, is_process(a), "org.example.Mine")
    report(titles(got) == TOP, "its-own-by-its-name", got)
    # The name goes to another program while the window is in front, and comes back.
    a.calls(), b.calls()
    before = desk.binding[15]
    b.tell({"take": "org.example.Mine"})
    got = desk.top(15)
    desk.ask(15, before, press=5), desk.ask(15, press=5)
    calls = a.calls(), b.calls()
    a.tell({"take": "org.example.Mine"})
    back = desk.until(lambda l: is_top(l, 15) and state_of(l) == "ready")
    report(state_of(got) == "none" and calls == (["Event 0 closed"], []) and titles(back) == TOP, "a-name-that-goes-to-another", f"{got}, {calls}, {back}")
    # A name that nobody has yet, and that is given back.
    got = desk.front(16, is_process(a), "org.example.Later")
    a.tell({"take": "org.example.Later"})
    then = desk.top(16)
    a.tell({"release": "org.example.Later"})
    after = desk.top(16)
    report((state_of(got), titles(then), state_of(after)) == ("none", TOP, "none"), "a-name-that-comes-and-goes", f"{got}, {then}, {after}")
    # One that comes and goes without end is looked up now and then.
    desk.rest(0.1)
    start = time.monotonic()
    a.tell({"flaps": 300, "name": "org.example.Later"})
    a.tell({"take": "org.example.Later"})
    took, told = time.monotonic() - start, desk.rest()
    report(titles(told[-1]) == TOP and len(told) <= 45 * took + 3, "a-name-that-flaps", f"{len(told)} lines for 300 in {took:.2f} s, {told[-1]}")
    a.tell({"release": "org.example.Later"})
    got = [state_of(desk.front(17 + i, client, name)) for i, (client, name) in enumerate((
        (is_process(a), "org.example.Nobody"), (is_process(a), ":1.9999"), (is_process(a), "org.freedesktop.DBus"), (None, a.name), ({}, a.name)))]
    report(got == ["none"] * 5, "nobodys", got)

    # In a sandbox the connection is the proxy's, in the instance's own control group.
    got = desk.front(30, sandbox(77), boxed.name)
    report(titles(got) == TOP, "a-sandboxed-apps-own", got)
    for app in (a, boxed, twin, bare):
        app.calls(0.1)
    cases = {
        "another-instance-of-the-app": (sandbox(77), twin),
        "a-program-outside": (sandbox(77), a),
        "of-a-sandbox-with-no-facts": (sandbox(79), bare),
        "of-another-app": (sandbox(77, "org.example.Else"), boxed),
        "of-another-kind-of-sandbox": (sandbox(77, engine="org.example"), boxed),
        "a-sandboxed-apps-for-a-program": (is_process(a), boxed),
    }
    for i, (case, (client, app)) in enumerate(cases.items()):
        got = desk.front(31 + i, client, app.name)
        desk.ask(31 + i, press=1)
        calls = app.calls()
        # (The one in front before may be closed in the app meanwhile: nothing else is said to it.)
        report(state_of(got) == "none" and set(calls) <= {"Event 0 closed"}, case, f"{got}, it was called {calls}")


def a_press(desk, a):
    """Once, and of the window in front with the menu it has now."""
    desk.front(50, is_process(a), a.name)
    first = desk.binding[50]
    desk.front(51, is_process(a), a.name)
    desk.front(50, is_process(a), a.name)
    now = desk.binding[50]
    desk.rest(0.1), a.calls()
    for window, binding, press in ((51, desk.binding[51], 5), (50, first, 5), (50, None, 5), (50, now, 6)):
        desk.say({"window": window, "binding": binding, "press": press})
    for ask in ({"open": 1}, {"all": 1}):
        desk.say({"window": 50, "binding": first, **ask})
    got, calls = desk.rest(), a.calls()
    refused = [{"window": w, "binding": b, "press": 5, "state": "refused"} for w, b in ((51, desk.binding[51]), (50, first), (50, None))]
    report(calls == ["Event 6 clicked"] and got == refused and first != now, "a-press", f"{calls}, {got}")


def an_open_menu(desk, a, b, twin):
    desk.rest(0.1)
    desk.ask(50, open=2)
    got = desk.until(lambda l: l.get("menu") == 2)
    calls = a.calls()
    report(titles(got) == ["SecretOne", "More"] and calls == ["AboutToShow 2", "Event 2 opened", "GetLayout 2 5", "AboutToShow 8", "GetLayout 2 5"], "a-menu-opens", f"{got}, {calls}")
    desk.ask(50, open=1)
    got = desk.until(lambda l: l.get("menu") == 1)
    report(titles(got) == ["SecretOpen", "Save"] and got["items"][1].get("shortcut") == ["Control", "S"], "a-shortcut", got)
    a.tell({"signals": 1})
    got = desk.rest()
    report(got == [], "nothing-changed-and-nothing-is-said", got)
    a.calls()
    changed = [item(1, "File", [item(5, "SecretOpen", enabled=False)]), item(3, "New", [])]
    a.tell({"menu": changed, "isSaid": True})
    got, calls = desk.rest(), a.calls()
    top = [l for l in got if "menu" not in l]
    of = {l["menu"]: l for l in got if "menu" in l}
    report([titles(l) for l in top] == [["File", "New"]] and of[1]["items"] == [{"id": 5, "title": "SecretOpen", "isDisabled": True}]
           and state_of(of.get(2)) == "none" and not any(c.startswith("AboutToShow") for c in calls), "a-change-while-open", f"{got}, {calls}")
    desk.ask(50, close=1)
    desk.ask(50, close=2)
    calls = a.calls()
    report(calls == ["Event 1 closed", "Event 2 closed"], "a-menu-closes", calls)
    # Only the app's own signals count.
    b.tell({"signals": 3})
    twin.tell({"signals": 3})
    calls = a.calls()
    report(calls == [], "anothers-signals", calls)

    # What an app puts in a menu as it is told that it opened, without a word of it.
    a.tell({"menu": MENU, "isSaid": True})
    desk.rest(), a.calls()
    a.tell({"atOpened": [item(1, "File", [item(5, "Fresh")]), MENU[1]]})
    desk.ask(50, open=1)
    got = desk.until(lambda l: l.get("menu") == 1)
    report(titles(got) == ["Fresh"], "a-menu-filled-as-it-opened", got)
    # A menu in it is there with it, and the app is not told that this one opens. While one is open, changes that go on
    # are read now and then.
    a.calls()
    a.tell({"menu": [item(1, "File", [item(5, "SecretOpen"), item(8, "More", [item(9, "Deep")])]), MENU[1]], "isSaid": True})
    got, calls = desk.until(lambda l: l.get("menu") == 1), a.calls()
    a.tell({"signals": 12, "isPaced": True})
    for _ in range(12):
        a.tell({"signals": 1})
        time.sleep(0.06)
    readings = a.calls().count("GetLayout 1 5")
    report(titles(got["items"][1]) == ["Deep"] and set(calls) == {"GetLayout 0 1", "GetLayout 1 5"} and 2 <= readings <= 6, "a-menu-in-one-that-is-open", f"{got}, {calls}, {readings} readings")
    a.tell({"menu": [item(1, "File", [item(5, "Fresh")]), MENU[1]], "isSaid": True})
    desk.rest()
    # Closed and opened again in one breath: it is another opening.
    a.calls()
    desk.ask(50, close=1), desk.ask(50, open=1)
    got, calls = desk.until(lambda l: l.get("menu") == 1), a.calls()
    report(titles(got) == ["Fresh"] and calls == ["Event 1 closed", "AboutToShow 1", "Event 1 opened", "GetLayout 1 5"], "opened-again", f"{got}, {calls}")
    # One that is not in what was read: the app is not asked.
    desk.ask(50, open=999)
    got, calls = desk.until(lambda l: l.get("menu") == 999), a.calls()
    a.tell({"signals": 1})
    after = a.calls()
    report(state_of(got) == "none" and calls == [] and after == ["GetLayout 0 1", "GetLayout 1 5"], "a-menu-that-is-not-there", f"{got}, {calls}, {after}")
    # The app answers with the items of another menu: this one is not open, it is closed in the app, and not asked for again.
    a.tell({"root": 5})
    desk.ask(50, open=2)
    got, calls = desk.until(lambda l: l.get("menu") == 2), a.calls()
    a.tell({"root": None, "menu": MENU, "isSaid": True})
    after = a.calls()
    report(state_of(got) == "none" and calls == ["AboutToShow 2", "Event 2 opened", "GetLayout 2 5", "Event 2 closed"] and after == ["GetLayout 0 1", "GetLayout 1 5"],
           "another-menus-items", f"{got}, {calls}, {after}")
    desk.ask(50, close=2), desk.ask(50, close=999)
    # Another window comes to the front: what is open is closed in the app, and nothing more is said of it.
    desk.rest(), a.calls()
    desk.front(52, is_process(twin), None)
    a.tell({"menu": [item(1, "Unseen")], "isSaid": True})
    got, calls = desk.rest(), a.calls()
    report(calls == ["Event 1 closed", "Event 0 closed"] and got == [], "open-as-its-window-leaves", f"{calls}, {got}")
    a.tell({"menu": MENU})
    desk.front(50, is_process(a), a.name)


def filled_as_it_opens(desk, a):
    """A menu in the one that the person opens, which the app fills only once it hears that it opens (Electron)."""
    def with_more(*rows):
        return {"menu": [item(1, "File", [item(5, "New"), item(20, "More", list(rows), isLazy=True)]), MENU[1]], "isSaid": True}

    def opened():
        """What is told of the menu as it opens."""
        desk.rest(), a.calls()
        desk.ask(50, open=1)
        return [desk.until(lambda l: l.get("menu") == 1), *(l for l in desk.rest(0.6) if l.get("menu") == 1)]

    deep, deeper = item(9, "Deep"), item(10, "Deeper", [item(11, "Deepest")], isLazy=True)
    # (On a busy machine it may take longer than it is waited for: then it is told twice, and tried again.)
    for _ in range(4):
        a.tell(with_more(deep, deeper))
        told, calls = opened(), a.calls()
        if len(told) == 1:
            break
        desk.ask(50, close=1)
    more = told[-1]["items"][1]
    report(len(told) == 1 and titles(more) == ["Deep", "Deeper"] and titles(more["items"][1]) == ["Deepest"]
           and calls == ["AboutToShow 1", "Event 1 opened", "GetLayout 1 5", "AboutToShow 20", "GetLayout 1 5", "AboutToShow 10", "GetLayout 1 5"],
           "the-menus-in-it-are-filled", f"{told}, {calls}")
    # Its app changes it while it is open, and the menu in it is empty again.
    a.tell(with_more(deep, item(12, "Newer")))
    got, calls = desk.until(lambda l: titles((l.get("items") or [{}, {}])[1]) == ["Deep", "Newer"], 3), a.calls()
    report(got is not None and calls.count("AboutToShow 20") == 1 and "AboutToShow 1" not in calls, "emptied-and-filled-again", f"{got}, {calls}")
    # One that stays empty.
    a.tell(with_more())
    desk.rest()
    a.tell({"signals": 1})
    desk.rest()
    a.tell({"signals": 1})
    desk.rest()
    calls = a.calls()
    report(calls.count("AboutToShow 20") == 1 and calls.count("GetLayout 1 5") >= 3, "one-that-stays-empty-is-asked-for-once", calls)
    desk.ask(50, close=1)
    # An app that takes long for it: the menu itself is there, and what the person opens next does not wait.
    a.tell({**with_more(deep), "lateToShow": [20, 400]})
    desk.rest(), a.calls()
    at = time.monotonic()
    desk.ask(50, open=1)
    first = desk.until(lambda l: l.get("menu") == 1)
    took = time.monotonic() - at
    then = desk.until(lambda l: l.get("menu") == 1)
    desk.ask(50, close=1)
    a.tell({**with_more(deep), "lateToShow": [20, 900]})
    desk.rest(), a.calls()
    desk.ask(50, open=1)
    desk.until(lambda l: l.get("menu") == 1)
    at = time.monotonic()
    desk.ask(50, close=1), desk.ask(50, open=2)
    other = desk.until(lambda l: l.get("menu") == 2)
    waited = time.monotonic() - at
    report(titles(first) == ["New", "More"] and "items" not in first["items"][1] and took < 0.3 and titles(then["items"][1]) == ["Deep"]
           and titles(other)[0] == "SecretOne" and waited < 0.3, "one-that-is-slow-to-fill-holds-up-nothing", f"{first} after {took:.3f} s, {then}, {other} after {waited:.3f} s")
    # The person opens another one beside it meanwhile: that goes first, and the filling goes on after it.
    desk.ask(50, close=2)
    a.tell({**with_more(deep), "lateToShow": [20, 900]})
    desk.rest(), a.calls()
    desk.ask(50, open=1)
    desk.until(lambda l: l.get("menu") == 1)
    at = time.monotonic()
    desk.ask(50, open=2)
    other = desk.until(lambda l: l.get("menu") == 2)
    waited = time.monotonic() - at
    then = desk.until(lambda l: l.get("menu") == 1, 3)
    calls = a.calls()
    report(titles(other)[:1] == ["SecretOne"] and waited < 0.3 and then is not None and titles(then["items"][1]) == ["Deep"] and calls.count("AboutToShow 20") <= 2,
           "what-the-person-asks-for-goes-before-the-filling", f"{other} after {waited:.3f} s, {then}, {calls}")
    # Both are open, and the app changes both and takes long to fill the first: the second is not told as silent for that.
    changed = with_more(deep, item(12, "Newer"))
    changed["menu"][1] = item(2, "Recent", [item(7, "SecretTwo")])
    a.tell({**changed, "lateToShow": [20, 1200]})
    said = [l for l in desk.rest(1.5) if l.get("menu")]
    report(any(titles(l) == ["SecretTwo"] for l in said) and all(state_of(l) == "ready" for l in said), "the-next-one-does-not-pay-for-it", said)
    desk.ask(50, close=1), desk.ask(50, close=2)
    # Two in it are empty, and the app is too slow for the first: the second is asked for with the next change.
    a.tell({"menu": [item(1, "File", [item(20, "Slow", [deep], isLazy=True), item(21, "Quick", [deeper], isLazy=True)]), MENU[1]], "lateToShow": [20, 1200], "isSaid": True})
    desk.rest(), a.calls()
    desk.ask(50, open=1)
    desk.rest(1.5)
    before = a.calls()
    a.tell({"signals": 1})
    got = desk.until(lambda l: l.get("menu") == 1 and titles((l.get("items") or [{}, {}])[1]) == ["Deeper"], 3)
    calls = a.calls()
    report("AboutToShow 21" not in before and got is not None and calls.count("AboutToShow 21") == 1, "one-that-was-left-out-is-asked-for-later", f"{before}, {got}, {calls}")
    desk.ask(50, close=1)
    # As many as are asked for stay empty, and then they are gone: a new one has room.
    a.tell({"menu": [item(1, "File", [item(100 + i, f"Empty {i}", [], isLazy=True) for i in range(64)]), MENU[1]], "isSaid": True})
    desk.rest(), a.calls()
    desk.ask(50, open=1)
    desk.rest(1)
    before = sum(c.startswith("AboutToShow 1") and c != "AboutToShow 1" for c in a.calls())
    a.tell(with_more(deep))
    got = desk.until(lambda l: l.get("menu") == 1 and titles((l.get("items") or [{}, {}])[1]) == ["Deep"], 3)
    report(before == 64 and got is not None, "those-that-are-gone-take-no-room", f"{before}, {got}, {a.calls()}")
    desk.ask(50, close=1)
    # Three in one another, and an app so slow that the time to ask is over before the third: it is not asked for, and the
    # menu is not read once more for nothing. It is asked for with the next change.
    last = item(11, "Deeper", [item(13, "Deepest")], isLazy=True)
    a.tell({"menu": [item(1, "File", [item(20, "More", [item(10, "Deep", [last], isLazy=True)], isLazy=True)]), MENU[1]], "isSaid": True})
    desk.rest(), a.calls()
    a.tell({"slow": 300})
    desk.ask(50, open=1)
    desk.rest(2)
    before = a.calls()
    a.tell({"slow": 0, "signals": 1})
    got = desk.until(lambda l: l.get("menu") == 1 and "Deepest" in str(l), 3)
    calls = a.calls()
    report(before.count("GetLayout 1 5") == 3 and "AboutToShow 11" not in before and got is not None and calls.count("AboutToShow 11") == 1,
           "no-round-without-time", f"{before}, {got}, {calls}")
    desk.ask(50, close=1)
    a.tell({"menu": MENU, "isSaid": True})
    desk.rest(1), a.calls()


def the_least_between(at):
    return min((b - a for a, b in zip(at, at[1:])), default=0)


def how_often_and_how_much(desk, a):
    """However much an app says, and as often as it likes."""
    a.tell({"isWhole": True, "menu": [item(1, "File", [item(5, "New"), item(8, "More", [item(9, "Deep")])]), item(2, "Edit", [item(6, "Cut")])], "isSaid": True})
    got = desk.top(50)
    report(got["items"] == [{"id": 1, "title": "File", "isMenu": True}, {"id": 2, "title": "Edit", "isMenu": True}], "more-levels-than-were-asked-for", got)
    a.tell({"isWhole": False})
    # The last level that is shown: a menu there is gray, also one that says it by what is in it alone.
    last = item(12, "Last", [item(13, "Too deep")], isUnsaid=True)
    a.tell({"menu": [item(1, "Down", [item(8, "Two", [item(10, "Three", [item(11, "Four", [last])])])])], "isSaid": True})
    desk.top(50)
    desk.ask(50, open=1)
    got = desk.until(lambda l: l.get("menu") == 1)
    four = got["items"][0]["items"][0]["items"][0]
    report(four["items"] == [{"id": 12, "title": "Last", "isDisabled": True}], "the-last-level", got)
    desk.ask(50, close=1)
    # Under the longest answer, and longer than a line may be.
    a.tell({"menu": [item(i, '"' * 255) for i in range(1, 2001)], "isSaid": True})
    got = desk.top(50)
    a.tell({"menu": [item(1, "File", [item(5, "New"), item(8, "More", [item(9, "Deep")])]), item(2, "Edit", [item(6, "Cut")])], "isSaid": True})
    back = desk.until(lambda l: titles(l) == ["File", "Edit"], 12)
    report(state_of(got) == "none" and back is not None, "too-long-a-line", f"{str(got)[:200]}, {back}")
    # Between two readings there is a rest: of the titles, and of a menu that is open, from its opening on, after another
    # that was slow, and where the person opens one meanwhile.
    desk.rest(), a.calls()
    at = a.readings("GetLayout 0 1", 1.5)
    report(len(at) >= 4 and the_least_between(at) > 0.2, "the-titles-rest", f"{len(at)}, {the_least_between(at):.3f} s between two at the least")
    a.calls()
    desk.ask(50, open=1)
    at = a.readings("GetLayout 1 5", 1.5)
    report(len(at) >= 4 and the_least_between(at) > 0.2, "an-open-menu-rests", f"{len(at)}, {the_least_between(at):.3f} s between two at the least")
    desk.ask(50, open=2)
    desk.rest(), a.calls()
    a.tell({"late": [1, 200]})
    at = a.readings("GetLayout 2 5", 1.5)
    report(len(at) >= 4 and the_least_between(at) > 0.2, "it-rests-after-a-slow-one", f"{len(at)}, {the_least_between(at):.3f} s between two at the least")
    desk.rest(), a.calls()
    a.tell({"late": [2, 400]})
    at = a.readings("GetLayout 1 5", 1.5, "GetLayout 2 5", lambda: desk.ask(50, open=999))
    report(len(at) >= 4 and the_least_between(at) > 0.2, "it-rests-as-another-opens", f"{len(at)}, {the_least_between(at):.3f} s between two at the least")
    desk.ask(50, close=999), desk.ask(50, close=2)
    # It could not be read again: it is open for the app until the person closes it, and it comes back by itself.
    desk.rest(), a.calls()
    a.tell({"slow": 1500, "signals": 1})
    got = desk.until(lambda l: l.get("menu") == 1)
    a.tell({"slow": 0})
    back, before = desk.until(lambda l: l.get("menu") == 1), a.calls()
    desk.ask(50, close=1)
    after = a.calls()
    report(state_of(got) == "none" and titles(back) == ["New", "More"] and not any(c.startswith(("Event", "About")) for c in before) and after == ["Event 1 closed"],
           "one-that-cannot-be-read-again", f"{got}, {back}, {before}, {after}")
    # The app moved a menu one level down since the one that it was in was read: there it is the last one with items.
    moved = item(11, "Moved", [item(12, "Last", [item(13, "Too deep")])])
    a.tell({"menu": [item(1, "File", [item(8, "More", [moved])])], "isSaid": True})
    desk.rest()
    desk.ask(50, open=1)
    desk.until(lambda l: l.get("menu") == 1)
    a.tell({"menu": [item(1, "File", [item(8, "More", [item(10, "Between", [moved])])])]})
    desk.ask(50, open=8)
    desk.until(lambda l: l.get("menu") == 8)
    a.calls()
    desk.ask(50, open=11)
    got, calls = desk.until(lambda l: l.get("menu") == 11), a.calls()
    report(got["items"] == [{"id": 12, "title": "Last", "isDisabled": True}] and "GetLayout 11 2" in calls, "a-menu-that-was-moved", f"{got}, {calls}")
    for id in (11, 8, 1):
        desk.ask(50, close=id)
    a.tell({"menu": MENU, "isSaid": True})
    desk.rest(), a.calls()


def an_app_that_is_slow(desk, a):
    desk.rest(), a.calls()
    a.tell({"slow": 300})
    desk.ask(50, open=1)
    time.sleep(0.45)
    desk.ask(50, close=1), desk.ask(50, open=2)
    at = time.monotonic()
    got = desk.until(lambda l: "menu" in l)
    # (Then the menu in it is filled.)
    took, calls = time.monotonic() - at, a.calls(0.7)
    report(got["menu"] == 2 and state_of(got) == "ready" and took < 0.85
           and calls[:7] == ["AboutToShow 1", "Event 1 opened", "GetLayout 1 5", "Event 1 closed", "AboutToShow 2", "Event 2 opened", "GetLayout 2 5"],
           "closed-before-it-is-read", f"{got} after {took:.2f} s, {calls}")
    # What is closed again before the app has answered is asked for once at the most, and the app is not told of it.
    for _ in range(50):
        for id in (1, 2):
            desk.ask(50, open=id), desk.ask(50, close=id)
    desk.ask(50, open=1)
    got = desk.until(lambda l: l.get("menu") == 1)
    desk.rest()
    calls = a.calls()
    others = [c for c in calls if not c.startswith("AboutToShow")]
    report(titles(got) == ["SecretOpen", "Save"] and others == ["Event 2 closed", "Event 1 opened", "GetLayout 1 5"] and len(calls) <= 101 + len(others),
           "many-opens-and-closes", f"{others[:12]} of {len(calls)} calls")
    desk.ask(50, close=1)
    # Too slow to be read whole: what there is by then, and what the person opens does not wait for it.
    a.tell({"slow": 900})
    desk.rest(0.1)
    at = time.monotonic()
    desk.ask(50, all=1)
    time.sleep(0.1)
    desk.ask(50, open=1)
    one = desk.until(lambda l: l.get("menu") == 1)
    first = time.monotonic() - at
    got = desk.until(lambda l: "all" in l)
    took = time.monotonic() - at
    report(state_of(one) == "silent" and first < 1.4 and titles(got) == TOP and titles(got["items"][0]) == ["SecretOpen", "Save"] and took < 3.4,
           "a-slow-whole-menu", f"{one} after {first:.2f} s, {got} after {took:.2f} s")
    desk.ask(50, close=1)
    a.tell({"slow": 0})
    desk.rest(1), a.calls()


def the_whole_menu(desk, a):
    """For the launcher: a menu that is filled as it opens is there too."""
    desk.ask(50, all=2)
    got = desk.until(lambda l: "all" in l)
    calls, more = a.calls(), desk.rest()
    inner = next((i for i in got["items"][1].get("items", []) if i["title"] == "More"), {})
    report(got["all"] == 2 and titles(got) == TOP and titles(inner) == ["Deep"] and more == []
           and sorted(c for c in calls if c.startswith("About")) == ["AboutToShow 1", "AboutToShow 2", "AboutToShow 8"]
           and not any(c.startswith("Event") for c in calls), "the-whole-menu", f"{got}, {calls}, {more}")
    # Asked again while it is read: read anew, and only that is told.
    a.tell({"slow": 300})
    desk.ask(50, all=3)
    time.sleep(0.4)
    a.tell({"menu": [item(1, "Now", [item(5, "Other")])]})
    desk.ask(50, all=4)
    got, more = desk.until(lambda l: "all" in l), [l for l in desk.rest(1.5) if "all" in l]
    a.tell({"slow": 0, "menu": MENU, "isSaid": True})
    desk.rest(0.5), a.calls()
    report(got["all"] == 4 and titles(got) == ["Now"] and more == [], "the-last-that-is-asked-for", f"{got}, {more}")


def too_much(desk, a, twin):
    desk.rest(), a.calls()
    start = time.monotonic()
    a.tell({"signals": 1000, "isPaced": True})
    took = time.monotonic() - start
    a.tell({"signals": 3000})
    a.tell({"menu": [item(1, "After")], "isSaid": True})
    got = desk.until(lambda l: titles(l) == ["After"], 4)
    calls = a.calls(1.5)
    report(got is not None and took > 0.9 and 0 < len(calls) <= 3 * (took + 2), "a-flood", f"{got}, read {len(calls)} times in {took:.1f} s and after")

    # A picture that nobody asked for, just under the longest answer: passed over, at the cost of its bytes.
    def peak():
        with open(f"/proc/{desk.proc.pid}/status") as f:
            return next(int(l.split()[1]) for l in f if l.startswith("VmHWM"))

    before = peak()
    a.tell({"menu": [item(1, "Pictured", **{"icon-data": [7, 1_000_000]})], "isSaid": True})
    got = desk.until(lambda l: titles(l) == ["Pictured"], 4)
    more = peak() - before
    report(got is not None and more < 6 * 1024, "a-picture-is-passed-over", f"{more} kB more at the peak, over {before}")
    a.tell({"menu": [item(1, "x" * 2_000_000)], "isSaid": True})
    got = desk.top(50, 4)
    report(state_of(got) == "none", "too-long-an-answer", str(got)[:200])
    a.tell({"menu": [item(i, "x") for i in range(1, 2501)], "isSaid": True})
    got = desk.top(50, 4)
    desk.ask(50, all=90)
    whole = desk.until(lambda l: l.get("all") == 90)
    report((len(titles(got)), len(titles(whole))) == (64, 2000), "too-many-items", f"{len(titles(got))} titles, {len(titles(whole))} in the whole menu")
    a.tell({"menu": MENU})

    # An app whose menu comes after its window, and says nothing of it.
    a.calls()
    a.tell({"fails": 2})
    at = time.monotonic()
    got = desk.front(53, is_process(a), a.name)
    then = desk.top(53, 6)
    took, calls = time.monotonic() - at, a.calls()
    report(state_of(got) == "none" and titles(then) == TOP and 2 < took < 5 and [c for c in calls if c != "Event 0 closed"] == ["GetLayout 0 1"] * 3, "a-menu-that-is-late", f"{got}, {then} after {took:.1f} s, {calls}")

    # An app that does not answer, and another beside it.
    os.kill(twin.pid, signal.SIGSTOP)
    desk.rest(0.1)
    at = time.monotonic()
    got = desk.front(60, sandbox(78), twin.name)
    took = time.monotonic() - at
    report(state_of(got) == "silent" and 0.8 < took < 2.5, "a-silent-app", f"{got}, {took:.2f} s")
    desk.ask(60, all=1)
    at = time.monotonic()
    got = desk.front(61, is_process(a), a.name)
    took = time.monotonic() - at
    report(titles(got) == TOP and took < 0.5, "holds-up-nobody", f"{got}, {took:.2f} s")
    os.kill(twin.pid, signal.SIGCONT)

    # The bus itself does not answer for a while: whose menu it is is asked again.
    os.kill(bus.pid, signal.SIGSTOP)
    desk.say({"front": {"window": 62, "client": is_process(a), "menus": {"service": a.name, "path": "/menu/1"}, "isOnly": True}})
    time.sleep(1.4)
    os.kill(bus.pid, signal.SIGCONT)
    got = desk.top(62)
    report(titles(got) == TOP, "a-bus-that-is-late", got)


def what_an_app_may_answer():
    """An app's window has what the app says within bounds, and no more: the rest of the desktop goes on."""
    relay = Relay(bus, "bounds")
    desk = Program(on=relay)
    a, b, boxed, bare = App(MENU), App([item(1, "Other")]), App(MENU), App(MENU)
    put_in(91, boxed), put_in(92, bare, facts=False)

    # A window of a program in no sandbox is not a sandboxed connection's, whatever its number, and neither is one
    # that is in an instance's control group and cannot be confirmed to be in one.
    got = desk.front(300, is_process(boxed), boxed.name), desk.front(301, is_process(bare), bare.name)
    calls = boxed.calls(), bare.calls()
    report([state_of(g) for g in got] == ["none"] * 2 and calls == ([], []), "whose-a-connection-is", f"{got}, {calls}")

    # Names that are not the one in front's come and go.
    desk.front(302, is_process(a), a.name)
    desk.rest()
    b.tell({"flaps": 300, "name": "org.example.Flap"})
    time.sleep(0.5)
    heard = bytes(relay.said).count(b"org.example.Flap")
    report(heard == 0, "only-the-watched-name-is-heard", f"{heard} times")

    # What was read is closed as another window comes to the front.
    a.calls()
    desk.front(303, is_process(b), b.name)
    calls = a.calls()
    report(calls == ["Event 0 closed"], "a-menu-that-is-left-is-closed", calls)

    # What is passed over still comes through the one connection, before what is asked for after it: the
    # checks wait for the whole of it to have come through.
    def passed_over(before):
        end, length = time.monotonic() + 60, len(relay.said)
        while time.monotonic() < end:
            time.sleep(1)
            if len(relay.said) >= before + 70_000_000 and len(relay.said) == length:
                return
            length = len(relay.said)

    # Far longer than is looked at.
    huge = App([item(1, "Small")])
    huge.tell({"menu": [item(1, "x" * 70_000_000)]})
    before = len(relay.said)
    got = desk.front(304, is_process(huge), huge.name)
    passed_over(before)
    alive = desk.proc.poll() is None
    then = desk.front(305, is_process(a), a.name) if alive else None
    report(alive and state_of(got) in ("none", "silent") and titles(then) == TOP, "an-answer-of-any-length",
           f"ended with {desk.proc.poll()}, {str(got)[:100]}, {then}")
    huge.end()
    if not alive:
        desk = Program(on=relay)
        desk.front(305, is_process(a), a.name)
    before = len(relay.said)
    a.tell({"bigSignal": 70_000_000})
    passed_over(before)
    alive = desk.proc.poll() is None
    then = None
    if alive:
        a.tell({"menu": [item(1, "Still")], "isSaid": True})
        then = desk.until(lambda l: titles(l) == ["Still"])
    report(alive and then is not None, "a-signal-of-any-length", f"ended with {desk.proc.poll()}, {then}")
    if not alive:
        desk = Program(on=relay)
    a.tell({"menu": MENU})

    # The bar's titles: fewer and shorter than a menu's rows.
    a.tell({"menu": [item(i, '"' * 255) for i in range(1, 65)]})
    got = desk.front(306, is_process(a), a.name)
    size = len(json.dumps((got or {}).get("items", []), separators=(",", ":")).encode())
    report(state_of(got) == "ready" and 0 < len(titles(got)) < 64 and size <= 32 << 10, "the-bars-titles-are-short", f"{len(titles(got))} titles, {size} bytes")

    # Titles that change without end are told less and less often, and the last ones still come.
    a.tell({"menu": [item(1, "Start")]})
    desk.front(307, is_process(a), a.name)
    desk.rest()
    start, n, told = time.monotonic(), 0, []
    while time.monotonic() - start < 12:
        n += 1
        a.tell({"menu": [item(1, f"T{n}")], "isSaid": True})
        while (line := desk.line(0.1)) is not None:
            told.append(titles(line)[0])
    last = desk.until(lambda l: titles(l) == [f"T{n}"], 6)
    report(len(told) <= 20 and (last is not None or told[-1] == f"T{n}"), "titles-without-end-are-told-less-often", f"{len(told)} in 12 s of {n}, then {last}")
    desk.end()
    for app in (a, b, boxed, bare):
        app.end()


def the_registrar(desk, a, b, boxed):
    got = a.tell({"register": [1, "/menu/1"]})
    report(got == ["refused"], "no-registrar-before-it-is-wanted", got)
    desk.say({"own": True})
    got = desk.until(lambda l: "registrar" in l), b.tell({"take": REGISTRAR})
    report(got == ({"registrar": "owned"}, ["refused"]), "the-name-is-kept", got)
    got = desk.front(70, is_process(a))
    report(state_of(got) == "none", "a-window-that-names-no-menu", got)
    said = a.tell({"register": [1, "/menu/1"]})
    got = desk.top(70)
    report(said == ["done"] and titles(got) == TOP, "a-registered-menu", got)
    got = [b.tell({"unregister": 1}), b.tell({"ask": "GetMenus"}), b.tell({"ask": "GetMenuForWindow"}), a.tell({"ask": "GetMenus"})]
    after = [l for l in desk.rest() if "registered" not in l]
    report(got == [["done"], ["refused"], ["refused"], ["refused"]] and after == [], "nobody-reads-or-touches-anothers", f"{got}, {after}")
    # The number that came with it says nothing of the window: one of several is not known.
    got = desk.front(75, is_process(a), is_only=False)
    then = desk.front(75, is_process(a))
    report(state_of(got) == "none" and titles(then) == TOP, "of-a-program-with-several-windows", f"{got}, {then}")
    # Taken back, and pressed at that moment.
    desk.rest(0.1), a.calls()
    before = desk.binding[75]
    a.tell({"unregister": 1})
    desk.ask(75, before, press=5)
    got, calls = desk.rest(), a.calls()
    report([l["state"] for l in got if "state" in l] == ["none", "refused"] and calls == ["Event 0 closed"], "taken-back", f"{got}, {calls}")
    a.tell({"register": [1, "/menu/1"]})
    got = desk.front(71, is_process(b))
    report(state_of(got) == "none", "another-programs-registered-menu", got)
    boxed.tell({"register": [1, "/menu/1"]})
    got = desk.front(72, sandbox(77)), desk.front(73, sandbox(78))
    report(titles(got[0]) == TOP and state_of(got[1]) == "none", "a-sandboxed-apps-registered-menu", got)
    # A second window with a menu of its own, as Electron's: nothing says which menu is whose. So there is none for either
    # window and no press reaches the first one's, until the second has gone.
    top = desk.front(74, is_process(a))
    first = desk.binding[74]
    a.tell({"register": [2, "/menu/2"]})
    got = [desk.top(74), desk.front(76, is_process(a), is_only=False), desk.front(74, is_process(a), is_only=False)]
    desk.rest(0.1), a.calls()
    for window, binding in ((74, first), (74, None), (76, None)):
        desk.ask(window, binding, press=5)
    said, calls = [l.get("state") for l in desk.rest()], a.calls()
    a.tell({"unregister": 2})
    back = desk.front(74, is_process(a))
    a.calls()
    desk.ask(74, press=5)
    is_so = titles(top) == TOP and [state_of(l) for l in got] == ["none"] * 3 and said == ["refused"] * 3 and calls == []
    then = a.calls()
    report(is_so and titles(back) == TOP and then == ["Event 5 clicked"], "several-of-one-program", f"{got}, {said}, {calls}, {back}, {then}")
    # What a program sends in one go counts in its order.
    said = b.tell({"burst": [[1, "/menu/1"], [1], [1, "/menu/2"], [2, "/menu/1"], [2], [3], [3, "/menu/1"], [1, "/menu/1"], [1, "/menu/2"], [3]] * 3})
    is_so = desk.keeps({a.name: {1: "/menu/1"}, b.name: {1: "/menu/2"}, boxed.name: {1: "/menu/1"}})
    b.tell({"unregister": 1})
    report(said == ["done"] * 30 and is_so, "in-their-order", f"{said.count('done')} done, {desk.table}")


def what_one_app_may_take(desk, a, b, boxed):
    said = [b.tell({"register": [window, "/menu/1"]})[0] for window in range(100, 140)]
    said += b.tell({"register": [100, "/menu/2"]}) + b.tell({"register": [100, "/" + "x" * 300]})
    report(said == ["done"] * 32 + ["refused"] * 8 + ["done", "refused"], "the-menus-of-a-connection", said)
    # From many connections, while another registers.
    late = App([item(1, "Late")])
    b.say({"register": [1, "/menu/1"], "connections": 300})
    at = time.monotonic()
    good = late.tell({"register": [1, "/menu/1"]})
    took = time.monotonic() - at
    said = b.told()
    is_so = desk.until(lambda l: desk.table.get(late.name) == {1: "/menu/1"}) is not None
    after = App([item(1, "After")])
    last = after.tell({"register": [1, "/menu/1"]})
    report(said == ["done"] * 7 + ["refused"] * 293 and good == last == ["done"] and took < 2 and is_so, "the-menus-of-a-program",
           f"{said.count('done')} of {len(said)}, the others {good} after {took:.2f} s and {last}")
    # One that found no room has it as soon as there is some.
    said = b.tell({"register": [1, "/menu/1"], "on": 20})
    b.tell({"drop": 0})
    time.sleep(0.2)
    said += b.tell({"register": [1, "/menu/1"], "on": 20}) + b.tell({"register": [1, "/menu/1"], "on": 21})
    b.tell({"unregister": 1, "on": 20})
    said += b.tell({"register": [1, "/menu/1"], "on": 21})
    report(said == ["refused", "done", "refused", "done"], "a-place-that-comes-free", said)
    late.end(), after.end()


def one_at_a_time(desk, a, b, boxed):
    """What a caller has to do to have another refused, or something kept that is no more. `b` is one program."""
    desk.rest(1.3)
    before = dict(desk.table)
    # Connections that register and go at once.
    c = App([item(1, "First")])
    c.tell({"register": [1, "/menu/1"]})
    desk.unknown.clear()
    c.tell({"comeAndGo": 50})
    is_so = desk.keeps(before | {c.name: {1: "/menu/1"}}, 10)
    desk.rest(1.3)
    # (The shell hears of one only if it was told that it has a menu.)
    report(is_so and desk.table == before | {c.name: {1: "/menu/1"}} and not desk.unknown, "gone-before-its-answer",
           f"{[n for n in desk.table if n not in before]}, said to be gone and never told of: {len(desk.unknown)}")
    # One of its two connections goes: which menu is its window's is known again.
    got = desk.front(91, is_process(c))
    c.tell({"register": [1, "/menu/2"], "connections": 1})
    several = desk.top(91)
    c.tell({"drop": 0})
    back = desk.top(91)
    report([titles(got), state_of(several), titles(back)] == [["First"], "none", ["First"]], "one-of-two-that-goes", f"{got}, {several}, {back}")
    # A connection that has as many as it may gives one back, all in one go.
    said = c.tell({"burst": [[window, "/menu/1"] for window in range(32)] + [[3], [40, "/menu/1"], [41, "/menu/1"]], "isNew": True})
    report(said == ["done"] * 34 + ["refused"], "given-back-in-its-turn", said)
    # Each call is answered.
    said = c.tell({"burst": [[1, "/menu/1"], [2, "/" + "x" * 300]], "times": 150})
    report(said == ["done", "refused"] * 150, "each-is-answered", {word: said.count(word) for word in set(said)})
    # Beside a program that has some calls waiting, the menu in front is read and another's call is answered in time.
    late = App([item(1, "Late")])
    c.say({"burst": [[1, "/menu/1"]], "times": 100})
    at = time.monotonic()
    late.say({"register": [1, "/menu/1"]})
    got = desk.front(92, is_process(a), a.name)
    said, took = late.told(), time.monotonic() - at
    report(titles(got) == TOP and said == ["done"] and took < 2, "answered-in-time", f"{got}, {said} after {took:.2f} s")
    c.told(), late.end(), c.end()
    # Files that come with a call, which nobody asked for.
    files = lambda: len(os.listdir(f"/proc/{desk.proc.pid}/fd"))
    at_rest, most = files(), 0
    senders = [connection(bus) for _ in range(40)]
    with open(os.devnull) as null:
        sent = Gio.UnixFDList()
        for _ in range(16):
            sent.append(null.fileno())
    for window in range(30):
        for sender in senders:
            call = Gio.DBusMessage.new_method_call(REGISTRAR, "/com/canonical/AppMenu/Registrar", REGISTRAR, "RegisterWindow")
            call.set_body(GLib.Variant("(uo)", (window, "/menu/1")))
            call.set_unix_fd_list(sent)
            call.set_flags(Gio.DBusMessageFlags.NO_REPLY_EXPECTED)
            sender.send_message(call, Gio.DBusSendMessageFlags.NONE)
        most = max(most, files())
    until = time.monotonic() + 3
    while time.monotonic() < until:
        most = max(most, files())
    good = boxed.tell({"register": [4, "/menu/2"]})
    report(most <= at_rest + 100 and good == ["done"], "files-with-a-call", f"{at_rest} at rest, {most} at most, another {good}")
    [sender.close_sync(None) for sender in senders]
    desk.rest(1.3)


def the_bus_says_nothing(on, c):
    """Whose a connection is the bus does not say for a while: one that the shell kept, and one that calls now."""
    relay = Relay(on, "relay")
    desk, more, back, gone, new = Program(relay), *(App([item(1, name)], on) for name in ("More", "Back", "Gone", "New"))
    relay.hears_nothing(0)
    two = {1: "/menu/1", 2: "/menu/2"}
    for name in (more.name, back.name, gone.name, ":1.99999"):
        desk.keep(name, two)
    desk.keep(c.name, {1: "/menu/1"})
    at = time.monotonic()
    desk.say({"own": True})
    owned = desk.until(lambda l: "registrar" in l), time.monotonic() - at
    report(owned[0] == {"registrar": "owned"} and owned[1] < 3, "a-name-while-the-bus-says-nothing", owned)
    said = [more.tell({"register": [3, "/menu/1"]}), back.tell({"unregister": 1}), new.tell({"register": [1, "/menu/1"]})]
    gone.end()
    is_front = desk.front(1, is_process(c)), desk.front(2, is_process(new))
    desk.rest(1.3)
    table = lambda name: desk.table.get(name)
    report(said[0] == ["done"] and table(more.name) == two | {3: "/menu/1"}, "kept-and-one-more", table(more.name))
    report(said[1] == ["done"] and table(back.name) == {2: "/menu/2"}, "kept-and-taken-back", table(back.name))
    report(table(gone.name) is None, "kept-and-gone", table(gone.name))
    report(table(":1.99999") == two and table(c.name) == {1: "/menu/1"}, "kept-while-the-bus-says-nothing", desk.table)
    report(said[2] == ["done"] and table(new.name) == {1: "/menu/1"} and [state_of(top) for top in is_front] == ["none"] * 2, "new-while-the-bus-says-nothing", f"{said[2]}, {is_front}")
    # It answers again, and is asked again.
    relay.go_on()
    top, front = desk.top(2, 20), desk.front(1, is_process(c))
    desk.rest(1.3)
    report(titles(top) == ["New"] and titles(front) == ["Heard"] and table(":1.99999") is None and len(desk.table) == 4,
           "known-later", f"{top}, {front}, {desk.table}")
    desk.end(), more.end(), back.end(), new.end()


def a_name_that_is_late(on):
    """The bus hears late that the registrar's name is wanted: nobody else has it, and it is asked for again."""
    relay = Relay(on, "late")
    desk = Program(relay)
    relay.is_not_heard(1, b"RequestName")
    desk.say({"own": True})
    early = desk.rest(1.5)
    relay.go_on()
    late = desk.until(lambda l: "registrar" in l)
    report(early == [] and late == {"registrar": "owned"}, "a-name-that-is-late", f"{early}, {late}")
    desk.end()


def icons_reader(app, on=None):
    """A reader of one menu, as itself the one that the person opened (kit_system::menus, Begins::Open), and its next value."""
    reader = Lines([os.path.join(target, "kit-system-fake-menu-reader"), app.name, "/menu/1"], (on or bus).env)
    return reader, lambda timeout=5: (json.loads(reader.next(timeout) or "{}")).get("value")


OPENED = ["AboutToShow 0", "Event 0 opened", "GetLayout 0 6"]


def an_icons_menu():
    """Read whole, and the app is told."""
    late = [item(1, "Late", [item(2, "Inner", [item(3, "Deep")])]), item(4, "Quit")]
    a = App([item(1, "Early")])
    a.tell({"atOpened": late})
    a.calls()
    reader, value = icons_reader(a)
    whole = lambda value: [(i["title"], whole({"items": i["items"]}) if "items" in i else None) for i in (value or {}).get("items", [])]
    got, calls = value(), a.calls()
    report(got and got["nth"] == 1 and got["state"] == "ready" and whole(got) == [("Late", [("Inner", [("Deep", None)])]), ("Quit", None)]
           and calls == OPENED, "a-menu-that-begins-open", f"{got}, {calls}")
    a.tell({"menu": [item(1, "Other", [item(2, "Inside")])], "isSaid": True})
    got, calls = value(), a.calls()
    report(whole(got) == [("Other", [("Inside", None)])] and set(calls) == {"GetLayout 0 6"}, "it-is-read-whole-again", f"{got}, {calls}")
    reader.say({"press": 2})
    pressed = a.calls()
    # It cannot be read for once: it is closed then, and opened again a moment later, however often it says that it changed.
    a.tell({"fails": 1, "signals": 1})
    states = [(value() or {}).get("state")]
    for _ in range(8):
        a.tell({"signals": 1})
        time.sleep(0.05)
    soon = a.calls(0.05)
    states.append((value() or {}).get("state"))
    calls = a.calls()
    report(states == ["none", "ready"] and soon == ["GetLayout 0 6", "Event 0 closed"] and calls[:3] == OPENED and set(calls[3:]) <= {"GetLayout 0 6"},
           "it-is-opened-again", f"{states}, {soon}, {calls}")
    reader.say({"ends": True})
    calls = a.calls()
    a.tell({"menu": [item(1, "Unheard")], "isSaid": True})
    after = value(0.5), a.calls()
    report(pressed == ["Event 2 clicked"] and calls == ["Event 0 closed"] and after == (None, []), "it-is-closed-at-its-end", f"{pressed}, {calls}, {after}")

    # Changed over and over, it is read now and then: the first change at once, and the last one in the end. (One more for a
    # change that came while a reading was waited for: it is in that one, and is read again.)
    reader.say({"begins": True})
    value()
    time.sleep(0.4)
    a.calls(0.05)
    start = time.monotonic()
    a.tell({"menu": [item(1, "Change")], "isSaid": True})
    first, at = value(), time.monotonic() - start
    for i in range(24):
        a.tell({"menu": [item(1, f"Change {i}")], "isSaid": True})
        time.sleep(0.06)
    took, last = time.monotonic() - start, None
    while (more := value(0.6)) is not None:
        last = more
    readings = len(a.calls())
    report(titles(first) == ["Change"] and at < 0.2 and titles(last) == ["Change 23"] and readings <= took / 0.25 + 3, "it-is-read-now-and-then",
           f"after {at:.2f} s, {readings} readings in {took:.1f} s, {last}")
    reader.say({"ends": True})
    a.calls()

    # Closed before it was read, and while it is: nothing more is asked, and it is closed at once if it was opened.
    reader.say({"begins": True, "ends": True})
    before = a.calls()
    a.tell({"slow": 500})
    reader.say({"begins": True})
    time.sleep(0.1)
    reader.say({"ends": True})
    at_first = a.calls(0.8)
    reader.say({"begins": True})
    time.sleep(0.7)
    reader.say({"ends": True})
    within = a.calls(0.15)
    report(before == [] and at_first == ["AboutToShow 0"] and within == [*OPENED, "Event 0 closed"], "closed-while-it-is-read", f"{before}, {at_first}, {within}")
    # Closed and opened again before a slow app has answered: it is not told of the first one's end after the second's beginning.
    a.tell({"slow": 400}), a.calls(0.6)
    reader.say({"begins": True})
    time.sleep(0.1)
    reader.say({"ends": True})
    time.sleep(0.2)
    reader.say({"begins": True})
    got, events = value(), [call for call in a.calls(1) if call.startswith("Event")]
    report(state_of(got) == "ready" and events == ["Event 0 opened"], "closed-and-opened-again", f"{got}, {events}")
    reader.say({"ends": True})

    # What is in it: some of it filled as it opens, and some deeper than menus go.
    deep = [item(1, "A", [item(2, "B", [item(3, "C", [item(4, "D", [item(5, "E", [item(6, "F")])], isLazy=True)])])]), item(7, "Empty", [item(8, "Filled")], isLazy=True)]
    a.tell({"slow": 0, "menu": deep}), a.calls()
    reader.say({"begins": True, "all": 1})
    got, calls = value(), a.calls()
    reader.say({"all": 2})
    everything, filling = value(), a.calls()
    report("all" not in got and calls == OPENED and everything.get("all") == 2 and titles(everything["items"][1]) == ["Filled"]
           and "AboutToShow 7" in filling and not any(call.startswith("Event") for call in filling), "the-whole-of-one-that-is-open", f"{got}, {calls}, {everything}, {filling}")
    a.tell({"menu": deep, "isSaid": True}), value(0.6), a.calls()
    reader.say({"open": 0})
    top = value(0.4), a.calls()
    reader.say({"open": 77})
    unknown = value(), a.calls()
    reader.say({"open": 4})
    got, calls = value(), a.calls()
    report(top == (None, []) and state_of(unknown[0]) == "none" and unknown[1] == [], "only-what-is-in-it-is-opened", f"{top}, {unknown}")
    report(got["menu"] == 4 and got["items"] == [{"id": 5, "title": "E", "isDisabled": True}] and calls == ["AboutToShow 4", "Event 4 opened", "GetLayout 4 2"],
           "a-menu-as-deep-as-they-go", f"{got}, {calls}")
    reader.end(), a.end()


def a_send_that_is_held_up():
    """What the app is told of a menu is sent to its end, whatever the person does while the bus takes nothing."""
    a, relay = App([item(1, "Menu", [item(2, "Plain")])]), Relay(bus, "held")
    reader, value = icons_reader(a, relay)

    def held(before, answer, then):
        """The app is asked, and before it has answered nothing more goes out; `then` is said once it has."""
        a.tell({"slow": 500}), a.calls(0.1)
        before()
        time.sleep(0.2)
        relay.is_not_heard(0, b"/clog")
        reader.say({"clog": 10})
        time.sleep(0.6)
        reader.say(then)
        time.sleep(0.2)
        a.tell({"slow": 0, **answer})
        relay.go_on()
        return a.calls(1.6)

    value()
    calls = held(lambda: reader.say({"open": 1}), {}, {"close": 1})
    report(calls == ["AboutToShow 1", "Event 1 opened", "Event 1 closed"], "held-up-as-a-menu-opens", calls)
    time.sleep(0.3)
    calls = held(lambda: a.tell({"fails": 1, "signals": 1}), {}, {"open": 1})
    report(calls == ["GetLayout 0 6", "Event 0 closed", *OPENED], "held-up-as-it-is-closed", calls)
    reader.say({"ends": True})
    a.calls()
    calls = held(lambda: reader.say({"begins": True}), {}, {"ends": True})
    report(calls == ["AboutToShow 0", "Event 0 opened", "Event 0 closed"], "held-up-as-it-opens", calls)
    reader.end(), a.end()


def a_menu_that_never_comes():
    """It is given up after the pauses, and changes have it tried again now and then only. Beside the others: it takes 25 s."""
    a = App([item(1, "At last")])
    a.tell({"fails": 5})
    start, (reader, value) = time.monotonic(), icons_reader(a)
    until = lambda seconds: time.sleep(max(0, start + seconds - time.monotonic()))
    until(16)
    before = a.calls()
    for _ in range(10):
        a.tell({"signals": 1})
        time.sleep(0.1)
    after, got = a.calls(), [value(0.1) for _ in range(2)]
    until(24.5)
    calls, last = a.calls(), value()
    report(before == [*OPENED, "Event 0 closed"] * 5 and after == [] and state_of(got[0]) == "none" and got[1] is None and calls[:3] == OPENED and titles(last) == ["At last"],
           "a-menu-that-never-comes", f"{before}, {after}, {got}, {calls}, {last}")
    reader.end(), a.end()


def the_readers_name(desk, b):
    got = b.tell({"calls": READER}), b.tell({"take": READER})
    report(got == ([DENIED] * 3, ["refused"]), "the-reader-answers-nobody", got)


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text)


def declared(title, *rows):
    return json.dumps({"version": 1, "menus": [{"title": {"en": title}, "items": list(rows)}]})


def bound_again_before_an_answer(desk, relay, a, client):
    """What comes between an app's own menus and the reading of them under another name, each made to come there."""
    front = lambda service: desk.say({"front": {"window": 120, "client": client, "title": "t", "isOnly": True, "menus": {"service": service, "path": "/menu/1"}}})
    told = lambda lines: [titles(l) if state_of(l) == "ready" else state_of(l) for l in lines if is_top(l, 120)]
    desk.front(120, client, a.name)
    before = titles(desk.top(120))
    desk.rest()
    # The bus's word of the new name comes after the compositor's, when the reading under it has begun: what the bus says
    # waits until the program has asked it who has the name.
    relay.hears_nothing(0)
    took = a.tell({"take": "org.example.Late"})
    relay.is_not_heard(0, b"GetNameOwner")
    front("org.example.Late")
    end = time.monotonic() + 5
    while (asked := not relay.gates[~0].is_set()) is False and time.monotonic() < end:
        time.sleep(0.01)
    relay.go_on()
    lines = desk.rest(1.0)
    report((before, took, asked, told(lines)) == (TOP, ["took"], True, [TOP]), "its-own-stay-when-the-bus-is-late-with-the-name", f"{before}, {took}, {asked}, {lines}")
    # Bound again twice before the app has answered once.
    a.tell({"slow": 500})
    front(a.name), front("org.example.Late")
    lines = desk.rest(1.5)
    report(told(lines) == [TOP], "its-own-stay-when-bound-again-twice", lines)
    a.tell({"slow": 0, "release": "org.example.Late"})


def bound_again_by_the_registrar(files, app_id):
    """The same for a menu that is registered, and registered anew at another path. On a bus of its own, for its registrar."""
    on = Bus("registered")
    a, desk = App(MENU, on), Program(on)
    put_in(82, a, app_id, files=files)
    desk.say({"own": True})
    owned = desk.until(lambda l: "registrar" in l)
    first = titles(desk.front(121, sandbox(82, app_id)))
    said = a.tell({"register": [121, "/menu/1"]})
    then = titles(desk.top(121))
    desk.rest()
    said += a.tell({"register": [121, "/menu/2"]})
    again = [titles(l) for l in desk.rest(1.0) if is_top(l, 121)]
    said += a.tell({"unregister": 121})
    gone = titles(desk.top(121))
    report((owned, said, first, then, again, gone) == ({"registrar": "owned"}, ["done"] * 3, ["Declared"], TOP, [TOP], ["Declared"]),
           "its-own-stay-when-registered-anew", f"{owned}, {said}, {first}, {then}, {again}, {gone}")
    desk.end(), a.end()
    os.kill(on.pid, signal.SIGTERM)


def declared_menus():
    """A stand-in instance whose package declares menus (T2542)."""
    app_id, build = "org.example.Declared", os.path.join(state, "build")
    files, image = os.path.join(build, "files"), os.path.join(state, "image")
    file = os.path.join(files, PACKAGE_FILE)
    entry = os.path.join(build, "export/share/applications", app_id + ".desktop")
    open_row = {"title": {"en": "Open"}, "shortcut": ["Control", "O"]}
    action = lambda name: {"title": {"en": name}, "action": name}
    text = declared("Declared", open_row, action("new-window"), action("missing"))
    write(file, text)
    write(entry, "[Desktop Entry]\nName=Stand-in\nActions=new-window;\n[Desktop Action new-window]\nExec=true\n")
    a, other = App([]), App(MENU)
    put_in(81, a, app_id, files=files)
    relay = Relay(bus, "declared")
    desk, client = Program(on=relay), sandbox(81, app_id)

    got = desk.front(101, client)
    desk.ask(101, open=1)
    one = desk.until(lambda l: l.get("menu") == 1)
    desk.ask(101, all=7)
    whole = desk.until(lambda l: l.get("all") == 7)
    rows = [(r["title"], r.get("shortcut"), r.get("isDisabled")) for r in (one or {}).get("items", [])]
    desk.ask(101, press=2)
    refused = desk.until(lambda l: "press" in l)
    report(titles(got) == ["Declared"] and got["items"][0] == {"id": 1, "title": "Declared", "isMenu": True}
           and rows == [("Open", ["Control", "O"], None), ("new-window", None, True)] and whole["items"][0]["items"] == one["items"]
           and [r.get("isChord") for r in one["items"]] == [True, None]
           and state_of(refused) == "refused" and a.calls() == [], "declared-for-an-app-with-none", f"{got}, {one}, {whole}, {refused}")

    # The window becomes a dialog, and then one whose key no layout gives: the same menus, the row gray.
    for n, more, is_gray in ((8, {"isDialog": True}, True), (9, {"noKeys": ["O"]}, True), (10, {"noKeys": ["P"]}, None)):
        desk.say({"front": {"window": 101, "client": client, "title": "t", "isOnly": True, **more}})
        desk.ask(101, open=1)
        one = desk.until(lambda l: l.get("menu") == 1)
        desk.ask(101, all=n)
        whole = desk.until(lambda l: l.get("all") == n)
        got = [(one or {}).get("items", [{}])[0].get("isDisabled"), (whole or {}).get("items", [{"items": [{}]}])[0]["items"][0].get("isDisabled")]
        report(got == [is_gray, is_gray], f"declared-gray-{n}", f"{more}: {got}, {one}, {whole}")
        desk.ask(101, close=1)

    # It names a menu that has nothing yet: the declared ones, until a reading has a menu and none of theirs is open.
    got = desk.front(102, client, a.name)
    early, declared_at = desk.rest(), desk.binding[102]
    desk.ask(102, open=1)
    desk.until(lambda l: l.get("menu") == 1)
    a.calls()
    a.tell({"menu": MENU, "isSaid": True})
    while_open, calls = desk.rest(1.2), a.calls()
    desk.ask(102, close=1)
    then = desk.top(102)
    report(titles(got) == ["Declared"] and early == [] and while_open == [] and "GetLayout 0 1" in calls,
           "declared-until-the-apps-own", f"{got}, {early}, {while_open}, {calls}")
    report(titles(then) == TOP and then["binding"] > declared_at, "its-own-take-over-whole", f"{then} after {declared_at}")
    desk.ask(102, declared_at, press=2)
    stale = desk.until(lambda l: "press" in l)
    calls = a.calls()
    report(state_of(stale) == "refused" and not [c for c in calls if c.startswith("Event")], "a-press-of-the-declared-after", f"{stale}, {calls}")

    got = desk.front(103, client, a.name)
    then = desk.top(103)
    later = desk.rest()
    report((titles(got), titles(then), later) == (["Declared"], TOP, []), "its-own-are-never-mixed", f"{got}, {then}, {later}")

    # Bound again while its own are shown: they stay until the new reading answers; the declared ones if it has none.
    a.tell({"take": "org.example.Again"})
    again = desk.front(103, client, "org.example.Again")
    later = desk.rest()
    gone = desk.front(103, client, other.name)
    report((titles(again), later, titles(gone)) == (TOP, [], ["Declared"]), "its-own-stay-when-bound-again", f"{again}, {later}, {gone}")

    bound_again_before_an_answer(desk, relay, a, client)
    bound_again_by_the_registrar(files, app_id)

    a.tell({"slow": 1500})
    got = desk.front(104, client, a.name)
    then = desk.top(104)
    report(titles(got) == ["Declared"] and state_of(then) == "silent", "its-own-that-does-not-answer", f"{got}, {then}")
    a.tell({"slow": 0})

    other.calls()
    got = desk.front(105, client, other.name)
    later = desk.rest()
    desk.ask(105, press=2)
    refused = desk.until(lambda l: "press" in l)
    calls = other.calls()
    report(titles(got) == ["Declared"] and later == [] and state_of(refused) == "refused" and calls == [],
           "another-programs-menu-is-not-the-apps", f"{got}, {later}, {refused}, {calls}")

    # The image's file, for a package with none; the package's wins; what is there as a window comes to the front.
    write(os.path.join(image, app_id + ".json"), declared("Image", open_row))
    seen = [titles(desk.front(106, client))]
    write(file, declared("Changed", open_row))
    seen.append(titles(desk.front(107, client)))
    os.remove(file)
    seen.append(titles(desk.front(108, client)))
    os.remove(os.path.join(image, app_id + ".json"))
    last = desk.front(109, client)
    report(seen == [["Declared"], ["Changed"], ["Image"]] and state_of(last) == "none", "the-package-then-the-image", f"{seen}, {last}")

    write(file, declared("Xylophone", {"title": {"en": "Xylophone"}}))
    before = os.path.getsize(log)
    got = [desk.front(110, client), desk.front(111, client)]
    with open(log) as f:
        f.seek(before)
        said = f.read().splitlines()
    report([state_of(g) for g in got] == ["none"] * 2
           and said == [f"rouge-menus: {app_id}: {PACKAGE_FILE}: a command has exactly one of `shortcut` and `action`: left out"],
           "a-broken-file-is-left-out", f"{got}, {said}")
    write(os.path.join(image, app_id + ".json"), "[]")
    os.remove(file)
    before = os.path.getsize(log)
    desk.front(112, client)
    with open(log) as f:
        f.seek(before)
        said = f.read().splitlines()
    report(said == [f"rouge-menus: {app_id}: {os.path.join(image, app_id + '.json')}: the file is an object: left out"],
           "a-broken-image-file-is-named", said)
    os.remove(os.path.join(image, app_id + ".json"))

    # The longest a file can make a line: every row there can be, of the longest titles in signs of four bytes.
    wide = {"title": {"en": "\U0001F600" * 64}, "shortcut": ["F1"]}
    full = json.dumps({"version": 1, "menus": [{"title": {"en": "Full"}, "items": [wide] * 200}]}, ensure_ascii=False, separators=(",", ":"))
    write(file, full)
    with open(os.path.join(os.path.dirname(__file__), "..", "..", "..", "kit", "packages", "system", "src", "family.ts")) as f:
        most = 1 << int(f.read().split("const MAX_LINE = 1 << ")[1].split(";")[0])
    desk.front(113, client)
    desk.ask(113, all=12)
    whole = desk.until(lambda l: l.get("all") == 12)
    length = len(json.dumps(whole, ensure_ascii=False, separators=(",", ":")).encode())
    rows = len((whole or {}).get("items", [{"items": []}])[0]["items"])
    report(55000 < len(full.encode()) <= 65536 and rows == 200 and length < most, "the-longest-file-fits-a-line",
           f"a file of {len(full.encode())} bytes, {rows} rows, a line of {length} of {most}")
    desk.end(), a.end(), other.end()

    def check(*args):
        env = {name: value for name, value in bus.env.items() if name != "DBUS_SESSION_BUS_ADDRESS"}
        done = subprocess.run([os.path.join(target, "kit-system-fake-menus"), "check", *args], env=env, capture_output=True, text=True, timeout=20)
        return done.returncode, done.stdout.splitlines()

    write(file, text)
    alone, with_entry = check(file), check(file, "--entry", entry)
    write(file, declared("Stand-in", {"isSeparator": True}, open_row))
    two = check(file, "--entry", entry)
    report(alone == (0, []) and with_entry == (1, ["menus[0].items[2]: the desktop entry has no such action"])
           and two == (1, ["menus[0]: a top menu has the app's own name", "menus[0].items[0]: a separator is first or after another one"]),
           "check-for-a-packager", f"{alone}, {with_entry}, {two}")
    code, _ = check()
    report(code == 1 and check(file + ".none")[0] == 1, "check-of-nothing", code)


try:
    bus = Bus("bus")
    desk = Program()
    report(desk.first == '{"family":"menus","protocol":1}', "the-protocol-first", desk.first)
    a, b = App(MENU), App([item(1, "Other", [item(5, "Delete everything")])])
    boxed, twin, bare = App(MENU), App([item(1, "Twin")]), App([item(1, "Bare")])
    put_in(77, boxed), put_in(78, twin), put_in(79, bare, facts=False)
    with open(f"/proc/{desk.proc.pid}/limits") as f:
        most = next(l.split()[3:5] for l in f if l.startswith("Max data size"))
    report(most == [str(64 << 20)] * 2, "a-limit-of-its-own-memory", most)
    # (It may not raise one that it was given.)
    lower = subprocess.run([os.path.join(target, "kit-system-fake-menus")], env=bus.env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=20,
                           preexec_fn=lambda: resource.setrlimit(resource.RLIMIT_DATA, (48 << 20, 48 << 20)))
    report(lower.returncode == 1 and lower.stdout == "" and "no limit of its own memory" in lower.stderr, "not-without-its-limit", lower)
    the_readers_name(desk, b)
    whose_menu(desk, a, b, boxed, twin, bare)
    a_press(desk, a)
    an_open_menu(desk, a, b, twin)
    how_often_and_how_much(desk, a)
    filled_as_it_opens(desk, a)
    the_whole_menu(desk, a)
    an_app_that_is_slow(desk, a)
    too_much(desk, a, twin)
    what_an_app_may_answer()
    the_registrar(desk, a, b, boxed)

    # A program that registers without end keeps nobody out, and the shell hears of it now and then.
    desk.rest(1.3)
    start = time.monotonic()
    b.tell({"registers": 1000, "isPaced": True})
    b.tell({"registers": 3000})
    boxed.tell({"register": [4, "/menu/2"]})
    told = desk.rest(1.3)
    took = time.monotonic() - start
    report(desk.table == {a.name: {1: "/menu/1"}, b.name: {1: "/menu/2"}, boxed.name: {1: "/menu/1", 4: "/menu/2"}} and len(told) <= 2 * took and took < 8,
           "a-flood-of-registrations", f"{len(told)} lines in {took:.2f} s, at the end {desk.table}")
    b.tell({"unregister": 1})
    what_one_app_may_take(desk, a, b, boxed)
    one_at_a_time(desk, a, b, boxed)
    b.end()
    is_so = desk.keeps({a.name: {1: "/menu/1"}, boxed.name: {1: "/menu/1", 4: "/menu/2"}})
    report(is_so, "gone-with-its-app", desk.table)
    # An app's connection goes, and its window is still there.
    c = App([item(1, "Gone soon")])
    got = desk.front(90, is_process(c), c.name)
    c.end()
    after = desk.top(90)
    report(titles(got) == ["Gone soon"] and state_of(after) == "none", "a-menu-that-goes", f"{got}, {after}")

    # A program after this one is given what this one said, and nothing in it is believed unseen: also of
    # an app that registered all it may, with the longest paths.
    b = App([])
    long = "/" + "x" * 254
    for on in range(8):
        b.tell({"register": [0, long], "connections": 1})
        for window in range(1, 32):
            b.tell({"register": [window, long], "on": on})
    desk.rest(1.3)
    kept, size = desk.table, len(json.dumps(desk.table))
    code = desk.end()
    desk = Program()
    for name, menus in [*kept.items(), (":1.9999", {1: "/menu/1"})]:
        desk.keep(name, menus)
    for odd in ({"name": 5}, {"name": a.name, "menus": [None, {"window": -1}]}, None):
        desk.say({"registered": odd})
    desk.say({"own": True})
    owned = desk.until(lambda l: "registrar" in l)
    lines = desk.rest(1.3)
    got = desk.front(80, is_process(a))
    more = b.tell({"register": [40, "/menu/1"], "on": 0}) + b.tell({"register": [1, "/menu/1"], "connections": 1})
    report(code == 0 and len(kept) == 10 and size > 64 * 1024 and owned == {"registrar": "owned"} and desk.table == kept and titles(got) == TOP
           and {"registered": {"name": ":1.9999", "menus": []}} in lines and more == ["refused"] * 2,
           "kept-over-a-restart", f"exit {code}, {size} bytes of {len(kept)}, the same {desk.table == kept}, {owned}, {got}, {more}")
    b.end()

    # At rest, with a window in front whose menu is known: no line, and no wakeup of any thread.
    desk.rest(1.5)

    def switches():
        count = 0
        for task in os.listdir(f"/proc/{desk.proc.pid}/task"):
            with open(f"/proc/{desk.proc.pid}/task/{task}/status") as f:
                count += sum(int(l.split()[1]) for l in f if "ctxt_switches" in l)
        return count

    before = switches()
    line = desk.next(5)
    woke = switches() - before
    report(line is None and woke == 0, "at-rest", f"{woke} wakeups in 5 s, {line}")

    # An app that is wrong in one way and the other, without end, has a line in the log for each.
    with open(log) as f:
        before = len(f.read().splitlines())
    for i in range(200):
        desk.front(81, is_process(a), [boxed.name, ":1.9999"][i % 2])
    with open(log) as f:
        more = len(f.read().splitlines()) - before
    report(more == 2, "a-line-for-each-reason", f"{more} lines for 200 changes")

    # The window goes, and the program with its input.
    desk.front(80, is_process(a), a.name)
    with ThreadPoolExecutor() as beside:
        never = beside.submit(a_menu_that_never_comes)
        an_icons_menu()
        a_send_that_is_held_up()
        never.result()
    desk.say({"front": None})
    a.calls()
    desk.ask(80, press=5)
    calls = a.calls()
    report(calls == [], "nothing-in-front", calls)
    with open(log) as f:
        said = f.read()
    secret = [w for w in ("Secret", "File", "Recent", "Twin", "Other", "Delete", "/menu") if w in said]
    report("another program's" in said and "org.example.Boxed" in said and not secret, "the-log-says-why-and-no-title", f"{len(said)} bytes, of the apps' own: {secret}")

    declared_menus()

    # On another bus: a subscription that it refuses is made later, and the registrar is another program.
    narrow = Bus("narrow", {"max_match_rules_per_connection": 1})
    other, c = Program(narrow), App(MENU, narrow)
    got = other.front(1, is_process(c), c.name)
    c.tell({"menu": [item(1, "Unheard")], "isSaid": True})
    unheard = other.rest()
    narrow.limit({})
    os.kill(narrow.pid, signal.SIGHUP)
    then = other.top(1, 9)
    c.tell({"menu": [item(1, "Heard")], "isSaid": True})
    heard = other.top(1)
    report((titles(got), unheard, titles(then), titles(heard)) == (TOP, [], ["Unheard"], ["Heard"]), "a-subscription-that-is-late", f"{got}, {unheard}, {then}, {heard}")
    end = other.end()
    the_bus_says_nothing(narrow, c)
    a_name_that_is_late(narrow)
    # Both names are another program's.
    c.tell({"take": READER}), c.tell({"take": REGISTRAR})
    other, said = Program(narrow), ""
    for _ in range(50):
        with open(log) as f:
            said = f.read().splitlines()[-1]
        if READER in said:
            break
        time.sleep(0.1)
    report(end == 0 and READER in said, "anothers-reader", said)
    other.say({"own": True})
    got = other.until(lambda l: "registrar" in l)
    report(got == {"registrar": "taken"}, "anothers-registrar", got)
    # The bus ends, and so does the program: whoever started it starts it again.
    os.kill(narrow.pid, signal.SIGTERM)
    code = other.proc.wait(5)
    report(code == 1, "ends-with-the-bus", f"exit {code}")
    desk.front(90, is_process(a), a.name)
    desk.ask(90, open=1)
    got = desk.until(lambda l: l.get("menu") == 1)
    a.calls()
    at = time.monotonic()
    code, took, calls = desk.end(), time.monotonic() - at, a.calls()
    report(code == 0 and state_of(got) == "ready" and calls == ["Event 1 closed", "Event 0 closed"] and took < 1, "ends-with-its-input", f"exit {code} after {took:.2f} s, {calls}")
    os.kill(bus.pid, signal.SIGTERM)
finally:
    for app in list(apps):
        app.proc.kill()
print(f"menus: {failed} failed", flush=True)
sys.exit(1 if failed else 0)
