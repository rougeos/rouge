#!/usr/bin/env python3
"""Guest side of the rouge-who tests W1 to W9 (spec 32 sections 1 and 6,
task T113). Runs as root inside the booted TEST image, standard library
only, with two users already created and signed in through the account
service (os/tests/accounts.py, part W). No outside network: the test app
comes from a small signed repository made here (os/tests/flatpak-repo.sh,
copied beside this file), with one app added for these tests,
org.rouge.Test.Who, which carries a desktop file and a copy of the
machine's Python, so that from inside its sandbox it holds a file open, a
flock and an OFD lock, a listening port, and a working folder on a mount.

    who-guest.py all USER OTHER

Prints one JSON object on its last line: what each step saw. accounts.py
judges it.
"""
import glob
import json
import os
import pwd
import statistics
import subprocess
import sys
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
WORK = "/run/wg"
APP = "org.rouge.Test.Who"
PORT = 47123
OUT = {}


def sh(cmd, timeout=600, env=None):
    r = subprocess.run(cmd, shell=isinstance(cmd, str), capture_output=True, text=True, timeout=timeout, env=env)
    return r.returncode, (r.stdout + r.stderr).strip()


def uid_of(user):
    return pwd.getpwnam(user).pw_uid


def user_env(user):
    uid = uid_of(user)
    return {"PATH": "/usr/bin:/bin", "XDG_RUNTIME_DIR": f"/run/user/{uid}",
            "DBUS_SESSION_BUS_ADDRESS": f"unix:path=/run/user/{uid}/bus", "HOME": f"/home/{user}"}


def drop(user):
    uid = uid_of(user)
    return ["setpriv", f"--reuid={uid}", f"--regid={pwd.getpwnam(user).pw_gid}", "--init-groups", "--"]


def as_user(user, cmd, timeout=600, extra=()):
    """`cmd` as a service of the user's manager (app.slice by default)."""
    return sh(drop(user) + ["systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", *extra,
                            "--", "sh", "-c", cmd], timeout=timeout, env=user_env(user))


def as_desktop(user, cmd, timeout=300):
    """`cmd` as a part of the user's desktop: a service in session.slice."""
    return as_user(user, cmd, timeout, extra=("--slice=session.slice",))


def step(name, fn):
    t0 = time.time()
    try:
        OUT[name] = fn()
    except Exception:  # noqa: BLE001 - reported to the host
        OUT[name] = {"harness_error": traceback.format_exc()[-2000:]}
    if isinstance(OUT[name], dict):
        OUT[name]["seconds"] = round(time.time() - t0, 1)


def js(out):
    for line in reversed(out.splitlines()):
        line = line.strip()
        if line.startswith("{"):
            try:
                return json.loads(line)
            except ValueError:
                pass
    return {"unparsed": out[-1500:]}


def who(args, user=None, desktop=True):
    """who-holds --json ARGS, as root, or as USER's desktop."""
    cmd = "who-holds --json " + args
    if user is None:
        rc, out = sh(cmd)
    elif desktop:
        rc, out = as_desktop(user, cmd)
    else:
        rc, out = as_user(user, cmd)
    return {"rc": rc, "reply": js(out)}


RAW = r'''
import json, socket, sys
s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
s.connect("/run/rouge/who.socket")
s.sendall(json.dumps({"method": sys.argv[1], "parameters": json.loads(sys.argv[2])}).encode() + b"\0")
b = b""
while not b.endswith(b"\0"):
    c = s.recv(65536)
    if not c:
        break
    b += c
print(b.rstrip(b"\0").decode())
'''


def raw(method, params, user=None):
    """A Varlink call written by hand (no client library): what a caller
    that names a raw path gets."""
    with open(f"{WORK}/raw.py", "w") as f:
        f.write(RAW)
    os.chmod(f"{WORK}/raw.py", 0o644)
    cmd = f"python3 {WORK}/raw.py {method} '{json.dumps(params)}'"
    rc, out = sh(cmd) if user is None else as_desktop(user, cmd)
    return {"rc": rc, "reply": js(out)}


