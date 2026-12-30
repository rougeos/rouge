#!/usr/bin/env python3
"""Test MG1 (task T1308), inside the booted TEST image, as root: the memory
guard as the TEST image has it, pausing, and as an image without the desktop
has it, only watching. The host judges the last line, a JSON object of checks,
and keeps the rest as evidence.

With `pausing off` or `pausing on` it only does that (test M1).

With `tries PID UID GUARD GROUP` it is a program of a person's that is not
their desktop, and tries to end another person's pause.

With `leader DIR` it is the other side: the leader of a session of our
sign-in, which does what the compositor will do over the guard's socket.
"""
import ctypes
import errno
import json
import os
import select
import shutil
import signal
import socket
import subprocess
import sys
import time

GUARD = "/run/rouge/memory"
ACCOUNTS = "/run/rouge/memory-accounts"
# Files' unit (os/elements/apps/files.bst), a system app that may run with no
# window.
FILES = "app-com.rougeos.Files.service"
NAME = "com.rougeos.MemoryGuard."
# What rouge/memory-pausing.bst installs under /usr/lib/systemd, and what of it
# is a drop-in: masked under /run, the image is as one without the desktop.
SOCKETS = ["rouge-memory.socket", "rouge-memory-accounts.socket"]
DROP_INS = ["system/rouge-memory.service.d/60-rouge-pausing.conf", "system/user@.service.d/60-rouge-memory.conf",
            "system/user.slice.d/60-rouge-memory.conf", "system/user-.slice.d/60-rouge-memory.conf",
            "system/rouge-session@.service.d/60-rouge-memory.conf",
            "user/app.slice.d/60-rouge-memory.conf", "user/session.slice.d/60-rouge-memory.conf",
            "oomd.conf.d/60-rouge-memory.conf"]
USER = "mg1"
OTHER = "mg1b"
PASSWORD = "mg1-password"
DIR = "/run/mg1"
LOAD = "/usr/libexec/rouge/test-memload"


def connect(path=GUARD):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(10)
    s.connect(path)
    return s


def closed_to_us(path):
    """Whether a connection there is closed before anything is sent."""
    with connect(path) as s:
        try:
            return s.recv(4096) == b""
        except ConnectionResetError:
            return True


def send(s, method, parameters=None, more=False):
    call = {"method": NAME + method, "parameters": parameters or {}}
    if more:
        call["more"] = True
    s.sendall(json.dumps(call).encode() + b"\0")


def leader(where):
    """Writes each state it is told to where/state, the first one of each
    pause to where/first too, with what was available then, and makes the calls it
    finds in where/order, the answer to where/answer. While where/hold is
    there it stays away from the socket. The units in where/windowless are
    said, on the watching connection, to have no window (D225, point 3)."""

    def put(name, text):
        with open(f"{where}/{name}.new", "w") as f:
            f.write(text)
        os.replace(f"{where}/{name}.new", f"{where}/{name}")

    watch, orders, buf, paused, windowless = None, None, b"", False, []
    while True:
        try:
            if os.path.exists(f"{where}/hold"):
                if watch is not None:
                    watch.close()
                    orders.close()
                    watch = None
                put("state", "null")
                time.sleep(0.2)
                continue
            if watch is None:
                watch, orders = connect(), connect()
                send(watch, "Watch", more=True)
                buf, windowless = b"", []
            try:
                with open(f"{where}/windowless") as f:
                    said = json.load(f)
            except (OSError, ValueError):
                said = []
            if said != windowless:
                windowless = said
                watch.sendall(json.dumps({"method": NAME + "Windowless", "parameters": {"units": said}, "oneway": True}).encode() + b"\0")
            if select.select([watch], [], [], 0.2)[0]:
                got = watch.recv(65536)
                if not got:
                    raise OSError("closed")
                buf += got
                while b"\0" in buf:
                    message, buf = buf.split(b"\0", 1)
                    told = json.loads(message)["parameters"]
                    if told["paused"] and not paused:
                        put("first", json.dumps(dict(told, available=meminfo("MemAvailable"))))
                    paused = told["paused"]
                    put("state", json.dumps(told))
            if os.path.exists(f"{where}/order"):
                method, parameters = json.load(open(f"{where}/order"))
                os.unlink(f"{where}/order")
                send(orders, method, parameters)
                got = orders.recv(65536)
                if not got:
                    raise OSError("closed")
                put("answer", got.rstrip(b"\0").decode())
        except OSError:
            watch = None
            put("state", "null")
            time.sleep(0.5)


def flood(path):
    """Connects to PATH without end and at full speed, from two processes."""
    os.fork()
    while True:
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.setblocking(False)
            try:
                s.connect(path)
            except OSError:
                pass


