#!/usr/bin/env python3
"""The portal backend's check (README.md, "Checks"): the built program on a private bus, called
directly and through the real portal front end (xdg-desktop-portal), with the person's file made,
changed, damaged and rewritten under it.

    python3 -I test/check.py --program target/checked/rouge-portal [--only NAME] [--no-front-end]

Needs dbus-daemon and GLib's Python module (python3-gi); no display and no session. Everything it
makes is in a folder of its own that it removes. A machine without the front end is a failure
unless --no-front-end says that it is known.
"""
import argparse, contextlib, json, os, re, shutil, signal, socket, statistics, subprocess, sys, tempfile, threading, time, warnings
from pathlib import Path

from gi.repository import Gio, GLib

# GLib's newer name for a call this uses is not in the older GLib of the workflow's machines.
warnings.filterwarnings("ignore", category=DeprecationWarning)

NAME = "org.freedesktop.impl.portal.desktop.rouge"
PATH = "/org/freedesktop/portal/desktop"
SETTINGS = "org.freedesktop.impl.portal.Settings"
FRONT = "org.freedesktop.portal.Desktop"
FRONT_SETTINGS = "org.freedesktop.portal.Settings"
FRONT_ENDS = ("/usr/libexec/xdg-desktop-portal", "/usr/lib/xdg-desktop-portal")
APPEARANCE = "org.freedesktop.appearance"
INTERFACE = "org.gnome.desktop.interface"
WINDOWS = "org.gnome.desktop.wm.preferences"
KEYBOARD = "com.rougeos.desktop.keyboard"
YELLOW = (0xF0 / 255, 0xB1 / 255, 0.0)
DEFAULTS = {
    APPEARANCE: {"color-scheme": 0, "accent-color": YELLOW, "contrast": 0, "reduced-motion": 0},
    INTERFACE: {"enable-animations": True, "font-name": "Inter Variable 9.75", "document-font-name": "Inter Variable 9.75", "monospace-font-name": "Fira Code 9",
                "text-scaling-factor": 1.0, "font-antialiasing": "grayscale", "font-rendering": "manual", "font-hinting": "none", "icon-theme": "Adwaita", "cursor-theme": "rouge"},
    WINDOWS: {"button-layout": "close,minimize,maximize:"},
    KEYBOARD: {"shortcut-key": "command"},
}
CHOSEN = 5  # what the person's file sets; the rest is fixed
ALL = {(namespace, key) for namespace, keys in DEFAULTS.items() for key in keys}
# KDE's names (src/kde.rs) are some ninety values more, held to their colors by the unit tests. The
# other checks leave them out; `kde_names` asks for them.
KDE = "org.kde.kdeglobals."
GENERAL, WINDOW = KDE + "General", KDE + "Colors:Window"
# How soon a signal must come, an answer, and an answer that has to start the program. Measured on a
# quiet machine: 5 ms, 1 ms and 6 ms; the limits leave room for a busy one. The last stays under the
# half second the program itself may wait for a slow disk.
SOON, AT_ONCE, STARTED = 1.0, 0.25, 0.4
# D-Bus's own limits: 64 MiB a list, 128 MiB a message. The bus cuts off who sends more.
LONGEST = "a" * 67_000_000

# What reading /proc says of a process or a thread that is no longer there.
GONE = (FileNotFoundError, ProcessLookupError)

failures = []


def check(what, passed, seen=""):
    print(f"{'PASS' if passed else 'FAIL'}  {what}" + (f"  [{seen}]" if seen != "" else ""), flush=True)
    if not passed:
        failures.append(what)


