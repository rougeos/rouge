"""T042, temporary (removed before landing): every object that is visible but not showing over
AT-SPI at this pin, with its extents and the window's, to judge whether it is out of view."""
import os, re, sys, time
here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(here, "..", "tests", "lib"))
sys.path.insert(0, os.path.join(here, "..", "packages", "components", "test"))
from atspi import Client  # noqa: E402
from kitapp import App  # noqa: E402
from behaviour import click, typed  # noqa: E402

def report(bundle, size, typing):
    a = App(bundle=os.path.join(here, "..", "packages", "components", "test", "app", "dist", bundle), size=size)
    try:
        a.wait_first_frame(); a.wait_sockets(); a.inspect.idle(5)
        if typing:
            click(a, "field"); typed("Hello"); a.inspect.idle(5)
        c = Client(a.p.pid); time.sleep(1.0)
        ext = lambda p: re.sub(r"[()\s]", "", c.call(p, "org.a11y.atspi.Component.GetExtents", "1"))
        nodes = c.walk()
        win = next(n for n in nodes if n["role"] == "23")
        print(f"{bundle}: window {ext(win['path'])}", flush=True)
        for n in nodes:
            if 30 in n["states"] and 25 not in n["states"]:
                print(f"  {n['role']} {n['name']!r} {ext(n['path'])}", flush=True)
    finally:
        a.stop()

report("app.mjs", "720x960", True)
report("tables.mjs", "900x620", False)
