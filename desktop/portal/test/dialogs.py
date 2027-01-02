#!/usr/bin/env python3
"""The file dialogs' check (docs/file-dialogs.md, section 10): the built program on private buses,
with a stand-in for Files that does what it is told, and this check in the place of the portal's
front end. The step `through` has the real front end, and an app before it.

    python3 -I test/dialogs.py --program target/checked/rouge-portal [--only NAME] [--no-front-end]

Needs what check.py needs. The steps run side by side, each with a bus and a program of its own:
some of them wait for two minutes.
"""
import argparse, contextlib, itertools, json, os, signal, socket, statistics, struct, subprocess, sys, tempfile, threading, time, traceback
from pathlib import Path
from urllib.parse import quote_from_bytes

sys.path.insert(0, str(Path(__file__).parent))
from check import FRONT, FRONT_ENDS, GONE, NAME, PATH, SETTINGS, Bus, Gio, GLib, check, failures, has_ended, refused, timed, until  # noqa: E402
from disk import Disk  # noqa: E402

CHOOSER, REQUEST = "org.freedesktop.impl.portal.FileChooser", "org.freedesktop.impl.portal.Request"
FILES, FILES_PATH = "com.rougeos.Files", "/com/rougeos/Files"
DIALOGS = Gio.DBusNodeInfo.new_for_xml("""<node><interface name="com.rougeos.FileDialogs1">
<method name="Choose"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="a{sv}" direction="in"/>
<arg type="s" direction="out"/><arg type="a{sv}" direction="out"/></method>
<method name="Close"><arg type="s" direction="in"/></method><method name="Alive"><arg type="a(su)" direction="out"/></method>
</interface></node>""").interfaces[0]
ERROR = "com.rougeos.FileDialogs1.Error."
# Where Files is with a request: it prepares the dialog, the person has it, it hands over the choice.
PREPARING, PERSON, HANDING_OVER = 0, 1, 2
BUS = ("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus")
DONE, CANCELED, ENDED = 0, 1, 2
# What is told at once, on a machine busy with the other steps.
AT_ONCE = 1.0
numbers = itertools.count(1)


class Dialog:
    """One request, as Files has it."""

    def __init__(self, files, arguments, invocation):
        self.id, self.kind, self.details = arguments.unpack()
        self.files, self.invocation, self.at, self.is_open = files, invocation, PERSON if files.shows else PREPARING, True
        # Whether an answer has named it. Before one does, the program cannot know where it is.
        self.is_named = False

    def end(self, outcome, answer=None, folders=()):
        """The answer; `folders` are paths, opened as Files does, or open already."""
        if not self.is_open:
            return
        self.is_open, sent = False, Gio.UnixFDList.new()
        for folder in folders:
            opened = folder if isinstance(folder, int) else os.open(folder, os.O_PATH)
            sent.append(opened)
            if opened != folder:
                os.close(opened)
        answer = dict(answer or {})
        if folders:
            answer.setdefault("folders", GLib.Variant("ah", list(range(len(folders)))))
        self.invocation.return_value_with_unix_fd_list(GLib.Variant("(sa{sv})", (outcome, answer)), sent)

    def choose(self, folder, *names, filter=None, access=None):
        """The items as they are there now. A name that is not there is a new one, and an empty one is
        the folder itself. `access` is what the person chose, where they had the choice."""
        answer = {"items": GLib.Variant("a(uayutt)", [item(folder, name) for name in names])}
        if access is not None:
            answer["access"] = GLib.Variant("s", access)
        if filter is not None:
            answer["filter"] = GLib.Variant("u", filter)
        self.end("chosen", answer, [folder])

    def fail(self, error):
        self.is_open = False
        self.invocation.return_dbus_error(ERROR + error, "")


def item(folder, name):
    name = os.fsencode(name)
    try:
        found = os.lstat(os.path.join(os.fsencode(folder), name))
        return 0, name, 1, found.st_dev, found.st_ino
    except FileNotFoundError:
        return 0, name, 0, 0, 0


class Files:
    """The stand-in: one run of Files, on a connection of its own."""

    def __init__(self, desk, shows=True, is_silent=False, refusal=None, error=None):
        self.shows, self.is_silent, self.refusal, self.error = shows, is_silent, refusal, error
        self.dialogs, self.closed, self.heard, self.waiting, self.lost = [], [], [], [], set()
        self.misses_close, self.held = False, None
        self.connection = desk.bus.connect()
        self.connection.register_object(FILES_PATH, DIALOGS, self.take, None, None)
        self.call("RequestName", GLib.Variant("(su)", (FILES, 4)))

    def call(self, method, arguments):
        self.connection.call_sync(*BUS, method, arguments, None, 0, 5000, None)

    def take(self, _connection, _sender, _path, _interface, method, arguments, invocation):
        self.heard.append(method)
        if self.is_silent:
            self.waiting.append((method, arguments, invocation))
        else:
            self.serve(method, arguments, invocation)

    def wake(self):
        self.is_silent, waiting, self.waiting = False, self.waiting, []
        for call in waiting:
            self.serve(*call)

    def serve(self, method, arguments, invocation):
        if self.error:
            invocation.return_dbus_error(self.error, "")
        elif method == "Alive":
            listed = [(dialog.id, dialog.at) for dialog in self.dialogs if dialog.is_open and dialog.id not in self.lost]
            if self.held is not None:
                return self.held.append((invocation, listed))
            invocation.return_value(GLib.Variant("(a(su))", (listed,)))
            for dialog in self.dialogs:
                dialog.is_named = dialog.is_named or (dialog.id, dialog.at) in listed
        elif method == "Close":
            closed, = arguments.unpack()
            if self.misses_close:
                self.misses_close = False
                return invocation.return_value(None)
            self.closed.append(closed)
            for dialog in self.dialogs:
                if dialog.id == closed:
                    dialog.end("canceled")
            invocation.return_value(None)
        else:
            self.dialogs.append(dialog := Dialog(self, arguments, invocation))
            if self.refusal:
                dialog.fail(self.refusal)

    def let_go(self, count):
        """Answers the oldest questions that it held back."""
        for invocation, listed in self.held[:count]:
            invocation.return_value(GLib.Variant("(a(su))", (listed,)))
        del self.held[:count]

    def give_up_name(self):
        self.call("ReleaseName", GLib.Variant("(s)", (FILES,)))

    def end(self):
        """As a crash ends it, for the bus. What it has said before still arrives."""
        if not self.connection.is_closed():
            self.connection.flush_sync(None)
            self.connection.close_sync(None)


class Asked:
    """One call of the front end's: how it ended, and after how long."""

    def __init__(self, desk, method="OpenFile", options=None, app=None, parent="wayland:w1", title="Attach", handle=None, front=None):
        number = next(numbers)
        self.front, self.handle = front or desk.front, handle or f"/org/freedesktop/portal/desktop/request/1_1/t{number}"
        self.result, self.seconds, self.start = None, None, time.monotonic()
        # An app of its own for each, where it does not matter: one app is slowed down.
        arguments = GLib.Variant("(osssa{sv})", (self.handle, f"org.example.App{number}" if app is None else app, parent, title, options or {}))
        self.front.call(NAME, PATH, CHOOSER, method, arguments, None, 0, GLib.MAXINT32, None, self.done)

    def done(self, connection, result):
        self.seconds = time.monotonic() - self.start
        try:
            self.result = connection.call_finish(result).unpack()
        except GLib.Error as error:
            self.result = (Gio.DBusError.get_remote_error(error) or error.message, {})

    @property
    def response(self):
        return self.result and self.result[0]

    def close(self):
        """Seconds until it was answered."""
        return timed(lambda: self.front.call_sync(NAME, self.handle, REQUEST, "Close", None, None, 0, 5000, None))


class Desk:
    """A bus with the program on it, a folder with files, and this check around them."""

    def __init__(self, work, program, front_end, files=None):
        self.work, self.starts, self.started = work, work / "starts", 0
        # Not in the work folder, which can be in memory: a container starts no program from there.
        self.programs = tempfile.TemporaryDirectory(prefix="rouge-portal-check-programs-", dir="/tmp")
        self.bus = Bus(work, program, front_end, (SETTINGS, CHOOSER), {FILES: f"exec env {files}" if files else f"(echo >>{self.starts})"})
        # What the bus gets when it starts Files. None: nothing ever comes.
        self.files, self.next = None, lambda: Files(self)
        self.folder = work / "home/files/Documents"
        self.folder.mkdir(parents=True)
        for name in ("one.txt", "two.txt", "three.txt"):
            (self.folder / name).write_text(name)
        self.bus.read_all()
        self.front = None if front_end else self.front_end()
        # On a busy machine the program may answer before its thread watches the settings' folder.
        self.until(self.watches)
        until(lambda: False, 0.3)
        self.at_rest = self.held()

    def front_end(self):
        connection = self.bus.connect()
        connection.call_sync(*BUS, "RequestName", GLib.Variant("(su)", (FRONT, 4)), None, 0, 5000, None)
        return connection

    def until(self, is_true, within=5.0):
        def step():
            if self.starts.exists() and self.starts.read_text().count("\n") > self.started:
                self.started += 1
                if self.next:
                    self.files = self.next()
            return is_true()
        return until(step, within)

    def wait(self, seconds):
        self.until(lambda: False, seconds)

    def count(self):
        """How many dialogs there have been with the Files that runs now."""
        return len(self.files.dialogs) if self.files and not self.files.connection.is_closed() else 0

    def dialog(self, count=1):
        """The newest dialog, once there have been so many."""
        if not self.until(lambda: self.count() >= count):
            raise TimeoutError("no request came to Files")
        return self.files.dialogs[-1]

    def show(self, *arguments, **more):
        """A request, and its dialog."""
        before, asked = self.count(), Asked(self, *arguments, **more)
        return asked, self.dialog(before + 1)

    def ended(self, asked, within=5.0):
        self.until(lambda: asked.result is not None, within)
        return asked.response

    def watches(self):
        """Whether the program watches the folder of its settings."""
        for file in Path(f"/proc/{self.bus.pid()}/fd").iterdir():
            with contextlib.suppress(FileNotFoundError):  # closed meanwhile
                if os.readlink(file) == "anon_inode:inotify":
                    return True
        return False

    def held(self):
        """How many descriptors and threads the program has."""
        pid = self.bus.pid()
        return len(os.listdir(f"/proc/{pid}/fd")), len(os.listdir(f"/proc/{pid}/task"))

    def entry(self, app, *lines):
        """The app is installed, with these lines in its entry."""
        entries = self.work / "home/.local/share/applications"
        entries.mkdir(parents=True, exist_ok=True)
        (entries / f"{app}.desktop").write_bytes(b"\n".join([b"[Desktop Entry]", *(line if isinstance(line, bytes) else line.encode() for line in lines), b""]))

    def flatpak(self, says):
        """A stand-in for Flatpak: by app, or by the whole end of the question, what it says of the
        person's Home, or a line of its own."""
        lines = "".join(f"'{app if app.startswith('--') else f'-- {app}'}') {line if ' ' in line else f'echo {line}'};;\n" for app, line in says.items())
        program, name = Path(self.programs.name) / "flatpak", self.work / "bin/flatpak"
        if not name.is_symlink():
            name.parent.mkdir(exist_ok=True)
            name.symlink_to(program)
        program.write_text(
            f'#!/bin/sh\n[ "$1 $2" = "info --file-access={self.work}/home/files" ] || exit 1\nshift 2\ncase "$*" in\n{lines}*) exit 1;;\nesac\n')
        program.chmod(0o755)

    def uri(self, *names, folder=None):
        return ["file://" + quote_from_bytes(os.path.join(os.fsencode(folder or self.folder), os.fsencode(name)), safe="/~") for name in names]

    def log(self):
        return self.bus.log.read_text()


# ---------------------------------------------------------------- the steps

