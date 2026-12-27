#!/usr/bin/env python3
"""G29's part in the guest (task T2034): external disks through the image's own
disk service (udisks), asked as a person's program would ask. A trial for the
design of `com.rougeos.Disks`; nothing of it is a feature.

Run as root: `external-disks-guest.py CASE [ARGS]`; the host plugs the disks in
and pulls them out between the cases (os/tests/integrity.py, t_external_disks).
Each result is a line `NAME | what was asked | what came back`.

Ann is at the screen and Bob is signed in behind her. Their programs run as
units of their service manager, as Files does. Disks are told by their serial
numbers. The roles at the end (`call`, `closer`, `holder`, ...) run as one of
the two.
"""

import array
import ctypes
import glob
import hashlib
import json
import os
import pwd
import re
import shlex
import socket
import struct
import subprocess
import sys
import time

RUN = "/run/g29"
ME = f"{RUN}/external-disks-guest.py"
ANN, BOB = "ann", "bob"
VT = {BOB: 8, ANN: 9}
PASSWORD = "g29-trial-12345"
APP = "org.example.App"  # the app a file is handed to; it need not be installed
SERVICE = "rouge-disks"  # the service's own user
UD = "/org/freedesktop/UDisks2"
FS, DRIVE, BLOCK = (f"org.freedesktop.UDisks2.{x}" for x in ("Filesystem", "Drive", "Block"))
METHODS = {"Mount": FS, "Unmount": FS, "Eject": DRIVE, "PowerOff": DRIVE, "Format": BLOCK, "Rescan": BLOCK}


def sh(cmd, timeout=120, env=None):
    try:
        p = subprocess.run(["bash", "-c", cmd], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=timeout,
                           env=dict(os.environ, **(env or {})))
    except subprocess.TimeoutExpired:
        return 124, f"stood for {timeout} s"
    return p.returncode, p.stdout.decode(errors="replace").strip()


def say(name, asked, answer):
    print(f"{name} | {asked} | {' / '.join(str(answer).split(chr(10)))[:600]}", flush=True)


def wait(cond, limit=15, every=0.05):
    """The seconds until COND holds, or None."""
    t = time.monotonic()
    while True:
        if cond():
            return time.monotonic() - t
        if time.monotonic() - t > limit:
            return None
        time.sleep(every)


def read(path, default=""):
    try:
        with open(path) as f:
            return f.read().strip()
    except OSError:
        return default


def notes(**new):
    kept = json.loads(read(f"{RUN}/notes.json", "{}"))
    if new:
        kept.update(new)
        with open(f"{RUN}/notes.json", "w") as f:
            json.dump(kept, f)
    return kept


# --- the bus: one call, and the error's name as it came ---------------------

