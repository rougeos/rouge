"""A trial, never lands (T1922). One round: a private session bus, a watcher of everything on it,
stand-ins for the panel, the notifications and the tray, fcitx5 itself, and a client that types."""
import os, re, shutil, signal, subprocess, time

import gi
gi.require_version("Gio", "2.0")
from gi.repository import Gio, GLib

ROOT = os.environ["TRIAL_ROOT"]
WORK = os.environ["TRIAL_WORK"]
KEYS = {" ": (0x20, 65), "Return": (0xFF0D, 36), "Down": (0xFF54, 116), "Up": (0xFF52, 111), "Left": (0xFF51, 113),
        "Right": (0xFF53, 114), "Tab": (0xFF09, 23), "Escape": (0xFF1B, 9), "BackSpace": (0xFF08, 22), "F9": (0xFFC6, 75)}
CONTROL, SHIFT, ALT = 1 << 2, 1 << 0, 1 << 3
PREEDIT, FORMATTED, PASSWORD, SURROUNDING, CLIENT_PANEL = 1 << 1, 1 << 4, 1 << 3, 1 << 6, 1 << 39

PANEL = """<node><interface name="org.kde.impanel"/><interface name="org.kde.impanel2">
<method name="SetSpotRect"><arg type="i"/><arg type="i"/><arg type="i"/><arg type="i"/></method>
<method name="SetRelativeSpotRect"><arg type="i"/><arg type="i"/><arg type="i"/><arg type="i"/></method>
<method name="SetRelativeSpotRectV2"><arg type="i"/><arg type="i"/><arg type="i"/><arg type="i"/><arg type="d"/></method>
<method name="SetLookupTable"><arg type="as"/><arg type="as"/><arg type="as"/><arg type="b"/><arg type="b"/><arg type="i"/><arg type="i"/></method>
</interface></node>"""
NOTES = """<node><interface name="org.freedesktop.Notifications">
<method name="GetCapabilities"><arg type="as" direction="out"/></method>
<method name="CloseNotification"><arg type="u" direction="in"/></method>
<method name="Notify"><arg type="s" direction="in"/><arg type="u" direction="in"/><arg type="s" direction="in"/><arg type="s" direction="in"/>
<arg type="s" direction="in"/><arg type="as" direction="in"/><arg type="a{sv}" direction="in"/><arg type="i" direction="in"/><arg type="u" direction="out"/></method>
</interface></node>"""
TRAY = """<node><interface name="org.kde.StatusNotifierWatcher">
<method name="RegisterStatusNotifierItem"><arg type="s" direction="in"/></method>
<property name="IsStatusNotifierHostRegistered" type="b" access="read"/><property name="ProtocolVersion" type="i" access="read"/>
<property name="RegisteredStatusNotifierItems" type="as" access="read"/></interface></node>"""


class Broken(Exception):
    """The trial's own fault, or something it stands on: nothing was judged."""


