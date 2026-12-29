"""An app read and driven over AT-SPI, the way an assistive client on Linux reaches it (T042).

The test session has no Python bindings for AT-SPI, so every call goes through glib on the
accessibility bus, and replies are parsed from their GVariant text. The calls that a walk of the tree
makes for each object go over one connection (thousands in a script: a `gdbus` process for each took
longer than the app's answers, T1394); a call with other arguments is a `gdbus` of its own. Used by the conformance
group `assistive` (the demo's tree) and the behaviour part `assistive` (a richer screen, and an
action, a value and a focus move made from outside).

    c = Client(pid)          # the app of that process on the bus (waits for it to appear)
    c = Client(pid, session=address)   # an app on another session bus than the session's
    c.tree()                 # one line an object, depth-first: role, name, states, interfaces
    c.tree(details=True)     # and, where the object has them, its value and its text with caret
    o = c.find("Volume")     # the first object of that name (and role, if given), as a dict
    c.call(o["path"], "org.a11y.atspi.Action.DoAction", "0")
    with c.events() as ev: ...; ev.lines   # the app's signals, read with `gdbus monitor`
"""
import functools, json, re, subprocess, threading, time

try:
    from gi.repository import Gio, GLib
except ImportError:
    Gio = None  # every call is a `gdbus`

# The arguments' types, of the methods with arguments that a walk calls.
_TYPES = {"org.freedesktop.DBus.Properties.Get": "(ss)", "org.a11y.atspi.Text.GetText": "(ii)",
          "org.freedesktop.DBus.GetConnectionUnixProcessID": "(s)"}


@functools.cache
def _connection(address):
    of = Gio.DBusConnectionFlags
    return Gio.DBusConnection.new_for_address_sync(address, of.AUTHENTICATION_CLIENT | of.MESSAGE_BUS_CONNECTION, None, None)


def _gdbus(address, dest, path, method, *args):
    """One call on the bus at `address`; its reply as GVariant text. RuntimeError on failure."""
    if Gio and (not args or method in _TYPES):
        types, (interface, name) = _TYPES.get(method), method.rsplit(".", 1)
        given = GLib.Variant(types, tuple(int(a) if t == "i" else a for a, t in zip(args, types[1:]))) if args else None
        try:
            return _connection(address).call_sync(dest, path, interface, name, given, None, Gio.DBusCallFlags.NONE, 10000, None).print_(True)
        except GLib.Error as e:
            raise RuntimeError(f"{method} on {dest}{path}: {e.message}") from None
    r = subprocess.run(["gdbus", "call", "--address", address, "--dest", dest, "--object-path", path,
                        "--method", method, *args], capture_output=True, text=True, timeout=10)
    if r.returncode != 0:
        raise RuntimeError(f"{method} on {dest}{path}: {r.stderr.strip()}")
    return r.stdout.strip()


def bus_address(session=None):
    """The accessibility bus of the session bus at `session`, or of the session's (DBUS_SESSION_BUS_ADDRESS names it)."""
    r = subprocess.run(["gdbus", "call", *(["--address", session] if session else ["--session"]), "--dest", "org.a11y.Bus", "--object-path", "/org/a11y/bus",
                        "--method", "org.a11y.Bus.GetAddress"], capture_output=True, text=True, timeout=10)
    m = re.search(r"'([^']+)'", r.stdout)
    if not m:
        raise RuntimeError(f"no accessibility bus: {r.stderr.strip()}")
    return m.group(1)


_REFS = re.compile(r"\('([^']+)', (?:objectpath )?'([^']+)'\)")


def _number(reply):
    """The one number in a reply such as `(<70.0>,)` or `(<int32 5>,)`; None if there is none."""
    m = re.search(r"(-?\d+(?:\.\d+)?(?:e-?\d+)?)\s*>?,?\)?$", reply)
    return float(m.group(1)) if m else None


