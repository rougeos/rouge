#!/usr/bin/env python3
"""A TRIAL for T741, not for landing: what do Qt and Electron apps tell of their menus, and to whom, under our
compositor with KDE's `org_kde_kwin_appmenu_manager` offered (src/appmenu.rs)?

  appmenu_trial.py COMPOSITOR PLAIN KDE ELECTRON

PLAIN and KDE are unpacked package roots, KDE with KDE's platform theme for Qt in it; ELECTRON is a folder with the
npm package and a small app. Each app is started in a desktop's surroundings, and one row says what came:

- to the compositor: the global bound, an address given for a window (the compositor's own lines);
- to the registrar's name on the session bus (`com.canonical.AppMenu.Registrar`, owned here): RegisterWindow;
- on the bus: whether a connection of the app's has a `com.canonical.dbusmenu` object, and its top titles.

Two controls come first: a client of our own that gives an address must be written down, and so the way there
works; a registrar that answers a call of our own."""
import json, os, re, signal, socket, struct, subprocess, sys, tempfile, time
import xml.etree.ElementTree as ET
from gi.repository import Gio, GLib

REGISTRAR = "com.canonical.AppMenu.Registrar"
REGISTRAR_XML = """<node><interface name="com.canonical.AppMenu.Registrar">
<method name="RegisterWindow"><arg name="window" type="u" direction="in"/><arg name="menu" type="o" direction="in"/></method>
<method name="UnregisterWindow"><arg name="window" type="u" direction="in"/></method>
</interface></node>"""
BUS = ("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus")


def registrar(ready):
    """Owns the name, answers, and writes down who called with what."""
    bus = Gio.bus_get_sync(Gio.BusType.SESSION)

    def called(_bus, sender, _path, _iface, method, args, invocation):
        print(json.dumps({"sender": sender, "method": method, "args": args.unpack()}), flush=True)
        invocation.return_value(None)

    bus.register_object("/com/canonical/AppMenu/Registrar", Gio.DBusNodeInfo.new_for_xml(REGISTRAR_XML).interfaces[0], called, None, None)
    Gio.bus_own_name_on_connection(bus, REGISTRAR, Gio.BusNameOwnerFlags.NONE, lambda *_: open(ready, "w").close(), None)
    GLib.MainLoop().run()


def wait_for(what, seconds):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if got := what():
            return got
        time.sleep(0.05)
    return None


def ask(path, req):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        s.settimeout(10)
        s.connect(path)
        s.sendall((json.dumps(req) + "\n").encode())
        buf = b""
        while b"\n" not in buf:
            chunk = s.recv(65536)
            if not chunk:
                break
            buf += chunk
    answer = json.loads(buf)
    if not answer.get("ok"):
        raise RuntimeError(f"{req}: {answer}")
    return answer


def own_client(path, service, menu):
    """The control: a client that does no more than give a surface's menu address."""
    def text(t):
        b = t.encode() + b"\0"
        return struct.pack("<I", len(b)) + b + b"\0" * (-len(b) % 4)

    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        s.settimeout(10)
        s.connect(path)

        def send(obj, op, body=b""):
            s.sendall(struct.pack("<II", obj, (len(body) + 8) << 16 | op) + body)

        def until_done(callback):
            seen, buf = {}, b""
            while True:
                buf += s.recv(65536)
                while len(buf) >= 8 and len(buf) >= struct.unpack_from("<I", buf, 4)[0] >> 16:
                    obj, word = struct.unpack_from("<II", buf)
                    body, buf = buf[8:word >> 16], buf[word >> 16:]
                    if obj == 2 and word & 0xFFFF == 0:
                        name, n = struct.unpack_from("<II", body)
                        seen[body[8:8 + n - 1].decode()] = (name, struct.unpack_from("<I", body, 8 + n + -n % 4)[0])
                    elif obj == callback:
                        return seen
                    elif obj == 1 and word & 0xFFFF == 0:
                        raise RuntimeError(f"the compositor ended the control: {body!r}")

        send(1, 1, struct.pack("<I", 2))
        send(1, 0, struct.pack("<I", 3))
        seen = until_done(3)
        for new, interface in ((4, "wl_compositor"), (5, "org_kde_kwin_appmenu_manager")):
            send(2, 0, struct.pack("<I", seen[interface][0]) + text(interface) + struct.pack("<II", 1, new))
        send(4, 0, struct.pack("<I", 6))
        send(5, 0, struct.pack("<II", 7, 6))
        send(7, 0, text(service) + text(menu))
        send(1, 0, struct.pack("<I", 8))
        until_done(8)
        return seen["org_kde_kwin_appmenu_manager"][1]


