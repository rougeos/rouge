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
import threading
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
s.connect(sys.argv[3] if len(sys.argv) > 3 else "/run/rouge/who.socket")
try:
    s.sendall(json.dumps({"method": sys.argv[1], "parameters": json.loads(sys.argv[2])}).encode() + b"\0")
except OSError:
    pass  # a refused caller is answered as it connects, then closed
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
    and the whole call as a client sees it (who-holds started each time).
    Only answers that succeeded and named the app are counted."""
    d = f"/home/{user}/user/who"
    rc, nproc = sh("ls -d /proc/[0-9]* | wc -l")
    rc, nfd = sh("ls /proc/[0-9]*/fd 2>/dev/null | wc -l")
    res = {"processes": nproc, "descriptors_about": nfd, "client_ms": {}, "bad": []}
    since = time.strftime("%Y-%m-%d %H:%M:%S")
    time.sleep(1)
    good = 0
    for name, args, how in (("file", f"{d}/held.txt", "open"), ("port", f"--port {PORT}", "listening"),
                            ("lock", f"--lock {d}/lock.txt", "lock (exclusive)"), ("mount", f"{d}/mnt", "working folder")):
        t = []
        for _ in range(15):
            t0 = time.monotonic()
            x = who(args)
            ms = (time.monotonic() - t0) * 1000
            hs = (x["reply"] or {}).get("holders") or []
            if x["rc"] == 0 and any(h.get("how") == how and h.get("subject", {}).get("id") == APP for h in hs):
                good += 1
                t.append(ms)
            else:
                res["bad"].append({"what": name, "x": x})
        res["client_ms"][name] = {"median": round(statistics.median(t), 1) if t else None, "max": round(max(t), 1) if t else None}
    res["good"] = good
    rc, log = sh(f"journalctl --no-pager -o cat -u rouge-who.service --since '{since}'")
    ms = []
    for line in log.splitlines():
        if line.startswith("io.rouge.Who.Holders: ") and " ms" in line and "error" not in line:
            ms.append(int(line.split(": ")[1].split(" ")[0]))
    res["service_ms"] = {"n": len(ms), "median": statistics.median(ms) if ms else None, "max": max(ms) if ms else None}
    rc, res["service_memory"] = sh("systemctl show -P MemoryCurrent -P MemoryPeak rouge-who.service")
    return res


# --- the review round (T113): disks, snapshots, nested mounts, families, ---------
# --- namespaces, refused callers, bounds ------------------------------------------

DISK = f"{WORK}/disk"
MAPPER_PY = r"""
import mmap, os, time
def m(p):
    # trackfd=False: no copy of the descriptor is kept, so once it is
    # closed only the mapping holds the file.
    f = open(p, "rb")
    try:
        mm = mmap.mmap(f.fileno(), 0, prot=mmap.PROT_READ, trackfd=False)
    except TypeError:
        mm = mmap.mmap(f.fileno(), 0, prot=mmap.PROT_READ)
    f.close()
    return mm
a = m("%(w)s/disk/snap/f.bin")
b = m("%(w)s/nest/inner/m.bin")
h = open("%(w)s/vfat/held.txt", "rb")
os.chdir("%(w)s/vfat")
with open("%(w)s/mapper-ready", "w") as f:
    f.write(str(os.getpid()))
time.sleep(900)
"""


def disks():
    """A loop disk with two partitions (btrfs with a subvolume and its
    snapshot; and a device-mapper layer, plain dm-crypt, with FAT on it), a
    tmpfs nested under a plain folder, and a system unit that maps a file in
    the snapshot and one in the nested mount (each descriptor closed), holds
    a file open on the FAT file system and works in it."""
    res = {}
    script = f"""set -eux
