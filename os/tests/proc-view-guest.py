#!/usr/bin/python3
"""G28's part in the guest (task T1983): what a program of one signed-in person
can read about another's, and about the system's services, and what the
programs that look at other people's still do when /proc is set to show each
one their own. Two people are signed in as in G27 (two-people-guest.py).

Run as root: `proc-view-guest.py COMMAND [ARGS]`.

    start           each person gets a program of their own that waits
    list            what g27a's program can read; `seen NAME` for each thing
    services        which running services share the system's /proc
    pass N          one round of what each reader is for, with /proc as
                    ROUNDS[N] says; `got NAME: VALUE` for each
    look UID, call SOCKET METHOD, pkcheck, crash
                    (as a person) parts of `list` and `pass`

Nothing here judges a round: the values are recorded, side by side.
"""

import glob
import importlib.util
import json
import os
import pwd
import signal
import socket
import subprocess
import sys
import time

RUN = "/run/g27"
ME = f"{RUN}/proc-view-guest.py"

spec = importlib.util.spec_from_file_location("two_people", f"{RUN}/two-people-guest.py")
p = importlib.util.module_from_spec(spec)
spec.loader.exec_module(p)
g, A, B, sh, out, managed = p.g, p.A, p.B, p.sh, p.out, p.managed

LOGIN = "org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager"
NM = "org.freedesktop.NetworkManager"
SLEPT = "/run/g28-slept"
# The services that are restarted at the start of every round.
RESTARTED = ["polkit", "systemd-logind", "rtkit-daemon", "rouge-memory"]
# What /proc is remounted with in each round; GID stands for rtkit's group. The
# last is the first again, so that what a round changes can be told from what a
# later sign-in does anyway.
ROUNDS = ["", "hidepid=invisible", "hidepid=invisible,gid=GID", "hidepid=off"]
SYS_PTRACE = 1 << 19


# --- as a person ---

def readable(path):
    """Whether the file gives at least one byte to whoever runs this."""
    try:
        fd = os.open(path, os.O_RDONLY | os.O_NONBLOCK)
    except OSError:
        return False
    try:
        return bool(os.read(fd, 64))
    except OSError:
        return False
    finally:
        os.close(fd)


def listable(path):
    try:
        os.listdir(path)
        return True
    except OSError:
        return False


def entries(pid):
    """The names directly in /proc/PID that whoever runs this can read: a file
    that gives bytes, a link that can be followed, a folder that can be listed
    (with a slash)."""
    base = f"/proc/{pid}"
    try:
        names = os.listdir(base)
    except OSError:
        return set()
    found = set()
    for name in names:
        path = f"{base}/{name}"
        if os.path.islink(path):
            try:
                os.readlink(path)
                found.add(name)
            except OSError:
                pass
        elif os.path.isdir(path):
            if listable(path):
                found.add(f"{name}/")
                if name == "ns":
                    for link in os.listdir(path):
                        try:
                            os.readlink(f"{path}/{link}")
                            found.add(f"ns/{link}")
                        except OSError:
                            pass
                if name == "attr":
                    found.update(f"attr/{x}" for x in os.listdir(path) if readable(f"{path}/{x}"))
        elif readable(path):
            found.add(name)
    return found


def owner(pid):
    try:
        with open(f"/proc/{pid}/status") as f:
            return int(next(x for x in f if x.startswith("Uid:")).split()[1])
    except (OSError, StopIteration, ValueError):
        return None


def look(uid):
    """One JSON line of what this program can read."""
    uid = int(uid)
    mine = os.getuid()
    seen = set()
    pids = [int(x) for x in os.listdir("/proc") if x.isdigit()]
    by = {"other": [], "system": []}
    for pid in pids:
        o = owner(pid)
        if o == uid:
            by["other"].append(pid)
        elif o is not None and o != mine and o < 1000:
            by["system"].append(pid)
    for kind, group in by.items():
        if group:
            seen.add(f"proc {kind}: listed")
        for pid in group:
            seen.update(f"proc {kind}: {n}" for n in entries(pid))
    # The control groups of the other person's slice.
    top = f"/sys/fs/cgroup/user.slice/user-{uid}.slice"
    for folder, _, files in os.walk(top):
        seen.add("cgroup other: listed")
        for name in ("cgroup.procs", "memory.current", "cpu.stat"):
            if name in files and readable(f"{folder}/{name}"):
                seen.add(f"cgroup other: {name}")
    for label, path in (("run folder", f"/run/user/{uid}"), ("home", f"/home/{pwd.getpwuid(uid).pw_name}")):
        if listable(path):
            seen.add(f"{label} other: listed")
    for path in glob.glob("/run/systemd/sessions/*"):
        try:
            with open(path) as f:
                if f"\nUID={uid}\n" in f.read():
                    seen.add("logind file other: session")
        except OSError:
            pass
    if readable(f"/run/systemd/users/{uid}"):
        seen.add("logind file other: user")
    try:
        with open("/proc/net/unix") as f:
            if f"/run/user/{uid}/" in f.read():
                seen.add("socket paths other: listed")
    except OSError:
        pass
    return pids, by, seen