class Client:
    def __init__(self, pid, wait=10, session=None):
        self.address = bus_address(session)
        end, error = time.time() + wait, None
        while True:
            try:
                self.dest, self.root = self._app(pid)
                return
            except (LookupError, RuntimeError) as e:
                error = e
            if time.time() >= end:
                raise LookupError(str(error))
            time.sleep(0.5)

    def _app(self, pid):
        seen = []
        for dest, path in _REFS.findall(_gdbus(self.address, "org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root",
                                               "org.a11y.atspi.Accessible.GetChildren")):
            owner = _gdbus(self.address, "org.freedesktop.DBus", "/org/freedesktop/DBus",
                           "org.freedesktop.DBus.GetConnectionUnixProcessID", dest)
            found = int(re.search(r"uint32 (\d+)", owner).group(1))
            seen.append(found)
            if found == pid:
                return dest, path
        raise LookupError(f"no application of process {pid} on the accessibility bus (processes there: {seen})")

    def call(self, path, method, *args):
        """A method of the object at `path`; "" when the object does not answer it (an object that
        lacks an interface shows that in what is read, rather than ending a walk)."""
        try:
            return _gdbus(self.address, self.dest, path, method, *args)
        except RuntimeError:
            return ""

    def prop(self, path, iface, name):
        return self.call(path, "org.freedesktop.DBus.Properties.Get", f"org.a11y.atspi.{iface}", name)

    def set_prop(self, path, iface, name, value):
        return _gdbus(self.address, self.dest, path, "org.freedesktop.DBus.Properties.Set",
                      f"org.a11y.atspi.{iface}", name, value)

    def node(self, path, depth=0):
        role = re.search(r"'(.*)'", self.call(path, "org.a11y.atspi.Accessible.GetRoleName")) \
            or re.search(r"uint32 (\d+)", self.call(path, "org.a11y.atspi.Accessible.GetRole"))
        name = re.search(r"<(['\"])(.*)\1>", self.prop(path, "Accessible", "Name"))
        # The reply is "([uint32 A, B],)": the type word's digits are not a state word, so only
        # whole numbers count. Bit n of the two words is AT-SPI state n.
        words = [int(x) for x in re.findall(r"\b\d+\b", self.call(path, "org.a11y.atspi.Accessible.GetState"))]
        states = [i + 32 * w for w, s in enumerate(words) for i in range(32) if s >> i & 1]
        ifaces = sorted(i.rsplit(".", 1)[-1] for i in re.findall(r"'org\.a11y\.atspi\.([^']+)'",
                                                                 self.call(path, "org.a11y.atspi.Accessible.GetInterfaces")))
        return {"path": path, "depth": depth, "role": role.group(1) if role else "?",
                "name": name.group(2) if name else "", "states": states, "ifaces": ifaces}

    def children(self, path):
        return _REFS.findall(self.call(path, "org.a11y.atspi.Accessible.GetChildren"))

    def walk(self):
        """Every object of the app, depth-first, as `node` gives it."""
        out = []

        def go(path, depth):
            out.append(self.node(path, depth))
            for _, p in self.children(path):
                go(p, depth + 1)

        go(self.root, 0)
        return out

    def details(self, n):
        """What an object holds beyond its line: a Value's current, least and most; a Text's
        whole text and its caret offset."""
        extra = ""
        if "Value" in n["ifaces"]:
            v = [_number(self.prop(n["path"], "Value", k)) for k in ("CurrentValue", "MinimumValue", "MaximumValue")]
            extra += " value=" + "/".join("?" if x is None else f"{x:g}" for x in v)
        if "Text" in n["ifaces"]:
            count = _number(self.prop(n["path"], "Text", "CharacterCount"))
            reply = self.call(n["path"], "org.a11y.atspi.Text.GetText", "0", str(int(count or 0)))
            t = re.search(r"\((['\"])(.*)\1,\)", reply, re.S)
            caret = _number(self.prop(n["path"], "Text", "CaretOffset"))
            extra += f" text={json.dumps(t.group(2) if t else None)} caret={'?' if caret is None else int(caret)}"
        return extra

    def tree(self, details=False):
        """One line an object, depth-first: its role, name, state bits and interfaces (no extents:
        pictures judge layout), and with `details` its value and text."""
        return ["  " * n["depth"] + f"{n['role']} name={json.dumps(n['name'])} "
                f"states={','.join(map(str, n['states']))} ifaces={','.join(n['ifaces'])}"
                + (self.details(n) if details else "") for n in self.walk()]

    def find(self, name, role=None):
        for n in self.walk():
            if n["name"] == name and (role is None or n["role"] == str(role)):
                return n
        return None

    def events(self):
        return _Events(self)


def said(lines):
    """What the app had announced, in order, from an `_Events`' lines: without the marks that nobody hears
    (isolates, and the one by which the renderer says the same sentence again)."""
    return [re.sub(r"\\u200b|\\u206[89]|[\u200b\u2068\u2069]", "", text)
            for _, text in re.findall(r"Announcement \('', \d+, \d+, <(['\"])(.*?)\1>", "\n".join(lines))]


class Announced:
    """How often anything on the bus was announced while the block ran (`count`, once it is over): also of
    an app that starts in it, which `events` cannot follow."""

    def __enter__(self):
        self.count = None
        self.p = subprocess.Popen(["dbus-monitor", "--address", bus_address(), "interface='org.a11y.atspi.Event.Object',member='Announcement'"],
                                  stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        time.sleep(0.5)  # as in _Events
        return self

    def __exit__(self, *exc):
        time.sleep(0.5)
        self.p.terminate()
        self.count = self.p.communicate(timeout=5)[0].count("member=Announcement")


class _Events:
    """The app's signals on the accessibility bus while the block runs, as `gdbus monitor` prints
    them (one line each: the object's path, the signal, its arguments)."""

    def __init__(self, client):
        self.client, self.lines = client, []

    def __enter__(self):
        self.p = subprocess.Popen(["gdbus", "monitor", "--address", self.client.address, "--dest", self.client.dest],
                                  stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.t = threading.Thread(target=lambda: [self.lines.append(l.rstrip("\n")) for l in self.p.stdout], daemon=True)
        self.t.start()
        time.sleep(0.5)  # the monitor's match rule is in place before anything is done
        return self

    def __exit__(self, *exc):
        time.sleep(0.5)
        self.p.terminate()
        self.p.wait(5)
        self.t.join(2)