class Bus:
    """A private session bus that starts the program, and the front end, as the session's would."""

    def __init__(self, work, program, front_end, interfaces=(SETTINGS,), others={}):
        self.work, self.config = work, work / "home/config"
        self.folder, self.file = self.config / "desktop", self.config / "desktop/appearance.json"
        # Of the external disks: the base system makes the first folder, rouge-disks the person's in it.
        self.disks = work / "disks/1000"
        for folder in (self.config, work / "services", work / "portals", work / "run", work / "run/rouge-portal", work / "disks"):
            folder.mkdir(parents=True)
        (work / "run").chmod(0o700)
        # As the unit's RuntimeDirectory= makes it.
        (work / "run/rouge-portal").chmod(0o700)
        self.log = work / "log"
        # A shell between the bus and each program, for its log and its peak of memory.
        self.service(NAME, f"exec {program} --folder {self.folder} --disks {self.disks}")
        for name, command in others.items():
            self.service(name, command)
        if front_end:
            self.service(FRONT, f"XDG_DESKTOP_PORTAL_DIR={work}/portals exec {front_end}")
            (work / "portals/rouge.portal").write_text(f"[portal]\nDBusName={NAME}\nUseIn=rouge\nInterfaces={';'.join(interfaces)};\n")
            (work / "portals/rouge-portals.conf").write_text("[preferred]\ndefault=none\n" + "".join(f"{interface}=rouge\n" for interface in interfaces))
        # The limits of a real session's bus: far above the daemon's own for a message's size. Unlike
        # one, it also carries an answer that nobody asked for.
        limits = "".join(re.findall(r"<limit .*?</limit>", Path("/usr/share/dbus-1/session.conf").read_text()))
        (work / "bus.conf").write_text(f"""<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig><type>session</type><listen>unix:path={work}/run/bus</listen><auth>EXTERNAL</auth>
<servicedir>{work}/services</servicedir><policy context="default"><allow send_destination="*" eavesdrop="true"/>
<allow eavesdrop="true"/><allow own="*"/>
<allow send_requested_reply="false"/><allow receive_requested_reply="false"/></policy>{limits}</busconfig>""")
        # The front end asks the system bus for services too, and waits for them as it starts: it is
        # given this bus, which has none, and never the machine's.
        environment = {"DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={work}/run/bus", "PATH": f"{work}/bin:/usr/bin:/bin", "HOME": str(work / "home"), "XDG_RUNTIME_DIR": str(work / "run"),
                       "XDG_CURRENT_DESKTOP": "Rouge", "GIO_USE_VFS": "local", "GSETTINGS_BACKEND": "memory"}
        self.daemon = subprocess.Popen(["dbus-daemon", f"--config-file={work}/bus.conf", "--nofork", "--print-address"],
                                       env=environment, stdout=subprocess.PIPE, stderr=open(self.log, "a"), text=True, start_new_session=True)
        self.address = self.daemon.stdout.readline().strip()
        self.connection = self.connect()
        self.document_portal()

    def service(self, name, command):
        (self.work / f"services/{name}.service").write_text(
            f"[D-BUS Service]\nName={name}\nExec=/bin/sh -c '{command} >>{self.log} 2>&1'\n")

    def connect(self):
        flags = Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION
        return Gio.DBusConnection.new_for_address_sync(self.address, flags, None, None)

    def document_portal(self):
        """The front end asks the document portal for its folder as it starts, and does not start
        without it. The real one mounts a file system; this answers that one question, and has the
        files (`documents`: by their number, the path and each app's rights) that the program asks for
        when a disk is closing. It notes what is granted, and with `is_portal_stuck` answers no more."""
        self.documents, self.granted, self.is_portal_stuck = {}, [], False
        method = lambda name, *arguments: f'<method name="{name}">' + "".join(f'<arg type="{kind}" direction="{way}"/>' for way, kind in arguments) + "</method>"
        node = Gio.DBusNodeInfo.new_for_xml('<node><interface name="org.freedesktop.portal.Documents">' + method("GetMountPoint", ("out", "ay"))
                                            + method("List", ("in", "s"), ("out", "a{say}")) + method("Info", ("in", "s"), ("out", "ay"), ("out", "a{sas}"))
                                            + method("GrantPermissions", ("in", "s"), ("in", "s"), ("in", "as"))
                                            + '<property name="version" type="u" access="read"/></interface></node>')
        def answer(*call):
            name, arguments, asked = call[4], call[5].unpack(), call[-1]
            if name == "GetMountPoint":
                asked.return_value(GLib.Variant("(ay)", (b"/nowhere\0",)))
            elif self.is_portal_stuck:
                pass
            elif name == "List":
                # (One by one, for a long list: a dictionary's bytes would be made a variant each.)
                listed = GLib.VariantBuilder(GLib.VariantType("a{say}"))
                for number, (path, _) in self.documents.items():
                    listed.add_value(GLib.Variant.new_dict_entry(GLib.Variant("s", number), GLib.Variant.new_bytestring(path.encode())))
                asked.return_value(GLib.Variant.new_tuple(listed.end()))
            elif name == "Info":
                path, apps = self.documents[arguments[0]]
                asked.return_value(GLib.Variant("(aya{sas})", (path.encode() + b"\0", apps)))
            else:
                self.granted.append(arguments)
                asked.return_value(None)
        connection, loop = self.connect(), GLib.MainContext()
        def serve():
            loop.push_thread_default()
            connection.register_object("/org/freedesktop/portal/documents", node.interfaces[0],
                                       answer,
                                       lambda *_: GLib.Variant("u", 5), None)
            while True:
                loop.iteration(True)
        threading.Thread(target=serve, daemon=True).start()
        connection.call_sync("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "RequestName",
                             GLib.Variant("(su)", ("org.freedesktop.portal.Documents", 4)), None, 0, 5000, None)

    def call(self, name, interface, method, arguments=None, connection=None, timeout=5000, path=PATH):
        return (connection or self.connection).call_sync(name, path, interface, method, arguments, None, 0, timeout, None).unpack()

    def read_all(self, names=(), **more):
        return ours(self.call(NAME, SETTINGS, "ReadAll", GLib.Variant("(as)", (list(names),)), **more)[0])

    def read(self, namespace, key, **more):
        return self.call(NAME, SETTINGS, "Read", GLib.Variant("(ss)", (namespace, key)), **more)[0]

    def pid(self, name=NAME):
        return self.call("org.freedesktop.DBus", "org.freedesktop.DBus", "GetConnectionUnixProcessID",
                         GLib.Variant("(s)", (name,)), path="/org/freedesktop/DBus")[0]

    def status(self, field, thread=None):
        pid = self.pid()
        text = Path(f"/proc/{pid}/task/{thread or pid}/status").read_text()
        return int(next(line for line in text.splitlines() if line.startswith(field + ":")).split()[1])

    def is_running(self):
        return self.call("org.freedesktop.DBus", "org.freedesktop.DBus", "NameHasOwner", GLib.Variant("(s)", (NAME,)),
                         path="/org/freedesktop/DBus")[0]

    def stop(self):
        """The program is ended, as a crash would, and the bus has seen it go."""
        if self.is_running():
            os.kill(self.pid(), signal.SIGKILL)
            until(lambda: not self.is_running())

    def put(self, text, mode=0o600):
        """The file as Settings writes it: a new one renamed over the old."""
        new = self.folder / ".new"
        new.write_bytes(text if isinstance(text, bytes) else json.dumps(text).encode())
        new.chmod(mode)
        new.rename(self.file)

    def clear(self):
        """No file, an empty folder, and the program running and at rest."""
        if self.folder.is_dir():
            self.folder.chmod(0o700)
        shutil.rmtree(self.folder, ignore_errors=True)
        until(lambda: self.read_all() == DEFAULTS)
        self.folder.mkdir()

    def close(self):
        with contextlib.suppress(ProcessLookupError):
            os.killpg(self.daemon.pid, signal.SIGKILL)
        self.daemon.wait()


def ours(values):
    return {namespace: keys for namespace, keys in values.items() if not namespace.startswith(KDE)}