def look_line(uid):
    pids, by, seen = look(uid)
    print("LOOK " + json.dumps({"all": len(pids), "other": len(by["other"]), "system": len(by["system"]),
                                "seen": sorted(seen)}))


def call(path, method):
    """One varlink call with no parameters; prints the reply's start."""
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(20)
    try:
        s.connect(path)
        s.sendall(json.dumps({"method": method, "parameters": {}}).encode() + b"\0")
        told = b""
        while b"\0" not in told:
            data = s.recv(65536)
            if not data:
                break
            told += data
        reply = json.loads(told.split(b"\0")[0] or b"{}")
        print(reply.get("error") or ("answered" if reply else "closed"))
    except (OSError, ValueError) as e:
        print(f"{type(e).__name__}: {e}")


def pkcheck():
    os.execvp("pkcheck", ["pkcheck", "--action-id", "org.freedesktop.RealtimeKit1.acquire-real-time",
                          "--process", str(os.getpid())])


def crash():
    signal.signal(signal.SIGSEGV, signal.SIG_DFL)
    os.kill(os.getpid(), signal.SIGSEGV)


# --- as root ---

def uid(user):
    return pwd.getpwnam(user).pw_uid


def as_person(user, cmd):
    """CMD under the person's service manager: its status and first words."""
    try:
        rc, o = managed(user, cmd)
    except subprocess.TimeoutExpired:
        return "no answer in time"
    return f"rc={rc} {' '.join(o.split())[:160]}"


def waiter(user):
    u = uid(user)
    rc, o = sh(f"systemd-run -M {user}@ --user --quiet --collect --unit=app-g28-waiter@{u}.service "
               f"--slice=app.slice -- /usr/bin/sleep 3600 2>&1")
    print(f"fact waiter of {user}: rc={rc} {o[-200:]}")


def start():
    for user in (A, B):
        waiter(user)
    time.sleep(3)


def listing():
    u = uid(B)
    rc, o = managed(A, f"/usr/bin/python3 -I {ME} look {u}")
    line = next((x for x in o.splitlines() if x.startswith("LOOK ")), None)
    if line is None:
        print(f"check the listing ran: False rc={rc} {o[-300:]}")
        return
    got = json.loads(line[5:])
    print(f"fact processes g27a sees: all {got['all']}, of g27b {got['other']}, of system users {got['system']}")
    seen = set(got["seen"])
    # What is asked of a service, not read from a file.
    ok = lambda cmd: managed(A, cmd)
    rc, o = ok(f"/usr/bin/busctl call org.freedesktop.systemd1 /org/freedesktop/systemd1 "
               f"org.freedesktop.systemd1.Manager GetUnitProcesses s user-{u}.slice")
    if rc == 0 and "sleep 3600" in o:
        seen.add("system manager other: processes with their command lines")
    rc, o = ok(f"/usr/bin/loginctl list-users --no-legend")
    if rc == 0 and B in o:
        seen.add("logind other: listed")
    rc, o = ok(f"/usr/bin/journalctl -q -n 5 --no-pager _UID={u}")
    if rc == 0 and o.strip():
        seen.add("journal other: lines")
    rc, o = ok("/usr/bin/busctl --system list --no-legend")
    if rc == 0 and any(len(x.split()) > 3 and B in x.split()[1:5] for x in o.splitlines()):
        seen.add("system bus other: connections with their process")
    for item in sorted(seen):
        print(f"seen {item}")
    print(f"check the listing ran: {got['all'] > 0 and any(x.startswith('proc system:') for x in seen)}")


def status_of(pid):
    with open(f"/proc/{pid}/status") as f:
        return dict(x.rstrip("\n").split(":\t", 1) for x in f if ":\t" in x)


