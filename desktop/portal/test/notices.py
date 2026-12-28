#!/usr/bin/env python3
"""The check of `rouge-portal-notices` (docs/notifications.md): the built program on a private bus,
between stand-ins for the portal's front end, for `rouge-answers` and for the desktop's program. The
last step has the real front end.

    python3 -I test/notices.py --program PATH [--as-shipped PATH] [--only NAME] [--no-front-end]

`--program` is built with the feature `any-caller`, for a machine of the workflow's has no login
session and the program lets nobody else in. `--as-shipped` is built without it, and shows that.
Needs what check.py needs. Each step has a bus, a folder and a program of its own.
"""
import argparse, contextlib, json, os, signal, socket, subprocess, sys, tempfile, threading, time
from pathlib import Path

from gi.repository import Gio, GLib

sys.path.insert(0, str(Path(__file__).parent))
from awake import sandboxed  # noqa: E402
from check import FRONT, FRONT_ENDS, PATH, STARTED, Bus, check, failures, has_ended, refused, timed, until  # noqa: E402

NAME = "org.freedesktop.impl.portal.desktop.rouge-notices"
NOTIFICATION = "org.freedesktop.impl.portal.Notification"
CHAT, MAIL, NEWS = "org.example.Chat", "org.example.Mail", "org.example.News"
# How soon the front end must have its answer, and the desktop what is there for it.
AT_ONCE, SOON = 0.25, 3
# A word of every notice here, to look for where it must not be.
SECRET = "sesame"


def start(address, answers, program):
    """In the program's own process, as the service manager does it: its socket is there before it runs."""
    listener = socket.socket(socket.AF_UNIX)
    Path(address).unlink(missing_ok=True)
    listener.bind(address)
    listener.listen(16)
    os.dup2(listener.fileno(), 3)
    # (It may have had this number already.)
    os.set_inheritable(3, True)
    os.execve(program, [program, "--answers", answers], {**os.environ, "LISTEN_PID": str(os.getpid()), "LISTEN_FDS": "1"})


def ended(message):
    return json.dumps(message).encode() + b"\0"


class Answers:
    """A stand-in for `rouge-answers`: what it says of each app, or does instead."""

    def __init__(self, address):
        self.apps, self.calls = {}, []
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(str(address))
        self.listener.listen(16)
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            connection, _ = self.listener.accept()
            threading.Thread(target=self.answer, args=(connection,), daemon=True).start()

    def answer(self, connection):
        call = b""
        while not call.endswith(b"\0"):
            if not (piece := connection.recv(4096)):
                return
            call += piece
        call = json.loads(call[:-1])
        self.calls.append(call)
        app = call["parameters"]["app"]
        said = self.apps.get(app, "unanswered")
        if callable(said):
            said = said(connection)
        if isinstance(said, str):
            said = ended({"parameters": {"apps": [{"id": app, "words": [{"word": "camera", "state": "yes"}, {"word": "notifications", "state": said, "may_ask": said == "unanswered"}]}], "revision": 7}})
        with contextlib.suppress(OSError):
            connection.sendall(said or b"")
        connection.close()


