#!/usr/bin/env python3
"""Test G22 (task T1692), inside a booted image, as root: our services run with
the locks that their unit files ask for. What `systemctl show` says a unit
asks for is compared with what its main process has (/proc/PID/mountinfo,
status and ns/, and paths followed through /proc/PID/root). System services,
and one signed-in person's user services; ours are the units named `rouge-*`.
The two that hold the saved networks' passwords (T897) are looked at with
them. It reads and changes nothing.

    unit-locks-guest.py [--user NAME] [--all] [--unit UNIT]...

A difference means that the main process could write what its unit says it
cannot: a writable mount that the process's user cannot enter, or an empty
folder that it cannot write, is told apart. Any difference is red, but for
ProtectSystem:/run of the units in --not-yet's file (os/tools/run-not-yet),
and a line of it that is no longer needed is red too. The output names units
and locks only; what was found goes to a file that stays in the machine, and
--detail prints it (never in CI, whose logs are public). The last line is a
JSON object {"checks": ..., "seen": ...}; --unit looks at those units alone,
for a trial, and does not judge the count.

What is compared, and no more (NOT_COMPARED says what is not): mounts, the
net, IPC, process number and user namespaces, no-new-privileges, the
capability sets, and whether there is a system call filter at all.

The main process stands for the service: a process the unit starts with `+`,
or one that changes its own view afterwards, is not told apart.
"""
import argparse
import errno
import json
import os
import pwd
import re
import stat
import subprocess
import sys
from collections import namedtuple

NOT_COMPARED = (
    "DeviceAllow=/DevicePolicy= and IPAddressDeny= (programs in the kernel, not readable per process)",
    "the content of SystemCallFilter=, RestrictAddressFamilies=, RestrictNamespaces=, MemoryDenyWriteExecute=, "
    "RestrictRealtime=, LockPersonality= and SystemCallArchitectures= (a process shows that it has a filter, not its rules)",
    "ProtectProc=, ProcSubset=, ProtectHostname=, KeyringMode=",
    "services with no main process, and processes other than the main one",
)

OURS = "rouge-"
# Not ours, but root's, on the network, and given the saved networks' passwords.
TOO = ("NetworkManager.service", "wpa_supplicant.service")
DETAIL_FILE = "/run/unit-locks-detail"
# Capabilities with which a process may get past what a folder's mode says.
PAST_MODES = ("cap_chown cap_dac_override cap_dac_read_search cap_fowner cap_setgid cap_setuid cap_sys_admin")

CAPS = ("chown dac_override dac_read_search fowner fsetid kill setgid setuid setpcap linux_immutable "
        "net_bind_service net_broadcast net_admin net_raw ipc_lock ipc_owner sys_module sys_rawio sys_chroot "
        "sys_ptrace sys_pacct sys_admin sys_boot sys_nice sys_resource sys_time sys_tty_config mknod lease "
        "audit_write audit_control setfcap mac_override mac_admin syslog wake_alarm block_suspend audit_read "
        "perfmon bpf checkpoint_restore").split()

PROPERTIES = ("Id MainPID ControlGroup ProtectSystem ProtectHome PrivateTmp PrivateTmpEx PrivateDevices ProtectKernelTunables "
              "ProtectKernelModules ProtectKernelLogs ProtectClock ProtectControlGroups ProtectControlGroupsEx "
              "PrivateNetwork PrivateIPC PrivatePIDs PrivateUsers PrivateUsersEx NoNewPrivileges "
              "CapabilityBoundingSet AmbientCapabilities SystemCallFilter SystemCallArchitectures "
              "RestrictAddressFamilies RestrictRealtime RestrictSUIDSGID LockPersonality MemoryDenyWriteExecute "
              "ReadOnlyPaths ReadWritePaths InaccessiblePaths BindPaths BindReadOnlyPaths TemporaryFileSystem "
              "RuntimeDirectory").split()

Mount = namedtuple("Mount", "id parent dev root point options fstype super")


def unescape(text):
    return re.sub(r"\\([0-7]{3})", lambda m: chr(int(m.group(1), 8)), text)


