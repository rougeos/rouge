#!/usr/bin/env python3
"""Guest side of the file index tests FI1 to FI7 (spec 33 section 8; T144).
Runs as root inside the booted TEST image, standard library only, with the
users already created and signed in through the account service
(os/tests/accounts.py, part FI), and their session managers not yet
started. The machine has no network to the outside.

    fi.py one USER OTHER     the index before and after sign-in, refusals, sign-out
    fi.py cut USER OTHER     signed in again: changes, then the host stops the machine hard
    fi.py two USER OTHER     after the hard stop, the user signed in again

Prints one JSON object on its last line: what each step saw. accounts.py
judges it. Every command as a user goes through that user's systemd manager
(systemd-run --user); "as the desktop" means in the user's session.slice,
where the shell runs.
"""
import json
import os
import pwd
import subprocess
import sys
import time
import traceback

WORK = "/run/fi"
BIN = "/usr/bin/rouge-file-index"
FE = "/usr/bin/rouge-accounts"
OUT = {}


def sh(cmd, timeout=600, env=None):
    r = subprocess.run(cmd, shell=isinstance(cmd, str), capture_output=True, text=True, timeout=timeout, env=env)
    return r.returncode, (r.stdout + r.stderr).strip()


def uid_of(user):
    return pwd.getpwnam(user).pw_uid


def drop(user):
    uid = uid_of(user)
    return ["setpriv", f"--reuid={uid}", f"--regid={pwd.getpwnam(user).pw_gid}", "--init-groups", "--"]


def user_env(user):
    uid = uid_of(user)
    return {"PATH": "/usr/bin:/bin", "XDG_RUNTIME_DIR": f"/run/user/{uid}",
            "DBUS_SESSION_BUS_ADDRESS": f"unix:path=/run/user/{uid}/bus", "HOME": f"/home/{user}"}


def as_user(user, argv, slice_=None, scope=None, timeout=600):
    """Run argv as a unit of the user's manager: in session.slice (the
    desktop), in app.slice (the default), or in a scope of a given name."""
    if scope:
        cmd = ["systemd-run", "--user", "--scope", "--quiet", f"--unit={scope}", "--slice=app.slice", "--"] + argv
    else:
        # A description of its own, so that the command line (paths of
        # the user's files) is not written to the journal.
        cmd = ["systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", "--description=file index test"]
        if slice_:
            cmd.append(f"--slice={slice_}")
        cmd += ["--"] + argv
    return sh(drop(user) + cmd, timeout=timeout, env=user_env(user))


def last_json(text):
    for line in reversed(text.splitlines()):
        i = line.find("{")
        if i >= 0:
            try:
                return json.loads(line[i:])
            except ValueError:
                continue
    return {"unparsed": text[-1500:]}


def desktop(user, *args):
    rc, out = as_user(user, [BIN, *args], slice_="session.slice")
    j = last_json(out)
    j["rc"] = rc
    return j


def rows(j):
    return [r["path"] for r in ((j.get("answer") or {}).get("rows") or [])]


def step(name, fn):
    t0 = time.time()
    try:
        OUT[name] = fn()
    except Exception:  # noqa: BLE001 - reported to the host
        OUT[name] = {"harness_error": traceback.format_exc()[-2000:]}
    if isinstance(OUT[name], dict):
        OUT[name]["seconds"] = round(time.time() - t0, 1)


def write_as(user, rel, data=b"x"):
    """A file in ~/user, made by the user (folders as needed)."""
    path = f"/home/{user}/user/{rel}"
    rc, out = sh(drop(user) + ["sh", "-c", f'mkdir -p "$(dirname "$1")" && printf %s "$2" > "$1"', "-", path, data.decode()])
    return rc


def start_manager(user):
    uid = uid_of(user)
    sh(f"systemctl start user@{uid}.service")
    for _ in range(120):
        rc, st = sh(f"systemctl is-active user@{uid}.service")
        if st == "active":
            break
        time.sleep(0.5)
    return st


