#!/usr/bin/env python3
"""Guest side of G21, what our compositor offers a program and an app in a sandbox, held against
os/tests/offered-globals (tasks T611, T699; os/docs/apps.md). Runs as root in the signed-in user's
session, with no window open. Standard library only.

    offered-guest.py USER APP     APP is the tests' Flatpak app (flatpak-repo.sh)

In the same folder: offered-globals and offered_globals.py, compositor-guest.py (whose client of the
compositor it runs) and now-playing-guest.py (which lends this machine's Python to the sandbox).

Prints one JSON object on its last line: {"checks": {name: true or false}, "seen": {...}}.
"""
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
CONTEXTS = "wp_security_context_manager_v1"
NEVER = "inherit-wayland-socket"

# The windows the compositor has, {title: what their sandbox said, null for none}.
WINDOWS = r'''
import glob, json, os, socket
s = socket.socket(socket.AF_UNIX); s.settimeout(10)
s.connect(sorted(glob.glob(os.environ["XDG_RUNTIME_DIR"] + "/wayland-*.control"))[0])
s.sendall(b'{"cmd":"windows"}\n')
d = b""
while not d.endswith(b"\n"): d += s.recv(65536) or b"\n"
print(json.dumps({w["title"]: w["sandbox"] for w in json.loads(d)["windows"]}))
'''

# Starts `flatpak run` with two connections to the compositor left open for it: one named in
# WAYLAND_SOCKET, one not, which is the control that an open descriptor is seen inside.
HAND = r'''
import json, os, socket, sys
path = os.environ["WAYLAND_DISPLAY"]
if not path.startswith("/"): path = os.path.join(os.environ["XDG_RUNTIME_DIR"], path)
held = [socket.socket(socket.AF_UNIX), socket.socket(socket.AF_UNIX)]
for s in held:
    s.connect(path)
    s.set_inheritable(True)
print(json.dumps([os.fstat(s.fileno()).st_ino for s in held]), flush=True)
os.environ["WAYLAND_SOCKET"] = str(held[0].fileno())
os.execvp("flatpak", ["flatpak", "run", *sys.argv[1:]])
'''

# Inside the app: the inodes of what it has open, and WAYLAND_SOCKET.
OPEN = r'''
import json, os
got = []
for n in range(3, 1024):
    try: got.append(os.fstat(n).st_ino)
    except OSError: pass
print(json.dumps({"open": got, "WAYLAND_SOCKET": os.environ.get("WAYLAND_SOCKET")}))
'''

# Inside the app: asks the Flatpak portal for a sandbox of its own (--sandbox, flag 4) with the
# display (sandbox flag 1), given one folder, with the Python in it, to write to. busctl, as
# SPAWN in flatpak-guest.py, where the reason stands.
SPAWN = r'''
ay() { local s=$1 i; printf '%d' $((${#s} + 1)); for ((i = 0; i < ${#s}; i++)); do printf ' %d' "'${s:i:1}"; done; printf ' 0'; }
busctl --user call org.freedesktop.portal.Flatpak /org/freedesktop/portal/Flatpak org.freedesktop.portal.Flatpak Spawn \
  'ayaaya{uh}a{ss}ua{sv}' $(ay /) 3 $(ay bash) $(ay -c) $(ay "$1") 0 0 4 \
  2 sandbox-flags u 1 sandbox-expose as 1 g21
'''
INSIDE_SUB = ('export LD_LIBRARY_PATH={lent}/so PYTHONHOME={lent}; p="{lent}/bin/python3 -S -B {lent}/wayland.py"; '
              '$p list > {lent}/list 2> {lent}/said; $p window g21-sub g21-sub 40 >> {lent}/said 2>&1')
# The portal says of each `flatpak run` it starts why it stopped only when it is verbose.
VERBOSE = "/run/systemd/user/flatpak-portal.service.d"


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, file))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)  # they read the same two arguments
    return module


def last_json(out):
    try:
        return json.loads(out.strip().splitlines()[-1])
    except (ValueError, IndexError):
        return None