def parse_mountinfo(text):
    mounts = []
    for line in text.splitlines():
        left, sep, right = line.partition(" - ")
        a, b = left.split(), right.split()
        if not sep or len(a) < 6 or len(b) < 3:
            continue
        mounts.append(Mount(int(a[0]), int(a[1]), a[2], unescape(a[3]), unescape(a[4]), a[5].split(","),
                            b[0], b[2].split(",")))
    return mounts


class ChangedRoot(ValueError):
    pass


class Table:
    """A process's mounts, and which of them is seen at a path: the walk goes
    down from the root and takes the topmost at every step, so that a mount
    laid over another hides it and all that is below it."""

    def __init__(self, mounts):
        self.mounts = mounts
        ids = {m.id for m in mounts}
        self.children = {}
        for m in mounts:
            if m.parent in ids and m.parent != m.id:
                self.children.setdefault(m.parent, []).append(m)
        roots = [m for m in mounts if m.point == "/" and (m.parent not in ids or m.parent == m.id)]
        if not roots:
            # The table holds what is under the process's root folder, and
            # that folder is no mount's: it was changed.
            raise ChangedRoot()
        self.root = roots[-1]

    def _top(self, mount, point):
        while True:
            over = [c for c in self.children.get(mount.id, []) if c.point == point]
            if not over:
                return mount
            mount = over[-1]

    def at(self, path):
        cur, point = self._top(self.root, "/"), ""
        for part in [p for p in path.split("/") if p]:
            point += "/" + part
            below = [c for c in self.children.get(cur.id, []) if c.point == point]
            if below:
                cur = self._top(below[-1], point)
        return cur

    def below(self, path):
        """The paths under `path` at which another mount is seen."""
        prefix = path.rstrip("/") + "/"
        points = sorted({m.point for m in self.mounts if m.point.startswith(prefix)})
        return [p for p in points if self.at(p).point == p]


def read_only(mount):
    return "ro" in mount.options or "ro" in mount.super


def inaccessible(mount):
    return "/inaccessible/" in mount.root


def within(path, parent):
    return path == parent or path.startswith(parent.rstrip("/") + "/")


def resolve(root, path):
    """`path` as the process with the root folder `root` reaches it, links
    followed inside it; None when it is not there."""
    done, parts, links = "", [p for p in path.split("/") if p], 0
    while parts:
        part = parts.pop(0)
        if part == ".":
            continue
        if part == "..":
            done = done.rpartition("/")[0]
            continue
        here = f"{done}/{part}"
        try:
            st = os.lstat(root + here)
        except OSError as e:
            if e.errno in (errno.ENOENT, errno.ENOTDIR):
                return None
            # Not readable (a folder closed to us): the path as written.
            return "/".join([here] + parts)
        if stat.S_ISLNK(st.st_mode):
            links += 1
            if links > 40:
                return None
            target = os.readlink(root + here)
            if target.startswith("/"):
                done = ""
            parts = [p for p in target.split("/") if p] + parts
            continue
        done = here
    return done or "/"


def parse_status(text):
    fields = dict(line.split(":", 1) for line in text.splitlines() if ":" in line)
    return {k: v.strip() for k, v in fields.items()}


def cap_mask(names):
    mask = 0
    for name in names.lower().split():
        short = name.removeprefix("cap_")
        if short in CAPS:
            mask |= 1 << CAPS.index(short)
        elif short.isdigit():
            mask |= 1 << int(short)
    return mask


def cap_names(mask):
    return " ".join(CAPS[i] if i < len(CAPS) else str(i) for i in range(mask.bit_length()) if mask >> i & 1)


def paths_of(value):
    """The entries of a list of paths, as (path, optional)."""
    out = []
    for word in value.split():
        bare = word.lstrip("-+")
        out.append((bare, "-" in word[:len(word) - len(bare)]))
    return out


def destinations(value):
    """The destinations of BindPaths= and the like: source:destination:options."""
    out = []
    for word, _ in paths_of(value):
        bits = word.split(":")
        out.append(bits[1] if len(bits) > 1 and bits[1] else bits[0])
    return out


class Process:
    """What the check reads of one process."""

    def __init__(self, table, status, namespaces, resolve_path, barred=lambda path: False):
        self.table, self.status, self.ns, self.resolve = table, status, namespaces, resolve_path
        # Whether the process could write nothing at or under a path.
        self.barred = barred