def gives(desk):
    """Files chosen, and what the front end is told of them."""
    asked, dialog = desk.show()
    dialog.choose(desk.folder, "one.txt")
    check("one file: its address, to read and write", desk.ended(asked) == DONE and asked.result[1] == {"uris": desk.uri("one.txt"), "writable": True}, asked.result)
    asked, dialog = desk.show(options={"multiple": GLib.Variant("b", True)})
    dialog.choose(desk.folder, "two.txt", "one.txt", "three.txt")
    check("three files, in the order chosen", desk.ended(asked) == DONE and asked.result[1]["uris"] == desk.uri("two.txt", "one.txt", "three.txt"), asked.result)
    asked, dialog = desk.show("SaveFile")
    dialog.choose(desk.folder, "new.txt")
    check("a save under a new name", desk.ended(asked) == DONE and asked.result[1] == {"uris": desk.uri("new.txt")}, asked.result)
    check("and nothing was made for it", not (desk.folder / "new.txt").exists())
    asked, dialog = desk.show("SaveFile")
    dialog.choose(desk.folder, "one.txt")
    check("a save over a file", desk.ended(asked) == DONE and asked.result[1] == {"uris": desk.uri("one.txt")}, asked.result)
    odd = os.path.join(os.fsencode(desk.folder), b"a \xff%20#?&\n\xc3\xa9")
    os.mkdir(odd)
    for name in (b" \xfe %41 #?;=\t\"'\\", b"n" * 255, "é".encode() * 127):
        Path(os.fsdecode(os.path.join(odd, name))).touch()
        asked, dialog = desk.show()
        dialog.choose(odd, name)
        check(f"a name and a folder with every kind of byte, {name[:6]}", desk.ended(asked) == DONE and asked.result[1]["uris"] == desk.uri(name, folder=odd), asked.result)
    if os.geteuid() != 0:  # root writes it all the same
        (desk.folder / "two.txt").chmod(0o400)
        asked, dialog = desk.show(options={"multiple": GLib.Variant("b", True)})
        dialog.choose(desk.folder, "one.txt", "two.txt")
        check("one of two the person cannot write: the answer lets the other be written", desk.ended(asked) == DONE and asked.result[1]["writable"] is True, asked.result)
        asked, dialog = desk.show("SaveFile")
        dialog.choose(desk.folder, "two.txt")
        check("a save over it: an error", desk.ended(asked) == ENDED, asked.result)
    many = desk.folder / "many"
    many.mkdir()
    names = [f"{number:04}" for number in range(1000)]
    for name in names:
        (many / name).touch()
    asked, dialog = desk.show(options={"multiple": GLib.Variant("b", True)})
    seconds = timed(lambda: (dialog.choose(many, *names), desk.ended(asked)))
    check("a thousand files", asked.response == DONE and asked.result[1]["uris"] == desk.uri(*names, folder=many), f"{seconds * 1000:.0f} ms")
    # The longest answer there can be, about: each byte of the path is three in an address.
    long, opened = os.fsencode(desk.folder), os.open(desk.folder, os.O_PATH)
    while len(long) < 3500:
        long, above = os.path.join(long, b"\xff" * 250), opened
        os.mkdir(b"\xff" * 250, dir_fd=above)
        opened = os.open(b"\xff" * 250, os.O_PATH, dir_fd=above)
        os.close(above)
    names = [b"\xff" * 250 + name.encode() for name in names]
    for name in names:
        os.close(os.open(name, os.O_CREAT | os.O_WRONLY, 0o600, dir_fd=opened))
    os.close(opened)
    asked, dialog = desk.show(options={"multiple": GLib.Variant("b", True)})
    dialog.choose(long, *names)
    desk.ended(asked, 20)
    uris, peak = asked.result[1].get("uris", []), desk.bus.status("VmHWM") / 1024
    check("a thousand files with the longest of names", uris == desk.uri(*names, folder=long) and peak < 100, f"{sum(map(len, uris)) / 1e6:.0f} MB of addresses; peak {peak:.0f} MB")
    filters = [("All", [(0, "*")]), ("Pictures\n" + "p" * 300, [(1, "image/png"), (0, "*.png")])]
    choices = [("encoding", "Encoding", [("utf8", "Unicode"), ("latin", "Western")], "latin"), ("order", "Order", [("up", "Up"), ("down", "Down")], ""), ("backup", "Keep a copy", [], "")]
    options = {"filters": GLib.Variant("a(sa(us))", filters), "current_filter": GLib.Variant("(sa(us))", filters[0]), "choices": GLib.Variant("a(ssa(ss)s)", choices)}
    asked, dialog = desk.show(options=options)
    dialog.choose(desk.folder, "one.txt", filter=1)
    desk.ended(asked)
    check("the filter in use, as the app sent it", asked.result[1].get("current_filter") == filters[1], asked.result[1].get("current_filter"))
    check("the app's own menus: the value each began with", asked.result[1].get("choices") == [("encoding", "latin"), ("order", "up"), ("backup", "false")], asked.result[1].get("choices"))
    asked, dialog = desk.show(options={"current_filter": GLib.Variant("(sa(us))", filters[1])})
    check("one filter and no list: a list of one", dialog.details.get("filter") == 0 and len(dialog.details["filters"]) == 1, dialog.details)
    dialog.choose(desk.folder, "one.txt", filter=0)
    check("and it comes back as it was sent", desk.ended(asked) == DONE and asked.result[1].get("current_filter") == filters[1], asked.result)


def rights(desk):
    """What the app may do with what was chosen: what the person says, where that can be held."""
    desk.entry("org.example.Editor", "Name=Editor", "X-Flatpak=org.example.Editor")
    desk.entry("org.example.Viewer", "X-Flatpak=org.example.Viewer", "X-Rouge-OpensReadOnly=true")
    desk.entry("org.example.System", "Exec=/usr/bin/true")
    for app in ("Whole", "Reads", "Odd", "Lost"):
        desk.entry(f"org.example.{app}", f"X-Flatpak=org.example.{app}")
    desk.flatpak({"org.example.Editor": "hidden", "org.example.Whole": "read-write", "org.example.Reads": "read-only", "org.example.Odd": "perhaps"})
    desk.entry("org.example.Damaged", b"X-Flatpak=org.example.Damaged", b"Name=\xff")
    (desk.folder / "Photos").mkdir()
    (photos := desk.work / "home/files/Photos").mkdir(parents=True)

    def given(app, access=None, kind="files"):
        """Whether the dialog had the choice, and whether the app may save."""
        desk.wait(1.05)  # an app is served one a second
        asked, dialog = desk.show(app=app, options={"directory": GLib.Variant("b", True)} if kind == "folder" else None)
        dialog.choose(*((photos.parent, "Photos") if kind == "folder" else (desk.folder, "one.txt")), access=access)
        return dialog.details.get("access"), desk.ended(asked), asked.result[1].get("writable")

    for kind in ("files", "folder"):
        check(f"{kind}: an app in a sandbox, and the person leaves it at saving", (seen := given("org.example.Editor", "save", kind)) == ("save", DONE, True), seen)
        check(f"{kind}: the person takes reading only", (seen := given("org.example.Editor", "read", kind)) == ("save", DONE, False), seen)
        check(f"{kind}: an app that only shows files: no choice, reading only", (seen := given("org.example.Viewer", None, kind)) == (None, DONE, False), seen)
    check("Files says nothing of it: reading only", (seen := given("org.example.Editor")) == ("save", DONE, False), seen)
    check("a word that is neither of the two: reading only", (seen := given("org.example.Editor", "SAVE")) == ("save", DONE, False), seen)
    check("saving said where it was not asked: still reading only", (seen := given("org.example.Viewer", "save")) == (None, DONE, False), seen)
    check("an app that has the person's folder anyway: no choice, for nothing would keep it", (seen := given("org.example.Whole")) == (None, DONE, True), seen)
    check("one that can only read there: it has the choice", (seen := given("org.example.Reads", "save")) == ("save", DONE, True), seen)
    for app in ("Odd", "Lost"):
        check(f"Flatpak does not say, {app}: no choice, reading only", (seen := given(f"org.example.{app}")) == (None, DONE, False), seen)
    check("an app outside a sandbox: no choice, for nothing would keep it", (seen := given("org.example.System")) == (None, DONE, True), seen)
    check("an app with no entry: the same", (seen := given("org.example.Unknown")) == (None, DONE, True), seen)
    check("an app whose entry is damaged: no choice, reading only", (seen := given("org.example.Damaged")) == (None, DONE, False), seen)
    named = [app for app in ("Odd", "Lost", "Damaged") if f'"org.example.{app}": neither its installed entry nor Flatpak says' in desk.log()]
    check("the log names each app of which nothing was known", len(named) == 3, named)
    if os.geteuid() != 0:  # root writes it all the same
        (desk.folder / "one.txt").chmod(0o400)
        check("a file the person cannot write: reading only, whatever was chosen", (seen := given("org.example.Editor", "save")) == ("save", DONE, False), seen)
    asked, dialog = desk.show("SaveFile", app="org.example.Editor")
    dialog.choose(desk.folder, "new.txt")
    check("a save has no such choice", "access" not in dialog.details and desk.ended(asked) == DONE and asked.result[1] == {"uris": desk.uri("new.txt")}, (dialog.details, asked.result))


def asks_flatpak(desk):
    """The one question to Flatpak: of which app, how it ends, and how long it may take."""
    slow = [f"org.example.Slow{number}" for number in range(4)]
    for app in ("org.example.Ill", "org.example.Next", *slow):
        desk.entry(app, f"X-Flatpak={app}")
    desk.entry("org.example.Beta", "X-Flatpak=org.example.Beta", "Exec=/usr/bin/flatpak run --branch=beta --arch=x86_64 --command=a --file-forwarding org.example.Beta @@u %U @@")
    desk.flatpak({"--arch=x86_64 -- org.example.Beta beta": "hidden", "org.example.Ill": "echo read-write; exit 3", "org.example.Next": "hidden", **{app: "echo hidden; exec sleep 60" for app in slow}})

    def given(app):
        asked, dialog = desk.show(app=app)
        dialog.choose(desk.folder, "one.txt", access="save")
        return dialog.details.get("access"), desk.ended(asked), asked.result[1].get("writable")

    check("the question names the branch and the architecture that the entry has", (seen := given("org.example.Beta")) == ("save", DONE, True), seen)
    check("an answer with an error behind it is none: reading only", (seen := given("org.example.Ill")) == (None, DONE, False), seen)
    before, asked = desk.count(), [Asked(desk, app=app) for app in slow]
    start = time.monotonic()
    desk.until(lambda: desk.count() == before + 4, 8)
    seconds, dialogs = time.monotonic() - start, desk.files.dialogs[before:]
    check("Flatpak hangs for four apps: each has its dialog after 5 s, without the choice", len(dialogs) == 4 and 4 < seconds < 6.5 and not any("access" in dialog.details for dialog in dialogs), (len(dialogs), f"{seconds:.1f} s"))
    check("and the next app has the choice", (seen := given("org.example.Next")) == ("save", DONE, True), seen)
    for dialog in dialogs:
        dialog.end("canceled")
    check("the four end as they are", [desk.ended(one) for one in asked] == [CANCELED] * 4)


def folders(desk):
    """Folders, and which of them no app is given."""
    account = desk.work / "home"
    home = account / "files"
    for folder in ("Photos/2026/raw", "Photos/.git", "Music", ".hidden/in it"):
        (home / folder).mkdir(parents=True)
    (home / "file").touch()
    (home / "link").symlink_to(home / "Photos")
    for folder in ("apps/org.example.Other", "config/desktop", "trash/files/Old", "trash/info", "files/Trips"):
        (account / folder).mkdir(parents=True, exist_ok=True)
    (outside := desk.work / "outside").mkdir()
    several = {"multiple": GLib.Variant("b", True)}

    def ask(folder, *names, **more):
        asked, dialog = desk.show(options={"directory": GLib.Variant("b", True), **more})
        dialog.choose(folder, *names)
        desk.ended(asked)
        return asked, dialog

    asked, dialog = ask(home, "Photos")
    check("a folder: its address, to read and write", asked.result == (DONE, {"uris": desk.uri("Photos", folder=home), "writable": True}), asked.result)
    check("and Files was asked for one", (dialog.kind, dialog.details["picks"], dialog.details["several"]) == ("open", "folders", False), dialog.details)
    asked, _ = ask(home / "Photos", "")
    check("the folder that is shown: the same address", asked.result == (DONE, {"uris": desk.uri("Photos", folder=home), "writable": True}), asked.result)
    asked, _ = ask(home, "Photos", "Music", **several)
    check("two folders, in the order chosen", asked.response == DONE and asked.result[1]["uris"] == desk.uri("Photos", "Music", folder=home), asked.result)
    asked, _ = ask(home / "Photos", "2026", ".git", **several)
    check("folders inside one, a hidden one too", asked.response == DONE and asked.result[1]["uris"] == desk.uri("2026", ".git", folder=home / "Photos"), asked.result)
    for what, folder, name in (
        ("Files as a whole", account, "files"), ("Files, shown", home, ""), ("Home", account, ""), ("the folder above it", desk.work, ""),
        ("the root", Path("/"), ""), ("the settings", account, "config"), ("a folder in the settings", account / "config", "desktop"),
        ("the apps' own folders", account, "apps"), ("another app's", account / "apps", "org.example.Other"),
        ("the Trash", account, "trash"), ("its files", account / "trash", "files"), ("a folder in it", account / "trash/files", "Old"),
        ("a hidden folder in Files", home, ".hidden"), ("one inside that", home / ".hidden", "in it"),
        ("the system's", Path("/"), "usr"), ("one of the system's, shown", Path("/etc"), ""), ("a folder outside Home", desk.work, "outside"),
    ):
        asked, _ = ask(folder, name)
        check(f"{what}: an error", asked.result == (ENDED, {}), asked.result)
    check("and the log says so", "is one that no app is given" in desk.log() and "Photos" not in desk.log(), desk.log()[-300:])
    # Nothing of Home beside Files is handed out as a file either, by any way to it.
    (home / "way").symlink_to(account / "config")
    for what, folder in (("Home", account), ("the settings", account / "config"), ("an app's folder", account / "apps/org.example.Other"),
                         ("the Trash", account / "trash/files"), ("a link in Files to the settings", home / "way"),
                         ("the settings by two dots", home / "Trips/../../config")):
        (folder / "secret").write_text("secret")
        desk.wait(1.05)
        asked, dialog = desk.show()
        dialog.choose(folder, "secret")
        desk.ended(asked)
        check(f"a file in {what}: an error", asked.result == (ENDED, {}), asked.result)
        desk.wait(1.05)
        asked, dialog = desk.show("SaveFile")
        dialog.choose(folder, "new.txt")
        desk.ended(asked)
        check(f"a new file in {what}: an error", asked.result == (ENDED, {}), asked.result)
    for name in ("file", "link", "not there"):
        asked, _ = ask(home, name)
        check(f"{name}, where a folder was asked for: an error", asked.result == (ENDED, {}), asked.result)
    asked, _ = ask(home, "Photos", ".hidden", **several)
    check("a good one and one that is not given: neither", asked.result == (ENDED, {}), asked.result)
    if os.geteuid() != 0:  # root writes it all the same
        (home / "Music").chmod(0o500)
        asked, _ = ask(home, "Photos", "Music", **several)
        check("one of two the person cannot write in: the answer lets the other be written", asked.response == DONE and asked.result[1]["writable"] is True, asked.result)
        (home / "Music").chmod(0o300)
        asked, _ = ask(home, "Music")
        check("one the person cannot read: an error", asked.result == (ENDED, {}), asked.result)


