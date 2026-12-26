#!/usr/bin/env python3
"""The file dialogs' check (docs/file-dialogs.md, section 10): the built program on private buses,
with a stand-in for Files that does what it is told, and this check in the place of the portal's
front end. The step `through` has the real front end, and an app before it.

    python3 -I test/dialogs.py --program target/checked/rouge-portal [--only NAME] [--no-front-end]

Needs what check.py needs. The steps run side by side, each with a bus and a program of its own:
some of them wait for two minutes.
"""
import argparse, contextlib, itertools, json, os, signal, statistics, subprocess, sys, tempfile, threading, time, traceback
from pathlib import Path
from urllib.parse import quote_from_bytes

sys.path.insert(0, str(Path(__file__).parent))
from check import FRONT, FRONT_ENDS, GONE, NAME, PATH, SETTINGS, Bus, Gio, GLib, check, failures, refused, timed, until  # noqa: E402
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

    def choose(self, folder, *names, filter=None):
        """The items as they are there now. A name that is not there is a new one."""
        answer = {"items": GLib.Variant("a(uayutt)", [item(folder, name) for name in names])}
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
        self.bus = Bus(work, program, front_end, (SETTINGS, CHOOSER), {FILES: f"exec env {files}" if files else f"(echo >>{self.starts})"})
        # What the bus gets when it starts Files. None: nothing ever comes.
        self.files, self.next = None, lambda: Files(self)
        self.folder = work / "home/Documents"
        self.folder.mkdir()
        for name in ("one.txt", "two.txt", "three.txt"):
            (self.folder / name).write_text(name)
        self.bus.read_all()
        self.front = None if front_end else self.front_end()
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

    def held(self):
        """How many descriptors and threads the program has."""
        pid = self.bus.pid()
        return len(os.listdir(f"/proc/{pid}/fd")), len(os.listdir(f"/proc/{pid}/task"))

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
        check("one of two the person cannot write: both to read only", desk.ended(asked) == DONE and asked.result[1]["writable"] is False, asked.result)
        asked, dialog = desk.show("SaveFile")
        dialog.choose(desk.folder, "two.txt")
        check("a save over it: an error", desk.ended(asked) == ENDED, asked.result)
    entries = desk.work / "home/.local/share/applications"
    entries.mkdir(parents=True)
    (entries / "org.example.Viewer.desktop").write_text("[Desktop Entry]\nX-Rouge-OpensReadOnly=true\n")
    asked, dialog = desk.show(app="org.example.Viewer")
    dialog.choose(desk.folder, "one.txt")
    check("an app that only shows files: to read only", desk.ended(asked) == DONE and asked.result[1]["writable"] is False, asked.result)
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
    patterns = [(0, "p" * 255)] * 1981
    for last in range(1, 256, 8):
        options = {"filters": GLib.Variant("a(sa(us))", [("", patterns + [(0, "p" * last)])])}
        message = Gio.DBusMessage.new_method_call(NAME, PATH, CHOOSER, "OpenFile")
        message.set_body(GLib.Variant("(osssa{sv})", ("/a", "org.example.App999", "wayland:w1", "Attach", options)))
        if size(message) > 511 * 1024 - 8:
            break
    long, dialog = desk.show(options=options, handle="/a", app="org.example.App999")
    sent = size(dialog.invocation.get_message())
    check("the longest request reaches Files, and is not too long for it", 511 * 1024 - 8 < size(message) <= 511 * 1024 < 512 * 1024 and sent <= 512 * 1024, (size(message), sent))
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
        ("a folder", "OpenFile", {"directory": GLib.Variant("b", True)}),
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
    others = [Asked(desk) for _ in range(9)]
    desk.wait(0.5)
    check("sixteen in all", [one.response for one in others] == [None] * 7 + [ENDED] * 2, [one.response for one in others])
    for dialog in desk.files.dialogs:
        dialog.end("canceled")
    everyone = [other, *quick, *others]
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

    def runs():
        try:
            return Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[0] != "Z"
        except (FileNotFoundError, ProcessLookupError):  # gone, be it while it is looked at
            return False

    try:
        desk.until(lambda: not runs(), 20)
        seconds = time.monotonic() - start
    finally:
        os.kill(daemon, signal.SIGCONT)
    # The next thing it has to say is the question to Files, which is at most 5 s later.
    check("the bus stands still with a request open: the program ends", not runs() and 9 < seconds < 17, f"{seconds:.1f} s")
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
        asked, dialog = desk.show()
        dialog.choose(desk.folder, "one.txt")
        check(f"{what}: a file of another disk is given at once", desk.ended(asked) == DONE and asked.seconds < AT_ONCE, (asked.result, asked.seconds))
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
        short, _ = choose(1)
        desk.wait(1)
        is_served("a slow disk")
        check("a second choice on the slow disk waits its turn, and is given", desk.ended(short, 20) == DONE and long.response == DONE, (short.result, long.response, f"{time.monotonic() - start:.1f} s"))
        long, _ = choose(1, 600, several)
        short, start = choose(1)
        long.close()
        check("the one before it is closed: its turn comes at once", desk.ended(short) == DONE and time.monotonic() - start < AT_ONCE, short.result)
        places[1].delay = 0

        places[0].die()
        first, start = choose(0)
        desk.wait(2)
        second, again = choose(0)
        is_served("one dead disk")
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
        dialog.choose(desk.folder, "one.txt")
        check("a choice made before the app's entry is read: the file as soon as it is, to read and write",
              desk.ended(asked) == DONE and 0.3 <= asked.seconds < AT_ONCE and asked.result[1]["writable"] is True, (asked.result, asked.seconds))
        # And on a dead one. The service cannot know that it is, and gives a slow one its time: one second.
        entries.die()
        asked, dialog = desk.show()
        dialog.choose(desk.folder, "one.txt")
        check("an app whose entry cannot be read: its file after a second, to read only",
              desk.ended(asked) == DONE and 1 <= asked.seconds < 1 + AT_ONCE and asked.result[1]["writable"] is False, (asked.result, asked.seconds))
        asked, dialog = desk.show()
        dialog.choose(desk.folder, "one.txt")
        desk.files.end()
        desk.next = lambda: Files(desk, error="org.freedesktop.DBus.Error.UnknownInterface")
        beside = Asked(desk, "SaveFile")  # it reads no entry: no more than four are read at a time
        check("during that second Files ends, and the next one has no dialogs: the file is given all the same",
              desk.ended(beside) == ENDED and asked.response is None and desk.ended(asked) == DONE, (beside.result, asked.result))
        desk.files.end()
        desk.next = lambda: Files(desk)
        asked, dialog = desk.show()
        dialog.choose(desk.folder, "one.txt")
        desk.wait(0.2)
        check("closed during that second: ended at once", asked.response is None and asked.close() < AT_ONCE / 2 and desk.ended(asked, AT_ONCE / 4) == ENDED, asked.result)
        if os.geteuid() != 0:  # root writes it all the same
            (desk.folder / "two.txt").chmod(0o400)
            asked, dialog = desk.show()
            dialog.choose(desk.folder, "two.txt")
            check("a file the person cannot write waits for no entry", desk.ended(asked) == DONE and asked.seconds < AT_ONCE and asked.result[1]["writable"] is False, (asked.result, asked.seconds))
        for _ in range(4):
            desk.show()[0].close()
        asked, dialog = desk.show()
        dialog.choose(desk.folder, "one.txt")
        check("with four entries that are not read, no more is begun: the file at once, to read only",
              desk.ended(asked) == DONE and asked.seconds < AT_ONCE and asked.result[1]["writable"] is False, (asked.result, asked.seconds))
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

    handle, dialog = ask()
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
    asks = lambda title, method="OpenFile", **options: Asked(desk, method, {**folder, **options}, title=title)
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
    asked = Asked(desk, options={"directory": GLib.Variant("b", True)}, title="wait")
    check("a folder asked for: an error, and it hears nothing", desk.ended(asked) == ENDED and len([line for line in lines() if "request" in line]) == len(seen), asked.result)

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


STEPS = [framework, gives, tells, refuses, closes, looks, disks, goes, hangs, stalls, loses, starts_slowly, answers_late, shows_nothing, lasts, flooded, through]


def run(step, program, front_end, files):
    """One step in this process."""
    with tempfile.TemporaryDirectory(prefix="rouge-portal-check-") as work:
        desk = Desk(Path(work).resolve(), program, front_end if step is through else None, files if step is framework else None)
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
    parser.add_argument("--files", help="the command that starts the framework's half without a display: for the step `framework`")
    parser.add_argument("--here", action="store_true", help=argparse.SUPPRESS)
    options = parser.parse_args()
    front_end = None if options.no_front_end else next((path for path in FRONT_ENDS if os.access(path, os.X_OK)), None)
    if not front_end and not options.no_front_end:
        sys.exit("no xdg-desktop-portal here (--no-front-end if that is known)")
    steps = [step for step in STEPS if (not options.only or step.__name__ in options.only) and (front_end or step is not through) and (options.files or step is not framework)]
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
    print(f"\n{failed} steps failed" if failed else "\nall passed", flush=True)
    sys.exit(bool(failed))


if __name__ == "__main__":
    main()