img=/var/tmp/who-disk.img
rm -f $img; truncate -s 320M $img
printf 'label: gpt\\n,220M\\n,\\n' | sfdisk -q $img
dev=$(losetup -P --show -f $img)
udevadm settle || true
for i in 1 2 3 4 5 6 7 8 9 10; do [ -b ${{dev}}p2 ] && break; sleep 0.5; done
mkfs.btrfs -q -f ${{dev}}p1
head -c 32 /dev/urandom > {WORK}/layer.key
cryptsetup open --type plain --cipher aes-xts-plain64 --key-size 256 --key-file {WORK}/layer.key ${{dev}}p2 who-layer
mkfs.vfat /dev/mapper/who-layer >/dev/null
mkdir -p {DISK} {WORK}/vfat {WORK}/nest/inner
mount ${{dev}}p1 {DISK}
mount /dev/mapper/who-layer {WORK}/vfat
ls /sys/class/block/$(basename ${{dev}})p2/holders
mount -t tmpfs -o size=2m who-nest {WORK}/nest/inner
btrfs -q subvolume create {DISK}/sv
head -c 65536 /dev/urandom > {DISK}/sv/f.bin
btrfs -q subvolume snapshot {DISK}/sv {DISK}/snap
head -c 65536 /dev/urandom > {WORK}/nest/inner/m.bin
echo x > {WORK}/vfat/held.txt
echo $dev > {WORK}/disk-dev
"""
    with open(f"{WORK}/disks.sh", "w") as f:
        f.write(script)
    rc, out = sh(f"bash {WORK}/disks.sh")
    res["setup"] = [rc, out[-3000:]]
    dev = open(f"{WORK}/disk-dev").read().strip() if rc == 0 and os.path.exists(f"{WORK}/disk-dev") else None
    res["dev"] = dev
    with open(f"{WORK}/mapper.py", "w") as f:
        f.write(MAPPER_PY % {"w": WORK})
    sh(f"systemd-run --unit=who-mapper --collect -- python3 {WORK}/mapper.py")
    for _ in range(40):
        if os.path.exists(f"{WORK}/mapper-ready"):
            break
        time.sleep(0.25)
    rc, res["stat"] = sh(f"stat -c '%n dev=%d ino=%i' {DISK}/sv/f.bin {DISK}/snap/f.bin; grep -E 'f.bin|m.bin' /proc/$(cat {WORK}/mapper-ready)/maps")
    rc, res["lsblk"] = sh(f"lsblk -no NAME,MAJ:MIN,FSTYPE,MOUNTPOINTS {dev}") if dev else (1, "")
    def majmin(d):
        st = os.stat(d)
        return f"{os.major(st.st_rdev)}:{os.minor(st.st_rdev)}"
    res["q"] = {
        "live_file": who(f"{DISK}/sv/f.bin"),
        "snapshot_file": who(f"{DISK}/snap/f.bin"),
        "nested_folder": who(f"{WORK}/nest"),
    }
    if dev:
        res["q"].update({
            "whole_disk_node": who(f"--device {dev}"),
            "partition_node": who(f"--device {dev}p2"),
            "layer_node": who("--device /dev/mapper/who-layer"),
            "btrfs_partition_number": who(f"--device {majmin(dev + 'p1')} --block"),
            "whole_disk_number": who(f"--device {majmin(dev)} --block"),
        })
    return res


def disks_down():
    sh("systemctl stop who-mapper.service who-deep-map.service")
    sh(f"umount {WORK}/nest/inner {WORK}/vfat {DISK}; cryptsetup close who-layer; losetup -D; rm -f /var/tmp/who-disk.img")


PORTS_PY = r"""
import socket, time
a = socket.socket(socket.AF_INET, socket.SOCK_STREAM); a.bind(("127.0.0.1", 47201)); a.listen(1)
b = socket.socket(socket.AF_INET6, socket.SOCK_STREAM)
b.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_V6ONLY, 1); b.bind(("::", 47202)); b.listen(1)
c = socket.socket(socket.AF_INET6, socket.SOCK_STREAM)
c.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_V6ONLY, 0); c.bind(("::", 47203)); c.listen(1)
open("%s/ports-ready", "w").write("ok")
time.sleep(900)
"""


def families():
    with open(f"{WORK}/ports.py", "w") as f:
        f.write(PORTS_PY % WORK)
    sh(f"systemd-run --unit=who-ports --collect -- python3 {WORK}/ports.py")
    for _ in range(40):
        if os.path.exists(f"{WORK}/ports-ready"):
            break
        time.sleep(0.25)
    res = {
        "v4_on_v4": who("--port 47201 --tcp --address 127.0.0.1"),
        "v6_on_v4": who("--port 47201 --tcp --address ::1"),
        "v4_on_v6only": who("--port 47202 --tcp --address 127.0.0.1"),
        "v6_on_v6only": who("--port 47202 --tcp --address ::1"),
        "v4_on_dual": who("--port 47203 --tcp --address 127.0.0.1"),
        "v6_on_dual": who("--port 47203 --tcp --address ::1"),
        "ss": sh("ss -ltnH 'sport >= 47201 and sport <= 47203' 2>&1 || cat /proc/net/tcp6")[1][-1500:],
    }
    sh("systemctl stop who-ports.service")
    return res


SPOOF_SH = r"""set -e
mount -t tmpfs none /home/%(other)s
mkdir -p /home/%(other)s/user/secret
exec who-holds --json /home/%(other)s/user/secret
"""

CHROOT_SH = r"""set -e
r=$(mktemp -d)
mount -t tmpfs none $r
for d in usr run proc dev; do mkdir -p $r/$d; mount --rbind /$d $r/$d; done
for l in bin sbin lib lib64; do
  if [ -L /$l ]; then cp -P /$l $r/$l; elif [ -d /$l ]; then mkdir -p $r/$l; mount --rbind /$l $r/$l; fi
