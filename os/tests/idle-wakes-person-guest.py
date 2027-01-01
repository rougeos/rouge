"""The guest half of integrity test IW2 (task T2279): how often our own services wake over a quiet
minute with a person signed in. A wake is a voluntary context switch of any thread of a service's
main process. Each limit has its reason beside it.

    idle-wakes-person-guest.py count       as root: signs a person in, counts, says result lines
    idle-wakes-person-guest.py desktop     as that person: holds the connections the desktop holds
"""
import os
import socket
import subprocess
import sys
import time

USER, PASSWORD = "iw2", "iw2-password"

# name, wakes a minute at most, whether it must run, why it may wake at all
SYSTEM = [
    ("rouge-accounts", 40, True, "two looks every 5 s at the room on the disk: nothing tells of a disk that fills"),
    ("rouge-memory", 90, True, "a look every second while memory is plenty: room can run out before anything stalls"),
    ("rouge-idle-guard", 40, True, "only the login service's signals"),
    ("rouge-network", 12, True, "only its callers and NetworkManager's signals"),
    ("rouge-power", 12, False, "only its sensor and the login service; a virtual machine has no sensor"),
    ("rouge-apps-net@{uid}", 6, False, "waits for pasta to end and for the person's holder"),
    ("rouge-apps-relay@{uid}", 20, False, "only a change of the computer's addresses and links"),
]
PERSON = [
    ("rouge-permissions", 5, True, "waits for its callers; the dialog, the sign and the microphone rule only hold on"),
    ("rouge-person-net", 6, True, "only a name that is asked and a caller that comes or goes"),
    ("rouge-secrets", 10, False, "a sign of life every 15 s, which ends a stuck service"),
    ("rouge-portal", 10, False, "a sign of life every 15 s, which ends a stuck service"),
    ("rouge-portal-notices", 10, False, "a sign of life every 15 s, which ends a stuck service"),
]


def out(*command, **more):
    return subprocess.run(command, capture_output=True, text=True, timeout=120, **more)


def desktop():
    """The microphone rule (Tell), the sign on the screen (Uses) and the dialog (Watch)."""
    at = os.path.join(os.environ["XDG_RUNTIME_DIR"], "rouge-permissions", "questions")

    def call(method, extra=b""):
        s = socket.socket(socket.AF_UNIX)
        s.connect(at)
        s.sendall(b'{"method":"com.rougeos.Permissions.%s","parameters":{},%s}\0' % (method.encode(), extra))
        return s

    held = [call("Tell", b'"oneway":true')]
    # The list is known once the rule has said that it told all, which its first call does.
    time.sleep(1)
    for method in ("Uses", "Watch"):
        s = call(method, b'"more":true')
        s.settimeout(10)
        assert s.recv(4096), f"{method} was told nothing"
        s.settimeout(None)
        held.append(s)
    print("holding", flush=True)
    os.system("touch $XDG_RUNTIME_DIR/iw2-holding")
    while True:
        time.sleep(3600)


def switches(pid):
    """{thread: (its name, voluntary context switches)}"""
    found = {}
    for t in os.listdir(f"/proc/{pid}/task"):
        try:
            with open(f"/proc/{pid}/task/{t}/status") as f:
                fields = dict(line.split(":", 1) for line in f)
        except OSError:
            continue
        found[t] = (fields["Name"].strip(), int(fields["voluntary_ctxt_switches"]))
    return found


def main_pid(unit, person):
    where = ["-M", f"{USER}@", "--user"] if person else []
    pid = out("systemctl", *where, "show", "-P", "MainPID", f"{unit}.service").stdout.strip()
    return int(pid) if pid.isdigit() else 0


def count():
    out("rouge-accounts", "create", USER, "--size", "1G", env=dict(os.environ, NEWPASSWORD=PASSWORD), check=True)
    out("rouge-accounts", "signin", USER, env=dict(os.environ, PASSWORD=PASSWORD), check=True)
    out("systemd-run", "-q", "--collect", "--unit=iw2-session", "-p", f"User={USER}", "-p", "PAMName=rouge-signin",
        "-E", "XDG_SESSION_CLASS=user", "-E", "XDG_SESSION_TYPE=tty", "sleep", "infinity", check=True)
    uid = int(out("id", "-u", USER, check=True).stdout)
    for _ in range(300):
        if out("systemctl", "-M", f"{USER}@", "--user", "is-system-running").stdout.strip() in ("running", "degraded"):
            break
        time.sleep(0.2)
    ran = out("systemd-run", "-q", "-M", f"{USER}@", "--user", "--collect", "--unit=iw2-desktop",
              "python3", "-I", os.path.abspath(__file__), "desktop")
    for _ in range(100):
        if os.path.exists(f"/run/user/{uid}/iw2-holding"):
            break
        time.sleep(0.2)
    else:
        print("desktop:", ran.stderr, out("journalctl", "-b", f"_UID={uid}", "-n", "30", "--no-pager").stdout)
        print("result desktop no")
        return
    print("result desktop yes")
    # First-start work, and the room kept for the disk's bookkeeping, are over.
    time.sleep(90)
    units = [(unit.format(uid=uid), person, most, required, why)
             for person, table in ((False, SYSTEM), (True, PERSON)) for unit, most, required, why in table]
    # To ask for a person's unit opens a session of theirs for a moment, which wakes the account
    # service, the login service's listeners and others: no question is asked while it is counted.
    pids = {unit: main_pid(unit, person) for unit, person, *_ in units}
    time.sleep(15)
    before = {unit: switches(pid) for unit, pid in pids.items() if pid}
    time.sleep(60)
    after = {unit: switches(pid) if os.path.isdir(f"/proc/{pid}") else {} for unit, pid in pids.items() if pid}
    for unit, person, most, required, why in units:
        name = unit.split("@")[0]
        pid, was = pids[unit], before.get(unit)
        if not pid:
            print(f"{unit}: not running")
            if required:
                print(f"result {name} no")
            continue
        if main_pid(unit, person) != pid:
            print(f"{unit}: ended or started again during the minute")
            print(f"result {name} no")
            continue
        threads = [(n, now - was.get(t, (n, 0))[1]) for t, (n, now) in after[unit].items()]
        woke = sum(w for _, w in threads)
        print(f"{unit}: woke {woke} times in 60 s, at most {most} ({why}); threads that woke: "
              + (", ".join(f"{n} {w}" for n, w in threads if w) or "none"))
        print(f"result {name} {'yes' if woke <= most else 'no'}")
    with open("/proc/meminfo") as f:
        print("".join(line for line in f if line.startswith(("MemTotal", "MemAvailable"))), end="")


desktop() if sys.argv[1:] == ["desktop"] else count()
