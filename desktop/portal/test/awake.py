#!/usr/bin/env python3
"""The check of what keeps the screen on (docs/screen-on.md, section 9): the built program on private
buses, with a stand-in for the compositor that has only `rouge_awake_v1`, and this check in the place
of the portal's front end. The step `through` has the real front end, and an app in a sandbox before it.

    python3 -I test/awake.py --program target/checked/rouge-portal [--only NAME] [--no-front-end]

Needs what check.py needs, and bubblewrap for the step `through`. Where the order of two things
matters, one of them is held back until the other has happened (`Between`): nothing is left to a wait.
"""
import argparse, contextlib, itertools, json, os, signal, socket, struct, subprocess, sys, tempfile, threading, time, traceback
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from check import FRONT, FRONT_ENDS, NAME, PATH, SETTINGS, Bus, Gio, GLib, check, failures, timed, until  # noqa: E402

INHIBIT, REQUEST, CHOOSER = (f"org.freedesktop.impl.portal.{name}" for name in ("Inhibit", "Request", "FileChooser"))
BUS = ("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus")
FILM, TALK, LAST = "org.example.Film", "org.example.Talk", "zz.example.Last"
SIGN_OUT, SWITCH, SUSPEND, IDLE = 1, 2, 4, 8
MANAGER = "rouge_awake_manager_v1"
WITHIN = 5.0
numbers = itertools.count(1)


class Compositor:
    """Its socket, and what is said there. It checks the words as the real one's library does."""

    def __init__(self, path, offers=True, refuses=False):
        self.path, self.offers, self.refuses, self.faults, self.highest, self.connected = path, offers, refuses, [], 0, 0
        self.reads = threading.Event()
        self.reads.set()
        self.start()

    def start(self):
        self.path.unlink(missing_ok=True)
        self.said, self.open = {}, []
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(str(self.path))
        self.listener.listen()
        threading.Thread(target=self.accept, args=(self.listener,), daemon=True).start()

    def stop(self):
        """As a crash: the socket stays there, and nobody answers."""
        for one in (self.listener, *self.open):
            with contextlib.suppress(OSError):
                one.shutdown(socket.SHUT_RDWR)
            one.close()
        until(lambda: not self.said)

    def accept(self, listener):
        with contextlib.suppress(OSError):
            while True:
                connection, _ = listener.accept()
                self.open.append(connection)
                self.connected += 1
                threading.Thread(target=self.serve, args=(connection,), daemon=True).start()

    def serve(self, connection):
        objects = {1: "display"}
        def tell(object, event, body=b""):
            connection.sendall(struct.pack("=II", object, (8 + len(body)) << 16 | event) + body)
        def text(value):
            return struct.pack("=I", len(value) + 1) + value + bytes(4 - len(value) % 4)
        def new(id, kind):
            if id in objects:
                self.faults.append(f"{id} is in use")
            self.highest = max(self.highest, id)
            objects[id] = kind
        def take(size):
            data = b""
            while len(data) < size:
                self.reads.wait()
                if not (more := connection.recv(size - len(data))):
                    raise EOFError
                data += more
            return data
        try:
            while True:
                object, second = struct.unpack("=II", take(8))
                request, body = second & 0xffff, take((second >> 16) - 8)
                kind = objects.get(object)
                if (kind, request) == ("display", 0):
                    id, = struct.unpack("=I", body)
                    new(id, "callback")
                    del objects[id]
                    tell(id, 0, bytes(4))
                    tell(1, 1, body)
                elif (kind, request) == ("display", 1):
                    id, = struct.unpack("=I", body)
                    new(id, "registry")
                    for name, interface in enumerate(["wl_compositor", "wl_shm", *([MANAGER] if self.offers else [])], 5):
                        tell(id, 0, struct.pack("=I", name) + text(interface.encode()) + struct.pack("=I", 1))
                elif (kind, request) == ("registry", 0):
                    if body[:-8] != struct.pack("=I", 7) + text(MANAGER.encode()):
                        self.faults.append(f"bound {body}")
                    new(struct.unpack("=I", body[-4:])[0], "manager")
                elif (kind, request) == ("manager", 1):
                    id, size = struct.unpack("=II", body[:8])
                    if self.refuses:
                        tell(1, 0, struct.pack("=II", object, 1) + text(b"no"))
                    new(id, "ask")
                    self.said[connection, id] = body[8:8 + size - 1].decode()
                elif (kind, request) == ("ask", 0):
                    del objects[object], self.said[connection, object]
                    tell(1, 1, struct.pack("=I", object))
                else:
                    self.faults.append(f"{kind} has no request {request}")
        except (EOFError, OSError):
            for key in [key for key in self.said if key[0] is connection]:
                del self.said[key]

    def apps(self):
        """Who asks, each as often as it was said."""
        return sorted(self.said.copy().values())