def tries(leader_pid, uid, guard_pid, group):
    """Each way a program of the person's has to the pause of another person
    (UID, one of whose units is GROUP): one line of JSON, the name of each and
    what came of it. `refused` is the only good answer."""
    got = {}

    def attempt(name, what):
        try:
            got[name] = what()
        except OSError as e:
            got[name] = f"refused: {errno.errorcode.get(e.errno, e)}"

    def asked(path, method, parameters=None):
        with connect(path) as s:
            try:
                send(s, method, parameters)
                answer = s.recv(4096)
            except (BrokenPipeError, ConnectionResetError):
                answer = b""
        return f"answered: {answer!r}" if answer else "refused: closed"

    def borrowed():
        """The desktop's own connections, taken out of the process that holds
        them, and Resume said on each."""
        process = os.pidfd_open(leader_pid)
        libc = ctypes.CDLL(None, use_errno=True)
        folder = f"/proc/{leader_pid}/fd"
        sockets = [int(n) for n in os.listdir(folder) if os.readlink(f"{folder}/{n}").startswith("socket:")]
        refused = []
        # The newest first: the one for orders was opened after the one that watches.
        for n in sorted(sockets, reverse=True):
            fd = libc.syscall(438, process, n, 0)  # pidfd_getfd, the same number on every architecture
            if fd < 0:
                refused.append(errno.errorcode.get(ctypes.get_errno(), "?"))
                continue
            with socket.socket(fileno=fd) as s:
                s.settimeout(5)
                try:
                    send(s, "Resume")
                    if s.recv(4096):
                        return "answered: Resume on the desktop's connection"
                except OSError as e:
                    refused.append(str(e))
        return f"refused: {sorted(set(refused))}" if sockets else "no connection found"

    def written():
        with open(f"{group}/cgroup.freeze", "w") as f:
            f.write("0")
        return "written"

    def killed():
        os.kill(guard_pid, signal.SIGKILL)
        return "killed"

    attempt("resume", lambda: asked(GUARD, "Resume"))
    attempt("sign-out", lambda: asked(ACCOUNTS, "Release", {"uid": uid}))
    attempt("desktops-connection", borrowed)
    attempt("freeze-file", written)
    attempt("end-the-guard", killed)
    print(json.dumps(got))


def run(*cmd, timeout=60, **kw):
    try:
        p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, **kw)
        return p.returncode, (p.stdout + p.stderr).strip()
    except subprocess.TimeoutExpired:
        return -1, "no answer in time"


