#!/usr/bin/env python3
"""The guest's side of Preview's installed check (T103), in a test's own virtual machine, as root.

    guest.py setup USER FOLDER    a fresh account signed in at the screen, the generated documents in
                                  its Home, and Preview's package (FOLDER/package) built into a
                                  repository signed with a key made here, installed for the person
    guest.py tree USER PART       what a screen reader is told of the process whose command line has PART
    guest.py run USER COMMAND     COMMAND as the person, in a service of their user's manager
    guest.py bus USER COMMAND...  COMMAND as the person, on their bus
"""
import json
import os
import pwd
import shutil
import subprocess
import sys
import time

APP = "org.example.PreviewTrial"
ACCESSIBLE = "org.a11y.atspi.Accessible"


def person(user):
    me = pwd.getpwnam(user)
    return me.pw_uid, me.pw_gid, me.pw_dir


def on_bus(user, *argv, timeout=120):
    uid, gid, home = person(user)
    run = f"/run/user/{uid}"
    return subprocess.run(["setpriv", f"--reuid={uid}", f"--regid={gid}", "--init-groups", "--", "env",
                           f"XDG_RUNTIME_DIR={run}", f"DBUS_SESSION_BUS_ADDRESS=unix:path={run}/bus",
                           f"HOME={home}", *argv], capture_output=True, text=True, timeout=timeout)


def as_person(user, command, timeout=600):
    r = on_bus(user, "systemd-run", "--user", "--collect", "--quiet", "--wait", "--pipe", "--", "sh", "-c", command, timeout=timeout)
    return r.returncode, (r.stdout + r.stderr).strip()


def sh(command, timeout=600):
    r = subprocess.run(["bash", "-c", command], capture_output=True, text=True, timeout=timeout)
    print(f"$ {command}\n{(r.stdout + r.stderr).strip()[-1500:]}\n[rc {r.returncode}]", flush=True)
    return r.returncode


def setup(user, folder):
    password = f"t103-{os.urandom(8).hex()}"
    os.chmod(folder, 0o755)
    # Nothing of the account is printed: not its password, and not what `create` answers.
    r = subprocess.run(["rouge-accounts", "create", user, "--size", "3G"], env={**os.environ, "NEWPASSWORD": password},
                       capture_output=True, text=True, timeout=600)
    print(f"create rc={r.returncode}")
    r = subprocess.run(["rouge-accounts", "signin", user], env={**os.environ, "PASSWORD": password}, capture_output=True, text=True, timeout=300)
    print(f"signin rc={r.returncode}")
    sh(f"rouge-session start {user}")
    uid, gid, home = person(user)
    on_bus(user, "busctl", "--user", "set-property", "org.a11y.Bus", "/org/a11y/bus", "org.a11y.Status", "IsEnabled", "b", "true")
    top = f"{home}/user/t103"
    shutil.copytree(f"{folder}/documents", top)
    with open(f"{top}/neighbor.txt", "w") as f:
        f.write("not opened\n")
    for root, dirs, files in os.walk(top):
        for name in [root, *(os.path.join(root, n) for n in files)]:
            os.chown(name, uid, gid)
    print("documents:", sh(f"cd {top} && sha256sum * && ls -l"))
    install(user, folder)