class Desktop:
    """The program, and all that is around it."""

    def __init__(self, work, program, front_end=None):
        self.work, self.socket = work, work / "notices"
        self.answers = Answers(work / "answers")
        self.answers.apps = {CHAT: "yes", MAIL: "yes", NEWS: "no"}
        self.bus = Bus(work, "/bin/false", front_end, (), {NAME: f"exec {sys.executable} -I {Path(__file__).resolve()} --start {self.socket} {work}/answers {program}"})
        if front_end:
            (work / "portals/rouge.portal").write_text(f"[portal]\nDBusName={NAME}\nUseIn=rouge\nInterfaces={NOTIFICATION};\n")
            (work / "portals/rouge-portals.conf").write_text(f"[preferred]\ndefault=none\n{NOTIFICATION}=rouge\n")
        self.stored = {}

    # ---- As the front end.

    def be_front_end(self, flags=4 | 2):
        """This connection has the front end's name from now on."""
        connection = self.bus.connect()
        self.bus.call("org.freedesktop.DBus", "org.freedesktop.DBus", "RequestName", GLib.Variant("(su)", (FRONT, flags)), connection=connection, path="/org/freedesktop/DBus")
        self.front = connection
        return connection

    def add(self, app, id, title=None, connection=None, **words):
        words = {key.replace("_", "-"): value if isinstance(value, GLib.Variant) else GLib.Variant("s", value) for key, value in words.items()}
        words = {"title": GLib.Variant("s", f"{SECRET} {id}" if title is None else title), **words}
        return self.bus.call(NAME, NOTIFICATION, "AddNotification", GLib.Variant("(ssa{sv})", (app, id, words)), connection=connection or self.front)

    def remove(self, app, id):
        return self.bus.call(NAME, NOTIFICATION, "RemoveNotification", GLib.Variant("(ss)", (app, id)), connection=self.front)

    # ---- As the desktop's program.

    def call(self, message=None, within=SOON, stays=False):
        """One call: its answer, None when none came in that time, "closed" when the program closed it."""
        connection = socket.socket(socket.AF_UNIX)
        connection.connect(str(self.socket))
        if not isinstance(message, bytes):
            message = ended(message or {"method": "com.rougeos.AppNotices.Take", "parameters": self.stored})
        # (Who is refused may be so before it has said anything.)
        with contextlib.suppress(BrokenPipeError):
            connection.sendall(message)
        if stays:
            return connection
        return answer(connection, within)

    def take(self, within=SOON):
        """What comes next, stored at once: the titles, `-id` for one taken back."""
        given = self.call(within=within)
        if given is None:
            return []
        self.last = given["parameters"]["entries"]
        self.stored = {"run": given["parameters"]["run"], "stored": self.last[-1]["number"]}
        return [entry["notice"]["title"] if "notice" in entry else f"-{entry['id']}" for entry in self.last]

    def take_all(self, within=SOON):
        everything = []
        while taken := self.take(within):
            everything += taken
        return everything

    def only(self, *titles):
        """These are shown, and nothing before them. One of mail comes last: what was sent earlier is
        decided by then."""
        self.add(MAIL, "last", "the last")
        seen = []
        end = time.monotonic() + 8
        while "the last" not in seen and time.monotonic() < end:
            seen += self.take()
        return seen == [*titles, "the last"], seen

    def pid(self):
        return self.bus.pid(NAME)

    def status(self, field):
        return int(next(line for line in Path(f"/proc/{self.pid()}/status").read_text().splitlines() if line.startswith(field + ":")).split()[1])

    def close(self):
        self.bus.close()


def answer(connection, within=SOON):
    connection.settimeout(within)
    message = b""
    try:
        while not message.endswith(b"\0"):
            if not (piece := connection.recv(65536)):
                return "closed" if not message else message
            message += piece
    except socket.timeout:
        return None
    except ConnectionResetError:
        return "closed"
    connection.close()
    return json.loads(message[:-1])


def error(message):
    return message.get("error") if isinstance(message, dict) else message


# ---------------------------------------------------------------- the steps

def starts(desk):
    """The real front end waits for the name, and everybody for the front end."""
    get = lambda name: desk.bus.call(NAME, "org.freedesktop.DBus.Properties", "Get", GLib.Variant("(ss)", (NOTIFICATION, name)))[0]
    seconds = timed(lambda: get("version"))
    # Of it, 0.1 s is Python's start.
    check("nobody else is there: it starts, and answers at once", seconds < STARTED, f"{seconds * 1000:.0f} ms")
    check("it has the interface's second version, and none of its options", (get("version"), get("SupportedOptions")) == (2, {}), (get("version"), get("SupportedOptions")))
    seen = subprocess.run([desk.program], capture_output=True, text=True, timeout=5, env={**os.environ, "DBUS_SESSION_BUS_ADDRESS": desk.bus.address})
    check("without a socket from the service manager: an error, and its end", seen.returncode == 1 and "no socket" in seen.stderr, (seen.returncode, seen.stderr))
    seen = subprocess.run([desk.program, "--what"], capture_output=True, text=True, timeout=5)
    check("an option it does not have: an error", seen.returncode == 2 and "usage" in seen.stderr, seen.stderr)


