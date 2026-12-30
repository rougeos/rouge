#!/usr/bin/env python3
"""G29's part in the guest (task T2034): external disks through the service
rouge-disks (os/services/disks), asked as Files asks. Before that, two cases of
the disk service underneath (udisks) as it comes, which show why there is a
service in front of it.

Run as root: `external-disks-guest.py CASE [ARGS]`; the host plugs the disks in
and pulls them out between the cases (os/tests/integrity.py, t_external_disks).
Each result is a line `NAME | what was asked | what came back`.

Ann is at the screen and Bob is signed in behind her. Their programs run as
units of their service manager, as Files does. Disks are told by their serial
numbers. The roles at the end (`service`, `holder`, ...) run as one of the two.
"""

import array
import fcntl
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
import threading
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guest_lib  # noqa: E402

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


def own_number(name, d):
    """The number with which udisks tells of a disk and of each of its partitions: it
    comes as one of the links that systemd's rules give a device at each event."""
    table, own, mine = f"{UD}/block_devices/{d}", seq(d), {}

    def known():
        mine.clear()
        for p, o in sorted(objects().items()):
            if p == table or o.get("org.freedesktop.UDisks2.Partition", {}).get("Table") == table:
                links = [re.search(r"^/dev/disk/by-diskseq/(\d+)(-part\d+)?$", x) for x in o[BLOCK].get("Symlinks", [])]
                mine[os.path.basename(p)] = [m[1] for m in links if m]
        return mine and all(n == [own] for n in mine.values())
    wait(known, 5)
    say(f"{name}-number", "the disk's number, as udisks has it", ", ".join("its own" if n == [own] else f"{x} {n} and not {own}" for x, n in mine.items()))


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


def errors(d):
    """How many commands the disk has answered with an error (told to everybody)."""
    return int(read(f"/sys/block/{d}/device/ioerr_cnt", "0"), 16)


def refused_question(d):
    """Asks the disk something it does not know. It counts that as an error, and
    nothing is written."""
    question, answer = array.array("B", [0xC1, 0, 0, 0, 0, 0]), array.array("B", bytes(32))
    head = bytearray(struct.pack("@iiBBHIPPPIIiPBBBBHHiII", ord("S"), -1, len(question), len(answer), 0, 0, 0, question.buffer_info()[0],
                                 answer.buffer_info()[0], 5000, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0))
    with open(f"/dev/{d}", "rb") as f:
        fcntl.ioctl(f, 0x2285, head)  # SG_IO


# --- the people, the disks -----------------------------------------------------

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


def internal():
    """A disk inside the computer that nothing uses yet."""
    d = os.path.basename(os.path.realpath("/dev/disk/by-id/virtio-IN01"))
    rc, o = sh(f"mkfs.exfat -L INTERNAL /dev/{d}1 && udevadm trigger --settle /dev/{d}1")
    listed = wait(lambda: FS in objects().get(f"{UD}/block_devices/{d}1", {}), 10, 0.2)
    say("internal-listed", "a disk inside the computer", f"made {rc}, {'no ' if listed is None else ''}file system")
    ask("internal-open", ANN, f"{d}1", "Mount")
    ask("internal-format", ANN, f"{d}1", "Format", type="empty")


def hand(name, path):
    """Ann hands one file to an app through the document portal; the app's path."""
    rc, o = person(ANN, "sh", f"flatpak document-export --app={APP} -r {shlex.quote(path)} 2>&1")
    doc = (re.findall(r"/run/user/\S+", o) or [""])[-1].replace("/doc/", f"/doc/by-app/{APP}/", 1)
    say(name, f"ann: hands {os.path.basename(path)} to an app", doc or o)
    return doc


def grant(name, doc):
    rc, o = person(ANN, "sh", f"cat {shlex.quote(doc or '/none')} 2>&1")
    say(name, "the app reads the file it was handed", f"reads: {o[3:]}" if o.startswith("0:") else f"ended: {o.rsplit(': ', 1)[-1]}")


# --- why there is a service: the disk service as it comes --------------------
# Without the base's text files. When a new udisks changes one of these
# answers, look at what the service does because of it.

def raw_bad():
    """A disk that fails to write one place in the middle."""
    d = ready("BAD01")
    p = ask("raw-bad-open", ANN, f"{d}1", "Mount")[1]
    before = errors(d)
    say("raw-bad-write", "ann: 80 MB", person(ANN, "big", f"{p}/bad.bin", 80)[1])
    ask("raw-bad-close", ANN, f"{d}1", "Unmount")
    say("raw-bad-errors", "errors the disk has reported since it was opened", errors(d) - before)
    raw_eject("raw-bad-eject", d)


def raw_eject(name, d):
    ask(name, ANN, d, "PowerOff")
    left = wait(lambda: not os.path.exists(f"/sys/block/{d}"), 5)
    say(f"{name}-gone", "the disk's name after it", "still there" if left is None else "gone")


def raw_portal():
    """A file handed to an app. The app has looked at it and is gone, and the
    document portal still holds the volume, until the app's grant is given again."""
    d = ready("TWO01", 2)
    ask("raw-portal-open", ANN, f"{d}2", "Mount")
    p, volume = mounted(f"{d}2"), f"{UD}/block_devices/{d}2"
    doc = hand("raw-portal-hand", f"{p}/report.txt")
    grant("raw-portal-read", doc)
    say("raw-portal-without", "ann: closed, with the app gone", person(ANN, "closer", volume, 1.0)[1])
    rc, o = person(ANN, "sh", "busctl --user call org.freedesktop.portal.Documents /org/freedesktop/portal/documents "
                   f"org.freedesktop.portal.Documents GrantPermissions ssas {(doc or '//').split('/')[-2]} {APP} 0")
    say("raw-portal-call", "ann: gives the app's grant again, with no right", f"{rc} {o}")
    say("raw-portal-with", "ann: closed right after it", person(ANN, "closer", volume, 1.0)[1])
    raw_eject("raw-portal-eject", d)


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


def without(*names, instead=None):
    """The image as it would be without these of its text files, or with another
    text in one's place."""
    for name in names:
        path, nothing = FILES[name]
        cover = f"{RUN}/no-{name}"
        with open(cover, "w") as f:
            f.write(instead or nothing)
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


def replug(d):
    """The disk as if it had been pulled out and put back: its device is made anew."""
    port = os.path.realpath(f"/sys/block/{d}/../../../../../..")
    serial = props(d).get("ID_SERIAL_SHORT")
    for on in "01":
        with open(f"{port}/authorized", "w") as f:
            f.write(on)
        wait(lambda: os.path.exists(f"/sys/block/{d}") == (on == "1"), 10)
    return ready(serial)


def rights():
    """Each text file by what is different without it."""
    d = ready("AAA01")

    def bus(name):
        say(name, "ann: lists every disk of the computer", f"{len(objects(ANN))} objects")

    def polkit(name):
        if form_open(name, f"{d}1")[0] == "ok":
            form_close(f"{name}-close", f"{d}1")

    def options(name):
        if form_open(name, f"{d}1", options="exec")[0] == "ok":
            form_close(f"{name}-close", f"{d}1")

    def udev(name):
        nonlocal d
        persist = os.path.realpath(f"/sys/block/{d}/../../../../../../power/persist")
        with open(persist, "w") as f:
            f.write("1")
        d = replug(d)
        raw = sh(f"setpriv --reuid={SERVICE} --regid={SERVICE} --clear-groups head -c 512 /dev/{d} 2>/dev/null | wc -c")[1]
        folders = []
        for n in (1, 2):
            folders.append(form_open(f"{name}-open-{n}", f"{d}1")[1])
            form_close(f"{name}-close-{n}", f"{d}1")
        say(f"{name}-device", "whose the device is", sh(f"stat -c '%U %G %a' /dev/{d}")[1])
        say(name, "raw bytes the service reads; the second opening's folder; whether the kernel guesses after a sleep",
            f"{raw}; {'new' if folders[0] != folders[1] else 'the same'}; {read(persist)}")

    for name, probe in (("bus", bus), ("polkit", polkit), ("options", options), ("udev", udev)):
        probe(f"right-{name}-with")
        without(name)
        ready("AAA01")
        probe(f"right-{name}-without")
        with_files(name)
        ready("AAA01")
    d = replug(d)


def form():
    """What the service's user may do beyond what the service does."""
    d = ready("AAA01")
    inside = os.path.basename(os.path.realpath("/dev/disk/by-id/virtio-IN01"))
    ask("form-person-open", ANN, f"{d}1", "Mount")
    end, p = form_open("form-open", f"{d}1")
    if end == "ok":
        m = mount_of(f"{d}1") or ("", "", "")
        st, f = os.stat(p), os.stat(f"{p}/who.txt")
        say("form-options", p, f"{m[2]} {m[1]}; Ann's {st.st_uid == uid(ANN)}, folder {st.st_mode & 0o777:o}, file {f.st_mode & 0o777:o}")
        say("form-run", "ann: runs a program from it", person(ANN, "sh", f"cp /usr/bin/true {p}/true; {p}/true && echo ran")[1])
    ask("form-format", "service", f"{d}1", "Format", type="empty")
    ask("form-internal", "service", f"{inside}1", "Mount", **{"as-user": ANN})
    for what, cmd in (("form-raw-read", f"wc -c < <(head -c 512 /dev/{d})"), ("form-raw-write", f"dd if=/dev/zero of=/dev/{d} count=1"),
                      ("form-raw-internal", f"wc -c < <(head -c 512 /dev/{inside})")):
        say(what, f"service: {cmd}", sh(f"setpriv --reuid={SERVICE} --regid={SERVICE} --clear-groups bash -c {shlex.quote(cmd)}")[1])
    form_close("form-close", f"{d}1")


# --- the service -------------------------------------------------------------

def state(user):
    """A person's file, or None when there is none."""
    try:
        return json.loads(read(f"/run/rouge/disks/{uid(user)}/state.json"))
    except ValueError:
        return None