class Between:
    """Between the program and its bus: each message passes whole. One that the program sends can be
    held back, or kept from the bus, and one from the bus put in."""

    def __init__(self, bus, path):
        self.bus, self.hold, self.held, self.passes = bus, None, threading.Event(), threading.Event()
        # What a message has in it that the bus is not to get, and the numbers of those that had it.
        self.keep, self.kept = None, []
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(str(path))
        self.listener.listen()
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            self.program, _ = self.listener.accept()
            bus = socket.socket(socket.AF_UNIX)
            bus.connect(str(self.bus))
            self.lock = threading.Lock()
            threading.Thread(target=self.pump, args=(self.program, bus, True), daemon=True).start()
            threading.Thread(target=self.pump, args=(bus, self.program, False), daemon=True).start()

    def pump(self, source, to, is_program):
        data = b""
        with contextlib.suppress(OSError):
            while more := source.recv(65536):
                data += more
                while data and not self.is_message(data) and (end := data.find(b"\r\n") + 2) > 1:
                    to.sendall(data[:end])
                    data = data[end:]
                while len(data) >= 16 and self.is_message(data):
                    order = "<" if data[:1] == b"l" else ">"
                    body, fields = struct.unpack_from(order + "I", data, 4)[0], struct.unpack_from(order + "I", data, 12)[0]
                    size = 16 + (fields + 7) // 8 * 8 + body
                    if len(data) < size:
                        break
                    message, data = data[:size], data[size:]
                    if is_program and self.keep and all(words in message for words in self.keep):
                        self.kept.append(struct.unpack_from(order + "I", message, 8)[0])
                        continue
                    if is_program and self.hold and self.hold in message:
                        self.hold = None
                        self.held.set()
                        self.passes.wait()
                    if is_program:
                        to.sendall(message)
                    else:
                        with self.lock:
                            to.sendall(message)
        for one in (source, to):
            with contextlib.suppress(OSError):
                one.shutdown(socket.SHUT_RDWR)

    @staticmethod
    def is_message(data):
        """And not a line of the greeting: it says its byte order, and then its kind, from 1 to 4."""
        return data[:1] in (b"l", b"B") and data[1:2] < b"\5"

    def pid(self):
        """The program's. (The bus takes this check for it.)"""
        return struct.unpack("3i", self.program.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12))[0]

    def holding(self, member):
        """From the next such call on, nothing of the program's reaches the bus."""
        self.held.clear()
        self.passes.clear()
        self.hold = member.encode() + b"\0"

    def put_in(self, name, old, new):
        """The bus says that a name has changed hands."""
        message = Gio.DBusMessage.new_signal(BUS[1], BUS[2], "NameOwnerChanged")
        self.say(message, GLib.Variant("(sss)", (name, old, new)))

    def refuse(self, number):
        """The bus does not do what this call asks."""
        message = Gio.DBusMessage.new()
        message.set_message_type(Gio.DBusMessageType.ERROR)
        message.set_error_name("org.freedesktop.DBus.Error.LimitsExceeded")
        message.set_reply_serial(number)
        self.say(message, GLib.Variant("(s)", ("too many",)))

    def say(self, message, body):
        message.set_sender(BUS[0])
        message.set_serial(1 << 30)
        message.set_body(body)
        with self.lock:
            self.program.sendall(message.to_blob(Gio.DBusCapabilityFlags.NONE))

    def cut(self):
        """The bus goes, for the program alone."""
        self.program.shutdown(socket.SHUT_RDWR)


class App:
    """A connection to the bus, as the front end names it in the path of a request."""

    def __init__(self, desk):
        self.connection = desk.bus.connect()
        self.name = self.connection.get_unique_name()

    def path(self, word=None):
        return f"{PATH}/request/{self.name[1:].replace('.', '_')}/{word or f't{next(numbers)}'}"

    def end(self, desk):
        """Its connection goes, and the bus has seen that."""
        self.connection.close_sync(None)
        until(lambda: not desk.has_owner(self.name), WITHIN)


