"""Waits in the checks that run out, and say so (T419).

A wait that gave up and went on without a word hid a regression for a day: every check stayed green
and only the time moved (T410). So a check waits with one of these, unless what it waited for is
itself judged on the next line. A wait whose failure is always a fault raises instead
(`App.wait_sockets` in kitapp.py).

The line is `WAIT <name> <ms> ms: <why>`; a CI job's summary counts them, zero on main (docs/ci.md,
"A wait that runs out says so"). The control server's own is packages/canvas/node/control/waits.mjs.
"""
import time


def ran_out(name, seconds, why=""):
    """Says that the wait `name` (`<part>.<what>`) ran out after `seconds`."""
    print(f"WAIT {name} {round(seconds * 1000)} ms{f': {why}' if why else ''}", flush=True)


def wait_until(name, holds, timeout=10, every=0.02, why=""):
    """What `holds()` gave, once that is true. When `timeout` seconds have passed first it says so,
    and gives the last answer, a false one."""
    start = time.monotonic()
    while True:
        v = holds()
        if v:
            return v
        spent = time.monotonic() - start
        if spent >= timeout:
            ran_out(name, spent, why)
            return v
        time.sleep(every)


def at_rest(name, idle):
    """Waits with `idle()` (a call of the inspect interface's `idle`, its timeout in it) for the app
    to be at rest. When it is not in time, or the request fails, says so and gives False."""
    start = time.monotonic()
    try:
        idle()
        return True
    except Exception as e:
        ran_out(name, time.monotonic() - start, str(e) or repr(e))
        return False