# --- the app ----------------------------------------------------------------------

APP_PY = r'''
import os, time, fcntl, _socket
d = "/home/%(user)s/user/who"
held = open(d + "/held.txt")
lk = open(d + "/lock.txt", "w")
fcntl.flock(lk, fcntl.LOCK_EX)
ofd = open(d + "/ofd.txt")
# F_OFD_SETLK (37), a read lock on the whole file: a struct flock of zeros
# is l_type F_RDLCK, SEEK_SET, start 0, length 0.
fcntl.fcntl(ofd, 37, bytes(32))
s = _socket.socket(2, 1)
s.setsockopt(1, 2, 1)
s.bind(("127.0.0.1", %(port)d))
s.listen(4)
os.chdir(d + "/mnt")
with open(d + "/ready", "w") as f:
    f.write("pid=%%d socket_visible=%%s\n" %% (os.getpid(), os.path.exists("/run/rouge/who.socket")))
    f.write("run_rouge=%%s\n" %% (os.listdir("/run/rouge") if os.path.isdir("/run/rouge") else "absent"))
time.sleep(900)
'''


def make_app():
    """Add org.rouge.Test.Who to the repository flatpak-repo.sh made: the
    machine's python3, its libraries, its encodings and extension modules,
    and a desktop file, signed with the same throwaway key."""
    res = {}
    rc, res["repo"] = sh(f"bash {HERE}/flatpak-repo.sh {WORK}/repo-dir", timeout=300)
    rc, paths = sh("python3 -c \"import sys, sysconfig; print(sysconfig.get_paths()['stdlib']); "
                   "print(sysconfig.get_paths()['platstdlib']); print(sys.version_info[0], sys.version_info[1])\"")
    stdlib, platstdlib, _ = paths.splitlines()[:3]
    res["stdlib"] = [stdlib, platstdlib]
    script = f"""set -eu
app={WORK}/whoapp
rm -rf "$app"; mkdir -p "$app/files/bin" "$app/files/lib" "$app/export/share/applications"
for loader in /lib64/ld-linux-x86-64.so.2 /lib/ld-linux-aarch64.so.1; do [ -e "$loader" ] && break; done
py=$(readlink -f /usr/bin/python3)
cp -L "$py" "$app/files/bin/python3"
for p in $("$loader" --list "$py" | grep -o '/[^ ]*'); do cp -L "$p" "$app/files/lib/"; done
for d in {stdlib} {platstdlib}; do
  rel=${{d#/usr/}}
  mkdir -p "$app/files/$rel"
  [ -d "$d/encodings" ] && cp -r "$d/encodings" "$app/files/$rel/"
  [ -d "$d/lib-dynload" ] && cp -r "$d/lib-dynload" "$app/files/$rel/"
done
cat > "$app/export/share/applications/{APP}.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Who Test App
Name[fr]=Application de test
Exec=python3
Icon={APP}
EOF
arch=$(flatpak --default-arch)
cat > "$app/metadata" <<EOF
[Application]
name={APP}
runtime=org.rouge.Test.Platform/$arch/1
sdk=org.rouge.Test.Platform/$arch/1
command=python3

[Context]
filesystems=home;/run/rouge;
shared=network;

[Environment]
PYTHONHOME=/app
LD_LIBRARY_PATH=/app/lib
EOF
export GNUPGHOME={WORK}/repo-dir/gnupg
fpr=$(gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ {{ print $10; exit }}')
flatpak build-export --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" {WORK}/repo-dir/repo "$app" stable >/dev/null
flatpak build-update-repo --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" {WORK}/repo-dir/repo >/dev/null
gpgconf --kill all 2>/dev/null || true
chmod -R a+rX {WORK}/repo-dir/repo
du -sh "$app/files" | cut -f1
"""
    with open(f"{WORK}/make-app.sh", "w") as f:
        f.write(script)
    res["make"] = sh(f"bash {WORK}/make-app.sh", timeout=600)
    return res