class Bus:
    def __init__(self):
        self.bus = Gio.bus_get_sync(Gio.BusType.SESSION)

    def call(self, dest, path, iface, method, args=None, ms=3000):
        return self.bus.call_sync(dest, path, iface, method, args, None, Gio.DBusCallFlags.NO_AUTO_START, ms, None).unpack()

    def pid(self, name):
        try:
            return self.call(*BUS, "GetConnectionUnixProcessID", GLib.Variant("(s)", (name,)))[0]
        except GLib.Error:
            return None

    def menus(self, name, path="/", depth=0):
        """The paths of the dbusmenu objects of a connection."""
        try:
            node = ET.fromstring(self.call(name, path, "org.freedesktop.DBus.Introspectable", "Introspect", ms=2000)[0])
        except (GLib.Error, ET.ParseError):
            return []
        found = [path] if any(i.get("name") == "com.canonical.dbusmenu" for i in node.findall("interface")) else []
        if depth < 5:
            for child in node.findall("node"):
                if child.get("name"):
                    found += self.menus(name, path.rstrip("/") + "/" + child.get("name"), depth + 1)
        return found

    def items(self, name, path):
        """Every item: its number, its place in the menus, and what is said of it. Each top menu is
        said to be about to open first: Electron fills it only then."""
        try:
            for child in self.call(name, path, "com.canonical.dbusmenu", "GetLayout", GLib.Variant("(iias)", (0, 1, ["label"])))[1][2]:
                self.call(name, path, "com.canonical.dbusmenu", "AboutToShow", GLib.Variant("(i)", (child[0],)))
            layout = self.call(name, path, "com.canonical.dbusmenu", "GetLayout", GLib.Variant("(iias)", (0, -1, ["label", "enabled", "shortcut", "toggle-state", "type"])))
        except GLib.Error as e:
            return f"no answer: {e.message[:120]}"
        out, todo = [], [([], child) for child in layout[1][2]]
        while todo:
            place, (number, said, children) = todo.pop(0)
            label = said.pop("label", said.pop("type", ""))
            out.append({"id": number, "item": " > ".join([*place, label]), **said})
            todo = [([*place, label], child) for child in children] + todo
        return out

    def press(self, name, path, number):
        self.call(name, path, "com.canonical.dbusmenu", "Event", GLib.Variant("(isvu)", (number, "clicked", GLib.Variant("s", ""), 0)))

    def titles(self, name, path):
        try:
            layout = self.call(name, path, "com.canonical.dbusmenu", "GetLayout", GLib.Variant("(iias)", (0, 1, ["label"])))
        except GLib.Error as e:
            return f"no answer: {e.message[:80]}"
        return [child[1].get("label") for child in layout[1][2]]


def family(pid):
    """A process and all that it started."""
    parents = {}
    for p in os.listdir("/proc"):
        if p.isdigit():
            try:
                parents.setdefault(int(open(f"/proc/{p}/stat").read().rsplit(")", 1)[1].split()[1]), []).append(int(p))
            except OSError:
                pass
    out, todo = set(), [pid]
    while todo:
        p = todo.pop()
        out.add(p)
        todo += parents.get(p, [])
    return out


