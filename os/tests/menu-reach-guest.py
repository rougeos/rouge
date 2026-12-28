#!/usr/bin/env python3
"""Integrity G36 (task T2367): only the desktop reaches an app's menu.

Run as root in the TEST image, with a person signed in and the test repository of flatpak-repo.sh (with "wayland")
added for them as rouge-test:

    menu-reach-guest.py USER       prints one line of JSON: the checks, and what was seen

One sandboxed app holds two connections to the session's bus, as ours will: one under its own name, and one with no
name, where its menu is. Each is dbus-test-tool, which answers every call, so any answer means that the call arrived.
It also sends the menu's change signal. Another sandboxed app and the desktop, played here by the person's own
program, then make the same calls. The registrar under which menus are registered is the desktop's too: no desktop of
ours takes it yet, so this test does.
"""
import json
import os
import pwd
import re
import shutil
import subprocess
import sys
import time

A = "org.rouge.Test.Ceil.NoDirs"  # asks for nothing, so no question holds its start
B = "org.rouge.Test.Ceil.None"
NAMESAKE = "com.canonical.AppMenu"  # an app whose id the registrar's name begins with
REGISTRAR = "com.canonical.AppMenu.Registrar"
MENU = ("/org/rouge/Test/Menu", "com.canonical.dbusmenu")
BUS = ("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus")
CEILING = "/usr/share/rouge/flatpak"
WORK = "/run/g36"
me = pwd.getpwnam(sys.argv[1])
RUN = f"/run/user/{me.pw_uid}"
AS = ["setpriv", f"--reuid={me.pw_uid}", f"--regid={me.pw_gid}", "--init-groups", "--", "env", "-i", "PATH=/usr/bin:/bin",
      f"HOME={me.pw_dir}", f"XDG_RUNTIME_DIR={RUN}", f"DBUS_SESSION_BUS_ADDRESS=unix:path={RUN}/bus"]
# A service of the person's manager, with the environment that a session gives.
UNIT = AS + ["systemd-run", "--user", "--quiet", "--collect", "--expand-environment=no"]
checks, seen = {}, {}

# The app with the menu.
SERVE = r"""
dbus-test-tool echo --session --name="$FLATPAK_ID" &
dbus-test-tool echo --session &
while :; do
  gdbus emit --session --object-path /org/rouge/Test/Menu --signal com.canonical.dbusmenu.LayoutUpdated 'uint32 7' 'int32 0'
  sleep 1
done
"""
# The other app. $1 the first one's name, $2 its connection with no name, $3 the highest connection number there is.
OTHER = r"""
bus() { busctl --user --timeout="$t" -- "$@"; }
t=5
menu() { bus call "$1" /org/rouge/Test/Menu com.canonical.dbusmenu "${@:2}" >/dev/null 2>&1; }
dbus=(org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus)
bus call "${dbus[@]}" GetId >/dev/null 2>&1 && echo bus=answers
for d in "$1" "$2"; do
  menu "$d" GetLayout iias 0 -1 0 && echo "read=$d"
  menu "$d" Event isvu 0 clicked i 0 0 && echo "pressed=$d"
done
names=$(bus call "${dbus[@]}" ListNames 2>&1)
for d in "$1" "$2"; do case "$names" in *"\"$d\""*) echo "listed=$d";; esac; done
t=2
for ((i = 0; i <= $3; i++)); do menu ":1.$i" GetLayout iias 0 -1 0 && echo "swept=:1.$i"; done
[ -z "$(t=5; bus wait /org/rouge/Test/Menu com.canonical.dbusmenu LayoutUpdated 2>/dev/null)" ] || echo signal=received
echo end=reached
"""
# Both apps ask for the registrar's name while nobody has it; its own id is the request that must succeed.
OWN = r"""
for n in "$1" "$FLATPAK_ID"; do
  r=$(busctl --user --timeout=5 call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus RequestName su "$n" 4 2>&1)
  echo "$n=${r//$'\n'/ }"
done
"""


