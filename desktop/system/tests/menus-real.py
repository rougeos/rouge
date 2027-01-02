#!/usr/bin/env python3
"""The menus of an app in a real Flatpak sandbox (T2981; run by menus-real.sh, which says where): the desktop's
program under our compositor, `rouge-menus` as it ships, and the app of the checks of the bar and the launcher
(packages/components/test/app/exportedMenus.tsx) started by `flatpak run`, so that it has Flatpak's Wayland
socket, its scope and its bus filter.

The bar's and the launcher's own checks of that app are run on it (shell-menubar/test/app_menus.py, `an_app`;
shell-launcher/test/commands.py, `from_the_menus`), with these of the sandbox's own:

- `real.sandboxed`: the compositor knows the window as the Flatpak app's.
- `real.intruder-no-titles`: another Flatpak app whose window names the first one's menus shows none.
- `real.intruder-refused`: nor can it read or press them on the bus, nor call the desktop's reader.

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import contextlib, json, os, re, subprocess, sys, time

REPO = os.environ["MENUS_REPO"]
for folder in ("desktop/apps/shell-menubar/test", "desktop/apps/shell-launcher/test", "kit/tests/lib", "kit/packages/components/test"):
    sys.path.insert(0, os.path.join(REPO, folder))
import kitapp  # noqa: E402
import commands  # noqa: E402
import app_menus  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import ask, wait_for  # noqa: E402

WORK = os.path.join(REPO, "build", "menus-real")
NODE = os.path.join(REPO, "build", "node", "bin", "node")


def flatpak_run(app, command):
    """The words that start `command` as the app `app`. It sees this checkout, and not the folder of the
    compositor's socket: a sandbox has the socket that Flatpak makes for it, and no other."""
    return ["flatpak", "run", "--user", "--die-with-parent", f"--filesystem={REPO}", f"--env=LD_LIBRARY_PATH={WORK}/lib", f"--command={command}", app]


# What kitapp starts in place of Node.
WRAPPER = os.path.join(WORK, "node-in-writer")
with open(WRAPPER, "w") as f:
    f.write("#!/bin/sh\nexec " + " ".join(flatpak_run("org.example.Writer", NODE)) + ' "$@"\n')
os.chmod(WRAPPER, 0o755)


def inside(app):
    """The processes of Node in the scope of that app."""
    found = []
    for pid in filter(str.isdigit, os.listdir("/proc")):
        with contextlib.suppress(OSError):
            with open(f"/proc/{pid}/cgroup") as group, open(f"/proc/{pid}/comm") as comm:
                if f"/app-flatpak-{app}-" in group.read() and comm.read().strip() not in ("bwrap", "xdg-dbus-proxy"):
                    found.append(int(pid))
    return found


def reach_systemd(d):
    """Flatpak asks the person's service manager for the app's scope by a socket under the runtime folder, and
    the check's compositor has a folder of its own."""
    if not os.path.lexists(d.at("systemd")):
        os.symlink(f"/run/user/{os.getuid()}/systemd", d.at("systemd"))


class Process:
    """`flatpak run` to end, and the app's own process to stop for a moment, which is the one that a check means."""

    def __init__(self, run, pid):
        self.run, self.pid = run, pid

    def __getattr__(self, name):
        return getattr(self.run, name)


Plain = commands.Writer


class Sandboxed(Plain):
    last = None

    def __init__(self, *args, **more):
        d, before = args[0], kitapp.NODE
        reach_systemd(d)
        at, kitapp.NODE = d.at, WRAPPER
        # The app's socket of the check's is where it can make it: in this checkout.
        d.at = lambda *p: os.path.join(WORK, *p) if p[-1].startswith("writer-") else at(*p)
        try:
            super().__init__(*args, **more)
        finally:
            d.at, kitapp.NODE = at, before
        # The link is for Flatpak alone, which has used it: the launcher's checks start an app of their own,
        # which must not go to the person's service manager, outside the check's desktop.
        if isinstance(d, commands.Commands):
            os.unlink(d.at("systemd"))
        theirs = inside("org.example.Writer")
        if theirs:
            self.a.p = Process(self.a.p, max(theirs))
        Sandboxed.last = self


commands.Writer = app_menus.Writer = Sandboxed