def allowed(desk):
    """Only the person's yes shows a notice."""
    desk.be_front_end()
    before = int(time.time() * 1000)
    answered = desk.add(CHAT, "a", f"{SECRET} <b>\n1</b>", body="one\n\n\n\ntwo\u202e", priority="urgent", display_hint=GLib.Variant("as", ["transient", "tray"]), sound=GLib.Variant("v", GLib.Variant("s", "silent")))
    seen = desk.take()
    [entry] = desk.last
    posted = entry["notice"].pop("posted")
    check("an app that is allowed: its notice, in plain words", answered == () and entry == {
        "number": 1, "app": CHAT, "id": "a", "notice": {"title": f"{SECRET} <b> 1</b>", "body": "one\n\ntwo", "is_transient": True, "is_quiet": True}}, entry)
    check("with the time it came", before <= posted <= time.time() * 1000, posted - before)
    check("rouge-answers was asked as it takes it", desk.answers.calls == [{"method": "com.rougeos.Answers.Read", "parameters": {"app": CHAT}}], desk.answers.calls)
    # A sound or a picture may come as an open file, which is not looked at and not kept.
    files = len(os.listdir(f"/proc/{desk.pid()}/fd"))
    with open("/dev/null") as nothing:
        for _ in range(10):
            words = GLib.Variant("(ssa{sv})", (CHAT, "b", {"title": GLib.Variant("s", "with a file"), "icon": GLib.Variant("(sv)", ("file-descriptor", GLib.Variant("h", 0)))}))
            desk.front.call_with_unix_fd_list_sync(NAME, PATH, NOTIFICATION, "AddNotification", words, None, 0, 5000, Gio.UnixFDList.new_from_array([os.dup(nothing.fileno())]), None)
    seen = desk.take_all(1)
    check("with an open file for a picture: shown, and the file closed", set(seen) == {"with a file"} and len(os.listdir(f"/proc/{desk.pid()}/fd")) <= files, (seen, files))
    desk.add(CHAT, "b", body="plain", markup_body="<i>a &lt; b</i>")
    desk.take()
    check("its text with markup goes before the plain one", desk.last[0]["notice"]["body"] == "a < b", desk.last)

    def yes(app):
        return ended({"parameters": {"apps": [{"id": app, "words": [{"word": "notifications", "state": "yes"}]}]}})
    apps = {
        "no": "no", "never asked": "unanswered", "a word it does not know": "maybe", "an error": lambda _: ended({"error": "com.rougeos.Answers.Failed", "parameters": {}}),
        "nonsense": lambda _: b"yes\0", "another app's yes": lambda _: yes(CHAT), "no app": lambda _: ended({"parameters": {"apps": [], "revision": 1}}),
        "too long": lambda _: b" " * 70_000 + yes("org.example.App7"),
    }
    for number, (what, said) in enumerate(apps.items()):
        app = f"org.example.App{number}"
        desk.answers.apps[app] = said
        seconds = timed(lambda: desk.add(app, "a"))
        right, seen = desk.only()
        check(f"{what}: nothing is shown, and the front end hears nothing of it", right and seconds < AT_ONCE, seen)
    for app in ("", "Chat", "org.example/x", 'org."example'):
        desk.add(app, "a")
    calls = len(desk.answers.calls)
    right, seen = desk.only()
    check("an id that is no app's: nothing is shown, nor asked", right and len(desk.answers.calls) == calls + 1, seen)
    desk.add(CHAT, "a", "\u200b \n", body="")
    check("nothing to see: nothing is shown", *desk.only())
    desk.answers.apps[CHAT] = "no"
    desk.add(CHAT, "a")
    check("the yes taken back: from the next notice on", *desk.only())


