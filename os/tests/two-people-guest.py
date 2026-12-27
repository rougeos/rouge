#!/usr/bin/env python3
"""G27's part in the guest (task T1940, first piece): a trial of two people signed
in at once, each with a desktop. Nothing of it is a feature: the second session
gets terminal 9 by a drop-in this file writes.

Run as root: `two-people-guest.py COMMAND [ARGS]`. Lines it prints:
`fact NAME: ...` (what happens today) and `check NAME: True|False ...`.
The commands `client`, `player`, `holder`, `compute`, `busy`, `writer`, `drm`
run as one of the two people, and `devices` (virtual security key and game pad
through uhid) as root in a unit of its own.
"""

import ctypes
import glob
import importlib.util
import json
import mmap
import os
import pwd
import select
import shlex
import socket
import struct
import subprocess
import sys
import threading
import time

RUN = "/run/g27"
ME = f"{RUN}/two-people-guest.py"
A, B = "g27a", "g27b"
PASSWORD = "g27-trial-12345"
KEY_NAME, PAD_NAME = "G27 key", "G27 pad"


def sh(cmd, timeout=120, env=None):
    """(status, output); 124 and what came so far for a command that stood."""
    try:
        p = subprocess.run(["bash", "-c", cmd], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=timeout,
                           env=dict(os.environ, **(env or {})))
    except subprocess.TimeoutExpired as e:
        return 124, f"stood for {timeout} s: {(e.stdout or b'').decode(errors='replace')[-400:]}"
    return p.returncode, p.stdout.decode(errors="replace").strip()