def run(cmd, timeout=60):
    p = subprocess.run(cmd, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout)
    return p.returncode, (p.stdout + p.stderr).strip()


def own(*cmd, timeout=60):
    return run(AS + list(cmd), timeout)


def until(what, seconds):
    end = time.monotonic() + seconds
    while not (got := what()) and time.monotonic() < end:
        time.sleep(0.2)
    return got


def bus(*cmd):
    return own("busctl", "--user", "--timeout=5", "--", *cmd)


def names():
    return re.findall(r'"([^"]+)"', bus("call", *BUS, "ListNames")[1])


def number_of(method, name):
    got = re.fullmatch(r"u (\d+)", bus("call", *BUS, method, "s", name)[1])
    return int(got[1]) if got else None


def owner(name):
    got = re.fullmatch(r's "(:[\d.]+)"', bus("call", *BUS, "GetNameOwner", "s", name)[1])
    return got[1] if got else None


def flatpak(app, script, *args, options=()):
    """A start of `app` by the person, running `script`; what it printed, a line each."""
    rc, out = run(UNIT + ["--wait", "--pipe", "--", "flatpak", "run", *options, "--command=bash", app, "-c", script,
                          "bash", *args], timeout=900)
    return out.splitlines()


def unnamed():
    """The first app's connection with no name: the one of its bus peer's process that stays and owns nothing."""
    named = owner(A)
    pid = named and number_of("GetConnectionUnixProcessID", named)

    def theirs():
        return {n for n in names() if n.startswith(":") and n != named and number_of("GetConnectionUnixProcessID", n) == pid}
    if not pid:
        return None, None
    first = theirs()
    time.sleep(2)
    stayed = first & theirs()
    return named, stayed.pop() if len(stayed) == 1 else None


def attempts(when, options=()):
    top = max(int(n.split(".")[1]) for n in names() if re.fullmatch(r":1\.\d+", n))
    got = seen[when] = flatpak(B, OTHER, A, seen["unnamed"], str(top), options=options)
    return got


def refused(got):
    return "bus=answers" in got and "end=reached" in got and not [
        line for line in got if line.startswith(("read=", "pressed=", "listed=", "swept=", "signal="))]


def desktops_way():
    second = seen["unnamed"]
    checks["the desktop reads and presses the menu"] = all(
        bus("call", d, *MENU, *call)[0] == 0
        for d in (A, second) for call in (("GetLayout", "iias", "0", "-1", "0"), ("Event", "isvu", "0", "clicked", "i", "0", "0")))
    said = own("busctl", "--user", "--timeout=5", "wait", *MENU, "LayoutUpdated")[1]
    seen["heard"] = said
    # busctl prints a signal's signature and its values: the number 7 and the parent 0 that SERVE sends.
    checks["the desktop hears the menu's changes"] = "ui 7 0" in said.splitlines()
    creds = bus("call", *BUS, "GetConnectionCredentials", "s", second)[1]
    seen["credentials"] = creds
    checks["the bus gives the desktop a handle of the peer's process"] = '"ProcessFD" h ' in creds
    pid = re.search(r'"ProcessID" u (\d+)', creds)
    info = own("cat", f"/proc/{pid[1]}/root/.flatpak-info")[1] if pid else ""
    seen["info"] = info
    ident = re.search(r"^instance-id=(\d+)$", info, re.M)
    rc, ps = run(UNIT + ["--wait", "--pipe", "--", "flatpak", "ps", "--columns=instance,application"])
    seen["instances"] = ps
    checks["the peer's process says which app and which instance it is"] = (
        f"name={A}" in info.splitlines() and ident is not None and [ident[1], A] in [line.split() for line in ps.splitlines()])