def tells(desk):
    """What Files is told, and when."""
    filters = [("All\u202e", [(0, "*")]), ("Text", [(1, "text/plain")])]
    options = {"accept_label": GLib.Variant("s", "_Open"), "modal": GLib.Variant("b", False), "multiple": GLib.Variant("b", True), "current_folder": GLib.Variant("ay", b"/a \xff\0"),
               "filters": GLib.Variant("a(sa(us))", filters), "current_filter": GLib.Variant("(sa(us))", filters[1]), "current_name": GLib.Variant("s", "not for an Open"),
               "something_new": GLib.Variant("s", "x")}
    asked, dialog = desk.show(options=options, app="org.example.Mail", title="Attach\na file")
    expected = {"app": "org.example.Mail", "parent": "wayland:w1", "modal": False, "title": "Attach a file", "accept": "Open", "picks": "files", "several": True,
                "folder": list(b"/a \xff"), "filters": [("All", [(0, "*")]), ("Text", [(1, "text/plain")])], "filter": 1}
    check("an Open, whole", (dialog.kind, dialog.details) == ("open", expected), dialog.details)
    check("Files is asked whether it is ready, and then for the dialog", desk.files.heard[:2] == ["Alive", "Choose"] and desk.started == 1, desk.files.heard)
    first = dialog.id
    save, dialog = desk.show("SaveFile", options={"current_name": GLib.Variant("s", "Report.pdf"), "current_file": GLib.Variant("ay", b"/a/Old.pdf\0")}, app="", parent="x11:12", title="")
    check("a Save, with no app's name and no words", (dialog.kind, dialog.details) == ("save", {"app": "", "modal": True, "name": "Report.pdf", "file": list(b"/a/Old.pdf")}), dialog.details)
    # The longest that is served: what is added to it for Files stays within Files' own limit.
    def size(message):
        return int.from_bytes(message.to_blob(Gio.DBusCapabilityFlags.NONE)[4:8], "little")
    def whole(message):
        # All but the first bytes, as it comes to the program: the bus puts in who sent it.
        message.set_sender(desk.front.get_unique_name())
        return len(message.to_blob(Gio.DBusCapabilityFlags.NONE)) - 16
    patterns = [(0, "p" * 255)] * 1980
    for last in range(1, 256, 8):
        options = {"filters": GLib.Variant("a(sa(us))", [("", patterns + [(0, "p" * last)])])}
        message = Gio.DBusMessage.new_method_call(NAME, PATH, CHOOSER, "OpenFile")
        message.set_body(GLib.Variant("(osssa{sv})", ("/a", "org.example.App999", "wayland:w1", "Attach", options)))
        if whole(message) > 511 * 1024 - 8:
            break
    long, dialog = desk.show(options=options, handle="/a", app="org.example.App999")
    sent = size(dialog.invocation.get_message())
    check("the longest request reaches Files, and is not too long for it", 511 * 1024 - 8 < whole(message) <= 511 * 1024 and sent <= 512 * 1024, (whole(message), sent))
    dialog.end("canceled")
    desk.ended(long)
    desk.bus.stop()
    desk.until(lambda: asked.result and save.result)
    asked, dialog = desk.show()
    check("ids are not used again when the program is started again", len({first, dialog.id}) == 2 and first.split("-")[1] == dialog.id.split("-")[1], (first, dialog.id))
    dialog.end("canceled")
    desk.ended(asked)


def refuses(desk):
    """What is not served, and who is not."""
    stranger = desk.bus.connect()
    asked, dialog = desk.show()
    for method, path, interface in (("OpenFile", PATH, CHOOSER), ("Close", asked.handle, REQUEST)):
        arguments = GLib.Variant("(osssa{sv})", ("/a", "", "", "", {})) if method == "OpenFile" else None
        seen = refused(lambda: stranger.call_sync(NAME, path, interface, method, arguments, None, 0, 5000, None))
        # As for anything that this program does not have: its dialogs hear nothing of it.
        check(f"{method} by who is not the front end: refused", seen is not None and seen[0].endswith(("UnknownInterface", "UnknownObject", "UnknownMethod")), seen)
    check("and the request goes on", asked.result is None and dialog.is_open)
    # Whoever knows a call's number can write an answer to it, but not as another connection.
    unique, = desk.front.call_sync(*BUS, "GetNameOwner", GLib.Variant("(s)", (NAME,)), None, 0, 5000, None).unpack()
    for number in range(1, 200):
        for answer in (GLib.Variant("(sa{sv})", ("canceled", {})), GLib.Variant("(a(su))", ([],)), GLib.Variant("(s)", (stranger.get_unique_name(),))):
            forged = Gio.DBusMessage()
            forged.set_message_type(Gio.DBusMessageType.METHOD_RETURN)
            forged.set_destination(unique)
            forged.set_reply_serial(number)
            forged.set_body(answer)
            stranger.send_message(forged, Gio.DBusSendMessageFlags.NONE)
    stranger.flush_sync(None)
    desk.wait(0.5)
    check("answers of who was not asked are passed over", asked.result is None and dialog.is_open, asked.result)
    again = Asked(desk, handle=asked.handle)
    check("the path of a request that is open, used for another: ended", desk.ended(again) == ENDED and asked.result is None, again.result)
    count = len(desk.files.dialogs)
    for what, method, options in (
        ("several names to save", "SaveFiles", {}),
        ("257 filters", "OpenFile", {"filters": GLib.Variant("a(sa(us))", [("a", [])] * 257)}),
        ("a filter that is a number", "OpenFile", {"filters": GLib.Variant("u", 1)}),
        ("a message of 512 KB", "OpenFile", {"note": GLib.Variant("s", "n" * 523_500)}),
        ("a message of 600 KB", "OpenFile", {"note": GLib.Variant("s", "n" * 600_000)}),
        ("a message of 60 MB", "SaveFile", {"note": GLib.Variant("s", "n" * 60_000_000)}),
    ):
        asked_too = Asked(desk, method, options)
        check(f"{what}: ended at once, and Files hears nothing", desk.ended(asked_too) == ENDED and asked_too.seconds < AT_ONCE and len(desk.files.dialogs) == count, asked_too.result)
    # Fields too long for a header: the bus carries them, and nobody can be answered.
    stranger.call(NAME, PATH, CHOOSER + ".a" * 100, "OpenFile", None, None, 0, 1000, None, None)
    seen = refused(lambda: desk.bus.call(NAME, CHOOSER, "Nothing", connection=desk.front))
    check("a method that is not there: refused", seen is not None and seen[0].endswith("UnknownMethod"), seen)
    dialog.end("canceled")
    desk.ended(asked)

    quick = [Asked(desk, app="org.example.Quick") for _ in range(6)]
    desk.until(lambda: sum(one.result is None for one in quick) == 4 and len(desk.files.dialogs) == count + 4)
    check("six requests of one app at a stroke: four", [one.response for one in quick] == [None] * 4 + [ENDED] * 2, [one.response for one in quick])
    other, dialog = desk.show(app="org.example.Other")
    check("another app is served beside it", dialog.details["app"] == "org.example.Other")
    while len(quick) < 11:
        desk.wait(1.05)
        quick.append(Asked(desk, app="org.example.Quick"))
    desk.wait(0.5)
    check("then one a second, up to eight open", [one.response for one in quick[6:]] == [None] * 4 + [ENDED], [one.response for one in quick])
    others = [desk.show()[0] for _ in range(6)]
    before = desk.count()
    more = [Asked(desk, app="org.example.Other") for _ in range(2)]
    # The dialog of the one that is served comes too, or it is taken for the next one's.
    desk.until(lambda: more[1].result and desk.count() == before + 1)
    check("an app that has one open: one more while fewer than sixteen are, of all apps", [one.response for one in more] == [None, ENDED], [one.response for one in more])
    first, dialog = desk.show(app="org.example.First")
    check("an app that has none open: its first all the same", first.result is None and dialog.details["app"] == "org.example.First", (first.result, dialog.details["app"]))
    crowd = [Asked(desk, app=f"made.up{number}") for number in range(100)]
    desk.until(lambda: sum(one.is_open for one in desk.files.dialogs) == 64 and sum(one.result is None for one in crowd) == 47)
    said = desk.log().count("too many dialogs at the same time")
    left = [one.response for one in crowd].count(None)
    check("a hundred more, each under an id of its own: sixty-four in all, and the log has a line or two", left == 47 and 0 < said < 3, (left, said))
    for dialog in desk.files.dialogs:
        dialog.end("canceled")
    everyone = [other, *quick, *others, *more, first, *crowd]
    desk.until(lambda: all(one.result for one in everyone))
    check("all of them end", all(one.result for one in everyone))


def closes(desk):
    """Requests that end before the person has chosen, and front ends that go."""
    asked, dialog = desk.show()
    dialog.end("canceled")
    check("canceled: 1", desk.ended(asked) == CANCELED, asked.result)
    asked, dialog = desk.show()
    seconds = asked.close()
    check("closed with the dialog up: answered at once, and the dialog goes", desk.until(lambda: asked.response == ENDED and not dialog.is_open) and seconds < AT_ONCE, f"{seconds * 1000:.0f} ms")
    check("closed again: answered all the same", asked.close() < AT_ONCE)
    again, dialog = desk.show(handle=asked.handle)
    dialog.choose(desk.folder, "one.txt")
    check("its path used again at once: served", desk.ended(again) == DONE)
    behind = Asked(desk)
    behind.close()
    after = Asked(desk, handle=behind.handle)
    desk.until(lambda: behind.result and [one for one in desk.files.dialogs if one.is_open])
    left = [one for one in desk.files.dialogs if one.is_open]
    check("closed right behind its request, and the path used again: one dialog is left", behind.response == ENDED and after.result is None and len(left) == 1, len(left))
    left[0].end("canceled")
    desk.ended(after)

    endings = []
    for number in range(40):
        asked, dialog = desk.show()
        if number % 2:
            dialog.choose(desk.folder, "one.txt")
            asked.close()
        else:
            asked.front.call(NAME, asked.handle, REQUEST, "Close", None, None, 0, 5000, None, None)
            dialog.choose(desk.folder, "one.txt")
        endings.append(desk.ended(asked))
    check("closed in the moment of the choice, forty times: one end each", set(endings) <= {DONE, ENDED}, {ending: endings.count(ending) for ending in set(endings)})

    desk.files.end()
    desk.until(lambda: False, 0.2)
    starts, desk.next = desk.started, None
    asked = Asked(desk)
    desk.until(lambda: desk.started > starts)
    asked.close()
    check("closed while Files starts", desk.ended(asked) == ENDED, asked.result)
    desk.files = Files(desk, is_silent=True)
    desk.wait(0.3)
    check("a Files that comes then hears nothing", desk.files.heard == [], desk.files.heard)
    asked = Asked(desk)
    desk.until(lambda: desk.files.heard)
    asked.close()
    desk.ended(asked)
    desk.files.wake()
    desk.wait(0.3)
    check("closed before Files is ready: it is asked for no dialog", "Choose" not in desk.files.heard, desk.files.heard)

    desk.next = lambda: Files(desk)
    waiting, dialog = desk.show()
    old = desk.front
    old.close_sync(None)
    check("the front end ends: the dialog goes", desk.until(lambda: not dialog.is_open))
    desk.front = desk.front_end()
    asked, dialog = desk.show(handle=waiting.handle)
    seen = refused(lambda: desk.bus.call(NAME, REQUEST, "Close", path=asked.handle))
    check("the next front end is served, and it alone", seen is not None and asked.result is None, seen)
    # Another takes the name while the first still lives.
    first = desk.front
    first.call_sync(*BUS, "ReleaseName", GLib.Variant("(s)", (FRONT,)), None, 0, 5000, None)
    check("a front end that gives up the name: its requests end", desk.ended(asked) == ENDED and desk.until(lambda: not dialog.is_open))
    desk.front = desk.front_end()
    asked, dialog = desk.show()
    dialog.choose(desk.folder, "two.txt")
    check("and who has it now is served", desk.ended(asked) == DONE)


