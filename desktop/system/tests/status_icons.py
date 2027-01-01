"""The helper's statusIcons family against stand-in apps on a private bus (T2301).

    python3 tests/status_icons.py TARGET_DIR

TARGET_DIR holds kit-system-fake-helper and kit-system-fake-status-app (cargo's release folder). The
control groups of the apps' processes are a file (KIT_FAKE_GROUPS), and the facts of their sandboxes
are written as Flatpak writes them. Prints one PASS or FAIL line a case, and exits non-zero on any
FAIL. The cases: the name taken by another and given back; whose an icon is (by its sandbox, by a
name, by two connections of one instance, never another's, never a program's outside a sandbox), and
that an app does not learn from the answers who else runs;
what is kept over a restart of the desktop, and that a kept line gets nobody more than asking does; that none
of these is lost by a long name, a write that fails, a call that comes early or a bus that does not answer;
when they are whole, with 32 icons whose apps do not answer;
what is shown of it (title, state, picture) and what is not; when it goes; what an app is told of the
others; an app that never answers, one that falls silent, one that speaks without end, one that
registers and lets go without end, one that registers from hundreds of connections at once; what must
not lose an icon; an app's own menu, read while it is open, pressed once, and what an app that does not answer or
says too much can do with it; the limits of icons, texts, calls and pictures, with the helper's memory at its peak;
the helper at rest; and a bus that follows no more icons.
"""
import base64, json, os, re, select, signal, socket, struct, subprocess, sys, tempfile, threading, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "kit", "tests", "lib"))
from threads import threads_of  # noqa: E402

target = sys.argv[1]
WATCHER = "org.kde.StatusNotifierWatcher"
LIST = "RegisteredStatusNotifierItems"
failed = 0


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} status_icons.{name}{': ' + str(detail)[:600] if detail != '' else ''}", flush=True)
    failed += not ok


class Lines:
    """A process's lines, in and out."""

    def __init__(self, args, env, before=None, stderr=None):
        self.proc = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=stderr, env=env, preexec_fn=before)
        self.fd, self.buf = self.proc.stdout.fileno(), b""

    def next(self, timeout=10.0):
        end = time.monotonic() + timeout
        while b"\n" not in self.buf:
            left = end - time.monotonic()
            if left <= 0 or not select.select([self.fd], [], [], left)[0]:
                return None
            chunk = os.read(self.fd, 1 << 20)
            if not chunk:
                return None
            self.buf += chunk
        line, self.buf = self.buf.split(b"\n", 1)
        return line.decode()

    def begin(self, message):
        self.proc.stdin.write((json.dumps(message) + "\n").encode())
        self.proc.stdin.flush()


state = tempfile.mkdtemp(prefix="t2301-status-")
address = f"unix:path={state}/bus"
daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-address=1", "--print-pid=1",
                         f"--address={address}"], capture_output=True, text=True, check=True)
bus_pid = int(daemon.stdout.split()[1])
SLICE = f"/user.slice/user-{os.getuid()}.slice/user@{os.getuid()}.service/app.slice"
groups = os.path.join(state, "groups")
open(groups, "w").close()
env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address, XDG_RUNTIME_DIR=state, MALLOC_ARENA_MAX="2",
           KIT_FAKE_UNITS=state, KIT_FAKE_GROUPS=groups)
log = open(os.path.join(state, "log"), "w+b")
apps = []
instances = 100


class App(Lines):
    """A stand-in app in a sandbox of its own; with `group`, in that group and with no sandbox's facts."""

    def __init__(self, name, group=None):
        global instances
        instances += 1
        self.id = f"org.example.{name}"
        facts = os.path.join(state, ".flatpak", str(instances))
        its_group = group or f"{SLICE}/app-flatpak-{self.id}-{instances}.scope"
        if not group:
            os.makedirs(facts)
            with open(os.path.join(facts, "info"), "w") as f:
                f.write(f"[Application]\nname={self.id}\nruntime=runtime/org.example.Platform/x86_64/1\n")

        def join():
            # In its group before it is on the bus.
            with open(groups, "a") as f:
                f.write(f"{os.getpid()} {its_group}\n")
            if not group:
                with open(os.path.join(facts, "pid"), "w") as f:
                    f.write(str(os.getpid()))
        super().__init__([os.path.join(target, "kit-system-fake-status-app")], env, join)
        apps.append(self)
        self.names = [self.next().split()[1]]
        self.heard = []

    def do(self, timeout=20.0, **message):
        """What it prints until the change is made."""
        self.begin(message)
        said = []
        while (line := self.next(timeout)) != "set":
            assert line is not None, f"{self.id} does not answer {message}"
            if line.startswith("is "):
                self.names.append(line.split()[1])
            (self.heard if line.startswith("heard ") else said).append(line)
        return said

    def icon(self, path="/a", **says):
        self.do(icon=path, says=says)

    def is_read(self, said, path="/a"):
        """Waits until a read of the icon has begun, if that is not in what it said already."""
        begun = f"read {path} Status"
        while begun not in said:
            said = [self.next(10)]
            assert said != [None], f"{self.id} is not read"

    def quit(self):
        self.proc.kill()
        self.proc.wait()


def pixmap(*sent):
    return {"pictures": [list(one) for one in sent]}