class Desk:
    """A bus with the program on it, a compositor, and this check around them."""

    def __init__(self, work, program, front_end, compositor=True):
        self.work, self.program = work, program
        address = f"env DBUS_SESSION_BUS_ADDRESS=unix:path={work}/run/between WAYLAND_DISPLAY=wayland-t"
        self.bus = Bus(work, f"{address} {program}", front_end, (SETTINGS, INHIBIT))
        self.between = Between(work / "run/bus", work / "run/between")
        self.compositor = Compositor(work / "run/wayland-t") if compositor else None
        self.front = None if front_end else self.front_end()
        self.bus.read_all()

    def front_end(self):
        connection = self.bus.connect()
        connection.call_sync(*BUS, "RequestName", GLib.Variant("(su)", (FRONT, 4)), None, 0, 5000, None)
        return connection

    def has_owner(self, name):
        return self.bus.call(BUS[0], BUS[2], "NameHasOwner", GLib.Variant("(s)", (name,)), path=BUS[1])[0]

    def call(self, method, arguments, front=None, path=PATH, interface=INHIBIT):
        """The answer, or the error's name."""
        try:
            return (front or self.front).call_sync(NAME, path, interface, method, arguments, None, 0, 5000, None).unpack()
        except GLib.Error as error:
            return Gio.DBusError.get_remote_error(error) or error.message

    def ask(self, path, app=FILM, flags=IDLE, front=None):
        """Whether it was taken."""
        reason = {"reason": GLib.Variant("s", "Playing a film nobody should read of")}
        return self.call("Inhibit", GLib.Variant("(ossua{sv})", (path, app, "", flags, reason)), front) == ()

    def close(self, path):
        return self.call("Close", None, path=path, interface=REQUEST)

    def are(self, *apps):
        """The compositor is told of these."""
        return until(lambda: self.compositor.apps() == sorted(apps), WITHIN)

    def settled(self, *apps):
        """And of these alone, once something said later has reached it."""
        path = self.app.path()
        self.ask(path, LAST)
        came = until(lambda: LAST in self.compositor.apps(), WITHIN)
        seen = [app for app in self.compositor.apps() if app != LAST]
        self.close(path)
        gone = until(lambda: LAST not in self.compositor.apps(), WITHIN)
        return came and gone and seen == sorted(apps) == self.compositor.apps()

    def memory(self):
        """In KB."""
        text = Path(f"/proc/{self.between.pid()}/status").read_text()
        return int(next(line for line in text.splitlines() if line.startswith("VmRSS:")).split()[1])

    def log(self):
        return self.bus.log.read_text()


# ---------------------------------------------------------------- the steps
def holds(desk):
    """A request, its end, and what is not held."""
    other = App(desk)
    first, second = desk.app.path(), other.path()
    taken = []
    seconds = timed(lambda: taken.append(desk.ask(first)))
    check("a request to keep the screen on is taken, at once", taken == [True] and seconds < 0.5, f"{seconds * 1000:.0f} ms")
    check("the compositor is told which app asks", desk.are(FILM), desk.compositor.apps())
    desk.ask(second)
    check("told once, however often it asks", desk.settled(FILM), desk.compositor.apps())
    desk.close(first)
    check("it asks for as long as one of them is open", desk.settled(FILM), desk.compositor.apps())
    desk.ask(first, TALK)
    check("another app is told of beside it", desk.are(FILM, TALK), desk.compositor.apps())
    desk.close(second)
    check("its last request closed, it asks no longer", desk.are(TALK), desk.compositor.apps())
    desk.close(first)
    check("and nothing is left", desk.are(), desk.compositor.apps())
    again = desk.app.path("word"), desk.app.path("word/1234")
    taken = [desk.ask(path) for path in again]
    desk.close(again[0])
    check("a word used again, to which the front end adds one of its own, is a request too", taken == [True, True] and desk.settled(FILM), (taken, desk.compositor.apps()))
    desk.close(again[1])
    desk.are()
    seen = {flags: desk.ask(desk.app.path(), "org.example.Flags", flags) for flags in range(16)}
    check("only the screen: sign-out, switching user and sleep are not taken, alone or together", seen == {flags: flags >= IDLE for flags in range(16)}, seen)
    path = desk.app.path()
    desk.ask(path, flags=SUSPEND)
    desk.close(path)
    check("the end of what was not taken ends nothing else: the same path asks again", desk.ask(path) and desk.settled("org.example.Flags", FILM), desk.compositor.apps())
    desk.close(path)
    monitor = [desk.call("CreateMonitor", GLib.Variant("(ooss)", (desk.app.path(), PATH + "/session/1_1/s", FILM, ""))) for _ in range(2)]
    check("when the screen is locked or dark is not told", monitor == [(2,), (2,)], monitor)
    check("an answer about the session's end changes nothing", desk.call("QueryEndResponse", GLib.Variant("(o)", (PATH,))) == ())
    odd = [desk.call("Other", None), desk.call("Inhibit", GLib.Variant("(s)", ("x",))), desk.call("Inhibit", None, path="/other")]
    check("what is no call of the portal's gets an error", odd == [f"org.freedesktop.DBus.Error.{error}" for error in ("UnknownMethod", "InvalidArgs", "UnknownObject")], odd)
    stranger = desk.ask(desk.app.path(), TALK, front=desk.bus.connection)
    check("nobody but the front end may ask", not stranger and desk.settled("org.example.Flags"), (stranger, desk.compositor.apps()))
    check("the log has no word of an app's", not any(word in desk.log() for word in (FILM, "org.example", "nobody should read")), desk.log()[-300:])