def main(user, app):
    sys.path.insert(0, HERE)
    import offered_globals
    lent = load("lent", "now-playing-guest.py")
    client = load("compositor", "compositor-guest.py").CLIENT
    checks, seen = {}, {}
    window, granted, overridden = None, None, False
    sandbox = os.path.join(lent.HOME, "apps", app, "sandbox")

    def run(command, timeout=60):
        r = subprocess.run(command, capture_output=True, text=True, timeout=timeout)
        return r.stdout + ("" if r.returncode == 0 else f"\n[{r.returncode}] {r.stderr[-600:]}")

    def windows_with(title):
        end = time.monotonic() + 15
        while True:
            out = run([*lent.AS_USER, "python3", "-I", "-c", WINDOWS])
            got = last_json(out)
            if (got and title in got) or time.monotonic() >= end:
                seen[f"windows, waiting for {title}"] = got or out[-600:]
                return got or {}
            time.sleep(0.3)

    def held_against(name, found, kind):
        """The check that a client finds the list's part for its kind."""
        differ = offered_globals.differences(listed, found, kind) if found else [f"no registry read: {found}"]
        seen[f"{name}: differences from the list"] = differ
        checks[f"{name} finds the list's names for it, at no higher version"] = differ == []

    def known(title, got):
        said = got.get(title) or {}
        return said.get("engine") == "org.flatpak" and said.get("app") == app and bool(said.get("instance"))

    try:
        with open(os.path.join(HERE, "offered-globals")) as f:
            listed = offered_globals.parse(f.read())
        if os.path.exists(lent.GRANT):
            with open(lent.GRANT) as f:
                granted = f.read()
        lent.make_python()
        for name, text in (("wayland.py", client), ("open.py", OPEN)):
            with open(f"{lent.WORK}/{name}", "w") as f:
                f.write(text)
            os.chmod(f"{lent.WORK}/{name}", 0o644)
        python = [*lent.THERE, f"{lent.WORK}/wayland.py"]
        # systemd-run would expand SPAWN's ${...} itself, and the portal would get empty words.
        in_app = [*lent.IN_MANAGER, "--expand-environment=no", *lent.in_app()[len(lent.IN_MANAGER):-2], "--command=bash", app]

        program = last_json(run([*lent.IN_MANAGER, "--", "python3", "-I", f"{lent.WORK}/wayland.py", "list"], 90))
        flatpak = last_json(run([*in_app, *python, "list"], 90))
        seen["offered to a program"], seen["offered to a Flatpak app"] = program, flatpak
        held_against("a program of the person's", program, "program")
        held_against("a Flatpak app", flatpak, "app")
        checks["the compositor offers the security context: without it Flatpak gives an app the ordinary socket "
               "and says nothing"] = CONTEXTS in (program or {})

        window = subprocess.Popen([*in_app, *python, "window", "g21-app", "g21-app"], stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        checks["a Flatpak app's window is known as its sandbox's, with the app's id"] = known("g21-app", windows_with("g21-app"))
        app_instance = (seen["windows, waiting for g21-app"] or {}).get("g21-app") or {}

        # The sub-sandbox sees no file of the app's but what is exposed to it.
        given = f"{sandbox}/g21"
        shutil.rmtree(given, ignore_errors=True)
        shutil.copytree(lent.WORK, given)
        subprocess.run(["chown", "-R", f"{lent.UID}:{lent.USER.pw_gid}", sandbox], check=True, timeout=60)
        os.makedirs(VERBOSE, exist_ok=True)
        with open(f"{VERBOSE}/g21-verbose.conf", "w") as f:
            f.write("[Service]\nExecStart=\nExecStart=/usr/libexec/flatpak-portal --verbose\n")
        for args in (["daemon-reload"], ["stop", "flatpak-portal.service"]):
            run([*lent.AS_USER, "systemctl", "--user", *args])
        since = time.time()
        seen["the portal's answer"] = run([*in_app, "-c", SPAWN, "-", INSIDE_SUB.format(lent=given)], 90)[-600:]
        got = windows_with("g21-sub")
        sub = None
        for name in ("list", "said"):
            try:
                with open(f"{given}/{name}") as f:
                    text = f.read()
            except OSError as e:
                text = str(e)
            if name == "list":
                sub = last_json(text)
            seen[f"the sub-sandbox, {name}"] = sub if name == "list" else text[-600:]
        held_against("the portal's sub-sandbox", sub, "app")
        if sub is None or "g21-sub" not in got:
            # Without it a failure says nothing of its cause.
            seen["the journal of the portal and its starts"] = run(
                ["journalctl", "--no-pager", "-o", "cat", f"--since=@{since:.0f}", f"_UID={lent.UID}", "-n", "150"])[-7000:]
        checks["the sub-sandbox's window is known with the app's id and an instance of its own"] = (
            known("g21-sub", got) and got["g21-sub"]["instance"] != app_instance.get("instance"))

        def handed(title, *asks):
            text = run([*lent.IN_MANAGER, "--", "python3", "-I", "-c", HAND, f"--filesystem={lent.WORK}:ro", *asks,
                        "--command=bash", app, *lent.THERE, f"{lent.WORK}/open.py"], 90)
            lines = text.strip().splitlines()
            seen[title] = lines or text
            inodes, inside = json.loads(lines[0]), json.loads(lines[-1])
            checks[f"{title} does not give an app the socket {NEVER}"] = (
                inodes[1] in inside["open"] and inodes[0] not in inside["open"] and inside["WAYLAND_SOCKET"] is None)

        handed("flatpak run --socket", f"--socket={NEVER}")
        # In the person's manager, as the starts are: its environment says where their Flatpak files are.
        seen["the override"] = run([*lent.IN_MANAGER, "--", "flatpak", "override", "--user", f"--socket={NEVER}", app])
        overridden = True
        written = run([*lent.IN_MANAGER, "--", "flatpak", "override", "--user", "--show", app])
        checks["the override that is tried was written"] = NEVER in written
        handed("an override")
    except Exception:  # noqa: BLE001
        checks["it ran to its end"] = False
        seen["stopped"] = traceback.format_exc()[-1500:]
    if overridden:
        run([*lent.IN_MANAGER, "--", "flatpak", "override", "--user", "--reset", app])
    run([*lent.AS_USER, "flatpak", "kill", app])
    if window:
        window.stdin.close()
        try:
            window.wait(20)
        except subprocess.TimeoutExpired:
            window.kill()
        seen["what the window's program said"] = window.stdout.read()[-600:]
    shutil.rmtree(f"{sandbox}/g21", ignore_errors=True)
    if os.path.exists(f"{VERBOSE}/g21-verbose.conf"):
        os.unlink(f"{VERBOSE}/g21-verbose.conf")
        for args in (["daemon-reload"], ["stop", "flatpak-portal.service"]):
            run([*lent.AS_USER, "systemctl", "--user", *args])
    if os.path.exists(lent.GRANT):
        os.unlink(lent.GRANT)
    if granted is not None:
        with open(lent.GRANT, "w") as f:
            f.write(granted)
        os.chmod(lent.GRANT, 0o644)
    shutil.rmtree(lent.WORK, ignore_errors=True)
    print(json.dumps({"checks": checks, "seen": seen}))


if __name__ == "__main__":
    main(*sys.argv[1:3])