def mapped(uid_map, uid):
    """Whether a user namespace's uid_map holds the outside number `uid`."""
    return any(int(b) <= uid < int(b) + int(n) for _, b, n in (line.split() for line in uid_map.splitlines()))


def barred(status, folder, entries, acl, first_namespace, uid_map):
    """Whether a process of this status could write nothing at or under a
    folder (`folder` its stat): it cannot enter it, or it is empty and it
    cannot write it. Its owner could change the mode, so is never barred."""
    if not stat.S_ISDIR(folder.st_mode) or acl:
        return False
    ids = status.get("Uid", "").split(), status.get("Gid", "").split()
    if len(ids[0]) < 2 or len(ids[1]) < 2:
        return False
    uid, gids = int(ids[0][1]), {int(g) for g in [ids[1][1], *status.get("Groups", "").split()]}
    if uid == folder.st_uid:
        return False
    caps = int(status.get("CapEff", "0"), 16) | int(status.get("CapPrm", "0"), 16)
    # In a namespace of its own they count only over owners that it holds.
    if caps & cap_mask(PAST_MODES) and (first_namespace or mapped(uid_map, folder.st_uid)):
        return False
    bits = (folder.st_mode >> 3 if folder.st_gid in gids else folder.st_mode) & 7
    return not bits & 1 or (not bits & 2 and entries == [])


def barred_at(root, path, status, first_namespace, uid_map):
    try:
        folder = os.lstat(root + path)
        if not stat.S_ISDIR(folder.st_mode):
            return False
        try:
            acl = "system.posix_acl_access" in os.listxattr(root + path, follow_symlinks=False)
        except OSError:
            acl = False
        return barred(status, folder, os.listdir(root + path), acl, first_namespace, uid_map)
    except OSError:
        return False


def read_process(pid):
    proc = f"/proc/{pid}"
    with open(f"{proc}/mountinfo") as f:
        table = Table(parse_mountinfo(f.read()))
    with open(f"{proc}/status") as f:
        status = parse_status(f.read())
    ns = {}
    for kind in ("net", "ipc", "pid", "user", "cgroup"):
        ns[kind] = os.readlink(f"{proc}/ns/{kind}")
    with open(f"{proc}/uid_map") as f:
        uid_map = f.read()
    first = ns["user"] == os.readlink("/proc/1/ns/user")
    return Process(table, status, ns, lambda path: resolve(f"{proc}/root", path),
                   lambda path: barred_at(f"{proc}/root", path, status, first, uid_map))