def wait_ready(user, seconds=120):
    t0 = time.time()
    last = {}
    while time.time() - t0 < seconds:
        last = desktop(user, "status")
        p = last.get("parameters") or {}
        # Ready, and the first catch-up done (it says how changes are followed).
        if p.get("ready") and p.get("catchups", 0) >= 1:
            break
        time.sleep(0.5)
    last["waited_s"] = round(time.time() - t0, 1)
    rc, unit = as_user(user, ["systemctl", "--user", "show", "-p", "ActiveState", "-p", "ControlGroup", "-p", "NRestarts",
                              "rouge-file-index.service"])
    last["unit"] = dict(l.split("=", 1) for l in unit.splitlines() if "=" in l)
    return last


def q(user, *words, prepare=False, open_row=None, rename=None):
    args = ["query", "--limit", "20"]
    if prepare:
        args.append("--prepare")
    if open_row is not None:
        args += ["--open", str(open_row)]
    if rename:
        args += ["--rename-before-open", *rename]
    return desktop(user, *args, *words)


# BTRFS_IOC_SUBVOL_CREATE, as the user (no tool needed): a subvolume of
# their own inside ~/user.
SUBVOL = r"""
import fcntl, os, struct, sys
parent, name = sys.argv[1], sys.argv[2].encode()
fd = os.open(parent, os.O_RDONLY | os.O_DIRECTORY)
# A mutable buffer: fcntl.ioctl refuses bytes longer than 1024.
args = bytearray(struct.pack("q4088s", 0, name))
fcntl.ioctl(fd, (1 << 30) | (4096 << 16) | (0x94 << 8) | 14, args)
"""


def nested(user):
    """FI7: a subvolume the user makes inside ~/user: its name is found,
    what is inside it is not (one subvolume, spec 33 section 3.2)."""
    res = {}
    rc, out = sh(drop(user) + ["python3", "-c", SUBVOL, f"/home/{user}/user", "Nested Vault"])
    res["create"] = [rc, out[-500:]]
    write_as(user, "Nested Vault/inside-vault-ibex.txt")
    sh("sync")
    rc, res["stat"] = sh(f"stat -c '%i %d' '/home/{user}/user/Nested Vault' /home/{user}/user")
    res["vault"] = q(user, "nested", "vault", prepare=True)
    res["ibex"] = q(user, "ibex")
    return res


# --- Before the hard stop ---------------------------------------------------------

BEFORE = {
    "Documents/Résumé Before.pdf": "found",
    "Documents/Taxes/receipt-before-2024.pdf": "found",
    ".secret-hidden-before.txt": "hidden",
    ".config-like/visible-name-in-hidden.txt": "hidden",
    "Project/node_modules/pkg/nm-before-file.js": "excluded",
    "Project/target/CACHEDIR.TAG": "marker",
    "Project/target/debug/cached-before-file.txt": "excluded",
    "Project/src/main-before.rs": "found",
}


def made_before(user):
    for rel in BEFORE:
        write_as(user, rel)
    sh("sync")
    return {"made": sorted(BEFORE)}


def first_answers(user):
    res = {"manager": start_manager(user), "status": wait_ready(user)}
    res["resume"] = q(user, "resume", "before")
    res["receipt"] = q(user, "receipt")
    res["main"] = q(user, "main-before")
    res["hidden"] = q(user, "secret-hidden")
    res["in_hidden"] = q(user, "visible-name-in-hidden")
    res["node_modules"] = q(user, "nm-before-file")
    res["cached"] = q(user, "cached-before-file")
    res["one_letter"] = q(user, "r")
    return res