def of(user, what, a):
    """The entry of the attachment A in one of the lists of a person's file."""
    return next((x for x in (state(user) or {}).get(what, []) if x["attachment"] == a), None)


def boot():
    return read("/proc/sys/kernel/random/boot_id")[:8]


def plugged(serial, parts=1, user=ANN):
    """The kernel's name of a disk and its attachment, once USER's file has it."""
    d = ready(serial, parts)
    a = f"{boot()}-{seq(d)}"
    if wait(lambda: len((of(user, "disks", a) or {"volumes": []})["volumes"]) >= max(int(parts), 1), 15) is None:
        say(f"broken {serial}", f"{user}'s file has the disk {a}", json.dumps(state(user)))
    return d, a


def label(x):
    return f"{x.get('name', {}).get('text', '-')} {x['number']}"


def whether(x):
    """Whether the whole disk can be taken out, in the file's word."""
    return x.get("taking_out", {}).get("now", "no word")


def shown(x):
    """A disk of the file in one line."""
    if x is None:
        return "not listed"
    parts = [f"{x['kind']}, {label(x)}, {whether(x)}"]
    parts += [f"also open for {', '.join(x['also_open_for'])}"] if x.get("also_open_for") else []
    parts += [f"closing for {x['closing']['asked_by']}"] if "closing" in x else []
    for v in x["volumes"]:
        more = f" ({v['read_only']})" if "read_only" in v else ""
        parts.append(f"{v['volume'].rsplit('-', 1)[1]} {label(v)} {v.get('file_system', '-')} {v['state']}{more}")
    return "; ".join(parts)


def ended(x):
    """An entry of `ejected`."""
    if x is None:
        return "no entry"
    busy = "".join(f" {v.rsplit('-', 1)[1]}" for v in x.get("busy", []))
    slept = ", after a sleep" if x.get("after_sleep") else ""
    who = f" ({x['asked_by_other']})" if "asked_by_other" in x else ""
    return f"{x['end']}{busy}{slept}, asked by {x['asked_by']}{who}, power {x.get('power', '-')}"


def vanished(x):
    if x is None:
        return "no entry"
    return f"was open {x['was_open']}, was writing {x['was_writing']}, during a sleep {x['during_sleep']}"


def told(o):
    """The answer that a role `service` has printed: (how it ended, what came)."""
    try:
        return tuple(json.loads(o.splitlines()[-1]))
    except (ValueError, IndexError):
        return f"not run: {o[-200:]}", {}


def words(end, got):
    more = [str(got[k]) for k in ("reason", "folder", "power", "read_only") if k in got]
    more += ["".join(v.rsplit("-", 1)[1] for v in got["volumes"])] if got.get("volumes") else []
    more += [f"held by {', '.join(got['held_by'])}"] if got.get("held_by") else []
    return " ".join([end, *more])


def call(name, who, method, **parameters):
    """One call to the service by WHO: printed, and returned as (end, what came)."""
    args = ("service", method, json.dumps(parameters))
    t = time.monotonic()
    rc, o = sh(" ".join(shlex.quote(a) for a in ("python3", "-I", ME, *args))) if who == "root" else person(who, *args)
    end, got = told(o)
    asked = " ".join(str(v).replace(boot(), "#") for v in parameters.values())
    say(name, f"{who}: {method} {asked}", f"{words(end, got)} ({time.monotonic() - t:.1f} s)")
    return end, got


def open_it(name, who, a, place=1):
    return call(name, who, "Open", volume=f"{a}-p{place}")[1].get("folder", "")


def eject(name, who, d, a):
    """A whole eject, with what the file says after it and whether the disk is gone."""
    end, got = call(name, who, "Eject", attachment=a)
    say(f"{name}-file", f"{who}'s file after it", f"{ended(of(who, 'ejected', a))}; {shown(of(who, 'disks', a))}")
    if got.get("power") == "off":
        left = wait(lambda: not os.path.exists(f"/sys/block/{d}"), 5)
        say(f"{name}-gone", "the disk's name", "still there" if left is None else "gone")
    return end, got


def unit():
    """The service as it runs, its files, and who is let in."""
    wait(lambda: state(ANN) and state(BOB), 15)
    pid = sh("systemctl show -P MainPID rouge-disks.service")[1]
    of_it = read(f"/proc/{pid}/status")
    say("unit", "the service", f"{sh('systemctl is-active rouge-disks.service')[1]}, user {sh(f'stat -c %U /proc/{pid}')[1]}, "
        f"capabilities {re.search(r'CapEff:.*?0*([0-9a-f]+)$', of_it, re.M)[1]}, "
        f"starts again {sh('systemctl show -P NRestarts rouge-disks.service')[1]}, threads {re.search(r'Threads:.(.*)', of_it)[1]}")
    say("unit-exposure", "systemd's own figure for it", sh("systemd-analyze security --no-pager rouge-disks.service | tail -1")[1])
    path = f"/run/rouge/disks/{uid(ANN)}"
    say("file-folder", path, sh(f"stat -c '%U %a' {path}")[1])
    say("file-own", "ann: reads her file", person(ANN, "sh", f"head -c 12 {path}/state.json")[1])
    say("file-other", "bob: reads it", person(BOB, "sh", f"cat {path}/state.json")[1])
    inside = "/dev/disk/by-id/virtio-IN01"
    say("file-inside", "disks in ann's file; the computer has two inside, one with a file system that nothing uses",
        f"{len((state(ANN) or {'disks': 'none'})['disks'])}; {props(os.path.basename(os.path.realpath(inside)) + '1').get('ID_FS_USAGE')}")
    # A signal is for whoever it is sent to: only udisks' and the sign-in service's may reach this one.
    name = next((x.split()[0] for x in sh("busctl --system --no-pager --no-legend list --unique")[1].splitlines() if x.split()[1:2] == [pid]), "none")
    since = int(time.time())
    person(ANN, "sh", f"busctl --system emit --destination={name} /x org.example.Stranger Word")
    kept = wait(lambda: "org.example.Stranger" in sh(f"journalctl -b -o cat --no-pager --since=@{since} | grep 'Rejected receive message'")[1], 5, 0.5)
    say("unit-stranger", "ann: a signal straight to the service", "not heard of" if kept is None else "kept from it by the bus")
    call("call-root", "root", "Open", volume="x")
    call("call-word", ANN, "Format", volume="x")
    call("call-extra", ANN, "Open", volume="x", force=True)
    call("call-nothing", ANN, "Open", volume="x")
    call("call-nothing-behind", BOB, "Open", volume="x")


VIEWS = "/run/rouge-disk-views/views"


def unit_views():
    """The small program that makes a second person's folder: who can ask it, and what it may do."""
    say("views-socket", "its folder and its socket", sh(f"stat -c '%U %a' {os.path.dirname(VIEWS)} {VIEWS}")[1])
    ask = f"python3 -I {ME} views 'make 1 1 {uid(ANN)} 7'"
    say("views-person", "ann: asks it", person(ANN, "views", f"make 1 1 {uid(ANN)} 7")[1])
    since = int(time.time())
    say("views-root", "root: asks it", sh(ask)[1])
    say("views-other-unit", "another unit of the service's own user: asks it", sh(f"systemd-run --quiet --wait --pipe --collect --uid={SERVICE} -- {ask}")[1])
    refused = lambda: sh(f"journalctl -b -o cat --no-pager --since=@{since} | grep -c 'a caller that is not rouge-disks.service'")[1]
    wait(lambda: refused() == "2", 5, 0.5)
    say("views-refused", "how often it says that it was somebody else", refused())
    show = lambda what: sh(f"systemctl show -P {what} rouge-disk-views@x.service")[1]
    say("views-rights", "its capabilities, and which namespaces", f"{show('CapabilityBoundingSet')}; {show('RestrictNamespaces')}")
    say("views-exposure", "systemd's own figure for it", sh("systemd-analyze security --no-pager rouge-disk-views@x.service | tail -1")[1])


def two():
    """Two volumes on one disk: who sees it, and who opens them."""
    d, a = plugged("TWO01", 2)
    say("two-file", "ann's file", shown(of(ANN, "disks", a)))
    own_number("two", d)
    say("two-file-behind", "bob's file", f"{len(state(BOB)['disks'])} disks")
    call("two-behind-open", BOB, "Open", volume=f"{a}-p1")
    call("two-behind-eject", BOB, "Eject", attachment=a)
    p = open_it("two-open-1", ANN, a, 1)
    say("two-again", "the same call again gives the same folder", open_it("two-open-1-again", ANN, a, 1) == p)
    open_it("two-open-2", ANN, a, 2)
    say("two-file-open", "ann's file", shown(of(ANN, "disks", a)))
    say("two-writes", "ann: reads and writes there", person(ANN, "sh", f"cat {p}/who.txt && echo x > {p}/new.txt && echo wrote")[1])
    say("two-behind-reads", f"bob: ls {p}", person(BOB, "sh", f"ls {shlex.quote(p)}")[1])


def said_first():
    """Every file takes back that the disk can be taken out before anything on it is
    opened. The opening is held for a moment: whoever says whether it may be does
    not answer."""
    d, a = plugged("AAA01")
    files = lambda: {whether(x) for x in (of(who, "disks", a) for who in (ANN, BOB)) if x}
    look = lambda: f"{' and '.join(sorted(files()))}, {'mounted' if mount_of(f'{d}1') else 'not mounted'}"
    before = look()
    sh("systemctl kill --signal=STOP polkit.service")
    person(ANN, "service", "Open", json.dumps({"volume": f"{a}-p1"}), unit="first")
    wait(lambda: files() == {"not_safe"}, 5)
    time.sleep(1)
    held = look()
    sh("systemctl kill --signal=CONT polkit.service")
    wait(lambda: log_of(ANN, "first"), 20)
    say("first-said", "before the opening, while it is held, after it", f"{before}; {held}; {look()}")
    say("first-open", "ann: the opening that was held", words(*told(log_of(ANN, "first"))))
    eject("first-eject", ANN, d, a)