class Heard:
    """The SettingChanged signals that come while it is open."""

    def __init__(self, bus, name=NAME, interface=SETTINGS):
        self.bus, self.signals, self.kde = bus, [], []

        def hear(*signal):
            value = signal[-1].unpack()
            (self.kde if value[0].startswith(KDE) else self.signals).append(value)

        self.id = bus.connection.signal_subscribe(name, interface, "SettingChanged", PATH, None, 0, hear)
        # Answered after the subscription, by the same bus: from here on every signal is heard.
        bus.call("org.freedesktop.DBus", "org.freedesktop.DBus", "GetId", path="/org/freedesktop/DBus")

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.bus.connection.signal_unsubscribe(self.id)

    def take(self, count, within=SOON):
        """The next signals: as many as asked for, then whatever else comes in a moment."""
        until(lambda: len(self.signals) >= count, within)
        until(lambda: False, 0.25)
        taken, self.signals[:] = list(self.signals), []
        return {(namespace, key): value for namespace, key, value in taken} if len(taken) == count else taken


def until(is_true, within=SOON):
    end = time.monotonic() + within
    while not (result := is_true()) and time.monotonic() < end:
        GLib.MainContext.default().iteration(False)
        time.sleep(0.002)
    return result


def has_ended(pid):
    """Asked in one step: a process may go between a first question and a second. One that is dead
    and not yet waited for has ended too (Z), and one that is just being taken away (X)."""
    try:
        status = Path(f"/proc/{pid}/status").read_text()
        return "State:\tZ" in status or "State:\tX" in status
    except GONE:
        return True


def refused(call):
    """The name and words of the error sent back, or None if it was answered. Any other end (no
    answer in time, a connection cut) is not a refusal and is raised."""
    try:
        call()
        return None
    except GLib.Error as error:
        if not (name := Gio.DBusError.get_remote_error(error)) or name == "org.freedesktop.DBus.Error.NoReply":
            raise
        return name, error.message


def timed(call):
    start = time.monotonic()
    call()
    return time.monotonic() - start


# ---------------------------------------------------------------- the steps

def starts(bus):
    check("no folder: the first call starts it and gets the defaults", bus.read_all() == DEFAULTS, bus.read_all())
    bus.stop()
    seconds = timed(bus.read_all)
    check("started by a call, answered at once", seconds < STARTED, f"{seconds * 1000:.0f} ms")
    version = bus.call(NAME, "org.freedesktop.DBus.Properties", "Get", GLib.Variant("(ss)", (SETTINGS, "version")))
    check("it says its interface's version", version == (1,), version)


def old_holds(bus):
    """What an earlier run said about held drives is gone when the program starts again (main.rs)."""
    folder = bus.work / "run/rouge-portal"
    holds, outside = folder / "holds.json", bus.work / "outside"
    old = '{"version":1,"written":1,"holds":[{"volume":"old","apps":["org.example.Old"]}]}'
    def stale():
        return holds.is_symlink() or (holds.exists() and '"old"' in holds.read_text())
    bus.stop()
    holds.write_text(old)
    bus.read_all()
    check("an old list of held drives is gone after the start", until(lambda: not stale()), stale())
    bus.stop()
    holds.unlink(missing_ok=True)
    outside.write_text(old)
    holds.symlink_to(outside)
    bus.read_all()
    check("a link in its place goes, and what it leads to stays", until(lambda: not holds.is_symlink()) and outside.read_text() == old, holds.is_symlink())
    holds.write_text(old)
    second = subprocess.run([bus.program, "--folder", bus.folder, "--disks", bus.disks], capture_output=True, text=True, timeout=10,
                            env={"DBUS_SESSION_BUS_ADDRESS": bus.address, "XDG_RUNTIME_DIR": str(bus.work / "run"), "HOME": str(bus.work / "home")})
    check("a second copy leaves the running one's list", second.returncode == 1 and stale(), (second.returncode, stale()))
    bus.stop()
    holds.unlink(missing_ok=True)
    holds.mkdir()
    try:
        bus.read_all()
        refused = False
    except GLib.Error:
        refused = True
    check("a list that cannot be removed: the program does not start, and says why",
          refused and not bus.is_running() and "the old list of held drives cannot be removed" in bus.log.read_text(), refused)
    holds.rmdir()


def one_command():
    """A person's service manager makes a private network, or private IPC, for a unit's first command
    alone: a second one cannot join it, and the unit then runs without it (os/docs/service.md, "The
    per-user unit"). So a unit of the desktop's or the framework's that has one of them has one command."""
    root, seen, wrong = Path(__file__).resolve().parents[3], [], {}
    for top in ("desktop", "kit"):
        for folder, folders, files in os.walk(root / top):
            folders[:] = [name for name in folders if name not in ("target", "node_modules", "build")]
            for name in files:
                if not name.endswith((".service", ".service.in")):
                    continue
                lines = (Path(folder) / name).read_text().splitlines()
                if not any(re.fullmatch(r"Private(Network|IPC)\s*=\s*(yes|true|on|1)", line.strip()) for line in lines):
                    continue
                seen.append(name)
                commands = [line for line in lines if re.match(r"\s*Exec(Condition|StartPre|Start|StartPost|Reload|Stop|StopPost)\s*=", line)]
                if len(commands) != 1:
                    wrong[name] = commands
    check("each unit of ours with a private network or private IPC has one command", "rouge-portal.service" in seen and not wrong, wrong or len(seen))