def install(user):
    res = {}
    res["remote_add"] = as_user(user, f"flatpak remote-add --user --if-not-exists --gpg-import={WORK}/repo-dir/key.gpg "
                                      f"rouge-test file://{WORK}/repo-dir/repo")
    res["install"] = as_user(user, f"flatpak install --user -y --noninteractive rouge-test {APP}", timeout=900)
    rc, res["desktop_file"] = sh(f"cat /home/{user}/config/flatpak/exports/share/applications/{APP}.desktop; "
                                 f"ls -l /home/{user}/config/flatpak/exports/share/applications/")
    return res


def start_app(user):
    """The app, holding its things; a mount under the folder it works in."""
    res = {}
    uid = uid_of(user)
    d = f"/home/{user}/user/who"
    os.makedirs(f"{d}/mnt", exist_ok=True)
    for n in ("held.txt", "lock.txt", "ofd.txt"):
        with open(f"{d}/{n}", "w") as f:
            f.write("x\n")
    with open(f"{d}/app.py", "w") as f:
        f.write(APP_PY % {"user": user, "port": PORT})
    sh(f"chown -R {uid}:{pwd.getpwnam(user).pw_gid} {d}")
    # (Not -I: isolated mode ignores PYTHONHOME, which the app's metadata sets.)
    # The mount, made before the app starts, so its sandbox has a copy.
    res["mount"] = sh(f"mount -t tmpfs -o size=1m who-test {d}/mnt && chown {uid} {d}/mnt && findmnt -no SOURCE,FSTYPE {d}/mnt")
    rc, out = sh(drop(user) + ["systemd-run", "--user", "--unit=who-app", "--collect", "--",
                               "flatpak", "run", "--command=python3", APP, "-S", f"{d}/app.py"], env=user_env(user))
    res["start"] = [rc, out]
    for _ in range(120):
        if os.path.exists(f"{d}/ready"):
            break
        time.sleep(0.5)
    time.sleep(0.5)
    res["ready"] = open(f"{d}/ready").read() if os.path.exists(f"{d}/ready") else None
    if not res["ready"]:
        res["journal"] = sh(f"journalctl --no-pager -n 60 _UID={uid}")[1][-3000:]
    # The app's python inside the sandbox: its host PID and its cgroup.
    pids = []
    for p in glob.glob("/proc/[0-9]*"):
        try:
            cg = open(f"{p}/cgroup").read()
            comm = open(f"{p}/comm").read().strip()
        except OSError:
            continue
        if f"app-flatpak-{APP}-" in cg:
            pids.append({"pid": int(p[6:]), "comm": comm, "cgroup": cg.strip()})
    res["scope_pids"] = pids
    py = [x for x in pids if x["comm"].startswith("python")]
    res["app_pid"] = py[0]["pid"] if py else None
    rc, res["flatpak_info"] = sh(f"head -3 /proc/{res['app_pid']}/root/.flatpak-info") if py else (1, "")
    rc, res["proc_locks"] = sh("cat /proc/locks")
    return res


def identify(user, other):
    res = {}
    app_pid = OUT["app"].get("app_pid")
    # A stand-in for a part of the desktop: a service in session.slice.
    uid = uid_of(user)
    sh(drop(user) + ["systemd-run", "--user", "--slice=session.slice", "--unit=who-standin", "--collect", "--", "sleep", "900"],
       env=user_env(user))
    # Another user's program.
    sh(drop(other) + ["systemd-run", "--user", "--unit=who-other", "--collect", "--", "sleep", "900"], env=user_env(other))
    time.sleep(1)
    rc, standin = as_user(user, "systemctl --user show -P MainPID who-standin.service")
    rc, other_pid = as_user(other, "systemctl --user show -P MainPID who-other.service")
    rc, accounts = sh("systemctl show -P MainPID rouge-accounts.service")
    res["pids"] = {"app": app_pid, "standin": standin, "other": other_pid, "accounts": accounts}
    res["root"] = {
        "app": who(f"--pid {app_pid}"),
        "standin": who(f"--pid {standin}"),
        "accounts": who(f"--pid {accounts}"),
        "other": who(f"--pid {other_pid}"),
        "init": who("--pid 1"),
        "kthreadd": who("--pid 2"),
        "gone": who("--pid 4000000"),
    }
    res["desktop"] = {
        "app": who(f"--pid {app_pid}", user),
        "other": who(f"--pid {other_pid}", user),
        "accounts": who(f"--pid {accounts}", user),
    }
    # The second user's desktop, asking about the first user's app.
    res["other_desktop"] = {"app": who(f"--pid {app_pid}", other)}
    return res