def started_again(a):
    """The service's next process, and what ann's file says of the disk then."""
    sh("systemctl kill --signal=KILL rouge-disks.service")
    wait(lambda: state(ANN) is None, 5)
    wait(lambda: of(ANN, "disks", a), 20)
    return of(ANN, "disks", a)


def used():
    """A program of the system's has the disk for itself, and no volume is open."""
    d, a = plugged("AAA01")
    fd = os.open(f"/dev/{d}", os.O_RDONLY | os.O_EXCL)
    eject("used-eject", ANN, d, a)
    say("used-killed", "ann's file, from the service's next process", shown(started_again(a)))
    os.close(fd)
    eject("used-again", ANN, d, a)


def inside():
    """An environment of ann's has the open volume as a mount of its own, where
    nobody else sees it, and writes there after the volume was closed outside."""
    d, a = plugged("AAA01")
    p, log = open_it("inside-open", ANN, a), f"{RUN}/ann/inside.log"
    sh(f"systemd-run -q --collect --unit=g29-inside --slice=user-{uid(ANN)}-g29.slice --uid={uid(ANN)} --gid={uid(ANN)} -p StandardOutput=file:{log} -- "
       f"unshare -Urm --propagation private bash -c 'mkdir -p /tmp/g29 && mount --bind {p} /tmp/g29 && echo has it; "
       f"for i in $(seq 60); do sleep 0.5; echo $i > /tmp/g29/inside.txt && echo wrote; done'")
    wait(lambda: "has it" in read(log), 10)
    eject("inside-eject", ANN, d, a)
    n = read(log).count("wrote")
    more = wait(lambda: read(log).count("wrote") > n + 1, 10)
    say("inside-writes", "its writing after that, and ann's file then", f"{'goes on' if more is not None else 'stopped'}; {whether(of(ANN, 'disks', a))}")
    sh("systemctl stop g29-inside.service")
    say("inside-over", "when the environment has ended", whether(of(ANN, "disks", a)))
    eject("inside-again", ANN, d, a)


def open_fails():
    """An opening that is closed again at once, as its folder has an old name. The
    volume was open for a moment, and nobody knows what was written."""
    lines = read(FILES["udev"][0]).splitlines(keepends=True)
    without("udev", instead="".join(x for x in lines if not x.startswith('ENV{ID_FS_LABEL_ENC}="%c-')))
    d, a = plugged("AAA01")
    d = replug(d)
    a = plugged("AAA01")[1]
    before = whether(of(ANN, "disks", a))
    open_it("fails-open", ANN, a)
    x = of(ANN, "disks", a)
    say("fails-file", "ann's file, before it and after it", f"{before}; {shown(x)}")
    y = started_again(a)
    say("fails-killed", "the same, from the service's next process", shown(y))
    say("fails-since", "the number of that word", "a higher one" if y["taking_out"]["since"] > x["taking_out"]["since"] else "not a higher one")
    with_files("udev")


def rests(a):
    """What ann's file says of the first volume, and its opening."""
    v = (of(ANN, "disks", a) or {"volumes": [{}]})["volumes"][0]
    return v.get("state"), v.get("rest"), v.get("opening")


def word(name, a):
    """Ann's desktop agrees to the next rest, and a rest has ended."""
    say(f"{name}-word", "ann's desktop: it may rest", person(ANN, "word", f"{a}-p1")[1])
    wait(lambda: rests(a)[1] != "soon", 10)
    time.sleep(0.5)


def rest():
    """A volume that nobody uses is closed, but only at the word of its person's
    desktop, and while nothing holds it. (The desktop's own program that says the
    word is stopped for this: the test says it in its place.)"""
    sh(f"{as_user(ANN)} systemctl --user stop rouge-portal.service")
    d, a = plugged("AAA01")
    p = call("rest-open", ANN, "Open", volume=f"{a}-p1", rests=True)[1].get("folder", "")
    say("rest-file", "ann: writes 20 MB there", person(ANN, "big", f"{p}/rested.bin", 20)[1])
    before = rests(a)
    wait(lambda: rests(a)[1] == "soon", 30)
    wait(lambda: rests(a)[1] != "soon", 10)
    say("rest-silent", "a rest without a word of the desktop", f"{'as before' if rests(a) == before else rests(a)}, {whether(of(ANN, 'disks', a))}")
    person(ANN, "holder", p, "stays", unit="rest-holder")
    wait(lambda: "holds" in log_of(ANN, "rest-holder"), 10)
    word("rest-held", a)
    say("rest-held", "a rest while a program holds it", f"{'as before' if rests(a) == before else rests(a)}, {whether(of(ANN, 'disks', a))}")
    stop(ANN, "rest-holder")
    word("rest-free", a)
    wait(lambda: whether(of(ANN, "disks", a)) == "safe", 20)
    say("rest-closed", "a rest that nothing stands against", f"{' '.join(str(x) for x in rests(a)[:2])}, {'mounted' if mount_of(f'{d}1') else 'not mounted'}, {whether(of(ANN, 'disks', a))}, "
        f"{ended(of(ANN, 'ejected', a))}")
    notes(rested=a)


def rested():
    """The disk was pulled out while it rested, and is put in again."""
    say("rested-file", "ann's file of the disk that was pulled out", vanished(of(ANN, "vanished", notes()["rested"])))
    d, a = plugged("AAA01")
    say("rested-check", "the file system", sh(f"fsck.fat -n /dev/{d}1")[0])
    p = open_it("rested-open", ANN, a)
    say("rested-whole", "the 20 MB", person(ANN, "check", f"{p}/rested.bin", 20)[1])
    eject("rested-eject", ANN, d, a)
    sh(f"{as_user(ANN)} systemctl --user start rouge-portal.service")


# Left to itself, on each kind of file system that is opened: the label of its
# volume, and how it is checked (%s: the partition) before anything opens it.
# NTFS has no checker on the image, so it is asked what ntfs_dirty reads.
ALONE = {"vfat": ("RFAT", "fsck.fat -n %s", 20), "exfat": ("REXF", "fsck.exfat -n %s", 20),
         "ext4": ("REXT", "e2fsck -fn %s", 20), "ntfs": ("", None, 1)}  # the NTFS fixture is 2 MB


def alone_make(kind, serial):
    """A new stick for it. ext4 keeps owners: its top folder is ann's. And it is
    made whole at once, so that the kernel does not write its tables behind the
    first openings and hold up the rest."""
    d = disk_of(serial)
    wait(lambda: os.path.exists(f"/dev/{d}1"))
    label = ALONE[kind][0]
    mkfs = {"vfat": f"mkfs.vfat -n {label}", "exfat": f"mkfs.exfat -L {label}",
            "ext4": f"mkfs.ext4 -q -L {label} -E root_owner={uid(ANN)}:{pwd.getpwnam(ANN).pw_gid},lazy_itable_init=0,lazy_journal_init=0"}.get(kind)
    if mkfs:  # NTFS comes from another computer, with its file system
        mon = subprocess.Popen(["udevadm", "monitor", "--kernel", "--udev", "--subsystem-match=block"], stdout=open("/run/g29/udev.txt", "w"))
        time.sleep(0.3)
        print("DIAG before", sh(f"udevadm info /dev/{d}1 | grep -E 'ID_FS|TAGS'")[1].replace("\n", " "))
        rc, o = sh(f"{mkfs} /dev/{d}1")
        say(f"alone-{kind}-made", "the file system", f"{rc} {o[-200:] if rc else ''}")
    sh("sync; udevadm settle")
    if mkfs:
        seen = wait(lambda: "ID_FS_TYPE=" in sh(f"udevadm info /dev/{d}1")[1], 8, 0.2)
        mon.kill()
        print("DIAG udev-has-fs", kind, seen if seen is None else f"{seen:.2f}")
        if seen is None:
            for what in (f"udevadm info /dev/{d}1", f"blkid -p /dev/{d}1", "cat /run/g29/udev.txt", f"udisksctl info -b /dev/{d}1",
                         "journalctl -b -u systemd-udevd -u udisks2 -u rouge-disks --no-pager -o short-monotonic | tail -30", f"fuser -v /dev/{d}1 /dev/{d}"):
                print("DIAG $", what)
                for line in sh(what)[1].splitlines()[-60:]:
                    print("DIAG  ", line[:200])