def registrar():
    checks["nobody has the registrar's name before the desktop"] = owner(REGISTRAR) is None
    mine = seen["asks, other app"] = flatpak(B, OWN, REGISTRAR)
    namesake = seen["asks, namesake"] = flatpak(NAMESAKE, OWN, REGISTRAR)
    checks["no app takes the registrar's name"] = (
        f"{B}=u 1" in mine and all(any(line.startswith(f"{REGISTRAR}=") and "=u " not in line for line in got)
                                   for got in (mine, namesake))
        and owner(REGISTRAR) is None)
    run(UNIT + ["--unit=g36-registrar", "--", "dbus-test-tool", "echo", "--session", f"--name={REGISTRAR}"])
    desktop = until(lambda: owner(REGISTRAR), 10)
    # It asks to own the name: the ceiling leaves it the permission to talk, which registering needs.
    got = seen["registers"] = flatpak(B, r'busctl --user --timeout=5 call "$1" /com/canonical/AppMenu/Registrar '
                                      r'com.canonical.AppMenu.Registrar RegisterWindow uo 1 /menu && echo registered; '
                                      r'busctl --user --timeout=5 call org.freedesktop.DBus /org/freedesktop/DBus '
                                      r'org.freedesktop.DBus RequestName su "$1" 6 2>&1', REGISTRAR,
                                      options=(f"--own-name={REGISTRAR}",))
    checks["an app registers with the desktop and cannot take its place"] = (
        desktop is not None and "registered" in got and not any(line.startswith("u ") for line in got)
        and owner(REGISTRAR) == desktop)


def whole_bus():
    """The same start and calls under a ceiling of this test's own that opens the boundary."""
    shutil.rmtree(f"{WORK}/ceiling", ignore_errors=True)
    # Without the image's own apps, 1.5 GB of them (T515), whose folder stays, empty.
    shutil.copytree(CEILING, f"{WORK}/ceiling", ignore=lambda folder, names: ["core"] if folder == CEILING else [])
    os.mkdir(f"{WORK}/ceiling/core")
    os.chmod(f"{WORK}/ceiling/core", 0o755)
    with open(f"{WORK}/ceiling/ceiling", "a") as f:
        f.write("socket session-bus\n")
    os.chmod(f"{WORK}/ceiling/ceiling", 0o644)
    mounted = run(["mount", "--bind", f"{WORK}/ceiling", CEILING])[0] == 0
    try:
        got = attempts("with the whole bus", options=("--socket=session-bus",))
    finally:
        if mounted:
            run(["umount", CEILING])
    second = seen["unnamed"]
    checks["with the boundary open the same calls are answered"] = mounted and all(
        line in got for line in [f"{how}={d}" for how in ("read", "pressed", "listed") for d in (A, second)]
        + [f"swept={second}", "signal=received"])


def judge():
    rc, out = run(UNIT + ["--wait", "--pipe", "--", "flatpak", "install", "--user", "-y", "--noninteractive",
                          "rouge-test", A, B, NAMESAKE], timeout=900)
    seen["install"] = out[-1500:]
    run(UNIT + ["--unit=g36-menu", "--", "flatpak", "run", "--command=bash", A, "-c", SERVE])
    named, second = until(lambda: (got := unnamed())[1] and got, 60) or (None, None)
    seen["unnamed"], seen["named"] = second, named
    checks["the app with the menu runs, on two connections"] = rc == 0 and second is not None
    if second is None:
        return
    desktops_way()
    checks["another app reaches the menu by neither name nor number"] = refused(attempts("another app"))
    checks["nor when it is started asking for the whole bus"] = refused(
        attempts("asking for the whole bus", options=("--socket=session-bus",)))
    whole_bus()
    registrar()


def main():
    os.makedirs(WORK, exist_ok=True)
    os.chmod(WORK, 0o755)
    try:
        judge()
    except Exception as e:  # noqa: BLE001
        checks["harness"] = False
        seen["failed"] = f"{type(e).__name__}: {e}"
    finally:
        own("flatpak", "kill", A)
        own("systemctl", "--user", "stop", "g36-menu.service", "g36-registrar.service")
    print(json.dumps({"checks": checks, "seen": seen}))


if __name__ == "__main__":
    main()
