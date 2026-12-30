#!/usr/bin/env python3
"""Integrity G38's part in the guest (task T1733): apps that ask for the person's files and for notifications, a
person with a desktop, and what is there at a moment. The keys and presses come from outside, on the machine's own
keyboard and pointer (os/tests/integrity_questions.py).

Run as root, beside flatpak-repo.sh and guest_lib.py:

    setup          the account, the repository, its apps installed, one of them kept in the dock
    sign-in        the person signs in and their desktop starts; its program can be read (KIT_INSPECT)
    state          one line of JSON: the question on the screen, the windows, the dock, the launcher, and of each
                   app what runs and what its starts wrote
    close APP      ends the app
    kill-desktop   ends the desktop's program, by SIGKILL
    said           the lines of starts that were not made
"""
import gzip
import json
import os
import pwd
import re
import shlex
import signal
import socket
import subprocess
import sys
import traceback

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guest_lib  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
USER, PASSWORD, HOME = "g38", "g38-Tested-4471", "/home/g38"
SOURCE, RUNTIME = "rouge-test", "org.rouge.Test.Platform"
ASKS = ("[Context]\nsockets=wayland;\nfilesystems=home;\n\n"
        "[Session Bus Policy]\norg.freedesktop.Notifications=talk\n")
# The image confirms who publishes org.rouge.Test.* of this source, and not org.rouge.Ask.*.
APPS = {f"org.rouge.{app}": app.split(".")[1] for app in ("Test.Walnut", "Test.Papaya", "Test.Fennel", "Test.Ginger", "Ask.Quince")}
IN_DOCK = "org.rouge.Ask.Quince"
# The bus can start this one too. The desktop has to go by its line all the same: started by the bus as it comes back, it would
# not be told that it must not ask.
ON_BUS = "Walnut"
# What each start says of itself, then a window. The runtime has bash and the client, and no more.
START = """#!/usr/bin/bash
files=no; [ -e "$HOME/user/g38-mark" ] && files=yes
data=none; [ -e "$XDG_DATA_HOME/kept" ] && read -r data < "$XDG_DATA_HOME/kept"
echo "files=$files data=$data" >> "$XDG_DATA_HOME/starts"
exec rouge-gfx-client shm --size 480x300 --seconds 3600
"""
# Written with Node's SQLite, with which G8 reads Files' database on the image.
DOCK = f"""import {{ DatabaseSync }} from "node:sqlite";
new DatabaseSync(process.argv[2]).exec(`CREATE TABLE dockApps (id TEXT PRIMARY KEY, position INTEGER NOT NULL);
  CREATE TABLE dockSettings (id TEXT PRIMARY KEY, value TEXT NOT NULL); PRAGMA user_version = 1;
  INSERT INTO dockApps VALUES ('{IN_DOCK}', 0); INSERT INTO dockSettings VALUES ('isArranged', 'yes');`);
"""
DESKTOP = "/usr/lib/rouge/apps/shell"
PIECE = "/usr/share/rouge/shell.d/shell.shell"


def must(cmd, env=None, timeout=900):
    r = subprocess.run(cmd, shell=True, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout, env={**os.environ, **(env or {})})
    if r.returncode != 0:
        sys.exit(f"{cmd}: {r.returncode}: {(r.stdout + r.stderr)[-1500:]}")
    return r.stdout.strip()


def become():
    """This process is one of the person's from here on."""
    me = pwd.getpwnam(USER)
    os.initgroups(USER, me.pw_gid)
    os.setgid(me.pw_gid)
    os.setuid(me.pw_uid)
    run = f"/run/user/{me.pw_uid}"
    os.environ.clear()
    os.environ.update(PATH="/usr/bin:/bin", HOME=HOME, LANG="en_US.UTF-8", XDG_RUNTIME_DIR=run, DBUS_SESSION_BUS_ADDRESS=f"unix:path={run}/bus")
    os.chdir("/")
    return run


def as_person(what):
    """WHAT, a function, in a process of the person's."""
    pid = os.fork()
    if pid == 0:
        status = 1
        try:
            become()
            what()
            status = 0
        except SystemExit as e:
            print(e)
        except Exception:  # noqa: BLE001
            traceback.print_exc()
        finally:
            sys.stdout.flush()
            os._exit(status)
    if os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1]) != 0:
        sys.exit("it failed")


def in_session(cmd):
    """CMD as the person's session has it: their service manager names the folders (FLATPAK_USER_DIR, XDG_DATA_HOME)."""
    return must(f"systemd-run --user --wait --pipe --quiet --collect -- sh -c {shlex.quote(cmd)}")


def signed_in():
    must(f"rouge-accounts signin {USER}", {"PASSWORD": PASSWORD})
    must(f"systemctl start user@{pwd.getpwnam(USER).pw_uid}.service")