def alone(kind, serial):
    """A file is written, and the person does nothing else. The test says the word
    of the desktop's own program (that the volume may rest), and the service closes
    it. Ends the moment the disk is said to be safe, for the host to pull it out."""
    d, a = plugged(serial)
    mb = ALONE[kind][2]
    if wait(lambda: rests(a)[0] == "closed", 30) is None:  # the file system, just made, is known to the service
        print("DIAG NOT SEEN", kind, shown(of(ANN, "disks", a)))
        for what in (f"udevadm info /dev/{d}1 | grep -E 'ID_FS|SEQNUM|USEC'", f"blkid -p /dev/{d}1", f"udisksctl info -b /dev/{d}1",
                     f"udisksctl info -b /dev/{d} | head -30",
                     "journalctl -b -u systemd-udevd -u udisks2 -u rouge-disks --no-pager -o short-monotonic | tail -30",
                     "busctl tree org.freedesktop.UDisks2 --list | grep block"):
            print("DIAG $", what)
            for line in sh(what)[1].splitlines()[-60:]:
                print("DIAG  ", line[:200])
    say(f"alone-{kind}-disk", "ann's file before it", shown(of(ANN, "disks", a)))
    p = call(f"alone-{kind}-open", ANN, "Open", volume=f"{a}-p1", rests=True)[1].get("folder", "")
    say(f"alone-{kind}-file", "ann: writes a file there", person(ANN, "big", f"{p}/rested.bin", mb)[1])
    t = time.monotonic()
    word(f"alone-{kind}", a)

    seen, last = [], []

    def diag(what):
        st = read(f"/sys/block/{d}/{d}1/stat").split()
        v = (rests(a), st[2], st[6], st[8], bool(mount_of(f"{d}1")))
        if not last or last[0] != v:
            last[:] = [v]
            seen.append(f"{time.monotonic() - t:7.2f} {what} rest={v[0]} read={v[1]} written={v[2]} inflight={v[3]} mounted={v[4]}")
    since = sh("date +%H:%M:%S")[1]
    mon = subprocess.Popen(["busctl", "monitor", "--system", "org.freedesktop.UDisks2"], stdout=open("/run/g29/mon.txt", "w"), stderr=subprocess.STDOUT)
    diag("after-word")

    def is_safe():
        diag("look")
        # A rest that was given up is announced again, and the desktop answers each time. (ext4's
        # journal writes a moment after the last writing was, so a first try can meet that.)
        if rests(a)[1] == "soon":
            diag("word-before")
            person(ANN, "word", f"{a}-p1", 3)
            wait(lambda: rests(a)[1] != "soon", 10)
            diag("word-after")
        return whether(of(ANN, "disks", a)) == "safe"
    wait(is_safe, 30)
    diag("end")
    mon.kill()
    for line in seen[:200]:
        print("DIAG", line)
    if float(f"{time.monotonic() - t:.1f}") >= 14:
        with open("/run/g29/mon.txt", errors="replace") as f:
            text = f.read()
        import re
        for m in re.split(r"\n(?=\S)", text):
            if "Unmount" in m or "Type=error" in m or "Member=Mount" in m or "OpenDevice" in m:
                print("DIAG mon", " / ".join(x.strip() for x in m.split("\n"))[:600])
        for line in sh(f"journalctl -b -u rouge-disks -u udisks2 --since {since} --no-pager -o short-monotonic")[1].splitlines()[-40:]:
            print("DIAG j", line[:220])
    say(f"alone-{kind}-safe", "the disk, with nothing done",
        f"{whether(of(ANN, 'disks', a))}, {'mounted' if mount_of(f'{d}1') else 'not mounted'}")
    say(f"alone-{kind}-after", "seconds from the file's end to that", f"{time.monotonic() - t:.1f}")


def ntfs_dirty(dev):
    """NTFS's own mark of a volume that was not closed properly: bit 0 of the
    flags in $Volume, the fourth record of the table of files."""
    with open(dev, "rb") as f:
        boot = f.read(512)
        sector, per_cluster = struct.unpack_from("<HB", boot, 11)
        cluster = sector * (per_cluster if per_cluster < 0x80 else 1 << (256 - per_cluster))
        size = struct.unpack_from("<b", boot, 64)[0]
        record = 1 << -size if size < 0 else size * cluster
        f.seek(struct.unpack_from("<Q", boot, 48)[0] * cluster + 3 * record)
        r = f.read(record)
    at = struct.unpack_from("<H", r, 20)[0]
    while struct.unpack_from("<I", r, at)[0] != 0x70:  # $VOLUME_INFORMATION; ends at 0xFFFFFFFF
        at += struct.unpack_from("<I", r, at + 4)[0]
    return struct.unpack_from("<H", r, at + struct.unpack_from("<H", r, at + 20)[0] + 10)[0] & 1


def alone_after(kind, serial):
    """The stick that was pulled out, put in again: checked before anything opens it."""
    d, a = plugged(serial)
    check, mb = ALONE[kind][1:]
    if check:
        rc, o = sh(check % f"/dev/{d}1")
        say(f"alone-{kind}-check", "the file system", f"{rc} {o[-300:] if rc else ''}")
    else:
        say(f"alone-{kind}-check", "NTFS's mark of an unclean end", str(ntfs_dirty(f"/dev/{d}1")))
    p = open_it(f"alone-{kind}-again", ANN, a)
    say(f"alone-{kind}-whole", "the file", person(ANN, "check", f"{p}/rested.bin", mb)[1])
    eject(f"alone-{kind}-eject", ANN, d, a)


def counted(d):
    """What the disk has been asked to do: writings, sectors written, flushes."""
    all = read(f"/sys/block/{d}/stat").split()
    return all[4], all[6], all[15]


def held(kind, serial):
    """A program holds the folder open, so the volume does not rest. Left so with nothing
    written, the disk is asked nothing. Then a file is written and closed, and ten seconds
    later the host pulls the disk out."""
    d, a = plugged(serial)
    p = call(f"held-{kind}-open", ANN, "Open", volume=f"{a}-p1", rests=True)[1].get("folder", "")
    person(ANN, "holder", p, "stays", unit="held-holder")
    wait(lambda: "holds" in log_of(ANN, "held-holder"), 10)
    time.sleep(12)  # what the opening wrote is on the disk
    before = counted(d)
    time.sleep(20)
    after = counted(d)
    say(f"held-{kind}-idle", "20 s with nothing written: what the disk was asked", "nothing" if after == before else f"{before} -> {after}")
    say(f"held-{kind}-kept", "the writing out runs", sh("systemctl list-units --no-legend 'rouge-disk-views@*' | grep -c running")[1].strip())
    say(f"held-{kind}-file", "ann: writes a file and closes it", person(ANN, "big", f"{p}/held.bin", 1)[1])
    time.sleep(10)


def held_after(kind, serial):
    """The stick that was pulled out, put in again. (It was mounted: it is not clean.)"""
    stop(ANN, "held-holder")
    d, a = plugged(serial)
    p = open_it(f"held-{kind}-again", ANN, a)
    say(f"held-{kind}-whole", "the file", person(ANN, "check", f"{p}/held.bin", 1)[1])
    eject(f"held-{kind}-eject", ANN, d, a)


def named():
    """What a pull does, its two steps held apart: the partitions go first, and the disk
    a moment later. The notice has the volume's name all the same."""
    d, a = plugged("AAA01")
    before = shown(of(ANN, "disks", a))
    sh(f"partx --delete /dev/{d}")
    time.sleep(0.7)
    now = shown(of(ANN, "disks", a))
    say("named-file", "ann's file, once the partition is gone", f"{'gone' if not os.path.exists(f'/sys/block/{d}/{d}1') else 'still there'}: {'as before' if now == before else now}")
    with open(f"/sys/block/{d}/device/delete", "w") as f:
        f.write("1")
    wait(lambda: of(ANN, "vanished", a), 10)
    x = of(ANN, "vanished", a) or {"volumes": []}
    say("named-gone", "the volumes that the notice names", ", ".join(label(v) for v in x["volumes"]))


def busy():
    """One of two volumes is held."""
    d, a = plugged("TWO01", 2)
    v = of(ANN, "disks", a)["volumes"][1]
    person(ANN, "holder", v["folder"], "stays", unit="stays")
    wait(lambda: "holds" in log_of(ANN, "stays"), 10)
    eject("busy-eject", ANN, d, a)
    now = of(ANN, "disks", a)["volumes"][1]
    say("busy-left", "the volume that was held", f"{'the same' if (now.get('opening'), now.get('folder')) == (v['opening'], v['folder']) else 'another'} "
        f"opening, reads {read(v['folder'] + '/who.txt')}")
    stop(ANN, "stays")
    open_it("busy-reopen", ANN, a, 1)


def let_go():
    """A program that lets go when it reads `closing` in the file."""
    d, a = plugged("TWO01", 2)
    person(ANN, "holder", of(ANN, "disks", a)["volumes"][0]["folder"], "lets-go", unit="lets-go")
    wait(lambda: "holds" in log_of(ANN, "lets-go"), 10)
    eject("let-go-eject", ANN, d, a)
    say("let-go-holder", "the program", log_of(ANN, "lets-go").replace("\n", ", "))


def writing():
    """Both volumes open, one written to, one with a folder held open."""
    d, a = plugged("TWO01", 2)
    p1, p2 = (open_it(f"pull-open-{n}", ANN, a, n) for n in (1, 2))
    person(ANN, "holder", p1, "after", unit="after")
    person(ANN, "writer", p2, "pulled.bin", unit="writer")
    wait(lambda: "written 20 " in log_of(ANN, "writer"), 20)
    notes(pulled=[a, p1, p2])


def pulled():
    a, p1, p2 = notes()["pulled"]
    wait(lambda: of(ANN, "vanished", a), 15)
    say("pull-file", "ann's file: the disk that was pulled out", f"{shown(of(ANN, 'disks', a))}; {vanished(of(ANN, 'vanished', a))}")
    left = wait(lambda: not os.path.exists(p1) and not os.path.exists(p2), 30)
    say("pull-folders", "its two folders", "still there" if left is None else "gone")
    wait(lambda: "stopped" in log_of(ANN, "writer"), 15)
    say("pull-writer", "the program that was writing", log_of(ANN, "writer").splitlines()[-1])
    call("pull-late", ANN, "Eject", attachment=a)


def back():
    was = notes()["pulled"][0]
    d, a = plugged("TWO01", 2)
    say("back-attachment", "the same disk put back", "the same attachment" if a == was else "a new attachment")
    p = open_it("back-open", ANN, a, 2)
    acked = int((re.findall(r"kept (\d+)", log_of(ANN, "writer")) or ["0"])[-1])
    say("back-data", "what the program had been told is on the disk", person(ANN, "check", f"{p}/pulled.bin", acked)[1])
    say("back-held", "the folder held since before", log_of(ANN, "after").splitlines()[-1])
    stop(ANN, "after")
    eject("back-eject", ANN, d, a)


def same_label():
    (da, a), (db, b) = plugged("AAA01"), plugged("BBB01")
    pa, pb = open_it("same-open-a", ANN, a), open_it("same-open-b", ANN, b)
    say("same-file", "two disks named SAME", " | ".join(shown(of(ANN, "disks", x)) for x in (a, b)))
    say("same-reads", "what is in the two folders", f"{read(pa + '/who.txt')}, {read(pb + '/who.txt')}")
    eject("same-eject-a", ANN, da, a)
    say("same-other", "the other one", f"{shown(of(ANN, 'disks', b))}, reads {read(pb + '/who.txt')}")
    eject("same-eject-b", ANN, db, b)