def holders(user, other):
    d = f"/home/{user}/user/who"
    # A namespace with a private copy of the mount, which an unmount on the
    # host would not take away (the app's sandbox has a slave copy, which it
    # would: recorded below).
    sh("systemd-run --unit=who-private-ns --collect -- unshare -m --propagation private sleep 900")
    time.sleep(1)
    app_pid = OUT["app"].get("app_pid")
    rc, sandbox_mounts = sh(f"grep who-test /proc/{app_pid}/mountinfo; grep who-test /proc/self/mountinfo")
    res = {
        "sandbox_mounts": sandbox_mounts,
        "file_root": who(f"{d}/held.txt"),
        "file_desktop": who(f"{d}/held.txt", user),
        "folder_root": who(d),
        "port_root": who(f"--port {PORT} --tcp"),
        "port_desktop": who(f"--port {PORT}", user),
        "port_other_desktop": who(f"--port {PORT}", other),
        "flock_root": who(f"--lock {d}/lock.txt"),
        "ofd_root": who(f"--lock {d}/ofd.txt"),
        "mount_root": who(f"{d}/mnt"),
        "mount_desktop": who(f"{d}/mnt", user),
        "nothing": who(f"--port 47999"),
        "udp": who(f"--port 47999 --udp"),
        "link_refused": None,
    }
    # A system service may name a path, but no link is followed.
    sh(f"ln -sfn {d}/held.txt {WORK}/link")
    res["raw_path_root"] = raw("io.rouge.Who.Holders", {"target": {"path": f"{d}/held.txt"}})
    res["link_refused"] = raw("io.rouge.Who.Holders", {"target": {"path": f"{WORK}/link"}})
    # The desktop names a path through the client, which opens it itself; a
    # raw path from it is refused (only a system service may name one).
    res["desktop_raw_path"] = raw("io.rouge.Who.Holders", {"target": {"path": f"{d}/held.txt"}}, user)
    sh("systemctl stop who-private-ns.service")
    return res


def refused(user):
    res = {}
    uid = uid_of(user)
    # A process in a scope named like a Flatpak app's, on the host.
    res["forged_flatpak_scope"] = sh(drop(user) + ["systemd-run", "--user", "--scope", "--quiet",
                                                   f"--unit=app-flatpak-org.rouge.Forged-{os.getpid()}", "--",
                                                   "who-holds", "--json", "--pid", "1"], env=user_env(user))
    # A host app's scope that is not one of the system's own apps.
    res["host_app_not_listed"] = sh(drop(user) + ["systemd-run", "--user", "--scope", "--quiet",
                                                  f"--unit=app-rouge-org.rouge.NotListed-{os.getpid()}", "--",
                                                  "who-holds", "--json", "--pid", "1"], env=user_env(user))
    # A user service outside session.slice.
    res["app_slice_service"] = as_user(user, "who-holds --json --pid 1")
    # An environment's slice under the user's slice.
    res["environment"] = sh(["systemd-run", "--quiet", "--wait", "--pipe", "--collect", f"--uid={uid}",
                             f"--slice=user-{uid}-envtest.slice", "--", "who-holds", "--json", "--pid", "1"])
    rc, res["environment_cgroup"] = sh(["systemd-run", "--quiet", "--wait", "--pipe", "--collect", f"--uid={uid}",
                                        f"--slice=user-{uid}-envtest.slice", "--", "cat", "/proc/self/cgroup"])
    # Inside the app's sandbox: the socket is not there, though the app's
    # manifest asks for /run/rouge (the app's own report, in "ready").
    res["inside_sandbox"] = OUT["app"].get("ready")
    # And a Python client inside the sandbox, through /proc/<host pid>/root
    # cannot be made; a host process in the app's own scope is the same
    # caller as far as the cgroup goes: refused by the scope.
    return res