def no_other_apps():
    """Without the windows that the development image opens by itself."""
    must("mkdir -p /run/systemd/user && ln -sfn /dev/null /run/systemd/user/rouge-dev-apps.service")


def setup():
    no_other_apps()
    must(f"rouge-accounts create {USER} --size 1G", {"NEWPASSWORD": PASSWORD})
    signed_in()
    repo = f"{HERE}/repo-dir"
    must(f"bash {HERE}/flatpak-repo.sh {repo} wayland")
    arch = must("flatpak --default-arch")
    key = must(f"GNUPGHOME={repo}/gnupg gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ {{ print $10; exit }}'")
    sign = f"--gpg-sign={key} --gpg-homedir={repo}/gnupg"
    for app, name in APPS.items():
        d = f"{HERE}/app"
        must(f"rm -rf {d}; mkdir -p {d}/files/bin {d}/export/share/applications")
        with open(f"{d}/metadata", "w") as f:
            f.write(f"[Application]\nname={app}\nruntime={RUNTIME}/{arch}/1\nsdk={RUNTIME}/{arch}/1\ncommand=start\n\n{ASKS}")
        with open(f"{d}/files/bin/start", "w") as f:
            f.write(START)
        os.chmod(f"{d}/files/bin/start", 0o755)
        # Its name for a store and for the question, where Flatpak reads it. With none the question shows the app's id.
        must(f"mkdir -p {d}/files/share/app-info/xmls")
        with gzip.open(f"{d}/files/share/app-info/xmls/{app}.xml.gz", "wt") as f:
            f.write(f'<components version="0.8"><component type="desktop-application"><id>{app}</id><name>{name}</name></component></components>\n')
        with open(f"{d}/export/share/applications/{app}.desktop", "w") as f:
            f.write(f"[Desktop Entry]\nType=Application\nName={name}\nExec=start\n" + ("DBusActivatable=true\n" if name == ON_BUS else ""))
        if name == ON_BUS:
            must(f"mkdir -p {d}/export/share/dbus-1/services")
            with open(f"{d}/export/share/dbus-1/services/{app}.service", "w") as f:
                f.write(f"[D-BUS Service]\nName={app}\nExec=start\n")
        must(f"flatpak build-export {sign} {repo}/repo {d} stable")
    must(f"flatpak build-update-repo {sign} {repo}/repo && chmod -R a+rX {repo}/repo {repo}/key.gpg")

    with open(f"{HERE}/dock.mjs", "w") as f:
        f.write(DOCK)
    os.chmod(f"{HERE}/dock.mjs", 0o644)

    def theirs():
        in_session(f"flatpak remote-add --user --gpg-import={repo}/key.gpg {SOURCE} file://{repo}/repo && "
                   f"flatpak install --user -y --noninteractive {SOURCE} {' '.join(APPS)}")
        with open(f"{HOME}/user/g38-mark", "w") as f:
            f.write("the person's\n")
        # As the dock leaves it once the person has kept an app there (desktop/apps/shell-dock/src/tables.ts).
        os.makedirs(f"{HOME}/config/desktop", mode=0o700, exist_ok=True)
        must(f"node {HERE}/dock.mjs {HOME}/config/desktop/desktop.db")
    as_person(theirs)


def sign_in():
    no_other_apps()
    signed_in()
    # The desktop's own piece, but that its tree can be read: the machine's folder comes after the image's.
    with open(PIECE) as f:
        piece = f.read()
    ours = f"/run/user/{pwd.getpwnam(USER).pw_uid}/g38.sock"
    piece, count = re.subn(r"^command = ", f"command = /usr/bin/env KIT_INSPECT={ours} ", piece, flags=re.M)
    if count != 1:
        sys.exit(f"{PIECE}: {count} commands")
    must("mkdir -p /etc/rouge/shell.d && chmod 755 /etc/rouge /etc/rouge/shell.d")
    with open("/etc/rouge/shell.d/shell.shell", "w") as f:
        f.write(piece)
    os.chmod("/etc/rouge/shell.d/shell.shell", 0o644)
    # An empty file takes a piece out: the development image's strip, which stands at the dock's edge.
    must("install -m 644 /dev/null /etc/rouge/shell.d/dev-strip.shell")
    must(f"rouge-session start {USER}")


def ask(path, request):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(10)
    with s:
        s.connect(path)
        s.sendall(json.dumps(request).encode() + b"\n")
        said = b""
        while not said.endswith(b"\n") and (piece := s.recv(65536)):
            said += piece
    return json.loads(said)


