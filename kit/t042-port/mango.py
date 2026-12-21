"""T042, temporary (removed before landing): the extents over AT-SPI of the demo's fruit list,
its last rows and the window, to judge the row that lost SHOWING at the port. Run in a session
with an assistive client marked on (tests/lib/session.sh assistive on)."""
import os, re, sys, time
here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(here, "..", "tests", "lib"))
sys.path.insert(0, os.path.join(here, "..", "tests", "conformance"))
from demo_checks import _gdbus, light  # noqa: E402
from helpers import fresh_db  # noqa: E402
from kitapp import App  # noqa: E402
import subprocess  # noqa: E402

a = App(tab="basics", size="1000x760", db=fresh_db("mango.db"))
try:
    a.wait_first_frame()
    a.wait_sockets()
    light(a)
    a.inspect.idle(5)
    time.sleep(1.5)
    bus = subprocess.run(["gdbus", "call", "--session", "--dest", "org.a11y.Bus", "--object-path", "/org/a11y/bus",
                          "--method", "org.a11y.Bus.GetAddress"], capture_output=True, text=True, timeout=10)
    address = re.search(r"'([^']+)'", bus.stdout).group(1)
    refs = lambda s: re.findall(r"\('([^']+)', (?:objectpath )?'([^']+)'\)", s)
    app = None
    for dest, path in refs(_gdbus(address, "org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root", "org.a11y.atspi.Accessible.GetChildren")):
        owner = _gdbus(address, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus.GetConnectionUnixProcessID", dest)
        if int(re.search(r"uint32 (\d+)", owner).group(1)) == a.p.pid:
            app = (dest, path)

    def call(dest, path, m, *x):
        try:
            return _gdbus(address, dest, path, m, *x)
        except RuntimeError as e:
            return f"ERR {e}"

    def walk(dest, path, depth, parent_role):
        role = re.search(r"uint32 (\d+)", call(dest, path, "org.a11y.atspi.Accessible.GetRole"))
        role = role.group(1) if role else "?"
        name = re.search(r"<(['\"])(.*)\1>", call(dest, path, "org.freedesktop.DBus.Properties.Get", "org.a11y.atspi.Accessible", "Name"))
        name = name.group(2) if name else ""
        if role in ("23", "31") or parent_role == "31":
            for kind in ("0", "1"):  # screen, window
                print(f"{'  ' * depth}{role} {name!r} extents[{kind}]={call(dest, path, 'org.a11y.atspi.Component.GetExtents', kind)} "
                      f"state={call(dest, path, 'org.a11y.atspi.Accessible.GetState')}", flush=True)
        for d, p in refs(call(dest, path, "org.a11y.atspi.Accessible.GetChildren")):
            walk(d, p, depth + 1, role)

    walk(*app, 0, "")
finally:
    a.stop()