done
case "%(kind)s" in
  fifo) mkfifo $r/.flatpak-info ;;
  link) ln -s /etc/os-release $r/.flatpak-info ;;
  device) touch $r/.flatpak-info; mount --bind /dev/null $r/.flatpak-info ;;
esac
exec chroot $r /usr/bin/who-holds --json --pid 1
"""


def namespaces(user, other):
    """A caller in a user and mount namespace of its own: a descriptor that
    names a path hidden from it on the host; a process whose own mount
    namespace has a tmpfs over a host folder; a caller whose root holds a
    .flatpak-info that is a FIFO, a link or a device node."""
    res = {}
    # The other user's program, working in a folder the first cannot see.
    sh(drop(other) + ["sh", "-c", f"mkdir -p /home/{other}/user/secret"], env=user_env(other))
    sh(drop(other) + ["systemd-run", "--user", "--unit=who-secret", "--collect", "-p",
                      f"WorkingDirectory=/home/{other}/user/secret", "--", "sleep", "900"], env=user_env(other))
    time.sleep(1)
    res["secret_root"] = who(f"/home/{other}/user/secret")
    with open(f"{WORK}/spoof.sh", "w") as f:
        f.write(SPOOF_SH % {"other": other})
    os.chmod(f"{WORK}/spoof.sh", 0o755)
    res["spoof"] = dict(zip(("rc", "out"), as_desktop(user, f"unshare -Urm sh {WORK}/spoof.sh")))
    res["spoof"]["reply"] = js(res["spoof"]["out"])
    # A process of the first user whose own namespace mounts a tmpfs over a
    # host folder, and works in it.
    d = f"/home/{user}/user/nsdir"
    sh(drop(user) + ["mkdir", "-p", d], env=user_env(user))
    sh(drop(user) + ["systemd-run", "--user", "--unit=who-fakens", "--collect", "--", "unshare", "-Urm", "sh", "-c",
                     f"mount -t tmpfs none {d} && cd {d} && exec sleep 900"], env=user_env(user))
    time.sleep(1)
    res["fakens_folder"] = who(d)
    res["fakens_cgroup"] = sh(drop(user) + ["systemctl", "--user", "show", "-P", "MainPID", "who-fakens.service"], env=user_env(user))
    # A caller whose root holds a .flatpak-info that is no regular file.
    res["chroot"] = {}
    for kind in ("fifo", "link", "device"):
        with open(f"{WORK}/chroot-{kind}.sh", "w") as f:
            f.write(CHROOT_SH % {"kind": kind})
        os.chmod(f"{WORK}/chroot-{kind}.sh", 0o755)
        res["chroot"][kind] = as_desktop(user, f"unshare -Urm sh {WORK}/chroot-{kind}.sh")
    # Root's unit in machine.slice, and a system unit that is not root.
    res["machine_slice"] = sh("systemd-run --quiet --wait --pipe --collect --slice=machine.slice -- who-holds --json --pid 1")
    res["nonroot_unit_path"] = sh(["systemd-run", "--quiet", "--wait", "--pipe", "--collect", "-p", "User=nobody", "--",
                                   "python3", f"{WORK}/raw.py", "io.rouge.Who.Holders", json.dumps({"target": {"path": "/root"}})])
    res["nonroot_unit_fd"] = sh("systemd-run --quiet --wait --pipe --collect -p User=nobody -- who-holds --json /usr/lib/os-release")
    res["desktop_device_number"] = who("--device 7:0 --block", user)
    sh(drop(other) + ["systemctl", "--user", "stop", "who-secret.service"], env=user_env(other))
    sh(drop(user) + ["systemctl", "--user", "stop", "who-fakens.service"], env=user_env(user))
    return res


HOLD_OPEN_PY = r"""
import socket, sys, time
c = []
for i in range(int(sys.argv[1])):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.connect("/run/rouge/who.socket")
    c.append(s)
print("open", len(c), flush=True)
time.sleep(float(sys.argv[2]))
"""

FAKE_PY = r"""
import os, socket, sys
p, reply = sys.argv[1], sys.argv[2]
try:
    os.unlink(p)
except OSError:
    pass
l = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
l.bind(p); l.listen(4)
open(p + ".ready", "w").write("ok")
while True:
    s, _ = l.accept()
    b = b""
    while not b.endswith(b"\0"):
        x = s.recv(65536)
        if not x:
            break
        b += x
    s.sendall(reply.encode() + b"\0")
    s.close()
"""

MANY_PY = r"""
import mmap, os, resource, time
p = "%(w)s/many.bin"
with open(p, "wb") as f:
    f.write(b"x" * 4096)
resource.setrlimit(resource.RLIMIT_NOFILE, (200000, 200000))
fds = [os.open(p, os.O_RDONLY) for _ in range(150000)]
maps = []
fd = os.open(p, os.O_RDONLY)
for _ in range(30000):
    try:
        maps.append(mmap.mmap(fd, 4096, prot=mmap.PROT_READ, trackfd=False))
    except TypeError:
        maps.append(mmap.mmap(fd, 4096, prot=mmap.PROT_READ))