def follows(bus):
    bus.clear()
    bus.folder.rmdir()
    until(lambda: False, 0.3)
    with Heard(bus) as heard:
        bus.folder.mkdir()
        bus.put({"colorScheme": "dark"})
        seen = heard.take(1)
        check("a folder and a file made while it runs: one signal, dark", seen == {(APPEARANCE, "color-scheme"): 1}, seen)
        check("and the answer is dark", bus.read(APPEARANCE, "color-scheme") == 1)
        bus.put({"colorScheme": "light", "accentColor": "#0000ff", "contrast": "high", "isMotionReduced": True})
        seen = heard.take(5)
        expected = {(APPEARANCE, "color-scheme"): 2, (APPEARANCE, "accent-color"): (0, 0, 1), (APPEARANCE, "contrast"): 1,
                    (APPEARANCE, "reduced-motion"): 1, (INTERFACE, "enable-animations"): False}
        check("all of it changed at once: each value signaled once", seen == expected, seen)
        bus.put({"colorScheme": "light", "accentColor": "#0000ff", "contrast": "high", "isMotionReduced": True, "later": 1})
        check("a file that says the same signals nothing", (seen := heard.take(0, 0.3)) == {}, seen)
        bus.file.write_text('{"colorScheme":"dark","accentColor":"#0000ff","contrast":"high","isMotionReduced":true}')
        seen = heard.take(1)
        check("a file written in place is followed too", seen == {(APPEARANCE, "color-scheme"): 1}, seen)
        if os.geteuid() != 0:  # root reads it all the same
            bus.put({"colorScheme": "light", "accentColor": "#0000ff", "contrast": "high", "isMotionReduced": True}, mode=0)
            check("a file that cannot be read signals nothing", (seen := heard.take(0, 0.3)) == {}, seen)
            bus.file.chmod(0o600)
            check("its permissions repaired, it is read", (seen := heard.take(1)) == {(APPEARANCE, "color-scheme"): 2}, seen)
        shutil.move(bus.folder, bus.config / "old")
        seen = heard.take(CHOSEN)
        check("the folder moved away: the defaults", len(seen) == CHOSEN and bus.read_all() == DEFAULTS, seen)
        bus.folder.mkdir()
        bus.put({"colorScheme": "dark"})
        check("a new folder in its place is followed", (seen := heard.take(1)) == {(APPEARANCE, "color-scheme"): 1}, seen)
        (bus.config / "old/appearance.json").write_text('{"contrast":"high"}')
        check("the old one no longer is", (seen := heard.take(0, 0.3)) == {}, seen)
        shutil.rmtree(bus.config / "old")
        bus.file.unlink()
        check("the file deleted: the default", (seen := heard.take(1)) == {(APPEARANCE, "color-scheme"): 0}, seen)
        keys = bus.folder / "keyboard.json"
        keys.write_text('{"shortcutKey":"control"}')
        check("the file of the keys is followed too", (seen := heard.take(1)) == {(KEYBOARD, "shortcut-key"): "control"}, seen)
        check("and the answer is control", bus.read(KEYBOARD, "shortcut-key") == "control")
        keys.write_text("{")
        check("cut short: what was understood stays", (seen := heard.take(0, 0.3)) == {} and bus.read(KEYBOARD, "shortcut-key") == "control", seen)
        keys.unlink()
        check("deleted: command", (seen := heard.take(1)) == {(KEYBOARD, "shortcut-key"): "command"}, seen)


def damaged(bus):
    """Each kind of damage twice: while it runs, where what was last understood stays, and at the
    start, where the defaults are served. Never a wait, never an end."""
    good = {"colorScheme": "dark", "contrast": "high"}
    held = {**DEFAULTS, APPEARANCE: {**DEFAULTS[APPEARANCE], "color-scheme": 1, "contrast": 1}}

    def huge():
        with open(bus.folder / ".new", "wb") as file:
            file.write(b'{"colorScheme":"light"}')
            file.truncate(200 << 30)
        (bus.folder / ".new").rename(bus.file)

    def just_over():
        bus.put(b'{"colorScheme":"light"}' + b" " * (16 * 1024))

    def link():
        (bus.config / "elsewhere.json").write_text('{"colorScheme":"light"}')
        bus.file.unlink()
        bus.file.symlink_to(bus.config / "elsewhere.json")

    def instead(make):
        def put():
            bus.file.unlink()
            make(bus.file)
            (bus.folder / "touch").write_text("")
        return put

    def unreadable():
        bus.put({"colorScheme": "light"}, mode=0)

    damages = {
        "cut short": lambda: bus.put(b'{"colorScheme":"light"'), "empty": lambda: bus.put(b""), "not text": lambda: bus.put(bytes(range(256))),
        "a list": lambda: bus.put([1]), "a byte over the limit": just_over, "200 GB": huge, "a link": link, "a pipe": instead(os.mkfifo),
        "a folder": instead(os.mkdir),
    }
    if os.geteuid() != 0:  # root reads it all the same
        damages["not readable"] = unreadable
    for name, damage in damages.items():
        bus.clear()
        bus.put(good)
        until(lambda: bus.read_all() == held)
        pid = bus.pid()
        damage()
        time.sleep(0.25)
        seconds = timed(bus.read_all)
        # The file taken away before the thing in its place is the defaults for a moment, or stays so.
        kept = bus.read_all()
        is_right = kept == held or (name in ("a link", "a pipe", "a folder") and kept == DEFAULTS)
        check(f"{name}: what was understood stays, answered at once, the same process", is_right and seconds < AT_ONCE and bus.pid() == pid, f"{kept[APPEARANCE]}, {seconds * 1000:.1f} ms")
        bus.stop()
        seconds = timed(bus.read_all)
        check(f"{name}, at the start: the defaults, at once", bus.read_all() == DEFAULTS and seconds < STARTED, f"{seconds * 1000:.0f} ms")
        with contextlib.suppress(OSError):
            bus.file.rmdir()
        bus.put(good)
        check(f"{name}, then mended: followed again", until(lambda: bus.read_all() == held))
    bus.clear()
    bus.put({"colorScheme": "dusk", "accentColor": "red", "contrast": 3, "isMotionReduced": True, "new": {}})
    until(lambda: not bus.read(INTERFACE, "enable-animations"))
    seen = bus.read_all()
    expected = {**DEFAULTS, APPEARANCE: {**DEFAULTS[APPEARANCE], "reduced-motion": 1}, INTERFACE: {**DEFAULTS[INTERFACE], "enable-animations": False}}
    check("a value it does not know costs its own key only", seen == expected, seen)
    log = bus.log.read_text()
    check("the log names the keys and never quotes the file", "colorScheme, accentColor, contrast" in log and "dusk" not in log and "red" not in log.replace("reduced", ""))


