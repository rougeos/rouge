#!/usr/bin/env python3
"""Guest side of G8's step on the session (T1032): Files, which runs without a window,
follows the graphical session while the compositor ends and comes back.

Run as the signed-in user, with the session's bus:

    follows-session-guest.py WINDOWS.py       prints one line of JSON

WINDOWS.py is G7's reader of the control socket's windows. The compositor's
start limit (three starts in 180 s, after which the session ends) is lifted by
the caller, for this step only. The step waits for the session to be in front
with its compositor up, and ends once it is so again, with Files as installed,
so that it can stand before or after any other. First the unit as installed: the compositor is
killed four times, Files stops and comes back each time by the session's
target and not as after a crash, and a launch then opens its window. Then one
kill with a copy of the unit that lacks its two lines, After= and PartOf= the
session's target, and without the same two that the base gives every app
(T2231), which must not read the same: so the step can see a fault.
That last kill is made with a window open: the app, which nothing then stops,
ends by itself, and the caller reads how in the journal (T1522).
From kit's trial of the unit (T574).
"""
import json
import os
import pwd
import signal
import subprocess
import sys
import time

APP, TARGET = "app-com.rougeos.Files.service", "graphical-session.target"
# The system unit that runs the compositor of the person this runs as.
COMP = f"rouge-session@{pwd.getpwuid(os.getuid()).pw_name}.service"
LINES = (f"After={TARGET}", f"PartOf={TARGET}")
COPY = f"{os.environ['XDG_RUNTIME_DIR']}/systemd/user/{APP}"
# The base's lines for every app's service, and what stands in their place.
BASE = "app-.service.d/50-rouge.conf"
BASE_COPY = f"{os.environ['XDG_RUNTIME_DIR']}/systemd/user/{BASE}"


def run(*cmd, timeout=60):
    p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    return p.returncode, (p.stdout + p.stderr).strip()


def show(unit, *names):
    out = run("systemctl", "--user", "show", *(f"-p{n}" for n in names), unit)[1]
    return dict(line.split("=", 1) for line in out.splitlines() if "=" in line)


def pid(unit):
    """The unit's main process while it is active, else 0."""
    s = show(unit, "ActiveState", "MainPID")
    if unit == COMP:
        out = run("systemctl", "show", "-pActiveState", "-pMainPID", unit)[1]
        s = dict(line.split("=", 1) for line in out.splitlines() if "=" in line)
    return int(s.get("MainPID") or 0) if s.get("ActiveState") == "active" else 0


def wait(what, seconds, step=0.02):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        got = what()
        if got:
            return got
        time.sleep(step)
    return None


def kill():
    """The compositor killed once: when Files' process was no longer the
    unit's, whether both came back, and how often the manager restarted Files
    by its own rule (a crash), which the target's stop and start is not."""
    comp, app, t = pid(COMP), pid(APP), time.monotonic()
    os.kill(comp, signal.SIGKILL)
    stopped = wait(lambda: pid(APP) != app, 5)
    stopped_s = round(time.monotonic() - t, 2) if stopped else None
    up = wait(lambda: pid(COMP) not in (0, comp) and show(TARGET, "ActiveState").get("ActiveState") == "active", 30)
    back = wait(lambda: pid(APP) not in (0, app), 15)
    n = show(APP, "NRestarts").get("NRestarts")
    return {"followed": bool(app and stopped and up and back) and n == "0", "stopped_s": stopped_s,
            "compositor": bool(up), "app": bool(back), "restarts": n, "s": round(time.monotonic() - t, 2)}


def in_front(seconds):
    """The person's session is the one on the screen, the compositor is up and
    the session's target is reached: a step before this one may have gone to
    the console and back."""
    def is_it():
        session = run("loginctl", "show-user", str(os.getuid()), "-P", "Display")[1]
        return (bool(session) and run("loginctl", "show-session", session, "-P", "Active")[1] == "yes" and pid(COMP) != 0
                and show(TARGET, "ActiveState").get("ActiveState") == "active")
    return bool(wait(is_it, seconds, 0.2))


def windows(reader):
    _, out = run("python3", reader, "checked")
    try:
        return [w for w in json.loads(out.splitlines()[-1])["windows"] if w.get("app_id") == "com.rougeos.Files"]
    except (ValueError, IndexError, KeyError, TypeError):
        return []


def main(reader):
    res = {}
    try:
        res["in front before"] = in_front(30)
        res["start"] = run("systemctl", "--user", "start", APP)
        t = time.monotonic()
        res["kills"] = [kill() for _ in range(4)]
        res["took_s"] = round(time.monotonic() - t, 1)
        t = time.monotonic()
        res["launch"] = run("busctl", "--user", "--timeout=25", "call", "com.rougeos.Files", "/com/rougeos/Files",
                            "org.freedesktop.Application", "Activate", "a{sv}", "0")
        res["window"] = bool(wait(lambda: windows(reader), 30, 0.5))
        res["window_s"] = round(time.monotonic() - t, 1)

        text = open(f"/usr/lib/systemd/user/{APP}").read().split("\n")
        res["lines"] = [line for line in LINES if line in text]
        base = open(f"/usr/lib/systemd/user/{BASE}").read().split("\n")
        res["base lines"] = [line for line in LINES if line in base]
        for path, lines in ((COPY, text), (BASE_COPY, base)):
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w") as f:
                f.write("\n".join(line for line in lines if line not in LINES))
        run("systemctl", "--user", "daemon-reload")
        run("systemctl", "--user", "restart", APP)
        now = show(APP, "FragmentPath", "After", "PartOf")
        res["copy in use"] = (now.get("FragmentPath") == COPY and TARGET not in (now.get("After", "") + " " + now.get("PartOf", "")).split()
                              and bool(wait(lambda: pid(APP), 15)))
        run("busctl", "--user", "--timeout=25", "call", "com.rougeos.Files", "/com/rougeos/Files",
            "org.freedesktop.Application", "Activate", "a{sv}", "0")
        res["ending"] = {"window": bool(wait(lambda: windows(reader), 30, 0.5)), "pid": pid(APP),
                         "invocation": show(APP, "InvocationID").get("InvocationID", "")}
        res["without"] = kill()
    except Exception as e:  # noqa: BLE001
        res["failed"] = f"{type(e).__name__}: {e}"
    finally:
        for path in (COPY, BASE_COPY):
            if os.path.exists(path):
                os.unlink(path)
        run("systemctl", "--user", "daemon-reload")
        run("systemctl", "--user", "restart", APP)
        res["in front after"] = in_front(30) and bool(wait(lambda: pid(APP), 15))
    print(json.dumps(res))


if __name__ == "__main__":
    main(sys.argv[1])
