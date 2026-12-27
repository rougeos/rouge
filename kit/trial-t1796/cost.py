#!/usr/bin/env python3
"""Trial (T1796): what one question to the settings portal costs an app: answered, late, not there."""
import os, signal, statistics, sys, tempfile, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "desktop/portal/test"))
import check as portal  # noqa: E402
from gi.repository import GLib  # noqa: E402

program = Path(sys.argv[1]).resolve()
front = next(p for p in portal.FRONT_ENDS if os.access(p, os.X_OK))


def question(bus, timeout=30000):
    start = time.monotonic()
    try:
        got = bus.call(portal.FRONT, portal.FRONT_SETTINGS, "ReadOne", GLib.Variant("(ss)", (portal.KEYBOARD, "shortcut-key")), timeout=timeout)[0]
    except GLib.Error as error:
        got = error.message.split(":")[1] if ":" in error.message else error.message
    return got, (time.monotonic() - start) * 1000


def say(what, got, ms):
    print(f"COST {what}: {ms:.1f} ms, {got}", flush=True)


for has_front in (True, False):
    with tempfile.TemporaryDirectory() as work:
        bus = portal.Bus(Path(work), program, front if has_front else None)
        try:
            if not has_front:
                say("no front end on the bus", *question(bus))
                continue
            say("cold: starts the front end and the program", *question(bus))
            times = sorted(question(bus)[1] for _ in range(50))
            print(f"COST warm, 50 asks: median {statistics.median(times):.2f} ms, worst {times[-1]:.2f} ms", flush=True)
            bus.stop()
            say("the program ended, started again by the ask", *question(bus))
            pid = bus.pid()
            os.kill(pid, signal.SIGSTOP)
            try:
                say("the program not answering, asked with 2 s to wait", *question(bus, 2000))
                say("the program not answering, D-Bus's own wait", *question(bus, -1))
            finally:
                os.kill(pid, signal.SIGCONT)
        finally:
            bus.close()