def remembers(desk):
    """What a `Close` ends that is not one of an open request. Each is the front end's, for one path."""
    path = desk.app.path()
    desk.close(path)
    taken = desk.ask(path)
    check("a request that was closed before it came is not taken, and its app is told", not taken and desk.settled(), (taken, desk.compositor.apps()))
    desk.close(path)
    taken = desk.ask(path)
    check("nor is the next one with that path, if it was closed before it came too", not taken and desk.settled(), (taken, desk.compositor.apps()))
    check("one that was not is taken, with the same path", desk.ask(path) and desk.settled(FILM), desk.compositor.apps())
    desk.close(path)
    desk.are()

    early, refused, other, more = desk.app.path(), desk.app.path(), App(desk), [App(desk) for _ in range(70)]
    desk.ask(refused, flags=SUSPEND)
    began = time.monotonic()
    desk.close(early)
    for _ in range(100):
        desk.close(other.path())
        desk.ask(other.path(), TALK, SUSPEND)
    for app in more:
        desk.ask(app.path(), TALK, SUSPEND)
    taken = desk.ask(early)
    took = time.monotonic() - began
    check("what came early is remembered, whatever other connections close and ask", not taken and took < WITHIN, (taken, f"{took:.1f} s"))
    desk.close(refused)
    check("and what was refused", desk.ask(refused) and desk.settled(FILM), desk.compositor.apps())
    # (The first app has nothing left that was refused, so its place is taken again.)
    last, late = App(desk), App(desk)
    desk.ask(last.path(), TALK, SUSPEND)
    path = late.path()
    desk.between.keep = (b"RemoveMatch\0", b"NameOwnerChanged")
    desk.close(path)
    taken = desk.ask(path, TALK)
    desk.between.keep = None
    check("what came early is remembered, however many connections have something refused", not taken and desk.settled(FILM), (taken, desk.compositor.apps()))
    check("and the one that made room for it is not followed any more", len(desk.between.kept) == 1, desk.between.kept)
    path = more[-1].path()
    taken = desk.ask(path, TALK)
    check("a connection of which nothing is remembered is served as any other", taken and desk.settled(FILM, TALK), (taken, desk.compositor.apps()))
    desk.close(path)
    desk.close(refused)
    desk.are()

    others = {"a file dialog": lambda path: desk.call("OpenFile", GLib.Variant("(osssa{sv})", (path, FILM, "", "Open", {})), interface=CHOOSER),
              "a question about the lock": lambda path: desk.call("CreateMonitor", GLib.Variant("(ooss)", (path, PATH + "/session/1_1/s", FILM, "")))}
    for what, ask in others.items():
        path = desk.app.path()
        answer = ask(path)
        desk.close(path)
        taken = desk.ask(path)
        check(f"the end of {what} is not one of these: the same path asks to keep the screen on", taken and desk.settled(FILM), (answer, taken, desk.compositor.apps()))
        desk.close(path)
        desk.are()


def watches(desk):
    """The bus's answers about one connection: one that is late, and one that says no."""
    app = App(desk)
    first, second = app.path(), app.path()
    desk.between.keep = (b"AddMatch\0", f"arg0='{app.name}'".encode())
    desk.ask(first)
    desk.close(first)
    desk.ask(second)
    came = until(lambda: len(desk.between.kept) == 2, WITHIN) and desk.are(FILM)
    desk.between.refuse(desk.between.kept[0])
    check("an answer about an earlier request of a connection does not end its next one", came and desk.settled(FILM), (desk.between.kept, desk.compositor.apps()))
    desk.between.refuse(desk.between.kept[1])
    said = "does not tell when its app goes"
    gone = desk.are() and desk.settled()
    check("a connection whose end the bus does not tell holds nothing, and the log says so once", gone and desk.log().count(said) == 1, (desk.compositor.apps(), desk.log()[-300:]))
    check("the bus is not asked again for nothing", len(desk.between.kept) == 2, desk.between.kept)
    desk.between.keep = None
    # With what ended still to be closed: the next request is one more of a connection that is known.
    check("the app asks for something else meanwhile: that is held", desk.ask(app.path()) and desk.settled(FILM), desk.compositor.apps())
    desk.close(second)
    check("the app closes it and asks again: the bus is asked again too", desk.ask(second) and desk.settled(FILM), desk.compositor.apps())
    app.end(desk)
    check("and it tells of the app's end now", desk.are(), desk.compositor.apps())


