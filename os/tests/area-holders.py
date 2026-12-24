#!/usr/bin/env python3
"""Who holds the machine area (T897), for the tests that close it on a running
system (MS1, MS2). Run in the guest as root: area-holders.py [FOLDER].

One line for each program that keeps the area in use: its name, its unit, how
many files it has open there, and how many mounts of the area it has that do
not go when the area is unmounted. systemd gives a service with a private view
of the files such a mount for its StateDirectory. A service whose view only
follows the system's is no holder, and is named in the last line. No path is
printed."""
import collections
import os
import sys

AREA = sys.argv[1] if len(sys.argv) > 1 else "/var/lib/rouge/area"


def mounts(pid):
    """Each mount a process sees: its number, device, place and tags."""
    for line in open(f"/proc/{pid}/mountinfo"):
        f = line.split()
        yield f[0], f[2], f[4], f[6:f.index("-")]


def holds(pid, device, view):
    """The open files and own mounts a process has in the area, and whether
    it has a copy that follows the system's."""
    ours = {n: (place, tags) for n, dev, place, tags in mounts(pid) if dev == device}
    files = 0
    for fd in os.listdir(f"/proc/{pid}/fdinfo"):
        try:
            info = open(f"/proc/{pid}/fdinfo/{fd}").read()
        except OSError:
            continue
        files += any(l.split()[1] in ours for l in info.splitlines() if l.startswith("mnt_id:"))
    for link in ("cwd", "root", "exe"):
        try:
            files += (os.readlink(f"/proc/{pid}/{link}") + "/").startswith(AREA + "/")
        except OSError:
            pass
    files += sum(f" {AREA}/" in l for l in open(f"/proc/{pid}/maps"))
    if os.readlink(f"/proc/{pid}/ns/mnt") == view:
        return files, 0, False
    own = sum(place != AREA or not any(t.startswith("master:") for t in tags) for place, tags in ours.values())
    return files, own, bool(ours) and not own


device = next((dev for _, dev, place, _ in mounts("self") if place == AREA), None)
if device is None:
    sys.exit("holders: the area is not mounted")
view = os.readlink("/proc/self/ns/mnt")
found, follow = collections.Counter(), set()
for pid in filter(str.isdigit, os.listdir("/proc")):
    try:
        name = open(f"/proc/{pid}/comm").read().strip()
        unit = os.path.basename(open(f"/proc/{pid}/cgroup").read().strip().splitlines()[-1])
        files, own, follows = holds(pid, device, view)
    except OSError:  # it ended meanwhile
        continue
    if files or own:
        found[f"{name} ({unit}): {files} open files, {own} mounts of its own"] += 1
    elif follows:
        follow.add(name)
for line, n in sorted(found.items()):
    print(f"holder {line}" + (f", {n} processes" if n > 1 else ""))
if not found:
    print("holder none")
print(f"only following: {' '.join(sorted(follow)) or 'none'}")