def looks(desk):
    """Answers that the front end must not get."""
    folder, several = desk.folder, {"multiple": GLib.Variant("b", True)}
    outside = desk.work / "secret"
    outside.write_text("secret")
    (folder / "link").symlink_to(outside)
    (folder / "nowhere").symlink_to("/nowhere/new")
    os.mkfifo(folder / "pipe")
    (folder / "folder").mkdir()
    kind = "a(uayutt)"
    one, two = item(folder, "one.txt"), item(folder, "two.txt")

    def answer(what, items, method="OpenFile", options=None, folders=(folder,), **more):
        asked, dialog = desk.show(method, options)
        dialog.end("chosen", {"items": GLib.Variant(kind, items), **more}, folders)
        check(f"{what}: an error, at once", desk.ended(asked) == ENDED and asked.result[1] == {} and asked.seconds < AT_ONCE + 1, asked.result)

    answer("two files where one was asked for", [one, two])
    answer("no file", [], options=several)
    answer("1,001 files", [one] * 1001, options=several)
    answer("two folders", [one], folders=(folder, folder), options=several)
    answer("no folder", [one], folders=())
    answer("a file for the folder", [one], folders=(folder / "one.txt",))
    answer("an item of a folder that was not sent", [(1, *one[1:])])
    for name in ("link", "pipe", "folder", "nowhere"):
        answer(f"a {name}", [item(folder, name)])
        answer(f"a {name} to save over", [item(folder, name)], "SaveFile")
        answer(f"a {name} said to be a new name", [(0, name.encode(), 0, 0, 0)], "SaveFile")
    answer("a path for a name", [(0, b"folder/../one.txt", *one[2:])])
    answer("a path that leads out", [(0, str(outside).encode(), 1, outside.stat().st_dev, outside.stat().st_ino)])
    answer("an empty name", [(0, b"", 1, folder.stat().st_dev, folder.stat().st_ino)])
    answer("a new name where a file was asked for", [(0, b"new.txt", 0, 0, 0)])
    answer("a new name that is there by now", [(0, b"one.txt", 0, 0, 0)], "SaveFile")
    if has_lasting_numbers(folder):
        answer("a file said to have no lasting number, where files have one", [(0, b"one.txt", 2, 0, 0)])
    answer("one good file and one that is gone", [one, (0, b"gone", *two[2:])], options=several)
    (folder / "one.txt").rename(folder / "was one.txt")
    (folder / "one.txt").symlink_to(outside)
    answer("a link put in a chosen file's place", [one])
    (folder / "one.txt").unlink()
    (folder / "one.txt").write_text("another")
    answer("another file put in its place", [one])
    if os.geteuid() != 0:  # root reads it all the same
        (folder / "two.txt").chmod(0)
        answer("a file the person cannot read", [two])
        closed = folder / "closed"
        closed.mkdir()
        closed.chmod(0o500)
        answer("a new name in a folder the person cannot write", [(0, b"new", 0, 0, 0)], "SaveFile", folders=(closed,))
    asked, dialog = desk.show("SaveFile")
    gone = folder / "gone"
    gone.mkdir()
    opened = os.open(gone, os.O_PATH)
    gone.rmdir()
    dialog.end("chosen", {"items": GLib.Variant(kind, [(0, b"new", 0, 0, 0)])}, [opened])
    os.close(opened)
    check("a folder that is deleted: an error", desk.ended(asked) == ENDED, asked.result)
    for what, outcome in (("another word", "perhaps"), ("chosen, and nothing with it", "chosen")):
        asked, dialog = desk.show()
        dialog.end(outcome)
        check(f"{what}: an error", desk.ended(asked) == ENDED, asked.result)
    asked, dialog = desk.show(options={"filters": GLib.Variant("a(sa(us))", [("All", [(0, "*")])])})
    dialog.choose(folder, "three.txt", filter=7)
    check("a filter past the end of the list is passed over", desk.ended(asked) == DONE and "current_filter" not in asked.result[1], asked.result)

    # Two that look the same, answered the other way around.
    first, one_dialog = desk.show(app="org.example.Same")
    second, other_dialog = desk.show(app="org.example.Same")
    other_dialog.choose(folder, "three.txt")
    one_dialog.choose(folder, "was one.txt")
    desk.until(lambda: first.result and second.result)
    check("two requests that look the same: each gets its own", (first.result[1].get("uris"), second.result[1].get("uris")) == (desk.uri("was one.txt"), desk.uri("three.txt")), (first.result, second.result))
    check("the log says why, and not what", "is no plain file" in desk.log() and "one.txt" not in desk.log(), desk.log()[-400:])


def goes(desk):
    """A Files that ends, or cannot come."""
    asked, dialog = desk.show()
    beside, _ = desk.show()
    desk.files.end()
    check("Files ends: an error at once, for each request", desk.until(lambda: asked.result and beside.result, AT_ONCE) and {asked.response, beside.response} == {ENDED}, (asked.result, beside.result))
    asked, dialog = desk.show()
    dialog.choose(desk.folder, "one.txt")
    check("the next request starts another one", desk.ended(asked) == DONE and desk.started == 2, desk.started)
    asked, dialog = desk.show()
    dialog.choose(desk.folder, "one.txt")
    desk.files.end()
    check("it ends right behind its answer: the file is given", desk.ended(asked) == DONE, asked.result)
    for error in ("NotSupported", "Failed", "Unknown"):
        desk.next = lambda: Files(desk, refusal=error)
        if desk.files:
            desk.files.end()
            desk.wait(0.1)
        asked, dialog = desk.show()
        check(f"{error}: an error, at once", desk.ended(asked) == ENDED and asked.seconds < AT_ONCE and desk.files.closed == [], asked.result)

    # It is quitting as the request comes.
    desk.files.end()
    desk.wait(0.1)
    desk.next = lambda: Files(desk, refusal="Ending")
    asked, dialog = desk.show()
    ending, desk.next = desk.files, lambda: Files(desk)
    beside = Asked(desk)
    desk.wait(0.5)
    check("a Files that is quitting: it is waited for", asked.result is None and beside.result is None and desk.files is ending and len(ending.dialogs) == 1, len(ending.dialogs))
    ending.end()
    desk.until(lambda: desk.files is not ending and len(desk.files.dialogs) == 2)
    check("the next one gets the request, and what came meanwhile", {one.id for one in desk.files.dialogs} >= {dialog.id}, [one.id for one in desk.files.dialogs])
    for one in desk.files.dialogs:
        one.choose(desk.folder, "one.txt")
    check("and both are served", (desk.ended(asked), desk.ended(beside)) == (DONE, DONE))
    desk.files.refusal = "Ending"
    asked, dialog = desk.show()
    desk.files.refusal = None
    check("a quit that is taken back: the same Files is asked again", desk.until(lambda: len([one for one in desk.files.dialogs if one.id == dialog.id]) == 2, 7), len(desk.files.dialogs))
    desk.files.dialogs[-1].choose(desk.folder, "one.txt")
    check("and serves it", desk.ended(asked) == DONE)
    asked, dialog = desk.show()
    desk.until(lambda: dialog.is_named)
    dialog.fail("Ending")
    check("it quits with the dialog before the person: an error, and no other Files", desk.ended(asked) == ENDED and desk.files.heard.count("Choose") == 5, asked.result)

    # Both are open as it quits: the requests, and the question behind them.
    for error, is_question_first in (("Failed", False), ("Ending", False), ("Ending", True)):
        old, desk.files.shows, desk.files.held = desk.files, False, []
        asked, dialog = desk.show()
        desk.until(lambda: old.held)
        beside, other = desk.show()
        question = lambda: old.held[0][0].return_dbus_error(ERROR + error, "")
        if is_question_first:
            question()
        dialog.fail("Ending")
        other.fail("Ending")
        if not is_question_first:
            question()
        desk.wait(0.5)
        when = f"it is quitting, and answers the question with {error}, {'before' if is_question_first else 'after'} the requests"
        check(f"{when}: nothing ends", asked.result is None and beside.result is None, (asked.result, beside.result))
        old.end()
        desk.until(lambda: desk.files is not old and len(desk.files.dialogs) == 2)
        check("the next one gets both", {one.id for one in desk.files.dialogs} == {dialog.id, other.id})
        for one in desk.files.dialogs:
            one.choose(desk.folder, "one.txt")
        check("and serves them", (desk.ended(asked), desk.ended(beside)) == (DONE, DONE), (asked.result, beside.result))

    # It says so to the very first question, before it has got a request.
    desk.files.end()
    desk.wait(0.1)
    desk.next = lambda: Files(desk, error=ERROR + "Ending")
    asked = Asked(desk)
    desk.until(lambda: desk.files.heard and not desk.files.connection.is_closed())
    old, desk.next = desk.files, lambda: Files(desk)
    desk.wait(0.5)
    check("quitting before it was ready: the request waits", asked.result is None and old.heard == ["Alive"], (asked.result, old.heard))
    old.end()
    desk.until(lambda: desk.files is not old and desk.files.dialogs)
    desk.files.dialogs[0].choose(desk.folder, "one.txt")
    check("and the next one serves it", desk.ended(asked) == DONE, asked.result)

    # The answer and the loss of the name, the other way around.
    desk.files.shows = False
    asked, dialog = desk.show()
    old = desk.files
    old.give_up_name()
    desk.wait(0.2)
    dialog.fail("Ending")
    desk.until(lambda: desk.files is not old and desk.files.dialogs)
    check("its name is gone before it says so: the next one gets the request", desk.files is not old and desk.files.dialogs[0].id == dialog.id)
    desk.files.dialogs[0].end("canceled")
    desk.ended(asked)
    asked, dialog = desk.show()
    desk.files.give_up_name()
    check("it gives up its name and says nothing more: an error soon", desk.ended(asked) == ENDED and 1 < asked.seconds < 4, f"{asked.seconds:.1f} s")
    check("and its dialog is closed", desk.until(lambda: not dialog.is_open, AT_ONCE), desk.files.closed)
    # What it has is its own, whatever the next one says.
    first = desk.files = Files(desk)
    asked, dialog = desk.show()
    desk.until(lambda: dialog.is_named)
    first.give_up_name()
    second = desk.files = Files(desk)
    second.dialogs.append(claimed := Dialog(second, GLib.Variant("(ssa{sv})", (dialog.id, "open", {})), None))
    claimed.end = lambda *_: None
    beside = Asked(desk)
    check("the next Files says that it has the request: an error all the same", desk.ended(asked) == ENDED and 1 < asked.seconds < 4, asked.result)
    second.dialogs[-1].end("canceled")
    desk.ended(beside)
    first.end()
    second.end()
    desk.wait(0.1)
    first = desk.files = Files(desk)
    asked, dialog = desk.show()
    desk.until(lambda: dialog.is_named)
    first.give_up_name()
    desk.wait(0.2)
    dialog.fail("Ending")
    check("the person had the dialog, and it says that it is ending without its name: an error, and no second dialog", desk.ended(asked) == ENDED and desk.files is first, asked.result)
    first.end()
    old.end()
    desk.files.end()

    desk.next = lambda: (one := Files(desk, is_silent=True), one.end())[0]
    starts, asked = desk.started, Asked(desk)
    check("a Files that ends as it starts: an error, and it is started once", desk.ended(asked) == ENDED and desk.started == starts + 1, (asked.result, desk.started - starts))
    # An older Files, that knows nothing of dialogs.
    desk.next = lambda: Files(desk, error="org.freedesktop.DBus.Error.UnknownInterface")
    asked = Asked(desk)
    check("a Files that has no dialogs: an error, at once", desk.ended(asked) == ENDED and asked.seconds < AT_ONCE, asked.result)
    desk.files.end()
    (desk.work / f"services/{FILES}.service").write_text(f"[D-BUS Service]\nName={FILES}\nExec=/bin/false\n")
    desk.bus.call(BUS[0], BUS[2], "ReloadConfig", path=BUS[1])
    asked = Asked(desk)
    check("Files cannot be started: an error, at once", desk.ended(asked) == ENDED and asked.seconds < AT_ONCE, asked.result)