def note_a():
    d, a = plugged("AAA01")
    notes(a=[d, a])


def settled():
    """Once nothing of a disk that was pulled out is mounted any more."""
    left = wait(lambda: not [x for x in read("/proc/self/mountinfo").splitlines() if "/run/media/" in x], 30)
    say("settled", "the folders of the disk that was pulled out", "still there" if left is None else "gone")


def stale():
    """Disk A is gone and B has its name: what a call that was made for A does."""
    was, a = notes()["a"]
    d, b = plugged("BBB01")
    say("stale-names", "A was, B is", f"{was} and {d}: {'the same name' if was == d else 'another name'}")
    call("stale-open", ANN, "Open", volume=f"{a}-p1")
    call("stale-eject", ANN, "Eject", attachment=a)
    say("stale-file", "ann's file: B", shown(of(ANN, "disks", b)))
    eject("stale-eject-b", ANN, d, b)


def read_only():
    d, a = plugged("ROA01")
    p = open_it("readonly-open", ANN, a)
    say("readonly-write", "ann: a new file on it", person(ANN, "sh", f"echo x > {shlex.quote(p)}/new.txt")[1])
    eject("readonly-eject", ANN, d, a)


def odd():
    d, a = plugged("ODD01", 2)
    say("odd-file", "a damaged exFAT and an encrypted volume", shown(of(ANN, "disks", a)))
    open_it("odd-open-1", ANN, a, 1)
    open_it("odd-open-2", ANN, a, 2)
    eject("odd-eject", ANN, d, a)


def plain():
    """A stick without a table of partitions, as many are."""
    d, a = plugged("PLN01", 0)
    p = open_it("plain-open", ANN, a, 0)
    say("plain-reads", "ann: reads it", person(ANN, "sh", f"cat {p}/who.txt")[1])
    eject("plain-eject", ANN, d, a)


# On the stick that another computer has written (os/tests/fixtures/ntfs-names), and here.
THEIRS, OURS = "Grüße Zürich 你好 😀.txt", "Übung 写字 😀"


def ntfs():
    """An NTFS stick from another computer: Ann reads what is on it and saves something."""
    d, a = plugged("NTF01")
    p = open_it("ntfs-open", ANN, a)
    say("ntfs-theirs", "ann: a file with a name from there", person(ANN, "sh", f"cat {shlex.quote(f'{p}/{THEIRS}')}")[1])
    say("ntfs-ours", "ann: saves a file, and one in a new folder", person(
        ANN, "sh", f"cd {p} && echo of ann > '{OURS}.txt' && mkdir '{OURS}' && echo of ann > '{OURS}/in.txt' && echo saved")[1])
    eject("ntfs-eject", ANN, d, a)


def ntfs_next():
    """The same stick, and Bob is there now."""
    front(BOB)
    d, a = plugged("NTF01", user=BOB)
    p = open_it("ntfs-next-open", BOB, a)
    say("ntfs-next-changes", "bob: changes ann's file and adds one to ann's folder", person(
        BOB, "sh", f"cd {p} && echo of bob >> '{OURS}.txt' && echo of bob > '{OURS}/new.txt' && cat '{OURS}.txt' '{OURS}/new.txt'")[1])
    eject("ntfs-next-eject", BOB, d, a)
    front(ANN)


def asleep():
    """The disk of a Windows computer that sleeps: Ann can read it, and it stays as it is."""
    d, a = plugged("WIN01")
    p = open_it("asleep-open", ANN, a)
    say("asleep-file", "ann's file: why it can only be read", next((v.get("read_only") for x in state(ANN)["disks"] if x["attachment"] == a for v in x["volumes"]), None))
    say("asleep-reads", "ann: a file on it", person(ANN, "sh", f"cat {p}/who.txt")[1])
    say("asleep-saves", "ann: saves one", person(ANN, "sh", f"echo of ann > {p}/new.txt || echo refused")[1].splitlines()[-1])
    eject("asleep-eject", ANN, d, a)


def case():
    """The same as a hard disk in a USB case. Without our rule, udev asks such a disk
    for its name at each event, also during an eject, and this one does not know that."""
    d, a = plugged("PLN01", 0)
    n = errors(d)
    p = open_it("case-open", ANN, a, 0)
    say("case-errors", "errors that it counted during the opening", errors(d) - n)
    say("case-reads", "ann: reads it", person(ANN, "sh", f"cat {p}/who.txt")[1])
    eject("case-eject", ANN, d, a)


def disc():
    """An optical disc: only its tray is opened."""
    # The machine has a drive of its own inside, with nothing in it.
    drives = lambda: [os.path.basename(p) for p in glob.glob("/sys/block/sr*") if props(os.path.basename(p)).get("ID_FS_LABEL") == "FILM"]
    wait(drives, 20)
    d = (drives() or ["none"])[0]
    a = f"{boot()}-{seq(d)}"
    if wait(lambda: of(ANN, "disks", a), 10) is None:
        say("broken disc", "the drive with the disc; ann's file", f"{d}; {json.dumps(state(ANN)['disks'])}")
        return
    say("disc-file", "ann's file", shown(of(ANN, "disks", a)))
    own_number("disc", d)
    count = lambda: read(f"/sys/block/{d}/device/ioerr_cnt")
    before = count()
    p = open_it("disc-open", ANN, a, 0)
    say("disc-reads", "ann: reads it", person(ANN, "sh", f"cat {p}/who.txt")[1])
    say("disc-errors", "errors the drive has counted: before the opening, after the reading", f"{before} {count()}")
    eject("disc-eject", ANN, d, a)
    wait(lambda: of(ANN, "disks", a) is None, 10)
    say("disc-after", "ann's file", shown(of(ANN, "disks", a)))
    # The tray is open now. The disc is put in, and the drive plugged in with it, again
    # and again. A drive that comes has a new number at once, before anybody has read the
    # disc: at no moment may the file say that it cannot be read.
    with open(f"{RUN}/disc-events", "w") as f:
        events = subprocess.Popen(["udevadm", "monitor", "--kernel", "--udev", "--property", "--subsystem-match=block"], stdout=f)
    seen = []
    for _ in range(3):
        seen.append(watched(lambda: tray(d, False))[1])
        tray(d, True)
        is_there = lambda: "optical" in [x["kind"] for x in state(ANN)["disks"]]
        if wait(lambda: not is_there(), 10) is None:
            say("broken tray", "ann's file, with the tray open", json.dumps(state(ANN)["disks"]))
    tray(d, False)
    for _ in range(5):
        d, file = watched(lambda: plugged_again(d))
        seen.append(file)
    events.terminate()
    events.wait()
    say("disc-first", "ann's file, each time from the first moment on", " | ".join(seen))
    say("disc-events", "the kernel's events and udev's", " / ".join(disc_events(read(f"{RUN}/disc-events"))))


def tray(d, is_open):
    if is_open:
        # As the service does it. When the drive is asked directly, this one still has
        # its disc for whoever looks next.
        drive = objects().get(f"{UD}/block_devices/{d}", {}).get(BLOCK, {}).get("Drive", "/")
        end, text, _ = ask_udisks(drive, "Eject", {})
        if end != "ok":
            say("broken tray", "udisks: Eject", f"{end}: {text}")
        return

    def close():
        fd = os.open(f"/dev/{d}", os.O_RDONLY | os.O_NONBLOCK)
        try:
            fcntl.ioctl(fd, 0x5319)  # CDROMCLOSETRAY
            return True
        except OSError:
            return False  # somebody else has it open too
        finally:
            os.close(fd)
    if wait(close, 10) is None:
        say("broken tray", "the tray", "not closed")


def plugged_again(d):
    """The drive's driver lets go of it and takes it up again."""
    port = re.search(r".*/\d+-[\d.]+:[\d.]+(?=/)", os.path.realpath(f"/sys/block/{d}"))[0]
    driver = os.path.realpath(f"{port}/driver")
    for what in ("unbind", "bind"):
        with open(f"{driver}/{what}", "w") as f:
            f.write(os.path.basename(port))
        wait(lambda: bool(glob.glob(f"{port}/host*/target*/*/block/*")) == (what == "bind"), 20)
    return os.path.basename((glob.glob(f"{port}/host*/target*/*/block/*") or ["none"])[0])


def disc_events(text):
    """One line an event: who, when, what, the disk's number, and what is known of the disc."""
    for event in text.split("\n\n"):
        head = re.search(r"^(KERNEL|UDEV) *\[([\d.]+)\] (\w+)", event, re.M)
        has = dict(line.split("=", 1) for line in event.splitlines() if "=" in line)
        if head and has.get("DEVNAME", "").startswith("/dev/sr"):
            known = [k for k in ("DISK_MEDIA_CHANGE", "DISK_EJECT_REQUEST", "ID_CDROM_MEDIA", "ID_CDROM_MEDIA_TRACK_COUNT_DATA", "ID_FS_TYPE") if k in has]
            yield f"{head[1][0]} {head[2]} {has['DEVNAME'][5:]} {head[3]} {has.get('DISKSEQ')} {'+'.join(known)}"


def bad():
    """A disk that fails to write one place in the middle."""
    d, a = plugged("BAD01")
    p = open_it("bad-open", ANN, a)
    person(ANN, "sh", f"rm -f {p}/*.bin; sync -f {p}")
    say("bad-write", "ann: 80 MB", person(ANN, "big", f"{p}/bad.bin", 80)[1])
    eject("bad-eject", ANN, d, a)
    eject("bad-again", ANN, d, a)
    # Whoever signs in after it finds its volume closed, and no word of that eject.
    sh(f"rouge-accounts signout {BOB}", timeout=200)
    sign_in(BOB)
    front(BOB)
    wait(lambda: of(BOB, "disks", a), 10)
    say("bad-later", "bob, who has signed in since: his file", f"{ended(of(BOB, 'ejected', a))}; {shown(of(BOB, 'disks', a))}")
    front(ANN)
    # The next process of the service has to know it too.
    x = started_again(a)
    say("bad-killed-before", "ann's file, from that process", f"{ended(of(ANN, 'ejected', a))}; {shown(x)}")
    eject("bad-killed", ANN, d, a)
    say("bad-disk", "the disk", "still on" if os.path.exists(f"/sys/block/{d}") else "gone")


