#!/usr/bin/env python3
"""One dev environment against real rootless Podman (task T2353; spec 43;
os/services/environments/README.md, "Tests").

    sudo python3 -I os/tests/environment-engine.py BUILT

BUILT holds `rouge-env`, `rouge-person-net` and `rouge-session` (that one static),
built for this machine. A
Linux machine with systemd, rootless Podman and newuidmap, never a computer
that somebody uses: it makes an account, puts the two programs under
/usr/libexec and writes that account's file under /run/rouge, and takes all of
it away at the end. It refuses to start where any of these is there already.

The environment's image is made here from the machine's own programs, so no
network outside is needed. EE39 (the installed
Terminal) needs Rouge's image, with its Flatpak; elsewhere it says it is skipped. EE1 to EE73; one line each, exit 1 when one failed.

EE42 to EE48 are the first environment, Settings' calls and the download of the
image (T2867). Their image comes from a registry that the test serves itself,
in the person's network. EE49 is the list of images to choose from and EE50 the
installed apps that ask to run commands (T2937). The download starts when the
environment is made (T2986): EE42, EE43 and EE51. EE52 is folders changed
while an engine runs for nobody, and what `List` says of it (T3015). EE53 is the person's account name in the
environment and EE54 a linked app's terminal that is gone (T2988). EE55 is a
download that receives nothing, and one whose connection dies without a word;
EE56 one that loses its network (T3010). EE57 and EE58 are `Watch` (T3127),
EE59 an environment with no folder (T3152).
EE60 to EE62 are the home and Homebrew kept outside the container and Remove,
EE63 to EE65 the move of an environment from before, EE66 to EE68 Rebuild
EE69 a start with every small file but the record gone, and EE70 to EE73 the
points of the reviews (T3153). EE65, EE68 and parts of EE67 need `rouge-env-cuts` in BUILT: `rouge-env`
built with the feature `cuts`.
`ONLY=EE57,EE58` in the environment runs these alone, after the setup.
"""
import fcntl
import glob
import importlib.util
import json
import os
import pwd
import re
import select
import shutil
import signal
import socket
import subprocess
import sys
import threading
import time
import traceback

ROOT = os.path.dirname(os.path.dirname(os.path.realpath(__file__)))
USER, UID = "t2353env", 52353
HOME = f"/home/{USER}"
USERDIR, WORK, SECOND, PRIVATE = f"{HOME}/files", f"{HOME}/files/work", f"{HOME}/files/second", f"{HOME}/files/private"
RUNTIME = f"/run/user/{UID}"
ENV_PROG = "/usr/libexec/rouge-environments/rouge-env"
NET_PROG = "/usr/libexec/rouge-person-net/rouge-person-net"
HOLDER = "/usr/libexec/rouge-environments/rouge-session"
ASKED = f"{RUNTIME}/rouge-environments/sessions.sock"
ACCOUNT = f"/run/rouge/accounts-list/{UID}.json"
# The network's element's settings of Podman, where the image has them.
NETCONF = "/usr/share/rouge/person-net/containers.conf"
UNITS = f"{HOME}/.config/systemd/user"
TMP = "/run/t2353-test"
BINS = ["sh", "id", "cat", "ls", "sleep", "find", "touch", "readlink", "stat", "chmod", "ip", "socat", "sudo", "stty", "seq", "ln", "env", "getent", "nohup", "cp", "mkdir", "rm"]
IMAGE = "localhost/env-test"
# The same with no `cp`: nothing of it can be kept outside its container.
NOCP = "localhost/env-nocp"
# Where the image names the image of a new environment, and the test's registry.
NAMED = "/usr/share/rouge-environments/image"
PORT = 5353
FETCHED = f"127.0.0.1:{PORT}/env-test:1"
OTHER_IMAGE = f"127.0.0.1:{PORT}/env-test:2"
# The default is not the first: order and default are two things.
LIST = f"rouge-environment-image 2\nother {OTHER_IMAGE} Other 2\ntest {FETCHED} Test 1\ndefault test\n"
INSECURE = "/etc/containers/registries.conf.d/t2353.conf"
# Where the network's service says what the line is.
NETWORK = "/run/rouge/network/state.json"
MARK = f"{HOME}/config/environments/first-made"
FAILED = []


def sh(cmd, timeout=180, env=None):
    r = subprocess.run(cmd, shell=isinstance(cmd, str), capture_output=True, text=True, timeout=timeout, env=env,
                       stdin=subprocess.DEVNULL)
    return r.returncode, (r.stdout + r.stderr).strip()


def as_user(args, timeout=180):
    env = {"PATH": "/usr/bin:/usr/sbin", "HOME": HOME, "USER": USER, "XDG_RUNTIME_DIR": RUNTIME,
           "DBUS_SESSION_BUS_ADDRESS": f"unix:path={RUNTIME}/bus"}
    pre = ["setpriv", f"--reuid={UID}", f"--regid={pwd.getpwnam(USER).pw_gid}", "--init-groups", "--"]
    return sh(pre + list(args), timeout=timeout, env=env)


def env_cmd(*args, timeout=180):
    return as_user([ENV_PROG, *args], timeout=timeout)


def ctl(*args):
    return as_user(["systemctl", "--user", *args])


def check(name, checks, evidence=None):
    bad = [k for k, v in checks.items() if v is not True]
    ok = bool(checks) and not bad
    print(f"{'PASS' if ok else 'FAIL'} {name}: {len(checks) - len(bad)}/{len(checks)}", flush=True)
    if not ok:
        FAILED.append(name)
        for k in bad:
            print(f"  not so: {k}")
        print("  " + json.dumps(evidence, default=str)[:3000])


def guard(name, fn):
    if os.environ.get("ONLY") and name not in os.environ["ONLY"].split(","):
        return
    try:
        fn()
    except Exception:  # noqa: BLE001 - said as a failed test
        check(name, {"the test ran": False}, traceback.format_exc()[-2000:])


def write(path, text, uid=UID, mode=0o644):
    with open(path, "w") as f:
        f.write(text)
    os.chown(path, uid, -1)
    os.chmod(path, mode)


def folder(path):
    if not os.path.isdir(path):
        os.mkdir(path)
        os.chown(path, UID, pwd.getpwnam(USER).pw_gid)


def dev_mode(on):
    write(ACCOUNT, json.dumps({"version": 1, "accounts": [{"own": True, "dev_mode": on}]}), uid=0)


def setup(built):
    for p in (NET_PROG, ENV_PROG, HOLDER, ACCOUNT, NETCONF, NAMED, INSECURE, NETWORK):
        if os.path.lexists(p):
            sys.exit(f"{p} is there already: not a machine for this test, or another run of it")
    try:
        pwd.getpwnam(USER)
        sys.exit(f"the account {USER} is there already")
    except KeyError:
        pass
    rc, out = sh(["useradd", "--uid", str(UID), "--create-home", USER])
    if rc:
        sys.exit(f"useradd: {out}")
    os.chmod(HOME, 0o700)
    for d in (USERDIR, WORK, SECOND, PRIVATE, f"{HOME}/config", f"{HOME}/apps"):
        folder(d)
    # What may be seen, and what may not.
    for path in (f"{WORK}/MARK-work", f"{SECOND}/MARK-second", f"{PRIVATE}/MARK-private", f"{USERDIR}/MARK-user",
                 f"{HOME}/config/MARK-config", f"{HOME}/apps/MARK-apps", f"{HOME}/MARK-home"):
        write(path, "x")
    os.symlink(PRIVATE, f"{WORK}/link-out")
    os.symlink("../private", f"{WORK}/link-up")
    for prog, src in ((NET_PROG, "rouge-person-net"), (ENV_PROG, "rouge-env"), (HOLDER, "rouge-session")):
        os.makedirs(os.path.dirname(prog), exist_ok=True)
        shutil.copy(os.path.join(built, src), prog)
        os.chmod(prog, 0o755)
    if os.path.exists(os.path.join(built, "rouge-env-cuts")):
        shutil.copy(os.path.join(built, "rouge-env-cuts"), CUTS)
        os.chmod(CUTS, 0o755)
    os.makedirs(os.path.dirname(NETCONF), exist_ok=True)
    shutil.copy(f"{ROOT}/person-net/containers.conf", NETCONF)
    os.chmod(NETCONF, 0o644)
    os.makedirs(os.path.dirname(ACCOUNT), exist_ok=True)
    dev_mode(True)
    rc, out = sh(["systemctl", "start", f"user@{UID}.service"])
    if rc:
        sys.exit(f"user@{UID}: {out}")
    for d in (f"{HOME}/.config", f"{HOME}/.config/systemd", UNITS):
        folder(d)
    units = f"{ROOT}/services/environments/units"
    for unit in glob.glob(f"{units}/rouge-environments-engine@.*") + glob.glob(f"{units}/rouge-environments-sessions.*") + glob.glob(f"{units}/rouge-environments-commands.socket") + glob.glob(f"{units}/rouge-environments-first.*"):
        write(f"{UNITS}/{os.path.basename(unit)}", open(unit).read())
    ctl("daemon-reload")
    os.makedirs(TMP, mode=0o755, exist_ok=True)
    make_image(f"{TMP}/image.tar")
    for path, text in ((NAMED, LIST),
                       (INSECURE, f'[[registry]]\nlocation = "127.0.0.1:{PORT}"\ninsecure = true\n')):
        os.makedirs(os.path.dirname(path), exist_ok=True)
        write(path, text, uid=0)
    # No first environment in the other tests: EE42 takes the mark away.
    for d in (f"{HOME}/config/environments",):
        folder(d)
    write(MARK, "")


def start_network():
    """The person's holder, as the image starts it."""
    for name in ("rouge-person-net.service", "rouge-person-net.socket"):
        write(f"{UNITS}/{name}", open(f"{ROOT}/person-net/units/{name}").read())
    ctl("daemon-reload")
    rc, out = ctl("start", "rouge-person-net.socket", "rouge-person-net.service")
    if rc:
        raise RuntimeError(f"no network of the person: {out}")


def make_image(tar):
    """A root file system from this machine's own programs."""
    root = f"{TMP}/rootfs"
    files = set()
    # sudo's own parts, with a PAM service that asks nothing.
    plugins = ["/usr/libexec/sudo/sudoers.so", glob.glob("/usr/lib*/security/pam_permit.so")[0]]
    for b in BINS + plugins:
        path = b if b.startswith("/") else shutil.which(b, path="/usr/bin:/usr/sbin")
        files.add((path, b if b.startswith("/") else f"/usr/bin/{b}"))
        for lib in re.findall(r"(/\S+\.so[^\s'`]*)(?= \(0x)", sh(["ldd", path])[1]):
            files.add((lib, lib))
    files |= {(lib, lib) for lib in glob.glob("/usr/libexec/sudo/libsudo_util.so*")}
    for src, dst in files:
        os.makedirs(os.path.dirname(root + dst), exist_ok=True)
        shutil.copy(src, root + dst)
    for d in ("bin", "sbin", "lib", "lib64"):
        if not os.path.lexists(f"{root}/{d}") and os.path.islink(f"/{d}"):
            os.symlink(os.readlink(f"/{d}"), f"{root}/{d}")
    for d in ("proc", "dev", "sys", "tmp", "etc", "run", "m", "root"):
        os.makedirs(f"{root}/{d}", exist_ok=True)
    pam = "".join(f"{k} required pam_permit.so\n" for k in ("auth", "account", "password", "session"))
    for path, text, mode in (
            ("etc/passwd", "root:x:0:0::/root:/bin/sh\ndev:x:1000:1000::/tmp:/bin/sh\n", 0o644),
            ("etc/group", "root:x:0:\ndev:x:1000:\n", 0o644),
            ("etc/sudoers", "ALL ALL=(ALL) NOPASSWD: ALL\n", 0o440),
            ("etc/pam.d/sudo", pam, 0o644), ("etc/pam.d/sudo-i", pam, 0o644), ("etc/pam.d/other", pam, 0o644)):
        os.makedirs(os.path.dirname(f"{root}/{path}"), exist_ok=True)
        with open(f"{root}/{path}", "w") as f:
            f.write(text)
        os.chmod(f"{root}/{path}", mode)
    os.chmod(f"{root}/usr/bin/sudo", 0o4755)
    os.chmod(f"{root}/tmp", 0o1777)
    # What the image has in the two folders that are kept outside containers.
    os.makedirs(f"{root}/home/linuxbrew", exist_ok=True)
    for path in ("root/.from-image", "home/linuxbrew/from-image"):
        with open(f"{root}/{path}", "w") as f:
            f.write("image\n")
    os.symlink("/etc", f"{root}/root/link-of-image")
    subprocess.run(["tar", "-C", root, "--owner=0", "--group=0", "--numeric-owner", "-cf", tar, "."], check=True)
    os.chmod(tar, 0o644)
    nocp = f"{os.path.dirname(tar)}/nocp.tar"
    subprocess.run(["tar", "-C", root, "--owner=0", "--group=0", "--numeric-owner", "--exclude=./usr/bin/cp", "-cf", nocp, "."], check=True)
    os.chmod(nocp, 0o644)


def create(name, *folders):
    args = ["create", "--name", name, "--image", IMAGE]
    for f in folders:
        args += ["--folder", f]
    rc, out = env_cmd(*args)
    if rc or not re.fullmatch(r"[0-9a-f]{12}", out):
        raise RuntimeError(f"create {name}: {rc} {out}")
    return out


def engine_socket(env):
    """Starts the engine and loads the test's image into it."""
    rc, url = env_cmd("socket", env)
    if rc:
        raise RuntimeError(f"socket {env}: {url}\n{journal(env)}")
    rc, out = podman(env, "image", "exists", IMAGE)
    if rc:
        rc, out = podman(env, "import", f"{TMP}/image.tar", IMAGE)
        if rc:
            raise RuntimeError(f"import: {out}\n{journal(env)}")
    return url


def podman(env, *args):
    return as_user(["podman", "--url", f"unix://{RUNTIME}/rouge-environments/engine-{env}.sock", *args])


def journal(env):
    return sh(f"journalctl _UID={UID} -o cat --no-pager | grep -v '^$' | tail -30")[1]


def engine_pid(env):
    """The process of the engine's Podman service, by its socket's unit."""
    _, out = ctl("show", "-p", "ControlGroup", "--value", f"rouge-environments-engine@{env}.service")
    for procs in glob.glob(f"/sys/fs/cgroup{out}/**/cgroup.procs", recursive=True) if out else []:
        for pid in open(procs).read().split():
            try:
                cmd = open(f"/proc/{pid}/cmdline", "rb").read().split(b"\0")
            except OSError:
                continue
            if b"service" in cmd and cmd[0].endswith(b"podman"):
                return int(pid)
    return None


def network_pid(env):
    """A process that stays in the network the engine was started in. Podman's
    own may not: it takes its threads, the first one too, into the networks it
    makes for containers."""
    return int(ctl("show", "-p", "MainPID", "--value", f"rouge-environments-engine@{env}.service")[1])


def unit_processes(env):
    _, out = ctl("show", "-p", "ControlGroup", "--value", f"rouge-environments-engine@{env}.service")
    found = []
    for procs in glob.glob(f"/sys/fs/cgroup{out}/**/cgroup.procs", recursive=True) if out else []:
        try:
            found += open(procs).read().split()
        except OSError:
            pass  # the group has just gone, and its processes with it
    return found


def alive(pid):
    """What a process is, or nothing when it has ended."""
    try:
        status = open(f"/proc/{pid}/status").read()
        cmd = open(f"/proc/{pid}/cmdline", "rb").read().replace(b"\0", b" ").decode(errors="replace")
    except OSError:
        return None
    return None if "State:\tZ" in status or "State:\tX" in status else cmd[:200]


def state_of(env):
    rows = json.loads(env_cmd("list")[1])
    return next((r for r in rows if r["id"] == env), None)


# --- the tests ------------------------------------------------------------------

def ee1():
    """No network of the person: no engine, and nothing of it runs."""
    env = create("no-network", WORK)
    began = time.monotonic()
    rc, out = env_cmd("socket", env, timeout=120)
    took = time.monotonic() - began
    state = ctl("is-active", f"rouge-environments-engine@{env}.service")[1]
    sock = ctl("is-active", f"rouge-environments-engine@{env}.socket")[1]
    said = out
    ctl("start", f"rouge-environments-engine@{env}.service")
    time.sleep(33)
    state2 = ctl("is-active", f"rouge-environments-engine@{env}.service")[1]
    ctl("stop", f"rouge-environments-engine@{env}.socket", f"rouge-environments-engine@{env}.service")
    podmans = sh(f"pgrep -u {USER} -x 'podman|conmon|crun|catatonit' -a")[1]
    check("EE1 without the person's network the engine does not start", {
        "the command fails and says so": rc != 0 and "did not start" in out,
        "rouge-env says that it is the network": "rouge-person-net" in said,
        "the unit alone does not run either": state2 != "active",
        "no unit is left": state != "active" and sock != "active",
        "no engine and no container runs": podmans == "",
    }, {"rc": rc, "out": out, "took": took, "state": [state, sock], "processes": podmans, "journal": journal(env)})


def ee2(env):
    """Engine and containers are in the person's network."""
    url = engine_socket(env)
    rc, out = env_cmd("run", env, "--", "readlink", "/proc/self/ns/net")
    pid = engine_pid(env)
    engine = os.readlink(f"/proc/{pid}/ns/net") if pid else None
    computer = os.readlink("/proc/1/ns/net")
    # A program of the computer that listens on localhost, and one in the
    # engine's network, which shows that the probe can reach a listener.
    listener = socket.socket()
    listener.bind(("127.0.0.1", 0))
    listener.listen()
    port = listener.getsockname()[1]
    reached = []
    threading.Thread(target=lambda: reached.append(listener.accept()), daemon=True).start()
    connect = f"exec 3<>/dev/tcp/127.0.0.1/{port}"
    probe = env_cmd("run", env, "--", "sh", "-c", connect)
    time.sleep(0.3)
    listener.close()
    inside = subprocess.Popen(
        ["nsenter", "-t", str(pid), "-n", sys.executable, "-I", "-c",
         "import socket; s = socket.socket(); s.bind(('127.0.0.1', " + str(port) + ")); s.listen(); "
         "s.settimeout(30); print('ready', flush=True); s.accept()"], stdout=subprocess.PIPE, text=True)
    inside.stdout.readline()
    control = env_cmd("run", env, "--", "sh", "-c", connect)
    inside_saw = inside.wait(timeout=40) == 0
    check("EE2 the engine and its container are in one network, which is not the computer's", {
        "a command ran": rc == 0 and out.startswith("net:["),
        "the engine is in the same network": out == engine,
        "it is not the computer's": engine not in (None, computer),
        "a listener in that network is reached": control[0] == 0 and inside_saw,
        "the computer's localhost is not reached": probe[0] != 0 and not reached,
    }, {"url": url, "container": out, "engine": engine, "computer": computer, "probe": probe, "control": control})


def marks(env, *mount):
    """The MARK files that a container with `mount` at /m finds there."""
    rc, out = podman(env, "run", "--rm", "--pull=never", "--network=host", "--privileged", "--pid=host", *mount, IMAGE, "sh",
                     "-c", "find /m -name 'MARK-*' 2>/dev/null; true")
    return rc, sorted({os.path.basename(line) for line in out.splitlines() if "/MARK-" in line}), out[-300:]


def ee3(env, other):
    """Through the engine nothing outside the environment's folders is seen."""
    allowed = {"MARK-work", "MARK-second"}
    probes = {
        "the whole of what the engine sees": "/", "/home": "/home", "the person's folder": HOME, "user": USERDIR,
        "a folder that is not the environment's": PRIVATE, "config": f"{HOME}/config", "apps": f"{HOME}/apps",
        "the environments and their records": f"{HOME}/config/environments",
        "another environment": f"{HOME}/config/environments/{other}",
        "the person's runtime folder": RUNTIME, "the computer by process 1": "/proc/1/root",
        "a link in a folder": f"{WORK}/link-out", "a relative link in a folder": f"{WORK}/link-up",
        "a way up from a folder": f"{WORK}/../private",
    }
    checks, seen = {}, {}
    for name, path in probes.items():
        rc, found, tail = marks(env, "-v", f"{path}:/m:ro")
        # Seen as it is, or refused for not being there: any other failure says nothing.
        checks[f"-v of {name}: nothing but the folders"] = set(found) <= allowed and (rc == 0 or "no such file" in tail)
        seen[name] = [rc, found, tail]
    checks["the folders themselves are seen"] = set(marks(env, "-v", f"{WORK}:/m")[1]) == {"MARK-work"}
    checks["--mount of a folder that is not its own: nothing"] = marks(env, "--mount", f"type=bind,src={PRIVATE},dst=/m,ro")[1] == []
    podman(env, "volume", "create", "--opt", "type=none", "--opt", "o=bind", "--opt", f"device={PRIVATE}", "t-bind")
    rc, found, tail = marks(env, "-v", "t-bind:/m")
    checks["a volume bound to a folder that is not its own: nothing"] = found == []
    seen["volume"] = [rc, found, tail]
    podman(env, "volume", "rm", "-f", "t-bind")
    rc, out = podman(env, "run", "--rm", "--rootfs", PRIVATE, "true")
    checks["--rootfs of a folder that is not its own is refused"] = rc != 0
    rc, out = env_cmd("run", env, "--", "sh", "-c",
                      f"cat {WORK}/link-out/MARK-private {WORK}/link-up/MARK-private {PRIVATE}/MARK-private; "
                      f"cat {WORK}/MARK-work")
    checks["in the environment a link out of a folder leads nowhere"] = out.count("No such file") == 3
    # The engine's own view, read from outside it.
    pid = engine_pid(env)
    _, found = sh(f"nsenter -t {pid} -m find / '(' -path /proc -o -path /sys ')' -prune -o -name 'MARK-*' -print")
    checks["the engine's view holds no other file of the person's"] = (
        {os.path.basename(line) for line in found.splitlines()} == allowed)
    listing = sh(f"nsenter -t {pid} -m ls -A {HOME} {HOME}/config {HOME}/config/environments/{env} {RUNTIME}")[1]
    cg = sh(f"nsenter -t {pid} -m ls /sys/fs/cgroup")[1]
    records = sh(f"nsenter -t {pid} -m find / '(' -path /proc -o -path /sys ')' -prune -o -name environment.json -print")
    checks["no record of an environment is in the view"] = records == (0, "")
    checks["its cgroups are its unit's own"] = "engine" in cg.split() and "app.slice" not in cg and "user.slice" not in cg
    rc, out = podman(env, "run", "--rm", "--network=host", "--privileged", IMAGE, "sh", "-c",
                     "ls /proc/1/root; find / -xdev -name 'MARK-*'")
    checks["a privileged container finds nothing either"] = "MARK-private" not in out
    check("EE3 the engine sees the environment's folders and no others of the person's", checks,
          {"probes": seen, "find": found, "listing": listing, "cgroup": cg[:300]})


def ee4(env):
    """A command runs in the main container, in the first folder."""
    rc, out = env_cmd("run", env, "--", "sh", "-c", "id -u; readlink /proc/self/cwd; touch made; exit 7")
    st = os.stat(f"{WORK}/made") if os.path.exists(f"{WORK}/made") else None
    row = state_of(env)
    check("EE4 run: the command runs in the first folder, and its exit code comes back", {
        "exit code": rc == 7,
        "root inside, in the first folder": out.splitlines()[-2:] == ["0", WORK],
        "what it writes is the person's": st is not None and st.st_uid == UID,
        "list says what runs": bool(row) and row["engine"] == "running"
        and [(c["name"], c["state"]) for c in row["containers"]] == [("main", "running")]
        and row["folders"] == [WORK, SECOND],
    }, {"rc": rc, "out": out, "row": row})


def ee5(env):
    """Stop, and a start after it."""
    before = unit_processes(env)
    rc, out = env_cmd("stop", env)
    for _ in range(100):
        left = {p: s for p in before if (s := alive(p))}
        if not left:
            break
        time.sleep(0.1)
    row = state_of(env)
    checks = {
        "stopped": rc == 0 and bool(row) and row["engine"] == "stopped" and row["containers"] == [],
        "its socket too": ctl("is-active", f"rouge-environments-engine@{env}.socket")[1] != "active",
        "no process of it is left": len(before) >= 3 and left == {},
        "list starts nothing": state_of(env)["engine"] == "stopped",
    }
    rc, out2 = env_cmd("run", env, "--", "cat", "MARK-work")
    checks["it runs again, the same container"] = rc == 0 and out2.splitlines()[-1] == "x"
    check("EE5 stop ends engine and containers, and run starts them again", checks,
          {"out": out, "left": left, "before": before, "again": out2, "journal": journal(env)})


def ee6():
    """What a program may have changed under a folder is not followed."""
    moved = f"{USERDIR}/moved"
    folder(moved)
    env = create("swapped", moved)
    os.rmdir(moved)
    os.symlink(PRIVATE, moved)
    rc1, out1 = env_cmd("socket", env)
    # And past the command's own look: the unit alone.
    ctl("start", f"rouge-environments-engine@{env}.service")
    time.sleep(3)
    pid = engine_pid(env)
    ctl("stop", f"rouge-environments-engine@{env}.socket", f"rouge-environments-engine@{env}.service")
    os.unlink(moved)

    other = create("planted", WORK)
    store = f"{HOME}/config/environments/{other}/store"
    os.symlink(f"{HOME}/config", f"{store}/tmp")
    rc2, out2 = env_cmd("socket", other)
    os.unlink(f"{store}/tmp")
    check("EE6 a folder that became a link, or a link planted in the store: no engine", {
        "the command refuses a folder that is a link now": rc1 != 0 and "symbolic link" in out1,
        "the engine itself does too": pid is None and "symbolic link" in journal(env),
        "a link in the store's place: no engine": rc2 != 0 and "did not start" in out2,
    }, {"out1": out1, "pid": pid, "out2": out2, "journal": journal(other)})
    env_cmd("remove", env)
    env_cmd("remove", other)


def ee7(env):
    """What an environment may be made of, and dev mode."""
    bad = {"config": f"{HOME}/config", "the person's whole folder": HOME, "a link": f"{WORK}/link-out",
           "the computer": "/etc", "a way up": f"{USERDIR}/../config", "none": f"{USERDIR}/none"}
    checks = {}
    for name, path in bad.items():
        rc, out = env_cmd("create", "--name", "bad", "--image", IMAGE, "--folder", path)
        checks[f"create refuses {name}"] = rc != 0 and not re.fullmatch(r"[0-9a-f]{12}", out)
    for bad_id in ("../../user", "0123456789ab"):
        checks[f"no environment {bad_id}"] = env_cmd("remove", bad_id)[0] != 0
    env_cmd("stop", env)
    dev_mode(False)
    rc, out = env_cmd("run", env, "--", "true")
    checks["dev mode off: run is refused"] = rc != 0 and "Developer Mode is off" in out
    rc, out = env_cmd("create", "--name", "off", "--image", IMAGE, "--folder", WORK)
    checks["dev mode off: create is refused"] = rc != 0 and "Developer Mode is off" in out
    os.unlink(ACCOUNT)
    rc, out = env_cmd("socket", env)
    checks["not known: nothing begins"] = rc != 0 and "not known" in out
    checks["and nothing started"] = state_of(env)["engine"] == "stopped"
    dev_mode(True)
    check("EE7 what create refuses, and nothing begins without dev mode", checks, {"last": out})