def compare(unit, process, base, system, runtime="/run"):
    """(number of locks compared, {lock: what was found instead}). `base` is
    the manager of the units: PID 1, or the person's `systemd --user`."""
    table, status = process.table, process.status
    compared, found = set(), {}
    get = lambda key: unit.get(key, "")
    # "~" is an empty list of what is refused: nothing was asked.
    on = lambda key: get(key) not in ("", "no", "~")

    def differ(lock, text=None):
        compared.add(lock)
        if text is not None:
            found.setdefault(lock, []).append(text)

    # Paths the unit itself keeps writable, or lays its own mount on.
    writable = [p for p, _ in paths_of(get("ReadWritePaths"))] + destinations(get("BindPaths"))
    writable += [word.split(":")[0] for word, _ in paths_of(get("TemporaryFileSystem"))
                 if "ro" not in word.partition(":")[2].split(",")]
    # systemd keeps these writable itself; `runtime` is what %t is.
    writable += [f"{runtime}/{name.split(':')[0]}" for name in get("RuntimeDirectory").split()]
    writable = [r for r in (process.resolve(p) or p for p in writable)]
    open_by_unit = lambda path: any(within(path, w) for w in writable)

    def closed(lock, path, submounts=False, keep=()):
        """`path` (and what is mounted under it) is read-only or inaccessible."""
        real = process.resolve(path)
        if real is None:
            return
        for point in [real] + (table.below(real) if submounts else []):
            # systemd leaves a unit its own memory.pressure to write.
            own_pressure = get("ControlGroup") and point == f"/sys/fs/cgroup{get('ControlGroup')}/memory.pressure"
            if own_pressure or open_by_unit(point) or any(within(point, k) for k in keep):
                continue
            mount = table.at(point)
            differ(lock, None if read_only(mount) or inaccessible(mount) or process.barred(point)
                   else f"{point} is writable")

    def gone(lock, path):
        real = process.resolve(path)
        if real is not None:
            differ(lock, None if inaccessible(table.at(real)) else f"{path} is not made inaccessible")

    def own(lock, path):
        """The mount at `path` is not the manager's."""
        real = process.resolve(path)
        theirs = base.resolve(path)
        if real is None or theirs is None:
            return
        a, b = table.at(real), base.table.at(theirs)
        differ(lock, f"{path} is the manager's own" if (a.dev, a.root) == (b.dev, b.root) else None)

    def apart(lock, kind):
        differ(lock, f"the {kind} namespace is the manager's" if process.ns[kind] == base.ns[kind] else None)

    def without(lock, names):
        extra = int(status.get("CapBnd", "0"), 16) & cap_mask(names)
        differ(lock, f"the bounding set keeps {cap_names(extra)}" if extra else None)

    system_level = get("ProtectSystem")
    if system_level in ("yes", "full", "strict"):
        probes = {"yes": ["/usr"], "full": ["/usr", "/etc"], "strict": ["/", "/usr", "/etc", "/var", "/run"]}
        for path in probes[system_level]:
            closed(f"ProtectSystem:{path}", path)
    home = get("ProtectHome")
    for path in ("/home", "/root", "/run/user") if home not in ("", "no") else ():
        real = process.resolve(path)
        if real is None or open_by_unit(real):
            continue
        mount = table.at(real)
        if home == "yes" and not inaccessible(mount):
            differ("ProtectHome", f"{path} is not made inaccessible")
        elif home == "tmpfs" and not (mount.fstype == "tmpfs" and read_only(mount)):
            differ("ProtectHome", f"{path} is not an empty read-only tmpfs")
        else:
            differ("ProtectHome", None if read_only(mount) else f"{path} is writable")
    if on("PrivateTmp"):
        for path in ("/tmp", "/var/tmp"):
            own("PrivateTmp", path)
    if on("PrivateDevices"):
        own("PrivateDevices", "/dev")
        if system:
            without("PrivateDevices", "cap_mknod cap_sys_rawio")
    if on("ProtectKernelTunables"):
        closed("ProtectKernelTunables:/proc/sys", "/proc/sys")
        closed("ProtectKernelTunables:/sys", "/sys", submounts=True, keep=("/sys/fs/cgroup", "/sys/fs/selinux"))
        closed("ProtectKernelTunables:/proc/sysrq-trigger", "/proc/sysrq-trigger")
    if on("ProtectKernelModules"):
        gone("ProtectKernelModules", "/usr/lib/modules")
        if system:
            without("ProtectKernelModules", "cap_sys_module")
    if on("ProtectKernelLogs"):
        gone("ProtectKernelLogs", "/proc/kmsg")
        gone("ProtectKernelLogs", "/dev/kmsg")
        if system:
            without("ProtectKernelLogs", "cap_syslog")
    if on("ProtectClock") and system:
        without("ProtectClock", "cap_sys_time cap_wake_alarm")
    groups = get("ProtectControlGroupsEx") or get("ProtectControlGroups")
    if groups in ("yes", "strict"):
        closed("ProtectControlGroups", "/sys/fs/cgroup")
    if groups in ("private", "strict"):
        apart("ProtectControlGroups", "cgroup")
    for key, kind in (("PrivateNetwork", "net"), ("PrivateIPC", "ipc"), ("PrivatePIDs", "pid")):
        if on(key):
            apart(key, kind)
    if (get("PrivateUsersEx") or get("PrivateUsers")) not in ("", "no"):
        apart("PrivateUsers", "user")
    if get("NoNewPrivileges") == "yes":
        differ("NoNewPrivileges", None if status.get("NoNewPrivs") == "1" else "NoNewPrivs is not set")
    if "CapabilityBoundingSet" in unit:
        asked = cap_mask(get("CapabilityBoundingSet"))
        for name in ("CapBnd", "CapPrm", "CapEff"):
            # A person's manager may give a unit a user namespace of its own,
            # where the permitted and effective sets are that namespace's.
            if not system and name != "CapBnd":
                continue
            extra = int(status.get(name, "0"), 16) & ~asked
            differ("CapabilityBoundingSet", f"{name} has {cap_names(extra)}" if extra else None)
        extra = int(status.get("CapAmb", "0"), 16) & ~cap_mask(get("AmbientCapabilities"))
        differ("AmbientCapabilities", f"CapAmb has {cap_names(extra)}" if extra else None)
    filtered = [k for k in ("SystemCallFilter", "SystemCallArchitectures", "RestrictAddressFamilies",
                            "RestrictRealtime", "RestrictSUIDSGID", "LockPersonality", "MemoryDenyWriteExecute")
                if on(k)]
    if filtered:
        differ("SystemCallFilter", None if status.get("Seccomp") == "2" else f"no filter, though {filtered[0]}= is set")

    # With ProtectSystem=strict the people's runtime folders are ProtectHome='s
    # to close (systemd.exec), so without it they are not judged here.
    people = ("/run/user",) if system_level == "strict" and home in ("", "no") else ()
    for path, _ in paths_of(get("ReadOnlyPaths")):
        closed(f"ReadOnlyPaths:{path}", path, submounts=True, keep=people)
    for path in destinations(get("BindReadOnlyPaths")):
        closed(f"BindReadOnlyPaths:{path}", path, submounts=True)
    for path, _ in paths_of(get("InaccessiblePaths")):
        gone(f"InaccessiblePaths:{path}", path)
    for path, _ in paths_of(get("ReadWritePaths")):
        real, theirs = process.resolve(path), base.resolve(path)
        # What the manager cannot write either is not the unit's lock.
        if real is None or theirs is None or read_only(base.table.at(theirs)):
            continue
        differ(f"ReadWritePaths:{path}", f"{path} is read-only" if read_only(table.at(real)) else None)

    return len(compared), {lock: "; ".join(dict.fromkeys(texts)) for lock, texts in found.items()}