def limited(d):
    """How much may wait in memory for this disk: whether the limit is strict, and it."""
    strict, most = (read(f"/sys/block/{d}/bdi/{x}").strip() for x in ("strict_limit", "max_bytes"))
    return f"{strict} {round(int(most) / (1 << 20))} MiB"


def limit():
    """60 MB copied to a disk that takes 10 MB a second: how much may wait in memory
    for one disk (the image's rule for external disks)."""
    d, a = plugged("TWO01", 2)
    own = os.path.basename(os.path.realpath("/dev/disk/by-id/virtio-IN01"))
    say("limit-set", "whether there is a limit, and which: this disk; the computer's own", f"{limited(d)}; {limited(own).split()[0]}")
    p = open_it("limit-open", ANN, a, 2)
    took = person(ANN, "big", f"{p}/limit.bin", 60)[1]
    seconds = float(re.search(r"([\d.]+) s", took)[1])
    say("limit-copy", "ann: 60 MB", f"{'as long as the disk needs' if seconds > 3 else 'at once'} ({took})")
    t = time.monotonic()
    call("limit-eject", ANN, "Eject", attachment=a)
    seconds = time.monotonic() - t
    say("limit-wait", "the eject right after it", f"{'short' if seconds < 4 else 'long'} ({seconds:.1f} s)")


def unlimited(d):
    """As much as the memory holds may wait for this disk, so that an eject lasts."""
    for name, value in (("strict_limit", "0"), ("max_ratio", "100")):
        with open(f"/sys/block/{d}/bdi/{name}", "w") as f:
            f.write(value)


def slow():
    """60 MB not written out yet, on a disk that takes 10 MB a second."""
    d, a = plugged("TWO01", 2)
    p = open_it("slow-open", ANN, a, 2)
    unlimited(d)
    say("slow-write", "ann: 60 MB", person(ANN, "big", f"{p}/slow.bin", 60)[1])
    for n in ("one", "two"):
        person(ANN, "service", "Eject", json.dumps({"attachment": a}), unit=n)
        time.sleep(0.5)
    seen, t = [], time.monotonic()
    while not (log_of(ANN, "one") and log_of(ANN, "two")) and time.monotonic() - t < 90:
        closing = (of(ANN, "disks", a) or {}).get("closing")
        if closing and closing["written"] not in seen:
            seen.append(closing["written"])
        time.sleep(0.2)
    say("slow-progress", "`closing.written` went up, in MB", " ".join(str(n >> 20) for n in seen))
    say("slow-moves", "different values of it", len(seen) if seen == sorted(seen) else "not in order")
    (end, got), (end2, got2) = told(log_of(ANN, "one")), told(log_of(ANN, "two"))
    say("slow-eject", "ann: Eject, and a second one meanwhile",
        f"{words(end, got)}; {words(end2, got2)}; {'one eject' if got.get('eject') == got2.get('eject') else 'two ejects'}")


def whole(name):
    """What an eject has said is written, on the disk that was pulled out right after it."""
    d, a = plugged("TWO01", 2)
    p = open_it(f"{name}-whole-open", ANN, a, 2)
    say(f"{name}-whole", "the 60 MB", person(ANN, "check", f"{p}/{name}.bin", 60)[1])


def handed():
    """A file handed to an app, with the desktop's portal and without it."""
    d, a = plugged("TWO01", 2)
    p = of(ANN, "disks", a)["volumes"][1]["folder"]
    doc = hand("handed-hand", f"{p}/report.txt")
    grant("handed-read", doc)
    user = f"{as_user(ANN)} systemctl --user"
    sh(f"{user} stop rouge-portal.service")
    eject("handed-without", ANN, d, a)
    sh(f"{user} start rouge-portal.service")
    say("handed-portal", "the desktop's portal", sh(f"{user} is-active rouge-portal.service")[1])
    grant("handed-read-again", doc)
    holds(user, a)
    eject("handed-with", ANN, d, a)
    notes(doc=doc)


def holds(user, a):
    """What the desktop's portal says it holds (T2325): the app of the file that was handed runs, as a
    scope with Flatpak's name, and then has ended. `user`: ann's systemctl."""
    path = f"/run/user/{uid(ANN)}/rouge-portal/holds.json"
    scope = f"app-flatpak-{APP}-4242.scope"

    def held():
        try:
            return json.loads(read(path))["holds"]
        except (ValueError, KeyError, TypeError):
            return None

    want = [{"volume": f"{a}-p2", "apps": [APP]}]
    sh(f"{as_user(ANN)} systemd-run --user --quiet --collect --unit=g29-appscope -- "
       f"systemd-run --user --quiet --collect --scope --slice=app.slice --unit={scope} sleep 600")
    wait(lambda: sh(f"{user} is-active {scope}")[0] == 0, 10)
    # A new start reads the disks' file, and asks the document portal what each running app was given.
    sh(f"{user} restart rouge-portal.service")
    wait(lambda: held() == want, 10)
    say("holds-file", "holds.json: whose it is, its mode, and what is held",
        f"{sh(f'stat -c %U:%a {path}')[1]} {'the volume, for the app' if held() == want else read(path, 'not there')}")
    sh(f"{user} stop {scope}")
    wait(lambda: held() == [], 10)
    say("holds-ended", "the app has ended", "nothing held" if held() == [] else read(path, "not there"))


def handed_back():
    """The same disk again, and its file at the same place."""
    d, a = plugged("TWO01", 2)
    p = open_it("handed-back-open", ANN, a, 2)
    grant("handed-back-old", notes()["doc"])
    grant("handed-back-new", hand("handed-back-hand", f"{p}/report.txt"))
    grant("handed-back-old-still", notes()["doc"])


def folder_of(user):
    """A person's folder below /run/media: whose, its mode, and who else is let in."""
    path = f"/run/media/{user}"
    acl = os.getxattr(path, "system.posix_acl_access").replace(struct.pack("<I", uid(user)), b"WHO!")
    return os.stat(path).st_uid, oct(os.stat(path).st_mode), acl.hex()


def behind():
    """Bob comes to the front, and Ann's volume is open behind. Before that, a locked screen. Then
    both use it, each in a folder of their own, and Bob ejects the disk."""
    d, a = plugged("TWO01", 2)
    lock = lambda on: sh(f"{as_user(ANN)} busctl --system call org.freedesktop.login1 /org/freedesktop/login1/session/"
                         f"{'_3' + session(ANN) if session(ANN)[0].isdigit() else session(ANN)} org.freedesktop.login1.Session SetLockedHint b {on}")
    rc, o = lock("true")
    say("locked", "ann's screen is locked", f"{rc} {o}")
    open_it("locked-open", ANN, a, 1)
    lock("false")
    front(BOB)
    wait(lambda: of(BOB, "disks", a), 10)
    say("behind-file-front", "bob, now in front: his file", shown(of(BOB, "disks", a)))
    say("behind-file", "ann, now behind: hers", shown(of(ANN, "disks", a)))
    call("behind-open", ANN, "Open", volume=f"{a}-p1")
    if os.path.isdir("/run/media/bob"):  # from before: the small program makes a new one
        os.rmdir("/run/media/bob")
    anns, bobs = of(ANN, "disks", a)["volumes"][1]["folder"], open_it("shared-open", BOB, a, 2)
    say("shared-again", "the same call again gives the same folder", open_it("shared-open-again", BOB, a, 2) == bobs)
    say("shared-file-front", "bob's file", shown(of(BOB, "disks", a)))
    say("shared-file", "ann's", shown(of(ANN, "disks", a)))
    say("shared-folder", "bob's folder below /run/media", "as udisks makes ann's" if folder_of(BOB) == folder_of(ANN) else f"{folder_of(BOB)}, and ann's {folder_of(ANN)}")
    say("shared-bob", "bob: reads, saves, and whose it is", person(BOB, "sh", f"cd {bobs} && cat who.txt && echo of bob > both.txt && stat -c %U:%G who.txt both.txt")[1])
    say("shared-ann", "ann: reads that, changes it, and whose it is", person(ANN, "sh", f"cd {anns} && cat both.txt && echo of ann >> both.txt && stat -c %U:%G who.txt both.txt")[1])
    say("shared-both", "bob: reads it again", person(BOB, "sh", f"cat {bobs}/both.txt")[1])
    say("shared-apart-ann", "ann: looks into bob's", person(ANN, "sh", f"ls {bobs}")[1])
    say("shared-apart-bob", "bob: looks into ann's", person(BOB, "sh", f"ls {anns}")[1])
    say("shared-run", "bob: runs a program from it", person(BOB, "sh", f"cp /usr/bin/true {bobs}/true; {bobs}/true && echo ran")[1])
    person(ANN, "holder", anns, "stays", unit="shared")
    wait(lambda: "holds" in log_of(ANN, "shared"), 10)
    eject("shared-busy", BOB, d, a)
    say("shared-busy-ann", "ann's file after it", f"{ended(of(ANN, 'ejected', a))}; {shown(of(ANN, 'disks', a))}")
    say("shared-other", "bob opens it once more: another folder", open_it("shared-reopen", BOB, a, 2) not in ("", bobs))
    stop(ANN, "shared")
    eject("shared-eject", BOB, d, a)
    say("shared-eject-ann", "ann's file after it", f"{ended(of(ANN, 'ejected', a))}; {shown(of(ANN, 'disks', a))}")
    front(ANN)


def views_of(a):
    return [x.split()[4] for x in read("/proc/self/mountinfo").splitlines() if re.search(rf" /run/media/\w+/{a}-p\d+-v\d+ ", x)]