def services():
    """Each running service's main process: its user, whether its /proc is the
    system's, whether it has CAP_SYS_PTRACE, and its groups."""
    system = os.stat("/proc/1/").st_dev
    units = out("systemctl list-units --type=service --state=running --no-legend --plain | awk '{print $1}'").split()
    for unit in units:
        pid = out(f"systemctl show -P MainPID {unit}")
        try:
            st = status_of(int(pid))
            shared = os.stat(f"/proc/{pid}/root/proc/1/").st_dev == system
            ptrace = bool(int(st["CapEff"], 16) & SYS_PTRACE)
        except (OSError, KeyError, ValueError) as e:
            print(f"fact service {unit}: {type(e).__name__}")
            continue
        print(f"fact service {unit}: user {st['Uid'].split()[0]}, "
              f"{'system /proc' if shared else 'own /proc'}, ptrace {'yes' if ptrace else 'no'}, "
              f"groups {st.get('Groups', '').strip() or '-'}")


def got(name, value):
    print(f"got {name} = {' '.join(str(value).split())[:200]}", flush=True)


def realtime_threads(user):
    n = 0
    for pid in [int(x) for x in os.listdir("/proc") if x.isdigit()]:
        try:
            with open(f"/proc/{pid}/comm") as f:
                name = f.read().strip()
            if owner(pid) != uid(user) or name not in ("pipewire", "pipewire-pulse", "wireplumber"):
                continue
            for tid in os.listdir(f"/proc/{pid}/task"):
                n += os.sched_getscheduler(int(tid)) & ~os.SCHED_RESET_ON_FORK in (os.SCHED_FIFO, os.SCHED_RR)
        except OSError:
            pass
    return n


def front_of(user):
    p.sign_in_screen()
    return p.sign_in(user) and g.wait(lambda: p.session(user).get("Active") == "yes", 15)


def crashes():
    return len([x for x in out("coredumpctl list --no-legend --no-pager 2>/dev/null").splitlines() if x.strip()])


def narrowed():
    """The running services whose /proc, as their main process has it mounted,
    hides other people's processes."""
    found = []
    for unit in out("systemctl list-units --type=service --state=running --no-legend --plain | awk '{print $1}'").split():
        pid = out(f"systemctl show -P MainPID {unit}")
        try:
            with open(f"/proc/{pid}/mounts") as f:
                options = [x.split()[3] for x in f if x.split()[2] == "proc"]
        except (OSError, IndexError):
            continue
        if any("hidepid=invisible" in x for x in options):
            found.append(unit.removesuffix(".service"))
    return " ".join(found)


def service_manager(user, when):
    """What a person's service manager and bus are a while after a sign-in."""
    u = uid(user)
    time.sleep(8)
    got(f"{when}, manager", out(f"systemctl is-active user@{u}.service user-runtime-dir@{u}.service"))
    got(f"{when}, bus socket", os.path.exists(f"/run/user/{u}/bus"))
    got(f"{when}, a program started by the manager", as_person(user, "/usr/bin/true"))
    said = out(f"journalctl -b -o cat --no-pager _SYSTEMD_UNIT=user@{u}.service + UNIT=user@{u}.service "
               f"+ UNIT=user-runtime-dir@{u}.service | grep -a -i -E 'fail|denied|not permitted|no such|error|stop' | tail -5")
    for i, line in enumerate(said.splitlines()):
        got(f"{when}, manager's journal {i}", line)