open("%(w)s/many-ready", "w").write(str(len(fds)) + " " + str(len(maps)))
time.sleep(900)
"""


def bounds(user):
    """Eight refused connections held open do not lock the user's desktop
    out; a reply the client cannot read is 'could not tell', never 'nothing
    holds it'; a process with 150,000 descriptors and 30,000 mappings is
    answered within the call's deadline."""
    res = {}
    with open(f"{WORK}/hold-open.py", "w") as f:
        f.write(HOLD_OPEN_PY)
    os.chmod(f"{WORK}/hold-open.py", 0o644)
    # Refused: a user service in app.slice, eight connections kept open.
    sh(drop(user) + ["systemd-run", "--user", "--unit=who-flood", "--collect", "--",
                     "python3", f"{WORK}/hold-open.py", "8", "60"], env=user_env(user))
    time.sleep(2)
    res["desktop_during_flood"] = who("--pid 1", user)
    res["desktop_holders_during_flood"] = who(f"--port {PORT}", user)
    sh(drop(user) + ["systemctl", "--user", "stop", "who-flood.service"], env=user_env(user))
    # Replies the client cannot read.
    with open(f"{WORK}/fake.py", "w") as f:
        f.write(FAKE_PY)
    res["client"] = {}
    for name, reply in (("no_list", json.dumps({"parameters": {}})),
                        ("bad_holder", json.dumps({"parameters": {"holders": [{"how": "open"}]}})),
                        ("bad_subject", json.dumps({"parameters": {"subject": {"kind": "app"}}}))):
        sock = f"{WORK}/fake-{name}.sock"
        subprocess.Popen(["python3", f"{WORK}/fake.py", sock, reply], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for _ in range(40):
            if os.path.exists(sock + ".ready"):
                break
            time.sleep(0.1)
        args = "--pid 1" if name == "bad_subject" else "/usr"
        res["client"][name] = sh(f"who-holds --socket {sock} {args}")
    sh("pkill -f fake.py")
    # Many descriptors and mappings.
    with open(f"{WORK}/many.py", "w") as f:
        f.write(MANY_PY % {"w": WORK})
    sh(f"systemd-run --unit=who-many --collect -p LimitNOFILE=200000 -- python3 {WORK}/many.py")
    for _ in range(240):
        if os.path.exists(f"{WORK}/many-ready"):
            break
        time.sleep(0.25)
    res["many_ready"] = open(f"{WORK}/many-ready").read() if os.path.exists(f"{WORK}/many-ready") else None
    t0 = time.monotonic()
    res["many_file"] = who(f"{WORK}/many.bin")
    res["many_file_ms"] = round((time.monotonic() - t0) * 1000)
    t0 = time.monotonic()
    res["many_other"] = who("/usr/lib/os-release")
    res["many_other_ms"] = round((time.monotonic() - t0) * 1000)
    rc, res["service_memory"] = sh("systemctl show -P MemoryPeak rouge-who.service")
    sh("systemctl stop who-many.service")
    return res


# --- the third round (T113): bind mounts, overlong lines, a hung FUSE ----------

BINDSELF_SH = r"""set -e
mount --bind %(d)s %(d)s
exec who-holds --json %(d)s
"""


def bindmounts(user):
    """A mount root is the whole file system only when it is one: the
    user's desktop, in a user and mount namespace of its own, bind-mounts a
    folder of its own on itself and passes it; root asks about a host bind
    mount of a subfolder, with one program working beneath it and another
    elsewhere on the same file system."""
    res = {}
    d = f"/home/{user}/user/bindme"
    sh(drop(user) + ["mkdir", "-p", d], env=user_env(user))
    with open(f"{WORK}/bindself.sh", "w") as f:
        f.write(BINDSELF_SH % {"d": d})
    os.chmod(f"{WORK}/bindself.sh", 0o755)
    rc, out = as_desktop(user, f"unshare -Urm sh {WORK}/bindself.sh")
    res["self_bind"] = {"rc": rc, "reply": js(out)}
    sh(f"mkdir -p /var/tmp/wgb/sub /var/tmp/wgb/other {WORK}/bindpt && mount --bind /var/tmp/wgb/sub {WORK}/bindpt")
    sh("systemd-run --unit=who-bind-out --collect -p WorkingDirectory=/var/tmp/wgb/other -- sleep 900")
    sh(f"systemd-run --unit=who-bind-in --collect -p WorkingDirectory={WORK}/bindpt -- sleep 900")
    time.sleep(1)
    res["host_bind"] = who(f"{WORK}/bindpt")
    rc, res["fs"] = sh(f"stat -f -c %T /var/tmp/wgb/other {WORK}/bindpt; grep ' {WORK}/bindpt ' /proc/1/mountinfo")
    sh("systemctl stop who-bind-out.service who-bind-in.service")
    sh(f"umount {WORK}/bindpt")
    return res


# A file and folders deeper than readlink can say (18 levels of 250
# newlines; maps shows each newline as four bytes). One process per way of
# holding: "map" maps the file and closes it, "fd" keeps it open, "cwd"
# works in the deepest folder, "dups" keeps the deepest folder open 3,000
# times. Nothing else of the tree is kept open.
DEEP_PY = r"""
import mmap, os, resource, sys, time
mode, top, ready = sys.argv[1:4]
soft, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
resource.setrlimit(resource.RLIMIT_NOFILE, (min(hard, 8192), hard))
os.makedirs(top, exist_ok=True)
d = os.open(top, os.O_RDONLY | os.O_DIRECTORY)
name = "\n" * 250
for _ in range(18):
    try:
        os.mkdir(name, dir_fd=d)
    except FileExistsError:
        pass
    n = os.open(name, os.O_RDONLY | os.O_DIRECTORY, dir_fd=d)
    os.close(d)
    d = n
f = os.open("f-" + mode, os.O_CREAT | os.O_RDWR, 0o644, dir_fd=d)
os.write(f, b"x" * 4096)
keep = []
if mode == "map":
    # trackfd=False: Python's mmap would keep a descriptor of its own.
    try:
        keep.append(mmap.mmap(f, 4096, prot=mmap.PROT_READ, trackfd=False))
    except TypeError:
        keep.append(mmap.mmap(f, 4096, prot=mmap.PROT_READ))
    os.close(f)
elif mode == "fd":
    pass
elif mode == "cwd":
    os.fchdir(d)
    os.close(f)
elif mode == "dups":
    os.close(f)
    keep = [os.dup(d) for _ in range(3000)]
if mode != "dups":
    os.close(d)
open(ready, "w").write(str(os.getpid()))
time.sleep(900)
"""

DEEP_MOUNT_PY = r"""
import ctypes, os, sys, time
os.makedirs(sys.argv[1], exist_ok=True)
os.chdir(sys.argv[1])
name = " " * 250
for _ in range(20):
    os.mkdir(name)
    os.chdir(name)
os.mkdir("m")
libc = ctypes.CDLL(None, use_errno=True)
if libc.mount(b"who-deep", b"m", b"tmpfs", 0, None) != 0:
    raise OSError(ctypes.get_errno(), "mount")
open(sys.argv[2], "w").write(str(os.getpid()))
time.sleep(900)
"""


def longlines(user, other):
    """One user's process must not fail everyone's answers, and a holder
    too deep to be named by path is never left out: the second user has a
    file whose path holds 4,500 newlines (each shown as four bytes in maps)
    mapped by one process, open in a second, and the folder holding it is a
    third's working folder, all deeper than a path can say; in a user
    and mount namespace of its own it mounts a tmpfs at a mount point of
    5,000 spaces' depth (each shown as four bytes in mountinfo). Then root
    and the first user's desktop ask about mounts and folders."""
    res = {}
    with open(f"{WORK}/deep.py", "w") as f:
        f.write(DEEP_PY)
    with open(f"{WORK}/deep-mount.py", "w") as f:
        f.write(DEEP_MOUNT_PY)
    os.chmod(f"{WORK}/deep.py", 0o644)
    os.chmod(f"{WORK}/deep-mount.py", 0o644)
    deep = f"/home/{other}/user/deep"
    for name, cmd in (("deep-map", ["python3", f"{WORK}/deep.py", "map", deep]),
                      ("deep-fd", ["python3", f"{WORK}/deep.py", "fd", deep]),
                      ("deep-cwd", ["python3", f"{WORK}/deep.py", "cwd", deep]),
                      ("deep-mount", ["unshare", "-Urm", "python3", f"{WORK}/deep-mount.py", f"/home/{other}/user/deepmnt"])):
        ready = f"/home/{other}/user/{name}-ready"
        sh(f"rm -f {ready}")
        sh(drop(other) + ["systemd-run", "--user", f"--unit=who-{name}", "--collect", "--", *cmd, ready], env=user_env(other))
        for _ in range(60):
            if os.path.exists(ready):
                break
            time.sleep(0.25)
        res[f"{name}_ready"] = os.path.exists(ready)
        if os.path.exists(ready):
            pid = open(ready).read().strip()
            if name in ("deep-map", "deep-mount"):
                rc, res[f"{name}_longest_line"] = sh(f"awk '{{ if (length($0) > n) n = length($0) }} END {{ print n }}' "
                                                     f"/proc/{pid}/{'maps' if name == 'deep-map' else 'mountinfo'}")
            # 0 if readlink could say the path: the test needs it not to.
            what = {"deep-fd": "fd/*", "deep-cwd": "cwd"}.get(name)
            if what:
                rc, res[f"{name}_readlink"] = sh(f"for l in /proc/{pid}/{what}; do readlink $l >/dev/null 2>&1 || echo long; done | sort -u")
    res["deep_folder_root"] = who(f"/home/{other}/user/deep")
    res["nest_mount_root"] = who(f"{WORK}/nest/inner")
    res["mount_desktop"] = who(f"/home/{user}/user/who/mnt", user)
    res["folder_desktop"] = who(f"/home/{user}/user/who", user)
    for name in ("deep-map", "deep-fd", "deep-cwd", "deep-mount"):
        sh(drop(other) + ["systemctl", "--user", "stop", f"who-{name}.service"], env=user_env(other))
    sh(f"rm -rf /home/{other}/user/deep /home/{other}/user/deepmnt")
    return res


# --- one user's processes cost their own budget, not the call (T113) ---------

HEAVY_PY = r"""
import os, resource, sys, time
p, n, ready = sys.argv[1], int(sys.argv[2]), sys.argv[3]
soft, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
n = min(n, hard - 100)
resource.setrlimit(resource.RLIMIT_NOFILE, (n + 100, hard))
fd = os.open(p, os.O_RDONLY)
fds = [os.dup(fd) for _ in range(n - 1)]
open(ready, "w").write(str(len(fds) + 1))
time.sleep(900)
"""

# In a user and mount namespace of its own: a tmpfs over a folder of the
# user's, the host's same deep path mirrored in it, and 3,000 files there
# mapped (3,000 paths that look like host paths).
MIRROR_PY = r"""
import ctypes, mmap, os, resource, sys, time
top, ready = sys.argv[1], sys.argv[2]
soft, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
resource.setrlimit(resource.RLIMIT_NOFILE, (min(hard, 8192), hard))
libc = ctypes.CDLL(None, use_errno=True)
if libc.mount(b"who-mirror", top.encode(), b"tmpfs", 0, None) != 0:
    raise OSError(ctypes.get_errno(), "mount")
d = top
for _ in range(10):
    d = os.path.join(d, "m" * 200)
os.makedirs(d)
keep = []
for i in range(3000):
    p = os.path.join(d, f"f{i}")
    with open(p, "wb") as f:
        f.write(b"x" * 4096)
    fd = os.open(p, os.O_RDONLY)
    # trackfd=False: Python's mmap would keep a descriptor of its own.
    try:
        keep.append(mmap.mmap(fd, 4096, prot=mmap.PROT_READ, trackfd=False))
    except TypeError:
        keep.append(mmap.mmap(fd, 4096, prot=mmap.PROT_READ))
    os.close(fd)
open(ready, "w").write(str(len(keep)))
time.sleep(900)
"""


def budgets(user, other):
    """The second user's processes cost their own budget, never the call:
    a folder too deep to name kept open 3,000 times, 3,000 mappings in a
    namespace of its own at paths that mirror the host's, and three
    processes with 120,000 descriptors each. Meanwhile root and the first
    user's desktop ask about folders of their own, at the same time."""
    res = {}
    for name, script in (("deep", DEEP_PY), ("mirror", MIRROR_PY), ("heavy", HEAVY_PY)):
        with open(f"{WORK}/{name}.py", "w") as f:
            f.write(script)
        os.chmod(f"{WORK}/{name}.py", 0o644)
    home = f"/home/{other}/user"
    mirror = f"{home}/mirror"
    # The same deep path on the host, beneath the folder the tmpfs covers.
    sh(drop(other) + ["python3", "-c", f"import os; os.makedirs({mirror!r} + ('/' + 'm' * 200) * 10, exist_ok=True)"])
    sh(drop(other) + ["truncate", "-s", "4096", f"{home}/heavy.bin"])
    units = [("who-b-dups", ["python3", f"{WORK}/deep.py", "dups", f"{home}/bdeep"]),
             ("who-b-mirror", ["unshare", "-Urm", "python3", f"{WORK}/mirror.py", mirror])]
    units += [(f"who-b-heavy{i}", ["python3", f"{WORK}/heavy.py", f"{home}/heavy.bin", "120000"]) for i in range(3)]
    res["ready"] = {}
    for unit, cmd in units:
        ready = f"{home}/{unit}-ready"
        sh(f"rm -f {ready}")
        sh(drop(other) + ["systemd-run", "--user", f"--unit={unit}", "--", *cmd, ready], env=user_env(other))
        for _ in range(480):
            if os.path.exists(ready):
                break
            time.sleep(0.25)
        res["ready"][unit] = open(ready).read().strip() if os.path.exists(ready) else None
        if res["ready"][unit] is None:
            rc, res.setdefault("not_ready", {})[unit] = sh(f"journalctl _UID={uid_of(other)} --no-pager -n 30 -o cat | tail -c 3000")
    # The folders asked about, each with a holder of its own.
    sh(f"mkdir -p {WORK}/b-root")
    sh(f"systemd-run --unit=who-b-root --collect -p WorkingDirectory={WORK}/b-root -- sleep 900")
    sh(drop(user) + ["mkdir", "-p", f"/home/{user}/user/b-desk"], env=user_env(user))
    sh(drop(user) + ["systemd-run", "--user", "--unit=who-b-desk", "--collect", "-p", f"WorkingDirectory=/home/{user}/user/b-desk",
                     "--", "sleep", "900"], env=user_env(user))
    time.sleep(1)

    def timed(key, args, u=None):
        t0 = time.monotonic()
        r = who(args, u)
        r["ms"] = round((time.monotonic() - t0) * 1000)
        res[key] = r
    ts = [threading.Thread(target=timed, args=("root_folder", f"{WORK}/b-root")),
          threading.Thread(target=timed, args=("desktop_folder", f"/home/{user}/user/b-desk", user))]
    for t in ts:
        t.start()
    for t in ts:
        t.join()
    timed("root_ancestor", home)
    rc, res["service_memory"] = sh("systemctl show -P MemoryPeak rouge-who.service")
    for unit, _ in units:
        sh(drop(other) + ["systemctl", "--user", "stop", f"{unit}.service"], env=user_env(other))
    sh("systemctl stop who-b-root.service")
    sh(drop(user) + ["systemctl", "--user", "stop", "who-b-desk.service"], env=user_env(user))
    sh(f"rm -rf {home}/bdeep {mirror} {home}/heavy.bin")
    return res


# A FUSE file system that answers while it is set up, then stops answering:
# what a network share does when its server is slow or gone. Root mounts it
# (the kernel's FUSE protocol over /dev/fuse, written by hand: no library).
FUSE_PY = r"""
import ctypes, os, struct, sys
target, ready = sys.argv[1], sys.argv[2]
fd = os.open("/dev/fuse", os.O_RDWR)
libc = ctypes.CDLL(None, use_errno=True)
opts = f"fd={fd},rootmode=40755,user_id=0,group_id=0,default_permissions,allow_other".encode()
if libc.mount(b"who-fuse", target.encode(), b"fuse.whotest", 0, opts) != 0:
    raise OSError(ctypes.get_errno(), "mount")
DIR = 0o040755
def attr(ino):
    # fuse_attr: ino size blocks atime mtime ctime (u64), 3 nsec, mode nlink
    # uid gid rdev blksize flags (u32)
    return struct.pack("<6Q3I7I", ino, 0, 0, 0, 0, 0, 0, 0, 0, DIR, 2, 0, 0, 0, 4096, 0)
def reply(unique, err=0, body=b""):
    os.write(fd, struct.pack("<IiQ", 16 + len(body), err, unique) + body)
while True:
    try:
        req = os.read(fd, 1 << 20)
    except OSError:
        break
    ln, op, unique, node = struct.unpack_from("<IIQQ", req)
    body = req[40:]
    if op == 26:  # INIT
        reply(unique, 0, struct.pack("<IIIIHHIIHHII6I", 7, 31, 0, 0, 1, 1, 4096, 1, 1, 0, 0, 0, *([0] * 6)))
        open(ready, "w").write(str(os.getpid()))
    elif op == 3:  # GETATTR
        reply(unique, 0, struct.pack("<QII", 86400, 0, 0) + attr(node))
    elif op == 1:  # LOOKUP: only "sub", a folder
        if body.rstrip(b"\0") == b"sub":
            reply(unique, 0, struct.pack("<QQQQII", 2, 0, 86400, 86400, 0, 0) + attr(2))
        else:
            reply(unique, -2)
    elif op == 34:  # ACCESS
        reply(unique, 0)
    elif op in (2, 42, 36):  # FORGET, BATCH_FORGET, INTERRUPT: no reply
        pass
    else:
        reply(unique, -38)
"""


def hung_fuse():
    """A FUSE file system mounted at /run/wg/fuse, with a folder `sub`; a
    system unit works in `sub`, and another works in it from a mount
    namespace of its own; then the file system's server stops (SIGSTOP).
    Asked then: the mount point (an answer by identity and device), the
    folder that holds the mount point, and a path beneath it named by root
    (refused at once: the service does not look into it). Each with a
    bound of 30 s: a call that blocked would show as a timeout."""
    res = {}
    mnt, ready = f"{WORK}/fuse", f"{WORK}/fuse-ready"
    rc, res["fusermount3"] = sh("stat -c '%A %U' /usr/bin/fusermount3 2>&1; grep -s user_allow_other /etc/fuse.conf || echo 'no user_allow_other'")
    with open(f"{WORK}/fuse.py", "w") as f:
        f.write(FUSE_PY)
    os.makedirs(mnt, exist_ok=True)
    srv = subprocess.Popen(["python3", f"{WORK}/fuse.py", mnt, ready], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    try:
        for _ in range(40):
            if os.path.exists(ready):
                break
            time.sleep(0.25)
        res["mounted"] = os.path.exists(ready)
        if not res["mounted"]:
            srv.kill()
            res["server_error"] = srv.stderr.read().decode()[-2000:]
            return res
        sh(f"systemd-run --unit=who-fuse-in --collect -p WorkingDirectory={mnt}/sub -- sleep 900", timeout=30)
        sh(f"systemd-run --unit=who-fuse-ns --collect -- unshare -m --propagation slave sh -c 'cd {mnt}/sub && exec sleep 900'", timeout=30)
        time.sleep(1)
        srv.send_signal(19)  # SIGSTOP: every request from now on waits
        def timed(fn):
            t0 = time.monotonic()
            try:
                r = fn()
            except subprocess.TimeoutExpired:
                r = {"rc": "timeout", "reply": {}}
            r["ms"] = round((time.monotonic() - t0) * 1000)
            return r
        def ask(cmd):
            rc, out = sh(cmd, timeout=30)
            return {"rc": rc, "reply": js(out)}
        res["mount_point"] = timed(lambda: ask(f"who-holds --json {mnt}"))
        res["parent_folder"] = timed(lambda: ask(f"who-holds --json {WORK}"))
        with open(f"{WORK}/raw.py", "w") as f:
            f.write(RAW)
        res["beneath_by_root"] = timed(lambda: ask(f"python3 {WORK}/raw.py io.rouge.Who.Holders '{json.dumps({'target': {'path': mnt + '/sub/nothere'}})}'"))
        res["port_meanwhile"] = timed(lambda: ask(f"who-holds --json --port {PORT}"))
    finally:
        srv.send_signal(18)  # SIGCONT
        sh("systemctl stop who-fuse-in.service who-fuse-ns.service", timeout=60)
        sh(f"umount -l {mnt}", timeout=60)
        srv.kill()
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
    # The service's own mount namespace (item 5 of the review round): it
    # differs from PID 1's, the test mount has another ID there, and the
    # mount lookups use PID 1's table and the caller's descriptors.
    who("--pid 1")
    rc, pid = sh("systemctl show -P MainPID rouge-who.service")
    res["service_pid"] = pid
    rc, res["ns"] = sh(f"readlink /proc/{pid}/ns/mnt /proc/1/ns/mnt")
    rc, res["test_mount_ids_init"] = sh("grep ' /home/[^ ]*/user/who/mnt ' /proc/1/mountinfo | cut -d' ' -f1,5")
    rc, res["test_mount_ids_service"] = sh(f"grep ' /home/[^ ]*/user/who/mnt ' /proc/{pid}/mountinfo | cut -d' ' -f1,5")
    rc, res["user"] = sh(f"stat -c %U /proc/{pid}; grep -E '^(Uid|Cap(Eff|Prm|Bnd|Amb))' /proc/{pid}/status")
    rc, res["protect"] = sh("systemctl show -p ProtectSystem -p ProtectHome -p DevicePolicy -p MemoryHigh -p MemoryMax "
                            "-p SystemCallFilter rouge-who.service | cut -c1-600")
    # The system units that run as a user other than root, today.
    units = set()
    for p in glob.glob("/proc/[0-9]*"):
        try:
            uid = int([l for l in open(f"{p}/status") if l.startswith("Uid:")][0].split()[1])
            cg = [l[3:].strip() for l in open(f"{p}/cgroup") if l.startswith("0::")][0]
        except (OSError, IndexError, ValueError):
            continue
        if uid != 0 and cg.startswith("/system.slice/"):
            try:
                name = pwd.getpwuid(uid).pw_name
            except KeyError:
                name = str(uid)
            units.add(f"{cg.split('/')[-1] if cg.count('/') == 2 else cg[len('/system.slice/'):]} as {name}")
    res["unprivileged_system_units"] = sorted(units)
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
    step("disks", disks)
    step("families", families)
    step("namespaces", lambda: namespaces(user, other))
    step("bounds", lambda: bounds(user))
    step("bindmounts", lambda: bindmounts(user))
    step("longlines", lambda: longlines(user, other))
    step("budgets", lambda: budgets(user, other))
    step("fuse", hung_fuse)
    step("unit", unit)
    disks_down()
    sh(drop(user) + ["systemctl", "--user", "stop", "who-app.service", "who-standin.service"], env=user_env(user))
    sh(drop(other) + ["systemctl", "--user", "stop", "who-other.service"], env=user_env(other))
    sh(f"umount /home/{user}/user/who/mnt")
    print(json.dumps(OUT))


if __name__ == "__main__":
    main()