def rewritten(bus):
    """A program that writes the file as fast as it can."""
    bus.clear()
    until(lambda: bus.read_all() == DEFAULTS)
    with Heard(bus) as heard:
        end, writes = time.monotonic() + 2, 0
        while time.monotonic() < end:
            writes += 1
            bus.put({"colorScheme": "dark" if writes % 2 else "light"})
        bus.put({"colorScheme": "light", "contrast": "high"})
        until(lambda: any(key == "contrast" for _, key, _ in heard.signals))
        until(lambda: False, 0.3)
        signals = len(heard.signals)
    check("a file rewritten in a loop for 2 s: at most ten reads a second", writes > 200 and signals <= 25, f"{writes} writes, {signals} signals")
    check("and the last one is what counts", (seen := bus.read_all()[APPEARANCE])["color-scheme"] == 2 and seen["contrast"] == 1, seen)


def kde_names(bus):
    """What Qt's and KDE's apps are told: only while our file, written by the real writer, holds the look."""
    every = lambda names: bus.call(NAME, SETTINGS, "ReadAll", GLib.Variant("(as)", (names,)))[0]
    theirs = lambda: every([KDE + "*"])
    count = lambda: sum(map(len, theirs().values()))
    # Not there as the program starts, nor the folders above it.
    data = bus.work / "home/.local"
    shutil.rmtree(data, ignore_errors=True)
    look = data / "share/icons/rouge-look"
    runtime = bus.work / "gtk"
    (runtime / "config").mkdir(parents=True, exist_ok=True)

    def write():
        """The session's writer, as its unit runs it."""
        (data / "share").mkdir(parents=True, exist_ok=True)
        environment = {"HOME": str(bus.work / "home"), "XDG_CONFIG_HOME": str(runtime / "config"), "XDG_RUNTIME_DIR": str(runtime)}
        subprocess.run([bus.program.parent / "rouge-gtk-style", "on"], env=environment, check=True, timeout=10)

    bus.clear()
    until(lambda: bus.read_all() == DEFAULTS)
    check("with no file of ours, KDE's names are not known", theirs() == {} and every([]) == DEFAULTS, sorted(theirs()))
    seen = refused(lambda: bus.read(WINDOW, "BackgroundNormal"))
    check("nor one of them read", seen is not None and seen[0].endswith("NotFound"), seen)
    with Heard(bus) as heard:

        def told(what, make, scheme):
            heard.kde.clear()
            make()
            until(lambda: heard.kde[-1:] == [(GENERAL, "ColorScheme", scheme)])
            until(lambda: False, 0.3)
            check(f"our file {what}: KDE's values are told, the scheme's name last", len(heard.kde) == 93 and heard.kde[-1] == (GENERAL, "ColorScheme", scheme), (len(heard.kde), heard.kde[-1:]))

        def silent(what, make):
            heard.kde.clear()
            make()
            until(lambda: count() == 0)
            until(lambda: False, 0.3)
            check(f"{what}: KDE's names are not known, and none is told", count() == 0 and heard.kde == [], (count(), len(heard.kde)))

        told("written, in folders made while it runs", write, "RougeLight-f0b100")
        answer = theirs()
        check("KDE's names: asked for together, those and no other", len(answer) == 10 and sum(map(len, answer.values())) == 93 and all(n.startswith(KDE) for n in answer), sorted(answer))
        check("and everything asked for has them too", {n: v for n, v in every([]).items() if n.startswith(KDE)} == answer)
        check("light's window and the scheme's name", (bus.read(WINDOW, "BackgroundNormal"), bus.read(GENERAL, "ColorScheme")) == ("229,229,229", "RougeLight-f0b100"))
        silent("turned dark, the file still light", lambda: bus.put({"colorScheme": "dark"}))
        told("written for dark", write, "RougeDark-f0b100")
        check("and the answer is dark", bus.read(WINDOW, "BackgroundNormal") == "24,24,24", bus.read(WINDOW, "BackgroundNormal"))
        silent("the file deleted", lambda: (look / "kdeglobals").unlink())
        told("written again", write, "RougeDark-f0b100")
        elsewhere = bus.work / "elsewhere"
        shutil.copy(look / "kdeglobals", elsewhere)

        def linked():
            (look / "kdeglobals").unlink()
            (look / "kdeglobals").symlink_to(elsewhere)

        silent("a link to the same text in its place", linked)
        told("written over the link", write, "RougeDark-f0b100")
        silent("its folder moved away", lambda: look.rename(look.with_name("gone")))
        told("in a folder put in the old one's place", write, "RougeDark-f0b100")
        silent("the icons folder gone", lambda: shutil.rmtree(data / "share/icons"))
        told("after the icons folder went and came", write, "RougeDark-f0b100")
        silent("the data folder gone", lambda: shutil.rmtree(data))
    bus.put({})
    until(lambda: bus.read(APPEARANCE, "color-scheme") == 0)
    for namespace, key in ((GENERAL, "secret-word"), (KDE + "secret-word", "font"), (KDE + "General", "")):
        seen = refused(lambda: bus.read(namespace, key))
        check(f"Read of {namespace!r} {key!r}: not found", seen is not None and seen[0].endswith("NotFound") and "secret-word" not in seen[1], seen)