def hands_on(desk):
    """What one Files has, and what waits, while the next one comes."""
    desk.entry("org.example.Slow", "X-Flatpak=org.example.Slow")
    desk.flatpak({"org.example.Slow": "sleep 2; echo hidden"})
    for is_name_first in (False, True):
        desk.next = lambda: Files(desk, shows=False)
        asked, beside = Asked(desk, "SaveFile"), Asked(desk, app="org.example.Slow")
        desk.until(lambda: desk.files and desk.files.dialogs)
        ending, desk.next = desk.files, lambda: Files(desk)
        if is_name_first:
            ending.give_up_name()
            desk.wait(0.1)
        ending.dialogs[0].fail("Ending")
        desk.wait(0.3)
        ending.end()
        desk.until(lambda: desk.files is not ending and desk.files.dialogs)
        when = f"a Files that quits, and {'loses its name before it says so' if is_name_first else 'says so first'}, as the entry of one of two requests is still read"
        check(f"{when}: neither ends", (asked.result, beside.result, len(ending.dialogs)) == (None, None, 1), (asked.result, beside.result))
        desk.until(lambda: len(desk.files.dialogs) == 2)
        for one in desk.files.dialogs:
            one.choose(desk.folder, "one.txt")
        check("and the next one serves both", (desk.ended(asked), desk.ended(beside)) == (DONE, DONE), (asked.result, beside.result))
        desk.files.end()
        desk.files = None
        desk.wait(1.1)  # an app is served one a second

    first = desk.files = Files(desk, shows=False)
    asked, dialog = desk.show()
    first.give_up_name()
    second = desk.files = Files(desk)
    desk.wait(0.2)
    dialog.fail("Ending")
    check("one quits as the next one is there already: that one gets the request at once", desk.until(lambda: second.dialogs, AT_ONCE), asked.result)
    second.dialogs[-1].choose(desk.folder, "one.txt")
    check("and serves it", desk.ended(asked) == DONE, asked.result)
    for one in (first, second):
        one.end()
    desk.wait(0.1)
    first = desk.files = Files(desk)
    asked, dialog = desk.show()
    desk.until(lambda: dialog.is_named)
    first.give_up_name()
    second = desk.files = Files(desk, error="org.freedesktop.DBus.Error.UnknownInterface")
    beside = Asked(desk)
    check("the next Files has no dialogs: an error for what waits, and for nothing else", desk.ended(beside) == ENDED and beside.seconds < AT_ONCE and asked.result is None, (beside.result, asked.result))
    dialog.choose(desk.folder, "one.txt")
    check("the one before it hands over what it has", desk.ended(asked) == DONE, asked.result)
    for one in (first, second):
        one.end()
    desk.wait(0.1)
    first = desk.files = Files(desk)
    asked, dialog = desk.show()
    desk.until(lambda: dialog.is_named)
    first.give_up_name()
    start, second = time.monotonic(), Files(desk)
    desk.wait(1.5)
    second.end()
    desk.ended(asked)
    seconds = time.monotonic() - start
    check("two go, one after the other: what the first one had ends two seconds after it went", asked.response == ENDED and 1.6 < seconds < 3, f"{seconds:.1f} s")
    first.end()


def hangs(desk):
    """A Files that answers nothing any more, and comes back."""
    asked, dialog = desk.show()
    beside, _ = desk.show()
    files, start = desk.files, time.monotonic()
    files.is_silent = True
    check("Files hangs: an error for each request", desk.until(lambda: asked.result and beside.result, 25) and {asked.response, beside.response} == {ENDED})
    seconds = time.monotonic() - start
    check("after 15 s without an answer", 14.5 < seconds < 21, f"{seconds:.1f} s")
    questions = files.heard.count("Alive")
    desk.wait(6)
    third = Asked(desk)
    check("the next request ends after two seconds", desk.ended(third) == ENDED and 1.8 < third.seconds < 3, f"{third.seconds:.1f} s")
    check("and nothing more is sent meanwhile", files.heard.count("Alive") == questions and files.heard.count("Choose") == 2, files.heard)
    files.wake()
    desk.wait(0.3)
    check("it answers again: the dialogs nobody waits for are closed", not any(one.is_open for one in files.dialogs) and len(files.closed) >= 2, files.closed)
    asked, dialog = desk.show()
    dialog.choose(desk.folder, "one.txt")
    check("and the next request is served", desk.ended(asked) == DONE and asked.seconds < AT_ONCE, asked.result)

    # It hangs with no request open, for longer than the 15 s, and comes back just as one waits.
    files.is_silent = True
    asked = Asked(desk)
    desk.until(lambda: "Choose" in [call[0] for call in files.waiting])
    asked.close()
    desk.wait(17)
    late = Asked(desk)
    desk.wait(1)
    check("a hang that began with a request that is gone: nothing piles up", [call[0] for call in files.waiting].count("Choose") == 1, [call[0] for call in files.waiting])
    files.wake()
    desk.until(lambda: len([one for one in files.dialogs if one.is_open]) == 1)
    left = [one for one in files.dialogs if one.is_open]
    check("it comes back within the two seconds: the request is served", late.result is None and len(left) == 1, late.result)
    left[0].choose(desk.folder, "two.txt")
    check("with its file", desk.ended(late) == DONE, late.result)


def loses(desk):
    """A Files that is well and has lost one of two requests."""
    lost, dialog = desk.show()
    kept, other = desk.show()
    desk.files.lost.add(dialog.id)
    check("a request that Files does not list any more: an error", desk.ended(lost, 25) == ENDED and 14.5 < lost.seconds < 22, f"{lost.seconds} s")
    check("the other goes on", kept.result is None and other.is_open)
    desk.files.misses_close = True
    closed, dialog = desk.show()
    closed.close()
    desk.wait(0.3)
    is_left = dialog.is_open
    check("a Close that was lost: said again once Files lists the dialog", is_left and desk.until(lambda: not dialog.is_open, 6) and desk.files.closed.count(dialog.id) == 1, (is_left, desk.files.closed))
    other.choose(desk.folder, "one.txt")
    check("and the request beside it gets its file", desk.ended(kept) == DONE)


def starts_slowly(desk):
    """The 30 seconds from the request to the dialog."""
    desk.next = None
    never = Asked(desk)
    check("a Files that never comes: an error after 30 s", desk.ended(never, 40) == ENDED and 29.5 < never.seconds < 32, f"{never.seconds} s")
    desk.files = Files(desk, shows=False)
    late = Asked(desk)
    dialog = desk.dialog()
    desk.wait(29.7)
    dialog.at = PERSON
    desk.wait(4)
    check("a dialog shown just before the 30 s end: it stays", late.result is None and dialog.is_open, late.result)
    dialog.choose(desk.folder, "one.txt")
    check("and is served", desk.ended(late) == DONE)


def answers_late(desk):
    """A Files whose answers to the question lag behind."""
    desk.next = lambda: Files(desk, shows=False)
    asked, dialog = desk.show()
    files = desk.files
    desk.until(lambda: asked.seconds or time.monotonic() > asked.start + 22, 30)
    files.held = []
    desk.until(lambda: files.held, 6)
    # That question was asked before the dialog was there, and its answer comes after the deadline.
    dialog.at = PERSON
    desk.until(lambda: len(files.held) > 1 or time.monotonic() > asked.start + 30.5, 10)
    files.let_go(1)
    desk.wait(0.5)
    files.let_go(9)
    files.held = None
    desk.wait(3)
    check("shown in time, and an answer from before that comes late: it stays", asked.result is None and dialog.is_open, asked.result)
    dialog.choose(desk.folder, "one.txt")
    check("and is served", desk.ended(asked) == DONE, asked.result)

    # It is confirmed between two questions: the person is never seen to have it.
    asked, dialog = desk.show()
    dialog.at, start = HANDING_OVER, time.monotonic()
    desk.ended(asked, 25)
    seconds = time.monotonic() - start
    check("confirmed at once, and nothing comes: an error, 10 s after it was seen", asked.response == ENDED and 9.5 < seconds < 19, f"{seconds:.1f} s")


def shows_nothing(desk):
    """A Files that is well, and shows no dialog; then one that never ends handing over."""
    desk.next = lambda: Files(desk, shows=False)
    asked, dialog = desk.show()
    check("no dialog on the screen: an error after 30 s and one more question", desk.ended(asked, 40) == ENDED and 29.5 < asked.seconds < 34, f"{asked.seconds} s")
    check("and Files is told", desk.until(lambda: not dialog.is_open))
    desk.files.shows = True
    asked, dialog = desk.show()
    desk.wait(6)
    dialog.at, start = HANDING_OVER, time.monotonic()
    check("confirmed, and nothing comes: an error", desk.ended(asked, 25) == ENDED, asked.result)
    seconds = time.monotonic() - start
    # Seen at the next question, which is at most 5 s later.
    check("10 s after it was seen, and one more question", 9.5 < seconds < 19, f"{seconds:.1f} s")
    asked, dialog = desk.show()
    for dialog.at in (PERSON, HANDING_OVER, PERSON, HANDING_OVER):
        desk.wait(5.5)
    dialog.choose(desk.folder, "one.txt")
    check("back to the person twice: the time begins again each time", desk.ended(asked) == DONE, asked.result)


def stalls(desk):
    """A bus that takes nothing any more: this program can tell nobody anything, and starts anew."""
    asked, dialog = desk.show()
    desk.wait(0.3)
    pid, daemon = desk.bus.pid(), desk.bus.daemon.pid
    os.kill(pid, signal.SIGSTOP)
    for _ in range(170):  # their answers are more than the bus can be sent at a time; without a callback there are none
        desk.front.call(NAME, PATH, "org.freedesktop.DBus.Introspectable", "Introspect", None, None, 0, 60000, None, lambda *_: None)
    desk.wait(1)
    os.kill(daemon, signal.SIGSTOP)
    os.kill(pid, signal.SIGCONT)
    start = time.monotonic()
    try:
        desk.until(lambda: has_ended(pid), 20)
        seconds = time.monotonic() - start
    finally:
        os.kill(daemon, signal.SIGCONT)
    # The next thing it has to say is the question to Files, which is at most 5 s later.
    check("the bus stands still with a request open: the program ends", has_ended(pid) and 9 < seconds < 17, f"{seconds:.1f} s")
    check("and says why", "takes nothing any more" in desk.log(), desk.log()[-300:])
    check("the app does not wait on", desk.until(lambda: asked.result), asked.result)
    dialog.end("canceled")
    asked, dialog = desk.show()
    dialog.choose(desk.folder, "one.txt")
    check("the bus goes on: the next request is served", desk.ended(asked) == DONE, asked.result)


def lasts(desk):
    """A person who takes their time."""
    asked, dialog = desk.show()
    pid = desk.bus.pid()

    def runs():
        text = Path(f"/proc/{pid}/status").read_text()
        return sum(int(line.split()[1]) for line in text.splitlines() if "ctxt_switches" in line)

    desk.wait(2)
    before, questions = runs(), desk.files.heard.count("Alive")
    desk.wait(125)
    after, questions = runs(), desk.files.heard.count("Alive") - questions
    check("a dialog open for two minutes: still there", asked.result is None and dialog.is_open and 23 <= questions <= 26, f"{questions} questions, {after - before} wakeups")
    dialog.choose(desk.folder, "one.txt")
    check("and it gets its file", desk.ended(asked) == DONE and asked.seconds > 125, asked.result)
    desk.wait(1)
    before = runs()
    desk.wait(6)
    check("with no request it does not wake", runs() - before == 0, runs() - before)