def out(cmd, timeout=120):
    try:
        p = subprocess.run(["bash", "-c", cmd], capture_output=True, text=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return f"stood for {timeout} s"
    return p.stdout.strip()


def fact(name, value):
    for line in str(value).splitlines() or [""]:
        print(f"fact {name}: {line[:400]}", flush=True)


def check(name, ok, detail=""):
    print(f"check {name}: {bool(ok)} {' | '.join(str(detail).splitlines())[-400:]}", flush=True)


def wait(cond, limit):
    t = time.monotonic()
    while time.monotonic() - t < limit:
        if cond():
            return True
        time.sleep(0.1)
    return cond()


def uid(user):
    return pwd.getpwnam(user).pw_uid


def as_user(user):
    u = pwd.getpwnam(user)
    return (f"setpriv --reuid={u.pw_uid} --regid={u.pw_gid} --init-groups -- env -i PATH=/usr/bin:/bin "
            f"HOME=/home/{user} XDG_RUNTIME_DIR=/run/user/{u.pw_uid} "
            f"DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{u.pw_uid}/bus")


def managed(user, cmd, unit=None, wait_=True, timeout=120):
    """CMD as a unit of the person's service manager: what an app of theirs gets."""
    name = f"--unit={unit} " if unit else ""
    mode = "--wait --pipe --collect " if wait_ else "--collect "
    return sh(f"{as_user(user)} systemd-run --user --quiet {mode}{name}-- {cmd}", timeout=timeout)


def person_dir(user):
    d = f"{RUN}/{user}"
    os.makedirs(d, exist_ok=True)
    os.chown(d, uid(user), pwd.getpwnam(user).pw_gid)
    return d


def start_role(user, role, *args, unit=None):
    person_dir(user)
    unit = unit or f"g27-{role}"
    rc, o = managed(user, f"python3 {ME} {role} {' '.join(args)}", unit=unit, wait_=False)
    if rc:
        fact(f"{user}: {role} did not start", o)


def stop_role(user, unit):
    sh(f"{as_user(user)} systemctl --user stop {unit}.service")


def session_id(user):
    return out(f"loginctl show-user {uid(user)} -p Display --value")


def session_of(user):
    sid = session_id(user)
    if not sid:
        return {}
    return dict(x.split("=", 1) for x in out(
        f"loginctl show-session {sid} -p Id -p VTNr -p Active -p State -p IdleHint -p LockedHint").split() if "=" in x)


def front():
    return out("cat /sys/class/tty/tty0/active")


def control(user, cmd):
    """One request on the control socket of the person's compositor, as them."""
    code = ("import glob,json,os,socket,sys\n"
            "s=socket.socket(socket.AF_UNIX); s.settimeout(10)\n"
            "s.connect(sorted(glob.glob(os.environ['XDG_RUNTIME_DIR']+'/wayland-*.control'))[0])\n"
            "s.sendall((sys.argv[1]+'\\n').encode()); print(s.makefile().readline().strip())")
    rc, o = sh(f"{as_user(user)} python3 -c {shlex.quote(code)} {shlex.quote(json.dumps({'cmd': cmd}))}", timeout=30)
    try:
        return json.loads(o.splitlines()[-1])
    except (ValueError, IndexError):
        return {"failed": o[-300:]}


def lock_stage(user):
    a = control(user, "lock_state")
    return (a.get("lock") or a).get("stage", a) if isinstance(a, dict) else a


# --- what the machine says ------------------------------------------------

def acl(path):
    """Owner, mode and the named users of a file's ACL (as getfacl would)."""
    try:
        st = os.stat(path)
    except OSError as e:
        return f"{path}: {e.strerror}"
    text = f"{st.st_uid}:{st.st_gid} {st.st_mode & 0o777:o}"
    try:
        raw = os.getxattr(path, "system.posix_acl_access")
    except OSError:
        return f"{path}: {text}, no ACL"
    named = []
    for i in range(4, len(raw), 8):
        tag, perm, who = struct.unpack_from("<HHI", raw, i)
        if tag in (2, 8):
            bits = "".join(c if perm & b else "-" for c, b in (("r", 4), ("w", 2), ("x", 1)))
            named.append(f"{'user' if tag == 2 else 'group'}:{who}:{bits}")
    return f"{path}: {text}, ACL {' '.join(named) or 'names nobody'}"


def hidraw_node():
    for p in glob.glob("/sys/class/hidraw/hidraw*"):
        try:
            if f"HID_NAME={KEY_NAME}" in open(f"{p}/device/uevent").read():
                return f"/dev/{os.path.basename(p)}"
        except OSError:
            pass
    return None


def pad_node():
    for p in glob.glob("/sys/class/input/event*"):
        try:
            if open(f"{p}/device/name").read().strip() == PAD_NAME:
                return f"/dev/input/{os.path.basename(p)}"
        except OSError:
            pass
    return None


def nodes():
    found = (sorted(glob.glob("/dev/snd/*C[0-9]*")) + sorted(glob.glob("/dev/dri/card*"))
             + sorted(glob.glob("/dev/dri/renderD*")) + [hidraw_node(), pad_node()]
             + sorted(glob.glob("/dev/input/event*"))[:1] + sorted(glob.glob("/dev/sd[a-z]")))
    return [n for n in found if n]


def holders():
    """Who has a device open: the process, its user and the node."""
    got = set()
    for d in glob.glob("/proc/[0-9]*"):
        try:
            who = os.stat(d).st_uid
            comm = open(f"{d}/comm").read().strip()
            for fd in os.listdir(f"{d}/fd"):
                t = os.readlink(f"{d}/fd/{fd}")
                if t.startswith(("/dev/snd/", "/dev/hidraw", "/dev/input/", "/dev/dri/")):
                    got.add(f"{who} {comm} {t}")
        except OSError:
            pass
    return sorted(got)


def pcm():
    got = []
    for p in sorted(glob.glob("/proc/asound/card*/pcm*/sub0/status")):
        text = open(p).read()
        name = p.split("/")[3] + "/" + p.split("/")[4]
        owner = next((x.split(":")[1].strip() for x in text.splitlines() if x.startswith("owner_pid")), None)
        if not owner:
            got.append(f"{name}: closed")
            continue
        try:
            who = os.stat(f"/proc/{owner}").st_uid
            comm = open(f"/proc/{owner}/comm").read().strip()
        except OSError:
            who, comm = "?", "?"
        state = next((x.split(":")[1].strip() for x in text.splitlines() if x.startswith("state")), "?")
        got.append(f"{name}: {state}, held by uid {who} ({comm})")
    return got


def last_line(path):
    try:
        with open(path, "rb") as f:
            f.seek(max(0, os.path.getsize(path) - 600))
            return f.read().decode(errors="replace").strip().splitlines()[-1]
    except (OSError, IndexError):
        return ""


def snap(label, what="all"):
    """The facts of one moment."""
    print(f"--- {label}", flush=True)
    fact("terminal in front", f"{front()}, login session {out('loginctl show-seat seat0 -p ActiveSession --value')}")
    for user in (A, B):
        s = session_of(user)
        fact(f"{user} (uid {uid(user)}) session", s or "none")
        if s:
            fact(f"{user} lock_state", lock_stage(user))
    if what == "all":
        for n in nodes():
            fact("node", acl(n))
        for x in pcm():
            fact("pcm", x)
        for x in holders():
            fact("open", x)
        for user in (A, B):
            if session_of(user):
                fact(f"{user} sinks", out(f"{as_user(user)} pactl list short sinks; "
                                          f"{as_user(user)} pactl list short sources; "
                                          f"echo sink-inputs: $({as_user(user)} pactl list short sink-inputs)", 40))
        for user in (A, B):
            for name in ("player", "holder", "compute", "client"):
                line = last_line(f"{RUN}/{user}/{name}.log")
                if line:
                    fact(f"{user} {name} now", line)


def rates(seconds):
    """What each running helper did in SECONDS: that it went on, or stood."""
    files = sorted(glob.glob(f"{RUN}/*/*.log")) + glob.glob(f"{RUN}/devices.log")
    def read():
        got = {}
        for f in files:
            try:
                got[f] = json.loads(last_line(f)).get("n", {})
            except (ValueError, AttributeError):
                pass
        return got
    one = read()
    time.sleep(float(seconds))
    two = read()
    for f in files:
        if f in two:
            d = {k: two[f][k] - one.get(f, {}).get(k, 0) for k in two[f] if isinstance(two[f][k], (int, float))}
            fact(f"in {seconds} s, {f[len(RUN) + 1:-4]}", d)


def journal(user, cursor, grep="."):
    return out(f"journalctl -b -t rouge-compositor _UID={uid(user)} --after-cursor='{cursor}' -o short-monotonic --no-pager "
               f"| grep -E '{grep}' | grep -vE 'dev-strip|kit: the window' | cut -c1-300 | tail -30")


def cursor():
    print(out("journalctl -b -n 0 --show-cursor | sed -n 's/^-- cursor: //p'"))


def logs(cur):
    for user in (A, B):
        fact(f"{user} compositor", journal(user, cur))
    fact("system", out(f"journalctl -b --after-cursor='{cur}' -o cat --no-pager -u systemd-logind -u rouge-screen.service "
                       f"-u rouge-screen@{A}.service -u rouge-screen@{B}.service | cut -c1-300 | tail -20"))


# --- the two sessions -----------------------------------------------------

def setup():
    os.makedirs(RUN, exist_ok=True)
    os.chmod(RUN, 0o755)
    for user in (A, B):
        rc, o = sh(f"rouge-accounts create {user} --size 1G", env={"NEWPASSWORD": PASSWORD}, timeout=300)
        check(f"{user} created", rc == 0, "" if rc == 0 else o[-200:])
    for user in (A, B):
        rc, o = sh(f"rouge-accounts signin {user}", env={"PASSWORD": PASSWORD}, timeout=300)
        check(f"{user} signed in, with the other signed in too", rc == 0, o[-200:])
        person_dir(user)
    # The play set's windows would cover the test's own; started by hand for the memory.
    sh("mkdir -p /run/systemd/user && ln -sfn /dev/null /run/systemd/user/rouge-dev-apps.service")
    fact("greeter before any session", out("systemctl is-active rouge-greeter; cat /sys/class/tty/tty0/active"))
    sh("systemctl stop rouge-greeter; systemctl reset-failed rouge-greeter")
    sh("modprobe uhid")
    rc, o = sh(f"systemd-run --quiet --collect --unit=g27-devices python3 {ME} devices")
    check("the virtual key and pad are made", rc == 0 and wait(lambda: hidraw_node() and pad_node(), 20), o)
    rc, o = sh("modprobe vivid")
    fact("a virtual camera (vivid)", "loaded" if rc == 0 else o)
    fact("sound cards", out("cat /proc/asound/cards"))


def drop_in_tty9():
    """The one change the second session needs for this trial."""
    d = f"/run/systemd/system/rouge-session@{B}.service.d"
    os.makedirs(d, exist_ok=True)
    with open(f"{d}/60-g27-tty9.conf", "w") as f:
        f.write("[Unit]\nConflicts=getty@tty9.service\nAfter=getty@tty9.service\n[Service]\nTTYPath=/dev/tty9\n")
    sh("systemctl daemon-reload")


def start(user):
    t = time.monotonic()
    rc, o = sh(f"rouge-session start {user}", timeout=150)
    check(f"{user}'s session starts", rc == 0, o[-300:])
    fact(f"{user} session start", f"{time.monotonic() - t:.1f} s, {session_of(user)}, "
         f"XDG_VTNR in the manager: {out(f'{as_user(user)} systemctl --user show-environment | grep XDG_VTNR')}")


def activate(user, how):
    """The front changes to USER's session."""
    s = session_of(user)
    if how == "chvt":
        rc, o = sh(f"chvt {s.get('VTNr', 0)}", timeout=30)
    else:
        rc, o = sh(f"loginctl activate {s.get('Id', 'none')}", timeout=30)
    fact(f"{how} to {user}", f"rc={rc} {o} front={front()}")


def unlock(user):
    fact(f"{user} lock_state before the unlock", lock_stage(user))
    fact(f"{user} unlock (--start open only)", control(user, "unlock"))


def keys(label, user, other, *codes):
    """Which of the pressed keys (evdev codes) each client has logged."""
    codes = [int(c) for c in codes]
    def pressed(u):
        got = []
        try:
            for line in open(f"{RUN}/{u}/client.log"):
                e = json.loads(line)
                if e.get("event") == "key" and e["state"] == 1:
                    got.append(e["code"])
        except OSError:
            pass
        return got
    wait(lambda: set(codes) <= set(pressed(user)), 10)
    mine, theirs = pressed(user), pressed(other)
    fact(f"{label}: keys logged", f"{user}: {mine}, {other}: {theirs}")
    check(f"{label}: the keys reach {user}'s app", set(codes) <= set(mine), mine)
    check(f"{label}: and never {other}'s app", not set(codes) & set(theirs), theirs)


def focus(user):
    a = control(user, "windows")
    ws = a.get("windows") or []
    fact(f"{user} windows", [{k: w.get(k) for k in ("title", "x", "y", "width", "height", "focused")} for w in ws])
    for w in ws:
        if str(w.get("title")).startswith("g27 "):
            print(f"click {int(w['x'] + w['width'] / 2)} {int(w['y'] + w['height'] / 2)}")


# --- stick -----------------------------------------------------------------

def stick(user, verb, label):
    what = f"/dev/disk/by-label/{label}"
    if not os.path.exists(what):
        wait(lambda: os.path.exists(what), 15)
    rc, o = managed(user, f"udisksctl {verb} -b {what} --no-user-interaction", timeout=60)
    fact(f"{user} {verb} {label} (front: {front()})", f"rc={rc} {o[-250:]}")


def stick_write(user):
    """A program of the person's keeps a file of their stick open and writes."""
    at = out("findmnt -rno TARGET -S /dev/disk/by-label/G27A")
    fact("where the stick is mounted", at)
    start_role(user, "writer", f"{at}/g27.txt", "0.5", unit="g27-stickwriter")


# --- memory and weights -----------------------------------------------------

def cg(user):
    return f"/sys/fs/cgroup/user.slice/user-{uid(user)}.slice"


def read(path):
    try:
        return open(path).read()
    except OSError:
        return ""


def mem(label):
    mb = lambda p: round(int(read(p) or 0) / 1048576)
    for user in (A, B):
        if not os.path.isdir(cg(user)):
            continue
        st = dict(x.split() for x in read(f"{cg(user)}/memory.stat").splitlines())
        fact(f"memory, {label}: {user}", f"slice {mb(cg(user) + '/memory.current')} MiB (anon "
             f"{int(st.get('anon', 0)) >> 20}, file {int(st.get('file', 0)) >> 20}, shmem {int(st.get('shmem', 0)) >> 20}), "
             f"session scopes {sum(mb(p) for p in glob.glob(cg(user) + '/session-*.scope/memory.current'))} MiB, "
             f"user@ service {sum(mb(p) for p in glob.glob(cg(user) + '/user@*.service/memory.current'))} MiB")
    info = dict(x.split(":") for x in read("/proc/meminfo").splitlines())
    fact(f"memory, {label}: MemAvailable", f"{int(info['MemAvailable'].split()[0]) // 1024} MiB of "
         f"{int(info['MemTotal'].split()[0]) // 1024}")


def apps():
    """The first apps of each desktop: the play set's windows, and a Files window."""
    sh("rm -f /run/systemd/user/rouge-dev-apps.service")
    for user in (A, B):
        sh(f"{as_user(user)} systemctl --user daemon-reload")
        rc, o = sh(f"{as_user(user)} systemctl --user start rouge-dev-apps.service", timeout=90)
        fact(f"{user} play set", f"rc={rc} {o[-200:]}")
        rc, o = sh(f"{as_user(user)} gdbus call --session --timeout 30 --dest com.rougeos.Files --object-path "
                   "/com/rougeos/Files --method org.freedesktop.Application.Activate '{}'", timeout=60)
        fact(f"{user} Files window", f"rc={rc} {o[-200:]}")
    time.sleep(25)
    for user in (A, B):
        fact(f"{user} windows with the apps", [w.get("title") for w in control(user, "windows").get("windows") or []])


def usage(user):
    return int(dict(x.split() for x in read(f"{cg(user)}/cpu.stat").splitlines()).get("usage_usec", 0))


def weights(front_user, back_user):
    """Equal load in both slices, without and with a low weight for the one behind."""
    def cpu(label):
        a, b = usage(front_user), usage(back_user)
        time.sleep(10)
        a, b = (usage(front_user) - a) / 1e7, (usage(back_user) - b) / 1e7
        fact(f"cpu, {label}", f"{os.cpu_count()} processors, 8 busy loops a person: front {a:.2f}, behind {b:.2f} processors used")

    for user in (front_user, back_user):
        for i in range(8):
            start_role(user, "busy", unit=f"g27-busy{i}")
    time.sleep(2)
    cpu("weights as they are")
    sh(f"systemctl set-property --runtime user-{uid(back_user)}.slice CPUWeight=20")
    cpu("CPUWeight=20 on the slice behind (100 in front)")
    sh(f"systemctl set-property --runtime user-{uid(back_user)}.slice CPUWeight=100")
    where(back_user)
    rc, o = sh(f"systemctl set-property --runtime user@{uid(back_user)}.service CPUWeight=20")
    cpu(f"CPUWeight=20 on the user@ service behind only (rc={rc})")
    sh(f"systemctl set-property --runtime user@{uid(back_user)}.service CPUWeight=100")
    for user in (front_user, back_user):
        for i in range(8):
            stop_role(user, f"g27-busy{i}")

    fact("disk scheduler", out("grep . /sys/block/{vd,sd,dm-,loop}*/queue/scheduler | head -12"))
    for user in (front_user, back_user):
        for i in range(2):
            start_role(user, "writer", f"/home/{user}/user/g27-io{i}", "0", unit=f"g27-io{i}")
    time.sleep(3)

    def io(label):
        def n(user):
            total = 0
            for i in range(2):
                try:
                    total += json.loads(last_line(f"{RUN}/{user}/writer-g27-io{i}.log"))["n"]["MiB"]
                except (ValueError, KeyError):
                    pass
            return total
        a, b = n(front_user), n(back_user)
        time.sleep(20)
        fact(f"disk, {label}", f"in 20 s, synced writes: front {n(front_user) - a} MiB, behind {n(back_user) - b} MiB")

    for user in (front_user, back_user):
        fact(f"{user} writer", last_line(f"{RUN}/{user}/writer-g27-io0.log"))
    io("weights as they are")
    rc, o = sh(f"systemctl set-property --runtime user-{uid(back_user)}.slice IOWeight=10 && "
               f"cat {cg(back_user)}/io.weight")
    fact("IOWeight=10 on the slice behind", f"rc={rc} io.weight: {o}")
    io("IOWeight=10 behind")
    sh(f"systemctl set-property --runtime user-{uid(back_user)}.slice IOWeight=100")
    for user in (front_user, back_user):
        for i in range(2):
            stop_role(user, f"g27-io{i}")
        sh(f"rm -f /home/{user}/user/g27-io0 /home/{user}/user/g27-io1")


# --- drawing from behind ----------------------------------------------------

def behind_draws(user):
    """A program started now, as USER, whose session is behind."""
    rc, o = managed(user, f"python3 {ME} drm", timeout=60)
    fact(f"{user} behind: the render node", f"rc={rc} {o}")
    rc, o = managed(user, "timeout -s INT 25 /usr/libexec/rouge-test/graphics/rouge-gfx-client egl --color 2ec27e "
                    "--size 280x176 --seconds 6", timeout=60)
    fact(f"{user} behind: an OpenGL ES window client",
         f"rc={rc} " + "\n".join([x for x in o.splitlines() if ("result" in x or "error" in x or "render" in x.lower())][-6:]))


def drm_role():
    import fcntl
    node = sorted(glob.glob("/dev/dri/renderD*"))[0]
    fd = os.open(node, os.O_RDWR)
    version = bytearray(64)
    fcntl.ioctl(fd, 0xC0406400, version)
    print(f"opened {node} for reading and writing, DRM_IOCTL_VERSION {struct.unpack_from('<iii', version)}", end="; ")
    # virtio-gpu's own request for a 2D picture, what it gives without 3D.
    create = bytearray(struct.pack("<14I", 2, 2, 2, 64, 64, 1, 1, 0, 0, 0, 0, 0, 64 * 64 * 4, 256))
    try:
        fcntl.ioctl(fd, 0xC0386444, create)
        print(f"a 64x64 picture made on the card: handle {struct.unpack_from('<14I', create)[10]}")
    except OSError as e:
        print(f"a picture on the card: {e.strerror}")


# --- what the readers of the design asked (several-people.md) ------------------

def lock(user):
    control(user, "lock")
    wait(lambda: lock_stage(user) == "locked", 10)
    fact(f"{user} lock_state", lock_stage(user))


def opens(label):
    """A new open of each device, by a program started now as each person."""
    for user in (A, B):
        if session_of(user):
            rc, o = managed(user, f"python3 {ME} try-nodes", timeout=60)
            fact(f"{label}: a new open by {user} (front: {front()})", o)


def try_nodes():
    paths = ([hidraw_node(), pad_node()] + sorted(glob.glob("/dev/snd/controlC*")) + sorted(glob.glob("/dev/snd/pcmC*"))
             + sorted(glob.glob("/dev/dri/renderD*")) + sorted(glob.glob("/dev/dri/card*")))
    got = []
    for p in paths:
        if not p:
            continue
        mode = os.O_RDONLY if p.startswith("/dev/input") or p.endswith("c") else os.O_RDWR
        try:
            os.close(os.open(p, mode | os.O_NONBLOCK))
            got.append(f"{p}: yes")
        except OSError as e:
            got.append(f"{p}: {e.strerror}")
    print("; ".join(got))


def playback_holder():
    """The uid that holds the card's playback, or None."""
    for line in pcm():
        if line.split(":")[0].endswith("p") and "held by uid" in line:
            return int(line.split("held by uid ")[1].split()[0])
    return None


def let_go(user, limit):
    """Seconds until USER's processes no longer hold the playback, or None."""
    t = time.monotonic()
    while time.monotonic() - t < limit:
        if playback_holder() != uid(user):
            return round(time.monotonic() - t, 2)
        time.sleep(0.05)
    return None


def takes(user, limit):
    """Seconds until USER's processes hold the playback, or None."""
    t = time.monotonic()
    while time.monotonic() - t < limit:
        if playback_holder() == uid(user):
            return round(time.monotonic() - t, 2)
        time.sleep(0.05)
    return None


def change(how, one, two, limit=20):
    """ONE is in front; TWO comes: when ONE's server lets go of the playback and
    when TWO's takes it. Both players run."""
    sh(f"loginctl activate {session_id(two)}")
    t = time.monotonic()
    gone = took = None
    while time.monotonic() - t < limit and (gone is None or took is None):
        h = playback_holder()
        if gone is None and h != uid(one):
            gone = round(time.monotonic() - t, 2)
        if took is None and h == uid(two):
            took = round(time.monotonic() - t, 2)
        time.sleep(0.05)
    fact(f"sound ({how}): {one}'s server lets go within {limit} s", f"yes, after {gone} s" if gone is not None else "no")
    fact(f"sound ({how}): {two}'s server has the card within {limit} s",
         f"yes, after {took} s" if took is not None else "no")
    return gone


def sounds(label):
    fact(f"{label}: pcm", pcm())
    for user in (A, B):
        fact(f"{label}: {user}", out(f"{as_user(user)} pactl list short cards; {as_user(user)} pactl list short sinks", 40))
        fact(f"{label}: {user} sound server's words", out(
            f"journalctl -b _UID={uid(user)} -o cat --no-pager -u user@{uid(user)}.service "
            "| grep -iE 'alsa|acp|spa|profile|wireplumber' | tail -6 | cut -c1-200"))


def release(how):
    """A plays in front with B's player running behind, then the front changes."""
    units = "pipewire.service pipewire-pulse.service wireplumber.service"
    sh(f"loginctl activate {session_id(A)}")
    took = takes(A, 20)
    fact(f"sound ({how}): {A} in front, their server has the card", f"yes, after {took} s" if took is not None else "no, within 20 s")
    if took is None:
        sounds(f"sound ({how}), {A} in front without the card")
    time.sleep(3)
    if how == "stopped":
        sh(f"{as_user(A)} systemctl --user kill -s STOP {units}")
    gone = change(how, A, B)
    sounds(f"sound ({how}), {B} in front")
    if how == "stopped":
        sh(f"{as_user(A)} systemctl --user kill -s CONT {units}")
        took = let_go(A, 10)
        fact("sound (stopped): after SIGCONT", f"not held by {A} after {took} s" if took is not None else "still held after 10 s")
    elif gone is None:
        # What would tell it: the two orders of its own interface.
        for name, cmd, undo in (
                ("suspend-sink", "for s in $(pactl list short sinks | cut -f2); do pactl suspend-sink $s 1; done",
                 "for s in $(pactl list short sinks | cut -f2); do pactl suspend-sink $s 0; done"),
                ("the card's profile off", "for c in $(pactl list short cards | cut -f2); do pactl set-card-profile $c off; done",
                 "for c in $(pactl list short cards | cut -f2); do pactl set-card-profile $c output:analog-stereo+input:analog-stereo; done")):
            rc, o = sh(f"{as_user(A)} sh -c {shlex.quote(cmd)}", timeout=30)
            got = let_go(A, 10)
            fact(f"sound: told ({name}), lets go", f"rc={rc} {o[-150:]} " +
                 (f"yes, after {got} s" if got is not None else "no, within 10 s"))
            time.sleep(3)
            fact(f"sound: told ({name}), playback then held by", pcm())
            sh(f"{as_user(A)} sh -c {shlex.quote(undo)}", timeout=30)


def unit_pid(user, unit):
    return out(f"{as_user(user)} systemctl --user show -P MainPID {unit}")


def environ(pid, name):
    try:
        for e in open(f"/proc/{pid}/environ", "rb").read().split(b"\0"):
            if e.startswith(name.encode() + b"="):
                return e.split(b"=", 1)[1].decode()
    except OSError:
        return "gone"
    return "unset"


def abrt(user):
    """USER's compositor ends by SIGABRT while their session is behind."""
    def now():
        pids = {"service manager": out(f"systemctl show -P MainPID user@{uid(user)}.service"),
                **{u: unit_pid(user, u) for u in ("pipewire.service", "wireplumber.service", "g27-holder.service",
                                                   "g27-compute.service", "g27-player.service")}}
        return pids
    before, sid = now(), session_id(user)
    pid = out(f"systemctl show -P MainPID rouge-session@{user}.service")
    fact("abrt: before", f"session {sid}, front {front()}, {before}")
    os.kill(int(pid), 6)
    wait(lambda: out(f"systemctl show -P MainPID rouge-session@{user}.service") not in (pid, "0")
         and out(f"systemctl is-active rouge-session@{user}.service") == "active", 60)
    time.sleep(5)
    after = now()
    fact("abrt: after", f"session {session_id(user)}, front {front()}, {after}")
    for name in before:
        fact(f"abrt: {name} stays", "yes" if before[name] == after[name] and before[name] not in ("", "0") else "no")
        fact(f"abrt: {name} XDG_SESSION_ID in its environment", environ(after[name], "XDG_SESSION_ID"))
    fact("abrt: the manager's XDG_SESSION_ID now",
         out(f"{as_user(user)} systemctl --user show-environment | grep ^XDG_SESSION_ID"))


def freeze(user):
    """USER's apps paused: what memory it gives back."""
    group = f"{cg(user)}/user@{uid(user)}.service/app.slice"
    def figures():
        info = dict(x.split(":") for x in read("/proc/meminfo").splitlines())
        return (f"app.slice {int(read(group + '/memory.current') or 0) >> 20} MiB, "
                f"MemAvailable {int(info['MemAvailable'].split()[0]) >> 10} MiB, "
                f"swap used {(int(info['SwapTotal'].split()[0]) - int(info['SwapFree'].split()[0])) >> 10} MiB of "
                f"{int(info['SwapTotal'].split()[0]) >> 10}")
    fact("freeze: before", figures())
    rc, o = sh(f"echo 1 > {group}/cgroup.freeze")
    time.sleep(15)
    fact("freeze: after 15 s frozen", f"rc={rc} {o} {read(group + '/cgroup.events').split()} {figures()}")
    sh(f"echo 0 > {group}/cgroup.freeze")


def where(user):
    """The control groups of the person's compositor and of one of their apps."""
    pid = out(f"systemctl show -P MainPID rouge-session@{user}.service")
    app = unit_pid(user, "app-com.rougeos.Files.service")
    fact(f"{user}: the compositor's control group", read(f"/proc/{pid}/cgroup").strip())
    fact(f"{user}: an app's control group (Files)", read(f"/proc/{app}/cgroup").strip())


# --- the roles that stay ----------------------------------------------------

def logger(name):
    f = open(f"{RUN}/{pwd.getpwuid(os.getuid()).pw_name}/{name}.log", "a", buffering=1)

    def say(**kw):
        f.write(json.dumps(dict(t=round(time.monotonic(), 2), **kw)) + "\n")
    return say


def compute():
    say, n, last = logger("compute"), 0, 0
    while True:
        sum(range(20000))
        n += 1
        if time.monotonic() - last >= 0.5:
            last = time.monotonic()
            say(n={"rounds": n})
            time.sleep(0.02)


def busy():
    while True:
        pass


def writer(path, pause):
    """Writes a file that it keeps open, synced; MiB or lines counted."""
    say = logger("writer-" + os.path.basename(path))
    n, last = 0, 0
    big = float(pause) == 0
    chunk = os.urandom(1 << 20) if big else b"g27\n"
    try:
        fd = os.open(path, os.O_WRONLY | os.O_CREAT, 0o600)
        while True:
            os.write(fd, chunk)
            os.fdatasync(fd)
            n += 1
            if big and n % 128 == 0:
                os.lseek(fd, 0, 0)
            if time.monotonic() - last >= 0.5:
                last = time.monotonic()
                say(n={"MiB" if big else "writes": n})
            time.sleep(float(pause))
    except OSError as e:
        say(error=str(e), n={"writes": n})


def player():
    """Plays silence through the person's sound server, and says how far it got."""
    say = logger("player")
    p = subprocess.Popen(["pacat", "--playback", "--raw", "--latency-msec=200"], stdin=subprocess.PIPE, stderr=subprocess.PIPE)
    sent = [0]

    def feed():
        block = bytes(8820)
        try:
            while True:
                p.stdin.write(block)
                p.stdin.flush()
                sent[0] += len(block)
        except OSError:
            pass

    threading.Thread(target=feed, daemon=True).start()
    while p.poll() is None:
        say(n={"KiB": sent[0] // 1024})
        time.sleep(0.5)
    say(ended=p.returncode, said=p.stderr.read().decode(errors="replace")[-300:], n={"KiB": sent[0] // 1024})


def holder():
    """Opens devices once, as a program that keeps them, and goes on using them.
    Beside that, tries a new open each second: the permission at that moment."""
    say = logger("holder")
    n = {"key_reports": 0, "key_writes": 0, "pad_events": 0, "captured_frames": 0, "card_info": 0}
    errors = {}
    fds = {}
    wanted = {"key": (hidraw_node(), os.O_RDWR), "pad": (pad_node(), os.O_RDONLY),
              "control": ("/dev/snd/controlC0", os.O_RDWR), "keyboard": ("/dev/input/event0", os.O_RDONLY),
              "stick_disk": (next(iter(sorted(glob.glob("/dev/sd[a-z]"))), None), os.O_RDONLY)}
    opened = {}
    for name, (path, mode) in wanted.items():
        try:
            fds[name] = os.open(path, mode | os.O_NONBLOCK)
            opened[name] = f"{path}: open"
        except (OSError, TypeError) as e:
            opened[name] = f"{path}: {getattr(e, 'strerror', e)}"
    say(opened=opened)

    def capture():
        alsa = ctypes.CDLL("libasound.so.2")
        pcm_ = ctypes.c_void_p()
        rc = alsa.snd_pcm_open(ctypes.byref(pcm_), b"hw:0,0", 1, 0)
        if rc == 0:
            rc = alsa.snd_pcm_set_params(pcm_, 2, 3, 2, 48000, 1, 200000)
        opened["capture"] = f"hw:0,0 capture: {'open' if rc == 0 else rc}"
        # A capture stream starts by itself only at a read larger than its buffer.
        if rc == 0:
            opened["capture"] += f", started: {alsa.snd_pcm_start(pcm_)}"
        buf = ctypes.create_string_buffer(4800 * 4)
        alsa.snd_pcm_readi.restype = ctypes.c_long
        while rc == 0:
            got = alsa.snd_pcm_readi(pcm_, buf, 4800)
            if got < 0:
                errors["capture"] = int(got)
                if alsa.snd_pcm_recover(pcm_, ctypes.c_int(got), 1) < 0:
                    break
                time.sleep(0.1)
            else:
                n["captured_frames"] += got

    threading.Thread(target=capture, daemon=True).start()
    seq, last = 0, 0
    import fcntl
    while True:
        ready, _, _ = select.select([fds[k] for k in ("key", "pad") if k in fds and k not in errors], [], [], 0.2)
        for name, size in (("key", 64), ("pad", 4096)):
            if fds.get(name) in ready:
                try:
                    got = os.read(fds[name], size)
                    n["key_reports" if name == "key" else "pad_events"] += 1 if name == "key" else len(got) // 24
                except OSError as e:
                    errors[name] = e.strerror
        if time.monotonic() - last < 1:
            continue
        last = time.monotonic()
        seq += 1
        if "key" in fds:
            try:
                os.write(fds["key"], bytes([0]) + struct.pack("<I", seq) + bytes(60))
                n["key_writes"] += 1
            except OSError as e:
                errors["key write"] = e.strerror
        if "control" in fds:
            try:
                fcntl.ioctl(fds["control"], 0x81785501, bytearray(376))
                n["card_info"] += 1
            except OSError as e:
                errors["control"] = e.strerror
        fresh = {}
        for name, (path, mode) in wanted.items():
            try:
                os.close(os.open(path, mode | os.O_NONBLOCK))
                fresh[name] = "ok"
            except (OSError, TypeError) as e:
                fresh[name] = getattr(e, "strerror", str(e))
        say(opened=opened.get("capture"), errors=errors, new_open=fresh, n=n)


def devices():
    """A security key (FIDO) and a game pad by uhid. Both send a report five times a second."""
    key = bytes.fromhex("06d0f10901a1010920150026ff007508954081020921150026ff00750895409102c0")
    pad = bytes.fromhex("05010905a101050919012908150025017501950881020501093009311581257f750895028102c0")
    fds = []
    for name, desc in ((KEY_NAME, key), (PAD_NAME, pad)):
        fd = os.open("/dev/uhid", os.O_RDWR)
        os.write(fd, struct.pack("<I128s64s64sHHIIII", 11, name.encode(), b"", name.encode(),
                                 len(desc), 3, 0x1234, 0x2700 + len(fds), 0, 0) + desc)
        fds.append(fd)
    log = open(f"{RUN}/devices.log", "a", buffering=1)
    n, seq, last, said = {"reports_sent": 0, "writes_received_by_key": 0}, 0, 0, 0
    while True:
        ready, _, _ = select.select(fds, [], [], 0.05)
        for fd in ready:
            kind = struct.unpack_from("<I", os.read(fd, 8192))[0]
            if kind == 6 and fd == fds[0]:  # UHID_OUTPUT
                n["writes_received_by_key"] += 1
        now = time.monotonic()
        if now - last >= 0.2:
            last, seq = now, seq + 1
            report = struct.pack("<I", seq) + bytes(60)
            os.write(fds[0], struct.pack("<IH", 12, len(report)) + report)
            report = bytes([seq & 1, seq % 100, 0])
            os.write(fds[1], struct.pack("<IH", 12, len(report)) + report)
            n["reports_sent"] = seq
        if now - said >= 0.5:
            said = now
            log.write(json.dumps({"t": round(now, 2), "n": n}) + "\n")


def client(colour):
    """One window of one colour. Logs keys, the keyboard's coming and going, the
    window's states and how many times it was asked to draw again."""
    say = logger("client")
    path = os.path.join(os.environ["XDG_RUNTIME_DIR"], os.environ["WAYLAND_DISPLAY"])
    s = socket.socket(socket.AF_UNIX)
    s.connect(path)
    last, held = [1], [b""]

    def new():
        last[0] += 1
        return last[0]

    def text(t):
        b = t.encode() + b"\0"
        return struct.pack("<I", len(b)) + b + bytes(-len(b) % 4)

    def num(*v):
        return struct.pack("<%dI" % len(v), *v)

    def send(obj, op, body=b"", fd=None):
        m = num(obj, (8 + len(body)) << 16 | op) + body
        if fd is None:
            s.sendall(m)
        else:
            s.sendmsg([m], [(socket.SOL_SOCKET, socket.SCM_RIGHTS, struct.pack("i", fd))])

    def event():
        while len(held[0]) < 8 or len(held[0]) < struct.unpack_from("<I", held[0], 4)[0] >> 16:
            c = s.recv(65536)
            if not c:
                say(event="closed by the compositor")
                sys.exit(1)
            held[0] += c
        obj, word = struct.unpack_from("<II", held[0])
        body, held[0] = held[0][8:word >> 16], held[0][word >> 16:]
        return obj, word & 0xffff, body

    registry, offered = new(), {}
    send(1, 1, num(registry))
    done = new()
    send(1, 0, num(done))
    while True:
        obj, op, body = event()
        if obj == done:
            break
        if obj == registry and op == 0:
            size = struct.unpack_from("<I", body, 4)[0]
            name = body[8:8 + size - 1].decode()
            offered[name] = (struct.unpack_from("<I", body)[0], struct.unpack_from("<I", body, 8 + (size + 3) // 4 * 4)[0])

    def bind(interface, most):
        obj = new()
        send(registry, 0, num(offered[interface][0]) + text(interface) + num(min(most, offered[interface][1]), obj))
        return obj

    compositor, shm, base, seat = bind("wl_compositor", 4), bind("wl_shm", 1), bind("xdg_wm_base", 6), bind("wl_seat", 5)
    keyboard, surface, xdg, top = new(), new(), new(), new()
    send(seat, 1, num(keyboard))
    send(compositor, 0, num(surface))
    send(base, 2, num(xdg, surface))
    send(xdg, 1, num(top))
    send(top, 2, text("g27 " + colour))
    send(surface, 6)
    w, h = 320, 200
    fd = os.memfd_create("g27")
    os.write(fd, (bytes.fromhex(colour)[::-1] + b"\xff") * (w * h))
    pool, buffer = new(), new()
    send(shm, 0, num(pool, w * h * 4), fd)
    send(pool, 0, num(buffer, 0, w, h, w * 4, 1))
    frames, callback, due, mapped, told = 0, 0, 0, False, 0
    s.settimeout(0.05)
    while True:
        now = time.monotonic()
        if mapped and not callback and now >= due:
            callback = new()
            send(surface, 3, num(callback))
            send(surface, 2, num(0, 0, 1, 1))
            send(surface, 6)
        if now - told >= 0.5:
            told = now
            say(n={"frames": frames})
        try:
            obj, op, body = event()
        except socket.timeout:
            continue
        if obj == base and op == 0:
            send(base, 3, body)
        elif obj == top and op == 0:
            size = struct.unpack_from("<I", body, 8)[0]
            say(event="window states", states=list(struct.unpack_from("<%dI" % (size // 4), body, 12)))
        elif obj == xdg and op == 0:
            send(xdg, 4, body)
            if not mapped:
                send(surface, 1, num(buffer, 0, 0))
                send(surface, 2, num(0, 0, w, h))
                mapped = True
            send(surface, 6)
        elif obj == callback and op == 0:
            frames, callback, due = frames + 1, 0, time.monotonic() + 0.1
        elif obj == keyboard and op == 1:
            say(event="keyboard came")
        elif obj == keyboard and op == 2:
            say(event="keyboard went")
        elif obj == keyboard and op == 3:
            _, _, code, state = struct.unpack_from("<IIII", body)
            say(event="key", code=code, state=state)


def events(user):
    """The client's words, without its counting."""
    got = [x for x in read(f"{RUN}/{user}/client.log").splitlines() if '"event"' in x]
    fact(f"{user} client events", "\n".join(got[-14:]))


# --- the ends of a session ---------------------------------------------------

def signout(user):
    cur = out("journalctl -b -n 0 --show-cursor | sed -n 's/^-- cursor: //p'")
    t = time.monotonic()
    rc, o = sh(f"rouge-accounts signout {user}", timeout=150)
    fact(f"signout {user}", f"rc={rc} in {time.monotonic() - t:.1f} s {o[-200:]}")
    time.sleep(8)
    ends(f"after {user}'s sign-out")
    logs(cur)


def ends(label):
    print(f"--- {label}", flush=True)
    fact("front", f"{front()}, login session '{out('loginctl show-seat seat0 -p ActiveSession --value')}'")
    fact("sessions", out("loginctl list-sessions --no-legend"))
    fact("units", out("systemctl list-units --all --no-legend --plain 'rouge-session@*' 'rouge-screen*' 'rouge-greeter*' "
                      "'user@*' 'getty@*' | awk '{print $1, $3, $4}'"))
    fact("folders", out("findmnt -rno TARGET | grep '^/home/g27'"))
    for user in (A, B):
        fact(f"left over of {user}", out(f"pgrep -u {uid(user)} -l | awk '{{print $2}}' | tr '\\n' ' '; "
                                         f"ls /run/user/{uid(user)} 2>/dev/null | grep -c . ; ls /run/rouge-session* 2>/dev/null"))


def rules():
    """The sign-in screen's rules, run by hand with a person's session behind."""
    rc, o = sh("systemctl start rouge-screen.service", timeout=60)
    time.sleep(8)
    fact("rouge-screen run by hand", f"rc={rc} {o} greeter={out('systemctl is-active rouge-greeter')} front={front()}")


def greet():
    """The account service's path from the sign-in screen for the second person,
    while the first one's session runs: the image's compositor has no sign-in
    words, so G20's stand-ins play it (os/tests/greeter-guest.py), and a
    stand-in the second person's compositor."""
    spec = importlib.util.spec_from_file_location("greeter_guest", f"{RUN}/greeter-guest.py")
    g = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(g)
    g.USER, g.PASSWORD = B, PASSWORD
    os.makedirs(g.RUN, exist_ok=True)
    os.chmod(g.RUN, 0o777)
    for unit, role in (("rouge-greeter.service", "greeter"), (f"rouge-session@{B}.service", "session")):
        g.drop_in(unit, "g27-stand", f"[Service]\nExecStart=\nExecStart=/usr/bin/python3 {RUN}/greeter-guest.py {role}\n")
    cur = out("journalctl -b -n 0 --show-cursor | sed -n 's/^-- cursor: //p'")
    sh("systemctl reset-failed rouge-greeter")
    rc, o = sh("systemctl start rouge-greeter", timeout=60)
    sid = out("loginctl list-sessions --no-legend | awk '/rouge-greeter/ && /greeter/ {print $1; exit}'")
    before = front()
    sh(f"loginctl activate {sid}")
    fact("the sign-in screen started and brought forward by hand", f"rc={rc} {o} session {sid}, front {before} -> {front()}")
    answer = g.try_password(PASSWORD)
    time.sleep(5)
    fact(f"sign-in of {B} at the sign-in screen with {A}'s session running", f"{answer}")
    ends("after that sign-in")
    logs(cur)
    fact("account service", out(f"journalctl -b --after-cursor='{cur}' -u rouge-accounts -o cat --no-pager | grep -i greet | tail -5"))
    sh(f"systemctl stop rouge-session@{B}.service; systemctl stop rouge-greeter")
    for unit in ("rouge-greeter.service", f"rouge-session@{B}.service"):
        g.undo(unit, "g27-stand")


def again(user):
    """Sign in once more, for the next case."""
    rc, o = sh(f"rouge-accounts signin {user}", env={"PASSWORD": PASSWORD}, timeout=300)
    fact(f"signin {user} again", f"rc={rc} {o[-200:]}")


def same_terminal():
    """A second person's session with nothing changed: both on terminal 8."""
    d = f"/run/systemd/system/rouge-session@{B}.service.d"
    if os.path.exists(f"{d}/60-g27-tty9.conf"):
        os.unlink(f"{d}/60-g27-tty9.conf")
    sh("systemctl daemon-reload; systemctl reset-failed")
    cur = out("journalctl -b -n 0 --show-cursor | sed -n 's/^-- cursor: //p'")
    rc, o = sh(f"rouge-session start {B}", timeout=150)
    fact(f"rouge-session start {B} with no drop-in, {A}'s session on terminal 8", f"rc={rc} {o[-600:]}")
    time.sleep(5)
    ends("both asked for terminal 8")
    for user in (A, B):
        fact(f"{user} session", session_of(user) or "none")
    logs(cur)


def config():
    fact("WirePlumber's words on the seat", out(
        "grep -rhnE 'seat|logind' /usr/share/wireplumber/wireplumber.conf /usr/share/wireplumber/scripts "
        "| cut -c1-200 | head -30"))
    fact("our sound settings", out("grep -rhvE '^ *#|^$' /usr/share/wireplumber/wireplumber.conf.d /etc/wireplumber 2>/dev/null | head -30"))


if __name__ == "__main__":
    commands = {
        "setup": setup, "tty9": drop_in_tty9, "start": start, "activate": activate, "unlock": unlock, "keys": keys,
        "focus": focus, "snap": snap, "rates": rates, "cursor": cursor, "logs": logs, "stick": stick,
        "stick-write": stick_write, "mem": mem, "apps": apps, "weights": weights, "behind-draws": behind_draws,
        "events": events, "signout": signout, "rules": rules, "greet": greet, "again": again,
        "same-terminal": same_terminal, "config": config, "role": start_role, "stop": stop_role,
        "lock": lock, "opens": opens, "try-nodes": try_nodes, "release": release, "abrt": abrt,
        "freeze": freeze, "drm": drm_role, "compute": compute, "busy": busy, "writer": writer, "player": player,
        "holder": holder, "devices": devices, "client": client,
    }
    commands[sys.argv[1]](*sys.argv[2:])