def parse_show(text):
    units = []
    for block in text.split("\n\n"):
        unit = dict(line.split("=", 1) for line in block.splitlines() if "=" in line)
        if unit:
            units.append(unit)
    return units


def enough(running, looked):
    """Whether what was looked at is near what runs: nine in ten, and some."""
    return looked > 0 and looked * 10 >= running * 9


def services_with_processes(top):
    """The services that have a process, read from the control groups and not
    from the manager's own list, which is what the check looks through."""
    names = set()
    for folder, folders, _ in os.walk(top):
        name = os.path.basename(folder)
        if name.endswith(".service") and folder != top:
            for inner, _, files in os.walk(folder):
                try:
                    if "cgroup.procs" in files and open(f"{inner}/cgroup.procs").read().strip():
                        names.add(name)
                        break
                except OSError:
                    pass
            folders.clear()
    return names


def chosen(names, only, every):
    """The services to look at: those named, or ours and TOO, or every one."""
    if only:
        return [n for n in names if n in only]
    return [n for n in names if every or n.startswith(OURS) or n in TOO]


def judge(found, looked, not_yet):
    """(the differences that count, the units of not_yet that no longer need
    to be there). Both are keyed by (scope, unit, lock)."""
    lock = "ProtectSystem:/run"
    new = {k: v for k, v in found.items() if not (k[1] in not_yet and k[2] == lock)}
    stale = sorted({(scope, name) for scope, name in looked if name in not_yet and (scope, name, lock) not in found})
    return new, stale


def read_names(path):
    with open(path) as f:
        return {line.strip() for line in f if line.strip() and not line.startswith("#")}


def run(command):
    return subprocess.run(command, capture_output=True, text=True, timeout=60, check=True).stdout