def slow(desk):
    """`rouge-answers` is there and does not answer, or not at once."""
    desk.be_front_end()
    silent, tries = threading.Event(), []
    desk.answers.apps[CHAT] = lambda _: silent.wait(30) and None
    seconds = [timed(lambda: desk.add(CHAT, "a"))]
    until(lambda: desk.answers.calls)
    until(lambda: False, 1)
    for n in range(10):
        seconds += [timed(lambda: desk.add(NEWS, f"{n}")), timed(lambda: desk.remove(MAIL, f"{n}"))]
    check("while it is silent the front end is answered at once", max(seconds) < AT_ONCE, f"{max(seconds) * 1000:.0f} ms at most")
    shown = desk.take()
    check("and what an app takes back is told at once", shown == [f"-{n}" for n in range(10)], shown)
    start = time.monotonic()
    until(lambda: any(call["parameters"]["app"] == NEWS for call in desk.answers.calls), 8)
    seen = [call["parameters"]["app"] for call in desk.answers.calls]
    check("after 5 s it is asked of the next app", seen[:2] == [CHAT, NEWS] and 3 < time.monotonic() - start < 6.5, (seen, round(time.monotonic() - start, 1)))
    silent.set()
    desk.answers.apps[CHAT] = lambda _: tries.append(1) or (b"" if len(tries) < 4 else "yes")
    desk.add(CHAT, "b", "at the fourth")
    seen = desk.take(5)
    check("a connection that ends without an answer: asked again", seen == ["at the fourth"] and len(tries) == 4, (seen, len(tries)))
    desk.answers.listener.close()
    (desk.work / "answers").unlink()
    desk.add(CHAT, "c")
    seen = desk.take(6)
    check("it is not there: nothing is shown, and the log has said so once", seen == [] and desk.bus.log.read_text().count("cannot be told") == 1, seen)


def front_ends(desk):
    """The front end alone may call, whoever that is at the moment."""
    other = desk.bus.connect()
    desk.bus.call(NAME, "org.freedesktop.DBus.Peer", "Ping")
    seen = refused(lambda: desk.add(CHAT, "a", connection=other))
    check("nobody is the front end: a call is refused", seen is not None and "Unknown" in seen[0], seen)
    first = desk.be_front_end(4 | 1)
    seen = refused(lambda: desk.add(CHAT, "a", connection=other))
    check("another program of the person's: refused", seen is not None and SECRET not in seen[1], seen)
    desk.add(CHAT, "a", "of the first")
    check("the front end that came after the program: served", *desk.only("of the first"))
    desk.be_front_end()
    seen = refused(lambda: desk.add(CHAT, "a", connection=first))
    desk.add(CHAT, "a", "of the second")
    right, titles = desk.only("of the second")
    check("another one takes its place: it is served, and the first is refused", right and seen is not None, (titles, seen))
    desk.add(CHAT, "a", "of one that went")
    desk.front.close_sync(None)
    desk.be_front_end()
    check("a front end that ends takes nothing with it", *desk.only("of one that went"))
    for what, call in {
        "an id of 256 bytes": lambda: desk.add(CHAT, "i" * 256), "a text that is a number": lambda: desk.add(CHAT, "a", body=GLib.Variant("u", 1)),
        "a notice of 600 KB": lambda: desk.add(CHAT, "a", SECRET * 100_000), "no notice": lambda: desk.bus.call(NAME, NOTIFICATION, "AddNotification", GLib.Variant("(ss)", (CHAT, SECRET)), connection=desk.front),
        "a method that is not there": lambda: desk.bus.call(NAME, NOTIFICATION, SECRET, connection=desk.front),
    }.items():
        seen = refused(call)
        check(f"{what}: refused, in words of ours", seen is not None and seen[0].endswith("InvalidArgument") and SECRET not in seen[1], seen)
    check("and nothing of them is shown", *desk.only())


def flood(desk):
    """One app sends as fast as it can. The clock is the real one, so this takes a minute."""
    desk.be_front_end()
    desk.add(CHAT, "warm", "warm")
    desk.take()
    memory, long = desk.status("VmRSS"), "z" * 400_000
    calls, started = len(desk.answers.calls), time.monotonic()
    def many(count, *more):
        for n in range(count):
            desk.front.call(NAME, PATH, NOTIFICATION, "AddNotification", GLib.Variant("(ssa{sv})", (CHAT, f"{n % 500}", {"title": GLib.Variant("s", f"{SECRET} {n}"), **dict(more)})), None, 0, 60000, None, None)
        desk.front.flush_sync(None)
    many(5000)
    many(300, ("body", GLib.Variant("s", long)))
    seconds = timed(lambda: desk.add(MAIL, "a", "mail"))
    seen = desk.take_all(1)
    check("5,300 notices of one app: another's is shown", seen.count("mail") == 1, seen)
    check("of the flood, 19 more", len(seen) == 20 and seen[0] == f"{SECRET} 0" and seen[18] == f"{SECRET} 18", len(seen))
    check("rouge-answers was hardly asked", len(desk.answers.calls) - calls <= 21, len(desk.answers.calls) - calls)
    peak = desk.status("VmHWM")
    check("its memory stays small", peak < 48 * 1024, f"{memory} KB before, {peak} KB at the most; {seconds:.1f} s for the other app's call")
    desk.add(CHAT, "end", "the newest")
    seen = desk.take(70)
    check("the newest of them with the end of the minute", seen == ["the newest"] and 55 < time.monotonic() - started < 64, (seen, round(time.monotonic() - started, 1)))
    said = lambda: [line for line in desk.bus.log.read_text().splitlines() if CHAT in line]
    until(said, 5)
    lines = said()
    check("the log has one line of it, with a count", len(lines) == 1 and "5281 let go" in lines[0], lines)