def a_round(n):
    n = int(n)
    since = out("date +%s")
    options = ROUNDS[n].replace("GID", str(pwd.getpwnam("rtkit").pw_gid))
    if options:
        rc, o = sh(f"mount -o remount,{options} /proc 2>&1")
        got("remount", f"rc={rc} {o}")
    got("options of /proc", out("awk '$2 == \"/proc\" {print $4}' /proc/mounts"))
    for unit in RESTARTED:
        rc, o = sh(f"systemctl restart {unit}.service 2>&1")
        got(f"restart of {unit}", f"rc={rc} {out('systemctl is-active ' + unit)} {o[-100:]}")
    got("front: B comes forward", front_of(B))
    got("services whose own view of /proc is narrowed", narrowed() or "none")

    # Sound asks for priority.
    sh(f"systemctl -M {B}@ --user restart pipewire.service pipewire-pulse.service wireplumber.service 2>&1")
    g.wait(lambda: realtime_threads(B) >= 8, 30)
    time.sleep(5)
    got("priority: real-time threads of the sound programs", realtime_threads(B))

    rc, o = managed(A, f"/usr/bin/python3 -I {ME} look {uid(B)}")
    line = next((x for x in o.splitlines() if x.startswith("LOOK ")), None)
    if line:
        d = json.loads(line[5:])
        got("processes A sees: all, B's, system users'", f"{d['all']} {d['other']} {d['system']}")
    else:
        got("processes A sees: all, B's, system users'", f"rc={rc} {o[-160:]}")

    for user, where in ((B, "in front"), (A, "behind")):
        for method in ("CanSuspend", "CanReboot", "CanPowerOff"):
            got(f"polkit, {where}, {method}", as_person(user, f"/usr/bin/busctl call {LOGIN} {method}"))
        got(f"polkit, {where}, pkcheck of its own process", as_person(user, f"/usr/bin/python3 -I {ME} pkcheck"))
        got(f"logind, {where}, its own session", as_person(user, f"/usr/bin/busctl call {LOGIN} GetSession s auto"))
        got(f"logind, {where}, its own user", as_person(user, f"/usr/bin/busctl call {LOGIN} GetUserByPID u 0"))
        got(f"answers, {where}, Read", as_person(
            user, f"/usr/bin/python3 -I {ME} call /run/rouge-answers/answers com.rougeos.Answers.Read"))
        got(f"network service, {where}, ListSaved", as_person(
            user, f"/usr/bin/python3 -I {ME} call /run/rouge-network/socket com.rougeos.Network.ListSaved"))
        got(f"NetworkManager, {where}, GetPermissions", as_person(
            user, f"/usr/bin/busctl call {NM} /org/freedesktop/NetworkManager {NM} GetPermissions"))

    # A crash of a program of a person's.
    before = crashes()
    got("crash: the program", as_person(B, f"/usr/bin/python3 -I {ME} crash"))
    g.wait(lambda: crashes() > before, 45)
    got("crash: written down", crashes() > before)
    got("crash: what is told of it", out(
        "journalctl -b -q -o json MESSAGE_ID=fc2e22bc6ee647b6b90729ab34a250b1 --no-pager | tail -1 | "
        "python3 -I -c 'import json,sys; d=json.loads(sys.stdin.read() or \"{}\"); "
        "print([k for k in (\"COREDUMP_CMDLINE\",\"COREDUMP_EXE\",\"COREDUMP_CGROUP\",\"COREDUMP_OWNER_UID\","
        "\"COREDUMP_SESSION\",\"COREDUMP_FILENAME\") if d.get(k)])'"))
    got("crash: its owner lists it", as_person(B, "/usr/bin/coredumpctl -q list --no-legend --no-pager"))

    # A sign-out, a sleep with one person signed in, a sign-in.
    rc, o = sh(f"rouge-accounts signout {A} 2>&1")
    got("sign-out of A", f"rc={rc} stopped={g.wait(lambda: not p.running(A), 30)} {o[-100:]}")
    g.drop_in("systemd-suspend.service", "g28", f"[Service]\nExecStart=\nExecStart=/usr/bin/touch {SLEPT}\n")
    sh(f"rm -f {SLEPT}")
    said = as_person(B, f"/usr/bin/busctl call {LOGIN} Suspend b false")
    got("sleep call by B alone", f"{said} reached the sleep unit: {g.wait(lambda: os.path.exists(SLEPT), 20)}")
    got("sign-in of A", front_of(A))
    got("session of A after its sign-in", p.session(A))
    service_manager(A, "after the sign-in of A")
    waiter(A)

    for unit in [*RESTARTED, "rouge-answers", "rouge-network", "NetworkManager", "rouge-accounts"]:
        said = out(f"journalctl -b --since=@{since} -u {unit} -o cat --no-pager | "
                   "grep -a -i -E 'fail|denied|not permitted|no such|refus|unable|error' | head -4")
        for line in said.splitlines():
            got(f"journal of {unit}", line)


if __name__ == "__main__":
    command = {"start": start, "list": listing, "services": services, "pass": a_round, "look": look_line, "call": call,
               "pkcheck": pkcheck, "crash": crash}
    command[sys.argv[1]](*sys.argv[2:])
    # The test takes a phase for run only with this line.
    if sys.argv[1] in ("start", "list", "services", "pass"):
        print(f"end {sys.argv[1]}", flush=True)
