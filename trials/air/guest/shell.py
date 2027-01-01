"""The desktop's own program (menu bar, dock) as a screen reader meets it, asked over the test
account's accessibility bus, after os/tests/system-menu-guest.py. Read only."""
import json
import re

from session import until


def said(names):
    """The names as a line may hold them: what follows "Wi-Fi" or "Bluetooth" is a network's or a
    device's name."""
    return sorted({re.sub(r"(Wi-Fi|Bluetooth)\b.*", r"\1", n, flags=re.S) for n in names if n})

SHELL = "/usr/lib/rouge/apps/shell"
ACCESSIBLE = "org.a11y.atspi.Accessible"


class Shell:
    def __init__(self, person):
        self.person = person
        got = self.call(person.env["DBUS_SESSION_BUS_ADDRESS"], "org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus", "GetAddress")
        self.address = got[0] if got else None
        found = self.address and until(self.find, 15, 1)
        if not found:
            raise LookupError("the desktop's program is not on the accessibility bus (`account open` turns it on before the session starts)")
        self.dest, self.root = found

    def call(self, address, dest, path, interface, member, *args):
        rc, out = self.person.run("busctl", f"--address={address}", "--json=short", "--timeout=5", "call", dest, path, interface, member, *args)
        try:
            return json.loads(out)["data"] if rc == 0 and out else None
        except ValueError:
            return None

    def find(self):
        apps = self.call(self.address, "org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root", ACCESSIBLE, "GetChildren")
        for dest, path in (apps or [[]])[0]:
            pid = self.call(self.address, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus",
                            "GetConnectionUnixProcessID", "s", dest)
            try:
                with open(f"/proc/{pid[0]}/cmdline") as f:
                    if SHELL in f.read().split("\0"):
                        return dest, path
            except (OSError, TypeError):
                continue
        return None

    def get(self, path, member, *args):
        got = self.call(self.address, self.dest, path, ACCESSIBLE, member, *args)
        return got[0] if got else None

    def name(self, path):
        got = self.call(self.address, self.dest, path, "org.freedesktop.DBus.Properties", "Get", "ss", ACCESSIBLE, "Name")
        return got[0]["data"] if got else ""

    def extents(self, path):
        """[x, y, width, height] in its surface."""
        got = self.call(self.address, self.dest, path, "org.a11y.atspi.Component", "GetExtents", "u", "1")
        return got[0] if got else None

    def focused(self, path):
        got = self.call(self.address, self.dest, path, ACCESSIBLE, "GetState")
        return bool(got and got[0][0] & (1 << 12))  # ATSPI_STATE_FOCUSED

    def walk(self, path, depth=0):
        yield path
        if depth < 12:
            for _, child in self.get(path, "GetChildren") or []:
                yield from self.walk(child, depth + 1)

    def surfaces(self):
        """[(surface, [(name, path)])] of each of its surfaces that shows."""
        return [(s, [(self.name(p), p) for p in self.walk(s)]) for _, s in self.get(self.root, "GetChildren") or []]