def the_sandbox(d):
    os.environ["WAYLAND_DEBUG"] = "client"
    try:
        w = Sandboxed(d, d.address, {"key": "a"})
    finally:
        del os.environ["WAYLAND_DEBUG"]
    intruder = None
    try:
        d.opened(1)
        windows = d.windows()
        sandbox = windows[0].get("sandbox") or {}
        check("real.sandboxed", sandbox.get("engine") == "org.flatpak" and sandbox.get("app") == "org.example.Writer", {"window": windows[0], "processes": inside("org.example.Writer")})
        theirs = inside("org.example.Writer")
        check("real.scope", bool(theirs), {"processes": theirs})
        check("real.titles", bool(d.has("Text", "Edit", timeout=30)), {"titles": d.titles(), "log": [line for line in d.text().splitlines() if "rouge-menus" in line]})
        with open(w.a.err_path, errors="replace") as f:
            said = re.findall(r'set_address\("(:[\d.]+)", "([^"]+)"\)', f.read())
        if not said:
            check("real.intruder-no-titles", False, {"error": "the app gave no address", "log": open(w.a.err_path, errors="replace").read()[-2000:]})
            return
        name, path = said[-1]
        probe = os.path.join(REPO, "desktop", "compositor", "target", "checked", "examples", "probe-client")
        shell = " ".join(flatpak_run("org.example.Intruder", probe))
        intruder = subprocess.Popen(["sh", "-c", "exec " + shell], env=dict(os.environ, DBUS_SESSION_BUS_ADDRESS=d.address, **d.ours),
                                    stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                    stderr=open(os.path.join(WORK, "intruder.err"), "w"), text=True, bufsize=1)
        intruder.stdin.write(f"toplevel 300 200 3355aa menus={name},{path}\n")
        answer = intruder.stdout.readline().strip()
        there = d.opened(2)
        # Its window in front, as a person's press puts it: one that a script starts does not take the keyboard.
        theirs = next((w for w in d.windows() if (w.get("sandbox") or {}).get("app") == "org.example.Intruder"), None)
        if theirs:
            ask(d.ctl, {"cmd": "test_focus", "id": theirs["id"]})
        gone = wait_for(lambda: d.titles() == [] and "the menu it names is another program's" in d.text(), 10, 0.1)
        check("real.intruder-no-titles", bool(there and theirs and gone),
              {"answer": answer, "there": there, "its window": bool(theirs), "titles": d.titles(), "ended": intruder.poll(), "error": open(os.path.join(WORK, "intruder.err")).read()[-300:]})
        # From inside the other sandbox, with the bus as that sandbox has it.
        tries = (f"gdbus call --session --timeout 5 --dest {name} --object-path {path} --method com.canonical.dbusmenu.GetLayout 0 'int32 -1' '[]'; "
                 f"gdbus call --session --timeout 5 --dest {name} --object-path {path} --method com.canonical.dbusmenu.Event 1 clicked '<0>' 0; "
                 "gdbus call --session --timeout 5 --dest com.rougeos.Menus --object-path / --method org.freedesktop.DBus.Peer.Ping")
        run = ["sh", "-c", "exec " + " ".join(flatpak_run("org.example.Intruder", "sh")) + ' -c "$1"', "sh", tries]
        got = subprocess.run(run, env=dict(os.environ, DBUS_SESSION_BUS_ADDRESS=d.address, **d.ours), capture_output=True, text=True, timeout=60)
        errors = [line for line in got.stderr.splitlines() if line.startswith("Error")]
        check("real.intruder-refused", got.stdout == "" and len(errors) == 3 and w.ran() == [], {"out": got.stdout, "said": got.stderr[-900:], "ran": w.ran()})
    finally:
        if intruder:
            intruder.terminate()
        w.a.stop()


def main():
    # Left out: `return-opens-the-app` has the launcher start an app, which needs the person's service manager, and
    # this script's desktop has no way to it that stays inside the check. The part `launcher-commands` checks it.
    said = commands.check
    commands.check = lambda name, *rest: None if name == "commands.return-opens-the-app" else said(name, *rest)
    steps = (("sandbox", app_menus.Bar, the_sandbox), ("bar", app_menus.Bar, app_menus.an_app), ("launcher", commands.Commands, commands.from_the_menus))
    for name, desktop, step in steps:
        d = desktop()
        try:
            wait_for(lambda: d.node("menu-bar"), 60, 0.05)
            step(d)
        except Exception as e:  # noqa: BLE001: a step that got stuck is a failure of its own
            check(f"real.{name}.ran-to-its-end", False, repr(e))
            print(d.text()[-4000:], flush=True)
        finally:
            with contextlib.suppress(Exception):
                d.stop(f"menus-real-{name}")
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