def disks(desk):
    """Disks that stop answering, and one that is slow."""
    names = [f"{number:04}" for number in range(1000)]
    places = [Disk(desk.work / f"disk {number}", names) for number in range(4)]
    opened = [os.open(place.path, os.O_PATH) for place in places]
    several = {"multiple": GLib.Variant("b", True)}

    def choose(number, count=1, options=None):
        """Its files are named with no lasting numbers, as a USB stick's are."""
        asked, dialog = desk.show(options=options)
        dialog.end("chosen", {"items": GLib.Variant("a(uayutt)", [(0, name.encode(), 2, 0, 0) for name in names[:count]])}, [opened[number]])
        return asked, time.monotonic()

    def is_served(what):
        """What a request of another app has, for a document on the computer. One that never comes to
        Files is said here too: a look on the thread that serves everybody would hold it up."""
        before, asked = desk.count(), Asked(desk)
        if desk.until(lambda: desk.count() > before, AT_ONCE):
            desk.files.dialogs[-1].choose(desk.folder, "one.txt")
        check(f"{what}: a file of another disk is given at once", desk.ended(asked, AT_ONCE) == DONE and asked.seconds < AT_ONCE, (asked.result, asked.seconds))
        seconds = timed(desk.bus.read_all)
        check(f"{what}: the settings portal answers as before", seconds < 0.25, f"{seconds * 1000:.1f} ms")

    try:
        asked, _ = choose(0, 3, several)
        check("files with no lasting numbers are given", desk.ended(asked) == DONE and asked.result[1]["uris"] == desk.uri(*names[:3], folder=places[0].path), asked.result)
        asked, dialog = desk.show("SaveFile")
        dialog.end("chosen", {"items": GLib.Variant("a(uayutt)", [(0, b"new", 0, 0, 0)])}, [opened[0]])
        check("and a new name beside them", desk.ended(asked) == DONE, asked.result)
        places[0].is_nameless = True
        asked, _ = choose(0, 1)
        check("a disk that does not say what it is: its files have to be named by number", desk.ended(asked) == ENDED, asked.result)
        places[0].is_nameless = False
        places[1].delay = 0.012
        asked, start = choose(1, 1000, several)
        check("a thousand files on a slow disk: all of them", desk.ended(asked, 35) == DONE and len(asked.result[1]["uris"]) == 1000 and time.monotonic() - start > 6, f"{time.monotonic() - start:.1f} s")
        long, start = choose(1, 600, several)
        desk.wait(1)
        is_served("a slow disk")
        short, _ = choose(1)
        check("a second choice on the slow disk waits its turn, and is given", desk.ended(short, 20) == DONE and long.response == DONE, (short.result, long.response, f"{time.monotonic() - start:.1f} s"))
        long, _ = choose(1, 600, several)
        short, start = choose(1)
        long.close()
        check("the one before it is closed: its turn comes at once", desk.ended(short) == DONE and time.monotonic() - start < AT_ONCE, short.result)
        places[1].delay = 0

        places[0].die()
        first, start = choose(0)
        desk.wait(2)
        is_served("one dead disk")
        second, again = choose(0)
        check("a dead disk: an error after 5 s", desk.ended(first, 9) == ENDED and 4.9 < time.monotonic() - start < 7.5, f"{time.monotonic() - start:.1f} s")
        check("and with it for the one that waited its turn", desk.ended(second, AT_ONCE) == ENDED, second.result)
        third, again = choose(0)
        check("the next one, with the first still stuck: at once", desk.ended(third) == ENDED and time.monotonic() - again < AT_ONCE, third.result)
        for place in places[1:]:
            place.die()
        stuck = [choose(number)[0] for number in (1, 2)]
        is_served("three dead disks")
        stuck.append(choose(3)[0])
        asked, dialog = desk.show()
        dialog.choose(desk.folder, "one.txt")
        check("four at the same time: each of them ends, and a good one that waited its turn", desk.until(lambda: all(one.response == ENDED for one in [*stuck, asked]), 9), [one.result for one in [*stuck, asked]])
        asked, dialog = desk.show()
        dialog.choose(desk.folder, "one.txt")
        check("from then on an error at once, also for a good one", desk.ended(asked) == ENDED and asked.seconds < AT_ONCE, asked.result)
        for place in places:
            place.live()
        desk.until(lambda: desk.held() == desk.at_rest)
        for number in range(4):
            asked, _ = choose(number)
            check(f"disk {number} answers again, and is served", desk.ended(asked) == DONE, asked.result)
        is_served("all well again")

        # Files sees another folder there than this program does: here one that something is mounted on.
        under = desk.folder / "under"
        under.mkdir()
        opened.append(os.open(under, os.O_PATH))
        places.append(Disk(under, names))
        asked, dialog = desk.show("SaveFile")
        dialog.end("chosen", {"items": GLib.Variant("a(uayutt)", [(0, b"new", 0, 0, 0)])}, [opened[-1]])
        check("a folder whose path leads to another one: an error", desk.ended(asked) == ENDED, asked.result)

        # The folder of the person's own apps is on a slow one: its two questions take 0.3 s.
        entries = Disk(desk.work / "home/.local/share", names)
        places.append(entries)
        entries.delay = 0.15
        asked, dialog = desk.show()
        waited = time.monotonic() - asked.start
        dialog.choose(desk.folder, "one.txt")
        check("an app's entry on a slow disk: Files is asked once it is read, and the file is given to read and write",
              desk.ended(asked) == DONE and 0.3 <= waited < AT_ONCE and asked.result[1]["writable"] is True, (asked.result, waited))
        six = [Asked(desk) for _ in range(6)]
        desk.until(lambda: len([one for one in desk.files.dialogs if one.is_open]) == 6)
        waited = time.monotonic() - six[0].start
        for one in desk.files.dialogs:
            one.choose(desk.folder, "one.txt")
        check("six apps at a stroke, four entries read at a time: the others wait their turn, and all may save",
              desk.until(lambda: all(one.response == DONE for one in six)) and all(one.result[1]["writable"] for one in six) and waited < 3, (waited, [one.result for one in six]))
        # And on a dead one. The service cannot know that it is, and gives a slow one its time.
        entries.die()
        questions, asked = desk.files.heard.count("Alive"), Asked(desk)
        save, dialog = desk.show("SaveFile")
        check("an app whose entry is not read: Files is not asked yet, and a save beside it goes on",
              asked.result is None and dialog.kind == "save" and save.start + AT_ONCE > time.monotonic(), dialog.kind)
        dialog.end("canceled")
        count = len(desk.files.dialogs)
        desk.wait(3)
        check("nor is it asked anything over and over meanwhile", desk.files.heard.count("Alive") - questions <= 3 and len(desk.files.dialogs) == count, desk.files.heard[-9:])
        desk.until(lambda: len(desk.files.dialogs) > count)
        waited, dialog = time.monotonic() - asked.start, desk.files.dialogs[-1]
        dialog.choose(desk.folder, "one.txt")
        check("after 5 s the dialog comes without it, and the file is given to read only",
              desk.ended(asked) == DONE and 4.9 < waited < 5 + AT_ONCE and asked.result[1]["writable"] is False, (asked.result, waited))
        check("the log says which app it was", f'"{dialog.details["app"]}": neither its installed entry nor Flatpak says' in desk.log(), desk.log()[-300:])
        asked = Asked(desk)
        desk.wait(0.2)
        check("closed while its entry is read: ended at once", asked.response is None and asked.close() < AT_ONCE / 2 and desk.ended(asked, AT_ONCE / 4) == ENDED, asked.result)
        for _ in range(4):
            Asked(desk).close()
        asked = Asked(desk)
        dialog = desk.until(lambda: len(desk.files.dialogs) > count + 1, 7) and desk.files.dialogs[-1]
        waited = time.monotonic() - asked.start
        dialog.choose(desk.folder, "one.txt")
        check("with four entries that are not read, no more is begun: the dialog after the same 5 s, and reading only",
              desk.ended(asked) == DONE and 4.9 < waited < 5 + AT_ONCE and asked.result[1]["writable"] is False, (asked.result, waited))
        waiting = lambda: desk.held()[1] - desk.at_rest[1]
        check("and no more than four threads wait for that disk", desk.until(lambda: waiting() == 4, AT_ONCE), waiting())
    finally:
        for descriptor in opened:
            os.close(descriptor)
        for place in places:
            place.close()


def flooded(desk):
    """The front end passes on whatever apps send, as fast as they can; others send what is not theirs
    to send. Another app, and the settings portal, are served."""
    huge, long = [GLib.Variant("(osssa{sv})", ("/a", "org.example.Huge", "", "n" * size, {})) for size in (60_000_000, 500_000)]
    stranger = desk.bus.connect()
    open_file = lambda connection, arguments: connection.call_sync(NAME, PATH, CHOOSER, "OpenFile", arguments, None, 0, 20000, None)

    def ask_and_close(number):
        handle = f"/org/freedesktop/portal/desktop/request/1_2/f{threading.get_ident()}_{number}"
        arguments = GLib.Variant("(osssa{sv})", (handle, "org.example.Flood", "", "", {}))
        desk.front.call(NAME, PATH, CHOOSER, "OpenFile", arguments, None, 0, 20000, None, None)
        desk.front.call_sync(NAME, handle, REQUEST, "Close", None, None, 0, 20000, None)

    def many(number):
        """Not waiting for the answers, but for one in fifty."""
        if number % 50:
            stranger.call(NAME, PATH, CHOOSER, "OpenFile", long, None, 0, 20000, None, None)
        else:
            open_file(stranger, long)

    kinds = {
        "requests closed at once": [ask_and_close] * 4 + [lambda _: stranger.call_sync(NAME, "/a", REQUEST, "Close", None, None, 0, 20000, None)],
        "messages of 500 KB": [lambda _: open_file(desk.front, long)] * 2 + [many] * 2,
        "messages of 60 MB": [lambda _: open_file(desk.front, huge), lambda _: open_file(stranger, huge)],
    }
    asked, dialog = desk.show()
    for what, calls in kinds.items():
        stop, counts = threading.Event(), []

        def again(call):
            count = 0
            while not stop.is_set():
                with contextlib.suppress(GLib.Error):
                    call(count)
                count += 1
            counts.append(count)

        threads = [threading.Thread(target=again, args=(call,)) for call in calls]
        for thread in threads:
            thread.start()
        times, waits, most, start = [], [], (0, 0), time.monotonic()
        mine = lambda: [one for one in desk.files.dialogs if one.is_open and one.details["app"] == "org.example.Other"]
        try:
            while time.monotonic() < start + 4:
                times.append(timed(lambda: desk.bus.read_all(timeout=20000)))
                if len(waits) < 3 and time.monotonic() > start + len(waits) * 1.1:
                    other = Asked(desk, app="org.example.Other")
                    if desk.until(mine, 10):
                        mine()[0].choose(desk.folder, "one.txt")
                    waits.append((desk.ended(other, 10), round(other.seconds or 0, 3)))
                most = max(most, desk.held())
                desk.until(lambda: True)
        finally:
            stop.set()
            for thread in threads:
                thread.join()
        middle, peak = statistics.median(times), desk.bus.status("VmHWM") / 1024
        check(f"{what}: another app's requests are served", len(waits) == 3 and {response for response, _ in waits} == {DONE}, waits)
        check(f"{what}: the settings portal answers", middle < 0.1 and max(times) < 3, f"{sum(counts)} calls beside {len(times)}; median {middle * 1000:.1f} ms, longest {max(times) * 1000:.0f} ms")
        check(f"{what}: memory, threads and descriptors stay small", peak < 64 and most[0] < 60 and most[1] <= 12, f"peak {peak:.0f} MB, at most {most[0]} descriptors and {most[1]} threads")
    check("the dialog that was there is still there", asked.result is None and dialog.is_open)
    dialog.end("canceled")
    desk.ended(asked)
    desk.until(lambda: not [one for one in desk.files.dialogs if one.is_open])


def through(desk):
    """An app outside a sandbox, and the real front end."""
    app, portal = desk.bus.connect(), "org.freedesktop.portal.FileChooser"
    responses = {}
    app.signal_subscribe(FRONT, "org.freedesktop.portal.Request", "Response", None, None, 0, lambda *signal: responses.update({signal[2]: signal[-1].unpack()}))

    def ask(method="OpenFile", options=None, connection=app):
        desk.wait(1.1)  # an app is served one a second
        before, options = desk.count(), options or {}
        options = {"handle_token": GLib.Variant("s", f"t{next(numbers)}"), **options}
        handle, = connection.call_sync(FRONT, PATH, portal, method, GLib.Variant("(ssa{sv})", ("", "A title", options)), None, 0, 25000, None).unpack()
        return handle, desk.dialog(before + 1)

    def answered(handle):
        desk.until(lambda: handle in responses)
        return responses.get(handle, (None, {}))

    compositor = fake_compositor(desk)
    handle, dialog = ask()
    # What the front end really writes into the path is what the program reads the caller from.
    told = (compositor.callers[-1:], dialog.details.get("parent")) == (([os.getpid()], "wayland:h1") if knows_processes(desk) else ([], None))
    check("the compositor is told that this process asked", told,
          (compositor.callers, dialog.details.get("parent"), handle))
    check("an app's request reaches Files", (dialog.kind, dialog.details["title"], dialog.details["several"]) == ("open", "A title", False), dialog.details)
    dialog.choose(desk.folder, "one.txt")
    seen = answered(handle)
    check("one file", seen[0] == DONE and seen[1]["uris"] == desk.uri("one.txt"), seen)
    filters = [("All\u200f", [(0, "*")]), ("Text " + "t" * 300, [(1, "text/plain")])]
    choices = [("encoding", "Encoding", [("utf8", "Unicode"), ("latin", "Western")], "latin")]
    handle, dialog = ask(options={"multiple": GLib.Variant("b", True), "filters": GLib.Variant("a(sa(us))", filters), "choices": GLib.Variant("a(ssa(ss)s)", choices)})
    odd = "a #%?\udcff é.txt"
    (desk.folder / odd).touch()
    dialog.choose(desk.folder, "two.txt", odd, "one.txt", filter=1)
    seen = answered(handle)
    check("three files in order, a name that is no text among them", seen[0] == DONE and seen[1]["uris"] == desk.uri("two.txt", odd, "one.txt"), seen)
    check("its filter as it sent it, and its menus", (seen[1].get("current_filter"), seen[1].get("choices")) == (filters[1], [("encoding", "latin")]), seen)
    handle, dialog = ask("SaveFile", {"current_name": GLib.Variant("s", "Report.pdf"), "current_folder": GLib.Variant("ay", os.fsencode(desk.folder) + b"\0")})
    check("a save's name and folder reach Files", (dialog.details.get("name"), bytes(dialog.details.get("folder", []))) == ("Report.pdf", os.fsencode(desk.folder)), dialog.details)
    dialog.choose(desk.folder, "Report.pdf")
    seen = answered(handle)
    check("a save under a new name", seen[0] == DONE and seen[1]["uris"] == desk.uri("Report.pdf"), seen)
    (home := desk.work / "home/files").joinpath("Photos").mkdir(parents=True)
    handle, dialog = ask(options={"directory": GLib.Variant("b", True)})
    dialog.choose(home, "Photos")
    seen = answered(handle)
    check("a folder", dialog.details["picks"] == "folders" and seen[0] == DONE and seen[1]["uris"] == desk.uri("Photos", folder=home), (dialog.details, seen))
    handle, dialog = ask()
    dialog.end("canceled")
    check("canceled: 1", answered(handle)[0] == CANCELED, answered(handle))
    handle, dialog = ask()
    dialog.fail("Failed")
    check("failed: 2", answered(handle)[0] == ENDED, answered(handle))
    handle, dialog = ask()
    app.call_sync(FRONT, handle, "org.freedesktop.portal.Request", "Close", None, None, 0, 5000, None)
    check("the app closes it: the dialog goes", desk.until(lambda: not dialog.is_open))
    other = desk.bus.connect()
    handle, dialog = ask(connection=other)
    other.close_sync(None)
    check("the app ends: the dialog goes", desk.until(lambda: not dialog.is_open))
    handle, dialog = ask()
    desk.files.end()
    check("Files ends: 2", answered(handle)[0] == ENDED, answered(handle))
    handle, dialog = ask()
    os.kill(desk.bus.pid(FRONT), signal.SIGKILL)
    check("the front end ends: the dialog goes", desk.until(lambda: not dialog.is_open))
    handle, dialog = ask()
    dialog.choose(desk.folder, "three.txt")
    seen = answered(handle)
    check("the next front end is served", seen[0] == DONE and seen[1]["uris"] == desk.uri("three.txt"), seen)


