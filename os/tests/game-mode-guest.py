#!/usr/bin/env python3
"""Game mode, the base's half (T1955), inside the test machine; run by
integrity.py's G3, which records G28.

    game-mode-guest.py check USER   everything but the desktop's death
    game-mode-guest.py arm USER     start a game mode and leave it running
    game-mode-guest.py after USER   the compositor has been killed since

As root, with USER's graphical session up. A "game" is a sleeping process in a
scope of app.slice, as a Flatpak app's is. Prints one line of JSON:
{"checks": {name: bool}, "seen": {...}}.
"""
import json
import os
import pwd
import subprocess
import sys
import time
import traceback

USER = pwd.getpwnam(sys.argv[2])
AS_USER = [
    "setpriv", f"--reuid={USER.pw_uid}", f"--regid={USER.pw_gid}", "--init-groups", "--",
    "env", "-i", "PATH=/usr/bin:/bin", f"HOME={USER.pw_dir}",
    f"XDG_RUNTIME_DIR=/run/user/{USER.pw_uid}",
    f"DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{USER.pw_uid}/bus",
]
MANAGER = f"/sys/fs/cgroup/user.slice/user-{USER.pw_uid}.slice/user@{USER.pw_uid}.service"
NOTE = "/var/lib/rouge/machine/update/game.json"
A, B = "app-g28-a.scope", "app-g28-b.scope"
CHECKS, SEEN = {}, {}


def sh(cmd, timeout=90):
    r = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=timeout)
    return r.returncode, r.stdout.decode(errors="replace").strip()


def ctl(*args):
    return sh([*AS_USER, "systemctl", "--user", *args])


def mode(app):
    return sh(["systemd-escape", "--template=rouge-game@.service", app])[1]


def read(path):
    try:
        with open(path) as f:
            return f.read().strip()
    except OSError:
        return None


def state():
    def group(app):
        return f"{MANAGER}/app.slice/{app}"
    _, locks = sh(["systemd-inhibit", "--list", "--no-legend"])
    units = os.listdir(f"{MANAGER}/session.slice")
    return {"a": read(group(A) + "/cpu.weight"), "b": read(group(B) + "/cpu.weight"),
            "background": read(f"{MANAGER}/background.slice/cpu.weight"),
            "idle": read(f"{MANAGER}/background.slice/cpu.idle"),
            "locks": sum("Game mode" in line for line in locks.splitlines()),
            "units": sorted(u for u in units if u.startswith("rouge-game@"))}


def active(app, st, other):
    """Game mode is in force for `app` alone."""
    one, two = ("a", "b") if app == A else ("b", "a")
    return st[one] == "900" and st[two] != "900" and st["idle"] == "1" and st["locks"] == 1 and st["units"] == [other]


def back(st):
    """Nothing of it is left, and background.slice has its file's 30 again."""
    return (st["a"] != "900" and st["b"] != "900" and st["background"] == "30" and st["idle"] == "0"
            and st["locks"] == 0 and not st["units"])


def settled(good, seconds=30):
    end = time.time() + seconds
    while True:
        st = state()
        if good(st) or time.time() > end:
            return st
        time.sleep(0.5)


def check(name, ok, seen):
    CHECKS[name] = bool(ok)
    SEEN[name] = seen


def game(app):
    """A game that runs: a scope made from inside the person's manager."""
    sh([*AS_USER, "systemd-run", "--user", "--quiet", "--collect", f"--unit={app[:-6]}-start",
        "systemd-run", "--user", "--scope", "--quiet", "--slice=app.slice", f"--unit={app}", "sleep", "600"])
    end = time.time() + 20
    while time.time() < end and read(f"{MANAGER}/app.slice/{app}/cgroup.events") is None:
        time.sleep(0.2)


def start(app):
    return ctl("start", mode(app))


def arm():
    sh([*AS_USER, "systemd-run", "--user", "--quiet", "--slice=background.slice", "--unit=g28-background", "sleep", "900"])
    game(A)


def checks():
    arm()
    game(B)
    check("before: background.slice has its own file's share", back(st := settled(back)), st)
    r = start(A)
    st = settled(lambda s: active(A, s, mode(A)))
    check("a game's unit gets the weight, the rest goes idle, no idle sleep", r[0] == 0 and active(A, st, mode(A)), [r, st])
    r = start(B)
    st = settled(lambda s: active(B, s, mode(B)))
    check("a second game's mode ends the first", r[0] == 0 and active(B, st, mode(B)), [r, st])
    updates()
    ctl("stop", mode(B))
    check("given back when the unit is stopped", back(st := settled(back)), st)
    for name, args in (("the whole unit is killed", ["--signal=KILL"]),
                       ("its program is killed", ["--signal=KILL", "--kill-whom=main"])):
        r = start(A)
        ctl("kill", *args, mode(A))
        check(f"given back when {name}", r[0] == 0 and back(st := settled(back)), [r, st])
    r = start(A)
    ctl("stop", A)
    check("given back when the game ends", r[0] == 0 and back(st := settled(back)), [r, st])
    for unit in ("session.slice", "app-g28-gone.scope"):
        r = start(unit)
        st = settled(back)
        check(f"refused, nothing set: {unit}", r[0] != 0 and back(st), [r, st])


def updates():
    """The timer's run beside a game. Without a network, so that nothing is
    downloaded: a run that goes on to prepare says it cannot reach the update."""
    def auto():
        return sh(["unshare", "--net", "rouge-update", "--auto"], timeout=240)
    r = auto()
    check("an update is put off for a game, and since when is written",
          r[0] == 0 and "a game is in front" in r[1] and '"since"' in (read(NOTE) or ""), [r, read(NOTE)])
    since = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(time.time() - 25 * 3600))
    with open(NOTE, "w") as f:
        json.dump({"since": since}, f)
    r = auto()
    check("put off for 24 hours, it prepares beside the game",
          "a game is in front" not in r[1] and "Cannot reach the update" in r[1], r)
    os.unlink(NOTE)


def main():
    step = sys.argv[1]
    try:
        if step == "check":
            checks()
        elif step == "arm":
            arm()
            r = start(A)
            st = settled(lambda s: active(A, s, mode(A)))
            check("a game mode runs before the compositor is killed", r[0] == 0 and active(A, st, mode(A)), [r, st])
        else:
            check("given back when the desktop dies", back(st := settled(back)), st)
    except Exception:  # noqa: BLE001
        check("the harness", False, traceback.format_exc()[-2000:])
    if step != "arm":
        ctl("stop", A, B, "g28-background.service")
    print(json.dumps({"checks": CHECKS, "seen": SEEN}))


if __name__ == "__main__":
    main()