def shared():
    """Both have a volume open, and a program of Bob's holds it: the disk is pulled out next."""
    d, a = plugged("TWO01", 2)
    open_it("both-open-ann", ANN, a, 1)
    front(BOB)
    wait(lambda: of(BOB, "disks", a), 10)
    person(BOB, "holder", open_it("both-open-bob", BOB, a, 1), "after", unit="both")
    wait(lambda: "who.txt" in log_of(BOB, "both"), 10)
    say("both-open", "bob's folders of it", len(views_of(a)))
    notes(both=a)


def shared_pulled():
    a = notes()["both"]
    for user in (ANN, BOB):
        wait(lambda: of(user, "vanished", a), 15)
        say(f"both-pulled-{user}", f"{user}'s file", f"{shown(of(user, 'disks', a))}; {vanished(of(user, 'vanished', a))}")
    left = wait(lambda: not views_of(a), 15)
    say("both-pulled-views", "bob's folder, which a program holds", f"still there: {views_of(a)}" if left is None else "gone")
    say("both-pulled-holder", "that program", "still there" if sh(f"{as_user(BOB)} systemctl --user is-active g29-both.service")[1] == "active" else "ended")
    stop(BOB, "both")
    front(ANN)


def shared_left():
    """Ann opens it first and signs out, Bob goes on, and Ann comes back."""
    d, a = plugged("TWO01", 2)
    anns = open_it("left-open-ann", ANN, a, 2)
    front(BOB)
    wait(lambda: of(BOB, "disks", a), 10)
    bobs = open_it("left-open-bob", BOB, a, 2)
    say("left-write", "bob: saves something", person(BOB, "sh", f"echo of bob > {bobs}/left.txt && echo saved")[1])
    say("left-signout", "ann signs out", sh(f"rouge-accounts signout {ANN}", timeout=200)[0])
    gone = wait(lambda: not os.path.exists(anns), 20)
    say("left-closed", "ann's folder, and bob's", f"{'still there' if gone is None else 'gone'}; {shown(of(BOB, 'disks', a))}")
    say("left-goes-on", "bob: goes on", person(BOB, "sh", f"cat {bobs}/left.txt && echo more >> {bobs}/left.txt && echo saved")[1])
    sign_in(ANN)
    front(ANN)
    wait(lambda: of(ANN, "disks", a), 15)
    p = open_it("left-back", ANN, a, 2)
    say("left-reads", "ann: reads it, and whose it is", person(ANN, "sh", f"cat {p}/left.txt && stat -c %U {p}/left.txt")[1])
    eject("left-eject", ANN, d, a)


def cut():
    """The disk is pulled out while it is being ejected."""
    d, a = plugged("TWO01", 2)
    p = open_it("cut-open", ANN, a, 2)
    unlimited(d)
    say("cut-write", "ann: 60 MB", person(ANN, "big", f"{p}/cut.bin", 60)[1])
    person(ANN, "service", "Eject", json.dumps({"attachment": a}), unit="cut")
    time.sleep(1.5)
    notes(cut=a)


def cut_after():
    a = notes()["cut"]
    wait(lambda: log_of(ANN, "cut"), 60)
    reply = words(*told(log_of(ANN, "cut")))
    say("cut-eject", "ann: the eject that was under way", reply)
    wait(lambda: of(ANN, "vanished", a), 10)
    say("cut-file", "the same, and ann's file", f"{reply}: {ended(of(ANN, 'ejected', a))}; {vanished(of(ANN, 'vanished', a))}")


def killed():
    """The service is ended in the middle of an eject."""
    d, a = plugged("TWO01", 2)
    p = open_it("killed-open", ANN, a, 2)
    unlimited(d)
    say("killed-write", "ann: 60 MB", person(ANN, "big", f"{p}/killed.bin", 60)[1])
    person(ANN, "service", "Eject", json.dumps({"attachment": a}), unit="killed")
    wait(lambda: "closing" in (of(ANN, "disks", a) or {}), 10)
    sh("systemctl kill --signal=KILL rouge-disks.service")
    none = wait(lambda: state(ANN) is None, 5)
    again = wait(lambda: state(ANN), 20)
    say("killed-file", "ann's file", f"{'stayed' if none is None else 'gone'}, then {'not there' if again is None else 'there'}")
    wait(lambda: log_of(ANN, "killed"), 10)
    say("killed-eject", "ann: the eject that was under way", words(*told(log_of(ANN, "killed"))))
    say("killed-disk", "what the new process says of the disk", shown(of(ANN, "disks", a)))
    # It cannot know how far the first one had come, and says so once.
    eject("killed-again", ANN, d, a)
    open_it("killed-anew", ANN, a, 2)
    eject("killed-anew-eject", ANN, d, a)


def signout():
    """Ann signs out while 60 MB wait for a slow disk. Bob finds it."""
    d, a = plugged("TWO01", 2)
    p = open_it("signout-open", ANN, a, 2)
    unlimited(d)
    say("signout-write", "ann: 60 MB", person(ANN, "big", f"{p}/out.bin", 60)[1])
    rc, o = sh(f"rouge-accounts signout {ANN}", timeout=200)
    say("signout", "ann signs out", rc)
    front(BOB)
    wait(lambda: of(BOB, "disks", a), 10)
    say("signout-found", "bob's file", shown(of(BOB, "disks", a)))
    wait(lambda: "closing" not in (of(BOB, "disks", a) or {}), 90, 0.2)
    say("signout-closed", "bob's file, once it is closed", f"{ended(of(BOB, 'ejected', a))}; {shown(of(BOB, 'disks', a))}")
    say("signout-file", "ann's file", "there" if state(ANN) else "gone")
    p = open_it("signout-bob-open", BOB, a, 2)
    say("signout-data", "the 60 MB, read by bob", person(BOB, "check", f"{p}/out.bin", 60)[1])
    eject("signout-bob-eject", BOB, d, a)


def asked(case="asked"):
    """Questions that the disk does not know, while it is open and nothing is written
    to it: the test's own, and what the firmware updater asks when it starts. A disk
    with a memory of its own can tell of a lost write in the same way."""
    d, a = plugged("AAA01")
    say(f"{case}-disk", "what the disk says of a memory of its own", read(f"/sys/block/{d}/queue/write_cache"))
    p = open_it(f"{case}-open", ANN, a)
    person(ANN, "big", f"{p}/asked.bin", 5)
    person(ANN, "sh", f"sync -f {p}")
    time.sleep(4)
    n = errors(d)
    for _ in range(3):
        refused_question(d)
        time.sleep(1.5)
    own = errors(d) - n
    sh("systemctl restart fwupd.service", timeout=120)
    time.sleep(4)
    say(f"{case}-errors", "errors that it counted: for the test's questions, and for the firmware updater's", f"{own}, {errors(d) - n - own}")
    eject(f"{case}-eject", ANN, d, a)


def asked_bad():
    """The same on a disk that has lost a write before."""
    d, a = plugged("BAD01")
    p = open_it("asked-bad-open", ANN, a)
    person(ANN, "sh", f"rm -f {p}/*.bin; sync -f {p}")
    # Counted from before the copy: no more than 16 MiB wait in memory (T2323), so the
    # disk refuses the write while the copy is still going, and not at the flush.
    n = errors(d)
    person(ANN, "big", f"{p}/bad.bin", 80)
    person(ANN, "sh", f"sync -f {p}")
    say("asked-bad-write", "ann: 80 MB, written out", "errors" if errors(d) > n else "no error")
    for _ in range(3):
        time.sleep(1.5)
        refused_question(d)
    time.sleep(2)
    eject("asked-bad-eject", ANN, d, a)


def sleep_open(case):
    d, a = plugged("AAA01")
    p = open_it(f"{case}-open", ANN, a)
    person(ANN, "holder", p, "after", unit="after")
    notes(sleep=[a, p, int(read("/sys/power/suspend_stats/success", "0"))])


def error(case):
    """An error that a disk counts right after a writing, as some good ones do for a
    sleep: it cannot be told from a lost write, so it is no `done`. After a sleep the
    file says that this may be why. The sleep is a stand-in, of which the login
    service gives its word: over a real one, this machine loses the disk."""
    d, a = plugged("AAA01")
    p = open_it(f"{case}-open", ANN, a)
    person(ANN, "big", f"{p}/word.bin", 5)
    person(ANN, "sh", f"sync -f {p}")
    if case == "word":
        drop, mark = "/run/systemd/system/systemd-suspend.service.d", f"{RUN}/slept"
        os.makedirs(drop, exist_ok=True)
        with open(f"{drop}/90-g29.conf", "w") as f:
            f.write(f"[Service]\nExecStart=\nExecStart=/usr/bin/touch {mark}\n")
        sh("systemctl daemon-reload; systemctl suspend -i")
        awake = lambda: "false" in sh("busctl get-property org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager PreparingForSleep")[1]
        end = wait(lambda: os.path.exists(mark) and awake(), 20)
        say("word-slept", "the sleep", "none" if end is None else "over")
        os.remove(f"{drop}/90-g29.conf")
        sh("systemctl daemon-reload")
    n = errors(d)
    with open(f"{p}/last.txt", "w") as f:
        f.write("the last")
        f.flush()
        os.fsync(f.fileno())
    refused_question(d)
    say(f"{case}-errors", "errors that the question added", errors(d) - n)
    eject(f"{case}-eject", ANN, d, a)
    open_it(f"{case}-again", ANN, a)
    eject(f"{case}-again-eject", ANN, d, a)


def reader(on):
    """The computer's own card reader, with a card in it: its driver takes it up,
    as if the card were put in, or lets go of it."""
    place = next(os.path.basename(os.path.dirname(p)) for p in glob.glob("/sys/bus/pci/devices/*/class") if read(p).startswith("0x0805"))
    with open(f"/sys/bus/pci/drivers/sdhci-pci/{'bind' if on else 'unbind'}", "w") as f:
        f.write(place)
    cards = lambda: [os.path.basename(p) for p in glob.glob("/sys/block/mmcblk*") if re.fullmatch(r"mmcblk\d+", os.path.basename(p))]
    wait(lambda: bool(cards()) == on, 20)
    return (cards() or ["none"])[0]