def has_lasting_numbers(folder):
    """Whether a file's number is its own for as long as it is there: by the name of its file system."""
    return subprocess.run(["stat", "-f", "-c", "%T", folder], capture_output=True, text=True).stdout.strip() in ("btrfs", "ext2/ext3", "xfs", "tmpfs")


def framework(desk):
    """The real half of Files, in the framework, with no display and with the person's part said in
    each request's title (kit/packages/apps/test/files.mjs)."""
    folder = {"current_folder": GLib.Variant("ay", os.fsencode(desk.folder) + b"\0")}
    asks = lambda title, method="OpenFile", app=None, **options: Asked(desk, method, {**folder, **options}, app, title=title)
    names = lambda *names: json.dumps(names)

    def lines():
        """What it has written so far."""
        return [json.loads(line) for line in desk.log().splitlines() if line.startswith("{")]

    def shown(asked):
        """The id it has for the newest request, once there is one more."""
        requests = lambda: [line["request"]["id"] for line in lines() if "request" in line]
        desk.until(lambda: len(requests()) > len(seen), 20)
        seen[:] = requests()
        return seen[-1]

    seen = []
    ends = lambda dialog: [line["ended"] for line in lines() if line.get("id") == dialog and "ended" in line]
    asked = asks(names("two.txt", "one.txt"), multiple=GLib.Variant("b", True))
    check("two files, in the order chosen", desk.ended(asked, 20) == DONE and asked.result[1]["uris"] == desk.uri("two.txt", "one.txt"), (asked.result, f"{asked.seconds} s with its start"))
    shown(asked)
    asked = asks(names("one.txt"))
    check("one more", desk.ended(asked) == DONE and asked.result[1] == {"uris": desk.uri("one.txt"), "writable": True}, (asked.result, asked.seconds))
    shown(asked)
    asked = asks(names("new.txt"), "SaveFile")
    dialog = shown(asked)
    check("a save under a new name", desk.ended(asked) == DONE and asked.result[1] == {"uris": desk.uri("new.txt")}, (asked.result, [line for line in lines() if line.get("id") == dialog]))
    asked = asks(names("one.txt"), "SaveFile")
    check("a save over a file", desk.ended(asked) == DONE and asked.result[1] == {"uris": desk.uri("one.txt")}, asked.result)
    shown(asked)
    odd = os.path.join(os.fsencode(desk.folder), b"a \xff%20#?")
    os.mkdir(odd)
    Path(os.fsdecode(os.path.join(odd, "é %.txt".encode()))).touch()
    filters = [("All\u200f", [(0, "*")]), ("Text", [(1, "text/plain"), (0, "*.txt")])]
    asked = Asked(desk, options={"current_folder": GLib.Variant("ay", odd + b"\0"), "filters": GLib.Variant("a(sa(us))", filters), "current_filter": GLib.Variant("(sa(us))", filters[1])}, title=names("é %.txt"))
    check("a folder whose name is no text, and a filter", desk.ended(asked) == DONE and asked.result[1]["uris"] == desk.uri("é %.txt", folder=odd) and asked.result[1].get("current_filter") == filters[1], asked.result)
    shown(asked)
    asked = asks("cancel")
    check("canceled: 1", desk.ended(asked) == CANCELED, asked.result)
    shown(asked)
    asked = asks("wait")
    dialog = shown(asked)
    asked.close()
    check("closed: the code that has the dialog is told", desk.until(lambda: ends(dialog) == ["by the desktop"]) and desk.ended(asked) == ENDED, ends(dialog))
    home = desk.work / "home/files"
    for name in ("Photos", "Music", ".hidden"):
        (home / name).mkdir(parents=True)
    in_home = {"current_folder": GLib.Variant("ay", os.fsencode(home) + b"\0"), "directory": GLib.Variant("b", True)}
    asked = asks(names("Photos"), **in_home)
    check("a folder", desk.ended(asked) == DONE and asked.result[1] == {"uris": desk.uri("Photos", folder=home), "writable": True}, asked.result)
    shown(asked)
    asked = asks(names("Photos", "Music"), **in_home, multiple=GLib.Variant("b", True))
    check("two folders, in the order chosen", desk.ended(asked) == DONE and asked.result[1]["uris"] == desk.uri("Photos", "Music", folder=home), asked.result)
    shown(asked)
    for what, name in (("Home as a whole", ""), ("a hidden folder in Home", ".hidden")):
        asked = asks(names(name), **in_home)
        dialog = shown(asked)
        check(f"{what}: said to the dialog, and not first by this program", desk.ended(asked) == CANCELED and [line["pin"] for line in lines() if line.get("id") == dialog and "pin" in line] == ["notAllowed"], asked.result)

    sandboxed(desk)
    for what, options in (("a file", {}), ("a folder", in_home)):
        name = "Photos" if options else "one.txt"
        for access in ("save", "read"):
            asked = asks(json.dumps({"names": [name], "access": access}), app=next(EDITORS), **options)
            check(f"{what}, and the person leaves the choice at {access!r}", desk.ended(asked) == DONE and asked.result[1]["writable"] is (access == "save"), asked.result)
            dialog = shown(asked)
            given = [line["request"].get("access") for line in lines() if line.get("request", {}).get("id") == dialog]
            check("the choice began with saving", given == ["save"], given)

    # The file is replaced once Files has compared it, and before this program looks.
    waiting = asks("wait")
    held = shown(waiting)
    files, program = desk.bus.pid(FILES), desk.bus.pid()
    os.kill(files, signal.SIGSTOP)
    asked = asks(names("three.txt"))
    desk.wait(0.5)
    os.kill(program, signal.SIGSTOP)
    os.kill(files, signal.SIGCONT)
    dialog = shown(asked)
    is_pinned = desk.until(lambda: [line for line in lines() if line.get("id") == dialog and line.get("pin") == "pinned"])
    (desk.folder / "another").write_text("another")
    (desk.folder / "another").rename(desk.folder / "three.txt")
    os.kill(program, signal.SIGCONT)
    # Where nothing tells one file from another, the new one is given: that is agreed.
    outcome = ENDED if has_lasting_numbers(desk.folder) else DONE
    check(f"a file replaced after Files has compared it: {'an error' if outcome == ENDED else 'not seen on this file system'}", desk.ended(asked) == outcome and bool(is_pinned), (is_pinned, asked.result))

    beside = asks("wait")
    other = shown(beside)
    desk.bus.stop()
    check("this program ends: the dialogs end, and their code is told", desk.until(lambda: ends(held) == ends(other) == ["by the desktop"]), (ends(held), ends(other)))
    asked = asks(names("one.txt"))
    check("started again, it is served by the same Files", desk.ended(asked) == DONE, asked.result)
    shown(asked)

    asked = asks("wait")
    shown(asked)
    os.kill(files, signal.SIGSTOP)
    check("Files stands still: an error", desk.ended(asked, 25) == ENDED and 14 < asked.seconds < 22, asked.seconds)
    asked = asks(names("one.txt"))
    check("the next request ends after two seconds", desk.ended(asked) == ENDED and asked.seconds < 3, asked.seconds)
    os.kill(files, signal.SIGCONT)
    desk.wait(1)
    asked = asks(names("two.txt"))
    check("it goes on: the next one is served", desk.ended(asked) == DONE, asked.result)
    desk.wait(0.5)
    shown(asked)
    asked = asks("wait")
    shown(asked)
    os.kill(files, signal.SIGKILL)
    check("Files is killed: an error at once", desk.ended(asked, AT_ONCE) == ENDED, asked.result)
    asked = asks(names("one.txt"))
    check("and the next one starts it again", desk.ended(asked, 20) == DONE and desk.bus.pid(FILES) != files, asked.result)


EDITORS = (f"org.example.Editor{number}" for number in itertools.count(1))


def sandboxed(desk):
    """Apps in a sandbox that do not reach the person's Home by themselves: they have the choice."""
    apps = [f"org.example.Editor{number}" for number in range(1, 9)]
    for app in apps:
        desk.entry(app, f"X-Flatpak={app}")
    desk.flatpak({app: "hidden" for app in apps})


def framework_before(desk):
    """The same with an app that knows neither folders nor the choice between reading only and saving."""
    folder = {"current_folder": GLib.Variant("ay", os.fsencode(desk.folder) + b"\0")}
    lines = lambda: [json.loads(line)["request"] for line in desk.log().splitlines() if line.startswith('{"request"')]
    sandboxed(desk)
    asked = Asked(desk, options=folder, app=next(EDITORS), title='["one.txt"]')
    check("an app in a sandbox opens a file: it may save, as the choice begins", desk.ended(asked, 20) == DONE and asked.result[1] == {"uris": desk.uri("one.txt"), "writable": True}, asked.result)
    check("the app that shows the dialog is not told of a choice", desk.until(lambda: len(lines()) == 1) and "access" not in lines()[0], lines())
    asked = Asked(desk, options={**folder, "directory": GLib.Variant("b", True)}, app=next(EDITORS), title='["one.txt"]')
    check("a folder: an error, and that app hears nothing", desk.ended(asked) == ENDED and len(lines()) == 1, asked.result)
    check("no key was passed over", "passed over" not in desk.log(), desk.log()[-600:])


class Parents:
    """A compositor that has only `rouge_parent_v1`. `says`: a handle, None for "none", or "stuck": it
    answers nothing to `ask`; or what is called at that moment for one of these. `asked`: the apps; `open`: the connections that asked and are still there."""

    def __init__(self, path, offers=True):
        self.says, self.offers, self.asked, self.open, self.most = "h1", offers, [], set(), 0
        self.callers = []
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(str(path))
        self.listener.listen()
        threading.Thread(target=self.accept, daemon=True).start()

    def accept(self):
        with contextlib.suppress(OSError):
            while True:
                connection, _ = self.listener.accept()
                threading.Thread(target=self.serve, args=(connection,), daemon=True).start()

    def serve(self, connection):
        objects, hung = {1: "display"}, False
        def tell(object, event, body=b""):
            connection.sendall(struct.pack("=II", object, (8 + len(body)) << 16 | event) + body)
        def text(value):
            return struct.pack("=I", len(value) + 1) + value + bytes(4 - len(value) % 4)
        def take(size):
            data = b""
            while len(data) < size:
                if not (more := connection.recv(size - len(data))):
                    raise EOFError
                data += more
            return data
        with contextlib.suppress(EOFError, OSError):
            while True:
                object, second = struct.unpack("=II", take(8))
                request, body = second & 0xffff, take((second >> 16) - 8)
                kind = objects.get(object)
                if (kind, request) == ("display", 0):
                    if not hung:
                        id, = struct.unpack("=I", body)
                        tell(id, 0, bytes(4))
                        tell(1, 1, body)
                elif (kind, request) == ("display", 1):
                    id, = struct.unpack("=I", body)
                    objects[id] = "registry"
                    if self.offers:
                        tell(id, 0, struct.pack("=I", 7) + text(b"rouge_parent_manager_v1") + struct.pack("=I", 2))
                elif (kind, request) == ("registry", 0):
                    objects[struct.unpack("=I", body[-4:])[0]] = "manager"
                elif (kind, request) == ("manager", 2):
                    id, size = struct.unpack("=II", body[:8])
                    self.asked.append(body[8:8 + size - 1].decode())
                    self.callers.append(struct.unpack("=I", body[-4:])[0])
                    objects[id] = "answer"
                    self.open.add(connection)
                    self.most = max(self.most, len(self.open))
                    says = self.says() if callable(self.says) else self.says
                    if says == "stuck":
                        hung = True
                    elif says:
                        tell(id, 0, text(says.encode()))
                    else:
                        tell(id, 1)
        self.open.discard(connection)