def inhibitor():
    sh("systemd-run --unit=who-inhibit --collect -- systemd-inhibit --what=sleep --mode=block "
       "--who=who-test --why=test sleep 900")
    time.sleep(1)
    res = {"sleep": who("--inhibitor sleep"), "list": sh("systemd-inhibit --list --no-pager")[1][-1500:]}
    sh("systemctl stop who-inhibit.service")
    return res


def cost(user):
    """Time one Holders call: the service's own figure from its log line,
    and the whole call as a client sees it (who-holds started each time)."""
    d = f"/home/{user}/user/who"
    rc, nproc = sh("ls -d /proc/[0-9]* | wc -l")
    rc, nfd = sh("ls /proc/[0-9]*/fd 2>/dev/null | wc -l")
    res = {"processes": nproc, "descriptors_about": nfd, "client_ms": {}}
    since = time.strftime("%Y-%m-%d %H:%M:%S")
    time.sleep(1)
    for name, args in (("file", f"{d}/held.txt"), ("port", f"--port {PORT}"), ("lock", f"--lock {d}/lock.txt"),
                       ("mount", f"{d}/mnt")):
        t = []
        for _ in range(15):
            t0 = time.monotonic()
            sh("who-holds --json " + args)
            t.append((time.monotonic() - t0) * 1000)
        res["client_ms"][name] = {"median": round(statistics.median(t), 1), "max": round(max(t), 1)}
    rc, log = sh(f"journalctl --no-pager -o cat -u rouge-who.service --since '{since}'")
    ms = {}
    for line in log.splitlines():
        if line.startswith("io.rouge.Who.Holders: ") and " ms" in line:
            ms.setdefault("all", []).append(int(line.split(": ")[1].split(" ")[0]))
    res["service_ms"] = {"n": len(ms.get("all", [])), "median": statistics.median(ms["all"]) if ms.get("all") else None,
                         "max": max(ms["all"]) if ms.get("all") else None}
    rc, res["service_memory"] = sh("systemctl show -P MemoryCurrent -P MemoryPeak rouge-who.service")
    return res


def unit():
    res = {}
    rc, res["socket"] = sh("systemctl show -P ActiveState -P Listen rouge-who.socket; ls -l /run/rouge/who.socket")
    rc, res["service"] = sh("systemctl show -P User -P CapabilityBoundingSet -P NoNewPrivileges rouge-who.service")
    rc, res["service_status"] = sh("systemctl status --no-pager rouge-who.service | head -12")
    rc, res["log"] = sh("journalctl --no-pager -o cat -u rouge-who.service | tail -40")
    # SO_PEERPIDFD in this kernel (spec 32 section 9 had it not checked).
    rc, res["so_peerpidfd"] = sh("python3 -c \"import socket; a, b = socket.socketpair(); "
                                 "print('fd', a.getsockopt(socket.SOL_SOCKET, 77))\"")
    rc, res["kernel"] = sh("uname -r")
    return res


def main():
    os.makedirs(WORK, exist_ok=True)
    cmd, user, other = sys.argv[1:4]
    assert cmd == "all"
    for u in (user, other):
        sh(f"systemctl start user@{uid_of(u)}.service")
    step("make", make_app)
    step("install", lambda: install(user))
    step("app", lambda: start_app(user))
    step("identify", lambda: identify(user, other))
    step("holders", lambda: holders(user, other))
    step("refused", lambda: refused(user))
    step("inhibitor", inhibitor)
    step("cost", lambda: cost(user))
    step("unit", unit)
    sh(drop(user) + ["systemctl", "--user", "stop", "who-app.service", "who-standin.service"], env=user_env(user))
    sh(drop(other) + ["systemctl", "--user", "stop", "who-other.service"], env=user_env(other))
    sh(f"umount /home/{user}/user/who/mnt")
    print(json.dumps(OUT))


if __name__ == "__main__":
    main()