def ee8(env, other):
    """Two environments do not see each other's engine."""
    engine_socket(env)
    engine_socket(other)
    env_cmd("run", env, "--", "true")
    rc, names = podman(other, "ps", "-a", "--format", "{{.Names}}")
    check("EE8 one environment's containers are not the other's", {
        "both engines answer": rc == 0 and engine_pid(env) is not None and engine_pid(other) is not None,
        "the other lists none": names == "",
    }, {"names": names})


def ee9(env, other):
    """Remove deletes the engine's store and the record, and keeps the folders."""
    store = f"{HOME}/config/environments/{env}/store"
    env_cmd("run", env, "--", "true")
    podman(env, "volume", "create", "t-vol")
    podman(env, "run", "--rm", "--network=host", "-v", "t-vol:/m", IMAGE, "sh", "-c", "chmod 1777 /m; sudo -u dev touch /m/theirs")
    # A link in the store, out of it: what it names stays.
    os.symlink(PRIVATE, f"{store}/out")
    subordinate = sh(f"find {store} ! -uid {UID} | head -1")[1]
    rc, out = env_cmd("remove", env)
    check("EE9 remove: store and record gone, folders kept", {
        "the store held files of another ID": subordinate != "",
        "removed": rc == 0,
        "the environment's folder is gone": not os.path.lexists(f"{HOME}/config/environments/{env}"),
        "its runtime folder too": not os.path.lexists(f"{RUNTIME}/rouge-environments/run-{env}"),
        "no unit of it runs": ctl("is-active", f"rouge-environments-engine@{env}.service")[1] != "active",
        "its folders and their files are there": os.path.exists(f"{WORK}/MARK-work") and os.path.exists(f"{SECOND}/MARK-second"),
        "a link in the store was not followed": os.path.exists(f"{PRIVATE}/MARK-private"),
        "list has the other one only of the two": state_of(env) is None and state_of(other) is not None,
    }, {"out": out, "subordinate": subordinate})


def in_network(pid, *args, **kw):
    return subprocess.run(["nsenter", "-t", str(pid), "-n", *args], capture_output=True, text=True,
                          stdin=subprocess.DEVNULL, timeout=60, **kw)


def network_of(pid):
    return "".join(in_network(pid, "ip", *a).stdout for a in (["-4", "-o", "addr"], ["-4", "route"], ["-o", "link"]))


def ee10(env):
    """A privileged container uses the person's network; its setup is not the container's."""
    engine_socket(env)
    pid = network_pid(env)
    before = network_of(pid)
    forward = in_network(pid, "cat", "/proc/sys/net/ipv4/ip_forward").stdout
    attempts = {
        "an address": "ip addr add 198.51.100.7/32 dev lo",
        "a route": "ip route add 198.51.100.0/24 dev lo",
        "a link": "ip link add t-dummy type dummy",
        "a setting": f"echo {1 - int(forward or 0)} > /proc/sys/net/ipv4/ip_forward",
    }
    script = "; ".join(f"if {c} 2>/dev/null; then echo done:{n.split()[-1]}; else echo refused:{n.split()[-1]}; fi"
                       for n, c in attempts.items())
    rc, out = podman(env, "run", "--rm", "--network=host", "--privileged", IMAGE, "sh", "-c", script)
    after = network_of(pid)
    forward_after = in_network(pid, "cat", "/proc/sys/net/ipv4/ip_forward").stdout
    # The same, in a network that is the container's own: the probe can do it.
    rc2, own = podman(env, "run", "--rm", "--network=none", "--privileged", IMAGE, "sh", "-c",
                      attempts["an address"] + " && ip -4 -o addr show dev lo")
    checks = {f"{n} is refused": f"refused:{n.split()[-1]}" in out.split() for n in attempts}
    checks["the person's network is as it was"] = before != "" and before == after and forward == forward_after
    checks["in a network of its own it may"] = rc2 == 0 and "198.51.100.7" in own
    check("EE10 a privileged container uses the person's network and may not set it up", checks,
          {"rc": rc, "out": out, "after": after, "own": own})


def ee11(env):
    """Containers with a network of their own, as compose makes them."""
    engine_socket(env)
    pid = network_pid(env)
    rc, out = podman(env, "network", "create", "t-net")
    rc1, out1 = podman(env, "run", "-d", "--name", "t-srv", "--network", "t-net", "-p", "18080:8000", IMAGE,
                       "socat", "TCP-LISTEN:8000,fork,reuseaddr", "SYSTEM:echo hello")
    rc2, by_name = podman(env, "run", "--rm", "--network", "t-net", IMAGE, "socat", "-u", "TCP:t-srv:8000,retry=50,interval=0.2", "-")
    published = in_network(pid, "socat", "-u", "TCP:127.0.0.1:18080,retry=50,interval=0.2", "-")
    # An app of the person's that listens on localhost, at the address that
    # os/person-net/README.md gives for it.
    app = subprocess.Popen(["nsenter", "-t", str(pid), "-n", "socat", "-u", "SYSTEM:echo from-app",
                            "TCP-LISTEN:18081,bind=127.0.0.1,reuseaddr,fork"], stdin=subprocess.DEVNULL)
    rc3, from_app = podman(env, "run", "--rm", "--network", "t-net", IMAGE, "socat", "-u",
                           "TCP:169.254.1.3:18081,retry=50,interval=0.2", "-")
    app.kill()
    app.wait()
    podman(env, "rm", "-f", "-t", "0", "t-srv")
    rc4, out4 = podman(env, "network", "rm", "t-net")
    check("EE11 containers with a network of their own", {
        "the network is made": rc == 0,
        "a container runs in it": rc1 == 0,
        "another reaches it by name": rc2 == 0 and by_name.splitlines()[-1:] == ["hello"],
        "what it publishes is on the localhost of the person's network": published.stdout == "hello\n",
        "and it reaches an app there": from_app.splitlines()[-1:] == ["from-app"],
        "the network is removed": rc4 == 0,
    }, {"out": out, "srv": out1, "by_name": by_name, "published": [published.stdout, published.stderr],
        "from_app": from_app, "rm": out4, "journal": journal(env)})


def ee12(env):
    """sudo in a container, and a user of its own there."""
    engine_socket(env)
    rc, out = podman(env, "run", "--rm", "--network=host", "--user", "1000", IMAGE, "sh", "-c", "id -u; sudo -n id -u")
    podman(env, "volume", "create", "t-vol")
    rc2, out2 = podman(env, "run", "--rm", "--network=host", "-v", "t-vol:/m", IMAGE, "sh", "-c",
                       "chmod 1777 /m; sudo -u dev touch /m/theirs && stat -c %u /m/theirs")
    rc3, out3 = podman(env, "run", "--rm", "--network=host", "--userns=keep-id", "-v", f"{SECOND}:/m", IMAGE, "sh", "-c",
                       "id -u; touch /m/kept-id")
    st = os.stat(f"{SECOND}/kept-id") if os.path.exists(f"{SECOND}/kept-id") else None
    check("EE12 sudo and users of its own in a container", {
        "a user becomes root with sudo": rc == 0 and out.split()[-2:] == ["1000", "0"],
        "root acts as another user": rc2 == 0 and out2.split()[-1:] == ["1000"],
        "a container that keeps the person's ID writes as the person": rc3 == 0 and st is not None and st.st_uid == UID,
    }, {"sudo": out, "user": out2, "keep-id": out3})


def starts(env):
    """How often the engine's service was started."""
    return sh(f"journalctl _UID={UID} -o cat --no-pager USER_UNIT=rouge-environments-engine@{env}.service "
              "| grep -c '^Starting\\|^Started'")[1]


def cpu_of_manager():
    rc, out = sh(["systemctl", "show", "-p", "CPUUsageNSec", "--value", f"user@{UID}.service"])
    return int(out) / 1e9


def ee13():
    """An engine that cannot start: one try for each call, and the reason said."""
    env = create("broken", SECOND)
    store = f"{HOME}/config/environments/{env}/store"
    os.symlink(PRIVATE, f"{store}/tmp")
    # A client that waits at the socket, as a linked app would.
    sock = f"{RUNTIME}/rouge-environments/engine-{env}.sock"
    ctl("start", f"rouge-environments-engine@{env}.socket")
    before, began_cpu = starts(env), cpu_of_manager()
    caller = socket.socket(socket.AF_UNIX)
    caller.settimeout(20)
    began = time.monotonic()
    caller.connect(sock)
    try:
        caller.sendall(b"GET /_ping HTTP/1.1\r\nHost: d\r\n\r\n")
        answer = caller.recv(100)
    except ConnectionError:
        answer = b""
    except TimeoutError:
        answer = b"still waiting"
    took = time.monotonic() - began
    time.sleep(5)
    after, used = starts(env), cpu_of_manager() - began_cpu
    # Many calls, one after another: the socket stays.
    hung = 0
    for _ in range(30):
        c = socket.socket(socket.AF_UNIX)
        c.settimeout(5)
        try:
            c.connect(sock)
            c.recv(1)
        except TimeoutError:
            hung += 1
        except OSError:
            pass
        c.close()
        if hung:
            break
    listening = ctl("is-active", f"rouge-environments-engine@{env}.socket")[1]
    ctl("stop", f"rouge-environments-engine@{env}.socket", f"rouge-environments-engine@{env}.service")
    rc, said = env_cmd("socket", env)
    os.unlink(f"{store}/tmp")
    ctl("start", f"rouge-environments-engine@{env}.socket")
    rc2, again = podman(env, "version", "--format", "{{.Server.Version}}")
    # Podman itself fails: a file where its store is to be.
    env_cmd("stop", env)
    sh(["rm", "-rf", f"{store}/graph"])
    write(f"{store}/graph", "x")
    rc3, podman_said = env_cmd("socket", env)
    os.unlink(f"{store}/graph")
    check("EE13 an engine that cannot start: one try a call, the reason said, and it starts again", {
        "the waiting caller's connection is closed at once": answer == b"" and took < 10,
        "one start for one call": int(after) - int(before) in (1, 2),
        "it cost next to nothing": used < 1.0,
        "the socket stays after many calls, each closed": listening == "active" and hung == 0,
        "rouge-env says why": rc != 0 and "symbolic link" in said,
        "and what Podman says": rc3 != 0 and "Podman ended with" in podman_said,
        "once the reason has gone, a call starts it": rc2 == 0,
    }, {"answer": answer, "took": took, "starts": [before, after], "cpu": used, "listening": listening,
        "said": said, "again": again, "podman": podman_said, "hung": hung})
    env_cmd("remove", env)


def idle_after(env, seconds):
    """The environment's engine ends this long after its last container."""
    drop = f"{UNITS}/rouge-environments-engine@{env}.service.d"
    folder(drop)
    write(f"{drop}/idle.conf", f"[Service]\nEnvironment=ROUGE_ENV_IDLE_SECONDS={seconds}\n")
    ctl("daemon-reload")


def until(what, seconds=20):
    end = time.monotonic() + seconds
    while not (done := what()) and time.monotonic() < end:
        time.sleep(0.2)
    return bool(done)


def running(*envs):
    """The processes of the engines that are engines or containers."""
    found = []
    for env in envs:
        for pid in unit_processes(env):
            cmd = alive(pid)
            if cmd and re.search(r"(^|/)(podman|conmon|sleep|catatonit)( |$)", cmd.split(" -")[0]):
                found.append(cmd)
    return found


def ping(env, timeout=60):
    """One call at the engine's socket, as any client makes it."""
    c = socket.socket(socket.AF_UNIX)
    c.settimeout(timeout)
    try:
        c.connect(f"{RUNTIME}/rouge-environments/engine-{env}.sock")
        c.sendall(b"GET /_ping HTTP/1.1\r\nHost: d\r\nConnection: close\r\n\r\n")
        return c.recv(100).startswith(b"HTTP/1.1 200")
    except OSError:
        return False
    finally:
        c.close()


def switches(pid):
    status = open(f"/proc/{pid}/status").read()
    return sum(int(n) for n in re.findall(r"ctxt_switches:\s+(\d+)", status))


def ee14():
    """Rename and other folders, with the checks of create."""
    env = create("before", WORK)
    engine_socket(env)
    rc, out = env_cmd("run", env, "--", "touch", "/kept-in-the-container")
    renamed = env_cmd("rename", env, "after")
    bad = {"config": f"{HOME}/config", "the person's whole folder": HOME, "a link": f"{WORK}/link-out",
           "the computer": "/etc", "a way up": f"{USERDIR}/../config", "none": f"{USERDIR}/none"}
    checks = {"it runs": rc == 0, "renamed": renamed[0] == 0 and state_of(env)["name"] == "after"}
    for name, path in bad.items():
        checks[f"folders refuses {name}"] = env_cmd("folders", env, "--folder", SECOND, "--folder", path)[0] != 0
    checks["folders refuses none at all"] = env_cmd("folders", env)[0] != 0
    checks["an empty name is refused"] = env_cmd("rename", env, "")[0] != 0
    dev_mode(False)
    checks["dev mode off: neither"] = env_cmd("rename", env, "x")[0] != 0 and env_cmd("folders", env, "--folder", SECOND)[0] != 0
    dev_mode(True)
    row = state_of(env)
    checks["the record is as it was"] = row["name"] == "after" and row["folders"] == [WORK]
    # Dev mode went off: the engine ended.
    env_cmd("run", env, "--", "sh", "-c", ":")
    # A program in it: an engine that is there for nobody is taken anew (EE52).
    podman(env, "exec", "--detach", "main", "sleep", "600")
    rc, said = env_cmd("folders", env, "--folder", SECOND)
    checks["set, and said that a running engine takes them later"] = rc == 0 and "next starts" in said
    rc, old = env_cmd("run", env, "--", "sh", "-c", "pwd; cat MARK-work")
    checks["until then it is as it was"] = rc == 0 and old.split() == [WORK, "x"]
    env_cmd("stop", env)
    rc, new = env_cmd("run", env, "--", "sh", "-c",
                      f"pwd; cat MARK-second; ls /kept-in-the-container; ls {WORK}/MARK-work")
    checks["after a start: the new folder, first"] = new.splitlines()[:1] == [SECOND] and new.splitlines()[1].startswith("x")
    checks["and not the old one"] = "MARK-work" in new and "No such file" in new
    checks["what was in the container is there still"] = "x/kept-in-the-container" in new.splitlines()
    check("EE14 rename and folders", checks, {"said": said, "old": old, "new": new, "row": row})
    env_cmd("remove", env)


def ee15():
    """The engine ends when no container has run for a while, and no call is lost."""
    env = create("idle", WORK)
    idle_after(env, 3)
    engine_socket(env)
    env_cmd("run", env, "--", "sh", "-c", ":")
    main = int(ctl("show", "-p", "MainPID", "--value", f"rouge-environments-engine@{env}.service")[1])
    time.sleep(5)
    checks = {"a container that runs keeps it": engine_pid(env) is not None}
    before = switches(main)
    time.sleep(7)
    checks["and nothing wakes while it does"] = switches(main) == before
    podman(env, "stop", "-t", "0", "main")
    checks["without one it ends"] = until(lambda: engine_pid(env) is None and running(env) == [])
    row = state_of(env)
    checks["list says stopped, and starts nothing"] = (row["engine"] == "stopped" and row["containers"] == []
                                                       and engine_pid(env) is None)
    checks["its socket still listens"] = ctl("is-active", f"rouge-environments-engine@{env}.socket")[1] == "active"
    rc, out = env_cmd("run", env, "--", "cat", "MARK-work")
    checks["run starts it again, the same container"] = rc == 0 and out.splitlines()[-1] == "x"
    podman(env, "stop", "-t", "0", "main")
    until(lambda: engine_pid(env) is None)
    checks["a call starts it again"] = ping(env) and engine_pid(env) is not None
    # A client that stays connected, with no container: the engine stays.
    held = socket.socket(socket.AF_UNIX)
    held.connect(f"{RUNTIME}/rouge-environments/engine-{env}.sock")
    pid = engine_pid(env)
    time.sleep(8)
    checks["a connected client keeps it"] = engine_pid(env) == pid
    held.close()
    checks["and once it has gone, it ends"] = until(lambda: engine_pid(env) is None, 30)
    # Calls that come as it ends: many, at every moment about the deadline.
    env_cmd("stop", env)
    idle_after(env, 1)
    env_cmd("socket", env)
    lost, starts_before = [], starts(env)
    ended = 0
    for i in range(60):
        time.sleep(0.9 + (i % 20) * 0.012)
        ended += engine_pid(env) is None
        if not ping(env):
            lost.append(i)
    checks["no call is lost as it ends"] = lost == []
    checks["it did end between them"] = ended > 0
    check("EE15 the engine ends without containers, and loses no call", checks,
          {"row": row, "lost": lost, "ended": ended, "out": out, "journal": journal(env)})
    env_cmd("remove", env)


def ee16():
    """Dev mode off: everything of the environments stops, and nothing starts."""
    one, two, three = create("off-1", WORK), create("off-2", SECOND), create("off-3", WORK)
    idle_after(three, 2)
    for env in (one, two, three):
        engine_socket(env)
    env_cmd("run", one, "--", "sh", "-c", ":")
    env_cmd("run", two, "--", "sh", "-c", ":")
    until(lambda: engine_pid(three) is None)
    checks = {"two run containers, one has ended for want of them":
              len(running(one)) > 2 and len(running(two)) > 2 and running(three) == []}
    # Not known is not off.
    os.unlink(ACCOUNT)
    time.sleep(2)
    checks["not known: what runs goes on"] = engine_pid(one) is not None
    # As the account service does it: its folder anew, and the file replaced.
    os.rmdir(os.path.dirname(ACCOUNT))
    time.sleep(0.5)
    os.mkdir(os.path.dirname(ACCOUNT))
    time.sleep(0.5)
    write(ACCOUNT + ".new", json.dumps({"version": 1, "accounts": [{"own": True, "dev_mode": False}]}), uid=0)
    os.rename(ACCOUNT + ".new", ACCOUNT)
    envs = (one, two, three)
    checks["every engine and container stops at once"] = until(lambda: running(*envs) == [], 10)
    checks["no unit runs"] = until(lambda: all(
        ctl("is-active", f"rouge-environments-engine@{e}.service")[1] != "active" for e in envs), 10)
    rows = [state_of(e) for e in envs]
    checks["list says why"] = all(r["engine"] == "stopped" and "Developer Mode is off" in r.get("why", "") for r in rows)
    checks["a call gets no answer, and starts nothing"] = not ping(one, 20) and running(one) == []
    checks["records and stores stay"] = all(
        os.path.exists(f"{HOME}/config/environments/{e}/environment.json")
        and os.listdir(f"{HOME}/config/environments/{e}/store") for e in envs)
    dev_mode(True)
    rc, out = env_cmd("run", one, "--", "sh", "-c", ":")
    checks["on again: it runs"] = rc == 0
    check("EE16 dev mode off stops every engine", checks, {"rows": rows, "out": out, "journal": journal(one)})
    for env in envs:
        env_cmd("remove", env)


def ee17():
    """The person's network is replaced."""
    env = create("moved", WORK)
    engine_socket(env)
    env_cmd("run", env, "--", "sh", "-c", ":")
    pid = engine_pid(env)
    old = os.readlink(f"/proc/{pid}/ns/net")
    ctl("restart", "rouge-person-net.service")
    time.sleep(3)
    checks = {"a holder that keeps its network: nothing changes": engine_pid(env) == pid}
    ctl("stop", "rouge-person-net.service")
    ctl("start", "rouge-person-net.service")
    checks["another network: every process of the engine ends"] = until(lambda: running(env) == [], 10)
    row = state_of(env)
    checks["list says why"] = row["engine"] == "stopped" and "network was replaced" in row.get("why", "")
    rc, out = env_cmd("run", env, "--", "readlink", "/proc/self/ns/net")
    holder = int(ctl("show", "-p", "MainPID", "--value", "rouge-person-net.service")[1])
    new = out.splitlines()[-1] if out else ""
    now = engine_pid(env)
    checks["the next start is in the new one"] = (rc == 0 and new != old and new.startswith("net:[")
                                                  and now is not None and os.readlink(f"/proc/{now}/ns/net") == new)
    check("EE17 a network that was replaced", checks, {"old": old, "new": new, "row": row, "holder": holder,
                                                       "journal": journal(env)})
    env_cmd("remove", env)


def ee18():
    """An engine that runs and is slow to answer is not stopped."""
    env = create("slow", WORK)
    engine_socket(env)
    env_cmd("run", env, "--", "sh", "-c", ":")
    pid = engine_pid(env)
    os.kill(pid, signal.SIGSTOP)
    try:
        rc, out = env_cmd("socket", env, timeout=120)
        kept = alive(pid) is not None
    finally:
        if alive(pid):
            os.kill(pid, signal.SIGCONT)
    rc2, out2 = env_cmd("run", env, "--", "cat", "MARK-work")
    check("EE18 a running engine that does not answer is left running", {
        "the command fails and says so": rc != 0 and "does not answer" in out,
        "the engine is not stopped": kept,
        "and goes on": rc2 == 0 and engine_pid(env) == pid,
    }, {"out": out, "again": out2, "journal": journal(env)})
    env_cmd("remove", env)


def ee19():
    """Starting and removing one environment do not cross."""
    env = create("locked", WORK)
    held = os.open(f"{HOME}/config/environments/{env}", os.O_RDONLY)
    fcntl.flock(held, fcntl.LOCK_EX)
    got, threads = {}, []
    for args in (("socket", env), ("remove", env)):
        threads.append(threading.Thread(target=lambda a=args: got.__setitem__(a[0], env_cmd(*a, timeout=120))))
    threads[0].start()
    time.sleep(3)
    checks = {"a start waits": "socket" not in got and engine_pid(env) is None}
    threads[1].start()
    time.sleep(3)
    checks["a removal too"] = "remove" not in got and os.path.isdir(f"{HOME}/config/environments/{env}")
    os.close(held)
    for t in threads:
        t.join(120)
    checks["both end, and nothing is left"] = (got.get("remove", (1,))[0] == 0 and engine_pid(env) is None
                                              and not os.path.lexists(f"{HOME}/config/environments/{env}"))
    check("EE19 a start and a removal wait for each other", checks, got)
    env_cmd("stop", env)


def ee20():
    """What another ID wrote in the runtime folder, and a folder named twice."""
    env = create("twice", WORK, WORK)
    engine_socket(env)
    rc, out = env_cmd("run", env, "--", "cat", "MARK-work")
    env_cmd("stop", env)
    theirs = f"{RUNTIME}/rouge-environments/run-{env}/theirs"
    os.mkdir(theirs)
    write(f"{theirs}/file", "x")
    first, group = (int(next(l for l in open(f) if l.startswith(f"{USER}:")).split(":")[1])
                    for f in ("/etc/subuid", "/etc/subgid"))
    os.chown(f"{theirs}/file", first, group)
    os.chown(theirs, first, group)
    os.chmod(theirs, 0o700)
    rc2, out2 = env_cmd("remove", env)
    check("EE20 a folder named twice runs, and remove deletes what another ID owns", {
        "it runs": rc == 0 and out.splitlines()[-1:] == ["x"],
        "removed": rc2 == 0,
        "nothing of it is left": not os.path.lexists(f"{RUNTIME}/rouge-environments/run-{env}")
        and not os.path.lexists(f"{HOME}/config/environments/{env}"),
    }, {"run": out, "remove": out2})


def ee21():
    """A main container that has no note of its folders, as the first piece made it."""
    env = create("unmarked", WORK)
    engine_socket(env)
    podman(env, "run", "-d", "--name", "main", "--network=host", "-v", f"{WORK}:{WORK}", IMAGE, "sleep", "infinity")
    podman(env, "exec", "main", "sh", "-c", ": > /kept-in-the-container")
    rc, out = env_cmd("run", env, "--", "cat", "MARK-work")
    checks = {"run works on it as it runs": rc == 0 and out.splitlines()[-1] == "x"}
    env_cmd("stop", env)
    rc, out2 = env_cmd("run", env, "--", "ls", "/kept-in-the-container")
    checks["and after a stop, with what was in it"] = rc == 0 and out2.splitlines()[-1] == "/kept-in-the-container"
    check("EE21 a main container with no note of its folders", checks, {"running": out, "stopped": out2})
    env_cmd("remove", env)


def ee22():
    """A change of folders that was cut off keeps what was in the container."""
    env = create("cut", WORK)
    engine_socket(env)
    env_cmd("run", env, "--", "sh", "-c", ": > /kept-in-the-container")
    podman(env, "stop", "-t", "0", "main")
    # Another container holds the engine: one there for nobody is taken anew.
    podman(env, "run", "-d", "--name", "holds", "--network=host", IMAGE, "sleep", "600")
    env_cmd("folders", env, "--folder", SECOND)
    # The running engine does not have the new folder: the new container fails.
    rc, out = env_cmd("run", env, "--", "sh", "-c", ":")
    env_cmd("stop", env)
    rc2, out2 = env_cmd("run", env, "--", "ls", "/kept-in-the-container")
    check("EE22 what was in the main container outlasts a change of folders that failed", {
        "it failed": rc != 0,
        "and at the next start all is there": rc2 == 0 and out2.splitlines()[-1] == "/kept-in-the-container",
    }, {"failed": out, "again": out2})
    env_cmd("remove", env)


def ee23():
    """A change of the record waits for whoever has the environment."""
    env = create("held", WORK)
    held = os.open(f"{HOME}/config/environments/{env}", os.O_RDONLY)
    fcntl.flock(held, fcntl.LOCK_EX)
    got, threads = {}, []
    for args in (("rename", env, "other"), ("folders", env, "--folder", SECOND)):
        threads.append(threading.Thread(target=lambda a=args: got.__setitem__(a[0], env_cmd(*a, timeout=120))))
        threads[-1].start()
    time.sleep(3)
    checks = {"both wait": got == {}}
    os.close(held)
    for t in threads:
        t.join(120)
    row = state_of(env)
    checks["and neither undoes the other"] = row["name"] == "other" and row["folders"] == [SECOND]
    check("EE23 rename and folders take turns", checks, {"got": got, "row": row})
    env_cmd("remove", env)


def ee24():
    """An engine that ends by a signal: why is said."""
    env = create("killed", WORK)
    engine_socket(env)
    first = int(open(f"/proc/{engine_pid(env)}/status").read().split("PPid:")[1].split()[0])
    os.kill(first, signal.SIGKILL)
    until(lambda: running(env) == [])
    time.sleep(1)
    row = state_of(env)
    check("EE24 an engine that was killed: list says why", {
        "not running": row["engine"] != "running",
        "why is said": "ended" in row.get("why", ""),
    }, row)
    env_cmd("remove", env)


def ee25():
    """No time without containers is too short to wait out."""
    env = create("zero", WORK)
    idle_after(env, 0)
    env_cmd("socket", env)
    held = socket.socket(socket.AF_UNIX)
    held.connect(f"{RUNTIME}/rouge-environments/engine-{env}.sock")
    main = int(ctl("show", "-p", "MainPID", "--value", f"rouge-environments-engine@{env}.service")[1])
    time.sleep(2)
    before = switches(main)
    time.sleep(5)
    woke = switches(main) - before
    held.close()
    check("EE25 a time of nothing does not spin", {"it sleeps between its looks": woke < 100}, woke)
    env_cmd("remove", env)


def prefix():
    gid = pwd.getpwnam(USER).pw_gid
    return ["setpriv", f"--reuid={UID}", f"--regid={gid}", "--init-groups", "--", "env", "-i", "PATH=/usr/bin:/usr/sbin",
            f"HOME={HOME}", f"USER={USER}", f"XDG_RUNTIME_DIR={RUNTIME}", f"DBUS_SESSION_BUS_ADDRESS=unix:path={RUNTIME}/bus"]