def look(scope, systemctl, manager_pid, only, every, runtime):
    """({unit: (compared, found)}, {unit: why not looked at})."""
    listed = run(systemctl + ["list-units", "--type=service", "--state=running", "--no-legend", "--plain"])
    names = chosen([line.split()[0] for line in listed.splitlines() if line.split()], only, every)
    if not names:
        return {}, {}
    base = read_process(manager_pid)
    looked, not_looked = {}, {}
    for unit in parse_show(run(systemctl + ["show", "-p", ",".join(PROPERTIES), "--"] + names)):
        name, pid = unit.get("Id", "?"), unit.get("MainPID", "0")
        if pid in ("", "0"):
            not_looked[name] = "no main process"
            continue
        try:
            process = read_process(pid)
            looked[name] = compare(unit, process, base, scope == "system", runtime)
        except ChangedRoot:
            not_looked[name] = "it changed its root folder, so its mounts cannot be compared"
        except (OSError, ValueError) as e:
            not_looked[name] = f"{type(e).__name__}: {e}"
    return looked, not_looked


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--user")
    ap.add_argument("--all", action="store_true", help="every service")
    ap.add_argument("--unit", action="append", default=[])
    ap.add_argument("--not-yet", help="os/tools/run-not-yet")
    ap.add_argument("--detail", action="store_true", help="print what was found; never in a public log")
    a = ap.parse_args()

    scopes = [("system", ["systemctl"], 1, "/sys/fs/cgroup", "/run")]
    if a.user:
        who = pwd.getpwnam(a.user)
        uid, gid = who.pw_uid, who.pw_gid
        systemctl = ["setpriv", f"--reuid={uid}", f"--regid={gid}", "--init-groups", "--", "env", "-i",
                     "PATH=/usr/bin:/bin", f"XDG_RUNTIME_DIR=/run/user/{uid}", "systemctl", "--user"]
        manager = run(["systemctl", "show", "-P", "MainPID", f"user@{uid}.service"]).strip()
        if manager in ("", "0"):
            sys.exit(f"{a.user} has no user manager: not signed in?")
        scopes.append(("user", systemctl, int(manager),
                       f"/sys/fs/cgroup/user.slice/user-{uid}.slice/user@{uid}.service", f"/run/user/{uid}"))

    not_yet = read_names(a.not_yet) if a.not_yet else set()
    checks, found, seen, looked_at = {}, {}, {}, set()
    for scope, systemctl, manager, top, runtime in scopes:
        looked, not_looked = look(scope, systemctl, manager, a.unit, a.all, runtime)
        running = set(chosen(services_with_processes(top), a.unit, a.all))
        if scope == "system":
            # A person's manager, and all under it, is the user scope's.
            running = {n for n in running if not n.startswith("user@")}
            looked = {n: v for n, v in looked.items() if not n.startswith("user@")}
        compared = sum(n for n, _ in looked.values())
        # Of those with a process, so that both numbers count the same ones.
        counted = len(running & set(looked))
        print(f"{scope}: looked at {counted} of {len(running)} services with a process, {compared} locks compared")
        for name, why in sorted(not_looked.items()):
            print(f"{scope}: not looked at: {name}: {why if a.detail else why.split(':')[0]}")
        for name in sorted(running - set(looked) - set(not_looked)) if not a.unit else ():
            print(f"{scope}: not looked at: {name}: has a process, not listed as running")
        for name, (_, differences) in sorted(looked.items()):
            looked_at.add((scope, name))
            for lock, text in differences.items():
                found[(scope, name, lock)] = text
        if not a.unit:
            checks[f"{scope} services: nine in ten of those with a process were looked at, and some lock compared"] = (
                enough(len(running), counted) and compared > 0)
        seen[scope] = {"looked at": counted, "with a process": len(running), "locks compared": compared,
                       "names": sorted(looked)}

    found, stale = judge(found, looked_at, not_yet)
    with open(os.open(DETAIL_FILE, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "w") as f:
        for key, text in sorted(found.items()):
            f.write(f"{' '.join(key)}: {text}\n")
    for key, text in sorted(found.items()):
        print(f"DIFFERS: {' '.join(key)}" + (f": {text}" if a.detail else ""))
    for scope, name in stale:
        print(f"NO LONGER NEEDED in os/tools/run-not-yet: {name}")
    for text in NOT_COMPARED:
        print(f"not compared: {text}")
    checks["no difference"] = not found
    checks["no line of the not-yet list that is no longer needed"] = not stale
    seen["differences"] = [" ".join(k) for k in sorted(found)]
    seen["no longer needed"] = [name for _, name in stale]
    print(json.dumps({"checks": checks, "seen": seen}))
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