def away(desk):
    """Nobody fetches the notices for a while."""
    desk.be_front_end()
    apps = [f"org.example.App{n}" for n in range(5)]
    desk.answers.apps.update({app: "yes" for app in apps})
    for app in apps:
        for n in range(20):
            desk.add(app, f"{n}", f"{app} {n}")
    until(lambda: any(call["parameters"]["app"] == apps[4] for call in desk.answers.calls))
    first, again = desk.call()["parameters"], desk.call()["parameters"]
    check("twenty at once, the oldest first", [entry["notice"]["title"] for entry in first["entries"]] == [f"{apps[0]} {n}" for n in range(20)], len(first["entries"]))
    check("nobody said that they are stored: the same once more", first == again)
    desk.stored = {"run": "another", "stored": 3}
    check("stored of another run: the same once more", desk.call()["parameters"] == first)
    desk.stored = {"run": first["run"], "stored": 5}
    check("five stored: the rest", desk.call()["parameters"]["entries"][0]["number"] == 6)
    seen = desk.take_all(1)
    check("sixty in a minute of all apps together", len(seen) == 60 - 5 and seen[-1] == f"{apps[2]} 19", (len(seen), seen[-1]))
    for n in range(70):
        desk.remove(CHAT, f"{n}")
    desk.remove(MAIL, "a")
    seen = desk.take_all(1)
    check("sixty taken back in a minute, and room for fifty; another app's is there", seen == [f"-{n}" for n in range(10, 60)] + ["-a"], seen)


def fetched(desk):
    """The desktop's side of the socket."""
    desk.be_front_end()
    desk.add(CHAT, "a", "one")
    desk.take()
    waiting = desk.call(stays=True)
    check("nothing is there: the call waits", answer(waiting, 1) is None)
    check("a second call is refused", error(desk.call()) == "com.rougeos.AppNotices.Busy")
    seconds = timed(lambda: (desk.add(CHAT, "b", "two"), answer(waiting)))
    check("a notice comes: the call is answered at once", seconds < AT_ONCE, f"{seconds * 1000:.0f} ms")
    check("the desktop went with it: the next one gets it", desk.take() == ["two"])
    for _ in range(12):
        waiting = desk.call(stays=True)
        until(lambda: False, 0.05)
        waiting.close()
        until(lambda: False, 0.05)
    waiting = desk.call(stays=True)
    check("twelve that waited and went keep nobody out", answer(waiting, 0.5) is None)
    waiting.close()
    desk.add(CHAT, "c", "three")
    check("and take nothing with them", desk.take() == ["three"])
    take = "com.rougeos.AppNotices.Take"
    desk.add(CHAT, "d", "four")
    for what, message, expected in [
        ("a number that was not given yet", {"method": take, "parameters": {**desk.stored, "stored": 999}}, "com.rougeos.AppNotices.BadRequest"),
        ("half of it", {"method": take, "parameters": {"stored": 1}}, "com.rougeos.AppNotices.BadRequest"),
        ("another method", {"method": "com.rougeos.AppNotices.Give"}, "org.varlink.service.MethodNotFound"),
        ("no JSON", b"\xff{\0", "com.rougeos.AppNotices.BadRequest"),
        ("nothing", b"\0", "com.rougeos.AppNotices.BadRequest"),
        ("5,000 bytes", b" " * 5000 + b"\0", "closed"),
    ]:
        seen = error(desk.call(message))
        check(f"{what}: {expected}", seen == expected, seen)
    check("and nothing is let go for them", desk.take() == ["four"])
    idle = []
    for _ in range(8):
        idle.append(socket.socket(socket.AF_UNIX))
        idle[-1].connect(str(desk.socket))
    seen = [answer(connection, 0.5) for connection in idle]
    check("eight that say nothing: four stay, the others are closed", seen.count(None) == 4 and seen.count("closed") == 4, seen)
    desk.add(CHAT, "e", "five")
    until(lambda: answer(idle[0], 0.1) == "closed", 12)
    check("ten seconds later they are closed, and the desktop is served", desk.take() == ["five"])
    pid = desk.pid()
    before = desk.status("voluntary_ctxt_switches")
    waiting = desk.call(stays=True)
    time.sleep(3)
    turns = desk.status("voluntary_ctxt_switches") - before
    # Of them, some for the call itself and for asking the bus for the number.
    check("at rest, with the call waiting, it sleeps", turns < 12 and desk.pid() == pid, turns)