def ends(desk):
    """The ends that nobody asks for."""
    app = App(desk)
    path = app.path()
    desk.ask(path)
    desk.ask(desk.app.path("other"), TALK)
    desk.are(FILM, TALK)
    app.end(desk)
    check("the app's connection goes: its requests end, and no other's", desk.are(TALK), desk.compositor.apps())
    # The bus never gives a name twice. If one did, it would not be who asked.
    desk.between.put_in(app.name, "", app.name)
    check("its name comes back: it holds nothing", desk.settled(TALK), desk.compositor.apps())
    app = App(desk)
    desk.ask(app.path())
    desk.are(FILM, TALK)
    desk.between.put_in(app.name, app.name, ":1.999999")
    check("its name goes to another one, which is not who asked", desk.are(TALK), desk.compositor.apps())

    app = App(desk)
    path = app.path()
    app.end(desk)
    taken = desk.ask(path)
    check("an app that is gone before its request comes holds nothing", taken and desk.settled(TALK), desk.compositor.apps())
    for member, what in (("AddMatch", "written down, and not yet followed"), ("NameHasOwner", "followed, and not yet looked up")):
        app, came = App(desk), []
        desk.between.holding(member)
        arguments = GLib.Variant("(ossua{sv})", (app.path(), FILM, "", IDLE, {}))
        desk.front.call(NAME, PATH, INHIBIT, "Inhibit", arguments, None, 0, 5000, None, lambda *_: came.append(True))
        held = until(desk.between.held.is_set, WITHIN) and desk.are(FILM, TALK)
        app.end(desk)
        desk.between.passes.set()
        until(lambda: came, WITHIN)
        check(f"one that goes as its request is {what}, holds nothing", held and desk.are(TALK) and desk.settled(TALK), (held, desk.compositor.apps()))

    desk.ask(desk.app.path())
    desk.are(FILM, TALK)
    desk.front.close_sync(None)
    check("the front end goes: all requests end", desk.are(), desk.compositor.apps())
    desk.front = desk.front_end()
    check("the next front end is served", desk.ask(desk.app.path()) and desk.are(FILM), desk.compositor.apps())
    os.kill(desk.between.pid(), signal.SIGKILL)
    check("this program goes: the compositor has nothing left of it", desk.are(), desk.compositor.apps())
    until(lambda: not desk.bus.is_running(), WITHIN)
    desk.bus.read_all()
    check("started again, it takes the first that asks", desk.ask(desk.app.path()) and desk.are(FILM), desk.compositor.apps())
    second = subprocess.run([desk.program, "--folder", desk.bus.folder], env={"DBUS_SESSION_BUS_ADDRESS": desk.bus.address}, capture_output=True, text=True, timeout=10)
    check("a second copy says that the name is another's, and ends", second.returncode == 1 and "name already taken" in second.stderr, (second.returncode, second.stderr))

    os.kill(desk.between.pid(), signal.SIGKILL)
    until(lambda: not desk.bus.is_running(), WITHIN)
    desk.between.holding("GetNameOwner")
    def start():
        with contextlib.suppress(GLib.Error):
            desk.bus.read_all()
    threading.Thread(target=start, daemon=True).start()
    held = until(desk.between.held.is_set, WITHIN)
    command = Path(f"/proc/{desk.between.pid()}/cmdline")
    desk.between.cut()
    def ended():
        try:
            return not command.read_bytes()
        except OSError:
            return True
    check("the bus goes as the program starts, before it has all of its answers: the program ends", held and until(ended, WITHIN), held)
    desk.between.passes.set()