class Trial:
    def __init__(self, compositor, work):
        self.work, self.rt = work, os.path.join(work, "rt")
        os.mkdir(self.rt, 0o700)
        self.bus = Bus()
        self.log = os.path.join(work, "compositor.log")
        env = dict(os.environ, XDG_RUNTIME_DIR=self.rt, ROUGE_COMPOSITOR_LOG="warn,rouge_compositor=info", LD_LIBRARY_PATH=os.environ.get("COMPOSITOR_LIBS", ""))
        for name in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET"):
            env.pop(name, None)
        self.comp = subprocess.Popen([compositor, "--headless", "--size", "1600x1000", "--scale", "1", "--renderer", "pixman", "--socket", "trial", "--control",
                                      "--wallpaper", "none"], env=env, stdout=open(self.log, "w"), stderr=subprocess.STDOUT)
        self.ctl = os.path.join(self.rt, "trial.control")
        if not wait_for(lambda: os.path.exists(self.ctl), 20):
            raise RuntimeError("no compositor: " + open(self.log).read()[-1500:])
        self.registrar = None

    def lines(self):
        """What the compositor wrote down, without the colors of its log."""
        return [re.sub(r"\x1b\[[0-9;]*m", "", l).split("TRIAL appmenu ", 1)[1].strip() for l in open(self.log, errors="replace") if "TRIAL appmenu " in l]

    def calls(self):
        path = os.path.join(self.work, "registrar.log")
        return [json.loads(l) for l in open(path)] if os.path.exists(path) else []

    def set_registrar(self, is_on):
        if self.registrar:
            self.registrar.terminate()
            self.registrar.wait()
            self.registrar = None
        if is_on:
            ready = os.path.join(self.work, "ready")
            if os.path.exists(ready):
                os.unlink(ready)
            self.registrar = subprocess.Popen([sys.executable, os.path.abspath(__file__), "registrar", ready], stdout=open(os.path.join(self.work, "registrar.log"), "a"))
            if not wait_for(lambda: os.path.exists(ready), 10):
                raise RuntimeError("the registrar did not get its name")

    def registered(self, calls):
        """What was registered by a call and is still there: whose, for which number, and its items."""
        return [{"pid": self.bus.pid(c["sender"]), "sender": c["sender"], "window": c["args"][0], "path": c["args"][1], "items": self.bus.items(c["sender"], c["args"][1])}
                for c in self.calls()[calls:] if c["method"] == "RegisterWindow"]

    def picture(self, name):
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.settimeout(10)
            s.connect(self.ctl)
            s.sendall(b'{"cmd": "picture"}\n')
            buf = b""
            while b"\n" not in buf:
                buf += s.recv(65536) or sys.exit("no picture")
            line, _, png = buf.partition(b"\n")
            while len(png) < json.loads(line)["bytes"]:
                png += s.recv(65536) or sys.exit("half a picture")
        open(os.path.join(os.environ["KIT_JOB_FILES"], name + ".png"), "wb").write(png)

    def second_round(self, label, app_pid, calls, item, out):
        """The menus an app registered, a press of one item, and a picture of its window before that."""
        shown = ask(self.ctl, {"cmd": "windows"})["windows"]
        print("    windows: " + json.dumps([(w["app_id"], w["title"], w["mapped"]) for w in shown]), flush=True)
        self.picture(re.sub(r"\W+", "-", label))
        menus = self.registered(calls) or [{"pid": app_pid, "sender": n["service"], "window": None, "path": n["path"], "items": self.bus.items(n["service"], n["path"])} for n in self.addresses(self.lines())[-1:]]
        for menu in menus:
            for i in menu["items"] if isinstance(menu["items"], list) else []:
                i.pop("icon-data", None)
            print("MENU " + json.dumps({**menu, "items": menu["items"] if isinstance(menu["items"], str) else menu["items"][:14]}), flush=True)
        for menu in menus:
            found = [] if isinstance(menu["items"], str) else [i for i in menu["items"] if item in i["item"].replace("_", "")]
            if not found:
                print(f"    no item {item!r} to press at {menu['path']}", flush=True)
                continue
            self.bus.press(menu["sender"], menu["path"], found[0]["id"])
            time.sleep(1.5)
            after = ask(self.ctl, {"cmd": "windows"})["windows"]
            print(f"PRESS {found[0]['item']!r} of window number {menu['window']}: windows {len(shown)} -> {len(after)}, the app said {[l.strip() for l in open(out, errors='replace') if l.startswith('RAN')]}", flush=True)

    @staticmethod
    def addresses(lines):
        return [m.groupdict() for l in lines if (m := re.match(r'set_address pid=(?P<pid>\d+) .*service="(?P<service>[^"]*)" path="(?P<path>[^"]*)"', l))]

    def run(self, label, command, env, cwd, item=None, late=False):
        """One app. Returns the row. `item`: the second round's, pressed by the bus. `late`: the
        registrar gets its name only once the window is there."""
        before, calls = len(self.lines()), len(self.calls())
        out = os.path.join(self.work, "app.log")
        full = dict(os.environ, XDG_RUNTIME_DIR=self.rt, WAYLAND_DISPLAY="trial", HOME=os.path.join(self.work, "home"), XDG_SESSION_TYPE="wayland", **env)
        for name in ("DISPLAY", "XDG_CURRENT_DESKTOP", "QT_QPA_PLATFORMTHEME"):
            if name not in env:
                full.pop(name, None)
        app = subprocess.Popen(command, env=full, cwd=cwd, stdout=open(out, "w"), stderr=subprocess.STDOUT, start_new_session=True)
        try:
            shown = wait_for(lambda: [w for w in ask(self.ctl, {"cmd": "windows"})["windows"] if w["mapped"]] or (app.poll() is not None and "gone"), 30)
            if not shown or shown == "gone":
                print(f"BROKEN {label}: no window; its output:\n" + open(out, errors="replace").read()[-1500:], flush=True)
                return None
            # That nothing comes can only be waited for: an app that says it does so as its window appears.
            if late:
                time.sleep(2)
                print(f"    registrar calls before it comes: {len(self.calls()) - calls}", flush=True)
                self.set_registrar(True)
            time.sleep(6)
            pids = family(app.pid)
            said = self.lines()[before:]
            named = self.addresses(said)
            names = [n for n in self.bus.call(*BUS, "ListNames")[0] if n.startswith(":") and self.bus.pid(n) in pids]
            row = {
                "app": label, "window": shown[0]["app_id"], "toolkit": shown[0].get("toolkit"),
                "bound": sum(l.startswith("bind ") for l in said),
                "addresses": [{**n, "isSameProcess": self.bus.pid(n["service"]) == int(n["pid"]), "titles": self.bus.titles(n["service"], n["path"])} for n in named],
                "registrar": [(c["method"], c["args"]) for c in self.calls()[calls:]],
                "onBus": [{"name": n, "path": p, "titles": self.bus.titles(n, p)} for n in names for p in self.bus.menus(n)],
                "busConnections": len(names),
            }
            print("ROW " + json.dumps(row), flush=True)
            for l in said:
                print("    compositor: " + l, flush=True)
            if item:
                self.second_round(label, app.pid, calls, item, out)
            return row
        finally:
            for sig in (signal.SIGTERM, signal.SIGKILL):
                try:
                    os.killpg(app.pid, sig)
                except ProcessLookupError:
                    break
                try:
                    app.wait(5)
                except subprocess.TimeoutExpired:
                    continue
            wait_for(lambda: not ask(self.ctl, {"cmd": "windows"})["windows"], 10)