def fake_compositor(desk):
    """`Parents`, and what tells the program where it is."""
    node = Gio.DBusNodeInfo.new_for_xml('<node><interface name="org.freedesktop.systemd1.Manager"><property name="Environment" type="as" access="read"/></interface></node>')
    manager, environment = desk.bus.connect(), ["WAYLAND_DISPLAY=wayland-p"]
    manager.register_object("/org/freedesktop/systemd1", node.interfaces[0], None, lambda *_: GLib.Variant("as", environment), None)
    manager.call_sync(*BUS, "RequestName", GLib.Variant("(su)", ("org.freedesktop.systemd1", 4)), None, 0, 5000, None)
    # (The connection is kept: the name goes with it.)
    desk.manager = manager
    return Parents(desk.work / "run/wayland-p")


def knows_processes(desk):
    """Whether this machine's bus gives a descriptor of a connection's process, as the image's does
    (dbus 1.16). An older one does not, and then no process is told to anyone."""
    connection = desk.bus.connect()
    said = connection.call_sync(*BUS, "GetConnectionCredentials", GLib.Variant("(s)", (connection.get_unique_name(),)), None, 0, 5000, None)
    connection.close_sync(None)
    knows = "ProcessFD" in said.unpack()[0]
    if not knows:
        print("UNJUDGED dialogs: this bus gives no process descriptors: that a program is found by its process is not checked")
    return knows


def parents(desk):
    """A request that names no window is given the one that the compositor names, for as long as it lasts."""
    compositor = fake_compositor(desk)
    # An app of its own for each request: one app is slowed down.
    ids = (f"org.example.Mail{number}" for number in itertools.count())
    given = lambda dialog: dialog.details.get("parent")
    over = lambda count: desk.until(lambda: len(compositor.open) == count)

    asked, dialog = desk.show(app=next(ids), parent="wayland:w1")
    check("a request that names its window keeps it, and nothing is asked", given(dialog) == "wayland:w1" and compositor.asked == [], (given(dialog), compositor.asked))
    dialog.end("canceled")
    desk.ended(asked)
    for what, parent in (("none", ""), ("another system's", "x11:12")):
        app = next(ids)
        asked, dialog = desk.show(app=app, parent=parent)
        check(f"a parent that is {what}: the compositor is asked by the app's id, and Files gets its window", given(dialog) == "wayland:h1" and compositor.asked[-1] == app, (given(dialog), compositor.asked))
        check("the handle stands while the dialog is there", over(1) and dialog.is_open, len(compositor.open))
        dialog.choose(desk.folder, "one.txt")
        check("and is withdrawn once the request is answered", desk.ended(asked) == DONE and over(0), (asked.result, len(compositor.open)))
    asked, dialog = desk.show(app=next(ids), parent="")
    asked.close()
    check("withdrawn when the app closes the request", desk.until(lambda: not dialog.is_open) and over(0), len(compositor.open))
    asked, dialog = desk.show(app=next(ids), parent="")
    desk.front.close_sync(None)
    check("withdrawn when the front end is gone", over(0), len(compositor.open))
    desk.front = desk.front_end()
    # The front end writes who asked it into the request's path: a connection of this process here.
    def of(connection_name, number):
        sender = connection_name[1:].replace(".", "_")
        return f"/org/freedesktop/portal/desktop/request/{sender}/p{number}"
    asker = desk.bus.connect()
    mine = asker.get_unique_name()
    knows = knows_processes(desk)
    before = len(compositor.asked)
    asked, dialog = desk.show(app="", parent="", handle=of(mine, 1))
    if knows:
        check("a program with no id: the compositor is told which process asked, and Files gets its window",
              given(dialog) == "wayland:h1" and (compositor.asked[-1], compositor.callers[-1]) == ("", os.getpid()), (given(dialog), compositor.asked[-1:], compositor.callers[-1:]))
    else:
        check("a program with no id, whose process the bus cannot show: nothing is asked", given(dialog) is None and len(compositor.asked) == before,
              (given(dialog), compositor.asked[before:]))
    dialog.end("canceled")
    desk.ended(asked)
    asked, dialog = desk.show(app=next(ids), parent="", handle=of(mine, 2))
    check("one with an id: the process is told beside it, where it is known", given(dialog) == "wayland:h1" and compositor.callers[-1] == (os.getpid() if knows else 0), compositor.callers[-1:])
    dialog.end("canceled")
    desk.ended(asked)
    if knows:
        # A number is the caller's only while it runs: one that ends while the compositor judges leaves it to another.
        program = subprocess.Popen([sys.executable, "-I", "-c", "import sys; from gi.repository import Gio; "
                                    "c = Gio.DBusConnection.new_for_address_sync(sys.argv[1], Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION, None, None); "
                                    "print(c.get_unique_name(), flush=True); sys.stdin.read()", desk.bus.address], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        theirs = program.stdout.readline().strip()

        def ends_it():
            program.kill()
            program.wait()
            return "h1"

        compositor.says = ends_it
        asked, dialog = desk.show(app="", parent="", handle=of(theirs, 3))
        check("one that ends while the compositor is asked: the window it names is not taken",
              given(dialog) is None and compositor.callers[-1] == program.pid and over(0), (given(dialog), compositor.callers[-1:], program.pid, len(compositor.open)))
        compositor.says = "h1"
        dialog.end("canceled")
        desk.ended(asked)
    # Each program with no id is counted by itself, as to how often it asks.
    desk.wait(1.1)
    ends = []
    for number in range(6):
        other = desk.bus.connect()
        asked, dialog = desk.show(app="", parent="wayland:w1", handle=of(other.get_unique_name(), number))
        dialog.end("canceled")
        ends.append(desk.ended(asked))
        other.close_sync(None)
    check("six programs with no id, one request each at a stroke: all are served", ends == [CANCELED] * 6, ends)
    asked = [Asked(desk, app="", parent="wayland:w1", handle=of(mine, 10 + number)) for number in range(6)]
    desk.until(lambda: sum(one.result is not None for one in asked) == 2)
    check("six of one such program at a stroke: four are served", sum(one.result is not None for one in asked) == 2, [one.result for one in asked])
    for dialog in [one for one in desk.files.dialogs if one.is_open]:
        dialog.end("canceled")
    for one in asked:
        desk.ended(one)
    asker.close_sync(None)
    before = len(compositor.asked)
    for number, handle in enumerate(("/org/freedesktop/portal/desktop/request/9_9999/p3", "/org/freedesktop/portal/desktop/request/x_1/p4",
                                     "/org/freedesktop/portal/desktop/request/1_1_1/p5", "/org/example/request/1_1/p6")):
        desk.wait(1.1)  # an app is served one a second, and these have no id to be told apart by
        asked, dialog = desk.show(app="", parent="", handle=handle)
        check(f"a program with no id, and no caller to be known ({handle.rsplit('/', 2)[-2]}): nothing is asked",
              given(dialog) is None and len(compositor.asked) == before, (given(dialog), compositor.asked[before:]))
        dialog.end("canceled")
        desk.ended(asked)
    compositor.says = None
    asked, dialog = desk.show(app=next(ids), parent="")
    check("no such window: the dialog has no parent, and nothing is kept", given(dialog) is None and over(0), (given(dialog), len(compositor.open)))
    dialog.end("canceled")
    desk.ended(asked)
    compositor.says = "stuck"
    before = desk.count()
    asked = Asked(desk, app=next(ids), parent="")
    seconds = timed(lambda: desk.dialog(before + 1))
    dialog = desk.files.dialogs[-1]
    check("a compositor that does not answer is waited for a quarter of a second, and the dialog comes", given(dialog) is None and 0.2 < seconds < AT_ONCE and over(0), (seconds, given(dialog), len(compositor.open)))
    dialog.end("canceled")
    desk.ended(asked)
    # A request that ends takes its lookup with it, at once: well before the quarter second.
    before, asked_before = desk.count(), len(compositor.asked)
    asked = Asked(desk, app=next(ids), parent="")
    desk.until(lambda: len(compositor.asked) > asked_before and len(compositor.open) == 1)
    asked.close()
    seconds = timed(lambda: desk.until(lambda: not compositor.open))
    check("a request that is closed while the compositor is asked takes the question with it", seconds < 0.1, (seconds, len(compositor.open)))
    desk.ended(asked)
    # Many at once: a few are asked at a time, and each waits its quarter second from the request.
    compositor.most, before = 0, desk.count()
    many = []
    seconds = timed(lambda: (many.extend(Asked(desk, app=next(ids), parent="") for _ in range(20)), desk.dialog(before + 20)))
    check("of many requests at once a few are asked at the same time", 0 < compositor.most <= 8, compositor.most)
    check("and none waits longer for its turn than it may wait for the answer", seconds < 0.45 and over(0), (seconds, len(compositor.open)))
    for dialog, asked in zip(desk.files.dialogs[before:], many):
        dialog.end("canceled")
    for asked in many:
        desk.ended(asked)
    compositor.says, compositor.offers = "h1", False
    asked, dialog = desk.show(app=next(ids), parent="")
    check("one that has no such global: the same, with no wait", given(dialog) is None, given(dialog))
    dialog.end("canceled")
    desk.ended(asked)


STEPS = [parents, framework, framework_before, gives, rights, asks_flatpak, folders, tells, refuses, closes, looks, disks, goes, hands_on, hangs, stalls, loses, starts_slowly, answers_late, shows_nothing, lasts, flooded, through]


def run(step, program, front_end, files):
    """One step in this process."""
    with tempfile.TemporaryDirectory(prefix="rouge-portal-check-") as work:
        with_files = {framework: files, framework_before: f"{files} before"}.get(step)
        desk = Desk(Path(work).resolve(), program, front_end if step is through else None, with_files)
        try:
            step(desk)
            # Nothing of any request is left: no descriptor, no thread, no dialog.
            desk.until(lambda: desk.held() == desk.at_rest)
            check("at the end the program holds what it held at the start", desk.held() == desk.at_rest, f"{desk.held()} descriptors and threads, {desk.at_rest} at the start")
        except Exception as error:
            place = traceback.extract_tb(error.__traceback__)[1]
            check(f"the step ran to its end ({type(error).__name__}: {error}, line {place.lineno})", False)
        finally:
            desk.bus.close()
            log = desk.log() if desk.bus.log.exists() else ""
            if failures or "panicked" in log:
                print("the programs' log\n" + log[-3000:], flush=True)
            # Its files may be ones that the person cannot change.
            subprocess.run(["chmod", "-R", "u+rwx", work], stderr=subprocess.DEVNULL)
        check("nothing in the log panicked", "panicked" not in log)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--program", required=True, type=Path)
    parser.add_argument("--only", action="append", choices=[step.__name__ for step in STEPS])
    parser.add_argument("--no-front-end", action="store_true")
    parser.add_argument("--files", help="the command that starts the framework's half without a display: for the steps `framework` and `framework_before`")
    parser.add_argument("--here", action="store_true", help=argparse.SUPPRESS)
    options = parser.parse_args()
    front_end = None if options.no_front_end else next((path for path in FRONT_ENDS if os.access(path, os.X_OK)), None)
    if not front_end and not options.no_front_end:
        sys.exit("no xdg-desktop-portal here (--no-front-end if that is known)")
    steps = [step for step in STEPS if (not options.only or step.__name__ in options.only) and (front_end or step is not through)]
    # The two that need the framework's half are said to be left out, never passed over in silence.
    unjudged = [step for step in steps if step in (framework, framework_before) and not options.files]
    steps = [step for step in steps if step not in unjudged]
    if options.here:
        run(steps[0], options.program.resolve(), front_end, options.files)
        sys.exit(bool(failures))
    more = [*(["--no-front-end"] if options.no_front_end else []), *(["--files", options.files] if options.files else [])]
    began = [(step, time.monotonic(), subprocess.Popen([sys.executable, "-I", __file__, "--program", str(options.program), "--here", "--only", step.__name__, *more],
                                                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="backslashreplace")) for step in steps]
    failed = 0
    for step, start, process in began:
        output, _ = process.communicate()
        failed += process.returncode != 0
        print(f"\n{step.__name__}\n{output}      {time.monotonic() - start:.1f} s at most", flush=True)
    for step in unjudged:
        print(f"\nUNJUDGED dialogs.{step.__name__}: not run: no program for the framework's half (--files); the kit workflow's part portal-dialogs has one")
    print(f"\n{failed} steps failed" if failed else "\nall that ran passed" if unjudged else "\nall passed", flush=True)
    sys.exit(bool(failed))


if __name__ == "__main__":
    main()
