# In the machine, as root (integrity G3): prints the processes that hold the
# group of the password check's socket and those of the person's session, with
# the screen locked so that the lock program is among them, and the mount
# options of the places the session can write to.
import glob
import grp
import json
import os
import pwd
import socket
import subprocess
import sys
import time

user = pwd.getpwnam(sys.argv[1])
gid = grp.getgrnam("rouge-lock").gr_gid
runtime = f"/run/user/{user.pw_uid}"

control = socket.socket(socket.AF_UNIX)
control.settimeout(10)
control.connect(glob.glob(f"{runtime}/wayland-*.control")[0])
control.sendall(json.dumps({"cmd": "lock"}).encode() + b"\n")
control.makefile().readline()
time.sleep(5)


def read(path):
    try:
        with open(path, "rb") as f:
            return f.read().decode(errors="replace")
    except OSError:
        return ""


for p in sorted(glob.glob("/proc/[0-9]*"), key=lambda p: int(p[6:])):
    status = dict(line.split(":", 1) for line in read(f"{p}/status").splitlines() if ":" in line)
    holds = str(gid) in status.get("Groups", "").split() + status.get("Gid", "").split()
    group = read(f"{p}/cgroup").strip().removeprefix("0::")
    mine = status.get("Uid", "").split()[:1] == [str(user.pw_uid)]
    if holds or (mine and "/session-" in group):
        command = read(f"{p}/cmdline").replace(chr(0), " ")[:160]
        print(f"holds={'yes' if holds else 'no'} pid={p[6:]} cgroup={group} command={command}")

# Every mounted folder, and the usual ones: those the person can write to.
places = [user.pw_dir, "/tmp", "/var/tmp", "/dev/shm", runtime]
places += [line.split()[1] for line in read("/proc/self/mounts").splitlines() if line.split()[1] not in places]
for place in places:
    wrote = subprocess.run(["setpriv", f"--reuid={user.pw_uid}", f"--regid={user.pw_gid}", "--init-groups", "--",
                            "sh", "-c", 'test -d "$1" && test -w "$1"', "sh", place], timeout=20).returncode == 0
    if wrote:
        options = subprocess.run(["findmnt", "-no", "OPTIONS", "-T", place], capture_output=True, text=True).stdout.strip()
        print(f"writable={place} options={options}")