def main():
    compositor, plain, kde, electron = sys.argv[1:]
    work = tempfile.mkdtemp(prefix="menu-", dir="/tmp")
    os.mkdir(os.path.join(work, "home"))
    text = os.path.join(work, "a.txt")
    open(text, "w").write("some text\n")
    t = Trial(compositor, work)
    broken = 0
    try:
        version = own_client(os.path.join(t.rt, "trial"), ":1.999", "/control")
        got = [l for l in t.lines() if l.startswith("set_address") and 'service=":1.999" path="/control"' in l]
        if not got:
            raise RuntimeError("CONTROL the compositor wrote nothing for a client that gave an address")
        print(f"CONTROL compositor ok, the interface at version {version}: {got[0]}", flush=True)
        t.set_registrar(True)
        t.bus.call(REGISTRAR, "/com/canonical/AppMenu/Registrar", REGISTRAR, "RegisterWindow", GLib.Variant("(uo)", (999, "/control")))
        if not any(c["args"] == [999, "/control"] for c in t.calls()):
            raise RuntimeError("CONTROL the registrar wrote nothing for a call")
        print("CONTROL registrar ok", flush=True)

        def qt(root, major, program, *args, **env):
            lib = f"{root}/usr/lib64"
            return [f"{root}{program}", *args], {"LD_LIBRARY_PATH": lib, "QT_PLUGIN_PATH": f"{lib}/qt{major}/plugins", "QT_QPA_PLATFORM": "wayland",
                                                 "XDG_DATA_DIRS": f"{root}/usr/share:/usr/share", **env}

        def chromium(**env):
            return [f"{electron}/node_modules/electron/dist/electron", "--no-sandbox", "--ozone-platform=wayland", electron], {"LD_LIBRARY_PATH": f"{plain}/usr/lib64", "XDG_DATA_DIRS": f"{plain}/usr/share:/usr/share", **env}

        feather, designer = "/usr/bin/featherpad", "/usr/lib64/qt5/bin/designer"
        ours, theirs = {"XDG_CURRENT_DESKTOP": "Rouge"}, {"XDG_CURRENT_DESKTOP": "KDE"}
        two = {"TRIAL_WINDOWS": "2"}
        rows = [
            ("Electron, two windows with a menu each", True, chromium(**ours, **two), {"item": "Say"}),
            ("Electron, the registrar comes later", False, chromium(**ours), {"late": True}),
        ]
        for label, has_registrar, (command, env), more in rows:
            t.set_registrar(has_registrar)
            broken += t.run(label, command, env, work, **more) is None
    finally:
        t.set_registrar(False)
        t.comp.terminate()
        t.comp.wait(10)
    print(f"END: {len(rows)} rows, {broken} broken")
    return 1 if broken else 0


if __name__ == "__main__":
    if sys.argv[1:2] == ["registrar"]:
        registrar(sys.argv[2])
    else:
        sys.exit(main())