def card_away():
    """Something to read on the card, and then the reader is empty."""
    wait(lambda: glob.glob("/dev/mmcblk0p1"), 20)
    rc, o = sh(f"mkfs.vfat -n EOS /dev/mmcblk0p1 && mkdir -p {RUN}/m && mount /dev/mmcblk0p1 {RUN}/m && echo EOS01-1 > {RUN}/m/who.txt && umount {RUN}/m")
    say("card-made", "a card in the computer's own reader", f"{rc} {o[-200:] if rc else ''}".strip())
    reader(False)


def watched(do, a=None):
    """What DO gives back, and all that ann's file says meanwhile of the disk that
    it brings (or of A, which is there): from the first moment on until nothing
    new has come for two seconds, each reading that is not as the one before."""
    others = {x["attachment"] for x in (state(ANN) or {}).get("disks", [])} - {a}
    seen, last, stop = [], [0.0], threading.Event()

    def watch():
        while not stop.is_set():
            for x in (state(ANN) or {}).get("disks", []):
                if x["attachment"] not in others and shown(x) not in seen[-1:]:
                    seen.append(shown(x))
                    last[0] = time.monotonic()
            time.sleep(0.002)

    watcher = threading.Thread(target=watch)
    watcher.start()
    try:
        got = do()
        wait(lambda: seen and time.monotonic() - last[0] > 2, 20)
    finally:
        stop.set()
        watcher.join()
    return got, ", then ".join(seen) or "nothing"


def during(do, look):
    """All that LOOK gives while DO runs, each that is not as the one before."""
    seen, stop = [], threading.Event()

    def watch():
        while not stop.is_set():
            x = look()
            if x not in seen[-1:]:
                seen.append(x)
            time.sleep(0.002)

    watcher = threading.Thread(target=watch)
    watcher.start()
    try:
        do()
    finally:
        stop.set()
        watcher.join()
    return ", then ".join(seen)


def parts_again(d):
    """The kernel forgets a disk's partitions and finds them anew."""
    def ask():
        with open(f"/dev/{d}", "rb") as f:
            try:
                fcntl.ioctl(f, 0x125F)  # BLKRRPART
                return True
            except OSError:
                return False  # something looks at one of them
    return "done" if wait(ask, 10) is not None else "refused"


def card():
    """A card put in after the service has started, without its driver loaded at
    that start and with it: a reader that is empty loads none. A card is there
    before its partitions are, and at no moment may the file say that it cannot be
    read, unless that stays so."""
    def starts(mask):
        sh(f"systemctl {'mask' if mask else 'unmask'} --runtime modprobe@mmc_block.service; systemctl stop rouge-disks.service; modprobe -r mmc_block")
        loaded = lambda: "loaded" if re.search(r"\d+ mmc$", read("/proc/devices"), re.M) else "not loaded"
        before = loaded()
        sh("systemctl start rouge-disks.service")
        after = loaded()
        d, file = watched(lambda: reader(True))
        return f"{before}, {after}", d, f"{boot()}-{seq(d)}", file

    driver, d, a, file = starts(True)
    say("card-without-driver", "the driver, before the service's start and after it", driver)
    say("card-without-file", "ann's file, from the first moment on", file)
    open_it("card-without", ANN, a)
    reader(False)
    driver, d, a, file = starts(False)
    say("card-with-driver", "the same", driver)
    say("card-file", "ann's file, from the first moment on", file)
    end, file = watched(lambda: parts_again(d), a)
    say("card-again", "its partitions are looked for once more", end)
    say("card-again-file", "ann's file meanwhile", file)
    own_number("card", d)
    say("card-limit", "how much may wait in memory for it", limited(d))
    p = open_it("card-open", ANN, a)
    say("card-reads", "ann: reads and writes there", person(ANN, "sh", f"cat {p}/who.txt && echo x > {p}/new.txt && echo wrote")[1])

    def both():
        file = state(ANN) or {}
        its = {k: next((x for x in file.get(k, []) if x["attachment"] == a), None) for k in ("ejected", "disks")}
        return f"{its['ejected']['end'] if its['ejected'] else 'no end'} and {whether(its['disks']) if its['disks'] else 'not listed'}"
    say("card-together", "ann's file during her eject: its end and the disk's word", during(lambda: eject("card-eject", ANN, d, a), both))
    sh(f"dd if=/dev/zero of=/dev/{d} bs=1M count=8 conv=fsync")
    reader(False)
    wait(lambda: of(ANN, "disks", a) is None, 10)
    d, file = watched(lambda: reader(True))
    say("card-blank-file", "ann's file, of a card with nothing on it", file)
    a = f"{boot()}-{seq(d)}"
    reader(False)
    wait(lambda: of(ANN, "disks", a) is None, 10)


def slept(case):
    """After the wake: the disk that was open is another one, whatever is there."""
    was, p, n = notes()["sleep"]
    say(f"{case}-slept", "sleeps since then", int(read("/sys/power/suspend_stats/success", "0")) - n)
    d, a = plugged("AAA01")
    say(f"{case}-disk", "the disk", f"{'the same attachment' if a == was else 'a new attachment'}; {shown(of(ANN, 'disks', a))}")
    say(f"{case}-file", "ann's file: the one that was open", vanished(of(ANN, "vanished", was)))
    say(f"{case}-folder", "its folder", "there" if os.path.exists(p) else "gone")
    say(f"{case}-held", "ann's program, which held the folder", log_of(ANN, "after").splitlines()[-1])
    stop(ANN, "after")
    eject(f"{case}-eject", ANN, d, a)


def after_all():
    """The service after everything."""
    show = lambda what: sh(f"systemctl show -P {what} rouge-disks.service")[1]
    say("end-unit", "the service", f"{show('ActiveState')}, started again {show('NRestarts')} times")
    count = lambda state: sh(f"systemctl list-units --no-legend --plain --state={state} 'rouge-disk-views@*' | wc -l")[1].strip()
    say("end-views", "calls to the small program", f"{count('active')} running, {count('failed')} failed")
    say("end-memory", "its memory now, and the most it had, in MB", " ".join(str(int(show(x)) >> 20) for x in ("MemoryCurrent", "MemoryPeak")))
    log = sh("journalctl -b -o cat --no-pager -u rouge-disks.service")[1]
    say("end-names", "labels, folders and serial numbers in its journal", len(re.findall(r"DATA|MORE|SAME|FILM|EOS|RFAT|REXF|REXT|/run/media|(?:TWO|AAA|BBB|ODD|BAD|PLN|ROA|DSC)01|LFT0", log)))
    say("end-journal", "its journal", " / ".join(x for x in log.splitlines() if x.startswith("rouge-disks:"))[-580:])


# --- the roles --------------------------------------------------------------

def role_call(path, method, options):
    print(json.dumps(ask_udisks(path, method, json.loads(options))), flush=True)


def role_closer(path, limit):
    """Closes a volume at the disk service itself, for LIMIT seconds."""
    t, tries = time.monotonic(), 0
    while True:
        end, text, _ = ask_udisks(path, "Unmount", {})
        tries += 1
        if end != "DeviceBusy" or time.monotonic() - t >= float(limit):
            break
        time.sleep(0.1)
    print(f"{end}: {text} after {time.monotonic() - t:.2f} s, {tries} tries", flush=True)


def role_service(method, parameters):
    """One call to rouge-disks, over its socket: how it ended, and what came."""
    ask = json.dumps({"method": f"com.rougeos.Disks.{method}", "parameters": json.loads(parameters)})
    got = b""
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(180)
        try:
            s.connect("/run/rouge-disks/disks")
            try:
                s.sendall(ask.encode() + b"\0")
            except OSError:
                pass  # refused before it was read: the answer is there
            while not got.endswith(b"\0"):
                part = s.recv(65536)
                if not part:
                    break
                got += part
        except OSError as e:
            print(json.dumps([f"no answer: {e}", {}]), flush=True)
            return
    try:
        reply = json.loads(got.rstrip(b"\0"))
    except ValueError:
        print(json.dumps(["no answer", {}]), flush=True)
        return
    print(json.dumps([reply.get("error", "ok").rsplit(".", 1)[-1], reply.get("parameters", {})]), flush=True)


def role_views(line):
    """One call to the small program behind the service."""
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(30)
        try:
            s.connect(VIEWS)
            s.sendall(line.encode() + b"\n")
            s.shutdown(socket.SHUT_WR)
            print(s.recv(100).decode().strip() or "no answer", flush=True)
        except OSError as e:
            print(f"no answer: {e.strerror}", flush=True)


def role_word(volume, seconds="60"):
    """What the person's desktop does at the next `soon` of a volume: it says that it
    may rest, with the number of the file that says so."""
    def soon():
        state = json.loads(read(f"/run/rouge/disks/{os.getuid()}/state.json", "{}"))
        return next((state["written"] for d in state.get("disks", []) for v in d["volumes"] if (v["volume"], v.get("rest")) == (volume, "soon")), None)
    wait(soon, float(seconds), 0.02)
    role_service("MayRest", json.dumps({"volume": volume, "written": soon() or 0}))


def role_holder(path, mode):
    """Holds a folder open: `stays`, `lets-go` 0.3 s after the file says
    `closing`, or `after` looks at the folder again each second."""
    fd = os.open(path, os.O_RDONLY)
    print("holds", flush=True)
    while True:
        if mode == "lets-go" and '"closing":{' in read(f"/run/rouge/disks/{os.getuid()}/state.json"):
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


def role_sh(cmd):
    rc, o = sh(cmd)
    print(f"{rc}: {o}")


if __name__ == "__main__":
    guest_lib.test_machine_only()
    what, args = sys.argv[1], sys.argv[2:]
    name = what.replace("-", "_")
    (globals().get(f"role_{name}") or globals()[name])(*args)