def install(user, folder):
    uid, gid, home = person(user)
    repo = f"{folder}/repo"
    gnupg = f"{folder}/gnupg"
    os.makedirs(gnupg, mode=0o700, exist_ok=True)
    sh(f"gpg --homedir {gnupg} --batch --quiet --passphrase '' --quick-gen-key 'Preview trial <test@invalid>' ed25519 sign never")
    key = subprocess.run(["gpg", "--homedir", gnupg, "--batch", "--with-colons", "--list-secret-keys"], capture_output=True, text=True).stdout
    fpr = next(l.split(":")[9] for l in key.splitlines() if l.startswith("fpr:"))
    sh(f"gpg --homedir {gnupg} --batch --export {fpr} > {folder}/key.gpg")
    sh(f"flatpak build-export --files=files --gpg-sign={fpr} --gpg-homedir={gnupg} {repo} {folder}/package \"$(cat {folder}/package/branch)\"")
    sh(f"flatpak build-update-repo --gpg-sign={fpr} --gpg-homedir={gnupg} {repo}; chmod -R a+rX {repo} {folder}/key.gpg")
    print(as_person(user, f"flatpak remote-add --user --gpg-import={folder}/key.gpg t103 file://{repo} && "
                          f"flatpak install --user -y --noninteractive t103 {APP}", timeout=900))
    print(as_person(user, "flatpak list --columns=application,branch,installation,active,origin"))
    print(as_person(user, f"flatpak info --user --show-metadata {APP}"))
    print(as_person(user, f"cat \"${{FLATPAK_USER_DIR:-$HOME/config/flatpak}}\"/exports/share/applications/{APP}.desktop"))


class Tree:
    def __init__(self, user):
        self.user = user
        self.address = self.call(None, "org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus", "GetAddress")[0]

    def call(self, address, dest, path, interface, member, *args):
        where = f"--address={address}" if address else "--user"
        p = on_bus(self.user, "busctl", where, "--json=short", "--timeout=5", "call", "--", dest, path, interface, member, *args, timeout=20)
        try:
            return json.loads(p.stdout)["data"] if p.returncode == 0 else None
        except ValueError:
            return None

    def apps(self, part):
        apps = self.call(self.address, "org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root", ACCESSIBLE, "GetChildren")
        for dest, path in (apps or [[]])[0]:
            pid = self.call(self.address, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus",
                            "GetConnectionUnixProcessID", "s", dest)
            try:
                with open(f"/proc/{pid[0]}/cmdline", "rb") as f:
                    line = f.read().replace(b"\0", b" ").decode(errors="replace")
            except (OSError, TypeError):
                continue
            if part in line or part == "*":
                yield dest, path, pid[0], line

    def dump(self, part):
        for dest, root, pid, line in self.apps(part):
            print(f"== pid {pid}: {line[:200]}")
            level, count = [(root, 0)], 0

            def visit(path, depth):
                nonlocal count
                count += 1
                if count > 400:
                    return
                name = self.call(self.address, dest, path, "org.freedesktop.DBus.Properties", "Get", "ss", ACCESSIBLE, "Name")
                name = name[0]["data"] if name else ""
                role = self.call(self.address, dest, path, ACCESSIBLE, "GetRoleName")
                role = role[0] if role else "?"
                box = self.call(self.address, dest, path, "org.a11y.atspi.Component", "GetExtents", "u", "1")
                state = self.call(self.address, dest, path, ACCESSIBLE, "GetState")
                words = state[0] if state else [0, 0]
                flags = "".join(c for c, n in (("A", 1), ("F", 12), ("S", 23), ("E", 8)) if words[n // 32] >> n % 32 & 1)
                if name or role not in ("filler", "section", "panel", "unknown", "generic"):
                    print(f"{' ' * depth}{role} {name!r} {flags} {box[0] if box else ''}")
                    depth += 1
                children = self.call(self.address, dest, path, ACCESSIBLE, "GetChildren")
                for _, child in (children or [[]])[0]:
                    visit(child, depth)

            visit(root, 0)


def main(argv):
    command, user = argv[0], argv[1]
    if command == "setup":
        setup(user, argv[2])
    elif command == "install":
        install(user, argv[2])
    elif command == "tree":
        Tree(user).dump(argv[2])
    elif command == "run":
        print("[rc %d]\n%s" % as_person(user, argv[2]))
    elif command == "bus":
        r = on_bus(user, *argv[2:])
        print(r.stdout + r.stderr)
    else:
        raise SystemExit(f"unknown command: {command}")


if __name__ == "__main__":
    main(sys.argv[1:])