class World:
    def __init__(self, name, methods, disable=(), config=None, panel=True, env=None, bus=None):
        self.name, self.dir = name, f"{WORK}/{name}"
        shutil.rmtree(self.dir, ignore_errors=True)
        for d in ("home", "config/fcitx5/conf", "data", "cache", "run"):
            os.makedirs(f"{self.dir}/{d}", mode=0o700)
        self.line, self.notes, self.tray, self.children = [], [], [], []
        self.table, self.table_at, self.table_count = None, 0.0, 0
        self.preedit, self.text, self.marks = ("", -1), "", []
        self.t0 = time.monotonic()
        self.address = bus or self.start_bus()
        self.write_config(methods, config or {})
        self.owned = []
        self.desk = self.connect()
        if panel:
            self.serve(PANEL, "/org/kde/impanel", self.on_panel)
            self.own("org.kde.impanel")
            self.desk.signal_subscribe(None, "org.kde.kimpanel.inputmethod", None, None, None, Gio.DBusSignalFlags.NONE, self.on_engine)
        self.serve(NOTES, "/org/freedesktop/Notifications", self.on_note)
        self.own("org.freedesktop.Notifications")
        self.serve(TRAY, "/StatusNotifierWatcher", self.on_tray)
        self.own("org.kde.StatusNotifierWatcher")
        self.start_engine(disable, env or {})

    # The bus.
    def start_bus(self):
        address = f"unix:path={self.dir}/bus"
        with open(f"{self.dir}/bus.conf", "w") as f:
            f.write(f"""<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN" "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig><type>session</type><listen>{address}</listen><auth>EXTERNAL</auth><policy context="default">
<allow send_destination="*" eavesdrop="true"/><allow eavesdrop="true"/><allow own="*"/></policy></busconfig>""")
        self.child(["dbus-daemon", f"--config-file={self.dir}/bus.conf", "--nofork"], "bus.log")
        self.wait_file(f"{self.dir}/bus")
        self.child([f"{ROOT}/usr/bin/dbus-monitor", "--address", address], "monitor.log", {**os.environ, "LD_LIBRARY_PATH": f"{ROOT}/usr/lib64"})
        time.sleep(0.3)
        return address

    def connect(self):
        flags = Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION
        return Gio.DBusConnection.new_for_address_sync(self.address, flags, None, None)

    def own(self, name):
        got = self.ask(self.desk, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "RequestName", GLib.Variant("(su)", (name, 4)))
        if got != (1,):
            raise Broken(f"the name {name} was not given: {got}")
        self.owned.append(name)

    def serve(self, xml, path, answer):
        for interface in Gio.DBusNodeInfo.new_for_xml(xml).interfaces:
            self.desk.register_object(path, interface, answer, None, None)

    @staticmethod
    def ask(conn, name, path, interface, member, args=None, timeout=5000):
        return conn.call_sync(name, path, interface, member, args, None, Gio.DBusCallFlags.NONE, timeout, None).unpack()

    # What the stand-ins are told.
    def now(self):
        return (time.monotonic() - self.t0) * 1000

    def on_panel(self, _c, _s, _p, _i, member, args, call):
        at = time.monotonic()
        value = args.unpack()
        self.line.append((self.now(), member, value))
        if member == "SetLookupTable":
            self.table, self.table_at, self.table_count = value, at, self.table_count + 1
        call.return_value(None)

    def on_engine(self, _c, _s, _p, _i, member, args):
        self.line.append((self.now(), member, args.unpack()))

    def on_note(self, _c, _s, _p, _i, member, args, call):
        if member == "GetCapabilities":
            return call.return_value(GLib.Variant("(as)", (["actions", "body"],)))
        if member == "Notify":
            self.notes.append(args.unpack())
            return call.return_value(GLib.Variant("(u)", (len(self.notes),)))
        call.return_value(None)

    def on_tray(self, _c, _s, _p, _i, member, args, call):
        self.tray.append((member, args.unpack()))
        call.return_value(None)

    # The program.
    def write_config(self, methods, config):
        lines = ["[Groups/0]", "Name=Default", "Default Layout=us", f"DefaultIM={methods[-1]}"]
        for i, m in enumerate(methods):
            lines += [f"[Groups/0/Items/{i}]", f"Name={m}", "Layout="]
        config = {"profile": "\n".join(lines + ["[GroupOrder]", "0=Default", ""]), **config}
        for name, text in config.items():
            with open(f"{self.dir}/config/fcitx5/{name}", "w") as f:
                f.write(text)

    def environment(self, extra):
        env = {k: v for k, v in os.environ.items() if k in ("PATH", "LANG", "TERM")}
        env.update(HOME=f"{self.dir}/home", XDG_CONFIG_HOME=f"{self.dir}/config", XDG_DATA_HOME=f"{self.dir}/data",
                   XDG_CACHE_HOME=f"{self.dir}/cache", XDG_RUNTIME_DIR=f"{self.dir}/run", LANG=env.get("LANG") or "C.UTF-8",
                   DBUS_SESSION_BUS_ADDRESS=self.address, LD_LIBRARY_PATH=f"{ROOT}/usr/lib64",
                   FCITX_ADDON_DIRS=f"{ROOT}/usr/lib64/fcitx5", FCITX_DATA_DIRS=f"{ROOT}/usr/share/fcitx5",
                   XDG_DATA_DIRS=f"{ROOT}/usr/share:/usr/share", LIBIME_MODEL_DIRS=f"{ROOT}/usr/lib64/libime",
                   CHEWING_PATH=f"{ROOT}/usr/share/libchewing", XDG_CURRENT_DESKTOP="Trial")
        env.update(extra)
        return env

    def start_engine(self, disable, extra):
        args = [f"{ROOT}/usr/bin/fcitx5"] + (["--disable", ",".join(disable)] if disable else [])
        self.started = time.monotonic()
        self.engine = self.child(args, "engine.log", self.environment(extra))
        end = time.monotonic() + 20
        while time.monotonic() < end:
            if self.engine.poll() is not None:
                raise Broken(f"fcitx5 ended with {self.engine.returncode}: {self.tail('engine.log')}")
            if self.ask(self.desk, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "NameHasOwner", GLib.Variant("(s)", ("org.fcitx.Fcitx5",)))[0]:
                break
            self.pump(0.02)
        else:
            raise Broken(f"fcitx5 never took its name: {self.tail('engine.log')}")
        self.ready_ms = (time.monotonic() - self.started) * 1000

    def controller(self, member, args=None):
        return self.ask(self.desk, "org.fcitx.Fcitx5", "/controller", "org.fcitx.Fcitx.Controller1", member, args)

    # The client that types.
    def open_field(self, capabilities=PREEDIT | FORMATTED):
        self.app = self.connect()
        (self.field, _uuid) = self.ask(self.app, "org.fcitx.Fcitx5", "/org/freedesktop/portal/inputmethod", "org.fcitx.Fcitx.InputMethod1",
                                       "CreateInputContext", GLib.Variant("(a(ss))", ([("program", "trial")],)))
        self.app.signal_subscribe("org.fcitx.Fcitx5", "org.fcitx.Fcitx.InputContext1", None, self.field, None, Gio.DBusSignalFlags.NONE, self.on_field)
        self.ic("SetCapability", GLib.Variant("(t)", (capabilities,)))
        self.ic("FocusIn")
        self.ic("SetCursorRect", GLib.Variant("(iiii)", (100, 200, 2, 20)))
        self.pump(0.2)

    def ic(self, member, args=None):
        return self.ask(self.app, "org.fcitx.Fcitx5", self.field, "org.fcitx.Fcitx.InputContext1", member, args)

    def on_field(self, _c, _s, _p, _i, member, args):
        value = args.unpack()
        self.marks.append((self.now(), member, value))
        if member == "CommitString":
            self.text += value[0]
            self.commit_at = time.monotonic()
        elif member == "UpdateFormattedPreedit":
            self.preedit = ("".join(s for s, _ in value[0]), value[1])

    def press(self, key, state=0, settle=0.03):
        """Down and up. Returns whether the engine took it, and ms to the answer and to the next word list."""
        sym, code = KEYS.get(key) or (ord(key), 38)
        reply, before = {}, self.table_count

        def answered(conn, result):
            reply["taken"], reply["at"] = conn.call_finish(result).unpack()[0], time.monotonic()
        at = time.monotonic()
        stamp = int(at * 1000) & 0xFFFFFFFF
        self.app.call("org.fcitx.Fcitx5", self.field, "org.fcitx.Fcitx.InputContext1", "ProcessKeyEvent",
                      GLib.Variant("(uuubu)", (sym, code, state, False, stamp)), None, Gio.DBusCallFlags.NONE, 10000, None, answered)
        self.pump_until(lambda: "at" in reply, 10, "an answer to a key")
        if not reply["taken"] and len(key) == 1 and not state & (CONTROL | ALT):
            self.text += key
        if not reply["taken"] and key == "BackSpace":
            self.text = self.text[:-1]
        self.pump(settle)
        self.ic("ProcessKeyEvent", GLib.Variant("(uuubu)", (sym, code, state, True, stamp + 1)))
        listed = (self.table_at - at) * 1000 if self.table_count > before else None
        return reply["taken"], (reply["at"] - at) * 1000, listed

    def type(self, keys, **more):
        return [self.press(k, **more) for k in keys]

    def panel(self, member, args=None):
        """What a person does in our word list or menu, told as the panel tells it: a signal."""
        self.desk.emit_signal(None, "/org/kde/impanel", "org.kde.impanel", member, args)
        self.desk.flush_sync(None)
        self.pump(0.15)

    # Waiting, by the main loop.
    def pump(self, seconds):
        end = time.monotonic() + seconds
        context = GLib.MainContext.default()
        while time.monotonic() < end:
            if not context.iteration(False):
                time.sleep(0.0001)

    def pump_until(self, true, seconds, what):
        end = time.monotonic() + seconds
        context = GLib.MainContext.default()
        while not true():
            if time.monotonic() > end:
                raise Broken(f"{self.name}: no {what} in {seconds} s: {self.tail('engine.log')}")
            if not context.iteration(False):
                time.sleep(0.00005)

    # What is read at the end.
    def pids(self):
        """The bus's names of every connection the program has made, the tray's own included."""
        names = self.ask(self.desk, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "ListNames")[0]
        found = []
        for n in names:
            if n.startswith(":"):
                pid = self.ask(self.desk, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "GetConnectionUnixProcessID", GLib.Variant("(s)", (n,)))[0]
                if pid == self.engine.pid:
                    found.append(n)
        return found

    def sent(self):
        """Every kind of message the program sent, counted by the watcher and not by the stand-ins."""
        ours, counts = set(self.pids()), {}
        self.pump(0.3)
        for row in open(f"{self.dir}/monitor.log", errors="replace"):
            m = re.match(r"(method call|signal) time=\S+ sender=(\S+) -> destination=(\S+|\(null destination\)) .*?path=(\S+); interface=(\S+); member=(\S+)", row)
            if m and m[2] in ours:
                where = "everyone" if "null" in m[3] else re.sub(r"^:.*", "the client", m[3])
                counts[(m[1], where, m[5], m[6])] = counts.get((m[1], where, m[5], m[6]), 0) + 1
        if not counts:
            raise Broken(f"{self.name}: the watcher saw nothing of the program")
        return counts

    def memory(self):
        out = {}
        for row in open(f"/proc/{self.engine.pid}/smaps_rollup"):
            m = re.match(r"(Rss|Pss|Private_Clean|Private_Dirty|Anonymous):\s+(\d+) kB", row)
            if m:
                out[m[1]] = int(m[2]) / 1024
        return {"resident": out["Rss"], "shared out": out["Pss"], "its own": out["Private_Clean"] + out["Private_Dirty"], "written": out["Anonymous"]}

    # Children.
    def child(self, args, log, env=None):
        p = subprocess.Popen(args, stdin=subprocess.DEVNULL, stdout=open(f"{self.dir}/{log}", "w"), stderr=subprocess.STDOUT, env=env)
        self.children.append(p)
        return p

    def tail(self, log):
        with open(f"{self.dir}/{log}", errors="replace") as f:
            return " / ".join(f.read().splitlines()[-6:])

    @staticmethod
    def wait_file(path):
        for _ in range(100):
            if os.path.exists(path):
                return
            time.sleep(0.05)
        raise Broken(f"{path} never came")

    def stop(self):
        for p in reversed(self.children):
            if p.poll() is None:
                p.send_signal(signal.SIGTERM)
                try:
                    p.wait(5)
                except subprocess.TimeoutExpired:
                    p.kill()
                    p.wait()