def ends(desk):
    """The program is killed, and the bus goes."""
    desk.be_front_end()
    desk.add(CHAT, "a", "lost")
    until(lambda: desk.answers.calls)
    run, pid = desk.call()["parameters"]["run"], desk.pid()
    os.kill(pid, signal.SIGKILL)
    until(lambda: has_ended(pid))
    until(lambda: desk.bus.call("org.freedesktop.DBus", "org.freedesktop.DBus", "NameHasOwner", GLib.Variant("(s)", (NAME,)), path="/org/freedesktop/DBus") == (False,))
    desk.stored = {"run": run, "stored": 1}
    desk.add(CHAT, "b", "after")
    seen = desk.take()
    check("killed: the next notice starts it, in another run, and what is stored of the last one means nothing", seen == ["after"] and desk.stored["run"] != run, (seen, run, desk.stored))
    pid = desk.pid()
    desk.bus.daemon.kill()
    check("the bus goes: it ends", until(lambda: has_ended(pid), 5))
    check("and says why", "the session bus went away" in desk.bus.log.read_text())


def shut_out(desk):
    """The program as it is shipped."""
    group = Path("/proc/self/cgroup").read_text()
    is_person = f"/user.slice/user-{os.getuid()}.slice/" in group
    desk.be_front_end()
    desk.add(CHAT, "a", "one")
    seen = desk.call()
    if is_person:
        check("a program of the person's: served", "parameters" in seen and not error(seen), seen)
        print("NOT RUN: who is no program of the person's, for this one is")
    else:
        check("a program that is in no login session: refused", error(seen) == "com.rougeos.AppNotices.NotAllowed", seen)
        for _ in range(50):
            desk.call()
        lines = [line for line in desk.bus.log.read_text().splitlines() if "caller refused" in line]
        check("and the log says so once", len(lines) == 1, lines)


INSIDE = """
import json, sys
from gi.repository import Gio, GLib
flags = Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION
bus = Gio.DBusConnection.new_for_address_sync(sys.argv[1], flags, None, None)
def call(interface, method, arguments):
    try:
        bus.call_sync("org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop", interface, method, arguments, None, 0, 30000, None)
        return "done"
    except GLib.Error as error:
        return error.message
if len(sys.argv) > 2:
    print(call("org.freedesktop.host.portal.Registry", "Register", GLib.Variant("(sa{sv})", (sys.argv[2], {}))), flush=True)
for line in sys.stdin:
    word, id = line.split()
    notice = {"title": GLib.Variant("s", "sesame " + id), "body": GLib.Variant("s", "text"), "icon": GLib.Variant("(sv)", ("themed", GLib.Variant("as", ["mail-unread"])))}
    print(call("org.freedesktop.portal.Notification", word, GLib.Variant("(sa{sv})", (id, notice)) if word == "AddNotification" else GLib.Variant("(s)", (id,))), flush=True)
"""