class Between:
    """Between a helper and the bus. The first time the helper says `word`, that goes no further until `go`, so
    that it has no answer; with `is_all`, nor does anything after it."""

    def __init__(self, word=None):
        self.said, self.heard, self.is_held, self.may_go = b"", b"", threading.Event(), threading.Event()
        self.word, self.is_all, self.aside = word, False, None
        place = os.path.join(state, f"between-{time.monotonic_ns()}")
        door = socket.socket(socket.AF_UNIX)
        door.bind(place)
        door.listen(1)
        self.address = f"unix:path={place}"
        threading.Thread(target=self.run, args=(door,), daemon=True).start()

    def run(self, door):
        its, _ = door.accept()
        self.bus = socket.socket(socket.AF_UNIX)
        self.bus.connect(f"{state}/bus")
        threading.Thread(target=self.pass_on, args=(self.bus, its), daemon=True).start()
        self.pass_on(its, self.bus)

    def next_of(self, one):
        """A line of the greeting or a whole message, with the descriptors that came with it: they are taken to
        be of the message that is read as they come."""
        fds = []

        def read(count):
            got = b""
            while len(got) < count:
                more, its, _, _ = socket.recv_fds(one, count - len(got), 64)
                fds.extend(its)
                if not more:
                    raise EOFError
                got += more
            return got
        data = read(1)
        if data == b"l":
            data += read(15)
            body, _, fields = struct.unpack_from("<III", data, 4)
            return data + read((fields + 7) // 8 * 8 + body), fds
        while not data.endswith(b"\n"):
            data += read(1)
        return data, fds

    def pass_on(self, one, other):
        try:
            while True:
                data, fds = self.next_of(one)
                if other is self.bus:
                    self.said += data
                    if self.word and self.word in data:
                        self.word = None
                        self.aside = None if self.is_all else data
                        self.is_held.set()
                        if not self.is_all:
                            continue
                        self.may_go.wait()
                else:
                    self.heard += data
                sent = socket.send_fds(other, [data], fds)
                other.sendall(data[sent:])
                for fd in fds:
                    os.close(fd)
        except (OSError, EOFError):
            pass
        # (Closing one would not end the other thread's wait on it, and the bus would go on to see the helper.)
        for end in (one, other):
            try:
                end.shutdown(socket.SHUT_RDWR)
            except OSError:
                pass

    def hold_all(self, word):
        self.is_all, self.word = True, word

    def go(self):
        if self.aside:
            self.bus.sendall(self.aside)
        self.may_go.set()

    def name(self):
        """The helper's own on the bus, which is the first that it hears."""
        return re.search(rb":1\.\d+", self.heard)[0].decode()


def comes(is_right, timeout=3.0):
    end = time.monotonic() + timeout
    while not is_right() and time.monotonic() < end:
        time.sleep(0.02)
    return is_right()


class Helper(Lines):
    def __init__(self, between=None):
        its = dict(env, DBUS_SESSION_BUS_ADDRESS=between.address) if between else env
        self.log_from = os.fstat(log.fileno()).st_size
        super().__init__([os.path.join(target, "kit-system-fake-helper"), "statusIcons"], its, stderr=log)
        self.lines, self.icons = [], None
        self.menus, self.answers, self.writes = [], {}, 0
        report(json.loads(self.next()) == {"protocol": 1, "family": "statusIcons"}, "first-line")

    def read(self, timeout):
        line = self.next(timeout)
        if line is None:
            return None
        got = json.loads(line)
        if "write" in got:
            self.answers[got["write"]] = got["result"]
            return self.icons
        if got["source"] == "statusIcons.menu":
            self.menus.append((time.monotonic(), got["value"], len(line.encode())))
            return self.icons
        assert got["source"] == "statusIcons.items", got
        self.lines.append((time.monotonic(), line))
        self.icons = got["value"]["icons"] if got["state"] == "value" else got["state"]
        self.is_whole = got["state"] == "value" and got["value"]["isWhole"]
        return self.icons

    def until(self, is_right, timeout=3.0):
        """Whether it comes to say what `is_right` takes, and how long that took. What it said last counts."""
        begun = time.monotonic()
        while not (self.icons is not None and is_right(self.icons)):
            left = begun + timeout - time.monotonic()
            if left <= 0 or self.read(left) is None:
                return None
        return time.monotonic() - begun

    def comes(self, is_right, timeout=3.0):
        """The same of what `is_right` looks at itself."""
        begun = time.monotonic()
        while not is_right():
            left = begun + timeout - time.monotonic()
            if left <= 0:
                return None
            self.read(left)
        return time.monotonic() - begun

    def send(self, **value):
        """A write to the menu, whose number in `answers` it returns."""
        self.writes += 1
        self.begin({"write": "statusIcons.menu", "id": self.writes, "value": value})
        return self.writes

    def write(self, **value):
        """The same, and what is answered."""
        sent = self.send(**value)
        self.comes(lambda: sent in self.answers)
        return self.answers.get(sent)

    def menu(self):
        return self.menus[-1][1] if self.menus else None

    def end(self):
        self.proc.stdin.close()
        self.proc.wait(5)

    def quiet(self, seconds):
        """The lines of so many seconds."""
        end, before = time.monotonic() + seconds, len(self.lines)
        while (left := end - time.monotonic()) > 0:
            self.read(left)
        return [line for _, line in self.lines[before:]]

    def memory(self, name):
        with open(f"/proc/{self.proc.pid}/status") as f:
            return next(int(l.split()[1]) for l in f if l.startswith(name + ":"))

    def forget_peak(self):
        with open(f"/proc/{self.proc.pid}/clear_refs", "w") as f:
            f.write("5")


def of(icons, app):
    return [icon for icon in icons if isinstance(icon, dict) and icon["app"] == app.id]


def titles(app):
    return lambda icons: [icon["title"] for icon in of(icons, app)]


def shows(app, *expected):
    return lambda icons: titles(app)(icons) == list(expected)


def rgba(side, *pixel):
    return {"side": side, "pixels": base64.b64encode(bytes(pixel) * (side * side)).decode()}


DENIED = "refused org.freedesktop.DBus.Error.AccessDenied"
LIMITS = "refused org.freedesktop.DBus.Error.LimitsExceeded"
INVALID = "refused org.freedesktop.DBus.Error.InvalidArgs"

try:
    # The name is another's at first.
    other = App("Other", group=f"{SLICE}/app-org.example.Other.service")
    report(other.do(take=WATCHER) == ["taken"], "the-stand-in-has-the-name")
    helper = Helper()
    first = helper.read(5)
    other.do(release=WATCHER)
    took = helper.until(lambda icons: icons == [], 10)
    report(first == "unknown" and took is not None, "a-name-that-is-anothers-is-unknown-and-had-later", (first, took))
    report(other.do(take=WATCHER) == ["not taken"], "nobody-takes-the-name-over")

    # Whose it is, and what is shown.
    chat = App("Chat")
    chat.icon(Title="Chat\n\u202e3 new", Status="Active", Id="org.example.Bank", IconPixmap=pixmap((16, 16, [255, 9, 9, 9]), (32, 32, [255, 1, 2, 3])))
    said = chat.do(register="/a")
    # An app that takes over 2 s to answer is shown without its words, and asked again 2 s later: a busy
    # machine can stop this first one for as long.
    took = helper.until(shows(chat, "Chat 3 new"), 10)
    icon = (of(helper.icons, chat) or [{}])[0]
    report(said == ["done"] and took is not None and icon.get("state") == "active" and icon.get("picture") == rgba(32, 1, 2, 3, 255)
           and sorted(icon) == ["app", "id", "picture", "state", "title"], "an-icon-is-shown-as-its-sandboxs", (said, took, {**icon, "picture": None}))
    report(chat.do(register="/a") == ["done"] and helper.quiet(1) == [], "registered-once-more-it-is-the-same")

    sync = App("Sync")
    sync.icon("/StatusNotifierItem", Title="Sync", Status="Active")
    named = "org.kde.StatusNotifierItem-2-1"
    said = sync.do(take=named) + sync.do(register=named)
    report(said == ["taken", "done"] and helper.until(shows(sync, "Sync")) is not None, "an-icon-given-by-a-name", said)
    sync.do(release=named)
    report(helper.until(shows(sync)) is not None, "it-goes-with-its-name")
    said = sync.do(take=named) + sync.do(register=named)
    report(said == ["taken", "done"] and helper.until(shows(sync, "Sync")) is not None, "and-comes-back-with-it", said)
    sync.do(release=named)
    helper.until(shows(sync))
    sync.do(connect=1)
    said = sync.do(register=sync.names[1])
    report(said == ["done"] and helper.until(shows(sync, "Sync")) is not None, "an-icon-on-another-connection-of-the-app", said)

    # The desktop starts again, and no app registers anew.
    kept_file = os.path.join(state, "rouge-status-icons")

    def kept():
        with open(kept_file) as f:
            return f.read().splitlines()

    its, gone, shy = App("Its"), App("Gone"), App("Shy")
    for app in (its, gone, shy):
        app.icon("/StatusNotifierItem", Title=app.id)
    other.icon("/StatusNotifierItem", Title="Other")
    its.do(take="org.example.Its", register="org.example.Its")
    helper.until(shows(its, its.id))
    gone.do(register=gone.names[0])
    helper.until(shows(gone, gone.id))
    stay = [f"{chat.names[0]} /a", f"{sync.names[1]} /StatusNotifierItem", f"{its.names[0]} org.example.Its"]
    lines, mode = kept(), oct(os.stat(kept_file).st_mode & 0o777)
    report(lines == stay + [f"{gone.names[0]} /StatusNotifierItem"] and mode == "0o600", "each-icon-is-kept-for-the-account-alone", (lines, mode))
    took = helper.until(lambda _: helper.is_whole, 15)
    report(took is not None, "with-nothing-kept-they-are-whole-too", took)
    helper.end()
    gone.quit()
    # (Lines that nobody's icon made: a program's outside a sandbox, another app's by the chat app, and none.)
    with open(kept_file, "ab") as f:
        f.write(f"{other.names[0]} /StatusNotifierItem\n{chat.names[0]} {shy.names[0]}/StatusNotifierItem\n".encode() + b"\xff\n\n:1\n")
    helper = Helper()
    begun = time.monotonic()
    took = helper.until(lambda icons: isinstance(icons, list) and len(icons) >= 3, 5)
    back = [icon["app"] for icon in helper.icons or []]
    report(took is not None and back == [chat.id, sync.id, its.id], "they-are-back-after-a-restart-in-their-order", (back, took))
    was_whole = helper.is_whole
    helper.until(lambda _: helper.is_whole, 15)
    took = time.monotonic() - begun
    report(not was_whole and helper.is_whole and 9.5 < took < 13, "and-whole-ten-seconds-later", (was_whole, helper.is_whole, round(took, 1)))
    report([icon["app"] for icon in helper.icons] == back and kept() == stay, "a-line-gets-nobody-more-than-asking-does", (helper.icons and [icon["app"] for icon in helper.icons], kept()))
    said = chat.do(register="/a") + sync.do(register=sync.names[1])
    report(said == ["done"] * 2 and helper.quiet(1) == [] and kept() == stay, "one-that-registers-anew-is-the-same", (said, kept()))
    its.quit()
    helper.until(shows(its))
    report(kept() == stay[:2], "one-that-went-is-kept-no-more", kept())
    shy.quit()

    # What could not be written, and names of which some are too long to be written with the usual path.
    fresh, long, byname = App("Fresh"), App("Long"), App("ByName")
    for app in (fresh, long, byname):
        app.icon("/StatusNotifierItem", Title=app.id)
    os.chmod(state, 0o500)
    fresh.do(register=fresh.names[0])
    helper.until(shows(fresh, fresh.id))
    meanwhile = kept()
    os.chmod(state, 0o700)
    fresh.do(register=fresh.names[0])
    now = stay[:2] + [f"{fresh.names[0]} /StatusNotifierItem"]
    report(comes(lambda: kept() == now) and meanwhile == stay[:2], "what-could-not-be-written-is-at-the-next-change", (meanwhile, kept()))
    long.do(connect=2)
    said = [long.do(**{"from": at}, take=name, register=name) for at, name in enumerate(f"org.example.{'n' * (length - 12)}" for length in (236, 237, 255))]
    shown = helper.until(shows(long, *[long.id] * 3))
    byname.do(take="org.example.ByName", register="org.example.ByName")
    helper.until(shows(byname, byname.id))
    helper.end()
    helper = Helper()
    took = helper.until(lambda icons: isinstance(icons, list) and len(icons) >= 7, 5)
    back = [icon["app"] for icon in helper.icons]
    report(said == [["taken", "done"]] * 3 and shown is not None and back == [chat.id, sync.id, fresh.id] + [long.id] * 3 + [byname.id],
           "an-icon-by-the-longest-name-is-back-too", (said, back, took))
    long.quit()
    helper.until(shows(long))

    # One that asks before the helper has read what was kept.
    before = kept()
    helper.end()
    between = Between(b"RequestName")
    helper = Helper(between)
    between.is_held.wait(10)
    soon = App("Soon")
    soon.icon(Title=soon.id)
    soon.begin({"register": "/a", "at": between.name()})
    early, meanwhile = soon.next(1.5), kept()
    between.go()
    said = [early, soon.next(5), soon.next(5)]
    helper.until(lambda icons: isinstance(icons, list) and len(icons) >= 5, 5)
    back = [icon["app"] for icon in helper.icons]
    order = [chat.id, sync.id, fresh.id, byname.id, soon.id]
    report(said == [None, "done", "set"] and meanwhile == before and back == order, "one-that-asks-early-waits-for-those-that-were-kept", (said, back))

    # A bus that does not answer where a name is.
    before = kept()
    helper.end()
    helper = Helper(Between(b"GetNameOwner"))
    begun = time.monotonic()
    first = helper.until(lambda icons: isinstance(icons, list) and len(icons) >= 4, 5)
    others = [icon["app"] for icon in helper.icons]
    helper.until(shows(byname, byname.id), 12)
    took = time.monotonic() - begun
    back = [icon["app"] for icon in helper.icons]
    report(first is not None and byname.id not in others and back == order and 6.5 < took < 10 and kept() == before,
           "one-that-the-bus-did-not-answer-for-is-looked-up-once-more", (others, back, round(took, 1), kept() == before))

    # Whole only once each was read: with 32 icons whose apps do not answer, or late, or that there is none yet,
    # or that speak without end.
    mutes = [App(f"Mute{n}") for n in range(6)]
    slow, loudly = App("Slow"), App("Loudly")
    for app, paths in [*((mute, "abcd") for mute in mutes[:5]), (mutes[5], "ab"), (slow, "abcd"), (loudly, "a")]:
        for path in paths:
            app.icon(f"/{path}", Title=path)
            app.do(register=f"/{path}")
    all_there = helper.until(lambda icons: len(icons) == 32 and all(icon["title"] for icon in icons))
    for mute in mutes:
        mute.do(hold=True)
    for app, paths in ((slow, "abcd"), (loudly, "a")):
        for path in paths:
            app.do(icon=f"/{path}", says=None)
        app.do(slow=1800, sayReads=True)
    helper.end()
    between = Between()
    helper = Helper(between)
    helper.until(lambda icons: isinstance(icons, list), 5)
    begun = time.monotonic()
    loudly.is_read([])
    loudly.do(signal="NewTitle", icon="/a", times=300)
    loudly.do(slow=0)
    loudly.icon(Title="Loudly")
    reads = set()
    while len(reads) < 4:
        reads.add(slow.next(15))
    for path in "abcd":
        slow.icon(f"/{path}", Title=path)
    helper.until(shows(loudly, "Loudly"), 15)
    loud = time.monotonic() - begun
    loudly.icon(Title="Meanwhile")
    helper.until(lambda _: helper.is_whole, 35)
    took = time.monotonic() - begun
    there = len(helper.icons)
    report(all_there is not None and helper.is_whole and there == 32 and 13 < took < 31, "they-are-whole-once-each-of-32-was-read", (there, round(took, 1), sorted(reads)))
    report(loud < 8, "a-first-read-is-not-put-off", round(loud, 1))
    report(helper.until(shows(loudly, "Meanwhile"), 5) is not None, "and-what-it-said-meanwhile-is-read-too", titles(loudly)(helper.icons))
    for app in (*mutes, slow, loudly, fresh, byname, soon):
        app.quit()
    helper.until(lambda icons: len(icons) == 2)

    # What the bus is asked to send and did not answer for is taken back.
    late = App("LateRule")
    late.icon(Title="Late")
    between.hold_all(b"AddMatch")
    late.begin({"register": "/a"})
    is_held = between.is_held.wait(5)
    time.sleep(2.3)
    between.go()
    said = [late.next(5), late.next(5)]
    rule = f"arg0='{late.names[0]}'".encode()
    comes(lambda: between.said.count(rule) >= 2)
    after = between.said[between.said.find(rule) + len(rule):]
    report(is_held and said == [LIMITS, "set"] and between.said.count(rule) == 2 and 0 <= after.find(b"RemoveMatch") < after.find(rule),
           "a-rule-with-no-answer-is-taken-back", (said, between.said.count(rule)))
    late.quit()
    helper.end()
    helper = Helper()
    helper.until(lambda icons: isinstance(icons, list) and len(icons) == 2, 5)
    # (What is kept has the connection that an icon is on, not the one that registered it.)
    listed = sync.do(ask=LIST) + sync.do(register=sync.names[1]) + sync.do(ask=LIST)
    report(listed == ["told []", "done", f'told ["{sync.names[1]}/StatusNotifierItem"]'], "registered-anew-it-is-in-the-list-of-who-did", listed)

    # (Each is refused by what it is: the icon is there, and would be shown.)
    said = chat.do(register=sync.names[1]) + chat.do(register=f"{sync.names[1]}/StatusNotifierItem") + chat.do(register=WATCHER)
    report(said == [DENIED] * 3, "never-anothers-icon", said)
    # (Four of each, so that how long they take can be told too: more is counted against the app.)
    other.do(take="org.example.Taken")
    nosy = App("Nosy")
    nosy.icon("/StatusNotifierItem", Title="Nosy")
    said, lasted = {}, {}
    for name in ["org.example.Taken", "org.example.Nobody"] * 4:
        begun = time.monotonic()
        said.setdefault(name, []).extend(nosy.do(register=name))
        lasted.setdefault(name, []).append(round((time.monotonic() - begun) * 1000, 2))
    report(list(said.values()) == [[DENIED] * 4] * 2, "a-name-that-nobody-has-gets-the-same-answer-as-anothers", (said, "ms", lasted))
    said = nosy.do(register=nosy.names[0])
    report(said == [LIMITS], "what-is-refused-is-counted-too", said)
    nosy.quit()
    eager = App("Eager")
    eager.icon(Title="Eager")
    said = eager.do(register="/a", times=9)
    report(said == ["done"] * 8 + [LIMITS], "and-what-is-registered-again", said)
    helper.until(shows(eager, "Eager"))
    eager.quit()
    helper.until(shows(eager))
    twin = App("Sync")
    twin.icon("/StatusNotifierItem", Title="Twin")
    said = sync.do(register=twin.names[0])
    report(said == [DENIED], "nor-one-of-another-instance-of-the-app", said)
    twin.quit()
    other.icon(Title="Other")
    said = other.do(register="/a")
    report(said == [DENIED], "no-icon-for-a-program-outside-a-sandbox", said)
    liar = App("Liar")
    liar.icon(Title="Liar")
    with open(os.path.join(state, ".flatpak", str(instances), "info"), "w") as f:
        f.write("[Application]\nname=org.example.Bank\n")
    said = liar.do(register="/a")
    report(said == [DENIED], "nor-where-the-sandboxs-facts-say-another", said)
    liar.quit()
    said = [chat.do(register=text)[0] for text in ("", "/a/", "a", "org.example.a b", "/" + "a" * 300, "/" + "a" * 5000)]
    report(said == [INVALID] * 6, "an-address-that-is-none", said)

    # What an app is told.
    own = chat.do(ask=LIST)
    report(own == [f'told ["{chat.names[0]}/a"]'], "an-app-is-told-of-its-own-icons-only", own)
    got = json.loads(chat.do(ask="*")[0].removeprefix("told "))
    report(got == {LIST: [f"{chat.names[0]}/a"], "IsStatusNotifierHostRegistered": True, "ProtocolVersion": 0}, "all-its-properties", got)
    got = other.do(ask=LIST)
    report(got == ["told []"], "a-program-with-none-is-told-of-none", got)
    got = chat.do(ask="Introspect")[0]
    report(LIST in got and "RegisterStatusNotifierItem" in got, "it-says-what-it-takes", len(got))
    got = chat.do(host="org.example.Host") + chat.do(ask="NoSuch")
    report(got == [DENIED, INVALID], "nobody-is-a-host", got)
    got = chat.do(ask="#")
    report(got == [INVALID], "what-is-no-interface-has-no-properties", got)
    # (Seen to hear first, so that what it does not hear later was not said.)
    chat.do(listen=True)
    other.do(signal="NewTitle", icon="/StatusNotifierWatcher")
    chat.do(ask=LIST)
    report(chat.heard == ["heard NewTitle"], "the-stand-in-hears-what-is-said-there", chat.heard)
    chat.heard.clear()

    # What it says later.
    chat.icon(Title="Chat", Status="NeedsAttention", IconPixmap=pixmap((32, 32, [255, 1, 2, 3])), AttentionIconPixmap=pixmap((32, 32, [255, 200, 0, 0])))
    quiet = helper.quiet(1)
    chat.do(signal="NewStatus", icon="/a")
    took = helper.until(lambda icons: [i["state"] for i in of(icons, chat)] == ["attention"])
    got = of(helper.icons, chat)[0]
    report(quiet == [] and took is not None and got["picture"] == rgba(32, 200, 0, 0, 255) and got["title"] == "Chat", "a-change-is-read-once-it-is-said", (quiet, took))
    chat.icon(Title="Chat", Status="Passive", IconPixmap=pixmap((32, 32, [255, 1, 2, 3])))
    chat.do(signal="NewStatus", icon="/a")
    report(helper.until(lambda icons: [i["state"] for i in of(icons, chat)] == ["passive"]) is not None, "one-that-is-passive-says-so")
    before = helper.icons
    for app in (sync, other):
        app.do(signal="NewTitle", icon="/a", to=WATCHER)
    report(helper.quiet(1) == [] and helper.icons == before, "what-is-said-of-anothers-icon-changes-nothing")

    # What is no picture, and what is no text.
    def shown_as(**says):
        """The icon of the app Chat once it says that, known by a title it did not have before."""
        shown_as.count += 1
        before = titles(chat)(helper.icons)
        chat.icon(**{"Title": f"Shown {shown_as.count}", "Status": "Active", **says})
        chat.do(signal="NewIcon", icon="/a")
        took = helper.until(lambda icons: titles(chat)(icons) != before, 5)
        return took is not None and of(helper.icons, chat)[0]
    shown_as.count = 0
    big = shown_as(IconPixmap=pixmap((16, 16, [255, 9, 9, 9]), (256, 256, [255, 4, 5, 6]), (128, 128, [255, 7, 8, 9])))
    report(big and big["picture"] == rgba(48, 7, 8, 9, 255), "a-large-picture-is-made-smaller")
    none = {}
    for name, sent in {"fewer-bytes": pixmap((32, 32, [255, 1, 2, 3], 4095)), "no-size": pixmap((0, 0, [255, 1, 2, 3], 4096)),
                       "less-than-none": pixmap((-32, -32, [255, 1, 2, 3], 4096)), "past-the-largest": pixmap((513, 1, [255, 1, 2, 3])),
                       "not-seen": pixmap((32, 32, [0, 255, 255, 255])), "a-word": "picture", "a-number": 7}.items():
        got = shown_as(IconPixmap=sent)
        none[name] = got and got["picture"]
    report(all(got is None for got in none.values()), "what-is-no-picture-is-none", none)
    got = shown_as(IconPixmap=pixmap((48, 48, [0, 1, 2, 3]), (64, 64, [255, 7, 8, 9])))
    report(got and got["picture"] == rgba(48, 7, 8, 9, 255), "one-that-is-not-seen-gives-way-to-one-that-is", got and got["title"])
    longest = shown_as(Title="x" * 1000)
    past = shown_as(Title="y" * 5000)
    report(longest and len(longest["title"]) == 128 and past and past["title"] is None, "a-title-has-an-end", (longest and longest["title"], past and past["title"]))

    helper.quiet(0.5)
    helper.forget_peak()
    before = helper.memory("VmHWM")
    got = [shown_as(IconPixmap=sent) for sent in ({"bytes": 3_900_000}, {"bytes": 12_000_000}, pixmap((512, 512, [255, 1, 1, 1]), (512, 512, [255, 1, 1, 1]), (512, 512, [255, 1, 1, 1])),
                                                   pixmap((1, 1, [255, 1, 1, 1], 3_900_000)))]
    grown = (helper.memory("VmHWM") - before) // 1024
    report([bool(one) and one["picture"] is not None for one in got] == [False, False, True, False] and grown < 64, "a-large-answer-costs-little-more-than-its-size", f"{grown} MB more at the peak")

    # One that does not answer.
    slow = App("Slow")
    slow.do(hold=True)
    slow.icon(Title="Slow")
    said = slow.do(register="/a")
    begun = time.monotonic()
    chat.icon(Title="Quick", Status="Active")
    chat.do(signal="NewTitle", icon="/a")
    quick = helper.until(shows(chat, "Quick"))
    is_before = of(helper.icons, slow) == []
    took = helper.until(shows(slow, None), 5)
    report(said == ["done"] and quick is not None and quick < 1 and is_before, "one-that-hangs-holds-up-nobody", (said, quick, is_before))
    report(took is not None and 1.5 < time.monotonic() - begun < 4, "and-is-shown-with-nothing-said", took)
    slow.do(hold=False)
    took = helper.until(shows(slow, "Slow"), 8)
    report(took is not None, "it-is-asked-again", took)
    slow.do(hold=True)
    slow.do(signal="NewTitle", icon="/a")
    quiet = helper.quiet(4)
    report(quiet == [] and shows(slow, "Slow")(helper.icons), "one-that-falls-silent-keeps-its-look", quiet)
    slow.quit()
    report(helper.until(shows(slow)) is not None, "it-goes-with-its-app")

    # An icon that is not there.
    said = sync.do(register="/nothing")
    quiet = helper.quiet(4)
    got = sync.do(ask=LIST)
    report(said == ["done"] and quiet == [] and got == [f'told ["{sync.names[1]}/StatusNotifierItem"]'], "one-that-is-not-there-is-never-shown", (said, quiet, got))
    chat.do(icon="/a", says=None)
    chat.do(signal="NewTitle", icon="/a")
    report(helper.until(shows(chat), 6) is not None, "one-that-is-taken-away-goes")

    # What must not lose an icon: an app registers it once, and does not ask again.
    again = App("Again")
    again.do(sayReads=True, late=True)
    again.is_read(again.do(register="/a"))
    # (The first answer is that it is not there. The second try is two seconds later.)
    again.do(late=False)
    again.is_read(again.do(late=True))
    again.icon(Title="Again")
    said = again.do(register="/a")
    again.do(late=False)
    took = helper.until(shows(again, "Again"), 5)
    # (Counted, it would be a first "not there", and the next try two seconds later.)
    report("done" in said and took is not None and took < 1.5, "an-answer-from-before-it-registered-again-does-not-count", (said, took))
    mute = App("Mute")
    mute.icon(Title="Mute")
    mute.do(register="/a")
    # (Not given up as early as others are: the app would go silent in the middle of its first read, and an icon
    # with no name is what that leaves. A machine that stands still for a moment is enough.)
    shown = helper.until(shows(mute, "Mute"), 10)
    mute.do(error="org.freedesktop.DBus.Error.NoReply")
    mute.do(signal="NewTitle", icon="/a")
    quiet = helper.quiet(4)
    report(shown is not None and quiet == [] and shows(mute, "Mute")(helper.icons), "one-that-is-not-reached-keeps-its-icon", (shown, quiet))
    early = App("Early")
    early.do(register="/a")
    early.do(signal="NewTitle", icon="/a")
    helper.quiet(1)
    early.icon(Title="Early")
    took = helper.until(shows(early, "Early"), 5)
    report(took is not None, "one-that-speaks-before-it-is-there-is-waited-for", took)
    moved = App("Moved")
    moved.icon("/StatusNotifierItem", Title="Moved")
    old, new = f"{named}1", f"{named}2"
    moved.do(take=old)
    moved.do(take=new)
    moved.do(register=old)
    helper.until(shows(moved, "Moved"))
    said = moved.do(register=new)
    moved.do(release=old)
    quiet = helper.quiet(1)
    is_kept = shows(moved, "Moved")(helper.icons)
    moved.do(release=new)
    took = helper.until(shows(moved))
    report(said == ["done"] and quiet == [] and is_kept and took is not None, "the-name-it-gave-last-is-the-one-that-counts", (said, quiet, is_kept, took))
    for app in (again, mute, early, moved):
        app.quit()
    assert helper.until(lambda icons: all(of(icons, app) == [] for app in (again, mute, early, moved))) is not None

    # The limits. (The apps of the first cases have spent of theirs.)
    many = []
    said = []
    for n in range(9):
        app = App(f"Many{n}")
        for path in "abcde":
            app.icon(f"/{path}", Title=path)
        many.append(app)
        said.append([app.do(register=f"/{path}")[0] for path in "abcde"])
    took = helper.until(lambda icons: len(icons) == 32, 15)
    here = 32 - len(of(helper.icons, sync))
    each = [len(of(helper.icons, app)) for app in many]
    report(all(row[4] == LIMITS for row in said), "an-app-has-four-at-most", said[0])
    report(took is not None and max(each) == 4 and sum(each) == here and said[8][:4].count(LIMITS) >= 3, "and-all-have-thirty-two", (took, each, said[8]))
    for app in many:
        app.quit()
    report(helper.until(lambda icons: all(of(icons, app) == [] for app in many), 5) is not None, "all-go-with-their-apps")

    # Without end.
    loud, calm = App("Loud"), App("Calm")
    for app in (loud, calm):
        app.icon(Title="At first")
        app.do(register="/a")
    assert helper.until(lambda icons: shows(loud, "At first")(icons) and shows(calm, "At first")(icons)) is not None
    loud.do(sayReads=True)
    begun, before = time.monotonic(), len(helper.lines)
    said = loud.do(titles=150, icon="/a")
    helper.quiet(1.0)
    lasted = time.monotonic() - begun
    lines, reads = len(helper.lines) - before, sum(line.endswith(" Status") for line in said)
    report(titles(loud)(helper.icons) == ["Title 149"] and lines <= lasted * 4 + 2 and reads <= lasted * 4 + 2, "one-that-changes-all-the-time-is-read-four-times-a-second", (lines, reads, round(lasted, 1)))
    loud.do(sayReads=False)
    time.sleep(4)
    loud.begin({"signal": "NewTitle", "icon": "/a", "times": 30_000})
    time.sleep(0.2)
    calm.icon(Title="Still here")
    calm.do(signal="NewTitle", icon="/a")
    took = helper.until(shows(calm, "Still here"), 10)
    report(took is not None and took < 2, "one-that-floods-holds-up-nobody", took)
    while loud.next(20) != "set":
        pass
    loud.icon(Title="Said meanwhile")
    began = time.monotonic()
    took = helper.until(shows(loud, "Said meanwhile"), 15)
    report(took is not None and took > 1, "it-is-read-once-it-is-heard-again", took)
    loud.quit()

    churn = App("Churn")
    churn.icon(Title="Churn")
    got = churn.do(timeout=60, churn=40)
    more = calm.do(register="/a")
    report(got == ["churned 8"] and more == ["done"], "one-that-comes-and-goes-without-end-is-refused", (got, more))
    churn.quit()

    crowd, late = App("Crowd"), App("Late")
    late.icon(Title="Late")
    # (All of it is there before the helper goes on: it would keep up with them as they come.)
    os.kill(helper.proc.pid, signal.SIGSTOP)
    crowd.do(timeout=60, crowd=200)
    late.begin({"register": "/a"})
    time.sleep(0.5)
    os.kill(helper.proc.pid, signal.SIGCONT)
    more = [late.next(), late.next()][:1]
    took = helper.until(shows(late, "Late"), 5)
    report(more == ["done"] and took is not None and len(of(helper.icons, crowd)) <= 4, "among-eight-hundred-at-once-anothers-waits-its-turn", (more, took))
    crowd.quit()
    late.quit()

    chat.icon(Title="Chat")
    chat.do(register="/a")
    helper.until(shows(chat, "Chat"), 5)
    heard = chat.do(ask=LIST)
    report(heard == [f'told ["{chat.names[0]}/a"]'] and chat.heard == [], "no-signal-tells-of-the-others", (heard, chat.heard))

    # The app's own menu.
    def is_at(opening, state, *titles):
        """Whether the menu is told so, with these rows."""
        def is_right():
            menu = helper.menu() or {}
            return menu.get("opening") == opening and menu["state"] == state and [row.get("title") for row in menu["items"]] == list(titles)
        return is_right

    def said_by(app, last, timeout=3.0):
        """What it prints up to this line; with None, until it prints no more."""
        said = []
        while last not in said and (line := app.next(timeout)) is not None:
            said.append(line)
        return said

    def menu_of(app, path="/a"):
        return next(icon["id"] for icon in of(helper.icons, app) if icon["title"] == path)

    ROWS = [{"id": 1, "label": "Show"}, {"id": 2, "label": "Away", "toggle-type": "checkmark", "toggle-state": 1},
            {"id": 3, "type": "separator"}, {"id": 4, "label": "Not now", "enabled": False},
            {"id": 5, "label": "More", "children": [{"id": 6, "label": "Inner"}]}]
    TITLES = ["Show", "Away", None, "Not now", "More"]
    talk, mute = App("Talk"), App("Mute")
    for app in (talk, mute):
        app.icon(Title="/a", Status="Active", Menu={"path": "/menu"})
        app.do(menuAt="/menu", menu=ROWS)
        app.do(register="/a")
    assert helper.until(lambda icons: shows(talk, "/a")(icons) and shows(mute, "/a")(icons), 5) is not None
    silent = talk.next(1)
    # (The next connection on this bus is the one that the menus are read on, and nobody else's.)
    before = int(App("Before").names[0][3:])
    result = helper.write(opening=1, open=menu_of(talk))
    took = helper.comes(is_at(1, "ready", *TITLES))
    said = said_by(talk, "GetLayout 0 6")
    after = int(App("After").names[0][3:])
    report(silent is None and result == "done" and took is not None and said == ["AboutToShow 0", "Event 0 opened", "GetLayout 0 6"], "a-menu-is-asked-for-as-it-opens-and-not-before", (silent, result, took, said))
    report(helper.menu() is not None and [row for row in helper.menu()["items"] if row["id"] in (2, 4, 5)] == [
        {"id": 2, "title": "Away", "mark": "checkmark", "isMarked": True}, {"id": 4, "title": "Not now", "isDisabled": True},
        {"id": 5, "title": "More", "isMenu": True, "items": [{"id": 6, "title": "Inner"}]}], "with-what-each-row-is", helper.menu())
    said = calm.do(register="/a", at=f":1.{before + 1}")
    report(after == before + 2 and said == ["silent"], "nobody-is-answered-where-menus-are-read", (before, after, said))
    talk.do(menuAt="/menu", menu=ROWS[:2], isSaid=True)
    took = helper.comes(is_at(1, "ready", "Show", "Away"))
    talk.do(menuAt="/menu", menu=ROWS, isSaid=True)
    again = helper.comes(is_at(1, "ready", *TITLES))
    report(took is not None and again is not None, "a-change-is-told", (took, again))

    # A press.
    said_by(talk, None, 0.5)
    tried = {"another opening": helper.write(opening=2, press=1, token="tok-0"), "cannot be chosen": helper.write(opening=1, press=4, token="tok-0"), "a line": helper.write(opening=1, press=3),
             "a menu": helper.write(opening=1, press=5), "never told": helper.write(opening=1, press=77)}
    result = [helper.write(opening=1, press=6, token="tok-1"), helper.write(opening=1, press=6, token="tok-2"), helper.write(opening=1, press=1), helper.write(opening=1, close=True)]
    told = said_by(talk, "Event 0 closed")
    said = [line for line in told if line.startswith("Event")]
    report(set(tried.values()) == {"refused"}, "only-a-row-that-was-shown-is-pressed", tried)
    report(result == ["done", "refused", "refused", "done"] and said == ["Event 6 clicked", "Event 0 closed"], "a-press-goes-once-and-before-the-close", (result, said))
    report([line for line in told if line.startswith(("token", "Event 6"))] == ["token /a tok-1", "Event 6 clicked"], "its-token-goes-to-the-icon-right-before-it", told)
    result = helper.write(opening=1, press=1)
    report(result == "refused" and helper.menu() is None and talk.next(1) is None, "nothing-is-left-of-a-closed-one", (result, helper.menu()))

    # None, and none any more.
    bare = App("Bare")
    bare.icon("/a", Title="/a")
    bare.icon("/b", Title="/b", Menu="/menu")
    bare.icon("/c", Title="/c", Menu={"path": "/nowhere"})
    for path in ("/a", "/b", "/c"):
        bare.do(register=path)
    helper.until(shows(bare, "/a", "/b", "/c"), 5)
    got = {}
    for opening, path in ((2, "/a"), (3, "/b"), (4, "/c")):
        helper.write(opening=opening, open=menu_of(bare, path))
        got[path] = helper.comes(is_at(opening, "none"))
    got["no such icon"] = helper.write(opening=5, open=99_999) == "refused" or None
    report(None not in got.values(), "one-that-has-no-menu-says-so", got)
    helper.write(opening=6, open=menu_of(talk))
    ready = helper.comes(is_at(6, "ready", *TITLES))
    said_by(talk, None, 0.5)
    talk.begin({"register": "/a"})
    anew = helper.comes(is_at(6, "none"))
    said = said_by(talk, None, 1)
    helper.write(opening=7, open=menu_of(bare, "/a"))
    helper.write(opening=8, open=menu_of(talk))
    ready = ready is not None and helper.comes(is_at(8, "ready", *TITLES)) is not None
    talk.do(icon="/a", says=None)
    talk.do(signal="NewTitle", icon="/a")
    gone = helper.comes(is_at(8, "none"), 6)
    report(ready and anew is not None and "Event 0 closed" in said and gone is not None, "it-ends-as-the-icon-is-another-or-gone", (ready, anew, said, gone))
    helper.write(opening=8, close=True)
    bare.quit()

    # An app that does not answer.
    mute.do(menuAt="/menu", slow=60_000)
    helper.write(opening=9, open=menu_of(mute))
    calm.icon(Title="Meanwhile")
    calm.do(signal="NewTitle", icon="/a")
    took = helper.until(shows(calm, "Meanwhile"))
    quiet = helper.comes(is_at(9, "silent"))
    refused = helper.write(opening=9, press=1)
    report(took is not None and took < 0.6 and quiet is not None and refused == "refused", "one-that-does-not-answer-holds-up-nobody", (took, quiet, refused))
    mute.do(menuAt="/menu", slow=0)
    helper.write(opening=9, close=True)
    os.kill(mute.proc.pid, signal.SIGSTOP)
    talk.icon(Title="/a", Status="Active", Menu={"path": "/menu"})
    talk.do(register="/a")
    helper.until(shows(talk, "/a"), 5)
    helper.write(opening=10, open=menu_of(mute))
    helper.write(opening=11, open=menu_of(talk))
    took = helper.comes(is_at(11, "ready", *TITLES))
    os.kill(mute.proc.pid, signal.SIGCONT)
    helper.quiet(1.5)
    late = [menu["opening"] for _, menu, _ in helper.menus if menu and menu["opening"] == 10]
    report(took is not None and took < 0.6 and late == [], "nor-the-menu-that-is-opened-after-it", (took, late))
    helper.write(opening=11, close=True)

    # Opened again at once.
    said_by(talk, None, 0.5)
    before = int(App("Before").names[0][3:])
    for opening in range(31, 36):
        helper.send(opening=opening, open=menu_of(talk))
        helper.comes(is_at(opening, "ready", *TITLES))
        helper.send(opening=opening, close=True)
    said = [line for line in said_by(talk, None, 1) if line.startswith("Event")]
    report(said == ["Event 0 opened", "Event 0 closed"] * 5, "an-app-hears-that-its-menu-is-closed-before-it-opens-again", said)
    after = int(App("After").names[0][3:])
    said = calm.do(register="/a", at=f":1.{before + 5}")
    report(after == before + 6 and said and said[0].startswith("refused"), "each-opening-is-read-on-a-connection-that-ends-with-it", (before, after, said))
    helper.write(opening=36, open=menu_of(talk))
    helper.comes(is_at(36, "ready", *TITLES))
    pressed = helper.send(opening=36, press=1)
    helper.send(opening=37, open=menu_of(mute))
    took = helper.comes(is_at(37, "ready", *TITLES))
    helper.comes(lambda: pressed in helper.answers)
    said = [line for line in said_by(talk, None, 1) if line.startswith("Event")]
    report(took is not None and took < 0.4 and helper.answers.get(pressed) == "done" and said == ["Event 0 opened", "Event 1 clicked", "Event 0 closed"],
           "a-press-holds-up-no-other-menu", (took, helper.answers.get(pressed), said))
    refused = helper.write(opening=38, open=99_999)
    report(refused == "refused" and helper.menu() is None, "nothing-of-one-is-left-as-another-is-opened", (refused, helper.menu()))

    # One that says much.
    said_by(talk, None, 0.5)
    lazy = [{"id": 1, "label": "More", "isLazy": True, "children": [{"id": 2, "label": "Inner"}]}]
    talk.do(menuAt="/menu", menu=lazy)
    helper.write(opening=12, open=menu_of(talk))
    took = helper.comes(lambda: is_at(12, "ready", "More")() and helper.menu()["items"][0].get("items") == [{"id": 2, "title": "Inner"}])
    said = []
    for n in range(3):
        # (Another each time: what is as it was is not told again.)
        said += talk.do(menuAt="/menu", menu=[{**lazy[0], "label": f"More {n}"}], isSaid=True)
        helper.quiet(0.5)
    said += said_by(talk, None, 1)
    report(took is not None and said.count("AboutToShow 1") == 1 and is_at(12, "ready", "More 2")(), "a-menu-that-comes-empty-is-asked-for-once-an-opening", (took, said))
    helper.write(opening=12, close=True)
    # While one in it is being filled, the menu becomes another, and is refused once.
    talk.do(menuAt="/menu", menu=lazy, slow=400)
    said_by(talk, None, 0.5)
    helper.write(opening=39, open=menu_of(talk))
    older = helper.comes(is_at(39, "ready", "More"))
    asked = "AboutToShow 1" in said_by(talk, "AboutToShow 1")
    talk.do(menuAt="/menu", menu=[{"id": 7, "label": "Newer"}], slow=0, isSaid=True)
    newer = helper.comes(is_at(39, "ready", "Newer"))
    talk.do(menuAt="/menu", fails=1)
    helper.quiet(2.5)
    report(older is not None and asked and newer is not None and is_at(39, "ready", "Newer")(), "a-late-answer-does-not-bring-back-an-older-menu", (older, asked, newer, helper.menu()))
    talk.do(menuAt="/menu", fails=0)
    helper.write(opening=39, close=True)

    def longest_of(opening, letters):
        """Of a menu with too many rows of so many letters, each of four bytes: how many of its rows are told, how
        many in each of the menus in it, and the line's bytes."""
        many = [{"id": 100 * m, "label": "\U0001f600" * letters} for m in range(1, 90)]
        for menu in many[:5]:
            menu["children"] = [{"id": menu["id"] + n, "label": "\U0001f600" * letters} for n in range(1, 90)]
        talk.do(menuAt="/menu", menu=many)
        helper.write(opening=opening, open=menu_of(talk))
        helper.comes(lambda: (helper.menu() or {}).get("opening") == opening and helper.menu()["items"] != [])
        rows = helper.menu()["items"]
        return len(rows), [len(row.get("items") or []) for row in rows[:5]], helper.menus[-1][2]
    got = longest_of(40, 40)
    report(got[:2] == (60, [60, 60, 60, 60, 0]) and got[2] < 1 << 16, "the-longest-is-cut", got)
    # (Longer than is told of a title.)
    got = longest_of(13, 300)
    report(got[0] == 60 and 0 < got[1][0] < 5 and got[1][1:] == [0] * 4 and 60_000 < got[2] < (1 << 16) + 200, "and-the-line-is-never-longer-than-64-kb", got)
    before = len(helper.menus)
    for n in range(40):
        talk.do(menuAt="/menu", menu=[{"id": 1, "label": f"Row {n}"}], isSaid=True)
        helper.quiet(0.05)
    took = helper.comes(is_at(13, "ready", "Row 39"))
    count, lasted = len(helper.menus) - before, helper.menus[-1][0] - helper.menus[before][0]
    report(took is not None and count <= lasted * 4 + 2, "one-that-changes-all-the-time-is-told-four-times-a-second", (count, round(lasted, 1)))
    helper.write(opening=13, close=True)
    at = []
    for opening in range(14, 24):
        helper.write(opening=opening, open=menu_of(talk))
        helper.comes(is_at(opening, "ready", "Row 39"))
        at.append(helper.menus[-1][0])
        helper.write(opening=opening, close=True)
    gaps = [round(b - a, 3) for a, b in zip(at, at[1:])]
    report(min(gaps) > 0.09, "and-no-more-than-ten-times-however-often-it-is-opened", gaps)
    talk.quit()
    mute.quit()
    helper.quiet(1)

    # At rest.
    helper.quiet(3)
    before = threads_of(helper.proc.pid)
    quiet = helper.quiet(10)
    after = threads_of(helper.proc.pid)
    report(quiet == [] and before == after, "at-rest-nothing-wakes", (quiet, before, after))
    report(True, "memory", f"{helper.memory('RssAnon')} kB of its own")
    log.seek(0)
    told = log.read().decode()
    # (Once by each helper: this is the last one's.)
    refused = [line for line in told.encode()[helper.log_from:].decode().splitlines() if "refused a call" in line]
    report(len(refused) == len(set(refused)) and refused and "example" not in told and "tok-" not in told, "the-log-has-each-refusal-once-and-no-apps-words", told)

    # Its ends.
    helper.proc.stdin.close()
    try:
        code = helper.proc.wait(2)
    except subprocess.TimeoutExpired:
        code = None
    report(code == 0, "it-ends-with-its-input", code)
    helper = Helper()
    helper.until(lambda icons: icons == [], 5)
    os.kill(bus_pid, 15)
    bus_pid = None
    try:
        code = helper.proc.wait(5)
    except subprocess.TimeoutExpired:
        code = None
    report(code == 0, "it-ends-with-the-bus", code)

    # A bus that follows no more than one icon.
    address = f"unix:path={state}/small"
    config = os.path.join(state, "small.conf")
    with open(config, "w") as f:
        f.write(f"""<busconfig><type>session</type><listen>{address}</listen><policy context="default">
            <allow send_destination="*" eavesdrop="true"/><allow eavesdrop="true"/><allow own="*"/></policy><limit name="max_match_rules_per_connection">2</limit></busconfig>""")
    daemon = subprocess.run(["dbus-daemon", f"--config-file={config}", "--fork", "--print-address=1", "--print-pid=1"], capture_output=True, text=True, check=True)
    bus_pid = int(daemon.stdout.split()[1])
    env["DBUS_SESSION_BUS_ADDRESS"] = address
    helper = Helper()
    helper.until(lambda icons: icons == [], 5)
    few = App("Few")
    for path in ("/a", "/b"):
        few.icon(path, Title=path)
    said = few.do(register="/a") + few.do(register="/b")
    took = helper.until(shows(few, "/a"))
    report(said == ["done", LIMITS] and took is not None, "one-that-cannot-be-followed-is-refused", (said, took))
    few.quit()
    took = helper.until(shows(few))
    report(took is not None, "and-the-other-is-still-followed", took)
finally:
    for app in apps:
        app.proc.kill()
    helper.proc.kill()
    if bus_pid:
        os.kill(bus_pid, 15)

print(f"{'PASS' if not failed else 'FAIL'}: {failed} failed", flush=True)
sys.exit(1 if failed else 0)