def after_signin(user):
    res = {}
    write_as(user, "Downloads/after-signin-zebra.txt")
    write_as(user, "Documents/Taxes/2025/after-deep-quokka.txt")
    # At once, with the launcher's Prepare: the new top-level folder is
    # seen by the stats of the hot folders; the deep one may wait for
    # btrfs's commit (recorded).
    res["zebra_now"] = q(user, "zebra", prepare=True)
    res["quokka_now"] = q(user, "quokka", prepare=True)
    sh("sync")
    res["quokka_synced"] = q(user, "quokka", prepare=True)
    # A rename and a removal.
    rc, _ = sh(drop(user) + ["mv", f"/home/{user}/user/Documents/Résumé Before.pdf", f"/home/{user}/user/Documents/Renamed Walrus.pdf"])
    rc2, _ = sh(drop(user) + ["rm", f"/home/{user}/user/Project/src/main-before.rs"])
    sh("sync")
    res["walrus"] = q(user, "walrus", prepare=True)
    res["resume_after_rename"] = q(user, "resume", "before")
    res["main_after_rm"] = q(user, "main-before")
    # Open names a row of a numbered answer; a row it did not show is gone.
    res["open0"] = q(user, "walrus", open_row=0)
    res["open9"] = q(user, "walrus", open_row=9)
    # The file renamed between the answer and the Open: Gone, never another
    # file (and back, for the later steps).
    d = f"/home/{user}/user/Documents"
    res["open_renamed"] = q(user, "walrus", open_row=0, rename=(f"{d}/Renamed Walrus.pdf", f"{d}/Moved Away.pdf"))
    sh(drop(user) + ["mv", f"{d}/Moved Away.pdf", f"{d}/Renamed Walrus.pdf"])
    sh("sync")
    desktop(user, "query", "--prepare", "walrus")
    res["status"] = desktop(user, "status")
    return res


def refusals(user, other):
    uid = uid_of(user)
    sock = f"/run/user/{uid}/rouge/file-index/query"
    res = {}
    # Another user: cannot reach the socket; their own index has none of it.
    rc, out = sh(drop(other) + [BIN, "query", "--socket", sock, "walrus"], env=user_env(other))
    res["other_direct"] = last_json(out) | {"rc": rc}
    start_manager(other)
    res["other_status"] = wait_ready(other)
    rc, out = as_user(other, [BIN, "query", "walrus"], slice_="session.slice")
    res["other_own"] = last_json(out) | {"rc": rc}
    # The same user, from outside the desktop: an app's unit in app.slice,
    # and a scope named as a Flatpak app's.
    rc, out = as_user(user, [BIN, "query", "walrus"])
    res["app_slice"] = last_json(out) | {"rc": rc}
    rc, out = as_user(user, [BIN, "status"])
    res["app_slice_status"] = last_json(out) | {"rc": rc}
    rc, out = as_user(user, [BIN, "query", "walrus"], scope="app-flatpak-org.rouge.Fake-4242.scope")
    res["flatpak_named_scope"] = last_json(out) | {"rc": rc}
    # Another launcher's name before an ID that is on the list.
    rc, out = as_user(user, [BIN, "query", "walrus"], scope="app-podman-org.rouge.Files-4243.scope")
    res["launcher_named_scope"] = last_json(out) | {"rc": rc}
    # The root helper: only the user's own index unit may ask it.
    rc, out = as_user(user, [BIN, "changes-probe", "0"])
    res["helper_from_app"] = last_json(out) | {"rc": rc}
    rc, out = as_user(user, [BIN, "changes-probe", "0"], slice_="session.slice")
    res["helper_from_session"] = last_json(out) | {"rc": rc}
    rc, out = sh([BIN, "changes-probe", "0"])
    res["helper_from_root"] = last_json(out) | {"rc": rc}
    # The helper process: in PID 1's mount namespace, with its filter on.
    rc, pid = sh("systemctl show -p MainPID --value rouge-file-changes.service")
    res["helper_pid"] = pid
    if pid.strip() not in ("", "0"):
        _, res["helper_mnt"] = sh(f"readlink /proc/{pid.strip()}/ns/mnt")
        _, res["pid1_mnt"] = sh("readlink /proc/1/ns/mnt")
        _, res["helper_seccomp"] = sh(f"grep -E '^(Seccomp|CapEff|CapBnd):' /proc/{pid.strip()}/status")
    return res