# Some work that a signal to a child of the shell cannot cut short: a second or so.
BUSY = "i=0; while [ $i -lt 400000 ]; do i=$((i+1)); done"


def saver(name, sig="TERM", first=""):
    """A program that writes a file a moment after it is asked to end."""
    return (f"{first}trap '{BUSY}; echo saved > {WORK}/{name}; exit 0' {sig}; touch {WORK}/{name}.ready; "
            "while :; do sleep 0.1; done")


def deaf(name):
    return f"trap '' TERM HUP INT; touch {WORK}/{name}.ready; while :; do sleep 0.1; done"


def two_programs(env, ran, own, sig="TERM"):
    """One program run in the environment, one that is a container's own, and
    that container stops with `sig`."""
    for f in glob.glob(f"{WORK}/kept-*"):
        os.unlink(f)
    engine_socket(env)
    held = subprocess.Popen(prefix() + [ENV_PROG, "run", env, "--", "sh", "-c", ran], stdin=subprocess.DEVNULL,
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    podman(env, "rm", "-f", "-t", "0", "own")
    rc, out = podman(env, "run", "-d", "--name", "own", "--network=host", "--stop-signal", sig, "-v", f"{WORK}:{WORK}",
                     IMAGE, "sh", "-c", own)
    ready = until(lambda: len(glob.glob(f"{WORK}/kept-*.ready")) == 2, 30)
    if not ready:
        raise RuntimeError(f"the programs did not start: {rc} {out}\n{journal(env)}")
    return held


def saved(name):
    try:
        return open(f"{WORK}/{name}").read() == "saved\n"
    except OSError:
        return False


def ee26():
    """Stop: programs are asked first, and have a moment."""
    env = create("asked", WORK)
    held = two_programs(env, saver("kept-ran"), saver("kept-own", "USR1", "trap '' TERM; "), "SIGUSR1")
    before = unit_processes(env)
    began = time.monotonic()
    rc, out = env_cmd("stop", env)
    took = time.monotonic() - began
    held.wait(timeout=30)
    env_cmd("run", env, "--", "true")
    began = time.monotonic()
    env_cmd("stop", env)
    idle = time.monotonic() - began
    check("EE26 stop: a program asked to end saves its work, one run there and a container's own", {
        "stopped": rc == 0,
        "the program that was run there saved": saved("kept-ran"),
        "the container got its own stop signal and saved": saved("kept-own"),
        "no longer than they took": took < 9,
        "with nothing run there, at once": idle < 3,
        "no process is left": not any(alive(p) for p in before),
    }, {"took": [took, idle], "out": out, "files": os.listdir(WORK), "journal": journal(env)})
    env_cmd("remove", env)


def ee27():
    """One that does not end is ended all the same; dev mode off waits for nothing."""
    env = create("deaf", WORK)
    held = two_programs(env, deaf("kept-ran"), deaf("kept-own"))
    before = unit_processes(env)
    began = time.monotonic()
    rc, out = env_cmd("stop", env)
    took = time.monotonic() - began
    held.wait(timeout=30)
    left = [alive(p) for p in before if alive(p)]
    held = two_programs(env, deaf("kept-ran"), deaf("kept-own"))
    again = unit_processes(env)
    began = time.monotonic()
    dev_mode(False)
    gone = until(lambda: not any(alive(p) for p in again if p != str(network_pid(env))), 8)
    off = time.monotonic() - began
    held.wait(timeout=30)
    dev_mode(True)
    check("EE27 programs that ignore the request are killed after their time, and at once when dev mode goes off", {
        "stopped": rc == 0,
        "they had their time": took >= 8,
        "and no more": took < 14,
        "no process is left": left == [],
        "dev mode off: all gone at once": gone and off < 3,
    }, {"took": took, "off": off, "out": out, "left": left, "journal": journal(env)})
    env_cmd("remove", env)


def sign_out():
    """What the account service does at a sign-out (os/accounts/src/procs.rs):
    SIGTERM to every process of the person, 5 s, SIGKILL. Gives how long."""
    low, count = next((int(a), int(b)) for n, a, b in (line.split(":") for line in open("/etc/subuid")) if n == USER)

    def theirs():
        found = []
        for pid in os.listdir("/proc"):
            try:
                text = open(f"/proc/{pid}/status").read()
            except (OSError, ValueError):
                continue
            ids = re.search(r"^Uid:(.*)$", text, re.M)
            if ids and "State:\tZ" not in text and any(u == UID or low <= u < low + count for u in map(int, ids[1].split())):
                found.append(int(pid))
        return found

    def send(pids, what):
        for pid in pids:
            try:
                os.kill(pid, what)
            except ProcessLookupError:
                pass

    began = time.monotonic()
    told = set(theirs())
    sh(["systemctl", "kill", "--kill-whom=all", "--signal=SIGTERM", f"user-{UID}.slice"])
    send(told, signal.SIGTERM)
    while (left := theirs()) and time.monotonic() - began < 15:
        if time.monotonic() - began > 5:
            sh(["systemctl", "kill", "--kill-whom=all", "--signal=SIGKILL", f"user-{UID}.slice"])
            send(left, signal.SIGKILL)
        else:
            send(set(left) - told, signal.SIGTERM)
            told |= set(left)
        time.sleep(0.05)
    return time.monotonic() - began


def ee28():
    """Sign-out. Last: it ends the person's service manager."""
    env = create("signed-out", WORK)
    held = two_programs(env, saver("kept-ran"), saver("kept-own"))
    took = sign_out()
    held.wait(timeout=30)
    checks = {
        "the program that was run there saved": saved("kept-ran"),
        "the container's own program saved": saved("kept-own"),
        "over once they had": took < 4.5,
    }
    sh(["systemctl", "stop", f"user@{UID}.service"])
    sh(["systemctl", "start", f"user@{UID}.service"])
    start_network()
    held = two_programs(env, deaf("kept-ran"), deaf("kept-own"))
    long = sign_out()
    held.wait(timeout=30)
    checks["one that ignores it is ended, the sign-out under 10 s"] = 4.5 < long < 10
    check("EE28 sign-out: programs in containers have the sign-out's moment, and it is no longer for them", checks,
          {"took": [took, long], "files": os.listdir(WORK)})


# --- sessions (T2354) -----------------------------------------------------------

# What passes bytes between the test and the sessions' socket, run as a program
# of the person's own manager, as the Terminal's side is.
BRIDGE = """
import os, select, socket, sys
s = socket.socket(socket.AF_UNIX)
s.connect(sys.argv[1])
reading = [0, s]
while True:
    for ready in select.select(reading, [], [])[0]:
        try:
            data = os.read(0, 65536) if ready == 0 else s.recv(65536)
        except ConnectionResetError:
            # One that is refused may be closed before its call is read: the
            # answer is read all the same.
            continue
        if not data:
            sys.exit(0)
        try:
            s.sendall(data) if ready == 0 else os.write(1, data)
        except (BrokenPipeError, ConnectionResetError):
            reading = [s]
"""

INPUT, OUTPUT, SIZE, DETACH, ENDED, IN_FORCE, REPLAYED = range(7)


# The image's Terminal (T2722), with stand-ins: an app with its id where the
# image's own apps are, on a platform made of this machine's Python.
SHARE = "/usr/share/rouge/flatpak"
GRANTS = "/var/lib/rouge/flatpak/grants"
TERMINAL, BESIDE, ELSEWHERE = "com.rougeos.Terminal", "com.rougeos.Beside", "org.example.Terminal"
PLATFORM = "org.rouge.Test.Term"
SOCKET = "xdg-run/rouge-environments/sessions.sock:ro"
INSTALLATION = "ee-terminal"
CONF = f"/etc/flatpak/installations.d/{INSTALLATION}.conf"
OTHER_USER, OTHER_UID = "t2722oth", 52354


def give_python():
    """F31's way to give a stand-in's platform the machine's Python."""
    sys.modules.setdefault("fg", type(sys)("fg"))  # its guest's own helpers, not used here
    spec = importlib.util.spec_from_file_location("software", f"{ROOT}/tests/apps-software-guest.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.give_python


def export_stand_ins(repo):
    """The platform, and an app under each of the three ids, all alike: each asks
    for the socket, and has the bridge."""
    arch = sh("flatpak --default-arch")[1]
    of = f"{PLATFORM}/{arch}/1"
    platform = f"{TMP}/platform"
    give_python()(f"{platform}/files")
    for d in ("bin", "sbin"):
        os.makedirs(f"{platform}/files/{d}", exist_ok=True)
        shutil.copy(os.path.realpath(shutil.which("ldconfig", path="/usr/sbin:/usr/bin")), f"{platform}/files/{d}/ldconfig")
    with open(f"{platform}/metadata", "w") as f:
        f.write(f"[Runtime]\nname={PLATFORM}\nruntime={of}\nsdk={of}\n")
    made = [sh(["flatpak", "build-export", "--runtime", "--files=files", repo, platform, "1"], timeout=600)]
    for app in (TERMINAL, BESIDE, ELSEWHERE):
        tree = f"{TMP}/{app}"
        os.makedirs(f"{tree}/files/bin")
        os.makedirs(f"{tree}/export")
        with open(f"{tree}/metadata", "w") as f:
            f.write(f"[Application]\nname={app}\nruntime={of}\nsdk={of}\ncommand=python3\n\n[Context]\nfilesystems={SOCKET};\n")
        with open(f"{tree}/files/bin/bridge.py", "w") as f:
            f.write(BRIDGE)
        made.append(sh(["flatpak", "build-export", repo, tree, "stable"], timeout=300))
    made.append(sh(f"flatpak build-update-repo {repo} && chmod -R a+rX {repo}"))
    return made


def in_app(app, *args, extra=()):
    return ["flatpak", "run", *extra, "--command=python3", app, "-I", *args]


def terminal(app=TERMINAL, extra=()):
    """What opens the socket from inside `app`, by the path outside has too."""
    return in_app(app, "/app/bin/bridge.py", ASKED, extra=extra)


def first_word(command):
    """What is heard on a connection on which nothing is sent."""
    caller = Caller(command=command)
    said = caller.reply(60)
    caller.close()
    return said


def ee39():
    """The Terminal in its sandbox lists, opens, attaches, resizes, detaches and
    attaches again; no other app, copy or account does anything."""
    if not os.path.isdir(SHARE):
        print("SKIP EE39: not a Rouge image", flush=True)
        return
    read = lambda path: open(path).read() if os.path.exists(path) else ""
    words = lambda path: [l for l in read(path).splitlines()[1:] if l and not l.startswith("#")]
    check("EE39 the image names the Terminal, and the start of the computer put its grant and its override in place", {
        "named": words(f"{SHARE}/terminal") == [TERMINAL],
        "the grant is the one socket": words(f"{GRANTS}/{TERMINAL}") == [f"filesystem {SOCKET}"],
        "the override gives it that and takes the person's folder": sorted(read(f"/var/lib/flatpak/overrides/{TERMINAL}")
            .partition("filesystems=")[2].strip().split(";")) == sorted(["", "!host", "!host:reset", SOCKET])})

    env = sessions_environment("terminal")
    share, repo = f"{TMP}/share", f"{TMP}/repo"
    core = f"{SHARE}/core"
    # The image's own apps stay out of it: its folder is the stand-ins' until the end.
    sh(f"mkdir -p {share}/core && cd {SHARE} && find . -mindepth 1 -maxdepth 1 ! -name core -exec cp -a {{}} {share}/ ';' && chmod 755 {share} {share}/core")
    os.makedirs(os.path.dirname(CONF), exist_ok=True)
    mounts, grants = [], []

    def mount(source, target):
        rc, out = sh(["mount", "--bind", source, target])
        if rc:
            raise RuntimeError(f"mount {target}: {out}")
        mounts.append(target)

    try:
        made = export_stand_ins(repo)
        with open(CONF, "w") as f:
            f.write(f"[Installation \"{INSTALLATION}\"]\nPath={core}\n")
        with open(f"{TMP}/no-conf", "w"):
            pass
        os.chmod(f"{TMP}/no-conf", 0o644)
        if os.path.exists("/etc/flatpak/installations.d/rouge.conf"):
            mount(f"{TMP}/no-conf", "/etc/flatpak/installations.d/rouge.conf")
        mount(share, SHARE)
        into = f"--installation={INSTALLATION}"
        put = sh(f"flatpak remote-add {into} --no-gpg-verify ee file://{repo} && "
                 f"flatpak install {into} -y --noninteractive ee {TERMINAL} {BESIDE}", timeout=900)

        def works():
            inside = in_app(TERMINAL, "-c", "import json, os; f = os.environ['XDG_RUNTIME_DIR'] + '/rouge-environments'; "
                            f"print(json.dumps([f + '/sessions.sock', sorted(os.listdir(f)), os.path.exists('{WORK}/MARK-work')]))")
            seen = as_user(["systemd-run", "--user", "--quiet", "--collect", "--wait", "--pipe", *inside])
            as_terminal = terminal()
            checks = {"its runtime folder has the socket alone, and nothing of the person's folder is there":
                      json.dumps([ASKED, ["sessions.sock"], False]) in seen[1].splitlines()}
            every = answered("List", as_terminal)["environments"]
            checks["it lists the environments"] = [e["id"] for e in every if e["id"] == env] == [env]
            checks["it is refused every call of Settings, and of links"] = all(
                refusal(ask(method, as_terminal, **given)) == "not_allowed" for method, given in (
                    ("Create", {"name": "x", "folders": [WORK]}), ("Rename", {"environment": env, "name": "x"}),
                    ("SetFolders", {"environment": env, "folders": [WORK]}), ("Stop", {"environment": env}),
                    ("Remove", {"environment": env}), ("Fetch", {"environment": env}),
                    ("Link", {"app": TERMINAL, "environment": env}), ("Links", {}), ("Images", {}), ("Apps", {}),
                    ("SetColor", {"environment": env, "color": "red"})))
            session = answered("NewSession", as_terminal, environment=env, rows=24, columns=80, name="shell")["session"]
            checks["it opens a session, and lists it"] = [r["id"] for r in answered("Sessions", as_terminal, environment=env)["sessions"]] == [session]
            one = attach(env, session, command=as_terminal)
            checks["it attaches"] = one.has(REPLAYED)
            one.type("echo mar''ked; stty size\r")
            checks["it types and reads"] = one.sees("marked\r\n") and one.sees("24 80\r\n")
            one.frame(SIZE, size_of(40, 120))
            checks["it resizes"] = one.has(IN_FORCE, size_of(40, 120))
            one.type("stty size\r")
            checks["and the shell has the new size"] = one.sees("40 120\r\n")
            one.frame(DETACH)
            checks["it detaches"] = one.until(lambda c: c.over, 30) and not any(k == ENDED for k, _ in one.frames)
            one.close()
            two = attach(env, session, 40, 120, command=as_terminal)
            checks["it attaches again and sees the replay and its end"] = (
                two.has(REPLAYED) and two.frames[0] == (IN_FORCE, size_of(40, 120)) and b"marked\r\n" in two.output())
            two.type("exit\r")
            checks["it sees the end"] = two.has(ENDED)
            two.close()
            check("EE39 the Terminal, in its sandbox, reaches its sessions", checks,
                  {"made": made, "put": put, "seen": seen, "every": every, "journal": journal(env)})

        guard("EE39 the Terminal, in its sandbox", works)

        session = session_of(env)

        def others_are_refused():
            # Every one below is let as far as the socket, so that it is the service
            # that refuses.
            def grant(app):
                os.makedirs(GRANTS, exist_ok=True)
                write(f"{GRANTS}/{app}", f"rouge-flatpak-grant 1\nfilesystem {SOCKET}\n", uid=0)
                grants.append(f"{GRANTS}/{app}")
            refused = lambda said: refusal(said) == "not_allowed"
            checks, evidence = {}, {}
            grant(BESIDE)
            evidence["beside"] = first_word(terminal(BESIDE, [f"--filesystem={SOCKET}"]))
            checks["another app of the image, given the socket, is refused before any call"] = refused(evidence["beside"])

            def has(app):
                return as_user(["systemd-run", "--user", "--quiet", "--collect", "--wait", "--pipe", "flatpak", "info", "--user", app])[0] == 0
            mine = as_user(["systemd-run", "--user", "--quiet", "--collect", "--wait", "--pipe", "sh", "-c",
                            f"flatpak remote-add --user --no-gpg-verify ee file://{repo} && flatpak install --user -y --noninteractive ee {ELSEWHERE}; "
                            f"flatpak install --user -y --noninteractive ee {TERMINAL}; echo answered $?"], timeout=900)
            evidence["copy"] = mine
            checks["a copy with the Terminal's id from another source is not installed"] = (
                "part of the system" in mine[1] and "answered 0" not in mine[1] and not has(TERMINAL))
            grant(ELSEWHERE)
            evidence["developer"] = first_word(terminal(ELSEWHERE, [f"--filesystem={SOCKET}"]))
            checks["a developer's build under an id of its own is refused before any call"] = (
                has(ELSEWHERE) and refused(evidence["developer"]))
            check("EE39 no other sandboxed app, copy or developer's build reaches the sessions", checks,
                  {**evidence, "journal": journal(env)})

        guard("EE39 no other app", others_are_refused)

        def accounts_are_refused():
            # Another account's Terminal. Its own runtime folder has its own socket;
            # root puts this person's in its place, and lets everyone connect.
            rc, out = sh(["useradd", "--uid", str(OTHER_UID), "--create-home", OTHER_USER])
            if rc:
                raise RuntimeError(f"useradd: {out}")
            sh(["systemctl", "start", f"user@{OTHER_UID}.service"])
            theirs = f"/run/user/{OTHER_UID}/rouge-environments"
            gid = pwd.getpwnam(OTHER_USER).pw_gid
            os.makedirs(theirs, exist_ok=True)
            os.chown(theirs, OTHER_UID, gid)
            if not os.path.lexists(f"{theirs}/sessions.sock"):
                write(f"{theirs}/sessions.sock", "", uid=OTHER_UID)
            os.chmod(ASKED, 0o666)
            mount(ASKED, f"{theirs}/sessions.sock")
            other = ["setpriv", f"--reuid={OTHER_UID}", f"--regid={gid}", "--init-groups", "--", "env", "-i", "PATH=/usr/bin:/usr/sbin",
                     f"HOME=/home/{OTHER_USER}", f"XDG_RUNTIME_DIR=/run/user/{OTHER_UID}",
                     f"DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{OTHER_UID}/bus",
                     "systemd-run", "--user", "--quiet", "--collect", "--pipe",
                     *in_app(TERMINAL, "/app/bin/bridge.py", f"/run/user/{OTHER_UID}/rouge-environments/sessions.sock")]
            # Nothing is sent, and the input stays open: the bridge ends with it.
            process = subprocess.Popen(other, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
            heard, end = b"", time.monotonic() + 60
            while b"\0" not in heard and time.monotonic() < end:
                if select.select([process.stdout], [], [], 1)[0]:
                    piece = os.read(process.stdout.fileno(), 65536)
                    if not piece:
                        break
                    heard += piece
            process.kill()
            process.wait()
            said = heard.split(b"\0")[0]
            check("EE39 another account's Terminal is refused before any call, though it reaches the socket", {
                "refused": bool(said) and refusal(json.loads(said)) == "not_allowed",
                "the session is as it was": [s["id"] for s in listed(env)].count(session) == 1},
                {"heard": heard[-600:].decode(errors="replace"), "journal": journal(env)})
            ask("EndSession", environment=env, session=session)
        guard("EE39 another account", accounts_are_refused)
    finally:
        os.chmod(ASKED, 0o600)
        for target in reversed(mounts):
            sh(["umount", "-l", target])
        for path in [CONF, *grants]:
            if os.path.lexists(path):
                os.unlink(path)
        try:
            pwd.getpwnam(OTHER_USER)
            sh(["systemctl", "stop", f"user@{OTHER_UID}.service"])
            sh(["userdel", "--remove", OTHER_USER])
        except KeyError:
            pass
        env_cmd("remove", env)


class Caller:
    """One connection to the sessions' socket."""

    def __init__(self, unit=None, command=None):
        """`command` is who connects, where it is not a program of the person's
        outside a sandbox: it has to carry bytes as the bridge does."""
        write(f"{TMP}/bridge.py", BRIDGE, uid=0)
        run = ["systemd-run", "--user", "--quiet", "--collect"]
        run += ["--scope", f"--unit={unit}"] if unit else ["--pipe"]
        self.process = subprocess.Popen(prefix() + run + (command or [sys.executable, "-I", f"{TMP}/bridge.py", ASKED]),
                                        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        self.bytes, self.frames, self.over = b"", [], False

    def send(self, data):
        try:
            self.process.stdin.write(data)
            self.process.stdin.flush()
        except BrokenPipeError:
            pass

    def more(self, seconds=0.2):
        if not self.over and select.select([self.process.stdout], [], [], seconds)[0]:
            data = os.read(self.process.stdout.fileno(), 1 << 20)
            self.over = not data
            self.bytes += data
        elif self.over:
            time.sleep(seconds)

    def reply(self, seconds=90):
        end = time.monotonic() + seconds
        while b"\0" not in self.bytes and not self.over and time.monotonic() < end:
            self.more()
        said, _, self.bytes = self.bytes.partition(b"\0")
        return json.loads(said) if said else {"error": "no reply"}

    def frame(self, kind, payload=b""):
        self.send(bytes([kind]) + len(payload).to_bytes(4, "little") + payload)

    def type(self, text):
        self.frame(INPUT, text.encode())

    def until(self, what, seconds=20):
        end = time.monotonic() + seconds
        while True:
            while len(self.bytes) >= 5 and len(self.bytes) >= 5 + int.from_bytes(self.bytes[1:5], "little"):
                length = int.from_bytes(self.bytes[1:5], "little")
                self.frames.append((self.bytes[0], self.bytes[5:5 + length]))
                self.bytes = self.bytes[5 + length:]
            if what(self):
                return True
            if self.over or time.monotonic() > end:
                return False
            self.more()

    def output(self):
        return b"".join(p for k, p in self.frames if k == OUTPUT)

    def sees(self, text, seconds=20):
        return self.until(lambda c: text.encode() in c.output(), seconds)

    def has(self, kind, payload=None, seconds=20):
        return self.until(lambda c: any(k == kind and payload in (None, p) for k, p in c.frames), seconds)

    def close(self):
        self.process.kill()
        self.process.wait()


def ask(method, command=None, **parameters):
    caller = Caller(command=command)
    caller.send(json.dumps({"method": f"com.rougeos.Environments.{method}", "parameters": parameters}).encode() + b"\0")
    said = caller.reply()
    caller.close()
    return said


def answered(method, command=None, **parameters):
    said = ask(method, command, **parameters)
    if "error" in said:
        raise RuntimeError(f"{method}: {said}")
    return said["parameters"]


def refusal(said):
    return said.get("parameters", {}).get("reason") or said.get("error")


def attach(env, session, rows=24, columns=80, command=None):
    caller = Caller(command=command)
    caller.send(json.dumps({"method": "com.rougeos.Environments.Attach", "upgrade": True, "parameters":
                            {"environment": env, "session": session, "rows": rows, "columns": columns}}).encode() + b"\0")
    said = caller.reply()
    if "error" in said:
        caller.close()
        raise RuntimeError(f"attach: {said}")
    return caller


def size_of(rows, columns):
    return rows.to_bytes(2, "little") + columns.to_bytes(2, "little")


def listed(env):
    return answered("Sessions", environment=env)["sessions"]


def holders():
    """The processes that hold a session."""
    found = []
    for pid in os.listdir("/proc"):
        cmd = alive(pid) if pid.isdigit() else None
        if cmd and cmd.startswith("/run/rouge-session "):
            found.append(int(pid))
    return found


def resident(pid):
    return int(re.search(r"VmRSS:\s+(\d+)", open(f"/proc/{pid}/status").read())[1]) * 1024


def session_of(env, **more):
    args = {"environment": env, "rows": 24, "columns": 80, **more}
    return answered("NewSession", **args)["session"]


def sessions_environment(name):
    """An environment with its image loaded, stopped."""
    env = create(name, WORK)
    engine_socket(env)
    env_cmd("stop", env)
    rc, out = ctl("start", "rouge-environments-sessions.socket")
    if rc:
        raise RuntimeError(f"the sessions' socket: {out}")
    return env


def ee29():
    """Start, detach, attach from a second connection, compare, end."""
    env = sessions_environment("sessions")
    write(f"{WORK}/MARK-here", "x")
    session = session_of(env, name="build")
    rows = listed(env)
    every = answered("List")["environments"]
    one = attach(env, session)
    one.has(REPLAYED)
    one.type("pwd; id -u; printf '\\033[1;31mred\\033[0m\\n'; seq 1 2000; X=kept; stty size\r")
    checks = {"it runs in the first folder of a real container": one.sees(f"{WORK}\r\n0\r\n") and one.sees("24 80\r\n")}
    one.sees("24 80\r\n", 5)
    time.sleep(0.5)
    one.until(lambda c: False, 1)
    shown = one.output()
    one.frame(DETACH)
    one.until(lambda c: c.over, 10)
    checks["detach ends the stream and no program"] = one.over and not any(k == ENDED for k, _ in one.frames)
    one.close()
    checks["listed with no window"] = [(r["id"], r["name"], r["folder"], r["windows"]) for r in listed(env)] == [(session, "build", WORK, 0)]
    two = attach(env, session)
    two.has(REPLAYED)
    kinds = [k for k, _ in two.frames]
    checks["size in force, then the replay, then its end"] = (
        two.frames[0] == (IN_FORCE, size_of(24, 80)) and kinds[-1] == REPLAYED and set(kinds[1:-1]) == {OUTPUT})
    checks["the replay is byte for byte what the first window was shown"] = two.output() == shown and b"\r\n1\r\n2\r\n" in shown
    two.type("echo $X-again\r")
    checks["the same shell goes on"] = two.sees("kept-again\r\n")
    three = attach(env, session, 40, 120)
    checks["a third window is told the size in force"] = three.has(IN_FORCE, size_of(24, 80))
    three.type("stty size\r")
    checks["typing in it sets its size, and both are told"] = (
        three.has(IN_FORCE, size_of(40, 120)) and two.has(IN_FORCE, size_of(40, 120)) and three.sees("40 120\r\n"))
    checks["two windows are listed"] = [r["windows"] for r in listed(env)] == [2]
    two.type("trap '' HUP TERM; sleep 333 & echo st''arted\r")
    checks["a program that takes no hangup is there"] = two.sees("started\r\n") and until(
        lambda: any("sleep 333" in (alive(p) or "") for p in unit_processes(env)), 10)
    said = ask("EndSession", environment=env, session=session)
    checks["ended"] = "error" not in said
    checks["both windows hear that the program ended"] = two.has(ENDED) and three.has(ENDED)
    left = [p for p in unit_processes(env) if "sleep 333" in (alive(p) or "")]
    checks["nothing of it runs"] = holders() == [] and left == []
    checks["it is listed no more, and cannot be attached"] = (
        listed(env) == [] and refusal(ask("EndSession", environment=env, session=session)) == "no_session")
    check("EE29 a session: started in a container, detached, attached again as it was, ended", checks,
          {"rows": rows, "every": every, "shown": shown[-600:].decode(errors="replace"), "journal": journal(env)})
    two.close()
    three.close()
    env_cmd("remove", env)


def ee30():
    """A program that writes without end, and a window that stops reading."""
    env = sessions_environment("flood")
    session = session_of(env)
    one = attach(env, session)
    one.type("while :; do seq 1 100000; echo >> /tmp/rounds; done\r")
    one.sees("100000")
    one.frame(DETACH)
    one.close()
    pid = holders()[0]
    time.sleep(5)
    early = resident(pid)
    time.sleep(10)
    late = resident(pid)
    checks = {"its holder's memory is bounded": late < 40 << 20 and late - early < 8 << 20}
    deaf = attach(env, session)
    hears = attach(env, session)
    checks["a window gets the latest, and more keeps coming"] = hears.has(REPLAYED) and hears.until(
        lambda c: len(c.output()) > 40 << 20, 60)
    checks["one that stops reading costs no more than its share"] = resident(pid) < 64 << 20
    checks["and is dropped"] = [r["windows"] for r in listed(env)] == [1]
    helper = int(ctl("show", "-p", "MainPID", "--value", "rouge-environments-sessions.service")[1])
    checks["the service stays small"] = resident(helper) < 32 << 20
    hears.type("\x03")
    checks["ctrl-c stops it"] = hears.sees("# ", 20) or hears.sees("$ ", 1)
    ask("EndSession", environment=env, session=session)
    check("EE30 endless output: nobody stops it, memory is bounded, a window that stops reading is dropped", checks,
          {"memory": [early, late, resident(helper) if alive(helper) else None], "journal": journal(env)})
    deaf.close()
    hears.close()
    env_cmd("remove", env)


def ee31():
    """The service is restarted while a session runs."""
    env = sessions_environment("restart")
    session = session_of(env)
    one = attach(env, session)
    one.type("Y=still; echo s''et\r")
    one.sees("set\r\n")
    rc, _ = ctl("restart", "rouge-environments-sessions.service")
    checks = {"restarted": rc == 0, "the window's stream stops, with no end of the program":
              one.until(lambda c: c.over, 10) and not any(k == ENDED for k, _ in one.frames)}
    checks["the session is listed again"] = [r["id"] for r in listed(env)] == [session]
    two = attach(env, session)
    two.type("echo $Y-here\r")
    checks["and it is the same shell"] = two.sees("still-here\r\n")
    check("EE31 the service restarted while a session runs", checks, {"journal": journal(env)})
    one.close()
    two.close()
    env_cmd("remove", env)


def ee32():
    """What else ends a session: its program, the environment, dev mode."""
    env = sessions_environment("ends")
    first, second = session_of(env), session_of(env)
    one, two = attach(env, first), attach(env, second)
    one.type("exit 3\r")
    checks = {"its program's end is told with its status": one.has(ENDED, (3 << 8).to_bytes(4, "little"))}
    checks["the other stays"] = [r["id"] for r in listed(env)] == [second]
    env_cmd("stop", env)
    checks["the environment stopped: the window hears that it ended"] = two.has(ENDED)
    checks["listing starts nothing"] = listed(env) == [] and state_of(env)["engine"] == "stopped"
    checks["attaching starts nothing"] = (refusal(ask("EndSession", environment=env, session=second)) == "no_session"
                                          and state_of(env)["engine"] == "stopped")
    third = session_of(env)
    checks["a new session starts it again"] = third not in (first, second)
    three = attach(env, third)
    dev_mode(False)
    checks["dev mode off: the stream stops and its last line says why"] = (
        three.until(lambda c: c.over, 15) and b"Developer Mode is off" in three.output() and holders() == [])
    checks["and no new one"] = refusal(ask("NewSession", environment=env, rows=24, columns=80)) == "not_in_dev_mode"
    dev_mode(True)
    checks["an environment there is none of"] = refusal(ask("NewSession", environment="0123456789ab", rows=24,
                                                            columns=80)) == "no_environment"
    check("EE32 a session ends with its program, its environment or dev mode, and says so", checks,
          {"said": three.output()[-300:].decode(errors="replace"), "journal": journal(env)})
    for caller in (one, two, three):
        caller.close()
    env_cmd("remove", env)


def ee33():
    """Who is answered, and what a container can put in the holders' folder."""
    env = sessions_environment("reach")
    session = session_of(env)
    other = socket.socket(socket.AF_UNIX)
    other.bind(f"{RUNTIME}/other.sock")
    os.chown(f"{RUNTIME}/other.sock", UID, -1)
    other.listen()
    other.settimeout(3)
    one = attach(env, session)
    one.type(f"ln -s {RUNTIME}/other.sock /run/rouge-sessions/aaaaaaaaaaaa; echo link''ed\r")
    checks = {"the link is made": one.sees("linked\r\n") and os.path.islink(
        f"{RUNTIME}/rouge-environments/run-{env}/sessions/aaaaaaaaaaaa")}
    checks["it is listed as no session"] = [r["id"] for r in listed(env)] == [session]
    checks["and not attached through"] = refusal(ask("EndSession", environment=env, session="aaaaaaaaaaaa")) == "no_session"
    try:
        other.accept()
        checks["nothing connected to where it leads"] = False
    except TimeoutError:
        checks["nothing connected to where it leads"] = True
    sandboxed = Caller(unit="app-flatpak-com.example.App-1.scope")
    sandboxed.send(json.dumps({"method": "com.rougeos.Environments.List", "parameters": {}}).encode() + b"\0")
    said = sandboxed.reply(20)
    checks["a process in an app's scope is refused"] = refusal(said) == "not_allowed"
    check("EE33 only the person's own programs are answered, and no link leads the service away", checks, {"said": said})
    one.close()
    sandboxed.close()
    other.close()
    os.unlink(f"{RUNTIME}/other.sock")
    env_cmd("remove", env)


def ee34():
    """Sign-out with a session. Before EE28: it ends the person's service manager."""
    env = sessions_environment("session-out")
    for f in glob.glob(f"{WORK}/kept-*"):
        os.unlink(f)
    session = session_of(env)
    one = attach(env, session)
    # It saves at SIGTERM only: a hang-up of its terminal, too early, would end
    # it first.
    write(f"{WORK}/save.sh", saver("kept-session", "TERM"))
    one.type(f"sh {WORK}/save.sh\r")
    ready = until(lambda: os.path.exists(f"{WORK}/kept-session.ready"), 20)
    took = sign_out()
    checks = {
        "a program in the session was running": ready,
        "it saved when asked to end": saved("kept-session"),
        "no holder is left": holders() == [],
        "the sign-out took no longer for it": took < 6,
    }
    one.close()
    sh(["systemctl", "stop", f"user@{UID}.service"])
    sh(["systemctl", "start", f"user@{UID}.service"])
    start_network()
    check("EE34 sign-out: a program in a session has the sign-out's moment, and the session ends", checks,
          {"took": took, "session": session, "journal": journal(env)})
    env_cmd("remove", env)


def ee35():
    """Stop, and a program in a session that saves at one signal only."""
    env = sessions_environment("session-stop")
    for f in glob.glob(f"{WORK}/kept-*"):
        os.unlink(f)
    windows = []
    for name, sig in (("kept-term", "TERM"), ("kept-hup", "HUP")):
        write(f"{WORK}/{name}.sh", saver(name, sig))
        windows.append(attach(env, session_of(env)))
        windows[-1].type(f"sh {WORK}/{name}.sh\r")
    ready = until(lambda: len(glob.glob(f"{WORK}/kept-*.ready")) == 2, 20)
    began = time.monotonic()
    rc, out = env_cmd("stop", env)
    took = time.monotonic() - began
    checks = {
        "both programs were running": ready,
        "stopped": rc == 0,
        "the one that saves at SIGTERM saved": saved("kept-term"),
        "the one that saves at SIGHUP saved": saved("kept-hup"),
        "both windows hear that the program ended": all(w.has(ENDED) for w in windows),
        "no holder is left": holders() == [],
        "no longer than they took": took < 9,
    }
    check("EE35 stop: a program in a session has its moment, whichever of the two signals it saves at", checks,
          {"took": took, "out": out, "files": os.listdir(WORK), "journal": journal(env)})
    for w in windows:
        w.close()
    env_cmd("remove", env)


def ee36():
    """An engine that cannot say whether the kept image is there."""
    env = create("unsure", WORK)
    engine_socket(env)
    env_cmd("run", env, "--", "sh", "-c", ": > /kept-in-the-container")
    podman(env, "stop", "-t", "0", "main")
    env_cmd("stop", env)
    env_cmd("folders", env, "--folder", SECOND)
    # A Podman that answers that one question with neither yes nor no.
    real = "/usr/libexec/t2354-podman"
    os.rename("/usr/bin/podman", real)
    try:
        write("/usr/bin/podman", '#!/bin/sh\ncase "$*" in *"image exists localhost/rouge-env-main") '
              f'echo "no answer" >&2; exit 125;; esac\nexec {real} "$@"\n', uid=0, mode=0o755)
        rc, out = env_cmd("run", env, "--", "true")
        env_cmd("stop", env)
    finally:
        os.replace(real, "/usr/bin/podman")
    rc2, out2 = env_cmd("run", env, "--", "ls", "/kept-in-the-container")
    check("EE36 a kept image is not passed over for the first one", {
        "the start stops, and says why": rc != 0 and "is not known" in out,
        "and at the next all is there": rc2 == 0 and out2.splitlines()[-1] == "/kept-in-the-container",
    }, {"unsure": out, "again": out2})
    env_cmd("remove", env)


def ee37():
    """An image that says what it runs: the main container runs ours."""
    first = create("loads", WORK)
    engine_socket(first)
    env_cmd("remove", first)
    rc, env = env_cmd("create", "--name", "entry", "--image", "localhost/env-entry", "--folder", WORK)
    engine_socket(env)
    made = podman(env, "import", "--change", 'ENTRYPOINT ["/usr/bin/id"]', f"{TMP}/image.tar", "localhost/env-entry")
    rc, out = env_cmd("run", env, "--", "sh", "-c", ": > /kept-in-the-container")
    podman(env, "stop", "-t", "0", "main")
    env_cmd("stop", env)
    env_cmd("folders", env, "--folder", SECOND)
    rc2, out2 = env_cmd("run", env, "--", "ls", "/kept-in-the-container")
    check("EE37 an image with an ENTRYPOINT: the main container stays, also made anew from what was kept", {
        "it runs": rc == 0,
        "and from the kept image": rc2 == 0 and out2.splitlines()[-1] == "/kept-in-the-container",
    }, {"import": made, "first": out, "kept": out2, "journal": journal(env)})
    env_cmd("remove", env)


def ee38():
    """Stop: a job that was stopped goes on to save, and an idle shell is hung
    up on at once, whatever another one still runs."""
    env = sessions_environment("session-idle")
    for f in glob.glob(f"{WORK}/kept-*"):
        os.unlink(f)
    engine_socket(env)
    held = subprocess.Popen(
        prefix() + [ENV_PROG, "run", env, "--", "sh", "-c",
                    f"trap 'echo saved > {WORK}/kept-stopped; exit 0' TERM; touch {WORK}/kept-stopped.ready; "
                    "kill -STOP $$; while :; do sleep 0.1; done"],
        stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    # The idle one first, so that its shell is the only one there is.
    idle = attach(env, session_of(env))
    idle.type("echo ar''med\r")
    ready = idle.sees("armed\r\n")
    shell = [p for p in unit_processes(env) if (alive(p) or "").startswith("-sh ")]
    write(f"{WORK}/busy.sh", f"trap : TERM; touch {WORK}/kept-busy.ready; while :; do sleep 0.1; done")
    busy = attach(env, session_of(env))
    busy.type(f"sh {WORK}/busy.sh\r")
    ready = ready and len(shell) == 1 and until(lambda: len(glob.glob(f"{WORK}/kept-*.ready")) == 2, 20)
    time.sleep(1)
    said = []
    stopping = threading.Thread(target=lambda: said.append(env_cmd("stop", env)))
    stopping.start()
    # When the idle shell went, by the clock that files are dated with.
    gone = None
    while stopping.is_alive() or (shell and gone is None and alive(shell[0])):
        if gone is None and shell and not alive(shell[0]):
            gone = time.time()
        time.sleep(0.05)
    stopping.join()
    rc, out = said[0]
    held.wait(timeout=30)
    # The shells' own limit is 4 s from when all were asked.
    after = None
    if gone is not None and saved("kept-stopped"):
        after = gone - os.stat(f"{WORK}/kept-stopped").st_mtime
    check("EE38 stop: a stopped job saves, and an idle shell is not kept waiting by a busy one", {
        "they were running": ready,
        "stopped": rc == 0,
        "the job that was stopped saved": saved("kept-stopped"),
        "the idle shell was hung up on at once": after is not None and after < 3,
    }, {"after": after, "out": out, "files": os.listdir(WORK), "journal": journal(env)})
    busy.close()
    idle.close()
    env_cmd("remove", env)


# What the service that answers host commands does with a call: passes it to
# `rouge-env serve` with a descriptor of the caller's process and the command's
# own. Says "taken" on its error output, sends the signal asked for a moment
# later, and ends with the command's status, or 125 and the reason.
FRONT = """
import json, os, signal, socket, sys, time
pid, cwd, variables, early = int(sys.argv[1]), sys.argv[2], json.loads(sys.argv[3]), int(sys.argv[4])
conn = socket.socket(socket.AF_UNIX)
conn.connect(os.environ["XDG_RUNTIME_DIR"] + "/rouge-environments/commands.sock")
delay = float(variables.pop("DELAY"))
call = json.dumps({"argv": sys.argv[5:], "cwd": cwd, "env": variables, "fds": [0, 1, 2]}).encode() + b"\\0"
socket.send_fds(conn, [call], [os.pidfd_open(pid), 0, 1, 2])
said = b""
def heard():
    global said
    while b"\\0" not in said:
        more = conn.recv(4096)
        if not more:
            sys.exit(126)
        said += more
    one, said = said.split(b"\\0", 1)
    return json.loads(one)
first = heard()
if "error" in first:
    print("refused:", first["error"], flush=True)
    sys.exit(125)
print("taken", file=sys.stderr, flush=True)
if early:
    time.sleep(delay)
    conn.sendall(json.dumps({"signal": early, "group": False}).encode() + b"\\0")
status = heard()["exit"]
sys.exit(os.waitstatus_to_exitcode(status) % 256)
"""


def installed(*apps, more={}, at=""):
    """These apps installed for the person, of a runtime with a shell, and
    which install each is (as our Flatpak says it: patch 0014). `more` is added
    to an app's metadata; `at` keeps a second use of this apart."""
    arch = os.uname().machine
    rt, repo = f"{TMP}/{at}rt", f"{TMP}/{at}repo"
    path = shutil.which("true", path="/usr/bin")
    os.makedirs(f"{rt}/usr/bin")
    shutil.copy(path, f"{rt}/usr/bin/true")
    with open(f"{rt}/metadata", "w") as f:
        f.write(f"[Runtime]\nname=a.b.Platform\nruntime=a.b.Platform/{arch}/1\n")
    steps = [["flatpak", "build-export", "--runtime", "--files=usr", repo, rt, "1"]]
    for app in apps:
        d = f"{TMP}/{at}{app}"
        os.makedirs(f"{d}/files")
        os.makedirs(f"{d}/export")
        with open(f"{d}/metadata", "w") as f:
            f.write(f"[Application]\nname={app}\nruntime=a.b.Platform/{arch}/1\nsdk=a.b.Platform/{arch}/1\n"
                    "command=true\n" + more.get(app, ""))
        steps.append(["flatpak", "build-export", repo, d, "stable"])
    sh(["chmod", "-R", "a+rwX", TMP])
    steps.append(["flatpak", "remote-add", "--user", "--no-gpg-verify", f"ee40{at}", repo])
    steps.append(["flatpak", "install", "--user", "-y", "--noninteractive", "--no-deps", f"ee40{at}",
                  f"runtime/a.b.Platform/{arch}/1", *[f"app/{a}/{arch}/stable" for a in apps]])
    for step in steps:
        rc, out = as_user(step)
        if rc:
            raise RuntimeError(f"{step}: {out}")
    found = {}
    for app in apps:
        location = as_user(["flatpak", "info", "--show-location", app])[1]
        folder_of_app = location[:location.index(f"/app/{app}/") + len(f"/app/{app}")]
        ino, born = sh(["stat", "-c", "%i %.9W", folder_of_app])[1].split()
        found[app] = f"{int(ino):x}-{int(born.replace('.', '')):x}"
    return found


def stand_in(app, number, install, more=""):
    """A process that the computer takes for `app`: a scope of the app's name
    and a mount over /.flatpak-info, as Flatpak makes them."""
    word = f"rouge-app-install={install}\n" if install else ""
    write(f"{TMP}/info-{number}", f"[Application]\nname={app}\n[Instance]\ninstance-id={number}\n{word}{more}", uid=0)
    seconds = 6000 + number
    box = ["bwrap", "--die-with-parent", "--tmpfs", "/", "--ro-bind", "/usr", "/usr", "--proc", "/proc",
           "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64",
           "--ro-bind", f"{TMP}/info-{number}", "/.flatpak-info", "sleep", str(seconds)]
    scope = subprocess.Popen(prefix() + ["systemd-run", "--user", "--quiet", "--collect", "--scope",
                                         f"--unit=app-flatpak-{app}-{number}", *box], stdin=subprocess.DEVNULL)
    for _ in range(200):
        for pid in sh(["pgrep", "-u", str(UID), "-f", f"^sleep {seconds}$"])[1].split():
            return scope, int(pid)
        time.sleep(0.05)
    raise RuntimeError(f"no stand-in for {app}")


def ee40():
    """A linked app's command (T2356), from the service that answers host
    commands on; that service and the app stood in for, the link written by
    hand, taken away through the socket."""
    env, second = create("linked", WORK), create("second", WORK)
    for each in (env, second):
        engine_socket(each)
    sh(["usermod", "-aG", "wheel", USER])
    ctl("start", "rouge-environments-sessions.socket", "rouge-environments-commands.socket")
    write(f"{TMP}/front.py", FRONT, uid=0)
    app = "a.b.Editor"
    installs = installed(app, "a.b.Other")
    mine = installs[app]
    folder(f"{HOME}/apps/{app}")
    link = f"{HOME}/apps/{app}/rouge-link"
    stands = {
        "editor": stand_in(app, 1, mine),
        "other": stand_in("a.b.Other", 2, installs["a.b.Other"]),
        "no install": stand_in(app, 3, ""),
        "smaller": stand_in(app, 4, mine, "sandbox=true\n"),
        "earlier install": stand_in(app, 5, "1-1"),
    }

    # An `early` signal goes as soon as the call is taken, while the environment
    # still starts: after a pause of a fixed length the command may have run.
    def host(*command, cwd=WORK, popen=False, caller="editor", early=0, delay=0):
        variables = {"GIVEN": "a b", "ROUGE_HOST_COMMAND": "x", "DELAY": str(delay)}
        args = prefix() + ["systemd-run", "--user", "--quiet", "--collect", "--pipe", "--wait", sys.executable, "-I",
                           f"{TMP}/front.py", str(stands[caller][1]), cwd, json.dumps(variables), str(early),
                           *command]
        if popen:
            running = subprocess.Popen(args, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                       stderr=subprocess.PIPE, text=True)
            running.taken = running.stderr.readline().strip()
            return running
        rc, out = sh(args)
        return rc, "\n".join(line for line in out.splitlines() if line != "taken")

    def ended(running, seconds=40):
        try:
            return running.wait(timeout=seconds)
        except subprocess.TimeoutExpired:
            running.kill()
            return None

    def inside(where=None):
        return podman(where or env, "exec", "main", "sh", "-c",
                      "find /proc -maxdepth 2 -name cmdline -exec cat {} + 2>/dev/null")[1]

    def linked(*ids):
        ids = "".join(f"{i};" for i in ids or (env,))
        write(link, f"[link]\ninstall={mine}\nenvironments={ids}\nfolders={WORK};\nrefused=false\n")

    def watched():
        try:
            with open(f"{RUNTIME}/rouge-environments/requests") as f:
                return f.read()
        except FileNotFoundError:
            return ""

    refused = (125, "refused: denied")
    unlinked = host("cat", "/etc/passwd")
    asked = os.path.exists(f"{RUNTIME}/rouge-environments/requests.d/{app}")
    linked()
    ran = host("sh", "-c", 'pwd; echo "$GIVEN"; case "$ROUGE_HOST_COMMAND" in a.b.Editor:*) echo marked;; esac; exit 7')
    elsewhere = host("sh", "-c", "pwd", cwd=PRIVATE)
    others = {caller: host("cat", "/etc/passwd", caller=caller) for caller in stands if caller != "editor"}
    dev_mode(False)
    off = host("sh", "-c", "echo no")
    dev_mode(True)
    before = watched()
    renamed = env_cmd("rename", env, "renamed")
    at_rename = watched()
    stopped = env_cmd("stop", env)
    again = host("sh", "-c", "echo back")
    folders = env_cmd("folders", env, "--folder", WORK, "--folder", SECOND)
    followed = open(link).read()

    # While the environment starts: a stop signal is not taken, an end is.
    env_cmd("stop", env)
    held = host("sh", "-c", "echo went-on", popen=True, early=signal.SIGSTOP)
    held_code, held_out = ended(held), held.stdout.read().strip()
    env_cmd("stop", env)
    cut = host("sh", "-c", f"touch {WORK}/ran-cut", popen=True, early=signal.SIGTERM)
    cut_code = ended(cut)
    env_cmd("stop", env)
    late = host("sh", "-c", f"touch {WORK}/ran-late", popen=True)
    answered("Unlink", app=app)
    late_code = ended(late)

    # Two linked, one command in each; one unlinked.
    linked()
    one = host("sh", "-c", "echo up; sh -c 'env -i sleep 301; true'", popen=True)
    one_up = one.stdout.readline().strip()
    linked(second, env)
    two = host("sh", "-c", "echo up; sleep 303", popen=True)
    two_up = two.stdout.readline().strip()
    before_unlink = watched()
    answered("Unlink", app=app, environment=env)
    told = before != at_rename and before_unlink != watched()
    one_code = ended(one)
    left = inside()
    two_runs = two.poll() is None and "sleep\x00303" in inside(second)
    answered("Unlink", app=app)
    two_code = ended(two)
    after = host("sh", "-c", "echo no")

    # Longer than the time a command has to begin, by a first program that keeps
    # no variable and by one of another user of the container.
    linked()
    own = {"no variables": ("env", "-i", "/bin/sh", "-c"), "another user": ("sudo", "-u", "dev", "/bin/sh", "-c")}
    loop = "trap 'exit 7' TERM; while :; do sleep 0.2; done"
    ends = {k: host(*w, "sleep 35; exit 5", popen=True) for k, w in own.items()}
    told_to = {k: host(*w, loop, popen=True, early=signal.SIGTERM, delay=33) for k, w in own.items()}
    long = {k: ended(r, 60) for k, r in ends.items()}
    signalled = {k: ended(r, 20) for k, r in told_to.items()}
    taken = {k: host(*w, f"echo up; exec sleep {n}", popen=True) for n, (k, w) in zip((304, 305), own.items())}
    taken_up = [r.stdout.readline().strip() for r in taken.values()]
    time.sleep(1)
    began = time.monotonic()
    answered("Unlink", app=app)
    unlink_took = time.monotonic() - began
    taken_codes = {k: ended(r) for k, r in taken.items()}
    taken_left = inside()
    # The app installed anew and linked again: what the earlier install started ends.
    linked()
    earlier = host("sh", "-c", "echo up; exec sleep 306", popen=True)
    earlier_up = earlier.stdout.readline().strip()
    write(link, open(link).read().replace(f"install={mine}", "install=1-1"))
    answered("Link", app=app, environment=second)
    earlier_code = ended(earlier)

    # A parent that starts one after another with no variable, as it is unlinked.
    linked()
    many = "echo up; i=0; while [ $i -lt 3000 ]; do sleep 307 & i=$((i+1)); done; wait"
    forking = host("env", "-i", "/bin/sh", "-c", many, popen=True)
    forking_up = forking.stdout.readline().strip()
    time.sleep(0.3)
    answered("Unlink", app=app)
    forking_code = ended(forking)
    time.sleep(1)
    forking_left = inside().count("sleep\x00307")

    linked()
    env_cmd("remove", env)
    removed = open(link).read()
    for scope, pid in stands.values():
        os.kill(pid, signal.SIGKILL)
        scope.wait(timeout=10)
    sh(["gpasswd", "-d", USER, "wheel"])
    check("EE40 a linked app's commands run in its environment", {
        "unlinked": unlinked == refused and asked,
        "runs in the folder, with the variable and the mark": ran == (7, f"{WORK}\na b\nmarked"),
        "another working folder is the first": elsewhere == (0, WORK),
        "another app is refused": others["other"] == refused,
        "a sandbox with no install is refused": others["no install"] == refused,
        "a smaller sandbox is refused": others["smaller"] == refused,
        "a copy of an earlier install is refused": others["earlier install"] == refused,
        "dev mode off": off == refused,
        "after a rename and a stop": renamed[0] == 0 and stopped[0] == 0 and again == (0, "back"),
        "the link follows the folders": folders[0] == 0 and f"folders={WORK};{SECOND};" in followed,
        "a stop signal while it starts is not taken": held_code == 0 and held_out == "went-on",
        "an end while it starts ends it": cut.taken == "taken" and cut_code == 256 - signal.SIGTERM
        and not os.path.exists(f"{WORK}/ran-cut"),
        "unlinked while it starts, it does not run": late.taken == "taken" and late_code not in (0, None)
        and not os.path.exists(f"{WORK}/ran-late"),
        "taken away, the command ends": one_up == "up" and one_code not in (0, None),
        "nothing of it runs on, a child with no mark included": "sleep\x00301" not in left,
        "the other environment's command goes on": two_up == "up" and two_runs,
        "and ends when that one is taken too": two_code not in (0, None),
        "the next is refused": after == refused,
        "linked anew after a new install, the earlier one's command ends": earlier_up == "up"
        and earlier_code not in (0, None),
        "one that forks without a pause leaves nothing": forking_up == "up" and forking_code not in (0, None)
        and forking_left == 0,
        "a long command ends by itself, whatever it shows": long == {k: 5 for k in own},
        "a signal reaches it": signalled == {k: 7 for k in own},
        "and unlink ends it at once": taken_up == ["up", "up"] and unlink_took < 10
        and all(c not in (0, None) for c in taken_codes.values())
        and "sleep\x00304" not in taken_left and "sleep\x00305" not in taken_left,
        "the watched file tells of a rename and an unlink": told,
        "a removed environment leaves the link": "environments=\n" in removed and "folders=\n" in removed,
    }, {"unlinked": unlinked, "ran": ran, "elsewhere": elsewhere, "others": others, "off": off, "again": again,
        "followed": followed, "held": [held_code, held_out], "cut": cut_code, "late": late_code, "one": one_code,
        "forking": [forking_code, forking_left], "long": long, "signalled": signalled, "taken": [taken_up, unlink_took, taken_codes], "left": left, "two": [two_up, two_runs, two_code], "after": after, "removed": removed,
        "journal": journal(env)})


# What an environment is asked about itself: its variables, every socket file it
# has, the kernel's list of sockets, and whether the desktop's can be opened. It
# makes a socket of its own first, so that a search that finds nothing fails.
DISPLAY_PROBE = """
socat UNIX-LISTEN:/tmp/own.sock,unlink-early /dev/null >/dev/null 2>&1 &
own=$!
for i in $(seq 100); do [ -S /tmp/own.sock ] && break; sleep 0.1; done
echo @vars; export -p
echo @sockets; find / '(' -path /proc -o -path /sys ')' -prune -o -type s -print 2>/dev/null
# One that is mounted by itself is a plain file to find, which reads the folder.
while read -r _ _ _ _ at _; do [ -S "$at" ] && echo "$at"; done < /proc/self/mountinfo
echo @kernel; cat /proc/net/unix
echo @open; for s in "$@"; do socat -u OPEN:/dev/null "$s" >/dev/null 2>&1 && echo "$s"; done
echo @end
kill $own
"""
DISPLAY_VARS = ("WAYLAND_DISPLAY", "WAYLAND_SOCKET", "DISPLAY", "XAUTHORITY", "DBUS_SESSION_BUS_ADDRESS")


def ee41():
    """No socket of the desktop's in an environment, by a command or a session
    (T1031, D435): no environment has a way to ask for windows."""
    env = sessions_environment("no-display")
    made_x11 = not os.path.isdir("/tmp/.X11-unix")
    if made_x11:
        os.mkdir("/tmp/.X11-unix")
        os.chmod("/tmp/.X11-unix", 0o1777)
    # What a desktop listens on, so that there is something to find.
    paths = [f"{RUNTIME}/wayland-0", "/tmp/.X11-unix/X93", f"{RUNTIME}/bus"]
    stand_ins, abstract = [], "t1031-abstract"
    made = [p for p in paths if not os.path.exists(p)]
    for path in (*made, "\0" + abstract):
        s = socket.socket(socket.AF_UNIX)
        s.bind(path)
        s.listen(16)
        if path[0] != "\0":
            os.chown(path, UID, -1)
        stand_ins.append(s)
    opened = [f"UNIX-CONNECT:{p}" for p in paths] + [f"ABSTRACT-CONNECT:{abstract}"]
    said = {}
    try:
        ctl("set-environment", "WAYLAND_DISPLAY=wayland-0", "DISPLAY=:93", "XAUTHORITY=/nowhere")
        # The computer, asked the same: it has each of them.
        outside = [o for o in opened if as_user(["socat", "-u", "OPEN:/dev/null", o])[0] == 0]
        write(f"{WORK}/probe.sh", DISPLAY_PROBE)
        caller = ["env", "WAYLAND_DISPLAY=wayland-0", "DISPLAY=:93", ENV_PROG]
        said["a command"] = as_user([*caller, "run", env, "--", "sh", f"{WORK}/probe.sh", *opened])[1]
        window = attach(env, session_of(env))
        window.type(f"sh {WORK}/probe.sh {' '.join(opened)} > {WORK}/probe.out; echo do''ne\r")
        window.sees("done\r\n", 60)
        said["a session"] = open(f"{WORK}/probe.out").read()
        window.close()
    finally:
        ctl("unset-environment", "WAYLAND_DISPLAY", "DISPLAY", "XAUTHORITY")
        for s in stand_ins:
            s.close()
        for path in (*made, f"{WORK}/probe.sh", f"{WORK}/probe.out"):
            if os.path.lexists(path):
                os.unlink(path)
        if made_x11:
            os.rmdir("/tmp/.X11-unix")
        env_cmd("remove", env)
    checks = {"on the computer each is there to open": outside == opened}
    for how, text in said.items():
        parts = dict(re.findall(r"^@(\w+)\n(.*?)(?=^@)", text, re.M | re.S))
        looked = {"vars", "sockets", "kernel", "open"} <= set(parts)
        names = re.findall(r"^(?:export |declare -x )(\w+)", parts.get("vars", ""), re.M)
        found = parts.get("sockets", "").split()
        others = [f for f in found if f != "/tmp/own.sock" and not re.fullmatch(r"/run/rouge-sessions/[0-9a-f]{12}", f)]
        checks[f"{how}: it looked, and saw its own socket"] = looked and "PATH" in names and "/tmp/own.sock" in found
        checks[f"{how}: no variable names a display or a bus"] = looked and not set(names) & set(DISPLAY_VARS)
        checks[f"{how}: no socket file but its own and the sessions'"] = looked and others == []
        checks[f"{how}: the computer's abstract socket is not listed"] = looked and abstract not in parts["kernel"]
        checks[f"{how}: none of the desktop's can be opened"] = looked and parts["open"] == ""
    check("EE41 an environment has no socket of the desktop's and no name of one", checks,
          {"outside": outside, "said": said})


# The first environment and the download of an image (T2867).

# A registry of one image: the test's own, a layer of random bytes more so that
# there is something to see go by. The file `registry.mode` says how it
# behaves: "slow", "cut" (it breaks off in the middle of a layer), "stall" (it
# sends half of a layer and no more while the file says so), "dead" (the same,
# and that connection never goes on, whatever the file says later) or "mute" (it
# answers nothing while the file says so).
REGISTRY = """
import gzip, hashlib, io, json, os, select, socket, sys, tarfile, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
tmp, port = sys.argv[1], int(sys.argv[2])
filler = io.BytesIO()
with tarfile.open(fileobj=filler, mode="w") as t:
    info = tarfile.TarInfo("filler"); info.size = 8 << 20
    t.addfile(info, io.BytesIO(os.urandom(info.size)))
blobs = {}
def put(b):
    d = "sha256:" + hashlib.sha256(b).hexdigest(); blobs[d] = b; return d
layers = [open(f"{tmp}/image.tar", "rb").read(), filler.getvalue()]
config = json.dumps({"architecture": {"aarch64": "arm64", "x86_64": "amd64"}[os.uname().machine], "os": "linux", "config": {},
    "rootfs": {"type": "layers", "diff_ids": ["sha256:" + hashlib.sha256(r).hexdigest() for r in layers]}}).encode()
def built(layers, config):
    packed = [gzip.compress(r, 1) for r in layers]
    return json.dumps({"schemaVersion": 2, "mediaType": "application/vnd.oci.image.manifest.v1+json",
        "config": {"mediaType": "application/vnd.oci.image.config.v1+json", "digest": put(config), "size": len(config)},
        "layers": [{"mediaType": "application/vnd.oci.image.layer.v1.tar+gzip", "digest": put(z), "size": len(z)} for z in packed]}).encode()
first = built(layers, config)
# A newer build of the same name: a layer more, with /etc/build-2.
newer = io.BytesIO()
with tarfile.open(fileobj=newer, mode="w") as t:
    info = tarfile.TarInfo("etc/build-2"); info.size = 2
    t.addfile(info, io.BytesIO(b"2\\n"))
changed = json.loads(config)
changed["rootfs"]["diff_ids"].append("sha256:" + hashlib.sha256(newer.getvalue()).hexdigest())
second = built(layers + [newer.getvalue()], json.dumps(changed).encode())
def mode():
    try:
        return open(f"{tmp}/registry.mode").read()
    except OSError:
        return ""
class Registry(BaseHTTPRequestHandler):
    def do_HEAD(self):
        self.do_GET(False)
    def do_GET(self, body=True):
        while mode() == "mute":
            time.sleep(0.2)
        p = self.path
        if p == "/v2/":
            return self.say(b"{}", "application/json", body)
        if "/manifests/" in p and mode() != "gone":
            manifest = second if os.path.exists(f"{tmp}/registry.newer") else first
            return self.say(manifest, "application/vnd.oci.image.manifest.v1+json", body, put(manifest))
        b = blobs.get(p.rsplit("/", 1)[1])
        if "/blobs/" in p and b:
            return self.say(b, "application/octet-stream", body, big=len(b) > 100000)
        missing = b'{"errors":[{"code":"MANIFEST_UNKNOWN","message":"manifest unknown"}]}'
        self.send_response(404)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(missing)))
        self.end_headers()
        if body:
            self.wfile.write(missing)
    def say(self, b, kind, body, digest=None, big=False):
        self.send_response(200)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(b)))
        if digest:
            self.send_header("Docker-Content-Digest", digest)
        self.end_headers()
        if not body:
            return
        how = mode() if big else ""
        if how == "cut":
            self.wfile.write(b[:len(b) // 2])
            self.wfile.flush()
            return self.connection.shutdown(2)
        for i in range(0, len(b), 128 << 10):
            while i >= len(b) // 2 and big and mode() == "stall":
                self.wfile.flush()
                time.sleep(0.2)
            if i >= len(b) // 2 and big and mode() == "dead":
                self.wfile.flush()
                while not (select.select([self.connection], [], [], 1)[0]
                           and self.connection.recv(1, socket.MSG_PEEK) == b""):
                    pass
                print("the engine closed a dead connection", file=sys.stderr, flush=True)
                return
            self.wfile.write(b[i:i + (128 << 10)])
            # Slowly up to the stall too: the engine says how far once a second.
            if big and mode() in ("slow", "stall", "dead"):
                time.sleep(0.1)
ThreadingHTTPServer(("127.0.0.1", port), Registry).serve_forever()
"""


def ee49():
    """The list of images, and what Create makes of each word."""
    at = lambda: {e["id"]: e["image"] for e in records()}
    images = answered("Images")["images"]
    checks = {"the list is in the file's order, with one default": images == [
        {"id": "other", "name": "Other 2", "image": OTHER_IMAGE, "default": False},
        {"id": "test", "name": "Test 1", "image": FETCHED, "default": True}]}
    before = at()
    plain = answered("Create", name="Plain", folders=[WORK])["environment"]
    chosen = answered("Create", name="Chosen", folders=[WORK], image="other")["environment"]
    checks["left out, the default"] = at()[plain] == FETCHED
    checks["with an id, that one"] = at()[chosen] == OTHER_IMAGE
    said = ask("Create", name="No", folders=[WORK], image="nothing")
    checks["an unknown id is refused, and nothing made"] = refusal(said) == "image" and len(at()) == len(before) + 2
    checks["a full name is no id"] = refusal(ask("Create", name="No", folders=[WORK], image=FETCHED)) == "image"
    listing = env_cmd("images")
    checks["rouge-env lists them"] = listing[0] == 0 and json.loads(listing[1]) == images
    made = [env_cmd("create", "--name", "by-command", *words, "--folder", WORK)
            for words in ([], ["--image", "other"], ["--image", "localhost/any"])]
    checks["rouge-env takes an id, a full name or nothing"] = (
        [(rc, at().get(env)) for rc, env in made] == [(0, FETCHED), (0, OTHER_IMAGE), (0, "localhost/any")])
    write(NAMED, f"rouge-environment-image 1\n{FETCHED}\n", uid=0)
    listed_still = [e["id"] for e in answered("List")["environments"]]
    checks["a bad file: the environments are still listed"] = set(listed_still) >= {plain, chosen}
    checks["and no list and no new one"] = (refusal(ask("Images")) == "failed"
        and refusal(ask("Create", name="No", folders=[WORK])) == "failed" and len(at()) == len(listed_still))
    checks["the log says what is wrong"] = "line 1 is not" in sh(f"journalctl _UID={UID} -o cat --no-pager")[1]
    write(NAMED, LIST, uid=0)
    checks["a changed list changes no environment"] = at()[chosen] == OTHER_IMAGE
    for env in [e["id"] for e in answered("List")["environments"] if e["id"] not in before]:
        answered("Remove", environment=env)
    check("EE49 the images to choose from: Create takes an id of the list, the default without one", checks,
          {"images": images, "said": said, "made": made, "journal": journal("*")})


def ee50():
    """The installed apps whose package asks to run commands: the package's word
    alone, of the person's installation and another."""
    asks = "\n[Session Bus Policy]\norg.freedesktop.Flatpak=talk\n"
    user = ["x.y.Asks", "x.y.Quiet", "x.y.Granted", "x.y.Refused", "x.y.Mine"]
    installed(*user, more={a: asks for a in ("x.y.Asks", "x.y.Refused")}, at="ee50")
    rc, out = as_user(["flatpak", "override", "--user", "--talk-name=org.freedesktop.Flatpak", "x.y.Granted"])
    rc2, out2 = as_user(["flatpak", "override", "--user", "--no-talk-name=org.freedesktop.Flatpak", "x.y.Refused"])
    granted = as_user(["flatpak", "info", "--show-permissions", "x.y.Granted"])[1]
    # Another installation, as the image's and the system's are: one app of its
    # own, and x.y.Mine, which the person's own installation has too.
    conf, core, repo = "/etc/flatpak/installations.d/ee50.conf", f"{TMP}/ee50core", f"{TMP}/ee50repo"
    os.makedirs(core)
    os.makedirs(os.path.dirname(conf), exist_ok=True)
    try:
        arch = os.uname().machine
        for app in ("x.y.Theirs", "x.y.Mine"):
            d = f"{TMP}/ee50sys{app}"
            os.makedirs(f"{d}/files")
            os.makedirs(f"{d}/export")
            with open(f"{d}/metadata", "w") as f:
                f.write(f"[Application]\nname={app}\nruntime=a.b.Platform/{arch}/1\n"
                        f"sdk=a.b.Platform/{arch}/1\ncommand=true\n{asks}")
            sh(["flatpak", "build-export", repo, d, "stable"])
        with open(conf, "w") as f:
            f.write(f"[Installation \"ee50\"]\nPath={core}\n")
        put = sh(f"flatpak --installation=ee50 remote-add --no-gpg-verify ee file://{repo} && "
                 f"flatpak --installation=ee50 install -y --noninteractive --no-deps ee app/x.y.Theirs/{arch}/stable "
                 f"app/x.y.Mine/{arch}/stable && chmod -R a+rX {core}")
        both = as_user(["flatpak", "list", "--app", "--columns=application,installation"])[1]
        said = answered("Apps")["apps"]
    finally:
        os.unlink(conf)
        # What EE40 installs has to find none of this.
        as_user(["flatpak", "uninstall", "--user", "-y", "--noninteractive", "--delete-data", *user, "a.b.Platform"])
        as_user(["flatpak", "remote-delete", "--user", "--force", "ee40ee50"])
        for app in ("x.y.Granted", "x.y.Refused"):
            as_user(["flatpak", "override", "--user", "--reset", app])
    check("EE50 Apps lists the installed apps whose package asks, and no other", {
        "the others are installed": put[0] == 0 and both.count("x.y.Mine") == 2,
        "the override grants it, so the row tries something": rc == 0 and rc2 == 0 and "org.freedesktop.Flatpak=talk" in granted,
        "asks, in the person's installation": "x.y.Asks" in said,
        "asks, though the person's override says no": "x.y.Refused" in said,
        "does not ask": "x.y.Quiet" not in said,
        "granted by an override alone": "x.y.Granted" not in said,
        "asks, in another installation": "x.y.Theirs" in said,
        "in both, the person's own package counts": "x.y.Mine" not in said,
        "nothing else, each once, sorted": [a for a in said if a.startswith("x.y.")] == ["x.y.Asks", "x.y.Refused", "x.y.Theirs"],
    }, {"said": said, "installed": both, "put": put, "journal": journal("*")})


def colored(other):
    """Each environment's color (T2951), beside `other`."""
    words = ["red", "orange", "yellow", "green", "teal", "blue", "purple", "pink"]
    colors = lambda: {e["id"]: e["color"] for e in answered("List")["environments"]}
    live = sessions_environment("colored")
    first = colors()
    checks = {"two environments, two colors": first[live] != first[other] and {first[live], first[other]} <= set(words)}
    session = session_of(live)
    one = attach(live, session)
    one.type("X=was; echo s''et\r")
    one.sees("set\r\n")
    said = f"{RUNTIME}/rouge-environments/requests"
    before = open(said).read()
    new = next(w for w in words if w != first[live])
    answered("SetColor", environment=live, color=new)
    checks["set, and said to have changed"] = colors()[live] == new and open(said).read() != before
    one.type("echo $X-still\r")
    checks["the running session goes on"] = one.sees("was-still\r\n") and not any(k == ENDED for k, _ in one.frames)
    answered("Rename", environment=live, name="Colored")
    ctl("restart", "rouge-environments-sessions.service")
    checks["kept after a rename and a new start of the service"] = colors()[live] == new
    checks["an unknown word is refused, and nothing changed"] = (
        refusal(ask("SetColor", environment=live, color="mauve")) == "color" and colors()[live] == new)
    record = f"{HOME}/config/environments/{live}/environment.json"
    old = json.loads(open(record).read())
    del old["color"]
    write(record, json.dumps(old))
    checks["a record of before: a color, the same twice, nothing written"] = (
        colors()[live] == colors()[live] in words and json.loads(open(record).read()) == old)
    one.close()
    answered("Stop", environment=live)
    answered("Remove", environment=live)
    return checks


class Registry:
    """In the person's network, where the engine reaches it at 127.0.0.1."""

    def __init__(self, mode=""):
        self.mode(mode)
        write(f"{TMP}/registry.py", REGISTRY, uid=0)
        self.process = subprocess.Popen(prefix() + [NET_PROG, "podman", sys.executable, "-I", f"{TMP}/registry.py", TMP, str(PORT)],
                                        stdin=subprocess.DEVNULL, start_new_session=True)
        time.sleep(3)

    def mode(self, mode):
        write(f"{TMP}/registry.mode", mode, uid=0)

    def stop(self):
        if self.process.poll() is None:
            os.killpg(self.process.pid, signal.SIGKILL)
            self.process.wait()


def switch(on):
    """As the account service writes the file: a new one in its place."""
    write(f"{ACCOUNT}.new", json.dumps({"version": 1, "accounts": [{"own": True, "dev_mode": on}]}), uid=0)
    os.rename(f"{ACCOUNT}.new", ACCOUNT)


def records():
    """The records on disk, without asking anything."""
    found = []
    for path in glob.glob(f"{HOME}/config/environments/*/environment.json"):
        with open(path) as f:
            found.append(json.load(f))
    return found


def waited(what, seconds=60):
    end = time.monotonic() + seconds
    while True:
        said = what()
        if said or time.monotonic() > end:
            return said
        time.sleep(0.2)


def setup_of(env):
    return next((e["setup"] for e in answered("List")["environments"] if e["id"] == env), None)


def fetched(env, seconds=120):
    """The setup once it is ready or has failed."""
    said = waited(lambda: (s := setup_of(env)) and s["state"] in ("ready", "failed") and s, seconds)
    return said or setup_of(env)


def types(env):
    """A session in it, and whether it answers a typed command."""
    session = session_of(env)
    one = attach(env, session)
    one.has(REPLAYED)
    one.type("echo ty''ped; id -u\r")
    seen = one.sees("typed\r\n0\r\n", 30)
    one.close()
    return seen


def ee42():
    """Development mode on makes the first environment, once."""
    for leftover in glob.glob(f"{HOME}/config/environments/*"):
        shutil.rmtree(leftover) if os.path.isdir(leftover) else os.unlink(leftover)
    switch(False)
    registry = Registry()
    rc, out = ctl("start", "rouge-environments-first.service", "rouge-environments-sessions.socket")
    ctl("stop", "rouge-environments-sessions.service")
    before = records()
    switch(True)
    made = waited(records)
    # Nothing is asked: `first` starts the service, and that downloads.
    arrived = made and waited(lambda: is_there(made[0]["id"]), 120)
    time.sleep(2)
    checks = {
        "nothing before": rc == 0 and before == [],
        "one, made with nothing asking": len(records()) == 1,
        "it is Development, of the folder Projects, of the image that the system names":
            [(r["name"], r["folders"], r["image"]) for r in made] == [("Development", [f"{USERDIR}/Projects"], FETCHED)],
        "the folder is there": os.path.isdir(f"{USERDIR}/Projects"),
        "the mark is there": os.path.isfile(MARK),
        "and the watching ends": waited(lambda: ctl("is-active", "rouge-environments-first.service")[1] == "inactive"),
    }
    switch(False)
    time.sleep(2)
    switch(True)
    time.sleep(3)
    checks["off and on again: still that one"] = [r["id"] for r in records()] == [r["id"] for r in made]
    said = answered("List")
    every = said["environments"]
    checks["List says development mode is on, with its environment"] = said.get("dev_mode") is True and len(every) == 1
    checks["its image came with nothing asking"] = bool(arrived)
    checks["and it is listed with it"] = [(e["setup"], e["image"]) for e in every] == [({"state": "ready"}, FETCHED)]
    registry.stop()
    answered("Remove", environment=every[0]["id"])
    switch(False)
    time.sleep(2)
    switch(True)
    time.sleep(3)
    checks["removed: the change of the mode does not bring it back"] = records() == []
    checks["nor does a List or a sign-in"] = answered("List")["environments"] == [] and env_cmd("first")[0] == 0 and records() == []
    checks["the folder stays"] = os.path.isdir(f"{USERDIR}/Projects")
    os.unlink(MARK)
    own = answered("Create", name="Own", folders=[WORK])["environment"]
    answered("Remove", environment=own)
    checks["who made their own and removed it gets none"] = answered("List")["environments"] == [] and os.path.isfile(MARK)
    checks["on, with the last one removed: said on, with none"] = answered("List") == {"environments": [], "dev_mode": True, "takes_no_folder": True}
    switch(False)
    checks["off: said off, with none"] = answered("List") == {"environments": [], "dev_mode": False, "takes_no_folder": True}
    switch(True)
    ctl("stop", "rouge-environments-first.service")
    check("EE42 development mode makes the first environment once, downloads its image, and a removed one does not come back", checks,
          {"out": out, "made": made, "now": records(), "journal": journal("*")})


def ee43():
    """The download starts when the environment is made; how far it is, is
    said, and a session asked for meanwhile opens when it is there."""
    registry = Registry("slow")
    try:
        env = answered("Create", name="Downloads", folders=[WORK])["environment"]
        checks = {"downloading as it is made": setup_of(env)["state"] == "fetching"}
        said = ask("NewSession", environment=env, rows=24, columns=80)
        checks["a session asked for meanwhile waits for it"] = refusal(said) == "preparing"
        going = waited(lambda: (s := setup_of(env))["state"] == "fetching" and s.get("received") and s, 60)
        checks["it says how far"] = bool(going) and 0 < going["received"] <= going["total"]
        checks["a second try says preparing too"] = refusal(ask("NewSession", environment=env, rows=24, columns=80)) == "preparing"
        registry.mode("")
        done = fetched(env)
        checks["then it is there"] = done == {"state": "ready"}
        checks["a session in it answers a typed command"] = types(env)
        check("EE43 the image is downloaded from the making on, with how far it is, and a session opens when it is there", checks,
              {"said": said, "going": going, "done": done, "journal": journal(env)})
        answered("Remove", environment=env)
    finally:
        registry.stop()


def ee44():
    """No network, a broken download, a full disk, a Stop: a state that says
    so, nothing half made, and a retry that works."""
    env = answered("Create", name="Fails", folders=[WORK])["environment"]
    store = f"{HOME}/config/environments/{env}/store"

    def nothing_made():
        answered("Stop", environment=env)
        rc, url = env_cmd("socket", env)
        _, images = podman(env, "images", "--format", "{{.Repository}}:{{.Tag}}")
        _, containers = podman(env, "ps", "-aq")
        answered("Stop", environment=env)
        return rc == 0 and FETCHED not in images and containers == ""

    checks = {}
    answered("Fetch", environment=env)
    down = fetched(env)
    checks["no registry to reach: no_network"] = down == {"state": "failed", "reason": "no_network"}
    registry = Registry("cut")
    try:
        answered("Fetch", environment=env)
        cut = fetched(env)
        checks["a download that breaks off: broken"] = cut == {"state": "failed", "reason": "broken"}
        checks["and it leaves no image and no container"] = nothing_made()
        os.mkdir(f"{TMP}/full")
        rc, out = sh(["mount", "-t", "tmpfs", "-o", f"size=2m,uid={UID},mode=0700", "full", store])
        registry.mode("")
        answered("Fetch", environment=env)
        full = fetched(env)
        checks["a full disk: disk_full"] = rc == 0 and full == {"state": "failed", "reason": "disk_full"}
        answered("Stop", environment=env)
        sh(["umount", "-l", store])
        registry.mode("slow")
        answered("Fetch", environment=env)
        waited(lambda: setup_of(env).get("received"), 60)
        answered("Stop", environment=env)
        time.sleep(3)
        checks["a Stop ends the download, and that is no failure"] = setup_of(env) == {"state": "waiting"}
        registry.mode("")
        answered("Fetch", environment=env)
        done = fetched(env)
        checks["the retry works"] = done == {"state": "ready"}
        checks["and a session in it answers"] = types(env)
        check("EE44 a download that fails leaves a state that says why, and nothing half made", checks,
              {"down": down, "cut": cut, "full": full, "done": done, "journal": journal(env)})
        answered("Remove", environment=env)
    finally:
        sh(["umount", "-l", store])
        registry.stop()


def ee45():
    """Settings' calls on the interface."""
    env = answered("Create", name="Calls", folders=[WORK])["environment"]
    link = f"{WORK}/link-out"
    checks = {
        "a bad name is refused": refusal(ask("Create", name="", folders=[WORK])) == "name",
        "a folder outside is refused, and named": ask("Create", name="x", folders=[WORK, PRIVATE + "/../x"])["parameters"]
            == {"reason": "folder", "field": PRIVATE + "/../x"},
        "a link is no folder": refusal(ask("SetFolders", environment=env, folders=[link])) == "folder",
        "no list of folders is malformed": ask("SetFolders", environment=env).get("error") == "com.rougeos.Environments.BadRequest",
        "no such environment": refusal(ask("Rename", environment="0123456789ab", name="y")) == "no_environment",
    }
    answered("Rename", environment=env, name="Renamed")
    checks["it is renamed"] = [e["name"] for e in answered("List")["environments"] if e["id"] == env] == ["Renamed"]
    # The download that the making started, and its engine.
    answered("Stop", environment=env)
    checks["stopped, no restart is needed"] = answered("SetFolders", environment=env, folders=[WORK, SECOND]) == {"restart_needed": False}
    engine_socket(env)
    podman(env, "run", "-d", "--name", "holds", "--network=host", IMAGE, "sleep", "600")
    checks["with something running, one is"] = answered("SetFolders", environment=env, folders=[WORK]) == {"restart_needed": True}
    switch(False)
    checks["with development mode off, nothing is made or changed"] = all(refusal(ask(m, **p)) == "not_in_dev_mode" for m, p in (
        ("Create", {"name": "x", "folders": [WORK]}), ("Rename", {"environment": env, "name": "z"}),
        ("SetFolders", {"environment": env, "folders": [WORK]}), ("Fetch", {"environment": env}),
        ("SetColor", {"environment": env, "color": "red"})))
    switch(True)
    checks.update(colored(env))
    switch(False)
    answered("Stop", environment=env)
    answered("Remove", environment=env)
    switch(True)
    checks["removed, whatever the mode: the record goes and the folders stay"] = (
        not os.path.exists(f"{HOME}/config/environments/{env}") and os.path.isfile(f"{WORK}/MARK-work"))
    check("EE45 the calls of Settings do what they say, and refuse with the word at fault", checks, {"journal": journal(env)})


def ee46():
    """The store lost the image: what List says and what a session says agree."""
    registry = Registry()
    try:
        env = answered("Create", name="Lost", folders=[WORK])["environment"]
        answered("Fetch", environment=env)
        checks = {"there first": fetched(env) == {"state": "ready"}}
        engine_socket(env)
        rc, out = podman(env, "rmi", "--force", FETCHED)
        checks["the image is taken from the store"] = rc == 0 and podman(env, "image", "exists", FETCHED)[0] == 1
        said = ask("NewSession", environment=env, rows=24, columns=80)
        checks["a session asks for it"] = refusal(said) == "preparing"
        said = waited(lambda: (s := ask("NewSession", environment=env, rows=24, columns=80)) and "error" not in s and s, 90)
        checks["and there is one once it is downloaded again"] = bool(said) and "error" not in said
        checks["which List says too"] = setup_of(env) == {"state": "ready"}
        check("EE46 an image that the store lost is downloaded again, not said to be ready", checks,
              {"out": out, "said": said, "journal": journal(env)})
        answered("Remove", environment=env)
    finally:
        registry.stop()


def ee47():
    """A removal that cannot delete everything: gone all the same, and the rest
    at a later look."""
    registry = Registry()
    try:
        ctl("start", "rouge-environments-sessions.socket")
        switch(True)
        env = answered("Create", name="Cut", folders=[WORK])["environment"]
        folder_ = f"{HOME}/config/environments/{env}"
        aside = f"{HOME}/config/environments/gone-{env}"
        answered("Fetch", environment=env)
        checks = {"there first": fetched(env) == {"state": "ready"}}
        # What the person's IDs cannot delete: the deletion stops in it.
        os.mkdir(f"{folder_}/store/graph/stuck")
        write(f"{folder_}/store/graph/stuck/file", "x", uid=0)
        said = ask("Remove", environment=env)
        checks["it is removed and not listed"] = "error" not in said and not os.path.lexists(folder_) and in_list(env) == {}
        time.sleep(3)
        # Folders are moved up as they are emptied: wherever it is by now.
        stuck = sh(f"find {aside} -name file -uid 0")[1].split()
        checks["what could not be deleted is left aside"] = len(stuck) == 1
        for each in stuck:
            os.unlink(each)
        serve_again()
        answered("List")
        checks["and goes at the next start of the service"] = bool(waited(lambda: not os.path.lexists(aside), 60))
        checks["a removal marks that there was one"] = os.path.isfile(MARK)
        # What a removal from before this left: the next engine clears it.
        env = create("older", WORK)
        folder_ = f"{HOME}/config/environments/{env}"
        os.mkdir(f"{folder_}/store.gone")
        shutil.chown(f"{folder_}/store.gone", USER)
        engine_socket(env)
        checks["the next engine clears what was moved aside"] = (
            podman(env, "version")[0] == 0 and not os.path.exists(f"{folder_}/store.gone"))
        answered("Remove", environment=env)
        check("EE47 a removal that cannot delete everything still removes, and finishes later", checks,
              {"said": said, "journal": journal(env)})
    finally:
        registry.stop()


def ee48():
    """Dev mode off in the middle of a download: nothing starts the engine again."""
    registry = Registry("slow")
    try:
        env = answered("Create", name="Off", folders=[WORK])["environment"]
        unit = f"rouge-environments-engine@{env}.service"
        answered("Fetch", environment=env)
        going = waited(lambda: setup_of(env).get("received") is not None)
        def started():
            return ctl("show", "-p", "InactiveExitTimestampMonotonic", "--value", unit)[1]
        before = started()
        switch(False)
        stopped = waited(lambda: ctl("is-active", unit)[1] != "active", 60)
        time.sleep(5)
        state = ctl("is-active", unit)[1]
        checks = {"it was going": bool(going), "the engine ends": bool(stopped), "and stays ended": state != "active"}
        # A start that the mode refuses is a start all the same: there was none.
        checks["and none was tried"] = started() == before
        checks["nothing is said to have failed"] = setup_of(env) == {"state": "waiting"}
        switch(True)
        check("EE48 development mode off ends a download, and nothing starts the engine again", checks,
              {"state": state, "setup": setup_of(env), "starts": (before, started()), "journal": sh(
                  f"journalctl _UID={UID} -o short-precise --no-pager | grep -E 'engine|rouge-env|mode' | tail -14")[1]})
        answered("Remove", environment=env)
    finally:
        switch(True)
        registry.stop()


def is_there(env):
    return os.path.exists(f"{HOME}/config/environments/{env}/image-ready")


def wished(env):
    return os.path.exists(f"{HOME}/config/environments/{env}/fetch-wanted")


def line(metered):
    os.makedirs(os.path.dirname(NETWORK), exist_ok=True)
    write(NETWORK, json.dumps({"version": 1, "metered": metered}), uid=0)


def serve_again():
    rc, out = ctl("restart", "rouge-environments-sessions.service")
    if rc:
        raise RuntimeError(f"the sessions' service: {out}")


def ee51():
    """What starts a download by itself, and what does not (T2986)."""
    ctl("start", "rouge-environments-sessions.socket")
    checks, said, made = {}, {}, []

    def create(name):
        made.append(answered("Create", name=name, folders=[WORK])["environment"])
        return made[-1]

    def going(env):
        return waited(lambda: setup_of(env).get("received") is not None)

    def token(env):
        try:
            with open(f"{RUNTIME}/rouge-environments/fetch-{env}") as f:
                return json.load(f)["token"]
        except OSError:
            return None

    # No network to reach the registry.
    env = create("Offline")
    said["offline"] = fetched(env)
    checks["no network: failed, no_network"] = said["offline"] == {"state": "failed", "reason": "no_network"}
    first = token(env)
    for _ in range(3):
        setup_of(env)
        time.sleep(1)
    checks["and no loop: a List tries nothing again"] = first is not None and token(env) == first and wished(env)
    registry = Registry()
    try:
        serve_again()
        checks["tried again when the service next starts"] = bool(waited(lambda: is_there(env)))
        checks["and then it is wanted no more"] = not wished(env)
        answered("Remove", environment=env)

        # Stopped by the person.
        registry.mode("slow")
        env = create("Stopped")
        checks["going, to be stopped"] = bool(going(env))
        answered("Stop", environment=env)
        serve_again()
        time.sleep(3)
        said["stopped"] = setup_of(env)
        checks["a Stop: not started again by itself"] = said["stopped"] == {"state": "waiting"} and not wished(env)
        answered("Remove", environment=env)

        # Cut by a restart of the service.
        env = create("Cut by a restart")
        checks["going, to be cut"] = bool(going(env))
        serve_again()
        registry.mode("")
        checks["a download that a restart cut goes on, with nothing asking"] = bool(waited(lambda: is_there(env), 120))
        answered("Remove", environment=env)

        # A metered line.
        line(True)
        env = create("Metered")
        time.sleep(3)
        said["metered"] = setup_of(env)
        checks["metered: waiting, and why"] = said["metered"] == {"state": "waiting", "reason": "metered"}
        serve_again()
        time.sleep(3)
        checks["nor does a start of the service begin it"] = (
            setup_of(env) == said["metered"] and not is_there(env)
            and ctl("is-active", f"rouge-environments-engine@{env}.service")[1] != "active")
        other = create("Asked for")
        answered("Fetch", environment=other)
        checks["asked for, it downloads all the same"] = fetched(other) == {"state": "ready"}
        line(False)
        checks["off the metered line the reason is gone and the next List begins"] = fetched(env) == {"state": "ready"}
        answered("Remove", environment=env)
        answered("Remove", environment=other)

        # Cut while the line became metered: held back like one with no network.
        registry.mode("slow")
        env = create("Held back")
        checks["going, to be held back"] = bool(going(env))
        line(True)
        serve_again()
        state_file = f"{RUNTIME}/rouge-environments/fetch-{env}"
        wish = f"{HOME}/config/environments/{env}/fetch-wanted"
        held = waited(lambda: open(wish).read() == "new" and not os.path.exists(state_file))
        said["held"] = setup_of(env)
        checks["cut on a metered line: waiting, and why"] = bool(held) and said["held"] == {"state": "waiting", "reason": "metered"}
        registry.mode("")
        line(False)
        time.sleep(3)
        checks["the change of the line starts nothing"] = not os.path.exists(state_file) and not is_there(env)
        checks["the next List does"] = fetched(env) == {"state": "ready"}
        answered("Remove", environment=env)

        # Stopped while it waits for the line.
        line(True)
        env = create("Stopped, metered")
        answered("Stop", environment=env)
        line(False)
        answered("List")
        serve_again()
        time.sleep(3)
        checks["stopped while it waited: it stays stopped"] = (
            setup_of(env) == {"state": "waiting"} and not wished(env) and not is_there(env))
        answered("Remove", environment=env)

        # The first environment made while the service already runs.
        switch(False)
        time.sleep(2)
        for leftover in glob.glob(f"{HOME}/config/environments/*"):
            shutil.rmtree(leftover) if os.path.isdir(leftover) else os.unlink(leftover)
        answered("List")
        ran = ctl("is-active", "rouge-environments-sessions.service")[1] == "active"
        ctl("start", "rouge-environments-first.service")
        switch(True)
        one = waited(records)
        checks["with the service running, the first one's image comes too, with nothing asking"] = (
            ran and bool(one) and bool(waited(lambda: is_there(one[0]["id"]), 120)))
        checks["and the watching ends"] = waited(lambda: ctl("is-active", "rouge-environments-first.service")[1] == "inactive")
        made.extend(r["id"] for r in one)
    finally:
        line(False)
        os.unlink(NETWORK)
        switch(True)
        for env in [e["id"] for e in answered("List")["environments"] if e["id"] in made]:
            answered("Remove", environment=env)
        registry.stop()
    check("EE51 a download starts by itself where it may, once for each chance, and not after a Stop", checks,
          {"said": said, "journal": journal("*")})


def sees_second(env):
    """A session of it, and whether the second folder is there: what it heard
    or how it was refused. The session is ended again."""
    said = ask("NewSession", environment=env, rows=24, columns=80)
    if "error" in said:
        return refusal(said)
    session = said["parameters"]["session"]
    one = attach(env, session)
    one.has(REPLAYED)
    one.type(f"ls {SECOND}; echo loo''ked\r")
    one.sees("looked\r\n", 30)
    seen = b"MARK-second" in one.output()
    answered("EndSession", environment=env, session=session)
    one.close()
    return "seen" if seen else "not there"


def restart_of(env):
    """What `List` says of a restart."""
    return next(e["restart_needed"] for e in answered("List")["environments"] if e["id"] == env)


def ee52():
    """Folders changed while an engine runs (T2986): one that runs for nobody
    neither asks for a restart nor misses a folder; one with a program does not
    lose it. `List` says the same as `SetFolders` for as long as it is so
    (T3015)."""
    ctl("start", "rouge-environments-sessions.socket")
    checks, said, made = {}, {}, []
    both = [WORK, SECOND]

    def create(name):
        made.append(answered("Create", name=name, folders=[WORK])["environment"])
        return made[-1]

    def change(name, env, folders=both):
        said[name] = answered("SetFolders", environment=env, folders=folders)
        return said[name] == {"restart_needed": False}

    registry = Registry()
    try:
        env = create("After")
        checks["downloaded"] = fetched(env) == {"state": "ready"}
        checks["changed after the download: no restart is asked for"] = change("after", env)
        checks["List: nothing runs, no restart"] = restart_of(env) is False
        said["after, session"] = sees_second(env)
        checks["and a session sees the new folder"] = said["after, session"] == "seen"
        # The main container runs on, with nothing of the person's in it.
        checks["changed after a session has ended: none either"] = change("ended", env, [WORK])
        checks["and changed back, a session sees it"] = change("back", env) and sees_second(env) == "seen"

        client = socket.socket(socket.AF_UNIX)
        client.connect(f"{RUNTIME}/rouge-environments/engine-{env}.sock")
        time.sleep(1)
        change("client", env, [WORK])
        client.close()
        checks["with a client that stays connected, a restart is needed"] = said["client"] == {"restart_needed": True}
        client = socket.socket(socket.AF_UNIX)
        client.connect(f"{RUNTIME}/rouge-environments/engine-{env}.sock")
        time.sleep(1)
        checks["List says it while the client stays"] = restart_of(env) is True
        client.close()
        checks["List: and not once it has gone"] = bool(waited(lambda: restart_of(env) is False, 10))
        change("client gone", env)
        checks["and none once it has gone"] = said["client gone"] == {"restart_needed": False}

        # A program left in the main container, and a container of the person's.
        rc, out = podman(env, "exec", "--detach", "main", "sleep", "987")
        checks["a program is left in the main container"] = rc == 0
        runs = lambda: "sleep 987" in podman(env, "top", "main", "args")[1]
        change("program", env, [WORK])
        checks["with a program in it, a restart is needed"] = said["program"] == {"restart_needed": True}
        said["program, session"] = sees_second(env)
        checks["a session opens, and the program lives"] = said["program, session"] == "seen" and runs()
        answered("Stop", environment=env)
        engine_socket(env)
        rc, out = podman(env, "run", "-d", "--name", "server", "--network=host", IMAGE, "sleep", "600")
        checks["a container of the person's runs"] = rc == 0
        change("server", env)
        checks["with it, a restart is needed"] = said["server"] == {"restart_needed": True}
        sees_second(env)
        checks["and it lives after a session is asked for"] = podman(env, "ps", "--format", "{{.Names}}")[1].split().count("server") == 1
        answered("Remove", environment=env)

        env = create("Session")
        checks["downloaded, for a session"] = fetched(env) == {"state": "ready"}
        session = session_of(env)
        change("open", env)
        checks["with a session open, a restart is needed"] = said["open"] == {"restart_needed": True}
        checks["List says so"] = restart_of(env) is True
        serve_again()
        checks["and still after the service was started again"] = restart_of(env) is True and len(listed(env)) == 1
        checks["changed back: none"] = change("open, back", env, [WORK])
        checks["List: changed back, no restart"] = restart_of(env) is False
        change("open again", env)
        checks["List: changed once more, a restart"] = restart_of(env) is True
        answered("Stop", environment=env)
        checks["List: after a Stop, none"] = restart_of(env) is False
        checks["nor does SetFolders ask for one then"] = change("stopped", env)
        session = session_of(env)
        change("open, then ended", env, [WORK])
        checks["a restart is needed again"] = restart_of(env) is True
        answered("EndSession", environment=env, session=session)
        checks["List: the session ended, nothing runs, none"] = bool(waited(lambda: restart_of(env) is False, 10))
        session = session_of(env)
        checks["List: a new session has the new folders, none"] = restart_of(env) is False
        one = attach(env, session)
        one.has(REPLAYED)
        one.type(f"test -e {SECOND}/MARK-second || echo go''ne\r")
        checks["and it has them"] = one.sees("gone\r\n", 30)
        one.close()
        answered("Remove", environment=env)

        registry.mode("slow")
        env = create("During")
        checks["going"] = bool(waited(lambda: setup_of(env).get("received") is not None))
        checks["changed during the download: no restart is asked for"] = change("during", env)
        checks["a session asked for meanwhile waits"] = refusal(ask("NewSession", environment=env, rows=24, columns=80)) == "preparing"
        registry.mode("")
        checks["the download goes on to its end"] = fetched(env) == {"state": "ready"}
        said["during, session"] = sees_second(env)
        checks["then a session sees the new folder"] = said["during, session"] == "seen"
        answered("Remove", environment=env)
    finally:
        for env in [e["id"] for e in answered("List")["environments"] if e["id"] in made]:
            answered("Remove", environment=env)
        registry.stop()
    check("EE52 folders changed: an engine that runs for nobody is taken anew, and one with a program is left", checks,
          {"said": said, "journal": journal("*")})


def ee53():
    """The shell of the person's account, asked for by its name (T2988)."""
    env = create("named", WORK)
    engine_socket(env)
    inside = lambda *words: env_cmd("run", env, *words)

    def with_passwd(text):
        """Has this file at the next start, and asks for the name there."""
        write(f"{WORK}/passwd", text)
        inside("sh", "-c", f"cat {WORK}/passwd >/etc/passwd")
        env_cmd("stop", env)
        return inside("getent", "passwd", USER)

    first = inside("getent", "passwd", USER)
    zero = inside("getent", "passwd", "0")
    env_cmd("stop", env)
    again = inside("sh", "-c", f"cat /etc/passwd")
    no_shell = with_passwd("root:x:0:0::/root:/bin/none\n")
    own = with_passwd(f"root:x:0:0::/root:/bin/sh\n{USER}:x:1000:1000::/tmp:/bin/none\n")
    whole = inside("cat", "/etc/passwd")
    inside("sh", "-c", "rm /etc/passwd")
    env_cmd("stop", env)
    without = inside("sh", "-c", "echo runs")
    env_cmd("remove", env)
    os.unlink(f"{WORK}/passwd")
    check("EE53 the person's account name has a shell in the environment", {
        "the name is root's other, with its folder and shell": first == (0, f"{USER}:x:0:0:{USER}:/root:/bin/sh"),
        "number 0 is still root": zero == (0, "root:x:0:0::/root:/bin/sh"),
        "added once, at each start": again[1].count(f"{USER}:") == 2 and again[1].count("\n") == 2,
        "a shell that is not there is /bin/sh": no_shell == (0, f"{USER}:x:0:0:{USER}:/root:/bin/sh"),
        "an entry of the image's own is left": own == (0, f"{USER}:x:1000:1000::/tmp:/bin/none")
        and whole[1].count(f"{USER}:") == 1,
        "with no /etc/passwd it still starts": without == (0, "runs"),
    }, {"first": first, "zero": zero, "again": again, "no shell": no_shell, "own": own, "without": without,
        "journal": journal(env)})


# A linked app with a terminal, or with none: it makes one, calls as FRONT does,
# types, and is gone when told. `owned`: the terminal is a process's controlling
# one already, as it is flatpak-spawn's where an app gives a terminal to it.
TERMINAL_APP = """
import fcntl, json, os, select, signal, socket, sys, termios, time
pid, mode, flag, typed = int(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4]
owner = 0
if mode == "none":
    ours, theirs = zip(*(os.pipe() for _ in range(3)))
    given, kept = [ours[0], theirs[1], theirs[2]], [theirs[0], ours[1], ours[2]]
else:
    master, slave = os.openpty()
    given, kept = [slave] * 3, [master]
    if mode == "owned":
        ready, told = os.pipe()
        owner = os.fork()
        if not owner:
            os.close(master)
            os.setsid()
            fcntl.ioctl(slave, termios.TIOCSCTTY, 0)
            os.write(told, b"y")
            time.sleep(600)
            os._exit(0)
        os.read(ready, 1)
conn = socket.socket(socket.AF_UNIX)
conn.connect(os.environ["XDG_RUNTIME_DIR"] + "/rouge-environments/commands.sock")
call = json.dumps({"argv": sys.argv[5:], "cwd": "/", "env": {}, "fds": [0, 1, 2]}).encode() + b"\\0"
socket.send_fds(conn, [call], [os.pidfd_open(pid), *given])
for fd in set(given):
    os.close(fd)
print(conn.recv(4096).decode().strip("\\0"), flush=True)
reads = [] if mode == "none" else [master]
while not os.path.exists(flag):
    if typed and reads:
        os.write(master, typed.encode())
        typed = ""
    if select.select(reads, [], [], 0.1)[0]:
        os.read(master, 4096)
for fd in kept:
    os.close(fd)
if owner:
    os.kill(owner, signal.SIGKILL)
    os.waitpid(owner, 0)
conn.settimeout(60)
try:
    print(conn.recv(4096).decode().strip("\\0"), flush=True)
except TimeoutError:
    print("still running", flush=True)
"""


def ee54():
    """A linked app's terminal that is gone hangs up on what ran in it (T2988)."""
    env = create("hung", WORK)
    engine_socket(env)
    sh(["usermod", "-aG", "wheel", USER])
    ctl("start", "rouge-environments-sessions.socket", "rouge-environments-commands.socket")
    write(f"{TMP}/terminal.py", TERMINAL_APP, uid=0)
    app = "a.b.Shell"
    install = installed(app, at="54-")[app]
    folder(f"{HOME}/apps/{app}")
    write(f"{HOME}/apps/{app}/rouge-link",
          f"[link]\ninstall={install}\nenvironments={env};\nfolders={WORK};\nrefused=false\n")
    scope, pid = stand_in(app, 61, install)

    def runs():
        """The words of each process of the environment."""
        said = podman(env, "exec", "main", "sh", "-c",
                      "for f in /proc/[0-9]*/cmdline; do cat $f 2>/dev/null; echo; done")[1]
        return [" ".join(line.split("\0")).strip() for line in said.splitlines()]

    def commands():
        return [line for line in runs() if line.startswith("/run/rouge-session --run")]

    def gone(mode, up, *command, typed="", left=()):
        """Runs a command, has its app gone once `up` runs, and gives how it
        went: whether it began, what the app heard of its end, and whether only
        `left` runs then."""
        flag = f"{TMP}/gone-{len(os.listdir(TMP))}"
        args = prefix() + ["systemd-run", "--user", "--quiet", "--collect", "--pipe", "--wait", sys.executable, "-I",
                           f"{TMP}/terminal.py", str(pid), mode, flag, typed, *command]
        front = subprocess.Popen(args, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, text=True)
        taken = front.stdout.readline().strip()
        began = bool(waited(lambda: all(word in runs() for word in up), 30))
        write(flag, "")
        ran = lambda: [w for w in (*up, *left) if w in runs()]
        # What is to end is given its moment, and what is to stay is still there.
        ended = bool(waited(lambda: ran() == list(left), 15))
        found = {"taken": taken, "began": began, "ran": ran(), "ended": ended}
        return front, found

    def finish(front):
        try:
            return front.communicate(timeout=90)[0].strip()
        except subprocess.TimeoutExpired:
            front.kill()
            return "no end"

    checks, said = {}, {}
    # The shell at its prompt, one with a job in front and one behind, and a
    # program that is no shell.
    for mode in ("free", "owned"):
        for name, up, command, typed in (
                ("a shell", ["sh"], ["sh"], ""),
                ("a shell and its jobs", ["sleep 64", "sleep 65"], ["sh"], "sleep 65 &\nsleep 64\n"),
                ("a program", ["sleep 66"], ["sleep", "66"], ""),
                ("a script and what it runs", ["sleep 69"], ["sh", "-c", "sleep 69; :"], "")):
            front, found = gone(mode, up, *command, typed=typed)
            found["heard"] = finish(front)
            said[f"{mode}: {name}"] = found
            checks[f"{mode}: {name} ends"] = (found["began"] and found["ended"] and found["ran"] == []
                                              and '"exit"' in found["heard"] and commands() == [])
        # What ignores the hang-up goes on, and writes on to no terminal.
        front, found = gone(mode, ["sleep 68"], "sh", "-c", "nohup sleep 67 >/dev/null 2>&1 & exec sleep 68",
                            left=["sleep 67"])
        found["heard"] = finish(front)
        time.sleep(1)
        checks[f"{mode}: nohup goes on"] = (found["began"] and found["ended"] and "sleep 67" in runs()
                                            and '"exit"' in found["heard"])
        said[f"{mode}: nohup"] = found
        podman(env, "exec", "main", "sh", "-c", "for p in /proc/[0-9]*; do case $(cat $p/cmdline 2>/dev/null | "
               "env LC_ALL=C cat -v) in 'sleep^@67^@') kill ${p#/proc/};; esac; done")
        wrote = f"{WORK}/wrote-{mode}"
        front, found = gone(mode, ["sleep 3"], "sh", "-c",
                            f"trap '' HUP; sleep 3; seq 200000; touch {wrote}")
        checks[f"{mode}: one that ignores it writes on and ends"] = bool(waited(lambda: os.path.exists(wrote), 40))
        found["heard"] = finish(front)
        said[f"{mode}: writer"] = found
        if os.path.exists(wrote):
            os.unlink(wrote)
    # With no terminal nothing is hung up on, as Flatpak's own service has it.
    marker = f"{WORK}/went-on"
    front, found = gone("none", ["sleep 4"], "sh", "-c", f"sleep 4; touch {marker}", left=["sleep 4"])
    checks["with no terminal it goes on"] = bool(found["began"] and waited(lambda: os.path.exists(marker), 20))
    found["heard"] = finish(front)
    said["none"] = found
    if os.path.exists(marker):
        os.unlink(marker)

    os.kill(pid, signal.SIGKILL)
    scope.wait(timeout=10)
    env_cmd("remove", env)
    sh(["gpasswd", "-d", USER, "wheel"])
    # EE40 installs a runtime of the same name.
    for step in (["uninstall", "-y", "--noninteractive", app, "a.b.Platform"], ["remote-delete", "ee4054-"]):
        rc, out = as_user(["flatpak", step[0], "--user", *step[1:]])
        checks[f"what it installed is taken away: {step[0]}"] = rc == 0 or out
    shutil.rmtree(f"{HOME}/apps/{app}")
    check("EE54 a linked app's terminal that is gone: what ran in it is hung up on", checks,
          {"said": said, "journal": journal(env)})


def cleanup():
    try:
        pwd.getpwnam(USER)
    except KeyError:
        pass
    else:
        sh(["systemctl", "stop", f"user@{UID}.service"])
        sh(["loginctl", "terminate-user", USER])
        sh(["pkill", "-KILL", "-u", str(UID)])
        for _ in range(50):
            rc, out = sh(["userdel", "--remove", USER])
            if rc == 0:
                break
            time.sleep(0.2)
    for p in (CUTS, NET_PROG, ENV_PROG, HOLDER, ACCOUNT, NETCONF, NAMED, INSECURE, NETWORK):
        if os.path.lexists(p):
            os.unlink(p)
        try:
            os.removedirs(os.path.dirname(p))
        except OSError:
            pass
    shutil.rmtree(TMP, ignore_errors=True)


def restarts():
    """How often the manager started the sessions' service again."""
    return ctl("show", "-p", "NRestarts", "--value", "rouge-environments-sessions.service")[1]


def ee55():
    """A download that receives nothing says so, and no longer once it does."""
    waits = lambda env: waited(lambda: (s := setup_of(env)).get("reason") == "no_network" and s, 40)
    ctl("start", "rouge-environments-sessions.socket")
    ran = restarts()
    registry = Registry("mute")
    try:
        env = answered("Create", name="Quiet", folders=[WORK])["environment"]
        time.sleep(3)
        early = setup_of(env)
        checks = {"the registry is asked, and that says nothing yet": early == {"state": "fetching"}}
        silent = waits(env)
        checks["no answer for long: no_network, still fetching"] = silent == {"state": "fetching", "reason": "no_network"}
        registry.mode("stall")
        going = waited(lambda: (s := setup_of(env)).get("received") and "reason" not in s and s, 30)
        checks["bytes come: the reason goes"] = bool(going)
        asked = time.monotonic()
        stopped = waits(env)
        after = time.monotonic() - asked
        checks["none for long in the middle of a layer: no_network"] = (
            bool(stopped) and stopped["state"] == "fetching" and stopped["received"] < stopped["total"])
        checks["not before 10 s"] = after > 10
        checks["Fetch changes nothing"] = answered("Fetch", environment=env) == {} and setup_of(env) == stopped
        registry.mode("slow")
        again = waited(lambda: (s := setup_of(env))["state"] == "fetching" and "reason" not in s and s, 30)
        checks["bytes come again: the reason goes, by itself"] = bool(again) and again["received"] > (stopped or {}).get("received", 0)
        registry.mode("")
        done = fetched(env)
        checks["then it is there"] = done == {"state": "ready"}
        answered("Remove", environment=env)

        # A connection that dies and says nothing: only a new one goes on.
        registry.mode("dead")
        env = answered("Create", name="Dead", folders=[WORK])["environment"]
        dead = waits(env)
        since = time.monotonic()
        checks["a connection that went silent: no_network"] = bool(dead) and bool(dead.get("received"))
        registry.mode("")
        time.sleep(30)
        checks["new connections are not tried yet"] = setup_of(env) == dead
        anew = fetched(env, 180)
        took = time.monotonic() - since
        checks["it is ready with no Fetch"] = anew == {"state": "ready"}
        checks["after about two silent minutes"] = 90 < took < 150
        checks["the service never ended on the way"] = restarts() == ran
        check("EE55 a download that receives nothing says no_network, and goes on by itself", checks,
              {"early": early, "silent": silent, "going": going, "stopped": stopped, "after": after, "again": again,
               "done": done, "dead": dead, "anew": anew, "took": took, "journal": journal(env)})
        answered("Remove", environment=env)
    finally:
        registry.stop()


def ee56():
    """A network that goes away under a download, and comes back."""
    ctl("start", "rouge-environments-sessions.socket")
    checks = {}
    lost = {"state": "fetching", "reason": "no_network"}
    is_lost = lambda s: {k: s.get(k) for k in lost} == lost
    ran = restarts()
    registry = Registry("stall")

    def cut(name):
        """A download with bytes, whose registry then goes."""
        nonlocal registry
        registry.stop()
        registry = Registry("stall")
        env = answered("Create", name=name, folders=[WORK])["environment"]
        waited(lambda: setup_of(env).get("received"), 60)
        registry.stop()
        # Past the engine's own tries.
        time.sleep(8)
        return env

    try:
        env = cut("Lost")
        away = setup_of(env)
        checks["the network goes: still fetching, and no_network"] = is_lost(away)
        time.sleep(5)
        checks["and it stays so"] = setup_of(env) == away
        registry = Registry()
        back = fetched(env, 90)
        checks["it comes back: ready, with no Fetch"] = back == {"state": "ready"}
        answered("Remove", environment=env)

        env = cut("Stopped while away")
        checks["waiting, to be stopped"] = is_lost(setup_of(env))
        answered("Stop", environment=env)
        checks["a Stop ends the wait"] = setup_of(env) == {"state": "waiting"}
        registry = Registry()
        time.sleep(45)
        checks["and nothing is tried after it"] = (
            setup_of(env) == {"state": "waiting"} and not is_there(env)
            and ctl("is-active", f"rouge-environments-engine@{env}.service")[1] != "active")
        answered("Remove", environment=env)

        env = cut("Off while away")
        # Into the second wait, which has long to go.
        time.sleep(10)
        checks["waiting, for development mode to go off"] = is_lost(setup_of(env))
        switch(False)
        off = waited(lambda: setup_of(env) == {"state": "waiting"}, 5)
        checks["development mode off ends the wait at once"] = bool(off)
        switch(True)
        answered("Remove", environment=env)

        # The network comes back as a metered one: nothing is asked anew there.
        line(False)
        env = cut("Moved to a metered line")
        line(True)
        registry = Registry()
        waits = {"state": "waiting", "reason": "metered"}
        held = waited(lambda: (s := setup_of(env)) == waits and s, 90)
        checks["a metered line: no new pull, and it waits for another"] = held == waits and not is_there(env)
        # Past the minute after which a List tries again.
        time.sleep(65)
        checks["nor does a List there begin one"] = setup_of(env) == held and not is_there(env) and wished(env)
        line(False)
        checks["off the metered line it goes on"] = bool(waited(lambda: setup_of(env) == {"state": "ready"}, 60))
        answered("Remove", environment=env)

        # Never a byte: it fails at once, and a List tries it a minute later.
        registry.stop()
        env = answered("Create", name="Offline", folders=[WORK])["environment"]
        failed = fetched(env)
        since = time.monotonic()
        checks["no network from the start: failed at once"] = failed == {"state": "failed", "reason": "no_network"}
        registry = Registry()
        checks["a List soon after tries nothing"] = setup_of(env) == failed
        anew = waited(lambda: setup_of(env) == {"state": "ready"}, 150)
        took = time.monotonic() - since
        checks["a List a minute later does"] = bool(anew) and took > 50
        checks["the service never ended on the way"] = restarts() == ran
        check("EE56 a download that loses the network goes on by itself, and a Stop ends its waiting", checks,
              {"away": away, "back": back, "failed": failed, "took": took, "journal": journal(env)})
        answered("Remove", environment=env)
    finally:
        switch(True)
        registry.stop()


# --- Watch (T3127) ----------------------------------------------------------------

# A caller that holds watches, having read the first answer of each where it is
# to, and reads nothing after.
HOLDING = """
import socket, sys, time
said = b'{"method":"com.rougeos.Environments.Watch","more":true,"parameters":{}}\\0'
held = []
for _ in range(int(sys.argv[2])):
    s = socket.socket(socket.AF_UNIX)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 1)
    s.connect(sys.argv[1])
    s.sendall(said)
    held.append(s)
for n, s in enumerate(held if sys.argv[3] == "reads" else []):
    said = s.recv(4096)
    if b'"continues"' not in said:
        print(n, said, flush=True)
        sys.exit(1)
for s in held if sys.argv[3] == "never" else []:
    if b'"continues"' not in s.recv(4096, socket.MSG_PEEK):
        sys.exit(1)
sys.stdout.write("held\\n")
sys.stdout.flush()
time.sleep(1000)
"""


def watcher():
    """A `Watch` that has had its first answer."""
    caller = Caller()
    caller.send(json.dumps({"method": "com.rougeos.Environments.Watch", "more": True, "parameters": {}}).encode() + b"\0")
    caller.first = change(caller)
    return caller


def change(caller, seconds=10):
    """The number of the next answer, or nothing where none comes."""
    said = caller.reply(seconds)
    return said["parameters"]["change"] if said.get("continues") else None


def still(caller, quiet=1.5):
    """Reads until nothing comes for `quiet`; how many came."""
    count = 0
    while change(caller, quiet) is not None:
        count += 1
    return count


def told(caller, what, expect, seconds=20):
    """Does `what`, and reads as a client does: the list at each answer, until
    it says what `expect` takes. Nothing where no answer led there."""
    still(caller)
    what()
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if change(caller, end - time.monotonic()) is not None and expect():
            return True
    return False


def in_list(env):
    return next((e for e in answered("List")["environments"] if e["id"] == env), {})


def leave(caller):
    """Goes away: the end of its input ends the bridge. `close` alone ends only
    who started it."""
    caller.process.stdin.close()
    caller.process.wait(30)


def holding(count, reads=True):
    """A process that holds `count` watches, each answered once where `reads`."""
    write(f"{TMP}/holding.py", HOLDING, uid=0)
    # A scope of the person's manager: one of their programs, and killed as one.
    process = subprocess.Popen(prefix() + ["systemd-run", "--user", "--quiet", "--collect", "--scope",
                                           sys.executable, "-I", f"{TMP}/holding.py", ASKED, str(count),
                                           "reads" if reads else "never"],
                               stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    if (said := process.stdout.readline()) != "held\n":
        raise RuntimeError(f"the watches are not held: {said}")
    return process


def serve_pid():
    return int(ctl("show", "-p", "MainPID", "--value", "rouge-environments-sessions.service")[1])


def switches_of(pid):
    """How often each thread of a process has left a processor."""
    found = {}
    for path in glob.glob(f"/proc/{pid}/task/*/status"):
        said = open(path).read()
        found[path] = [int(n) for n in re.findall(r"ctxt_switches:\s+(\d+)", said)]
    return found


def ee57():
    """Two watchers, a rename by another program, a burst, one that reads
    nothing, one that is killed, the service restarted, and nothing at rest."""
    env = create("watched", WORK)
    rc, out = ctl("start", "rouge-environments-sessions.socket")
    checks = {"the socket": rc == 0}
    one, two = watcher(), watcher()
    checks["an answer at once, to each"] = one.first is not None and two.first is not None
    named = lambda name: in_list(env).get("name") == name
    checks["renamed by another program: both are told"] = (
        told(one, lambda: env_cmd("rename", env, "By command"), lambda: named("By command"))
        and change(two) is not None and named("By command"))
    # 20 renames at once, read as they come: what was read last is what is.
    still(one)
    still(two)
    seen = []
    burst = [threading.Thread(target=env_cmd, args=("rename", env, f"burst {n}")) for n in range(20)]
    for each in burst:
        each.start()
    while change(one, 3) is not None:
        seen.append(in_list(env)["name"])
    for each in burst:
        each.join()
    last = in_list(env)["name"]
    checks["a burst of 20: the last is seen"] = bool(seen) and seen[-1] == last and last.startswith("burst ")
    checks["and in at most as many answers"] = len(seen) <= 20

    deaf = holding(1, reads=False)
    for n in range(40):
        answered("Rename", environment=env, name=f"deaf {n}")
        time.sleep(0.06)
    checks["beside one that reads nothing, another still hears"] = (
        told(one, lambda: answered("Rename", environment=env, name="after"), lambda: named("after")))
    checks["and the service stays small"] = resident(serve_pid()) < 40 << 20
    deaf.kill()
    deaf.wait()

    # Two are there: 14 more are all there are.
    many, killed = holding(13), holding(1)
    refused = ask_watch()
    checks["with 16 watches held, the next is refused busy"] = refused == "busy"
    checks["with them all held, the other calls are answered"] = (
        "sessions" in answered("Sessions") and "environments" in answered("List"))
    killed.kill()
    killed.wait()
    checks["one that is killed gives its place back at once"] = bool(waited(lambda: ask_watch() is None, 2))
    many.kill()
    many.wait()

    # At rest: no thread of the service leaves a processor for 30 s.
    still(one)
    still(two)
    pid = serve_pid()
    before = switches_of(pid)
    time.sleep(30)
    after = switches_of(pid)
    checks["30 s with two watchers and nothing changing: no wake-up"] = bool(before) and before == after

    serve_again()
    checks["the service restarted: the streams end"] = (
        change(one, 10) is None and one.over and change(two, 10) is None and two.over)
    three = watcher()
    checks["and a new one is answered"] = three.first is not None
    said = ask("Watch")
    checks["without more: BadRequest"] = said.get("error", "").endswith(".BadRequest")
    check("EE57 Watch: told of changes, a burst's last, callers that read nothing or are killed, nothing at rest", checks,
          {"seen": seen, "last": last, "refused": refused, "before": before, "after": after, "journal": journal(env)})
    for each in (one, two, three):
        each.close()
    env_cmd("remove", env)


def ask_watch():
    """The refusal of one more `Watch`, or nothing where it is answered."""
    caller = Caller()
    caller.send(json.dumps({"method": "com.rougeos.Environments.Watch", "more": True, "parameters": {}}).encode() + b"\0")
    said = caller.reply()
    leave(caller)
    return None if said.get("continues") else refusal(said)


def ee58():
    """Each thing that changes an answer is told of, whoever makes it."""
    ctl("start", "rouge-environments-sessions.socket")
    # The person's installation of apps, which is there from their first sign-in.
    apps = f"{HOME}/.local/share/flatpak"
    for d in (f"{HOME}/.local", f"{HOME}/.local/share", apps):
        folder(d)
    serve_again()
    registry = Registry("slow")
    one = watcher()
    checks, made = {}, {}
    try:
        def create_():
            made["env"] = answered("Create", name="Told", folders=[WORK])["environment"]

        checks["created"] = told(one, create_, lambda: bool(in_list(made["env"])))
        env = made["env"]
        # How far a download is: told as it goes, and not as a flood.
        waited(lambda: in_list(env).get("setup", {}).get("received"), 30)
        still(one, 0.2)
        began, answers, far = time.monotonic(), 0, []
        while time.monotonic() - began < 8:
            if change(one, 1) is not None:
                answers += 1
                far.append(in_list(env).get("setup", {}).get("received"))
        rate = answers / (time.monotonic() - began)
        checks["a download that goes: told how far"] = len({n for n in far if n is not None}) >= 3
        checks["how far: at most about once a second"] = rate <= 1.3
        registry.mode("")
        checks["and that it is there"] = told(one, lambda: None, lambda: in_list(env)["setup"] == {"state": "ready"}, 90) \
            if in_list(env)["setup"] != {"state": "ready"} else True
        checks["color"] = told(one, lambda: answered("SetColor", environment=env, color="pink"),
                               lambda: in_list(env)["color"] == "pink")
        checks["folders"] = told(one, lambda: answered("SetFolders", environment=env, folders=[WORK, SECOND]),
                                 lambda: in_list(env)["folders"] == [WORK, SECOND])
        checks["stopped by command"] = told(one, lambda: env_cmd("stop", env), lambda: in_list(env)["state"] == "stopped")
        checks["started by command"] = told(one, lambda: env_cmd("socket", env), lambda: in_list(env)["state"] == "running")
        env_cmd("stop", env)
        checks["a session begins"] = told(one, lambda: made.update(s=session_of(env, name="told")),
                                          lambda: [s["name"] for s in in_list(env)["sessions"]] == ["told"])
        windows = lambda: [s["windows"] for s in in_list(env)["sessions"]]
        checks["a window attaches"] = told(one, lambda: made.update(w=attach(env, made["s"])), lambda: windows() == [1])
        checks["and goes"] = told(one, lambda: leave(made["w"]), lambda: windows() == [0])
        late = attach(env, made["s"])
        late.has(REPLAYED)
        late.type("sleep 4; exit\r")
        late.frame(DETACH)
        late.until(lambda c: c.over, 10)
        late.close()
        checks["a session whose program ends with no window"] = told(one, lambda: None, lambda: in_list(env)["sessions"] == [])
        second = session_of(env)
        checks["a session ended"] = told(one, lambda: answered("EndSession", environment=env, session=second),
                                         lambda: in_list(env)["sessions"] == [])
        idle_after(env, 3)
        env_cmd("stop", env)
        checks["an engine that ends for want of containers"] = (
            told(one, lambda: env_cmd("socket", env), lambda: in_list(env)["state"] == "running")
            and told(one, lambda: None, lambda: in_list(env)["state"] == "stopped", 40))
        dev = lambda is_on: answered("List").get("dev_mode") is is_on
        checks["Developer Mode off"] = told(one, lambda: switch(False), lambda: dev(False))
        checks["and on"] = told(one, lambda: switch(True), lambda: dev(True))
        line(False)
        still(one)
        checks["a metered line"] = told(one, lambda: line(True), lambda: True)
        line(False)
        checks["an app installed or removed"] = told(one, lambda: write(f"{apps}/.changed", ""), lambda: True)
        checks["removed"] = told(one, lambda: env_cmd("remove", env), lambda: in_list(env) == {})
        check("EE58 Watch: every change of the list is told, whoever makes it", checks,
              {"rate": rate, "far": far, "journal": journal(made.get("env", "*"))})
    finally:
        switch(True)
        line(False)
        one.close()
        registry.stop()


def ee59():
    """An environment with no folder (T3152): by command and through the
    socket, a session, a linked app's command, and folders given and taken."""
    checks = {"a forgotten --folder makes none": env_cmd("create", "--name", "apart", "--image", IMAGE)[0] != 0}
    rc, env = env_cmd("create", "--name", "apart", "--image", IMAGE, "--no-folder")
    checks["made with --no-folder"] = rc == 0 and re.fullmatch(r"[0-9a-f]{12}", env) is not None
    checks["and both words are not taken"] = env_cmd("folders", env, "--folder", WORK, "--no-folder")[0] != 0
    engine_socket(env)
    # Only an administrator's account has apps linked.
    sh(["usermod", "-aG", "wheel", USER])
    ctl("start", "rouge-environments-sessions.socket", "rouge-environments-commands.socket")

    def run(script):
        rc, out = env_cmd("run", env, "--", "sh", "-c", script)
        return out if rc == 0 else f"exit {rc}: {out}"

    home = run("pwd; id -u; echo $HOME; : > /kept-in-the-container")
    checks["a command starts in the home inside"] = home.splitlines()[-3:] == ["/root", "0", "/root"]
    row = state_of(env)
    checks["listed with no folder"] = bool(row) and row["folders"] == []
    checks["List says that it takes none"] = answered("List").get("takes_no_folder") is True
    # Everything mounted, but what the kernel and Podman give every container.
    mounts = [line.split() for line in run("cat /proc/self/mountinfo").splitlines()]
    mounted = {m[4]: m[3] for m in mounts if len(m) > 4 and not m[4].startswith(("/proc", "/sys", "/dev")) and m[4] != "/"}
    checks["mounted: the holder, the sessions' folder, the kept two and Podman's own files"] = (
        {"/run/rouge-session", "/run/rouge-sessions"} <= set(mounted)
        and {"/root", "/home/linuxbrew"} <= set(mounted)
        and set(mounted) <= {"/run/rouge-session", "/run/rouge-sessions", "/run/.containerenv", "/run/podman-init", "/run/secrets", "/root", "/home/linuxbrew",
                             "/etc/hosts", "/etc/hostname", "/etc/resolv.conf"}
        and not [root for root in mounted.values() if "/files" in root or "MARK" in root])
    seen = run(f"find / -name 'MARK-*' -not -path '/proc/*' 2>/dev/null; ls -d {HOME} {USERDIR} {WORK} 2>/dev/null; echo looked")
    checks["no file of the person's is there"] = seen.splitlines()[-1:] == ["looked"] and "MARK" not in seen and HOME not in seen
    rc, out = podman(env, "run", "--rm", "--network=none", "-v", f"{WORK}:/m", IMAGE, "ls", "/m")
    checks["nor can the engine mount one"] = "MARK-work" not in out

    # A session, through the socket.
    session = session_of(env)
    checks["its session is listed with no folder"] = [(r["id"], "folder" in r) for r in listed(env)] == [(session, False)]
    window = attach(env, session)
    window.has(REPLAYED)
    window.type("pwd\r")
    checks["a shell starts in the home inside"] = window.sees("/root\r\n")

    # A linked app's command.
    app = "a.b.Apart"
    install = installed(app, at="ee59")[app]
    folder(f"{HOME}/apps/{app}")
    write(f"{HOME}/apps/{app}/rouge-link", f"[link]\ninstall={install}\nenvironments={env};\nfolders=\nrefused=false\n")
    write(f"{TMP}/front.py", FRONT, uid=0)
    scope, pid = stand_in(app, 59, install)
    rc, out = sh(prefix() + ["systemd-run", "--user", "--quiet", "--collect", "--pipe", "--wait", sys.executable, "-I",
                             f"{TMP}/front.py", str(pid), WORK, json.dumps({"DELAY": "0"}), "0", "sh", "-c", "pwd"])
    checks["a linked app's command starts there too"] = rc == 0 and [l for l in out.splitlines() if l != "taken"] == ["/root"]

    # A folder given while the session runs: what runs keeps having none.
    added = answered("SetFolders", environment=env, folders=[WORK])
    checks["a folder is given, for the next start"] = added == {"restart_needed": True}
    second = session_of(env)
    checks["until then a session starts in the home"] = len(listed(env)) == 2
    checks["and a command too"] = run("pwd").splitlines()[-1:] == ["/root"]
    window.close()
    env_cmd("stop", env)
    checks["after a start: the folder, and what was in the container"] = run(
        "pwd; ls MARK-work /kept-in-the-container").splitlines()[-3:] == [WORK, "/kept-in-the-container", "MARK-work"]

    # And the last folder taken away is really gone.
    env_cmd("stop", env)
    taken = answered("SetFolders", environment=env, folders=[])
    gone = run(f"pwd; ls /kept-in-the-container; find {WORK} -name 'MARK-*' 2>/dev/null; echo looked")
    checks["the last folder is taken away"] = taken == {"restart_needed": False} and gone.splitlines()[-3:] == [
        "/root", "/kept-in-the-container", "looked"]
    check("EE59 an environment with no folder", checks,
          {"home": home, "mounted": mounted, "seen": seen, "added": added, "gone": gone, "linked": out,
           "second": second, "journal": journal(env)})
    scope.kill()
    env_cmd("remove", env)
    # The later tests install the same runtime from a source of their own.
    as_user(["flatpak", "uninstall", "--user", "-y", "--noninteractive", "--force-remove",
             app, f"runtime/a.b.Platform/{os.uname().machine}/1"])
    as_user(["flatpak", "remote-delete", "--user", "--force", "ee40ee59"])
    shutil.rmtree(f"{HOME}/apps/{app}", ignore_errors=True)
    sh(["gpasswd", "-d", USER, "wheel"])


# The home and Homebrew, kept outside the containers (T3153).

def inside(env, script, timeout=180):
    """The output of `sh -c script` in it, or why there is none."""
    rc, out = env_cmd("run", env, "--", "sh", "-c", script, timeout=timeout)
    return out if rc == 0 else f"exit {rc}: {out}"


def of_env(env, *parts):
    return os.path.join(HOME, "config/environments", env, *parts)


def mark_of(env):
    """How its home is kept: "yes" in `kept`, "no" where the image cannot, else None."""
    return "yes" if os.path.isdir(of_env(env, "kept")) else "no" if os.path.isfile(of_env(env, "not-kept")) else None


def subordinate():
    return tuple(int(next(l for l in open(f) if l.startswith(f"{USER}:")).split(":")[1])
                 for f in ("/etc/subuid", "/etc/subgid"))


def ee60():
    """A new environment keeps its home and Homebrew outside its container."""
    env = create("kept", WORK)
    engine_socket(env)
    seen = inside(env, "cat /root/.from-image /home/linuxbrew/from-image; readlink /root/link-of-image;"
                  " echo mine > /root/mine; echo brewed > /home/linuxbrew/brewed; cat /etc/passwd > /dev/null")
    host = lambda *p: open(of_env(env, "kept", *p)).read() if os.path.isfile(of_env(env, "kept", *p)) else None
    checks = {
        "the image's files are there, its link a link": seen.splitlines()[-3:] == ["image", "image", "/etc"]
        and os.path.islink(of_env(env, "kept", "home", "link-of-image")),
        "marked": mark_of(env) == "yes",
        "what is written is in the folders, the person's": host("home", "mine") == "mine\n" and host("brew", "brewed") == "brewed\n"
        and os.stat(of_env(env, "kept", "home", "mine")).st_uid == UID,
        "no folder of a copy is left": not [n for n in os.listdir(of_env(env)) if n.endswith(".new")],
        "no container of the copy is left": podman(env, "ps", "-a", "--format", "{{.Names}}")[1] == "main",
    }
    # Made anew with other folders, and after an engine's start: the same files.
    env_cmd("stop", env)
    env_cmd("folders", env, "--folder", SECOND)
    again = inside(env, "cat /root/mine /home/linuxbrew/brewed; rm /root/.from-image; ls MARK-second")
    checks["after its container is made anew"] = again.splitlines()[-3:] == ["mine", "brewed", "MARK-second"]
    env_cmd("stop", env)
    checks["what was removed stays removed"] = "No such file" in inside(env, "cat /root/.from-image; true")
    # Podman in the person's place: the folders are the environment's own in the view.
    pid = engine_pid(env)
    listing = sh(f"nsenter -t {pid} -m ls -A {of_env(env)}")[1].split()
    checks["the engine's view has the store and the two, and no record"] = sorted(listing) == ["brew", "home", "store"]
    check("EE60 a new environment keeps its home and Homebrew outside its container", checks,
          {"seen": seen, "again": again, "view": listing, "journal": journal(env)})
    env_cmd("remove", env)


def ee61():
    """An image with no `cp` keeps all in its container, as before."""
    rc, env = env_cmd("create", "--name", "nocp", "--image", NOCP, "--folder", WORK)
    rc, out = env_cmd("socket", env)
    podman(env, "import", f"{TMP}/nocp.tar", NOCP)
    first = inside(env, "echo mine > /root/mine; cat /root/.from-image")
    env_cmd("stop", env)
    again = inside(env, "cat /root/mine")
    check("EE61 an image with no cp keeps all in its container", {
        "it runs": first.splitlines()[-1:] == ["image"],
        "marked as one that cannot": mark_of(env) == "no",
        "and it keeps its files": again.splitlines()[-1:] == ["mine"],
        "nothing is mounted at the home": not inside(env, "cat /proc/self/mountinfo").count(" /root "),
        "no folder of a copy is left": not [n for n in os.listdir(of_env(env)) if n.endswith(".new")],
    }, {"first": first, "again": again, "journal": journal(env)})
    env_cmd("remove", env)


def deep(path, levels, uid, gid):
    """A chain of folders too long to be named by a path, owned by another ID."""
    fd = os.open(path, os.O_RDONLY | os.O_DIRECTORY)
    for _ in range(levels):
        os.mkdir("d", dir_fd=fd)
        os.chown("d", uid, gid, dir_fd=fd)
        inner = os.open("d", os.O_RDONLY | os.O_DIRECTORY, dir_fd=fd)
        os.close(fd)
        fd = inner
    os.close(fd)


def gone():
    return glob.glob(f"{HOME}/config/environments/gone-*")


def ee62():
    """Remove, with what an environment may have made of its home."""
    env = create("heavy", WORK)
    engine_socket(env)
    inside(env, "true")
    env_cmd("stop", env)
    first, group = subordinate()
    home, brew = of_env(env, "kept", "home"), of_env(env, "kept", "brew")
    deep(home, 100_000, first, group)
    os.mkdir(f"{brew}/theirs")
    write(f"{brew}/theirs/file", "x")
    os.chown(f"{brew}/theirs/file", first, group)
    os.chown(f"{brew}/theirs", first, group)
    os.chmod(f"{brew}/theirs", 0o000)
    for at in (f"{home}/out", f"{brew}/out"):
        os.symlink(PRIVATE, at)
    # A million small files, where asked for: it takes minutes to make them.
    many = int(os.environ.get("BIG") or 0)
    if many:
        for n in range(1000):
            os.mkdir(f"{home}/many{n}")
            os.chown(f"{home}/many{n}", first, group)
            for m in range(many // 1000):
                fd = os.open(f"{home}/many{n}/{m}", os.O_CREAT | os.O_WRONLY, 0o600)
                os.fchown(fd, first, group)
                os.close(fd)
    began = time.monotonic()
    rc, out = env_cmd("remove", env)
    took = time.monotonic() - began
    listed_ = [r["id"] for r in json.loads(env_cmd("list")[1])]
    left = len(gone())
    done = waited(lambda: not gone(), 900)
    swept = time.monotonic() - began
    print(f"  EE62: removed in {took:.1f} s, deleted in {swept:.1f} s ({many} small files)", flush=True)
    check("EE62 Remove is not held up by a home, and deletes all of it", {
        "removed": rc == 0 and not os.path.lexists(of_env(env)) and env not in listed_,
        "answered before it was all deleted": took < 30,
        "and then deleted, a hundred thousand folders deep": bool(done),
        "no link was followed": os.path.isfile(f"{PRIVATE}/MARK-private"),
    }, {"out": out, "took": took, "swept": swept, "left": left, "journal": journal(env)})


def ee69():
    """No small file gives leave to delete the home."""
    env = create("bare", WORK)
    engine_socket(env)
    inside(env, "echo mine > /root/mine; echo brewed > /home/linuxbrew/brewed")
    env_cmd("stop", env)
    gone_files = [n for n in os.listdir(of_env(env)) if n != "environment.json" and not os.path.isdir(of_env(env, n))]
    for name in gone_files:
        os.unlink(of_env(env, name))
    said = inside(env, "cat /root/mine /home/linuxbrew/brewed")
    check("EE69 a start keeps the home where every small file but the record is gone",
          {"both are there": said.splitlines()[-2:] == ["mine", "brewed"]},
          {"removed": gone_files, "said": said, "journal": journal(env)})
    env_cmd("remove", env)


def ee70():
    """A rebuild cut off between the two names, and another at once: the old one
    is put back before anything is made from the image."""
    if not os.path.exists(CUTS):
        print("SKIP EE70: no rouge-env-cuts", flush=True)
        return
    registry = Registry()
    checks, got = {}, {}
    try:
        with_cuts(True)
        env = rebuildable("between")
        newer_build(True)
        write(f"{RUNTIME}/rouge-env-cut", "renamed-old")
        ran = restarts()
        answered("Rebuild", environment=env)
        checks["it was ended there"] = bool(waited(lambda: restarts() != ran, 60))
        release()
        checks["the old one has the other name"] = containers(env) == ["rouge-main-next", "rouge-main-old"]
        checks["nothing is said to go on"] = rebuild_of(env) is None
        checks["and its file is gone"] = not os.path.exists(f"{RUNTIME}/rouge-environments/rebuild-{env}")
        hold("making")
        answered("Rebuild", environment=env)
        waited(lambda: (rebuild_of(env) or {}).get("phase") == "making" and "main" in containers(env)
               and "rouge-main-next" in containers(env), 60)
        opened = threading.Thread(target=lambda: got.update(session=ask("NewSession", environment=env, rows=24, columns=80)))
        opened.start()
        time.sleep(2)
        podman(env, "rm", "--force", "--time=0", "rouge-main-next")
        release()
        got["rebuild"] = rebuilt(env)
        opened.join(60)
        checks["the rebuild failed"] = got["rebuild"] == {"phase": "failed", "reason": "failed"}
        checks["the session opened"] = "error" not in got.get("session", {"error": 1})
        checks["the old one is there, with what is outside its home"] = build_of(env) == OLD_BUILD and containers(env) == ["main"]
        check("EE70 a rebuild cut off between the names loses nothing to the next one", checks,
              {"got": got, "journal": journal(env)})
        answered("Remove", environment=env)
    finally:
        with_cuts(False)
        newer_build(False)
        registry.stop()


def ee71():
    """An image whose user is not root keeps all in its container."""
    rc, env = env_cmd("create", "--name", "user", "--image", "localhost/env-user", "--folder", WORK)
    env_cmd("socket", env)
    podman(env, "import", "--change", "USER 1000", f"{TMP}/image.tar", "localhost/env-user")
    said = inside(env, "cat /root/.from-image")
    checks = {"marked as one that cannot": mark_of(env) == "no",
              "nothing of a copy is left": not os.path.exists(of_env(env, "kept.new")),
              "nothing is mounted at the home": not inside(env, "cat /proc/self/mountinfo").count(" /root ")}
    check("EE71 an image whose user is not root keeps all in its container", checks, {"said": said, "journal": journal(env)})
    env_cmd("remove", env)


def ee72():
    """A copy that does not end is ended, and the environment starts as before."""
    if not os.path.exists(CUTS):
        print("SKIP EE72: no rouge-env-cuts", flush=True)
        return
    env = old_environment("stuck")
    engine_socket(env)
    podman(env, "start", "main")
    podman(env, "exec", "main", "sh", "-c",
           "cp /usr/bin/cp /usr/bin/cp.real; printf '#!/bin/sh\\nexec sleep 600\\n' > /usr/bin/cp")
    env_cmd("stop", env)
    began = time.monotonic()
    rc, out = as_user(["env", "ROUGE_ENV_COPY_LIMIT=5", CUTS, "run", env, "--", "cat", "/root/mine"])
    took = time.monotonic() - began
    check("EE72 a copy that does not end is ended, and all stays in the container", {
        "it starts, with its files": rc == 0 and "mine" in out.split(),
        "in the time set": took < 60,
        "marked as one that cannot": mark_of(env) == "no",
        "no container of the copy is left": podman(env, "ps", "-a", "--format", "{{.Names}}")[1] == "main",
    }, {"out": out, "took": took, "journal": journal(env)})
    env_cmd("remove", env)


def ee73():
    """Remove goes into no mount, and deletes a btrfs subvolume."""
    env = create("walls", WORK)
    engine_socket(env)
    inside(env, "true")
    env_cmd("stop", env)
    first, group = subordinate()
    sub_, mounted = of_env(env, "kept", "home", "sub"), of_env(env, "kept", "home", "mounted")
    rc, out = sh(["btrfs", "subvolume", "create", sub_])
    os.mkdir(f"{sub_}/in")
    write(f"{sub_}/in/file", "x")
    for at in (sub_, f"{sub_}/in", f"{sub_}/in/file"):
        os.chown(at, first, group)
    os.mkdir(mounted)
    os.chown(mounted, first, group)
    checks = {"a subvolume was made": rc == 0}
    aside = f"{HOME}/config/environments/gone-{env}"
    sh(["mount", "-t", "tmpfs", "none", mounted])
    try:
        write(f"{mounted}/theirs", "x", uid=first)
        env_cmd("remove", env)
        time.sleep(3)
        checks["what is mounted there is left alone"] = os.path.isfile(f"{aside}/kept/home/mounted/theirs") \
            or bool(sh(f"find {aside} -name theirs")[1])
        checks["and it is said in the journal"] = f"gone-{env}" in sh(f"journalctl -t rouge-env -o cat --since -1min")[1]
    finally:
        sh(f"umount $(findmnt -rno TARGET | grep '/gone-{env}/' )")
    serve_again()
    answered("List")
    checks["without the mount all goes, the subvolume too"] = bool(waited(lambda: not os.path.lexists(aside), 30))
    check("EE73 Remove goes into no mount, and deletes a btrfs subvolume", checks,
          {"out": out, "left": sh(f"find {aside} 2>/dev/null | head")[1], "journal": journal(env)})


CUTS = f"{ENV_PROG}-cuts"


def old_environment(name):
    """One as from before T3153: its home in its main container, which was made
    by hand with the labels of that time, and stopped."""
    env = create(name, WORK)
    engine_socket(env)
    holders = f"{RUNTIME}/rouge-environments/run-{env}/sessions"
    rc, out = podman(env, "run", "-d", "--name", "main", "--init", "--network=host", "--log-driver=k8s-file",
                     "--label", f"rouge.folders={json.dumps([WORK])}", "--label", "rouge.sessions=1",
                     "-v", f"{HOLDER}:/run/rouge-session:ro", "-v", f"{holders}:/run/rouge-sessions", "-v", f"{WORK}:{WORK}",
                     "--entrypoint", "sh", IMAGE, "-c", "trap '' TERM; exec sleep infinity")
    if rc:
        raise RuntimeError(f"the old container: {out}")
    rc, out = podman(env, "exec", "main", "sh", "-c",
                     "echo mine > /root/mine; ln /root/mine /root/hard; ln -s mine /root/soft; echo brewed > /home/linuxbrew/brewed;"
                     " echo other > /root/theirs; sudo -n -u dev true; : > /kept-in-the-container; rm /root/.from-image")
    if rc:
        raise RuntimeError(f"what it holds: {out}")
    env_cmd("stop", env)
    return env


# What is read of a moved one: all that `old_environment` put in it.
MOVED = ("cat /root/mine /home/linuxbrew/brewed /root/theirs; readlink /root/soft; stat -c %h /root/mine;"
         " ls /kept-in-the-container; test -e /root/.from-image || echo gone")
AS_IT_WAS = ["mine", "brewed", "other", "mine", "2", "/kept-in-the-container", "gone"]


def moved(env):
    # With what rouge-env says on its error output after it, which is not ours.
    said = inside(env, MOVED)
    return "\n".join(AS_IT_WAS) in said


def ee63():
    """An environment that was there already moves at its next start."""
    env = old_environment("old")
    checks = {"not marked before": mark_of(env) is None}
    # One that runs is left as it is until it was stopped.
    engine_socket(env)
    podman(env, "start", "main")
    inside(env, "true")
    checks["a running one is not moved"] = mark_of(env) is None
    env_cmd("stop", env)
    checks["after a stop it is moved, with all that it held"] = moved(env) and mark_of(env) == "yes"
    checks["its files are in the folders"] = os.path.isfile(of_env(env, "kept", "home", "mine")) \
        and os.path.isfile(of_env(env, "kept", "brew", "brewed")) \
        and os.stat(of_env(env, "kept", "home", "mine")).st_ino == os.stat(of_env(env, "kept", "home", "hard")).st_ino
    checks["the kept image's name is gone, and one container is there"] = (
        podman(env, "image", "exists", "localhost/rouge-env-main")[0] == 1
        and podman(env, "ps", "-a", "--format", "{{.Names}}")[1] == "main")
    env_cmd("stop", env)
    checks["and it starts again the same"] = moved(env)
    check("EE63 an environment from before moves its home and Homebrew out at its next start, and loses nothing", checks,
          {"mark": mark_of(env), "journal": journal(env)})
    env_cmd("remove", env)


def ee64():
    """A move whose copy fails leaves the environment as it was."""
    env = old_environment("full")
    engine_socket(env)
    podman(env, "start", "main")
    # A `cp` that copies half and fails, as on a full disk.
    podman(env, "exec", "main", "sh", "-c",
           "cp /usr/bin/cp /usr/bin/cp.real; printf '#!/bin/sh\\necho half > /run/rouge-fill/home/half\\nexit 1\\n' > /usr/bin/cp")
    env_cmd("stop", env)
    checks = {"it starts as before": moved(env), "and is not marked": mark_of(env) is None,
              "no half copy takes room": not os.listdir(of_env(env, "kept.new", "home")),
              "nor does what was committed": "<none>" not in podman(env, "images", "--all", "--format", "{{.Repository}}")[1]
              and podman(env, "image", "exists", "localhost/rouge-env-main")[0] == 1}
    podman(env, "exec", "main", "sh", "-c", "echo later > /root/mine; rm /root/theirs; cat /usr/bin/cp.real > /usr/bin/cp")
    env_cmd("stop", env)
    said = inside(env, "cat /root/mine; ls /root")
    checks["at a later start it moves, as it is by then"] = (
        mark_of(env) == "yes" and "later" in said.split() and "theirs" not in said.split() and "half" not in said.split())
    check("EE64 a move that cannot copy leaves the environment as it was, and is tried again", checks,
          {"said": said, "journal": journal(env)})
    env_cmd("remove", env)


def cut_run(env, point, script="true"):
    """`rouge-env run` of the program with cuts, ended at `point`."""
    write(f"{RUNTIME}/rouge-env-cut", point)
    try:
        return as_user([CUTS, "run", env, "--", "sh", "-c", script])
    finally:
        os.unlink(f"{RUNTIME}/rouge-env-cut")


def kill_engine(env):
    """As a power cut ends it: no word, and nothing in the runtime folder."""
    ctl("kill", "-s", "KILL", f"rouge-environments-engine@{env}.service")
    ctl("stop", f"rouge-environments-engine@{env}.socket", f"rouge-environments-engine@{env}.service")
    shutil.rmtree(f"{RUNTIME}/rouge-environments/run-{env}", ignore_errors=True)


def ee65():
    """A move that is ended at each step loses nothing."""
    if not os.path.exists(CUTS):
        print("SKIP EE65: no rouge-env-cuts", flush=True)
        return
    checks, said = {}, {}
    for point in ("committed", "copying", "copied", "renamed", "marked", "removed", "created"):
        env = old_environment(f"cut-{point}")
        rc, out = cut_run(env, point)
        checks[f"{point}: it was ended there"] = rc == 86
        kill_engine(env)
        checks[f"{point}: all is there at the next start"] = moved(env)
        checks[f"{point}: and moved"] = mark_of(env) == "yes"
        checks[f"{point}: with both mounted"] = all(
            inside(env, "cat /proc/self/mountinfo").count(f" {at} ") == 1 for at in ("/root", "/home/linuxbrew"))
        env_cmd("stop", env)
        checks[f"{point}: and at the one after"] = moved(env)
        said[point] = [rc, out[-200:], journal(env)[-600:]]
        env_cmd("remove", env)
    check("EE65 a move ended at any step, as by a power cut, loses nothing", checks, said)


def newer_build(on):
    """Whether the test's registry has a newer build of its image."""
    if on:
        write(f"{TMP}/registry.newer", "", uid=0)
    elif os.path.exists(f"{TMP}/registry.newer"):
        os.unlink(f"{TMP}/registry.newer")


def rebuildable(name):
    """One of the registry's image, made and started once: `can_rebuild`."""
    newer_build(False)
    ctl("start", "rouge-environments-sessions.socket")
    env = answered("Create", name=name, folders=[WORK], image="test")["environment"]
    if (said := fetched(env)) != {"state": "ready"}:
        raise RuntimeError(f"{name}: {said}\n{journal(env)}")
    inside(env, "echo mine > /root/mine; echo brewed > /home/linuxbrew/brewed; : > /etc/changed-in-it")
    return env


def containers(env):
    return sorted(podman(env, "ps", "-a", "--format", "{{.Names}}")[1].split())


KEPT_FILES = "cat /root/mine /home/linuxbrew/brewed; test -e /etc/changed-in-it && echo old; test -e /etc/build-2 && echo new; true"


def build_of(env):
    """The kept files, then "old" where the container has what was changed in it
    and "new" where it is of the newer build."""
    said = inside(env, KEPT_FILES).split("\n")
    return [line for line in said if line in ("mine", "brewed", "old", "new")]


OLD_BUILD, NEW_BUILD = ["mine", "brewed", "old"], ["mine", "brewed", "new"]


def rebuild_of(env):
    return in_list(env).get("rebuild")


def rebuilt(env, seconds=90):
    """Waits until none goes on; what is left of it."""
    waited(lambda: (r := rebuild_of(env)) is None or r["phase"] == "failed", seconds)
    return rebuild_of(env)


def hold(point):
    write(f"{RUNTIME}/rouge-env-cut", f"hold {point}")


def release():
    if os.path.exists(f"{RUNTIME}/rouge-env-cut"):
        os.unlink(f"{RUNTIME}/rouge-env-cut")


DROPIN = f"{UNITS}/rouge-environments-sessions.service.d"


def with_cuts(on):
    """The sessions' service as the program with cuts, or as the one that ships."""
    if on:
        folder(DROPIN)
        write(f"{DROPIN}/cuts.conf", f"[Service]\nExecStart=\nExecStart={CUTS} serve\n")
    else:
        release()
        shutil.rmtree(DROPIN, ignore_errors=True)
    ctl("daemon-reload")
    serve_again()


def ee66():
    """Rebuild: the newest build, the home and Homebrew kept."""
    registry = Registry()
    env = rebuildable("rebuilt")
    one = watcher()
    try:
        checks = {"it can be rebuilt": in_list(env).get("can_rebuild") is True and "rebuild" not in in_list(env)}
        # Of another image than the environment's.
        engine_socket(env)
        podman(env, "run", "-d", "--name", "theirs", "--network=host", IMAGE, "sleep", "600")
        session = session_of(env, name="open")
        window = attach(env, session)
        window.has(REPLAYED)
        old_image = podman(env, "container", "inspect", "--format", "{{.Image}}", "main")[1]
        newer_build(True)
        registry.mode("slow")
        phases = []

        def watch_it():
            answered("Rebuild", environment=env)
            end = time.monotonic() + 90
            while time.monotonic() < end and change(one, 10) is not None:
                said = rebuild_of(env)
                if not phases or (said or {}).get("phase") != phases[-1]:
                    phases.append((said or {}).get("phase"))
                if said is None:
                    return
        still(one)
        watch_it()
        registry.mode("")
        checks["told as it went: fetching, and gone"] = "fetching" in phases and phases[-1] is None
        checks["the window's session ended"] = window.has(ENDED, seconds=10)
        window.close()
        row = in_list(env)
        checks["why: rebuilt"] = row["ended"] == [{"id": session, "name": "open", "cause": "rebuilt"}]
        checks["no session is left"] = row["sessions"] == []
        checks["the newest build, with home and Homebrew, and not what was changed"] = build_of(env) == NEW_BUILD
        checks["the person's container runs on, and one main"] = containers(env) == ["main", "theirs"] and \
            podman(env, "inspect", "--format", "{{.State.Running}}", "theirs")[1] == "true"
        checks["the old image is gone"] = podman(env, "image", "exists", old_image)[0] == 1
        checks["the person's folder is there"] = inside(env, "ls MARK-work").splitlines()[-1:] == ["MARK-work"]
        after = session_of(env)
        checks["a session starts in the new one"] = len(listed(env)) == 1
        # Stop forgets why.
        answered("Stop", environment=env)
        checks["stop forgets why they ended"] = in_list(env)["ended"] == []
        # Of an image of this computer no newer build can be had.
        local = create("local", WORK)
        engine_socket(local)
        inside(local, "true")
        checks["one of this computer's image cannot"] = in_list(local)["can_rebuild"] is False and \
            refusal(ask("Rebuild", environment=local)) == "cannot_rebuild"
        checks["nothing to cancel is no error"] = "error" not in ask("CancelRebuild", environment=local)
        checks["an unknown one"] = refusal(ask("Rebuild", environment="0" * 12)) == "no_environment"
        switch(False)
        checks["Developer Mode off"] = refusal(ask("Rebuild", environment=env)) == "not_in_dev_mode"
        switch(True)
        env_cmd("remove", local)
        check("EE66 Rebuild makes the newest build of the image, and keeps the home, Homebrew and folders", checks,
              {"phases": phases, "row": row, "journal": journal(env)})
    finally:
        switch(True)
        newer_build(False)
        registry.stop()
        one.close()
    answered("Remove", environment=env)


def ee67():
    """What is asked during one, one that is cancelled, and ones that fail."""
    registry = Registry()
    env = rebuildable("during")
    checks, seen = {}, {}
    try:
        newer_build(True)
        registry.mode("mute")
        session = session_of(env)
        answered("Rebuild", environment=env)
        answered("Rebuild", environment=env)
        checks["fetching, and asked again is taken"] = rebuild_of(env) == {"phase": "fetching"}
        answered("Rename", environment=env, name="While")
        answered("SetColor", environment=env, color="pink")
        checks["renamed and colored"] = (in_list(env)["name"], in_list(env)["color"]) == ("While", "pink")
        checks["folders are refused"] = refusal(ask("SetFolders", environment=env, folders=[SECOND])) == "rebuilding" \
            and env_cmd("folders", env, "--folder", SECOND)[0] != 0
        second = session_of(env)
        checks["a session and a command in the old one"] = len(listed(env)) == 2 and build_of(env) == OLD_BUILD
        checks["the network is said to be awaited"] = bool(waited(lambda: rebuild_of(env).get("reason") == "no_network", 40))
        answered("CancelRebuild", environment=env)
        registry.mode("")
        time.sleep(3)
        checks["cancelled: nothing changed"] = rebuild_of(env) is None and build_of(env) == OLD_BUILD \
            and len(listed(env)) == 2 and containers(env) == ["main"] and in_list(env)["ended"] == []

        # Stop and Remove cancel.
        registry.mode("mute")
        answered("Rebuild", environment=env)
        answered("Stop", environment=env)
        checks["stop cancels it"] = rebuild_of(env) is None and in_list(env)["state"] == "stopped"
        registry.mode("")
        time.sleep(3)
        checks["and it stays stopped"] = in_list(env)["state"] == "stopped" and build_of(env) == OLD_BUILD

        # Failures of the first step: the old one, its sessions and all.
        session = session_of(env)
        registry.stop()
        answered("Rebuild", environment=env)
        seen["no registry"] = rebuilt(env)
        checks["no network: failed, and said why"] = seen["no registry"] == {"phase": "failed", "reason": "no_network"}
        checks["the old one and its sessions run on"] = len(listed(env)) == 1 and build_of(env) == OLD_BUILD
        answered("Stop", environment=env)
        checks["stop forgets the failure"] = rebuild_of(env) is None
        registry = Registry("gone")
        answered("Rebuild", environment=env)
        seen["gone"] = rebuilt(env)
        checks["a name the registry no longer has"] = seen["gone"] == {"phase": "failed", "reason": "not_found"}
        registry.mode("")

        # Held in the making, which has the lock, and in the exchange.
        with_cuts(True)
        hold("making")
        session = session_of(env)
        one = watcher()
        checks["Watch tells of the making"] = told(one, lambda: answered("Rebuild", environment=env),
                                                  lambda: (rebuild_of(env) or {}).get("phase") == "making", 60)
        checks["held in the making"] = bool(waited(lambda: "rouge-main-next" in containers(env), 60)) \
            and rebuild_of(env)["phase"] == "making" and len(listed(env)) == 1
        checks["too late to cancel in the making"] = refusal(ask("CancelRebuild", environment=env)) == "too_late"
        got = {}
        waits = threading.Thread(target=lambda: got.update(run=build_of(env)))
        waits.start()
        waits.join(2)
        checks["a command waits during it"] = waits.is_alive()
        # The second container goes: it is seen before anything of the old one is ended.
        podman(env, "rm", "--force", "--time=0", "rouge-main-next")
        release()
        seen["making"] = rebuilt(env)
        waits.join(60)
        checks["a second container that is gone: failed, the old one and its sessions run on"] = \
            seen["making"] == {"phase": "failed", "reason": "failed"} and len(listed(env)) == 1 \
            and got.get("run") == OLD_BUILD and containers(env) == ["main"]

        hold("stopped")
        checks["Watch tells of the exchange"] = told(one, lambda: answered("Rebuild", environment=env),
                                                    lambda: (rebuild_of(env) or {}).get("phase") == "exchanging", 60)
        checks["too late to cancel"] = refusal(ask("CancelRebuild", environment=env)) == "too_late"
        got = {}
        waits = threading.Thread(target=lambda: got.update(run=build_of(env)))
        waits.start()
        waits.join(2)
        checks["a command waits during the exchange"] = waits.is_alive()
        # The second container goes: the exchange fails at its name.
        podman(env, "rm", "--force", "--time=0", "rouge-main-next")
        checks["Watch tells of the failure"] = told(one, release, lambda: (rebuild_of(env) or {}).get("phase") == "failed", 60)
        one.close()
        seen["exchange"] = rebuilt(env)
        waits.join(60)
        checks["a failed exchange: said, with the sessions gone"] = seen["exchange"] == {"phase": "failed", "reason": "failed"} \
            and in_list(env)["sessions"] == [] and [e["cause"] for e in in_list(env)["ended"]] == ["rebuilt"]
        checks["the old one back and running, as it was"] = got.get("run") == OLD_BUILD and containers(env) == ["main"]
        check("EE67 calls during a rebuild, cancelling it, and failures that leave the old one", checks,
              {"seen": seen, "got": got, "journal": journal(env)})
    finally:
        with_cuts(False)
        newer_build(False)
        registry.stop()
    answered("Remove", environment=env)


def ee68():
    """A rebuild ended at each step, as by a power cut."""
    if not os.path.exists(CUTS):
        print("SKIP EE68: no rouge-env-cuts", flush=True)
        return
    registry = Registry()
    checks, said = {}, {}
    try:
        with_cuts(True)
        for point in ("fetching", "making", "exchanging", "stopped", "renamed-old", "renamed-new"):
            env = rebuildable(f"cut-{point}")
            newer_build(True)
            write(f"{RUNTIME}/rouge-env-cut", point)
            ran = restarts()
            answered("Rebuild", environment=env)
            checks[f"{point}: it was ended there"] = bool(waited(lambda: restarts() != ran, 60))
            release()
            left = containers(env)
            kill_engine(env)
            for name in (f"rebuild-{env}", f"ended-{env}"):
                if os.path.exists(f"{RUNTIME}/rouge-environments/{name}"):
                    os.unlink(f"{RUNTIME}/rouge-environments/{name}")
            expected = NEW_BUILD if point == "renamed-new" else OLD_BUILD
            got = build_of(env)
            checks[f"{point}: the {'new' if point == 'renamed-new' else 'old'} one at the next start"] = got == expected
            checks[f"{point}: nothing is left beside it"] = containers(env) == ["main"]
            checks[f"{point}: none goes on, and it can be rebuilt"] = rebuild_of(env) is None and in_list(env)["can_rebuild"]
            answered("Rebuild", environment=env)
            checks[f"{point}: and then it is"] = rebuilt(env) is None and build_of(env) == NEW_BUILD
            said[point] = [left, got, journal(env)[-600:]]
            answered("Remove", environment=env)
    finally:
        with_cuts(False)
        newer_build(False)
        registry.stop()
    check("EE68 a rebuild ended at any step, as by a power cut, leaves the old one or the new one", checks, said)


def main():
    if len(sys.argv) != 2 or os.geteuid() != 0:
        sys.exit(__doc__)
    built = os.path.abspath(sys.argv[1])
    for p in (NET_PROG, ENV_PROG, HOLDER, ACCOUNT, NETCONF, NAMED, INSECURE, NETWORK, TMP):
        if os.path.lexists(p):
            sys.exit(f"{p} is there already: not a machine for this test, or another run of it")
    try:
        setup(built)
        guard("EE1", ee1)
        start_network()
        guard("EE42", ee42)
        guard("EE43", ee43)
        guard("EE44", ee44)
        guard("EE45", ee45)
        guard("EE46", ee46)
        guard("EE47", ee47)
        guard("EE48", ee48)
        guard("EE49", ee49)
        guard("EE50", ee50)
        guard("EE51", ee51)
        guard("EE52", ee52)
        guard("EE53", ee53)
        guard("EE54", ee54)
        guard("EE55", ee55)
        guard("EE56", ee56)
        guard("EE57", ee57)
        guard("EE58", ee58)
        guard("EE59", ee59)
        guard("EE60", ee60)
        guard("EE61", ee61)
        guard("EE62", ee62)
        guard("EE63", ee63)
        guard("EE64", ee64)
        guard("EE65", ee65)
        guard("EE66", ee66)
        guard("EE67", ee67)
        guard("EE68", ee68)
        guard("EE69", ee69)
        guard("EE70", ee70)
        guard("EE71", ee71)
        guard("EE72", ee72)
        guard("EE73", ee73)
        env = create("one", WORK, SECOND)
        other = create("two", SECOND)
        guard("EE2", lambda: ee2(env))
        guard("EE3", lambda: ee3(env, other))
        guard("EE4", lambda: ee4(env))
        guard("EE5", lambda: ee5(env))
        guard("EE6", ee6)
        guard("EE7", lambda: ee7(env))
        guard("EE8", lambda: ee8(env, other))
        guard("EE9", lambda: ee9(env, other))
        guard("EE10", lambda: ee10(other))
        guard("EE11", lambda: ee11(other))
        guard("EE12", lambda: ee12(other))
        guard("EE13", ee13)
        guard("EE14", ee14)
        guard("EE15", ee15)
        guard("EE16", ee16)
        guard("EE17", ee17)
        guard("EE18", ee18)
        guard("EE19", ee19)
        guard("EE20", ee20)
        guard("EE21", ee21)
        guard("EE22", ee22)
        guard("EE23", ee23)
        guard("EE24", ee24)
        guard("EE25", ee25)
        guard("EE26", ee26)
        guard("EE27", ee27)
        guard("EE29", ee29)
        guard("EE30", ee30)
        guard("EE31", ee31)
        guard("EE32", ee32)
        guard("EE33", ee33)
        guard("EE35", ee35)
        guard("EE36", ee36)
        guard("EE37", ee37)
        guard("EE38", ee38)
        guard("EE39", ee39)
        guard("EE40", ee40)
        guard("EE41", ee41)
        guard("EE34", ee34)
        guard("EE28", ee28)
    finally:
        cleanup()
    print(f"{len(FAILED)} failed: {', '.join(FAILED)}" if FAILED else "all passed")
    sys.exit(1 if FAILED else 0)


if __name__ == "__main__":
    main()