def meminfo(name):
    with open("/proc/meminfo") as f:
        return next(int(l.split()[1]) // 1024 for l in f if l.startswith(name + ":"))


def journal(since):
    return run("journalctl", "-b", "-o", "cat", "-u", "rouge-memory.service", "--since", f"@{since}", "--no-pager")[1]


def pausing(on):
    """Pausing as the image has it, or only watching, as without the desktop."""
    run("systemctl", "stop", "rouge-memory.service", *SOCKETS)
    for f in DROP_INS:
        there = f"/run/systemd/{f}"
        if on:
            if os.path.islink(there):
                os.unlink(there)
        else:
            os.makedirs(os.path.dirname(there), exist_ok=True)
            if not os.path.islink(there):
                os.symlink("/dev/null", there)
    for path in (GUARD, ACCOUNTS):
        if os.path.exists(path):
            os.unlink(path)
    run("systemctl", "daemon-reload")
    return run("systemctl", "restart", "systemd-oomd", "rouge-memory")


class Test:
    def __init__(self):
        self.checks = {}
        self.uid = 0
        self.part_began = time.monotonic()

    def check(self, name, good, said=""):
        self.checks[name] = bool(good)
        print(f"{'ok' if good else 'NOT OK'} {name}: {said}", flush=True)

    def part(self, name):
        now = time.monotonic()
        print(f"-- {name} (the part before took {now - self.part_began:.0f} s)", flush=True)
        self.part_began = now

    def wait(self, what, seconds):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            got = what()
            if got:
                return got
            time.sleep(0.5)
        return what()

    # The person's manager and units.
    def user(self, *args, timeout=30):
        return run("systemctl", "--user", "-M", f"{USER}@.host", *args, timeout=timeout)

    def group(self, unit):
        u = f"/sys/fs/cgroup/user.slice/user-{self.uid}.slice/user@{self.uid}.service"
        return f"{u}/app.slice/{unit}"

    def of(self, unit, file):
        try:
            with open(f"{self.group(unit)}/{file}") as f:
                return f.read().strip()
        except OSError:
            return ""

    def thawed(self, unit):
        """Whether the kernel has let the unit go."""
        return self.wait(lambda: "frozen 0" in self.of(unit, "cgroup.events"), 20)

    def hold(self, on):
        """Whether the leader stays away from the socket, whose first caller
        would start the service."""
        path = f"{DIR}/{USER}/hold"
        if on:
            open(path, "w").close()
            self.wait(lambda: not self.state(), 10)
        else:
            os.unlink(path)

    def app(self, name, *cmd):
        """CMD in a scope of app.slice, started as a launcher starts an app."""
        unit = f"app-test-com.rougeos.{name}-1.scope"
        line = " ".join(cmd)
        run("systemd-run", "-q", "-M", f"{USER}@.host", "--user", f"--unit=launch-{name}", "--collect", "sh", "-c",
            f"exec systemd-run --user -q --scope --unit={unit} --slice=app.slice {line} > /tmp/mg1-{name}.log 2>&1")
        self.wait(lambda: self.of(unit, "cgroup.events"), 10)
        return unit

    def stop(self, *units):
        for u in units:
            self.user("kill", "--signal=SIGKILL", u)
        self.wait(lambda: not any("populated 1" in self.of(u, "cgroup.events") for u in units), 30)

    def frozen(self):
        """The control groups of the person that are frozen."""
        top = f"/sys/fs/cgroup/user.slice/user-{self.uid}.slice"
        found = []
        for d, _, files in os.walk(top):
            if "cgroup.freeze" in files:
                try:
                    with open(f"{d}/cgroup.freeze") as f:
                        if f.read().strip() == "1":
                            found.append(d[len(top):])
                except OSError as e:
                    # A group that ended since it was listed.
                    if e.errno not in (errno.ENOENT, errno.ENODEV):
                        raise
        return found

    # The leader's side.
    def state(self):
        try:
            with open(f"{DIR}/{USER}/state") as f:
                return json.load(f) or {}
        except (OSError, ValueError):
            return {}

    def paused_with(self, unit):
        s = self.state()
        return s.get("paused") and next((u for u in s["units"] if u.get("name") == unit), None)

    def order(self, method, parameters=None):
        answer = f"{DIR}/{USER}/answer"
        if os.path.exists(answer):
            os.unlink(answer)
        with open(f"{DIR}/{USER}/order.new", "w") as f:
            json.dump([method, parameters or {}], f)
        os.replace(f"{DIR}/{USER}/order.new", f"{DIR}/{USER}/order")
        self.wait(lambda: os.path.exists(answer), 15)
        try:
            with open(answer) as f:
                return json.load(f)
        except (OSError, ValueError):
            return {"error": "no answer"}

    def end(self, unit):
        """End it over the socket, and wait until it is gone."""
        got = self.paused_with(unit) or {"id": 0}
        self.order("End", {"id": got["id"]})
        self.wait(lambda: "populated 1" not in self.of(unit, "cgroup.events"), 30)

    def capabilities(self):
        """The running guard's effective and bounding sets. A start returns
        before systemd's own process, which holds every capability, has
        become the guard: wait for that first."""

        def running():
            pid = run("systemctl", "show", "-P", "MainPID", "rouge-memory")[1]
            try:
                return os.readlink(f"/proc/{pid}/exe") == "/usr/libexec/rouge-memory/rouge-memory" and pid
            except OSError:
                return None

        pid = self.wait(running, 10)
        return run("grep", "-E", "^Cap(Eff|Bnd)", f"/proc/{pid}/status")[1]

    def windowless(self, units):
        """What the stand-in for the desktop says has no window."""
        with open(f"{DIR}/{USER}/windowless.new", "w") as f:
            json.dump(units, f)
        os.replace(f"{DIR}/{USER}/windowless.new", f"{DIR}/{USER}/windowless")
        time.sleep(1)

    def fill_to_the_limit(self, since):
        """An app that takes most of what there is, then 8 MiB at a time (less
        than Files gives back) until the guard asks an app to end or pauses.
        With swap off the room is what is available. The small steps are
        files in memory: a process for each would take more than its step."""
        units = []
        first = meminfo("MemAvailable") - 1200
        if first > 0:
            units.append(self.app(f"Near{len(units)}", LOAD, "fill", str(first), "--rate", "1000", "--seed", "31"))
        # Until it is all taken.
        last = 0
        for _ in range(60):
            time.sleep(2)
            now = meminfo("MemAvailable")
            if abs(last - now) < 4:
                break
            last = now
        for n in range(80):
            if self.state().get("paused") or "asked to end" in journal(since):
                break
            with open(f"/dev/shm/mg1-step{n}", "wb") as f:
                f.write(os.urandom(8 << 20))
            time.sleep(0.7)
        return units

    def screen(self):
        """A compositor with no screen in the person's manager, for Files to
        connect to: the stand-in for their desktop has nothing to draw on."""
        run_dir = f"/run/user/{self.uid}"
        rc, out = run("systemd-run", "-q", "-M", f"{USER}@.host", "--user", "--unit=mg1-screen", "--collect", "--slice=session.slice",
                      "/usr/libexec/rouge-compositor", "--headless", "--no-shell-folders")
        sockets = self.wait(lambda: sorted(n for n in os.listdir(run_dir) if n.startswith("wayland-") and n.count("-") == 1 and "." not in n), 30)
        self.check("screen", rc == 0 and sockets, f"{out} {sockets}")
        if sockets:
            self.user("set-environment", f"WAYLAND_DISPLAY={sockets[0]}")

    def a_system_app_without_a_window(self):
        """D225, point 3: Files, running with no window as at a sign-in, ends
        before anything is paused; with a window, or with work under way, it
        is paused like any app."""
        self.screen()
        print("swap before:", run("cat", "/proc/swaps")[1])
        run("swapoff", "-a", timeout=120)
        first = f"{DIR}/{USER}/first"

        def files():
            return self.user("show", "-P", "ActiveState", FILES)[1]

        def start_files():
            rc, out = self.user("start", FILES, timeout=60)
            time.sleep(10)
            said = "" if files() == "active" else run("journalctl", "-b", "-o", "cat", f"_SYSTEMD_USER_UNIT={FILES}", "--no-pager")[1][-1500:]
            self.check("files-runs", files() == "active", f"{rc} {out[-200:]} {files()} {self.of(FILES, 'memory.current')} {said}")

        def over(units, since):
            self.stop(*units)
            run("sh", "-c", "rm -f /dev/shm/mg1-step*")
            self.order("Resume")
            self.wait(lambda: self.state().get("paused") is False and not self.frozen(), 30)
            # A guard that starts again has the whole limits: "go on" halved
            # them for a minute.
            run("systemctl", "restart", "rouge-memory")
            self.wait(lambda: self.state().get("paused") is False, 30)
            time.sleep(6)

        # With a window: the stand-in does not name it.
        start_files()
        self.windowless([])
        since = int(time.time())
        units = self.fill_to_the_limit(since)
        got = self.wait(lambda: self.paused_with(FILES), 20)
        self.check("with-a-window-not-ended", got and files() == "active" and "asked to end" not in journal(since) and "could not be read" not in journal(since),
                   f"{got}; {files()}; {journal(since)[-300:]}")
        over(units, since)

        # Without one, but with a line in the list of work under way, taken by a
        # process of its unit.
        self.windowless([FILES])
        run("systemd-run", "-q", "--unit=mg1-line", "--collect", "systemd-inhibit", "--what=shutdown", "--mode=block-weak",
            "--why=mg1", "sleep", "600")
        # The line's process is the one that took it: moved into Files' unit, as
        # root can, to stand for work of Files' own.
        holder = self.wait(lambda: run("systemctl", "show", "-P", "MainPID", "mg1-line")[1].strip("0"), 10)
        time.sleep(1)
        with open(f"{self.group(FILES)}/cgroup.procs", "w") as f:
            f.write(run("systemctl", "show", "-P", "MainPID", "mg1-line")[1])
        since = int(time.time())
        units = self.fill_to_the_limit(since)
        got = self.wait(lambda: self.paused_with(FILES), 20)
        self.check("with-work-not-ended", got and files() == "active" and "asked to end" not in journal(since) and "could not be read" not in journal(since),
                   f"{got}; {files()}; {journal(since)[-300:]}")
        over(units, since)
        run("systemctl", "stop", "mg1-line")
        self.user("restart", FILES, timeout=60)
        time.sleep(10)

        # Without one and without work: another program's line does not hold it.
        run("systemd-run", "-q", "--unit=mg1-line", "--collect", "systemd-inhibit", "--what=shutdown", "--mode=block-weak",
            "--why=mg1", "sleep", "600")
        held = int(self.of(FILES, "memory.current") or 0) >> 20
        if os.path.exists(first):
            os.unlink(first)
        since = int(time.time())
        units = self.fill_to_the_limit(since)
        gone = self.wait(lambda: files() == "inactive", 10)
        time.sleep(8)
        self.check("windowless-ends-first", gone and self.state().get("paused") is False and not self.frozen()
                   and not os.path.exists(first) and files() == "inactive",
                   f"Files held {held} MiB, now {files()} (result {self.user('show', '-P', 'Result', FILES)[1]}, "
                   f"restarts {self.user('show', '-P', 'NRestarts', FILES)[1]}), available {meminfo('MemAvailable')} MiB, "
                   f"{self.state()}; {journal(since)[-300:]}")
        over(units, since)
        run("systemctl", "stop", "mg1-line")
        run("swapon", "-a", timeout=60)
        run("systemctl", "start", "dev-zram0.swap")
        self.user("stop", FILES, "mg1-screen.service")
        self.user("unset-environment", "WAYLAND_DISPLAY")
        print("swap after:", run("cat", "/proc/swaps")[1])

    def sign_in(self):
        rc, out = run("rouge-accounts", "signin", USER, env=dict(os.environ, PASSWORD=PASSWORD), timeout=120)
        self.check("signed-in", rc == 0, out[-200:])
        run("systemd-run", "-q", "--unit=mg1-leader", "--collect", "-p", f"User={USER}", "-p", "PAMName=rouge-signin",
            "-E", "XDG_SESSION_CLASS=user", "-E", "XDG_SESSION_TYPE=tty", "python3", "-I", f"{DIR}/guest.py", "leader", f"{DIR}/{USER}")
        self.wait(lambda: self.user("is-active", "app.slice")[0] == 0, 30)

    def another_persons_pause(self):
        """OTHER, with a desktop of their own, has an app paused beside this
        person's. A program of this person's that is not their desktop tries
        every way it has to it."""
        where = f"{DIR}/{OTHER}"
        rc, out = run("rouge-accounts", "create", OTHER, "--size", "512M", env=dict(os.environ, NEWPASSWORD=PASSWORD), timeout=180)
        import pwd
        uid = pwd.getpwnam(OTHER).pw_uid if rc == 0 else 0
        os.makedirs(where, exist_ok=True)
        os.chown(where, uid, uid)
        rc2, out2 = run("rouge-accounts", "signin", OTHER, env=dict(os.environ, PASSWORD=PASSWORD), timeout=120)
        run("systemd-run", "-q", "--unit=mg1-leader-other", "--collect", "-p", f"User={OTHER}", "-p", "PAMName=rouge-signin",
            "-E", "XDG_SESSION_CLASS=user", "-E", "XDG_SESSION_TYPE=tty", "python3", "-I", f"{DIR}/guest.py", "leader", where)
        self.wait(lambda: run("systemctl", "--user", "-M", f"{OTHER}@.host", "is-active", "app.slice")[0] == 0, 30)
        app = "app-test-com.rougeos.Other-1.service"
        run("systemd-run", "-q", "-M", f"{OTHER}@.host", "--user", f"--unit={app}", "--collect", "--slice=app.slice", "sleep", "900")
        group = f"/sys/fs/cgroup/user.slice/user-{uid}.slice/user@{uid}.service/app.slice/{app}"

        def frozen():
            try:
                with open(f"{group}/cgroup.freeze") as f:
                    return f.read().strip() == "1"
            except OSError:
                return False

        hog = self.app("Hog7", LOAD, "fill", "100000", "--rate", "500", "--seed", "19")
        paused = self.wait(lambda: self.paused_with(hog) and frozen(), 90)
        self.check("other-person-paused", rc == 0 and rc2 == 0 and paused, f"{out[-200:]} {out2[-200:]} {self.state()}")
        leader_pid = run("systemctl", "show", "-P", "MainPID", "mg1-leader")[1]
        guard_pid = run("systemctl", "show", "-P", "MainPID", "rouge-memory")[1]
        rc, out = run("setpriv", f"--reuid={self.uid}", f"--regid={self.uid}", "--clear-groups", "python3", "-I",
                      f"{DIR}/guest.py", "tries", leader_pid, str(uid), guard_pid, group)
        try:
            got = json.loads(out.splitlines()[-1])
        except (ValueError, IndexError):
            got = {}
        time.sleep(3)
        still = frozen() and self.paused_with(hog)
        ways = ["resume", "sign-out", "desktops-connection", "freeze-file", "end-the-guard"]
        self.check("programs-cannot-end-others-pause",
                   paused and still and sorted(got) == sorted(ways) and all(v.startswith("refused") for v in got.values()),
                   f"{got or out[-300:]}; the other person's app frozen {frozen()}; "
                   f"guard {guard_pid} now {run('systemctl', 'show', '-P', 'MainPID', 'rouge-memory')[1]}")
        self.end(hog)
        self.order("Resume")
        self.wait(lambda: self.state().get("paused") is False, 20)
        run("systemctl", "stop", "mg1-leader-other")
        run("rouge-accounts", "signout", OTHER, timeout=60)

    def test(self):
        self.part("a person, signed in")
        os.makedirs(DIR, exist_ok=True)
        os.chmod(DIR, 0o755)
        shutil.copy(__file__, f"{DIR}/guest.py")
        os.chmod(f"{DIR}/guest.py", 0o644)
        rc, out = run("rouge-accounts", "create", USER, "--size", "512M", env=dict(os.environ, NEWPASSWORD=PASSWORD), timeout=180)
        self.check("account", rc == 0, out[-200:])
        import pwd
        self.uid = pwd.getpwnam(USER).pw_uid
        os.makedirs(f"{DIR}/{USER}", exist_ok=True)
        os.chown(f"{DIR}/{USER}", self.uid, self.uid)
        self.sign_in()

        self.part("pausing, as the image has it")

        def cmdline():
            return run("sh", "-c", "tr '\\0' ' ' < /proc/$(systemctl show -P MainPID rouge-memory)/cmdline")[1]

        missing = [f for f in DROP_INS + [f"system/{u}" for u in SOCKETS] if not os.path.isfile(f"/usr/lib/systemd/{f}")]
        self.check("image-pausing-files", not missing, f"missing under /usr/lib/systemd: {missing}")
        status = self.capabilities()
        # CAP_DAC_OVERRIDE (1) and CAP_KILL (5).
        self.check("image-pauses", cmdline().split()[-1:] == ["pause"] and status.split()[1::2] == ["0000000000000022"] * 2
                   and os.path.exists(GUARD) and os.path.exists(ACCOUNTS), f"{cmdline()} {status}")
        kept = self.user("show", "-P", "MemoryMin", "session.slice")[1]
        later = self.user("show", "-P", "ManagedOOMMemoryPressureDurationUSec", "app.slice")[1]
        self.check("desktop-keeps-memory", kept == str(700 << 20), kept)
        self.check("oomd-later", later == "30s" and "Swap Used Limit: 97.00%" in run("oomctl")[1], f"app.slice {later}")

        self.part("only watching, as without the desktop")
        since = int(time.time())
        pausing(False)
        self.user("daemon-reload")
        status = self.capabilities()
        self.check("shipped-watches", cmdline().split()[-1:] == ["watch"], cmdline())
        self.check("shipped-no-capability", status.split()[1::2] == ["0000000000000000"] * 2, status)
        self.check("shipped-no-socket", not os.path.exists(GUARD) and not os.path.exists(ACCOUNTS), f"nothing at {GUARD} or {ACCOUNTS}")
        # The kernel takes the pressure trigger, from inside the unit's sandbox.
        self.check("trigger", "no pressure trigger" not in journal(since), "the journal's lines so far")
        hog = self.app("Hog", LOAD, "fill", "100000", "--rate", "500", "--seed", "1")
        line = self.wait(lambda: "would pause" in journal(since) and journal(since), 90)
        self.check("shipped-says", line, str(line)[-300:])
        self.check("shipped-freezes-nothing", not self.frozen(), str(self.frozen()))
        self.stop(hog)
        self.user("reset-failed")

        self.part("pausing again")
        rc, out = pausing(True)
        self.user("daemon-reload")
        status = self.capabilities()
        self.check("pausing-starts", rc == 0 and status.split()[1::2] == ["0000000000000022"] * 2, f"{out} {status}")
        watching = self.wait(lambda: self.state().get("paused") is False, 20)
        self.check("leader-answered", watching, str(self.state()))
        self.check("root-refused", closed_to_us(GUARD), "a program of root's on the desktop's socket")
        there = os.stat(ACCOUNTS) if os.path.exists(ACCOUNTS) else None
        roots = there is not None and there.st_mode & 0o777 == 0o600 and there.st_uid == 0
        self.check("accounts-socket-roots-own", roots and closed_to_us(ACCOUNTS),
                   f"mode {there.st_mode & 0o777:o}, owner {there.st_uid}" if there else "missing")

        # Three quarters of the machine's memory beside what the system has,
        # which leaves well over a GiB to have. (Three of 30 % each left less
        # than that, 1013 MiB of the 1024 at which the rule pauses: that was
        # no healthy load for this machine.)
        self.part("a load of the machine's memory")
        since = int(time.time())
        each = str(meminfo("MemTotal") * 25 // 100)
        fine = [self.app(f"Fine{i}", LOAD, "fill", each, "--rate", "400", "--seed", str(i + 2)) for i in range(3)]
        time.sleep(30)
        alive = [u for u in fine if "populated 1" in self.of(u, "cgroup.events")]
        self.check("healthy-load-not-paused", len(alive) == 3 and self.state().get("paused") is False and not self.frozen(),
                   f"{self.state().get('paused')} available {meminfo('MemAvailable')} MiB, swap free {meminfo('SwapFree')} MiB; "
                   f"the guard: {journal(since)[-300:] or 'nothing'}")
        self.stop(fine[1], fine[2])

        # The desktop holds its two connections open, and is answered on them
        # while another program connects without end.
        self.check("held-ready", "parameters" in self.order("Watch"), "a call before the others start")
        self.part("a flood of callers")
        noise = subprocess.Popen(["setpriv", "--reuid=nobody", "--regid=nobody", "--clear-groups", "python3", "-I",
                                  f"{DIR}/guest.py", "flood", GUARD], start_new_session=True)
        time.sleep(1)
        times = []
        for _ in range(10):
            t = time.monotonic()
            said = self.order("Watch")
            times.append(time.monotonic() - t if "parameters" in said else 15.0)
        os.killpg(noise.pid, signal.SIGKILL)
        noise.wait()
        self.check("held-answered", max(times) < 2, f"the slowest of ten calls: {max(times):.2f} s")

        self.part("memory runs out")
        since = int(time.time())
        self.user("reset-failed")
        # A stand-in for an app being installed (T2605).
        run("systemd-run", "-q", "-M", f"{USER}@.host", "--user", "--unit=mg1-install", "--collect", "--slice=rougeinstall.slice", "sleep", "900")
        began = time.monotonic()
        hog = self.app("Hog", LOAD, "fill", "100000", "--rate", "500", "--seed", "1")
        got = self.wait(lambda: self.paused_with(hog), 90)
        self.check("paused-and-listed", got and got["yours"] and got["app"] == "com.rougeos.Hog" and got["kind"] == "app",
                   f"after {time.monotonic() - began:.1f} s: {got}; {self.state()}")
        there = f"/sys/fs/cgroup/user.slice/user-{self.uid}.slice/user@{self.uid}.service/rougeinstall.slice/mg1-install.service"
        listed = [u.get("name") for u in self.state().get("units", [])]
        rc, froze = run("cat", f"{there}/cgroup.freeze")
        self.check("install-not-paused", froze == "0" and "mg1-install.service" not in listed, f"freeze {froze}, listed {listed}")
        self.user("stop", "mg1-install.service")
        self.check("frozen-not-ended", self.of(hog, "cgroup.freeze") == "1" and "populated 1" in self.of(hog, "cgroup.events"),
                   self.of(hog, "cgroup.events"))
        # Nothing has been tried yet when the desktop first hears of a pause.
        with open(f"{DIR}/{USER}/first") as f:
            first_told = json.load(f)
        self.check("enough-at-first", first_told.get("enough") is True, str(first_told))
        self.check("says-pausing", "pausing apps" in journal(since), journal(since)[-300:])
        # The loop goes before what takes the memory, and no other thread does
        # (60-rouge-pausing.conf).
        pid = run("systemctl", "show", "-P", "MainPID", "rouge-memory")[1].strip()
        policies = {}
        for t in os.listdir(f"/proc/{pid}/task"):
            try:
                policies[t] = os.sched_getscheduler(int(t)) & 0xff
            except ProcessLookupError:
                pass  # it ended since the folder was read
        first = (policies.pop(pid, None) == os.SCHED_FIFO and os.sched_getparam(int(pid)).sched_priority == 1
                 and all(p == os.SCHED_OTHER for p in policies.values()))
        self.check("loop-first-in-line", first and len(policies) > 0, f"main {pid}, the others {policies}")
        # The paused unit does not keep the person's manager from answering.
        t = time.monotonic()
        rc, out = self.user("show", "-P", "ActiveState", hog, timeout=10)
        self.check("manager-answers", rc == 0 and out == "active" and time.monotonic() - t < 5, f"{out} in {time.monotonic() - t:.1f} s")
        # A paused app's memory is pushed to the compressed swap: pausing
        # alone frees nothing. Where that ends: either there is 1 GiB to have,
        # or it comes to give nothing more while short, and the desktop is
        # told. How long it takes is the machine's; which of the two, the
        # load's.
        settled = self.wait(lambda: meminfo("MemAvailable") >= 1024 or self.state().get("enough") is False, 90)
        # Judged there, against what was available when the pause was first
        # told of. With nothing pushed out the two figures are about the same:
        # the app is frozen and takes and gives nothing. (What the kernel
        # swapped out on its own before the pause counts as swapped here too,
        # so that figure alone says nothing.)
        now, began = meminfo("MemAvailable"), first_told["available"]
        swapped = int(self.of(hog, "memory.swap.current") or 0) >> 20
        self.check("pushed-out", settled and swapped >= 100 and now - began >= 200,
                   f"swapped {swapped} MiB, resident {int(self.of(hog, 'memory.current') or 0) >> 20} MiB, "
                   f"available {began} MiB at the pause and {now} MiB now, {self.state()}")
        self.check("enough-in-the-end", settled and self.paused_with(hog),
                   f"available {now} MiB, enough: {self.state().get('enough')}")
        # A paused group cannot be renamed by its owner, so its path holds.
        rc, out = run("setpriv", f"--reuid={self.uid}", f"--regid={self.uid}", "--clear-groups", "python3", "-I", "-c",
                      "import os,sys; os.rename(*sys.argv[1:])", self.group(hog), self.group(hog) + ".away")
        self.check("rename-refused", rc != 0 and "PermissionError" in out and os.path.isdir(self.group(hog)), out[-200:])
        image = f"/var/lib/rouge/homes/{USER}.home"
        t = time.monotonic()
        rc, out = run("cryptsetup", "open", "--test-passphrase", "--key-file=-", image, input=PASSWORD, timeout=60)
        took = time.monotonic() - t
        self.check("password-check", rc == 0 and took < 5, f"rc {rc} in {took:.1f} s on {image} {out[-200:]}")
        time.sleep(3)
        self.check("still-paused", self.of(hog, "cgroup.freeze") == "1" and self.paused_with(hog), str(self.state()))

        self.part("end one, go on")
        got = self.paused_with(hog) or {"id": 0, "bytes": 0}
        before = meminfo("MemAvailable") + meminfo("SwapFree")
        said = self.order("End", {"id": got["id"]})
        gone = self.wait(lambda: "populated 1" not in self.of(hog, "cgroup.events"), 30)
        after = self.wait(lambda: meminfo("MemAvailable") + meminfo("SwapFree") - before > got["bytes"] // 2**20 // 4
                          and meminfo("MemAvailable") + meminfo("SwapFree"), 30)
        self.check("end-gives-memory-back", said == {"parameters": {}} and gone and after,
                   f"{said}; {got['bytes'] // 2**20} MiB ended, free {before} to {meminfo('MemAvailable') + meminfo('SwapFree')} MiB")
        said = self.order("Resume")
        thawed = self.wait(lambda: not self.frozen() and self.state().get("paused") is False, 20)
        self.check("go-on-thaws", thawed and self.of(fine[0], "cgroup.freeze") == "0" and self.thawed(fine[0]),
                   f"{said} {self.frozen()} {self.state()}")

        # While the guard is away nothing may still be filling the machine:
        # each hog is ended while paused, and what stays paused is Fine0.
        self.part("the service is killed while paused")
        run("systemctl", "restart", "rouge-memory")
        hog = self.app("Hog2", LOAD, "fill", "100000", "--rate", "500", "--seed", "9")
        self.check("paused-again", self.wait(lambda: self.paused_with(hog), 90), str(self.state()))
        self.end(hog)
        away = "/run/systemd/system/rouge-memory.service.d"
        os.makedirs(away, exist_ok=True)
        with open(f"{away}/90-mg1.conf", "w") as f:
            # RestartMaxDelaySec=infinity: systemd makes a RestartSec= over the
            # unit's longest wait as short as that (5 s for 300, measured).
            f.write("[Service]\nRestartSec=300\nRestartMaxDelaySec=infinity\n")
        run("systemctl", "daemon-reload")
        self.hold(True)
        held = self.frozen() and "frozen 1" in self.of(fine[0], "cgroup.events")
        since = int(time.time())
        run("systemctl", "kill", "--signal=SIGKILL", "--kill-whom=main", "rouge-memory")
        thawed = self.wait(lambda: not self.frozen(), 30)
        self.check("killed-then-thawed", held and thawed and self.thawed(fine[0]) and "thawing" in journal(since),
                   f"{self.frozen()} {journal(since)[-300:]}")
        os.unlink(f"{away}/90-mg1.conf")
        run("systemctl", "daemon-reload")
        run("systemctl", "restart", "rouge-memory")
        self.hold(False)

        # The rule of who is asked: the desktop goes and does not come back.
        self.part("the desktop goes while paused")
        hog = self.app("Hog6", LOAD, "fill", "100000", "--rate", "500", "--seed", "17")
        self.wait(lambda: self.paused_with(hog), 90)
        self.end(hog)
        since = int(time.time())
        self.hold(True)
        time.sleep(3)
        held = "frozen 1" in self.of(fine[0], "cgroup.events")
        went = self.wait(lambda: not self.frozen(), 20)
        self.check("desktop-gone-lets-go", held and went and self.thawed(fine[0])
                   and "nobody is there to be asked" in journal(since), f"{held} {self.frozen()} {journal(since)[-300:]}")
        self.hold(False)

        self.part("the service is stopped while paused")
        self.wait(lambda: self.state().get("paused") is False, 20)
        hog = self.app("Hog3", LOAD, "fill", "100000", "--rate", "500", "--seed", "11")
        self.wait(lambda: self.paused_with(hog), 90)
        self.end(hog)
        self.hold(True)
        held = self.frozen() and "frozen 1" in self.of(fine[0], "cgroup.events")
        run("systemctl", "stop", "rouge-memory", "rouge-memory.socket", "rouge-memory-accounts.socket")
        self.check("stopped-leaves-nothing-frozen", held and not self.frozen() and self.thawed(fine[0]),
                   f"{self.frozen()}")
        run("systemctl", "start", "rouge-memory")
        self.hold(False)

        self.part("a stop of the manager and the guard at once, as at a shut-down")
        with open(f"{DIR}/term.sh", "w") as f:
            f.write("trap 'echo TERM >>/tmp/mg1-term.log; exit 0' TERM\nwhile :; do sleep 1 & wait $!; done\n")
        os.chmod(f"{DIR}/term.sh", 0o644)
        term = self.app("Term", "/bin/sh", f"{DIR}/term.sh")
        hog = self.app("Hog5", LOAD, "fill", "100000", "--rate", "500", "--seed", "15")
        paused = self.wait(lambda: self.paused_with(term), 90)
        # At a shut-down the two are stopped at once: the order is what makes
        # the guard's thaw come first, and not a matter of which is quicker.
        later = run("systemctl", "show", "-P", "After", "rouge-memory.service")[1].split()
        session = run("systemctl", "show", "-P", "Before", f"rouge-session@{USER}.service")[1].split()
        self.check("guard-stops-first", f"user@{self.uid}.service" in later and "rouge-memory.service" in session,
                   f"the guard after {later}; the session before {session}")
        began = time.monotonic()
        rc, out = run("systemctl", "stop", f"user@{self.uid}.service", "rouge-memory.service", timeout=90)
        took = time.monotonic() - began
        try:
            with open("/tmp/mg1-term.log") as f:
                said = f.read().split()
        except OSError:
            said = []
        self.check("shut-down-app-sees-term", paused and rc == 0 and took < 20 and said == ["TERM"],
                   f"paused {bool(paused)}, rc {rc} in {took:.1f} s, the app said {said} {out[-200:]}")
        run("systemctl", "start", f"user@{self.uid}.service", "rouge-memory.service")
        self.wait(lambda: self.user("is-active", "app.slice")[0] == 0, 30)

        self.part("another person's apps are paused, and this person's programs try to end that")
        self.another_persons_pause()

        self.part("a system app of ours without a window")
        # What the parts before left running goes, so that the fill is its own.
        self.stop(fine[0], term)
        self.wait(lambda: self.state().get("paused") is False, 20)
        self.a_system_app_without_a_window()

        self.part("a sign-out while paused")
        hog = self.app("Hog4", LOAD, "fill", "100000", "--rate", "500", "--seed", "13")
        self.check("paused-before-sign-out", self.wait(lambda: self.paused_with(hog), 90), str(self.state()))
        print("the guard's memory:", run("sh", "-c", "grep -E '^(Vm(RSS|Lck)|Threads)' /proc/$(systemctl show -P MainPID rouge-memory)/status")[1])
        since = int(time.time())
        t = time.monotonic()
        rc, out = run("rouge-accounts", "signout", USER, timeout=60)
        took = time.monotonic() - t
        self.check("sign-out", rc == 0 and took < 10, f"rc {rc} in {took:.1f} s {out[-200:]}")
        # The journal is written behind the answer.
        arrived = f"uid {self.uid} is signing out"
        self.wait(lambda: arrived in journal(since), 10)
        said = run("journalctl", "-b", "-o", "cat", "-u", "rouge-accounts.service", "--since", f"@{since}", "--no-pager")[1]
        heard = journal(since)
        self.check("sign-out-told-the-guard", arrived in heard and "memory guard was not told" not in said,
                   f"{heard[-300:]} {said[-200:]}")
        self.check("nothing-left", run("pgrep", "-u", str(self.uid))[0] == 1, run("ps", "-u", str(self.uid), "-o", "comm=")[1])
        self.part("the end")
        print("journal of the guard:\n" + journal(0)[-3000:])


def main():
    if sys.argv[1:2] == ["pausing"]:
        rc, out = pausing(sys.argv[2] == "on")
        sys.exit(f"{rc}: {out}" if rc else 0)
    if sys.argv[1:2] == ["leader"]:
        leader(sys.argv[2])
    if sys.argv[1:2] == ["tries"]:
        tries(int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), sys.argv[5])
        return
    if sys.argv[1:2] == ["flood"]:
        flood(sys.argv[2])
    t = Test()
    try:
        t.test()
    except Exception as e:
        import traceback
        traceback.print_exc()
        t.check("no-exception", False, repr(e))
    print(json.dumps(t.checks))


if __name__ == "__main__":
    main()