def sandboxed(user):
    """A real Flatpak app, with the command in its runtime: the socket is
    not in its sandbox; given it on the command line, the index refuses it."""
    uid = uid_of(user)
    res = {}
    rc, out = sh(f"bash {WORK}/flatpak-repo.sh {WORK}/repo-dir", timeout=300)
    res["repo"] = [rc, out[-800:]]
    res["remote_add"] = as_user(user, ["flatpak", "remote-add", "--user", f"--gpg-import={WORK}/repo-dir/key.gpg", "rouge-test",
                                       f"file://{WORK}/repo-dir/repo"])
    res["install"] = as_user(user, ["flatpak", "install", "--user", "-y", "--noninteractive", "rouge-test", "org.rouge.Test"], timeout=900)
    sock = f"/run/user/{uid}/rouge/file-index/query"
    rc, out = as_user(user, ["flatpak", "run", f"--command={BIN}", "org.rouge.Test", "query", "--socket", sock, "walrus"], timeout=300)
    res["inside"] = last_json(out) | {"rc": rc, "raw": out[-600:]}
    rc, out = as_user(user, ["flatpak", "run", "--filesystem=xdg-run/rouge/file-index", f"--command={BIN}", "org.rouge.Test",
                             "query", "--socket", sock, "walrus"], timeout=300)
    res["inside_given_socket"] = last_json(out) | {"rc": rc, "raw": out[-600:]}
    as_user(user, ["flatpak", "uninstall", "--user", "-y", "--noninteractive", "--all"], timeout=300)
    return res


def fe(*args):
    rc, out = sh([FE, *args], timeout=300, env={"PATH": "/usr/bin:/bin"})
    try:
        return rc, json.loads(out.splitlines()[-1])
    except (ValueError, IndexError):
        return rc, {"raw": out[-800:]}


def signed_out(user):
    """After sign-out: nothing of the index is readable outside the folder."""
    uid = uid_of(user)
    res = {}
    rc, res["signout"] = fe("signout", user)
    res["signout_rc"] = rc
    rc, res["runtime_dir"] = sh(f"ls -la /run/user/{uid} 2>&1; ls /run/user/{uid}/rouge 2>&1")
    rc, res["processes"] = sh(f"pgrep -u {uid} -a || true")
    # The index's names in clear: one unique name, searched in every file
    # outside the folder that is not the test's own or the system's records.
    rc, res["name_found_in"] = sh("grep -rlsa --exclude-dir=journal --exclude-dir=homes 'Renamed Walrus' /run /tmp /var/tmp /var/lib /var/cache /home 2>/dev/null"
                                  " | grep -v '^/run/ag/' | grep -v '^/run/fi/' | head -20")
    rc, res["index_files"] = sh("find /run /tmp /var /home -xdev -path '*file-index*' 2>/dev/null | head -20")
    rc, res["home"] = sh(f"ls -la /home/{user} 2>&1 | head")
    return res


def phase_one(user, other):
    os.makedirs(WORK, exist_ok=True)
    step("before", lambda: made_before(user))
    step("first", lambda: first_answers(user))
    step("after", lambda: after_signin(user))
    step("nested", lambda: nested(user))
    step("refusals", lambda: refusals(user, other))
    step("sandboxed", lambda: sandboxed(user))
    step("signed_out", lambda: signed_out(user))
    print(json.dumps(OUT))


def before_cut(user):
    # Signed in again (by the host), before the session starts: the index
    # saved at sign-out is in the folder, the user's own.
    rc, saved = sh(f"stat -c '%U %a %s' /home/{user}/config/cache/rouge/file-index/index 2>&1")
    res = {"saved": saved, "manager": start_manager(user), "status": wait_ready(user)}
    write_as(user, "Downloads/after-reload-narwhal.txt")
    rc, _ = sh(drop(user) + ["rm", f"/home/{user}/user/Downloads/after-signin-zebra.txt"])
    sh("sync")
    res["narwhal"] = q(user, "narwhal", prepare=True)
    return res


def after_cut(user):
    res = {"manager": start_manager(user), "status": wait_ready(user)}
    res["narwhal"] = q(user, "narwhal", prepare=True)
    res["zebra"] = q(user, "zebra")
    res["walrus"] = q(user, "walrus")
    res["quokka"] = q(user, "quokka")
    return res


def main():
    cmd, user, other = sys.argv[1:4]
    if cmd == "one":
        phase_one(user, other)
    elif cmd == "cut":
        step("before_cut", lambda: before_cut(user))
        print(json.dumps(OUT))
    elif cmd == "two":
        step("after_cut", lambda: after_cut(user))
        print(json.dumps(OUT))


if __name__ == "__main__":
    main()