class Bus:
    """As much of D-Bus as the calls here need: busctl does not print the name
    of an error."""

    def __init__(self, timeout):
        self.s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.s.settimeout(timeout)
        self.s.connect("/run/dbus/system_bus_socket")
        self.s.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
        if not self._line().startswith(b"OK"):
            raise OSError("the bus did not take us")
        self.s.sendall(b"BEGIN\r\n")
        self.serial = 0
        self.call("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "Hello", "", b"")

    def _line(self):
        got = b""
        while not got.endswith(b"\r\n"):
            got += self.s.recv(1)
        return got

    def _exactly(self, n):
        got = b""
        while len(got) < n:
            part = self.s.recv(n - len(got))
            if not part:
                raise OSError("the bus closed the connection")
            got += part
        return got

    def call(self, dest, path, interface, member, signature, body):
        self.serial += 1
        fields = bytearray()
        for code, sig, value in ((1, "o", path), (2, "s", interface), (3, "s", member), (6, "s", dest),
                                 (8, "g", signature)):
            pad(fields, 8)
            fields += bytes([code])
            put_signature(fields, sig)
            (put_signature if sig == "g" else put_string)(fields, value)
        head = bytearray(struct.pack("<cBBBIII", b"l", 1, 0, 1, len(body), self.serial, len(fields))) + fields
        pad(head, 8)
        self.s.sendall(bytes(head) + body)
        while True:
            fixed = self._exactly(16)
            _, kind, _, _, body_len, _, fields_len = struct.unpack("<cBBBIII", fixed)
            got = self._exactly(fields_len + (-fields_len % 8) + body_len)
            head = reply_fields(got[:fields_len])
            if kind in (2, 3) and head.get(5) == self.serial:
                body = got[len(got) - body_len:]
                text = ""
                if head.get(8, "").startswith("s"):
                    n = struct.unpack_from("<I", body)[0]
                    text = body[4:4 + n].decode(errors="replace")
                return (head.get(4, "error") if kind == 3 else "ok"), text


def pad(b, n):
    b.extend(b"\0" * (-len(b) % n))


def put_string(b, text):
    pad(b, 4)
    b += struct.pack("<I", len(text.encode())) + text.encode() + b"\0"


def put_signature(b, text):
    b += bytes([len(text)]) + text.encode() + b"\0"


def reply_fields(b):
    at, got = 0, {}
    while at < len(b):
        at += -at % 8
        code, n = b[at], b[at + 1]
        sig = b[at + 2:at + 2 + n].decode()
        at += 3 + n
        if sig == "g":
            got[code] = b[at + 1:at + 1 + b[at]].decode()
            at += 2 + b[at]
        else:
            at += -at % 4
            value = struct.unpack_from("<I", b, at)[0]
            at += 4
            if sig in "so":
                got[code] = b[at:at + value].decode()
                at += value + 1
            else:
                got[code] = value
    return got


def ask_udisks(path, method, options, timeout=180):
    """(end, text, seconds) of one call; end is `ok` or the error's last word."""
    body, signature = bytearray(), "a{sv}"
    options = dict(options, **{"auth.no_user_interaction": True})
    if method == "Format":
        put_string(body, options.pop("type"))
        signature = "sa{sv}"
    pad(body, 4)
    where = len(body)
    body += b"\0\0\0\0"
    pad(body, 8)
    start = len(body)
    for k, v in options.items():
        pad(body, 8)
        put_string(body, k)
        put_signature(body, "b" if isinstance(v, bool) else "s")
        if isinstance(v, bool):
            pad(body, 4)
            body += struct.pack("<I", v)
        else:
            put_string(body, v)
    struct.pack_into("<I", body, where, len(body) - start)
    t = time.monotonic()
    try:
        end, text = Bus(timeout).call("org.freedesktop.UDisks2", path, METHODS[method], method, signature, bytes(body))
    except OSError as e:
        end, text = "no answer", str(e)
    return end.rsplit(".", 1)[-1], text, round(time.monotonic() - t, 2)


# --- the two people ---------------------------------------------------------

def uid(user):
    return pwd.getpwnam(user).pw_uid


def as_user(user):
    u = pwd.getpwnam(user)
    return (f"setpriv --reuid={u.pw_uid} --regid={u.pw_gid} --init-groups -- env -i PATH=/usr/bin:/bin "
            f"HOME=/home/{user} XDG_RUNTIME_DIR=/run/user/{u.pw_uid} "
            f"DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{u.pw_uid}/bus")


def person(user, *args, unit=None, timeout=200):
    """This file's role ARGS as a unit of the person's service manager, or (with
    UNIT) started there and left running, its output in a file."""
    role = " ".join(shlex.quote(str(a)) for a in ("python3", "-I", ME, *args))
    if unit:
        log = f"{RUN}/{user}/{unit}.log"
        sh(f"rm -f {log}")
        return sh(f"{as_user(user)} systemd-run --user --quiet --collect --unit=g29-{unit} "
                  f"-p StandardOutput=file:{log} -p StandardError=file:{log} -- {role}")
    return sh(f"{as_user(user)} systemd-run --user --quiet --wait --pipe --collect -- {role}", timeout=timeout)


def stop(user, unit):
    sh(f"{as_user(user)} systemctl --user stop g29-{unit}.service")


def log_of(user, unit):
    return read(f"{RUN}/{user}/{unit}.log")


def front(user):
    sh(f"chvt {VT[user]}")
    wait(lambda: sh("loginctl show-seat seat0 -P ActiveSession")[1] == session(user), 5)


def session(user):
    return sh(f"loginctl show-user {uid(user)} -P Display")[1]


def ask(name, who, disk, method, **options):
    """One call to udisks by WHO about DISK (`sdb1`, or a whole disk for a drive
    call): printed, and returned as (end, text, seconds)."""
    path = f"{UD}/block_devices/{disk}"
    if METHODS[method] == DRIVE:
        path = objects().get(path, {}).get(BLOCK, {}).get("Drive", "/")
    return ask_path(name, who, path, disk, method, **options)


def ask_path(name, who, path, shown, method, **options):
    args = ["call", path, method, json.dumps(options)]
    if who == "service":
        rc, o = sh(f"systemd-run --quiet --wait --pipe --collect --uid={SERVICE} -- python3 -I {ME} "
                   + " ".join(shlex.quote(a) for a in args), timeout=200)
    else:
        rc, o = person(who, *args)
    try:
        end, text, seconds = json.loads(o.splitlines()[-1])
    except (ValueError, IndexError):
        end, text, seconds = "not run", o[-300:], 0
    extra = "".join(f" {k}={v}" for k, v in options.items())
    say(name, f"{who}: {method} {shown}{extra}", f"{end}: {text} ({seconds} s)")
    return end, text, seconds


# --- disks ------------------------------------------------------------------

def value(v):
    """A property out of busctl's JSON, with byte strings as text."""
    d = v["data"]
    if v["type"] == "ay":
        return bytes(d).rstrip(b"\0").decode(errors="replace") if isinstance(d, list) else d
    if v["type"] == "aay":
        return [bytes(x).rstrip(b"\0").decode(errors="replace") if isinstance(x, list) else x for x in d]
    return d


def objects(who=None):
    """What udisks lists: {path: {interface: {property: value}}}."""
    cmd = (f"busctl --system --json=short call org.freedesktop.UDisks2 {UD} "
           "org.freedesktop.DBus.ObjectManager GetManagedObjects")
    rc, o = sh(f"{as_user(who)} {cmd}" if who else cmd)
    try:
        got = json.loads(o)["data"][0]
    except (ValueError, KeyError, IndexError):
        return {}
    return {p: {i: {k: value(v) for k, v in props.items()} for i, props in ifaces.items()} for p, ifaces in got.items()}


def props(dev):
    return dict(x.split("=", 1) for x in sh(f"udevadm info -q property -n /dev/{dev}")[1].splitlines() if "=" in x)


def disk_of(serial, limit=20):
    """The kernel's name of the disk with that serial number, once it is there."""
    found = []

    def look():
        found[:] = [os.path.basename(p) for p in glob.glob("/sys/block/sd*")
                    if props(os.path.basename(p)).get("ID_SERIAL_SHORT") == serial]
        return found
    if wait(look, limit, 0.1) is None:
        raise SystemExit(f"no disk {serial}")
    return found[0]


def ready(serial, parts=1):
    """The same, once udisks has the disk and its partitions as they are now."""
    d = disk_of(serial)
    sh("udevadm settle")

    def known():
        o = objects()
        try:
            return all(o.get(f"{UD}/block_devices/{d}{n or ''}", {}).get(BLOCK, {}).get("DeviceNumber")
                       == os.stat(f"/dev/{d}{n or ''}").st_rdev for n in range(int(parts) + 1))
        except OSError:
            return False
    wait(known, 15, 0.2)
    return d


def seq(d):
    return read(f"/sys/block/{d}/diskseq", "none")


def mount_of(dev):
    """(folder, options, file system) of a device's mount, or None."""
    for line in read("/proc/self/mountinfo").splitlines():
        a, b = line.split(" - ")
        if b.split()[1] == f"/dev/{dev}":
            f = a.split()
            return f[4].replace("\\040", " "), f"{f[5]};{b.split()[2]}", b.split()[0]
    return None


def mounted(serial_dev):
    m = mount_of(serial_dev)
    return m[0] if m else "not mounted"


def journal(since):
    return sh(f"journalctl -b -o cat --no-pager -u udisks2 --since=@{since:.0f}")[1]


def kernel(since):
    lines = sh(f"journalctl -b -k -o cat --no-pager --since=@{since:.0f}")[1].splitlines()
    return " / ".join(x for x in lines if re.search(r"exfat|FAT-fs|EXT4|I/O error", x, re.I))[:300]


# --- the cases --------------------------------------------------------------

def sign_in(user):
    rc, o = sh(f"rouge-accounts signin {user}", env={"PASSWORD": PASSWORD}, timeout=300)
    sh(f"systemd-run -q --collect --unit=g29-{user} -p User={user} -p PAMName=rouge-signin "
       f"-E XDG_SESSION_CLASS=user -E XDG_SESSION_TYPE=tty -E XDG_SEAT=seat0 -E XDG_VTNR={VT[user]} sleep infinity")
    wait(lambda: sh(f"systemctl -q is-active user@{uid(user)}.service")[0] == 0, 20)
    say(f"signin-{user}", "signs in", f"{rc} {o[-100:] if rc else ''}")


def setup():
    for user in (ANN, BOB):
        rc, o = sh(f"rouge-accounts create {user} --size 1G", env={"NEWPASSWORD": PASSWORD}, timeout=300)
        say(f"made-{user}", "a new account", f"{rc} {o[-100:] if rc else ''}")
        os.makedirs(f"{RUN}/{user}", exist_ok=True)
        os.chown(f"{RUN}/{user}", uid(user), pwd.getpwnam(user).pw_gid)
        sign_in(user)
    in_front()


def in_front():
    front(ANN)
    say("sessions", "who is in front", "; ".join(
        f"{u}: {sh(f'loginctl show-session {session(u)} -P State')[1]}" for u in (ANN, BOB)))


def setup_again():
    """Ann signs in again after her sign-out."""
    sign_in(ANN)
    in_front()


def make(serial, *volumes):
    """Partitions of a new disk: KIND:LABEL each, with who.txt and report.txt."""
    d = disk_of(serial)
    for n, v in enumerate(volumes, 1):
        kind, label = v.split(":")
        dev = f"/dev/{d}" if kind == "whole" else f"/dev/{d}{n}"  # whole: no table of partitions
        wait(lambda: os.path.exists(dev))
        if kind == "luks":
            rc, o = sh(f"printf secret | cryptsetup luksFormat -q --label {label} --pbkdf pbkdf2 "
                       f"--pbkdf-force-iterations 1000 {dev} -")
        else:
            rc, o = sh(f"mkfs.vfat -n {label} {dev}" if kind == "vfat" else f"mkfs.exfat -L {label} {dev}")
            os.makedirs(f"{RUN}/m", exist_ok=True)
            rc2, o2 = sh(f"mount -t {'vfat' if kind == 'vfat' else 'exfat'} {dev} {RUN}/m && echo {serial}-{n} > {RUN}/m/who.txt "
                         f"&& echo 'a report of {serial}' > {RUN}/m/report.txt && umount {RUN}/m")
            if kind == "broken":  # exFAT whose first sectors fail their own checksum
                sh(f"dd if=/dev/urandom of={dev} bs=512 seek=11 count=1 conv=notrunc; "
                   f"dd if=/dev/urandom of={dev} bs=512 seek=23 count=1 conv=notrunc")
            rc, o = rc or rc2, o + o2
        if rc:
            say(f"made-{serial}-{n}", v, f"{rc} {o[-300:]}")
    sh("sync; udevadm settle")
    say(f"made-{serial}", " ".join(volumes), d)


def early():
    person(ANN, "watch", f"/run/media/{ANN}", unit="watch")
    wait(lambda: "watching" in log_of(ANN, "watch"), 10)


def errors(d):
    """How many commands the disk has answered with an error (told to everybody)."""
    return int(read(f"/sys/block/{d}/device/ioerr_cnt", "0"), 16)


def internal():
    """A disk inside the computer that nothing uses yet."""
    d = os.path.basename(os.path.realpath("/dev/disk/by-id/virtio-IN01"))
    rc, o = sh(f"mkfs.exfat -L INTERNAL /dev/{d} && udevadm settle")
    time.sleep(1)
    known = [props(d).get("ID_FS_USAGE"), sh(f"udevadm trigger --settle /dev/{d}") and props(d).get("ID_FS_USAGE")]
    say("internal-known", "what is on it, before and after udev looks again", f"{known[0]}, {known[1]}; "
        + sh(f"blkid -p -o export /dev/{d}")[1].replace("\n", " "))
    listed = lambda: FS in objects().get(f"{UD}/block_devices/{d}", {})
    before = wait(listed, 3, 0.2) is not None
    sh("systemctl restart udisks2")
    after = wait(listed, 10, 0.2) is not None
    say("internal-seen", "whether the disk service lists what was made on it, before and after its restart", f"{before}, {after}")
    say("internal-listed", "a disk inside the computer", f"made {rc}, system={objects()[f'{UD}/block_devices/{d}'][BLOCK]['HintSystem']}")
    ask("internal-open", ANN, d, "Mount")
    ask("internal-format", ANN, d, "Format", type="empty")


def show(d, o=None):
    """A disk as udisks lists it."""
    o = o or objects()
    whole = o.get(f"{UD}/block_devices/{d}", {}).get(BLOCK, {})
    drive = o.get(whole.get("Drive"), {}).get(DRIVE, {})
    vols = []
    for p in sorted(o):
        if re.fullmatch(rf"{UD}/block_devices/{d}\d+", p):
            b, f = o[p][BLOCK], o[p].get(FS)
            vols.append(f"{p.rsplit('/', 1)[1]} {b['IdType'] or 'nothing'} {b['IdLabel']!r} "
                        f"system={b['HintSystem']} hidden={b['HintIgnore']} readonly={b['ReadOnly']} "
                        f"{'at ' + str(f['MountPoints']) if f else 'no file system'}")
    return (f"{d}: bus={drive.get('ConnectionBus')} removable={drive.get('Removable')} "
            f"medium-removable={drive.get('MediaRemovable')} can-power-off={drive.get('CanPowerOff')}; " + "; ".join(vols))


def open_two():
    t0 = time.time()
    t = time.monotonic()
    first = objects()
    say("service-start", "the first question to the disk service", f"{len(first)} objects after {time.monotonic() - t:.2f} s")
    d = ready("TWO01", 2)
    say("listed", "root: the disk with two volumes", show(d))
    # The disk the system runs from.
    root = sh("lsblk -nro PKNAME $(lsblk -nrpo PATH,PARTTYPENAME | awk '/EFI/ {print $1; exit}')")[1].splitlines()[0]
    marks = [f"{x}: root-disk={props(x).get('ID_PART_GPT_AUTO_ROOT_DISK', '-')}" for x in
             sorted(os.path.basename(p) for p in glob.glob(f"/dev/{root}*"))]
    say("system-disk-mark", "udev's mark of the disk we started from", "; ".join(marks) + f"; {d}: root-disk="
        + props(d).get("ID_PART_GPT_AUTO_ROOT_DISK", "-"))
    say("system-disk-listed", "root: the system's disk", show(root))
    ask("behind-open", BOB, f"{d}1", "Mount")
    ask("behind-eject", BOB, d, "PowerOff")
    ask("behind-format", BOB, f"{d}1", "Format", type="empty")
    end, p1, _ = ask("open-1", ANN, f"{d}1", "Mount")
    end, p2, _ = ask("open-2", ANN, f"{d}2", "Mount")
    for n, p in ((1, p1), (2, p2)):
        m = mount_of(f"{d}{n}") or ("", "", "")
        st = os.stat(p)
        f = os.stat(f"{p}/who.txt")
        say(f"options-{n}", p, f"{m[2]} {m[1]}; folder {st.st_uid == uid(ANN)} {st.st_mode & 0o777:o}, file {f.st_mode & 0o777:o}")
    up = os.stat(f"/run/media/{ANN}")
    say("folder-above", f"/run/media/{ANN}", f"{up.st_uid}:{up.st_gid} {up.st_mode & 0o777:o}")
    wait(lambda: "sees" in log_of(ANN, "watch"), 10)
    say("seen-by-running", "a program of Ann's that ran before the disk came", log_of(ANN, "watch").splitlines()[-1])
    say("behind-reads", f"bob: ls {p1}", person(BOB, "sh", f"ls {shlex.quote(p1)}")[1])
    seen = objects(BOB).get(f"{UD}/block_devices/{d}1", {})
    say("behind-lists", "bob: what the disk service tells him of it",
        f"label {seen.get(BLOCK, {}).get('IdLabel')!r}, at {seen.get(FS, {}).get('MountPoints')}")
    ask("behind-close", BOB, f"{d}1", "Unmount")
    ask("eject-while-open", ANN, d, "PowerOff")
    say("log-open", "the journal of the disk service", journal(t0)[:400])


def view():
    """A folder opened by a service that has its own view of the file system,
    handed to Ann's program."""
    d = ready("TWO01", 2)
    path = mounted(f"{d}1")
    for case, stays in (("view-kept", True), ("view-ended", False)):
        sock = f"{RUN}/{ANN}/{case}.sock"
        person(ANN, "receive", sock, path, unit=case)
        wait(lambda: os.path.exists(sock), 10)
        sh(f"systemd-run --quiet --collect --unit=g29-{case} -p PrivateTmp=yes -p ProtectSystem=strict -p ReadWritePaths={RUN} "
           f"-- python3 -I {ME} hand {sock} {shlex.quote(path)} {'stay' if stays else 'leave'}")
        wait(lambda: "holds" in log_of(ANN, case), 10)
        if not stays:
            wait(lambda: sh(f"systemctl is-active g29-{case}")[0] != 0, 10)
        say(case, f"a folder from a service {'that runs on' if stays else 'that has ended'}", log_of(ANN, case))
        ask(f"{case}-close", ANN, f"{d}1", "Unmount")
        if not mount_of(f"{d}1"):
            ask(f"{case}-close-2", ANN, f"{d}2", "Unmount")
            ask(f"{case}-eject", ANN, d, "PowerOff")
            ask(f"{case}-reopen-2", ANN, f"{d}2", "Mount")
        stop(ANN, case)
        sh(f"systemctl stop g29-{case}")
        if not mount_of(f"{d}1"):
            ask(f"{case}-reopen", ANN, f"{d}1", "Mount")


def busy():
    d = ready("TWO01", 2)
    p2 = mounted(f"{d}2")
    person(ANN, "holder", p2, "stays", unit="stays")
    wait(lambda: "holds" in log_of(ANN, "stays"), 10)
    dev = os.stat(p2).st_dev
    for who in (ANN, BOB):
        say(f"holder-found-by-{who}", f"{who}: who holds the second volume", person(who, "holders", dev)[1])
    ask("busy-close-1", ANN, f"{d}1", "Unmount")
    ask("busy-close-2", ANN, f"{d}2", "Unmount")
    ask("busy-eject", ANN, d, "PowerOff")
    say("busy-left", "the volumes after the refused eject",
        f"1 {mounted(f'{d}1')}; 2 {mounted(f'{d}2')}, reads {read(p2 + '/who.txt')}")
    ask("busy-reopen-1", ANN, f"{d}1", "Mount")
    stop(ANN, "stays")


def let_go():
    """`closing` is told first; a program that lets go in time, one that does not."""
    d = ready("TWO01", 2)
    for case in ("lets-go", "stays"):
        p = mounted(f"{d}1")
        sh(f"rm -f {RUN}/{ANN}/closing")
        person(ANN, "holder", p, case, unit=case)
        wait(lambda: "holds" in log_of(ANN, case), 10)
        say(f"closing-{case}", "ann: told, then closed within 1 s", person(ANN, "closer", f"{UD}/block_devices/{d}1", 1.0)[1])
        say(f"closing-{case}-left", "the volume", mounted(f"{d}1"))
        stop(ANN, case)
        if not mount_of(f"{d}1"):
            ask(f"closing-{case}-reopen", ANN, f"{d}1", "Mount")
    sh(f"rm -f {RUN}/{ANN}/closing")


def forced():
    """The unmount that udisks calls `force`, with a program that goes on writing."""
    d = ready("TWO01", 2)
    ask("forced-close-1", ANN, f"{d}1", "Unmount")
    p2 = mounted(f"{d}2")
    person(ANN, "writer", p2, "forced.bin", unit="writer")
    wait(lambda: "written" in log_of(ANN, "writer"), 10)
    ask("forced-close-2", ANN, f"{d}2", "Unmount", force=True)
    before = log_of(ANN, "writer").splitlines()[-1]
    time.sleep(1)
    say("forced-writer", "the program that was writing, before and 1 s after",
        f"{mounted(f'{d}2')}; {before}; {log_of(ANN, 'writer').splitlines()[-1]}")
    ask("forced-eject", ANN, d, "PowerOff")
    stop(ANN, "writer")
    time.sleep(1)
    finish("forced-eject-after", d, "TWO01")


def finish(name, d, serial):
    """The end of a good eject: the disk is switched off and gone from the kernel."""
    end = ask(name, ANN, d, "PowerOff")
    left = wait(lambda: not os.path.exists(f"/sys/block/{d}"), 5)
    say(f"{name}-gone", "the disk's name after it", "still there" if left is None else f"gone after {left:.2f} s")
    return end


def close_all(name, serial, parts=1):
    d = ready(serial, parts)
    for n in range(1, int(parts) + 1):
        if mount_of(f"{d}{n}"):
            ask(f"{name}-close-{n}", ANN, f"{d}{n}", "Unmount")
    finish(f"{name}-eject", d, serial)


def writing():
    """Both volumes open, one written to, one with a folder held open."""
    d = ready("TWO01", 2)
    p1, p2 = (ask(f"pull-open-{n}", ANN, f"{d}{n}", "Mount")[1] for n in (1, 2))
    person(ANN, "holder", p1, "after", unit="after")
    person(ANN, "writer", p2, "pulled.bin", unit="writer")
    wait(lambda: "written 20 " in log_of(ANN, "writer"), 20)
    notes(pulled=[d, seq(d), p1, p2, time.time()])


def pulled():
    d, was, p1, p2, t0 = notes()["pulled"]
    gone = wait(lambda: not mount_of(f"{d}1") and not mount_of(f"{d}2"), 30)
    say("pull-mounts", "the two folders after the disk was pulled out",
        f"{'still mounted' if gone is None else 'unmounted by the disk service'}; "
        f"left behind: {[p for p in (p1, p2) if os.path.exists(p)]}")
    wait(lambda: "stopped" in log_of(ANN, "writer"), 15)
    say("pull-writer", "the program that was writing", log_of(ANN, "writer").splitlines()[-1])
    say("pull-held-folder", "a folder held open", log_of(ANN, "after").splitlines()[-1])
    ask_path("pull-late-close", ANN, f"{UD}/block_devices/{d}2", f"{d}2", "Unmount")
    say("pull-log", "the journal", journal(t0)[-400:])


def back():
    d, was, p1, p2, t0 = notes()["pulled"]
    t = time.time()
    now = ready("TWO01", 2)
    say("back-number", "the same disk put back", f"was {d} number {was}, is {now} number {seq(now)}")
    end, p, s = ask("back-open", ANN, f"{now}2", "Mount")
    say("back-kernel", "what the kernel says of it", kernel(t) or "nothing")
    acked = int((re.findall(r"kept (\d+)", log_of(ANN, "writer")) or ["0"])[-1])
    say("back-data", "what the program had been told is on the disk", person(ANN, "check", f"{p}/pulled.bin", acked)[1])
    say("back-held-folder", "the folder held since before", log_of(ANN, "after").splitlines()[-1])
    stop(ANN, "after")


def same_label():
    a, b = ready("AAA01"), ready("BBB01")
    pa, pb = (ask(f"same-open-{x}", ANN, f"{d}1", "Mount")[1] for x, d in (("a", a), ("b", b)))
    say("same-folders", "two disks named SAME", f"{pa} is {read(pa + '/who.txt')}; {pb} is {read(pb + '/who.txt')}")


def note_a():
    d = ready("AAA01")
    p = ask("stale-first-open", ANN, f"{d}1", "Mount")[1]
    st = os.stat(p)
    notes(a=[d, seq(d), p, st.st_dev, st.st_ino])


def settled():
    """Once nothing of a disk that was pulled out is mounted any more."""
    left = wait(lambda: not [x for x in read("/proc/self/mountinfo").splitlines() if "/run/media/" in x], 30)
    say("settled", "the folders of the disk that was pulled out", "still there" if left is None else "gone")


def stale():
    """Disk A is gone and B is there: what a request made for A does."""
    d, was, p, dev, ino = notes()["a"]
    now = ready("BBB01")
    say("stale-names", "A was, B is", f"{d} number {was}; {now} number {seq(now)}")
    if now != d:
        finish("stale-eject", now, "BBB01")
        return
    end, p2, _ = ask_path("stale-open", ANN, f"{UD}/block_devices/{d}1", f"{d}1 (meant for A)", "Mount")
    if end == "ok":
        st = os.stat(p2)
        say("stale-opened", "what was opened", f"{p2} holds {read(p2 + '/who.txt')}; the same path as A's: {p2 == p}; "
            f"the same device and folder number: {(st.st_dev, st.st_ino) == (dev, ino)}")
        ask("stale-close", ANN, f"{d}1", "Unmount")
    with open(f"/dev/{d}", "rb") as f:
        say("bound-refused", "the number of the disk that now has A's name, against A's",
            f"{number(f.fileno())} against {was}: {'the same' if str(number(f.fileno())) == was else 'gone'}")
    finish("stale-eject", d, "BBB01")


def number(fd):
    """The disk sequence number of an open device (BLKGETDISKSEQ)."""
    import fcntl
    n = array.array("Q", [0])
    fcntl.ioctl(fd, 0x80081280, n)
    return n[0]


def pin():
    d = ready("AAA01")
    sh(f"systemd-run --quiet --collect --unit=g29-pin -- python3 -I {ME} keep /dev/{d}")
    time.sleep(1)
    notes(pin=[d, seq(d)])


def pinned():
    d, was = notes()["pin"]
    now = ready("BBB01")
    say("pin-names", "A's device is held open while A goes and B comes", f"A was {d} number {was}; B is {now} number {seq(now)}")
    ask_path("pin-stale-open", ANN, f"{UD}/block_devices/{d}1", f"{d}1 (meant for A)", "Mount")
    sh("systemctl stop g29-pin")
    finish("pin-eject", now, "BBB01")


def read_only():
    d = ready("ROA01")
    say("readonly-listed", "a disk that cannot be written", show(d) + f"; the kernel: ro={read(f'/sys/block/{d}/ro')}")
    p = ask("readonly-open", ANN, f"{d}1", "Mount")[1]
    say("readonly-options", p, (mount_of(f"{d}1") or ["", "not mounted"])[1])
    say("readonly-write", "ann: a new file on it", person(ANN, "sh", f"echo x > {shlex.quote(p)}/new.txt")[1])
    close_all("readonly", "ROA01")


def odd():
    d = ready("ODD01", 2)
    say("odd-listed", "a damaged exFAT and an encrypted volume", show(d))
    t = time.time()
    ask("odd-open-damaged", ANN, f"{d}1", "Mount")
    say("odd-kernel", "the kernel", kernel(t) or "nothing")
    ask("odd-open-encrypted", ANN, f"{d}2", "Mount")
    ask("front-format", ANN, f"{d}1", "Format", type="vfat", label="NEW")
    finish("odd-eject", d, "ODD01")


def slow():
    """60 MB not written out yet, on a disk that takes 10 MB a second, and a
    program that reads and lets go in time: the second is for readers only."""
    d = ready("TWO01", 2)
    before = errors(d)
    p = ask("slow-open", ANN, f"{d}2", "Mount")[1]
    say("slow-write", "ann: 60 MB", person(ANN, "big", f"{p}/slow.bin", 60)[1])
    sh(f"rm -f {RUN}/{ANN}/closing")
    person(ANN, "holder", p, "lets-go", unit="lets-go")
    wait(lambda: "holds" in log_of(ANN, "lets-go"), 10)
    dev = read(f"/sys/block/{d}/dev")
    stats = f"/sys/kernel/debug/bdi/{dev}/stats"
    person(ANN, "closer", f"{UD}/block_devices/{d}2", 1.0, unit="closer")
    lines, t = [], time.monotonic()
    while mount_of(f"{d}2") or not log_of(ANN, "closer"):
        now = dict(re.findall(r"(\w+):\s+(\d+) kB", read(stats)))
        lines.append(f"{time.monotonic() - t:.0f} s: sent {int(read(f'/sys/block/{d}/stat', '0 ' * 9).split()[6]) // 2048} MB, "
                     f"waiting {now.get('BdiReclaimable', '?')} kB, under way {now.get('BdiWriteback', '?')} kB")
        if time.monotonic() - t > 90:
            break
        time.sleep(1)
    say("slow-progress", "each second: what can be read of the device", "; ".join(lines))
    say("slow-close", "ann: told, then closed; 1 s to let go", log_of(ANN, "closer"))
    say("slow-errors", "errors the disk has reported since it was opened", errors(d) - before)
    finish("slow-eject", d, "TWO01")


def bad():
    """A disk that fails to write one place in the middle."""
    d = ready("BAD01")
    p = ask("bad-open", ANN, f"{d}1", "Mount")[1]
    before, t = errors(d), time.time()
    say("bad-write", "ann: 80 MB", person(ANN, "big", f"{p}/bad.bin", 80)[1])
    ask("bad-close", ANN, f"{d}1", "Unmount")
    say("bad-errors", "errors the disk has reported since it was opened", errors(d) - before)
    say("bad-kernel", "the kernel", kernel(t) or "nothing")
    finish("bad-eject", d, "BAD01")


def whole():
    d = ready("TWO01", 2)
    p = ask("whole-open", ANN, f"{d}2", "Mount")[1]
    say("whole", "the 60 MB after the disk was pulled out right after the eject", person(ANN, "check", f"{p}/slow.bin", 60)[1])


def cut():
    """The same, and the disk is pulled out while its volume is being closed."""
    d = ready("TWO01", 2)
    p = ask("cut-open", ANN, f"{d}2", "Mount")[1]
    say("cut-write", "ann: 60 MB", person(ANN, "big", f"{p}/cut.bin", 60)[1])
    person(ANN, "closer", f"{UD}/block_devices/{d}2", 1.0, unit="closer")
    time.sleep(1.5)
    notes(cut=[d, seq(d)])


def cut_after():
    d, was = notes()["cut"]
    wait(lambda: log_of(ANN, "closer"), 60)
    say("cut-close", "ann: the close that was under way when the disk was pulled out", log_of(ANN, "closer") or "no answer in 60 s")
    say("cut-disk", "the disk", f"{'there' if os.path.exists(f'/sys/block/{d}') else 'gone'}; {mounted(f'{d}2')}")
    ask_path("cut-eject", ANN, f"{UD}/block_devices/{d}2", f"{d}2", "Unmount")


def cut_back():
    t = time.time()
    d = ready("TWO01", 2)
    p = ask("cut-reopen-slow", ANN, f"{d}2", "Mount")[1]
    say("cut-kernel", "the kernel", kernel(t) or "nothing")
    say("cut-data", "the 60 MB", person(ANN, "check", f"{p}/cut.bin", 60)[1])


def portal():
    """One file handed to an app through the document portal: what makes the
    portal let go of the volume once the app has."""
    d = ready("TWO01", 2)
    p = mounted(f"{d}2")
    path, volume = f"{p}/report.txt", f"{UD}/block_devices/{d}2"
    doc = hand("portal-hand", path)
    if not doc:
        return
    person(ANN, "holder", doc, "stays-file", unit="reader")
    wait(lambda: "holds" in log_of(ANN, "reader"), 10)
    say("portal-holders", "ann: who holds the volume while an app has the file open", person(ANN, "holders", os.stat(p).st_dev)[1])
    ask("portal-close-open", ANN, f"{d}2", "Unmount")
    stop(ANN, "reader")
    say("portal-close-after", "ann: told, then closed, once the app has let go", person(ANN, "closer", volume, 1.0)[1])
    # The same file handed to the same app again: its grant is renewed.
    hand("portal-renew", path)
    grant("portal-renewed", doc)
    hand("portal-renew-2", path)
    say("portal-close-renewed", "ann: the same, right after the grant is renewed", person(ANN, "closer", volume, 1.0)[1])
    # As rouge-portal does it (desktop/portal/src/disks.rs): with no right added.
    if not mount_of(f"{d}2"):
        ask("portal-reopen-0", ANN, f"{d}2", "Mount")
    grant("portal-same", hand("portal-hand-1", path))
    rc, o = person(ANN, "sh", "busctl --user call org.freedesktop.portal.Documents /org/freedesktop/portal/documents "
                   f"org.freedesktop.portal.Documents GrantPermissions ssas {doc.split('/')[-2]} {APP} 0")
    say("portal-same-call", "ann: gives the app's grant again, with no right", f"{rc} {o}")
    say("portal-close-same", "ann: closed right after it", person(ANN, "closer", volume, 1.0)[1])
    if not mount_of(f"{d}2"):
        ask("portal-reopen", ANN, f"{d}2", "Mount")
    grant("portal-same-after", doc)
    take_back("portal-take-back", path)
    doc = hand("portal-hand-2", path)
    grant("portal-read", doc)
    take_back("portal-take-back-2", path)
    say("portal-close-taken", "ann: the same, once the file is taken back from the portal", person(ANN, "closer", volume, 1.0)[1])
    grant("portal-after", doc)
    if not mount_of(f"{d}2"):
        ask("portal-reopen-2", ANN, f"{d}2", "Mount")


def take_back(name, path):
    say(name, f"ann: takes {os.path.basename(path)} back from the portal",
        person(ANN, "sh", f"flatpak document-unexport {shlex.quote(path)} 2>&1")[1])


def behind():
    """Bob comes to the front; Ann's volume is open behind him."""
    d = ready("TWO01", 2)
    p = mounted(f"{d}2")
    person(ANN, "writer", p, "behind.bin", unit="writer")
    front(BOB)
    time.sleep(1)
    one = log_of(ANN, "writer").splitlines()[-1]
    time.sleep(1)
    say("change-writer", "ann, now behind: her copy", f"{one}; 1 s later {log_of(ANN, 'writer').splitlines()[-1]}")
    say("change-reads", f"bob, in front: ls {p}", person(BOB, "sh", f"ls {shlex.quote(p)}")[1])
    ask("change-close", BOB, f"{d}2", "Unmount")
    ask("change-eject", BOB, d, "PowerOff")
    ask("change-behind-open", ANN, f"{d}1", "Mount")
    stop(ANN, "writer")
    ask("change-behind-close", ANN, f"{d}2", "Unmount")
    ask("change-front-open", BOB, f"{d}1", "Mount")
    ask("change-front-close", BOB, f"{d}1", "Unmount")
    front(ANN)
    finish("change-eject-end", d, "TWO01")


# The base's text files (os/files/disks-rights), each with what is laid over it
# to try the image without it.
FILES = {
    "udev": ("/usr/lib/udev/rules.d/75-rouge-disks.rules", "# nothing\n"),
    "polkit": ("/usr/share/polkit-1/rules.d/60-rouge-disks.rules", "// nothing\n"),
    "options": ("/etc/udisks2/mount_options.conf", "[defaults]\n"),
    "bus": ("/usr/share/dbus-1/system.d/rouge-disks.conf", '''<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN" "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <policy user="root"><allow own="org.freedesktop.UDisks2"/></policy>
  <policy context="default"><allow send_destination="org.freedesktop.UDisks2"/></policy>
</busconfig>
'''),
}


def read_again():
    rc, o = sh("udevadm control --reload && systemctl reset-failed polkit udisks2; systemctl restart polkit && systemctl try-restart udisks2 && "
               "busctl call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus ReloadConfig")
    if rc:
        say("broken files", "the text files read again", f"{rc} {o}")


def without(*names):
    """The image as it would be without these of its text files."""
    for name in names:
        path, nothing = FILES[name]
        cover = f"{RUN}/no-{name}"
        with open(cover, "w") as f:
            f.write(nothing)
        os.chmod(cover, 0o644)
        rc, o = sh(f"mount --bind {cover} {path}")
        if rc:
            say("broken files", f"without {path}", o)
    read_again()


def with_files(*names):
    for name in names or FILES:
        rc, o = sh(f"umount {FILES[name][0]}")
        if rc:
            say("broken files", f"with {FILES[name][0]} again", o)
    read_again()


def rights():
    """Each text file by what is different without it."""
    d = ready("AAA01")
    persist = os.path.realpath(f"/sys/block/{d}") + "/../../../../../../power/persist"

    def bus(name):
        say(name, "ann: lists every disk of the computer", f"{len(objects(ANN))} objects")

    def polkit(name):
        if form_open(name, f"{d}1")[0] == "ok":
            form_close(f"{name}-close", f"{d}1")

    def options(name):
        if form_open(name, f"{d}1", options="exec")[0] == "ok":
            form_close(f"{name}-close", f"{d}1")

    def udev(name):
        with open(persist, "w") as f:
            f.write("1")
        sh(f"udevadm trigger --settle /dev/{d} /dev/{d}1")
        raw = sh(f"setpriv --reuid={SERVICE} --regid={SERVICE} --clear-groups head -c 512 /dev/{d} 2>/dev/null | wc -c")[1]
        folders = []
        for n in (1, 2):
            folders.append(form_open(f"{name}-open-{n}", f"{d}1")[1])
            form_close(f"{name}-close-{n}", f"{d}1")
        say(name, "raw bytes the service reads; the second opening's folder; whether the kernel guesses after a sleep",
            f"{raw}; {'new' if folders[0] != folders[1] else 'the same'}; {read(persist)}")

    for name, probe in (("bus", bus), ("polkit", polkit), ("options", options), ("udev", udev)):
        probe(f"right-{name}-with")
        without(name)
        ready("AAA01")
        probe(f"right-{name}-without")
        with_files(name)
        ready("AAA01")
    sh(f"udevadm trigger --settle /dev/{d} /dev/{d}1")
    say("right-folder", "the folder of the service's files", sh("stat -c '%U %G %a' /run/rouge/disks")[1])


def form_open(name, dev, **options):
    """A volume opened as the service would: looked at again, so that its folder
    gets a new name, then opened for Ann."""
    ask(f"{name}-look", "service", dev, "Rescan")
    return ask(name, "service", dev, "Mount", **{"as-user": ANN, **options})[:2]


def form_close(name, dev, limit=5):
    t = time.monotonic()
    while True:
        end = ask(name, "service", dev, "Unmount")[0]
        if end != "DeviceBusy" or time.monotonic() - t > limit:
            return end
        time.sleep(0.5)


def form():
    """A disk under the image's text files, asked as the service's user."""
    d = ready("AAA01")
    ask("form-person-open", ANN, f"{d}1", "Mount")
    if form_open("form-exec", f"{d}1", options="exec")[0] == "ok":
        form_close("form-exec-close", f"{d}1")
    end, p = form_open("form-open", f"{d}1")
    if end == "ok":
        m = mount_of(f"{d}1") or ("", "", "")
        st, f = os.stat(p), os.stat(f"{p}/who.txt")
        say("form-options", p, f"{m[2]} {m[1]}; Ann's {st.st_uid == uid(ANN)}, folder {st.st_mode & 0o777:o}, file {f.st_mode & 0o777:o}")
        say("form-label", "the disk's own label", props(f"{d}1").get("ROUGE_LABEL"))
        say("form-reads", "ann: reads and writes there", person(ANN, "sh", f"cat {p}/who.txt && echo x > {p}/new.txt && echo wrote")[1])
        say("form-run", "ann: runs a program from it", person(ANN, "sh", f"cp /usr/bin/true {p}/true; {p}/true && echo ran")[1])
    ask("form-format", "service", f"{d}1", "Format", type="empty")
    inside = os.path.basename(os.path.realpath("/dev/disk/by-id/virtio-IN01"))
    ask("form-internal", "service", inside, "Mount", **{"as-user": ANN})
    for what, cmd in (("form-raw-read", f"wc -c < <(head -c 512 /dev/{d})"), ("form-raw-write", f"dd if=/dev/zero of=/dev/{d} count=1"),
                      ("form-raw-internal", f"wc -c < <(head -c 512 /dev/{inside})")):
        say(what, f"service: {cmd}", sh(f"setpriv --reuid={SERVICE} --regid={SERVICE} --clear-groups bash -c {shlex.quote(cmd)}")[1])
    form_close("form-close", f"{d}1")
    again = form_open("form-again", f"{d}1")[1]
    say("form-again-name", "the folder's name at the second opening of the same disk", "new" if again != p else "the same")


# What the service's unit will have: its own user, no capability, no root, and of
# the devices only the disks, to read.
UNIT = ("-p CapabilityBoundingSet= -p AmbientCapabilities= -p NoNewPrivileges=yes -p ProtectSystem=strict -p PrivateTmp=yes "
        "-p PrivateNetwork=yes -p RestrictAddressFamilies=AF_UNIX -p DevicePolicy=closed -p 'DeviceAllow=block-sd r' "
        "-p SystemCallFilter=@system-service -p 'SystemCallFilter=~@privileged' -p SystemCallErrorNumber=EPERM")


def last(name, d):
    """The last step before a disk may be taken out, as the service would do it."""
    rc, o = sh(f"systemd-run --quiet --wait --pipe --collect --uid={SERVICE} --gid={SERVICE} {UNIT} -- python3 -I {ME} last {d}")
    say(name, "service: alone on the disk, writes out what is left", o or rc)


def sequence(serial, megabytes):
    """A whole eject as the service would do it, with nothing but its own rights."""
    d, name = ready(serial), f"sequence-{serial.lower()}"
    p = form_open(f"{name}-open", f"{d}1")[1]
    before = errors(d)
    person(ANN, "sh", f"rm -f {p}/*.bin; sync -f {p}")
    say(f"{name}-write", f"ann: {megabytes} MB", person(ANN, "big", f"{p}/last.bin", megabytes)[1])
    last(f"{name}-while-open", d)
    form_close(f"{name}-close", f"{d}1")
    last(f"{name}-last", d)
    say(f"{name}-errors", "errors the disk has reported since it was opened", errors(d) - before)
    ask(f"{name}-eject", "service", d, "PowerOff")
    left = wait(lambda: not os.path.exists(f"/sys/block/{d}"), 5)
    say(f"{name}-gone", "the disk's name after it", "still there" if left is None else "gone")


def plain():
    """A stick without a table of partitions, as many are."""
    d = ready("PLN01", 0)
    say("plain-known", "what is on the disk itself", props(d).get("ID_FS_USAGE"))
    end, p = form_open("plain-open", d)
    if end == "ok":
        say("plain-reads", "ann: reads it", person(ANN, "sh", f"cat {p}/who.txt")[1])
        form_close("plain-close", d)
    last("plain-last", d)
    ask("plain-eject", "service", d, "PowerOff")


def hand(name, path):
    """Ann hands one file to an app through the document portal; the app's path."""
    rc, o = person(ANN, "sh", f"flatpak document-export --app={APP} -r {shlex.quote(path)} 2>&1")
    doc = (re.findall(r"/run/user/\S+", o) or [""])[-1].replace("/doc/", f"/doc/by-app/{APP}/", 1)
    say(name, f"ann: hands {os.path.basename(path)} to an app", doc or o)
    return doc


def grant(name, doc):
    rc, o = person(ANN, "sh", f"cat {shlex.quote(doc or '/none')} 2>&1")
    say(name, "the app reads the file it was handed", f"reads: {o[3:]}" if o.startswith("0:") else f"ended: {o.rsplit(': ', 1)[-1]}")


def grant_first():
    """Files of the first disk handed over: one is read, one is not."""
    d = ready("AAA01")
    if not mount_of(f"{d}1"):
        form_open("grant-open", f"{d}1")
    p = mounted(f"{d}1")
    unread, was_read = hand("grant-unread", f"{p}/report.txt"), hand("grant-read", f"{p}/who.txt")
    grant("grant-works", was_read)
    notes(grants=[unread, was_read, p])


def grant_next():
    """The next disk is there: same label, same names of files."""
    unread, was_read, p = notes()["grants"]
    d = ready("BBB01")
    now = form_open("grant-next-open", f"{d}1")[1]
    say("form-next", "the folder of the last disk, and of this one with the same label", f"{p}; {now}")
    grant("grant-unread-next", unread)
    grant("grant-read-next", was_read)
    fresh = hand("grant-fresh", f"{now}/report.txt")
    grant("grant-fresh-works", fresh)
    grant("grant-unread-after-fresh", unread)
    grant("grant-read-after-fresh", was_read)
    # The same disk closed and opened again, with one file still handed over.
    kept = hand("grant-kept", f"{now}/who.txt")
    take_back("grant-take-back", f"{now}/report.txt")
    form_close("grant-close", f"{d}1")
    third = form_open("grant-reopen", f"{d}1")[1]
    say("grant-reopen-name", "the folder's name at the second opening", "new" if third != now else "the same")
    grant("grant-kept-reopened", kept)
    grant("grant-fresh-reopened", fresh)
    grant("grant-newest-works", hand("grant-newest", f"{third}/who.txt"))
    take_back("grant-newest-back", f"{third}/who.txt")
    form_close("grant-last-close", f"{d}1")
    ask("grant-eject", "service", d, "PowerOff")


def sleep_open(case):
    d = ready("AAA01")
    if not mount_of(f"{d}1"):
        form_open(f"{case}-open", f"{d}1")
    person(ANN, "holder", mounted(f"{d}1"), "after", unit="after")
    say(f"{case}-rule", "whether the kernel guesses after a sleep (power/persist)",
        read(os.path.realpath(f"/sys/block/{d}") + "/../../../../../../power/persist"))
    notes(sleep=[d, seq(d), mounted(f"{d}1"), int(read("/sys/power/suspend_stats/success", "0"))])


def slept(case):
    """After the wake: is the volume what it was."""
    d, was, p, n = notes()["sleep"]
    time.sleep(3)
    say(f"{case}-slept", "sleeps since then", int(read("/sys/power/suspend_stats/success", "0")) - n)
    now = ready("AAA01")
    say(f"{case}-number", "the disk", f"was {d} number {was}; is {now} number {seq(now)}: {'the same' if seq(now) == was else 'a new attachment'}")
    say(f"{case}-folder", "the volume that was open", f"{'mounted' if p in read('/proc/self/mountinfo') else 'gone'}; "
        f"the folder is {'there' if os.path.exists(p) else 'removed'}")
    say(f"{case}-held", "ann's program, which held the folder", log_of(ANN, "after").splitlines()[-1])
    stop(ANN, "after")
    if mount_of(f"{now}1"):
        form_close(f"{case}-close", f"{now}1")


def users_of_udisks():
    rc, o = sh("grep -rlsa 'org.freedesktop.UDisks2' /usr/bin /usr/libexec /usr/lib --exclude-dir=firmware "
               "--exclude-dir=modules --exclude-dir=locale 2>/dev/null | head -40", timeout=280)
    say("who-speaks-to-it", "files of the image that name the disk service", " ".join(o.split()))


def signout():
    """Ann signs out while 60 MB wait for a slow disk."""
    d = ready("TWO01", 2)
    p = ask("signout-open", ANN, f"{d}2", "Mount")[1]
    say("signout-write", "ann: 60 MB", person(ANN, "big", f"{p}/out.bin", 60)[1])
    t = time.monotonic()
    rc, o = sh(f"rouge-accounts signout {ANN}", timeout=200)
    say("signout", "ann signs out", f"{rc} after {time.monotonic() - t:.1f} s")
    say("signout-left", "her volume after it", f"{mounted(f'{d}2')}; still to write: "
        + str(dict(re.findall(r"(Dirty|Writeback):\s+(\d+ kB)", read("/proc/meminfo")))))
    front(BOB)
    ask("signout-bob-close", BOB, f"{d}2", "Unmount")
    t = time.monotonic()
    rc, o = sh(f"umount {shlex.quote(p)}", timeout=200)
    say("signout-root-close", "root closes it", f"{rc} {o} after {time.monotonic() - t:.1f} s")
    ask("signout-bob-eject", BOB, d, "PowerOff")


# --- the roles --------------------------------------------------------------

def role_call(path, method, options):
    print(json.dumps(ask_udisks(path, method, json.loads(options))), flush=True)


def role_closer(path, limit):
    """What the service would do for one volume: tell, then try to close it until
    LIMIT, which ends the trying and never a close that is under way."""
    t = time.monotonic()
    open(f"{RUN}/{pwd.getpwuid(os.getuid()).pw_name}/closing", "w").close()
    tries = []
    while True:
        end, text, s = ask_udisks(path, "Unmount", {})
        tries.append(s)
        if end != "DeviceBusy" or time.monotonic() - t >= float(limit):
            break
        time.sleep(0.1)
    print(f"{end}: {text} after {time.monotonic() - t:.2f} s, {len(tries)} tries, the longest {max(tries)} s", flush=True)


def role_holder(path, mode):
    """Holds a folder or a file open: `stays`, `lets-go` 0.3 s after `closing` is
    told, or `after` looks at the folder again each second."""
    fd = os.open(path, os.O_RDONLY)
    print("holds", flush=True)
    while True:
        if mode == "lets-go" and os.path.exists(f"{RUN}/{pwd.getpwuid(os.getuid()).pw_name}/closing"):
            time.sleep(0.3)
            os.close(fd)
            print("let go", flush=True)
            return
        if mode == "after":
            try:
                got = os.open("who.txt", os.O_RDONLY, dir_fd=fd)
                what = os.read(got, 100).decode().strip()
                os.close(got)
            except OSError as e:
                what = os.strerror(e.errno)
            print(f"who.txt from the held folder: {what}", flush=True)
            time.sleep(1)
        time.sleep(0.02)


def role_writer(folder, name):
    """A megabyte at a time, written out every ten: how far it came, and the error
    that ended it."""
    n = kept = 0
    try:
        with open(f"{folder}/{name}", "wb", buffering=0) as f:
            while n < 400:
                where = "write"
                f.write(block(n))
                n += 1
                if n % 10 == 0:
                    where = "writing out"
                    os.fsync(f.fileno())
                    kept = n
                    print(f"written {n} kept {kept}", flush=True)
                time.sleep(0.02)
    except OSError as e:
        print(f"stopped at {where}: {os.strerror(e.errno)}; written {n} MB, kept {kept}", flush=True)
        return
    print(f"stopped at its end; written {n} MB, kept {kept}", flush=True)


def block(n):
    return hashlib.sha256(str(n).encode()).digest() * 32768


def role_check(path, megabytes):
    good = 0
    try:
        with open(path, "rb") as f:
            while good < int(megabytes) and f.read(1 << 20) == block(good):
                good += 1
        print(f"{good} of {megabytes} MB whole; the file has {os.path.getsize(path)} bytes")
    except OSError as e:
        print(f"{good} of {megabytes} MB, then {os.strerror(e.errno)}")


def role_big(path, megabytes):
    """Handed to the system, and not written out."""
    t = time.monotonic()
    with open(path, "wb", buffering=0) as f:
        for n in range(int(megabytes)):
            f.write(block(n))
    print(f"handed over in {time.monotonic() - t:.1f} s")


def role_holders(dev):
    """The programs that hold something on a device, as far as this person sees."""
    found = set()
    for pid in filter(str.isdigit, os.listdir("/proc")):
        for link in glob.glob(f"/proc/{pid}/fd/*") + [f"/proc/{pid}/cwd", f"/proc/{pid}/root"]:
            try:
                if os.stat(link).st_dev == int(dev):
                    found.add(f"{read(f'/proc/{pid}/comm')} in {read(f'/proc/{pid}/cgroup').rsplit('/', 1)[-1]}")
            except OSError:
                pass
    print("; ".join(sorted(found)) or "nobody seen")


def role_watch(folder):
    print("watching", flush=True)
    while True:
        for p in glob.glob(f"{folder}/*/who.txt"):
            print(f"sees {p}: {read(p)}", flush=True)
            return
        time.sleep(0.1)


def mount_id(fd):
    """The kernel's number of a mount, never used again (statx, STATX_MNT_ID_UNIQUE)."""
    buf = ctypes.create_string_buffer(256)
    libc = ctypes.CDLL(None, use_errno=True)
    if libc.statx(fd, b"", 0x1000, 0x4000, buf):
        return f"not read ({os.strerror(ctypes.get_errno())})"
    return struct.unpack_from("<Q", buf, 0x90)[0]


def role_hand(sock, path, then):
    fd = os.open(path, os.O_PATH | os.O_DIRECTORY)
    with socket.socket(socket.AF_UNIX) as s:
        s.connect(sock)
        socket.send_fds(s, [str(mount_id(fd)).encode()], [fd])
        s.recv(1)
    os.close(fd)
    if then == "stay":
        time.sleep(600)


def role_receive(sock, path):
    with socket.socket(socket.AF_UNIX) as s:
        s.bind(sock)
        os.chmod(sock, 0o666)
        s.listen(1)
        c, _ = s.accept()
        with c:
            said, fds, _, _ = socket.recv_fds(c, 100, 1)
            own = os.open(path, os.O_PATH | os.O_DIRECTORY)
            got = os.open("who.txt", os.O_RDONLY, dir_fd=fds[0])
            what = os.read(got, 100).decode().strip()
            os.close(got)
            text = f"holds it, reads {what}; its mount {mount_id(fds[0])}, the mount at the path {mount_id(own)}"
            os.close(own)
            c.sendall(b"x")
    print(text, flush=True)
    time.sleep(600)


def role_last(d):
    def flushes():
        return int(read(f"/sys/block/{d}/stat").split()[15])
    rights = re.search(r"CapEff:\s+(\S+)", read("/proc/self/status"))[1]
    who, cache = f"user {os.getuid()}, capabilities {rights}", read(f"/sys/block/{d}/queue/write_cache").strip()
    try:
        fd = os.open(f"/dev/{d}", os.O_RDONLY | os.O_EXCL)
    except OSError as e:
        print(f"{who}; not alone: {os.strerror(e.errno)}")
        return
    before, t = flushes(), time.monotonic()
    try:
        os.fsync(fd)
        end = "written out"
    except OSError as e:
        end = f"not written out: {os.strerror(e.errno)}"
    print(f"{who}; alone on number {number(fd)}; {end} in {time.monotonic() - t:.2f} s; {cache}, flushes sent: {flushes() - before}")


def role_keep(device):
    fd = os.open(device, os.O_RDONLY)
    time.sleep(600)
    os.close(fd)


def role_sh(cmd):
    rc, o = sh(cmd)
    print(f"{rc}: {o}")


if __name__ == "__main__":
    what, args = sys.argv[1], sys.argv[2:]
    name = what.replace("-", "_")
    (globals().get(f"role_{name}") or globals()[name])(*args)
