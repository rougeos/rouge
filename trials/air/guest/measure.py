"""What an app costs and says: its memory, its processes, its lines in the journal, its crashes."""
import json
import os
import re
import time

from session import run


def cgroups(app):
    out = []
    for unit in app.units():
        rc, path = app.person.systemctl("show", "-p", "ControlGroup", "--value", unit)
        if rc == 0 and path.startswith("/"):
            out.append("/sys/fs/cgroup" + path)
    return out


def processes(app):
    pids = []
    for root in cgroups(app):
        for at, _, files in os.walk(root):
            if "cgroup.procs" in files:
                try:
                    with open(f"{at}/cgroup.procs") as f:
                        pids += f.read().split()
                except OSError:
                    pass
    return pids


def memory(app):
    """MiB: the units' own count (cgroup) and the processes' proportional share."""
    current = pss = 0
    for root in cgroups(app):
        try:
            with open(f"{root}/memory.current") as f:
                current += int(f.read())
        except OSError:
            pass
    for pid in processes(app):
        try:
            with open(f"/proc/{pid}/smaps_rollup") as f:
                pss += int(re.search(r"^Pss:\s+(\d+)", f.read(), re.M)[1]) * 1024
        except (OSError, TypeError):
            pass
    return {"cgroup_mib": round(current / 2**20), "pss_mib": round(pss / 2**20), "processes": len(processes(app))}


def gpu(app):
    """The render nodes its processes have open."""
    seen = set()
    for pid in processes(app):
        try:
            for fd in os.listdir(f"/proc/{pid}/fd"):
                to = os.readlink(f"/proc/{pid}/fd/{fd}")
                if to.startswith("/dev/dri/"):
                    seen.add(to)
        except OSError:
            pass
    return sorted(seen)


def journal(*match, since):
    p = run("journalctl", "-b", "-o", "json", "--no-pager", f"--since=@{int(since)}", *match, timeout=60)
    out = []
    for line in p.stdout.split("\n"):
        try:
            e = json.loads(line)
        except ValueError:
            continue
        msg = e.get("MESSAGE")
        out.append((int(e.get("PRIORITY", 6)), str(e.get("_SYSTEMD_USER_UNIT") or e.get("SYSLOG_IDENTIFIER") or ""),
                    msg if isinstance(msg, str) else "(binary)"))
    return out


def app_lines(app, since):
    """The app's own lines of the test account's journal: (warnings and worse, crash lines)."""
    mine = [(p, u, m) for p, u, m in journal(f"_UID={app.person.uid}", since=since)
            if app.id in u or app.id in m]
    crash = re.compile(r"panic|segfault|segmentation fault|dumped core|Bus error|SIGSEGV|SIGBUS|SIGABRT|unhandled (alignment|fault)", re.I)
    kernel = [m for _, _, m in journal("-k", since=since) if re.search(r"segfault|unhandled|Bus error|Internal error|Oops", m)]
    return [m for p, _, m in mine if p <= 4], [m for _, _, m in mine if crash.search(m)] + kernel


def failed_units(app):
    out = []
    for unit in app.units():
        rc, said = app.person.systemctl("show", "-p", "Result", "--value", unit)
        if rc == 0 and said not in ("success", ""):
            out.append(f"{unit}: {said}")
    return out


def now():
    return time.time() - 1