def asked(bus):
    """What a caller sends. An app's own words reach it through the front end."""
    bus.clear()
    check("one namespace asked for: that one", set(bus.read_all([APPEARANCE])) == {APPEARANCE})
    check("*: everything", bus.read_all(["*"]) == DEFAULTS)
    check("org.gnome.*: the ones under it", set(bus.read_all(["org.gnome.*"])) == {INTERFACE, WINDOWS})
    check("a namespace it does not have: nothing", bus.read_all(["org.example"]) == {})
    kde_names(bus)
    for namespace, key in ((APPEARANCE, "secret-word"), ("secret-word", "color-scheme"), ("", "")):
        seen = refused(lambda: bus.read(namespace, key))
        check(f"Read of {namespace!r} {key!r}: not found, without the caller's words",
              seen is not None and seen[0] == "org.freedesktop.portal.Error.NotFound" and "secret-word" not in seen[1], seen)
    wrong = {
        "65 namespaces": lambda: bus.read_all(["a"] * 65),
        "a name of 256 bytes": lambda: bus.read_all(["a" * 256]),
        "a million namespaces": lambda: bus.read_all(["a" * 20] * 1_000_000),
        "the longest name a bus carries": lambda: bus.read_all([LONGEST]),
        "a message as large as a bus carries": lambda: bus.call(NAME, SETTINGS, "ReadAll", GLib.Variant("(asas)", ([LONGEST], [LONGEST]))),
        "a number for a list": lambda: bus.call(NAME, SETTINGS, "ReadAll", GLib.Variant("(u)", (1,))),
        "no arguments": lambda: bus.call(NAME, SETTINGS, "Read"),
        "three arguments": lambda: bus.call(NAME, SETTINGS, "Read", GLib.Variant("(sss)", ("a", "b", "c"))),
        "a method it does not have": lambda: bus.call(NAME, SETTINGS, "Write", GLib.Variant("(ssv)", (APPEARANCE, "color-scheme", GLib.Variant("u", 1)))),
        "an interface it does not have": lambda: bus.call(NAME, "org.freedesktop.impl.portal.Print", "Print"),
        "an object it does not have": lambda: bus.call(NAME, SETTINGS, "ReadAll", GLib.Variant("(as)", ([],)), path="/elsewhere"),
        "a property set": lambda: bus.call(NAME, "org.freedesktop.DBus.Properties", "Set", GLib.Variant("(ssv)", (SETTINGS, "version", GLib.Variant("u", 9)))),
    }
    pid = bus.pid()
    for name, call in wrong.items():
        seen = refused(call)
        check(f"{name}: refused, in few words", seen is not None and len(seen[1]) < 400, (seen or ["answered"])[0])
    check("after all of it: the same process, the same answers", bus.pid() == pid and bus.read_all() == DEFAULTS)


def flooded(bus):
    """Callers that never stop, with small questions, the longest lists and messages a bus carries,
    and lists just short enough to be kept: another caller, and the file, are still served."""
    bus.clear()
    until(lambda: bus.read_all() == DEFAULTS)
    stop, counts = threading.Event(), []
    small, list_, message = GLib.Variant("(as)", ([],)), GLib.Variant("(as)", ([LONGEST],)), GLib.Variant("(ss)", (LONGEST, LONGEST))
    kept = GLib.Variant("(as)", (["a" * 255] * 2000,))

    def call_again(method, arguments):
        connection, count = bus.connect(), 0
        while not stop.is_set():
            with contextlib.suppress(GLib.Error):
                connection.call_sync(NAME, PATH, SETTINGS, method, arguments, None, 0, 20000, None)
            count += 1
        counts.append(count)

    threads = [threading.Thread(target=call_again, args=call) for call in [("ReadAll", small), ("ReadAll", small), ("ReadAll", list_), ("Read", message), ("ReadAll", kept)] * 2]
    for thread in threads:
        thread.start()
    times, end, heard = [], time.monotonic() + 4, Heard(bus)
    try:
        with heard:
            bus.put({"colorScheme": "dark"})
            while time.monotonic() < end:
                times.append(timed(lambda: bus.read(APPEARANCE, "contrast", timeout=20000)))
                GLib.MainContext.default().iteration(False)
            seen = heard.take(1)
    finally:
        # Also when the program did not live through it: the check ends then, and says so.
        stop.set()
        for thread in threads:
            thread.join()
    middle = statistics.median(times)
    peak, first = bus.status("VmHWM") / 1024, bus.status("VmRSS") / 1024
    # The last message is given back after its answer was sent.
    seconds = timed(lambda: until(lambda: bus.status("VmRSS") / 1024 < 30))
    resting = bus.status("VmRSS") / 1024
    check("flooded: another caller is answered", max(times) < 3 and middle < 0.1, f"{sum(counts)} calls beside {len(times)}; median {middle * 1000:.1f} ms, longest {max(times) * 1000:.0f} ms")
    check("flooded: a change of the file is signaled", seen == {(APPEARANCE, "color-scheme"): 1}, seen)
    check("flooded: its memory stays small, and is given back", peak < 64 and resting < 30, f"peak {peak:.0f} MB; {first:.0f} MB at the last answer, {resting:.0f} MB after {seconds * 1000:.0f} ms")


def rests(bus):
    bus.clear()
    until(lambda: False, 1.5)
    pid = bus.pid()

    def wakes():
        """How often each thread ran. Asked outside the bus, whose every question would wake it."""
        counts = {}
        for thread in os.listdir(f"/proc/{pid}/task"):
            with contextlib.suppress(*GONE):  # it ended since the list was read
                lines = Path(f"/proc/{pid}/task/{thread}/status").read_text().splitlines()
                counts[thread] = sum(int(line.split()[1]) for line in lines if line.startswith(("voluntary_ctxt", "nonvoluntary_ctxt")))
        return counts

    before = wakes()
    time.sleep(5)
    after = wakes()
    check("nothing asked for 5 s: it does not wake", after == before and len(before) == 3, f"{sum(after.values()) - sum(before.values())} wakeups, {len(before)} threads, then {len(after)}")
    descriptors = len(os.listdir(f"/proc/{pid}/fd"))
    for number in range(30):
        bus.put({"colorScheme": "dark" if number % 2 else "light"})
        time.sleep(0.11)
    after = len(os.listdir(f"/proc/{pid}/fd"))
    check("thirty changes later it holds as many files open", after == descriptors, f"{descriptors} and {after}")


def restarted(bus):
    bus.clear()
    until(lambda: bus.read_all() == DEFAULTS)
    with Heard(bus) as heard:
        bus.stop()
        bus.put({"colorScheme": "dark"})
        bus.read_all()
        seen = heard.take(len(ALL))
        check("ended, the file changed meanwhile, started again: every value is signaled", set(seen) == ALL and seen[APPEARANCE, "color-scheme"] == 1, seen)
    second = subprocess.run([bus.program, "--folder", str(bus.folder)], env={"DBUS_SESSION_BUS_ADDRESS": bus.address, "XDG_RUNTIME_DIR": str(bus.work / "run")}, capture_output=True, timeout=10)
    check("a second one beside it ends, with an error", second.returncode == 1 and bus.is_running(), second.stderr.decode().strip())
    check("and the first one's socket for holds still takes a caller", *takes_a_caller(bus.work / "run/rouge-portal/hold"))