def processes():
    """Each process that this one may read: its number, its parent's and its command."""
    for pid in filter(str.isdigit, os.listdir("/proc")):
        try:
            with open(f"/proc/{pid}/cmdline", "rb") as f:
                command = f.read().decode(errors="replace").split("\0")
            with open(f"/proc/{pid}/stat") as f:
                parent = int(f.read().rpartition(")")[2].split()[1])
        except OSError:
            continue
        yield int(pid), parent, command


def unit_of(pid):
    try:
        with open(f"/proc/{pid}/cgroup") as f:
            return f.read()
    except OSError:
        return ""


def desktop():
    """The desktop's program: a child of the compositor's."""
    all_ = list(processes())
    ours = {pid for pid, _, command in all_ if command[0].endswith("/rouge-compositor")}
    return [pid for pid, parent, command in all_ if parent in ours and DESKTOP in command]


def nodes(node):
    yield node
    for child in node.get("children") or []:
        yield from nodes(child)


def state():
    run = f"/run/user/{os.getuid()}"
    seen = {"desktop": desktop(), "question": None, "dock": {}, "windows": [], "launcher": {}, "errors": []}
    try:
        control = os.path.join(run, sorted(n for n in os.listdir(run) if n.endswith(".control"))[0])
        seen["launcher"] = ask(control, {"cmd": "launcher"})["launcher"]
        seen["launcher"].pop("shown_us", None)
        seen["windows"] = [{"app": (w["sandbox"] or {}).get("app"), "focused": w["focused"], "seen": w["seen"]} for w in ask(control, {"cmd": "windows"})["windows"]]
        screen = ask(control, {"cmd": "scale"})["outputs"][0]
        seen["screen"] = screen["logical"]
    except (OSError, ValueError, LookupError, TypeError) as e:
        seen["errors"].append(f"compositor: {type(e).__name__}: {e}")
    try:
        tree = ask(f"{run}/g38.sock", {"op": "tree"})["ok"]
        by_id = {n["id"]: n for top in (tree if isinstance(tree, list) else [tree]) for n in nodes(top) if n.get("id")}
        if "question-surface" in by_id and "question-card" in by_id:
            card = list(nodes(by_id["question-card"]))
            seen["question"] = {
                "at": {n["id"]: n["bounds"] for n in card if n.get("id") and n.get("bounds")},
                "on": [n["id"] for n in card if n.get("id") and "checked" in (n.get("states") or [])],
                # A name stands between two marks that set it apart from the text around it (U+2068, U+2069).
                "says": list(dict.fromkeys(str(n[k]).strip("\u2068\u2069") for n in card for k in ("label", "text", "value") if n.get(k)))}
        # An item's place on the screen: its surface is at the bottom, 28 points higher than the room that the dock
        # keeps (desktop/apps/shell-dock/test/dock.py, place).
        _, y, _, h = screen["usable"]
        top = y + h - 28
        for id, n in by_id.items():
            if id.removeprefix("dock-") in APPS:
                left, up, wide, high = n["bounds"]
                seen["dock"][id.removeprefix("dock-")] = [left + wide / 2, top + up + high / 2]
    except (OSError, ValueError, LookupError, TypeError, UnboundLocalError) as e:
        seen["errors"].append(f"desktop: {type(e).__name__}: {e}")
    units = json.loads(must("systemctl --user list-units --all --output=json 'app-*'") or "[]")
    # In its sandbox an app's process does not name the app in its command. The unit that it is in does.
    running = [" ".join(command) + unit_of(pid) for pid, _, command in processes() if pid != os.getpid()]
    seen["apps"] = {}
    for app in APPS:
        starts = f"{HOME}/apps/{app}/data/starts"
        lines = open(starts).read().splitlines() if os.path.exists(starts) else []
        seen["apps"][app] = {"units": [u["active"] for u in units if app in u["unit"] and u["active"] not in ("inactive", "failed")],
                             "processes": sum(app in command for command in running), "starts": len(lines), "last": (lines or [None])[-1]}
    print(json.dumps(seen))


def close(app):
    in_session(f"flatpak kill {app} || true")


def main():
    guest_lib.test_machine_only()
    what, *rest = sys.argv[1:]
    if what == "setup":
        setup()
    elif what == "sign-in":
        sign_in()
    elif what == "sign-out":
        must(f"rouge-accounts signout {USER}")
    elif what == "state":
        as_person(state)
    elif what == "close":
        as_person(lambda: close(rest[0]))
    elif what == "kill-desktop":
        found = desktop()
        for pid in found:
            os.kill(pid, signal.SIGKILL)
        print(json.dumps(found))
    elif what == "said":
        print(must(f"journalctl -b -o cat --no-pager _UID={pwd.getpwnam(USER).pw_uid} | grep -a 'is not started' || true"))
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