def goes_on(desk):
    """The program is started again in the middle of a film."""
    def down():
        os.kill(desk.between.pid(), signal.SIGKILL)
        return desk.are() and until(lambda: not desk.bus.is_running(), WITHIN)
    kept = desk.work / "run/rouge-portal/awake.json"
    kept.parent.mkdir(exist_ok=True)
    path, other = desk.app.path(), App(desk)
    desk.ask(path)
    desk.ask(other.path(), TALK)
    held = desk.are(FILM, TALK)
    gone = down()
    other.end(desk)
    desk.bus.read_all()
    check("started again, it goes on with what was open, and not for an app that went meanwhile", held and gone and desk.are(FILM) and desk.settled(FILM), (held, gone, desk.compositor.apps()))
    # Its question for the name is kept from the bus, so that it stays as it is before it has an answer.
    aside = Between(desk.work / "run/bus", desk.work / "run/aside")
    aside.keep = [b"RequestName\0"]
    environment = dict(entry.split("=", 1) for entry in Path(f"/proc/{desk.between.pid()}/environ").read_text().split("\0") if entry)
    disks, holds = desk.work / "disks/2000", desk.work / "run/rouge-portal/holds.json"
    disks.mkdir()
    (disks / "state.json").write_text('{"version":1,"written":7,"disks":[]}')
    second = subprocess.Popen([desk.program, "--folder", desk.bus.folder, "--disks", disks], env={**environment, "DBUS_SESSION_BUS_ADDRESS": f"unix:path={desk.work}/run/aside"},
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    has_asked, says = until(lambda: aside.kept, WITHIN), until(lambda: desk.compositor.apps() != [FILM], 1.0)
    second.kill()
    second.wait()
    check("a second copy that has not the name says nothing of what is kept", has_asked and not says and desk.are(FILM), (has_asked, says, desk.compositor.apps()))
    check("nor for whom a drive is held", not holds.exists(), holds.exists())
    desk.close(path)
    check("the app ends its request: it is over", desk.are() and desk.settled(), desk.compositor.apps())
    gone = down()
    desk.bus.read_all()
    check("started again: it stays over", gone and desk.settled(), desk.compositor.apps())
    desk.ask(desk.app.path())
    gone = desk.are(FILM) and down()
    desk.front.close_sync(None)
    desk.front = desk.front_end()
    desk.bus.read_all()
    check("started again for another front end: nothing is left, for nobody could end it", gone and desk.settled(), desk.compositor.apps())
    for what, text in (("no text", b"\xff\x00"), ("another form", b'{"open": 1}'), ("no request", json.dumps([["", ""], [["/x", FILM]]]).encode())):
        down()
        kept.write_bytes(text)
        desk.bus.read_all()
        check(f"a file that has {what}: it begins with none", desk.settled(), desk.compositor.apps())
    down()
    kept.unlink()
    os.mkfifo(kept)
    seconds = timed(desk.bus.read_all)
    path = desk.app.path()
    check("a pipe in its place is not waited for, and makes room", seconds < 2 and desk.ask(path) and desk.are(FILM) and until(kept.is_file, WITHIN), f"{seconds:.1f} s")


def limits(desk):
    paths = [desk.app.path() for _ in range(65)]
    taken = [desk.ask(path) for path in paths]
    check("64 requests of one app, and not the next", taken == [True] * 64 + [False], taken.count(True))
    check("another app is taken still", desk.ask(desk.app.path("b"), TALK))
    desk.close(paths[0])
    check("with one closed there is room again", desk.ask(paths[64]) and not desk.ask(paths[1]))
    odd = {"no id": "", "no app's id": "Film", "a path in it": "org.example/Film", "256 bytes": "org.example." + "a" * 244}
    seen = {what: desk.ask(desk.app.path(), id) for what, id in odd.items()}
    check("who the person could not be told of is not taken", not any(seen.values()), seen)
    odd = {"256 bytes": desk.app.path("a" * (256 - len(desk.app.path("")) - 1)), "no connection": f"{PATH}/request/film/a", "a name of its own": f"{PATH}/request/org_example/a", "another place": "/a"}
    seen = {what: desk.ask(path) for what, path in odd.items()}
    longest = desk.app.path("a" * (255 - len(desk.app.path("x")) + 1))
    check("a path that is too long, or not the portal's, is not taken", not any(seen.values()) and len(longest) == 255 and desk.ask(longest, TALK), seen)
    others = [desk.ask(desk.app.path(), f"org.example.App{number}") for number in range(1100)]
    check("1,024 requests in all, and not the next", others == [True] * (1024 - 66) + [False] * (1100 - 1024 + 66), others.count(True))
    check("the compositor is told of every app of them", until(lambda: len(desk.compositor.apps()) == 1024 - 64, WITHIN), len(desk.compositor.apps()))


def compositor_goes(desk):
    """What was asked outlives the compositor's end, and what is asked while it is away is taken."""
    desk.ask(desk.app.path())
    closed = desk.app.path()
    desk.ask(closed, TALK)
    desk.are(FILM, TALK)
    desk.compositor.stop()
    until(lambda: "the compositor ended the connection" in desk.log(), WITHIN)
    taken = desk.ask(desk.app.path(), "org.example.Meanwhile")
    settings = desk.bus.read_all()
    desk.close(closed)
    check("the compositor is away: requests are taken, and the rest of the portal answers", taken and settings)
    until(lambda: "refused" in desk.log(), WITHIN)
    desk.compositor.start()
    check("it is back: it is told of what is asked now", desk.are(FILM, "org.example.Meanwhile"), desk.compositor.apps())
    lines = desk.log().count("no app can keep the screen on through the portal")
    check("the log says each trouble once", lines == 2, desk.log()[-300:])


def compositor_hangs(desk):
    """A compositor that reads nothing holds up nobody, and is told how it is once it reads."""
    desk.ask(desk.app.path(), TALK)
    desk.are(TALK)
    desk.compositor.reads.clear()
    before = desk.memory()
    def flood():
        for number in range(1500):
            path = desk.app.path()
            desk.ask(path, f"org.example.App{number}")
            desk.close(path)
    flooded = timed(flood)
    answer = timed(desk.bus.read_all)
    grown = desk.memory() - before
    check("while it hangs, 1,500 requests come and go", answer < 0.5 and grown < 2048, f"{flooded:.1f} s, then an answer in {answer * 1000:.0f} ms, {grown} KB more")
    desk.ask(desk.app.path())
    desk.compositor.reads.set()
    check("it reads again: it is told how it is now", desk.are(FILM, TALK), desk.compositor.apps())
    for _ in range(300):
        path = desk.app.path()
        desk.ask(path, "org.example.Often")
        until(lambda: "org.example.Often" in desk.compositor.apps(), WITHIN)
        desk.close(path)
        until(lambda: "org.example.Often" not in desk.compositor.apps(), WITHIN)
    check("the numbers of its objects are used again", desk.compositor.highest < 100, desk.compositor.highest)


def compositor_stands_still(desk):
    """It is stopped with its socket open, and has been told of an app that asks no longer."""
    closed = desk.app.path()
    desk.ask(closed)
    desk.are(FILM)
    stopped = desk.compositor
    stopped.reads.clear()
    desk.ask(desk.app.path(), TALK)
    desk.close(closed)
    desk.compositor = Compositor(stopped.path)
    took = timed(lambda: until(lambda: desk.compositor.apps() == [TALK], 15))
    check("another one in its place is told how it is", desk.compositor.apps() == [TALK], (desk.compositor.apps(), f"{took:.1f} s"))
    stopped.reads.set()
    check("the one that was stopped goes on, and has nothing left of it", until(lambda: not stopped.said, WITHIN), stopped.apps())
    check("the log says once that it did not answer", desk.log().count("the compositor does not answer") == 1, desk.log()[-300:])


def compositor_refuses(desk):
    """It ends the connection for what it is told, each time."""
    desk.compositor.stop()
    desk.compositor = Compositor(desk.compositor.path, refuses=True)
    desk.ask(desk.app.path())
    tried = until(lambda: desk.compositor.connected >= 3, 15)
    check("it is tried again, and the log says it once", tried and desk.log().count("the compositor refuses object") == 1, desk.log()[-300:])


def compositor_comes(desk):
    """The program is there before the session, whose service manager then names the compositor. Its
    own environment names another one, which does not take this."""
    other = Compositor(desk.work / "run/wayland-t", offers=False)
    node = Gio.DBusNodeInfo.new_for_xml('<node><interface name="org.freedesktop.systemd1.Manager"><property name="Environment" type="as" access="read"/></interface></node>')
    environment = ["LANG=C.UTF-8"]
    manager = desk.bus.connect()
    manager.register_object("/org/freedesktop/systemd1", node.interfaces[0], None, lambda *_: GLib.Variant("as", environment), None)
    path = desk.app.path()
    check("without a manager its own environment is taken; one that does not offer it is said once", desk.ask(path) and until(lambda: "does not offer" in desk.log(), WITHIN) and other.connected == 1, other.connected)
    desk.close(path)
    before = other.connected
    time.sleep(2.5)
    check("while nobody asks it is not looked for", other.connected == before, other.connected)
    manager.call_sync(*BUS, "RequestName", GLib.Variant("(su)", ("org.freedesktop.systemd1", 4)), None, 0, 5000, None)
    check("the session has none yet: taken all the same, and the settings are served", desk.ask(desk.app.path()) and desk.bus.read_all() and until(lambda: "has no compositor" in desk.log(), WITHIN))
    desk.compositor = Compositor(desk.work / "run/wayland-7")
    environment.append("WAYLAND_DISPLAY=wayland-7")
    check("it has one: that one is told", desk.are(FILM) and other.connected == before, (desk.compositor.apps(), other.connected))


INFO = "[Application]\nname={app}\nruntime=runtime/org.example.Platform/x/1\n\n[Instance]\ninstance-id={instance}\n"
INSIDE = """
import json, sys
from gi.repository import Gio, GLib
flags = Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION
bus, responses, handles = Gio.DBusConnection.new_for_address_sync(sys.argv[1], flags, None, None), {}, {}
bus.signal_subscribe("org.freedesktop.portal.Desktop", "org.freedesktop.portal.Request", "Response", None, None, 0, lambda *signal: responses.update({signal[2]: signal[-1].unpack()[0]}))
for line in sys.stdin:
    word, *more = line.split()
    if word == "ask":
        options = {"handle_token": GLib.Variant("s", more[1]), "reason": GLib.Variant("s", "A film")}
        handles[more[1]], = bus.call_sync("org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop", "org.freedesktop.portal.Inhibit", "Inhibit",
                                          GLib.Variant("(sua{sv})", ("", int(more[0]), options)), None, 0, 25000, None).unpack()
        end = GLib.get_monotonic_time() + 5_000_000
        while handles[more[1]] not in responses and GLib.get_monotonic_time() < end:
            GLib.MainContext.default().iteration(False)
        print(responses.get(handles[more[1]]), flush=True)
    elif word == "close":
        bus.call_sync("org.freedesktop.portal.Desktop", handles[more[0]], "org.freedesktop.portal.Request", "Close", None, None, 0, 5000, None)
        print("closed", flush=True)
"""


def sandboxed(bus, id, instance, script):
    """An app in a sandbox, as the front end sees one. Its program is `script`, which gets the bus's address."""
    # A root of its own, for only there may the file below be made, with all of this one's folders in it.
    root = [word for path in sorted(Path("/").iterdir()) for word in (["--symlink", os.readlink(path), str(path)] if path.is_symlink() else ["--dev-bind", str(path), str(path)] if path.is_dir() else [])]
    # What the front end reads of an app in a Flatpak sandbox: this file at the top of its files, and what
    # bubblewrap itself says of it.
    info, said = bus.work / f"info-{id}", bus.work / "run/.flatpak" / str(instance) / "bwrapinfo.json"
    info.write_text(INFO.format(app=id, instance=instance))
    said.parent.mkdir(parents=True)
    said = open(said, "w")
    return subprocess.Popen(["bwrap", "--die-with-parent", *root, "--info-fd", str(said.fileno()), "--ro-bind", str(info), "/.flatpak-info", sys.executable, str(script), bus.address],
                            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(bus.log, "a"), text=True, bufsize=1, pass_fds=[said.fileno()])


def through(desk):
    """An app in a sandbox, and the real front end."""
    (desk.work / "inside.py").write_text(INSIDE)
    def say(process, line):
        process.stdin.write(line + "\n")
        return process.stdout.readline().strip()
    film, talk = [sandboxed(desk.bus, id, instance, desk.work / "inside.py") for id, instance in ((FILM, 1), (TALK, 2))]
    try:
        seen = say(film, f"ask {IDLE} a")
        check("an app in a sandbox asks the portal, and the compositor is told its id", desk.are(FILM), (seen, desk.compositor.apps()))
        say(talk, f"ask {SUSPEND} a")
        say(talk, f"ask {IDLE | SUSPEND} b")
        check("another asks for sleep, and then for the screen too", desk.are(FILM, TALK), desk.compositor.apps())
        say(film, "close a")
        check("the app closes it", desk.are(TALK), desk.compositor.apps())
        say(film, f"ask {IDLE} b")
        desk.are(FILM, TALK)
        talk.kill()
        check("the app is killed", desk.are(FILM), desk.compositor.apps())
        os.kill(desk.bus.pid(FRONT), signal.SIGKILL)
        check("the front end is killed", desk.are(), desk.compositor.apps())
    finally:
        for process in (film, talk):
            process.kill()
            process.wait()


STEPS = [holds, remembers, watches, ends, goes_on, limits, compositor_goes, compositor_hangs, compositor_stands_still, compositor_refuses, compositor_comes, through]


def run(step, program, front_end):
    before = len(failures)
    with tempfile.TemporaryDirectory(prefix="rouge-portal-check-") as work:
        desk = Desk(Path(work).resolve(), program, front_end if step is through else None, step is not compositor_comes)
        try:
            desk.app = App(desk)
            step(desk)
        except Exception as error:
            place = traceback.extract_tb(error.__traceback__)[1]
            check(f"the step ran to its end ({type(error).__name__}: {error}, line {place.lineno})", False)
        finally:
            desk.bus.close()
        log = desk.log() if desk.bus.log.exists() else ""
        check("the compositor finds no fault in what it was told", not desk.compositor or not desk.compositor.faults, desk.compositor and desk.compositor.faults[:3])
        check("nothing in the log panicked", "panicked" not in log)
        if len(failures) > before:
            print("the programs' log\n" + log[-3000:], flush=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--program", required=True, type=Path)
    parser.add_argument("--only", action="append", choices=[step.__name__ for step in STEPS])
    parser.add_argument("--no-front-end", action="store_true")
    options = parser.parse_args()
    front_end = None if options.no_front_end else next((path for path in FRONT_ENDS if os.access(path, os.X_OK)), None)
    if not front_end and not options.no_front_end:
        sys.exit("no xdg-desktop-portal here (--no-front-end if that is known)")
    for step in STEPS:
        if (options.only and step.__name__ not in options.only) or (step is through and not front_end):
            continue
        print(f"\n{step.__name__}", flush=True)
        print(f"      {timed(lambda: run(step, options.program.resolve(), front_end)):.1f} s", flush=True)
    print(f"\n{len(failures)} failed: {'; '.join(failures)}" if failures else "\nall passed", flush=True)
    sys.exit(bool(failures))


if __name__ == "__main__":
    main()