def through(desk):
    """An app, and the real front end. The newer ones take a program's own word for its id."""
    apps = desk.work / "home/.local/share/applications"
    apps.mkdir(parents=True)
    for app in (CHAT, NEWS):
        (apps / f"{app}.desktop").write_text("[Desktop Entry]\nType=Application\nName=An app\nExec=true\n")
    script = desk.work / "inside.py"
    script.write_text(INSIDE)
    seconds = timed(lambda: desk.bus.call(FRONT, "org.freedesktop.DBus.Peer", "Ping", timeout=30000))
    check("the front end starts with it, and at once", seconds < 5, f"{seconds:.1f} s")
    interfaces = desk.bus.call(FRONT, "org.freedesktop.DBus.Introspectable", "Introspect")[0]
    has_registry = "org.freedesktop.host.portal.Registry" in interfaces
    def program(app, instance):
        if not has_registry:
            return sandboxed(desk.bus, app, instance, script)
        started = subprocess.Popen([sys.executable, str(script), desk.bus.address, app], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(desk.bus.log, "a"), text=True, bufsize=1)
        started.stdout.readline()
        return started
    def say(process, line):
        process.stdin.write(line + "\n")
        return process.stdout.readline().strip()
    chat, news = program(CHAT, 1), program(NEWS, 2)
    try:
        said = say(chat, "AddNotification a")
        seen = desk.take(8)
        check("an app's notice: shown, under the app's id", seen == [f"{SECRET} a"] and desk.last[0]["app"] == CHAT, (said, seen))
        said = say(news, "AddNotification a"), say(chat, "AddNotification b")
        seen = desk.take(8)
        check("one that is not allowed is told the same, and is not shown", seen == [f"{SECRET} b"] and said == ("done", "done"), (said, seen))
        said = say(chat, "RemoveNotification b")
        seen = desk.take(8)
        check("taken back", seen == ["-b"], (said, seen))
    finally:
        chat.kill()
        news.kill()
    print(f"      (the ids {'as the programs say them' if has_registry else 'of their sandboxes'})")


STEPS = [starts, allowed, slow, front_ends, flood, away, fetched, ends, shut_out, through]


def run(step, program, front_end):
    with tempfile.TemporaryDirectory(prefix="rouge-notices-check-") as work:
        desk = Desktop(Path(work), program, front_end if step is through else None)
        desk.program = program
        try:
            step(desk)
        except Exception as error:
            check(f"the step ran to its end ({type(error).__name__}: {error}, line {error.__traceback__.tb_next.tb_lineno if error.__traceback__.tb_next else '?'})", False)
        finally:
            desk.close()
            log = desk.bus.log.read_text() if desk.bus.log.exists() else ""
        # (The older front end's own words of an app's are not ours to keep out.)
        ours = [line for line in log.splitlines() if line.startswith("rouge-portal-notices:")]
        check("no word of a notice is in its log", not any(SECRET in line for line in ours) and "panicked" not in log, [line for line in ours if SECRET in line])
        if failures and failures != run.told:
            run.told = list(failures)
            print("the programs' log\n" + log[-3000:])


run.told = []


def main():
    if sys.argv[1:2] == ["--start"]:
        start(*sys.argv[2:])
    parser = argparse.ArgumentParser()
    parser.add_argument("--program", required=True, type=Path)
    parser.add_argument("--as-shipped", type=Path)
    parser.add_argument("--only", action="append", choices=[step.__name__ for step in STEPS])
    parser.add_argument("--no-front-end", action="store_true")
    options = parser.parse_args()
    front_end = None if options.no_front_end else next((path for path in FRONT_ENDS if os.access(path, os.X_OK)), None)
    if not front_end and not options.no_front_end:
        sys.exit("no xdg-desktop-portal here (--no-front-end if that is known)")
    for step in STEPS:
        if options.only and step.__name__ not in options.only:
            continue
        if (step is through and not front_end) or (step is shut_out and not options.as_shipped):
            print(f"\nNOT RUN: {step.__name__}", flush=True)
            continue
        print(f"\n{step.__name__}", flush=True)
        program = options.as_shipped if step is shut_out else options.program
        print(f"      {timed(lambda: run(step, program.resolve(), front_end)):.1f} s", flush=True)
    print(f"\n{len(failures)} failed: {'; '.join(failures)}" if failures else "\nall passed", flush=True)
    sys.exit(bool(failures))


if __name__ == "__main__":
    main()