def takes_a_caller(path):
    """Whether a program listens on the socket. What it says is its own tests' matter: it answers no
    caller that is not in a session."""
    try:
        with socket.socket(socket.AF_UNIX) as caller:
            caller.connect(str(path))
            return True, ""
    except OSError as error:
        return False, str(error)


def front_end(bus):
    """The real front end, as an app reaches it."""
    bus.clear()
    bus.stop()
    one = lambda key, namespace=APPEARANCE: bus.call(FRONT, FRONT_SETTINGS, "ReadOne", GLib.Variant("(ss)", (namespace, key)))[0]
    seconds = timed(lambda: one("color-scheme"))
    check("an app's first question starts the front end and the program", one("color-scheme") == 0 and seconds < 2, f"{seconds * 1000:.0f} ms")
    seen = {namespace: {key: one(key, namespace) for key in keys} for namespace, keys in DEFAULTS.items()}
    check("every value one at a time, as the program has it", seen == DEFAULTS, seen)
    whole = bus.call(FRONT, FRONT_SETTINGS, "ReadAll", GLib.Variant("(as)", ([],)))[0]
    check("and all at once", ours(whole) == DEFAULTS, whole)
    with Heard(bus, FRONT, FRONT_SETTINGS) as heard:
        bus.put({"colorScheme": "dark"})
        check("a change reaches the app as a signal", (seen := heard.take(1)) == {(APPEARANCE, "color-scheme"): 1}, seen)
        bus.stop()
        bus.put({"colorScheme": "light"})
        check("the program ended: the next question starts it again", one("color-scheme") == 2)
        seen = heard.take(len(ALL))
        check("and the front end passes on what it then signals", set(seen) == ALL, seen)
        # The front end ended while the program runs on: what changes meanwhile is heard when a new one comes.
        front = bus.pid(FRONT)
        os.kill(front, signal.SIGKILL)
        owned = lambda: bus.call("org.freedesktop.DBus", "org.freedesktop.DBus", "NameHasOwner", GLib.Variant("(s)", (FRONT,)), path="/org/freedesktop/DBus")[0]
        until(lambda: not owned())
        program = bus.pid()
        bus.put({"colorScheme": "dark"})
        until(lambda: bus.read(APPEARANCE, "color-scheme") == 1)
        bus.call("org.freedesktop.DBus", "org.freedesktop.DBus", "StartServiceByName", GLib.Variant("(su)", (FRONT, 0)), path="/org/freedesktop/DBus", timeout=30000)
        seen = heard.take(len(ALL), within=2)
        check("the front end ended, the file changed, a new one comes: the app hears every value, from the same program",
              set(seen) == ALL and isinstance(seen, dict) and seen[APPEARANCE, "color-scheme"] == 1 and bus.pid() == program, seen)
        bus.put({"colorScheme": "light"})
        check("and the next change", (seen := heard.take(1)) == {(APPEARANCE, "color-scheme"): 2}, seen)
    seen = refused(lambda: one("secret-word"))
    check("a key that is not there: not found", seen is not None and seen[0].endswith("NotFound"), seen)
    # What the front end does not cut, the program refuses; the app gets an empty answer.
    many = bus.call(FRONT, FRONT_SETTINGS, "ReadAll", GLib.Variant("(as)", (["a"] * 100_000,)))
    check("an app's list of 100,000 names: nothing, and nothing ends", many == ({},) and one("color-scheme") == 2, many)
    seconds = timed(lambda: refused(lambda: bus.call(FRONT, "org.freedesktop.portal.FileChooser", "OpenFile", GLib.Variant("(ssa{sv})", ("", "", {})))))
    absent = refused(lambda: bus.call(FRONT, "org.freedesktop.portal.FileChooser", "OpenFile", GLib.Variant("(ssa{sv})", ("", "", {}))))
    check("a portal with no backend says so at once", absent is not None and absent[0].endswith("UnknownMethod") and seconds < AT_ONCE, absent)


def unheard(bus):
    """What it says cannot be written: that is lost, and nothing else."""
    bus.clear()
    bus.stop()
    with open("/dev/full", "w") as full:
        program = subprocess.Popen([bus.program, "--folder", str(bus.folder)], stderr=full,
                                   env={"DBUS_SESSION_BUS_ADDRESS": bus.address, "PATH": "/usr/bin:/bin", "HOME": str(bus.work / "home")})
    until(bus.is_running)
    bus.put(b"not JSON")
    until(lambda: False, 0.3)
    bus.put({"colorScheme": "dark"})
    is_followed = until(lambda: bus.read(APPEARANCE, "color-scheme") == 1)
    check("its log cannot be written: it goes on, and follows the file", is_followed and program.poll() is None)
    bus.stop()
    program.wait()


def watched(bus):
    """The signs of life that the service manager waits for. test/unit.py has the manager itself."""
    bus.clear()
    bus.stop()
    environment = {"DBUS_SESSION_BUS_ADDRESS": bus.address, "PATH": "/usr/bin:/bin", "HOME": str(bus.work / "home"), "NOTIFY_SOCKET": str(bus.work / "run/notify")}
    with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as manager, open(bus.log, "a") as log:
        manager.bind(environment["NOTIFY_SOCKET"])
        manager.setblocking(False)

        def signs(seconds):
            until(lambda: False, seconds)
            heard = []
            with contextlib.suppress(BlockingIOError):
                while True:
                    heard.append(manager.recv(100))
            return heard

        start = lambda **more: subprocess.Popen([bus.program, "--folder", str(bus.folder)], stderr=log, env={**environment, **more})
        program = start(WATCHDOG_USEC="400000")
        until(bus.is_running)
        signs(0)
        seen = signs(1.0)
        check("watched: two signs of life in the time allowed", set(seen) == {b"WATCHDOG=1"} and 4 <= len(seen) <= 6, f"{len(seen)} in 1 s, of 0.4 s allowed")
        os.kill(program.pid, signal.SIGSTOP)
        signs(0.05)
        check("it stands still: none", (seen := signs(1.0)) == [], len(seen))
        os.kill(program.pid, signal.SIGCONT)
        check("it goes on: again", len(seen := signs(1.0)) >= 4, len(seen))
        # Nobody reads them, and it still answers.
        until(lambda: False, 4)
        seconds = timed(bus.read_all)
        check("signs that nobody reads hold nothing up", seconds < AT_ONCE and program.poll() is None, f"{seconds * 1000:.1f} ms")
        bus.stop()
        program.wait()
        signs(0)
        program = start()
        until(bus.is_running)
        check("not watched: none", (seen := signs(0.6)) == [] and bus.is_running(), len(seen))
        bus.stop()
        program.wait()


