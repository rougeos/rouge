#!/usr/bin/env python3
"""Trial only (not for landing): the threads of Podman's service after a container with a network of its own."""
import importlib.machinery
import importlib.util
import os
import pwd
import sys
import time

sys.path.insert(0, "/run/g35")
loader = importlib.machinery.SourceFileLoader("g", "/run/g35/person-net-guest.py")
g = importlib.util.module_from_spec(importlib.util.spec_from_loader("g", loader))
loader.exec_module(g)

root = f"{g.RUN}/root"
for d in ("usr", "proc", "sys", "dev", "tmp", "run", "etc", "var"):
    os.makedirs(f"{root}/{d}", exist_ok=True)
for d in ("bin", "sbin", "lib", "lib64"):
    if not os.path.lexists(f"{root}/{d}"):
        os.symlink(f"usr/{d}", f"{root}/{d}")
u = pwd.getpwnam(g.A)
for folder, names, files in os.walk(root):
    for path in [folder, *(f"{folder}/{n}" for n in [*names, *files])]:
        os.chown(path, u.pw_uid, u.pw_gid, follow_symlinks=False)
box = f"-v /usr:/usr:ro --rootfs {root} /usr/bin/python3 -I"


def remote(words, timeout=300):
    return g.managed(g.A, f"/usr/bin/podman --remote {words}", timeout)


def main_pid():
    return g.sh(f"{g.person(g.A)} systemctl --user show -P MainPID podman.service")[1]


def look(pid):
    """Each thread that has not the mounts of the process's first: (tid, is it the first, state, wchan)."""
    seen = {}
    try:
        for t in os.listdir(f"/proc/{pid}/task"):
            try:
                seen[t] = os.readlink(f"/proc/{pid}/task/{t}/ns/mnt")
            except OSError:
                pass
    except OSError:
        return None
    usual = max(set(seen.values()), key=list(seen.values()).count) if seen else None
    odd = []
    for t, ns in seen.items():
        if ns != usual:
            try:
                state = open(f"/proc/{pid}/task/{t}/stat").read().rsplit(")", 1)[1].split()[0]
                wchan = open(f"/proc/{pid}/task/{t}/wchan").read()
            except OSError:
                state = wchan = "gone"
            odd.append((t, "first thread" if t == pid else "other", state, wchan))
    return len(seen), odd


remote("network create --ignore g35net")
total = []
for i in range(int(sys.argv[1])):
    # Every other time a new service, as in the row, where few calls came before.
    if i % 2 == 0:
        g.sh(f"{g.person(g.A)} systemctl --user stop podman.service")
    rc, o = remote(f"run -d --name g35box --network g35net {box} -m http.server 8099")
    pid = main_pid()
    readings, t = [], time.monotonic()
    while time.monotonic() - t < 30:
        got = look(pid)
        readings.append((round(time.monotonic() - t, 2), got))
        time.sleep(0.05 if time.monotonic() - t < 2 else 1)
    odd = [(s, r[1]) for s, r in readings if r and r[1]]
    said = f"container {i + 1}: rc={rc} pid={pid} threads={readings[0][1] and readings[0][1][0]} readings={len(readings)} with an odd thread={len(odd)}"
    if odd:
        said += f" first at {odd[0][0]} s {odd[0][1]}; last at {odd[-1][0]} s {odd[-1][1]}"
    print(said, flush=True)
    total.append(odd)
    remote("rm -f -t 0 g35box")
    print(f"  after the container is removed: {look(main_pid())}", flush=True)