def disks(bus):
    """An external disk is to be taken out: the grants for its files are given again as they are."""
    volume, other = "/run/media/ann/3f9a1c2b-41-p1-417", "/run/media/ann/3f9a1c2b-42-p1-418"
    bus.documents.update({"a1": (f"{volume}/report.txt", {"org.example.One": ["read"], "org.example.Two": ["read", "write"]}), "b2": (f"{volume}/in/deep", {"org.example.One": ["read"]}),
                          "c3": (f"{other}/report.txt", {"org.example.One": ["read"]}), "d4": ("/home/ann/user/x", {"org.example.One": ["read"]})})
    ours = sorted([("a1", "org.example.One", []), ("a1", "org.example.Two", []), ("b2", "org.example.One", [])])

    def write(eject=None, state="open", folder=volume):
        disk = {"attachment": "3f9a1c2b-41", "volumes": [{"volume": "3f9a1c2b-41-p1", "state": state, "folder": folder}]} | ({"closing": {"eject": eject}} if eject else {})
        (bus.disks / ".new").write_text(json.dumps({"version": 1, "written": time.monotonic_ns(), "disks": [disk], "ejected": [], "vanished": []}))
        (bus.disks / ".new").rename(bus.disks / "state.json")

    def granted(count):
        """What was granted since the last look, once there is that much, and a moment later still."""
        until(lambda: len(bus.granted) >= count)
        time.sleep(0.3)
        seen, bus.granted = sorted(bus.granted), []
        return seen

    bus.read_all()
    bus.disks.mkdir()
    write()
    check("a disk is open: nothing is granted", (seen := granted(0)) == [], seen)
    seconds = timed(lambda: (write(7, "closing"), until(lambda: len(bus.granted) == len(ours))))
    check("it is closing: each app's grant for each of its files is given again, with no right added", (seen := granted(len(ours))) == ours, seen)
    check("and soon enough: the service waits about a second", seconds < 0.5, f"{seconds * 1000:.0f} ms")
    write(7, "closing")
    check("the file written again during the same eject: nothing more", (seen := granted(0)) == [], seen)
    write()
    write(9, "closing")
    check("the next eject: once more", (seen := granted(len(ours))) == ours, seen)
    bus.stop()
    bus.read_all()
    check("the program started again while a disk is closing: once more", (seen := granted(len(ours))) == ours, seen)
    few = dict(bus.documents)
    bus.documents.update({f"n{i}": (f"/home/ann/user/{i:040}", {"org.example.One": ["read"]}) for i in range(30_000)})
    seconds = timed(lambda: (write(10, "closing"), until(lambda: len(bus.granted) == len(ours))))
    check("with 30,000 documents, a list of 2 MB: the same", (seen := granted(len(ours))) == ours, (seen, f"{seconds * 1000:.0f} ms"))
    print(f"      after {seconds * 1000:.0f} ms, most of it to make the list", flush=True)
    bus.documents.clear()
    bus.documents.update(few)
    bus.is_portal_stuck = True
    write(11, "closing")
    time.sleep(0.2)
    seconds = timed(bus.read_all)
    check("the document portal answers no more: other questions do not wait for it", seconds < AT_ONCE, f"{seconds * 1000:.0f} ms")
    bus.is_portal_stuck = False
    write(13, "closing", other)
    until(lambda: bus.granted, 7)
    check("and the next disk has its turn after it", (seen := granted(1)) == [("c3", "org.example.One", [])], seen)
    shutil.rmtree(bus.disks)
    bus.documents.clear()


def bus_ends(bus):
    """The last step: the bus is gone after it."""
    bus.read_all()
    pid = bus.pid()
    os.kill(bus.daemon.pid, signal.SIGKILL)
    check("the bus ended: so does the program", until(lambda: has_ended(pid)))
    check("and it says why", "the session bus went away" in bus.log.read_text())


STEPS = [starts, old_holds, follows, damaged, rewritten, asked, flooded, rests, restarted, unheard, watched, disks, front_end, bus_ends]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--program", required=True, type=Path)
    parser.add_argument("--only", action="append", choices=[step.__name__ for step in STEPS])
    parser.add_argument("--no-front-end", action="store_true")
    options = parser.parse_args()
    found = None if options.no_front_end else next((path for path in FRONT_ENDS if os.access(path, os.X_OK)), None)
    if not found and not options.no_front_end:
        sys.exit("no xdg-desktop-portal here (--no-front-end if that is known)")
    steps = [step for step in STEPS if (not options.only or step.__name__ in options.only) and (found or step is not front_end)]
    with tempfile.TemporaryDirectory(prefix="rouge-portal-check-") as work:
        bus = Bus(Path(work), options.program.resolve(), found)
        bus.program = options.program.resolve()
        one_command()
        try:
            for step in steps:
                print(f"\n{step.__name__}", flush=True)
                print(f"      {timed(lambda: step(bus)):.1f} s", flush=True)
        except Exception as error:
            check(f"the check itself ran to its end ({type(error).__name__}: {error})", False)
            raise
        finally:
            bus.close()
            log = bus.log.read_text() if bus.log.exists() else ""
            if failures or "panicked" in log:
                print("\nthe programs' log\n" + log[-6000:])
        check("nothing in the log panicked", "panicked" not in log)
    print(f"\n{len(failures)} failed" if failures else "\nall passed", flush=True)
    sys.exit(bool(failures))


if __name__ == "__main__":
    main()
