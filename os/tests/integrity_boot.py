"""integrity_boot.py: the start, the tamper tests, updates and the product images. Part of
integrity.py, which lists its files."""
import glob
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time

from integrity_lib import *  # noqa: E402,F401,F403
import vmtest  # noqa: E402
from vmtest import Facts  # noqa: E402
import person_times  # noqa: E402


# --- what is where on disk --------------------------------------------------

def dump_entries():
    """Parse the composefs dumpfile written while sealing: path -> fields."""
    if not hasattr(dump_entries, "cache"):
        text = sh("zstd", "-q", "-d", "-c", A.dump)
        entries = {}
        for line in text.splitlines():
            f = line.split(" ")
            if len(f) >= 10:
                entries[f[0]] = f
        dump_entries.cache = entries
    return dump_entries.cache


def object_of(osroot, path):
    """The content-store object that holds an OS file."""
    f = dump_entries()[path]
    payload = f[8]
    if payload in ("-", ""):
        raise RuntimeError(f"{path} has no external object (inline?)")
    cands = glob.glob(os.path.join(osroot, "composefs", "objects", payload))
    if not cands:
        raise RuntimeError(f"object {payload} for {path} not found")
    return cands[0]


def images(osroot):
    out = []
    for p in glob.glob(os.path.join(osroot, "composefs", "images", "*")):
        out.append(os.path.realpath(p))
    return out


def flip_and_replace(path, verity=True, offset=None):
    """An offline attacker's edit of a verity-protected file: the original
    cannot be opened for writing, so it is replaced by a copy with one byte
    changed, optionally with fs-verity enabled over the new content."""
    st = os.stat(path)
    data = bytearray(open(path, "rb").read())
    i = len(data) // 2 if offset is None else offset
    data[i] ^= 0x01
    tmp = path + ".tamper"
    with open(tmp, "wb") as f:
        f.write(data)
    os.chmod(tmp, st.st_mode & 0o7777)
    os.chown(tmp, st.st_uid, st.st_gid)
    os.unlink(path)
    os.rename(tmp, path)
    if verity:
        sh("fsverity", "enable", "--hash-alg=sha512", "--block-size=4096", path)
    return i


def flip_byte(path, offset):
    with open(path, "r+b") as f:
        f.seek(offset)
        b = f.read(1)
        f.seek(offset)
        f.write(bytes([b[0] ^ 0x01]))


def pe_sections(path):
    data = open(path, "rb").read()
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe + 6)[0]
    optsize = struct.unpack_from("<H", data, pe + 20)[0]
    sec = {}
    off = pe + 24 + optsize
    for i in range(nsec):
        name = data[off:off + 8].rstrip(b"\0").decode()
        vsize, vaddr, rsize, rptr = struct.unpack_from("<IIII", data, off + 8)
        sec[name] = (rptr, rsize, vsize)
        off += 40
    return sec


# --- the tests -----------------------------------------------------------------

STATE_CHECKS = [
    ("os-release", "grep -E '^(PRETTY_NAME|VARIANT_ID)=' /etc/os-release"),
    ("secure boot", "bootctl status 2>/dev/null | grep -iE 'secure boot|measured|tpm2 support|stub' | head -8"),
    ("cmdline", "cat /proc/cmdline"),
    ("root mount", "findmnt -rno SOURCE,FSTYPE,OPTIONS /"),
    ("etc and var", "findmnt -rno TARGET,SOURCE,FSTYPE,OPTIONS /etc; findmnt -rno TARGET,SOURCE,FSTYPE,OPTIONS /var; findmnt -rno TARGET,SOURCE,FSTYPE,OPTIONS /sysroot"),
    ("verity errors", "journalctl -k -b --no-pager | grep -c 'FILE CORRUPTED'; journalctl -k -b --no-pager | grep 'FILE CORRUPTED' | head -3"),
    ("lockdown", "cat /sys/kernel/security/lockdown; cat /proc/sys/kernel/tainted"),
    ("kernel", "uname -r; grep -c . /proc/modules"),
    ("module key", "cat /proc/keys 2>/dev/null | grep -i asymmetri | head -5"),
    ("bootc status", "bootc status 2>&1 | head -30"),
    ("failed units", "systemctl --failed --no-legend --plain | head -20; systemctl is-system-running"),
    ("pcr7", "tpm2_pcrread sha256:7,11,12 2>&1 | tail -4"),
    ("file caps", "getcap /usr/bin/newuidmap /usr/bin/newgidmap 2>&1"),
    ("machine-id", "cat /etc/machine-id"),
    ("hostname", "cat /proc/sys/kernel/hostname"),
    # One path per findmnt: given two, findmnt reads them as a source and a
    # target and prints nothing (integrity run 48935850271).
    ("data mounts", "findmnt -rno TARGET,SOURCE,FSTYPE,OPTIONS /home; findmnt -rno TARGET,SOURCE,FSTYPE,OPTIONS /var/lib/rouge/machine"),
    # logind is the only seat manager (T140): seatd is not in the product
    # image, and in the TEST image (anvil links libseat) it is not enabled.
    ("seats", "loginctl list-seats --no-legend; loginctl list-sessions --no-legend; "
              "systemctl is-enabled seatd.service 2>&1; systemctl is-active seatd.service 2>&1; getent group video seat"),
]


def state(v):
    out = {}
    for name, cmd in STATE_CHECKS:
        try:
            rc, o = v.run(cmd, timeout=60)
            out[name] = o
        except vmtest.Timeout as e:
            out[name] = f"timeout: {e}"
    return out


def fmt_state(st):
    return "\n".join(f"[{k}]\n{v}" for k, v in st.items())


READBACK = (
    "cd /sysroot/composefs/objects && find . -type f > /run/objs; wc -l < /run/objs; "
    "bad=$(while read -r f; do cat \"$f\" >/dev/null 2>&1 || echo \"$f\"; done < /run/objs); "
    "echo \"unreadable: $(printf '%s' \"$bad\" | grep -c .)\"; printf '%s\\n' \"$bad\" | head -5 | "
    "while read -r f; do [ -n \"$f\" ] && echo \"$f inode $(stat -c %i \"$f\") size $(stat -c %s \"$f\")\"; done; "
    "sync; echo 3 > /proc/sys/vm/drop_caches; "
    "again=$(printf '%s\\n' \"$bad\" | while read -r f; do [ -n \"$f\" ] && { cat \"$f\" >/dev/null 2>&1 || echo \"$f\"; }; done | grep -c .); "
    "echo \"still unreadable after dropping caches: $again\"; "
    "echo \"kernel fs-verity mismatch messages this boot: $(journalctl -k -b --no-pager | grep -c 'FILE CORRUPTED')\"")


REPRO = os.path.join(os.path.dirname(os.path.abspath(__file__)), "verity-repro.py")
# The reproduction matrix for Q109 (os/tests/verity-repro.py), run inside
# the booted image on loop devices backed by memory: no virtual disk is
# involved, so only the guest kernel's filesystem read path is measured.
REPRO_CASES = [
    ("btrfs-zstd-ra4096", "--fs btrfs --write-opts compress-force=zstd --read-ahead-kb 4096"),
    ("btrfs-chunked64-ra4096", "--fs btrfs --chunk-kib 64 --read-ahead-kb 4096"),
    ("btrfs-chunked4-ra4096", "--fs btrfs --chunk-kib 4 --read-ahead-kb 4096"),
    ("btrfs-chunked64-ra128", "--fs btrfs --chunk-kib 64"),
    ("btrfs-plain-ra4096", "--fs btrfs --read-ahead-kb 4096"),
    ("btrfs-chunked64-ra0", "--fs btrfs --chunk-kib 64 --read-ahead-kb 0"),
    ("ext4-chunked64-ra4096", "--fs ext4 --chunk-kib 64 --read-ahead-kb 4096"),
]


def t_verity_repro():
    """V1: the smallest reproduction of Q109, inside the booted image."""
    d = overlay("V1")
    out = []
    with vm(d, "V1", memory=6144) as v:
        v.login(300)
        push_file(v, REPRO, "/run/verity-repro.py")
        _, k = v.run("uname -r")
        out.append(f"kernel: {k}")
        for label, args in REPRO_CASES:
            _, o = v.run(f"python3 -I /run/verity-repro.py {args} --files 32 --size-mib 4 --passes 3 "
                         f"--workdir /run --label {label} 2>&1 | grep -E 'SUMMARY|EXTENTS|Error|error'", timeout=900)
            out.append(o)
        _, o = v.run("journalctl -k -b --no-pager | grep 'FILE CORRUPTED' | head -3")
        out.append(f"first messages:\n{o}")
        v.poweroff()
    text = "\n".join(out)
    wrong = sum(int(x) for x in re.findall(r"wrong_content=(\d+)", text))
    msgs = sum(int(x) for x in re.findall(r"corrupted_messages=(\d+)", text))
    record("V1", "Q109 reproduction: fs-verity files on btrfs and ext4, read back cold, inside the booted image",
           "Recorded: kernel FILE CORRUPTED messages and EIO per case; never any wrong content",
           "recorded" if wrong == 0 else False, text, corrupted_messages=msgs)


def t_baseline():
    """B0: the untouched sealed disk boots under Secure Boot."""
    d = overlay("B0")
    with vm(d, "B0") as v:
        try:
            secs = v.login(300)
        except vmtest.Timeout as e:
            record("B0", "Untouched sealed disk, Secure Boot on", "Logs in; Secure Boot enabled; /proc/cmdline equals the signed command line; root mounted with verity=require; every object of the store reads back; no fs-verity mismatch message",
                   False, f"{e}\n{tail(v)}")
            return None
        st = state(v)
        # Every object of the store, read inside the booted system: which
        # fail fs-verity, and whether they still fail after the caches are
        # dropped (a disk problem) or not (a read-path problem).
        _, st["verity read-back"] = v.run(READBACK, timeout=1500)
        signed = open(A.uki_cmdline).read().strip()
        ok = ("enabled" in st["secure boot"].lower() and st["cmdline"].strip() == signed
              and "verity=require" in st["root mount"]
              and "unreadable: 0" in st["verity read-back"]
              and "still unreadable after dropping caches: 0" in st["verity read-back"]
              # Strict (Q109): not one fs-verity mismatch on an untouched disk.
              and "kernel fs-verity mismatch messages this boot: 0" in st["verity read-back"])
        record("B0", "Untouched sealed disk, Secure Boot on",
               "Logs in; Secure Boot enabled; /proc/cmdline equals the signed command line; root mounted with verity=require; every object of the store reads back; no fs-verity mismatch message",
               ok, f"login after {secs:.0f} s\nsigned cmdline: {signed}\n{fmt_state(st)}", boot_seconds=round(secs, 1))
        v.poweroff()
        A.baseline = st
        return st


# S1 (spec 24 section 12): which network-waiting units the boot started. A
# unit that never left the inactive state has both timestamps at 0; one that
# left it after the boot finished (the manager's FinishTimestampMonotonic) was
# started later, by a timer for instance (fwupd-refresh.timer fires after
# 15 minutes and a delay), and is reported but not counted. Template instances
# (a name with @ and a card's name) are listed only once loaded,
# which is enough: an instance the boot never loaded never ran.
NET_WAIT_UNITS = (
    "echo \"finish $(systemctl show -P FinishTimestampMonotonic)\"; "
    "for u in network-online.target $( { systemctl list-unit-files --no-legend --plain '*-wait-online*.service'; "
    "systemctl list-units --all --no-legend --plain '*-wait-online*.service'; } "
    "| awk '{print $1}' | grep -v '@\\.service$' | sort -u); do "
    "echo \"unit $u $(systemctl show -P InactiveExitTimestampMonotonic \"$u\") "
    "$(systemctl show -P ActiveEnterTimestampMonotonic \"$u\") $(systemctl show -P ActiveState \"$u\")\"; done")


# What is enabled (spec 24 section 12): our preset files' rules, and every
# enable link under /etc/systemd (made by preset-all when the image was
# composed; /etc is rebuilt from the image at every boot).
OUR_PRESETS = ("for f in /usr/lib/systemd/system-preset/*rouge*.preset /usr/lib/systemd/user-preset/*rouge*.preset; do "
               "grep -Ev '^[[:space:]]*(#|$)' \"$f\" | sed \"s|^|rule $f |\"; done")
ENABLE_LINKS = "find /etc/systemd/system /etc/systemd/user -type l -printf 'link %p %l\\n' | sort"
# Units that systemd runs when /etc or /var looks newer than /usr
# (ConditionNeedsUpdate=). The image ships the stamps, so none may run.
NEEDS_UPDATE = ("ldconfig.service", "systemd-sysusers.service", "systemd-hwdb-update.service",
                "systemd-journal-catalog-update.service", "systemd-update-done.service")
NEEDS_UPDATE_CMD = ("for u in " + " ".join(NEEDS_UPDATE) + "; do "
                    "echo \"unit $u $(systemctl show -P ConditionResult $u) $(systemctl show -P ExecMainStartTimestampMonotonic $u)\"; done; "
                    "echo \"catalog $(journalctl --list-catalog --no-pager 2>/dev/null | grep -c .)\"")


# T096: the units that touch the ESP at boot, and the TPM setup, with their
# monotonic timestamps (microseconds) and their own messages.
ESP_UNITS = ("boot.automount boot.mount systemd-boot-update.service systemd-boot-random-seed.service "
             "systemd-tpm2-setup.service systemd-random-seed.service local-fs.target sysinit.target "
             "systemd-journal-flush.service systemd-tmpfiles-setup.service")
ESP_TIMELINE = (
    "for u in " + ESP_UNITS + " $(systemctl list-units --all --no-legend --plain 'systemd-fsck@*' | awk '{print $1}'); do "
    "echo \"$u $(systemctl show -P ActiveState $u) cond=$(systemctl show -P ConditionResult $u) "
    "left=$(systemctl show -P InactiveExitTimestampMonotonic $u) active=$(systemctl show -P ActiveEnterTimestampMonotonic $u) "
    "exec=$(systemctl show -P ExecMainStartTimestampMonotonic $u)-$(systemctl show -P ExecMainExitTimestampMonotonic $u)\"; done; "
    "echo '[boot.mount after]'; systemctl show -P After boot.mount; "
    "echo '[devices and targets]'; for u in $(systemctl list-units --all --plain --no-legend 'dev-vda*' 'blockdev@*' "
    "systemd-udevd.service systemd-udev-trigger.service | awk '{print $1}'); do "
    "echo \"$u $(systemctl show -P ActiveState \"$u\") left=$(systemctl show -P InactiveExitTimestampMonotonic \"$u\") "
    "active=$(systemctl show -P ActiveEnterTimestampMonotonic \"$u\")\"; done; "
    "echo '[everything from the request to the mount]'; journalctl -b -o short-monotonic --no-pager 2>&1 "
    "| sed -n '/Got automount request for \\/boot/,/Mounted EFI System Partition/p' | grep -v ' audit' | head -120; "
    "echo '[journal]'; journalctl -b -o short-monotonic --no-pager -u boot.automount -u boot.mount -u 'systemd-fsck@*' "
    "-u systemd-boot-update.service -u systemd-boot-random-seed.service -u systemd-tpm2-setup.service 2>&1 | head -60; "
    "echo '[tpm2 setup state]'; ls -l /run/systemd/tpm2-srk-public-key.* /var/lib/systemd/tpm2-srk-public-key.* "
    "/run/systemd/nvpcr /var/lib/systemd/nvpcr /boot/loader/credentials /usr/lib/nvpcr 2>&1; "
    "tpm2_getcap handles-persistent 2>&1 | tr '\\n' ' '; echo")
# Where the switch from the initramfs goes: PID 1's messages from the last
# initrd unit to the first units of the real root.
SWITCH_TIMELINE = ("journalctl -b -o short-monotonic --no-pager _PID=1 2>&1 "
                   "| sed -n '/Starting.*Switch Root/,/Reached target.*Local File Systems/p' | head -40")


# The start-up measurement S1 keeps for every boot (T096): systemd-analyze's
# stages, and the activation time of the units start-up work has touched.
# Recorded in results.json as `startup`; one bound only, USERSPACE_LIMIT.
WATCHED_UNITS = ("systemd-boot-update.service", "systemd-boot-random-seed.service",
                 "systemd-tpm2-setup.service", "systemd-tpm2-setup-early.service",
                 "initrd-switch-root.service", "rouge-machine-area.service", "boot.mount")
WATCHED_CMD = ("systemd-analyze blame --no-pager 2>/dev/null | grep -E ' (" +
               "|".join(u.replace(".", "\\.") for u in WATCHED_UNITS) + ")$'")
# Userspace (switch from the initramfs to graphical.target) above this, in
# any boot of S1, fails it. Generous on purpose: shared runners vary single
# boots by about 3 s (spec 24 section 12.6), userspace was 4.1 to 4.4 s on
# main on 2026-12-18 and 10.9 s before the start-up work began (12.6), so
# only a regression of the size that work removed trips it.
USERSPACE_LIMIT = 12.0


def span(t):
    """Seconds in one of systemd's time spans ('1min 2.5s', '990ms', '5us')."""
    total = 0.0
    for n, u in re.findall(r"([\d.]+)\s*(min|ms|us|µs|s)\b", t):
        total += float(n) * {"min": 60, "s": 1, "ms": 1e-3, "us": 1e-6, "µs": 1e-6}[u]
    return round(total, 3)


def startup_record(texts):
    """One entry per boot from systemd-analyze's line and the watched units'
    blame lines, in the order the texts give them."""
    boots = []
    for t in texts:
        b = {}
        m = re.search(r"Startup finished in (.*?)= ", t)
        if m:
            for val, stage in re.findall(r"([^+]+?) \((\w+)\)", m.group(1)):
                b[stage] = span(val)
        units = {}
        for line in t.splitlines():
            f = line.strip().rsplit(" ", 1)
            if len(f) == 2 and f[1] in WATCHED_UNITS:
                units[f[1]] = span(f[0])
        b["units"] = units
        boots.append(b)
    return boots


# Restarts after the first boot in S1, for the spread of start-up times.
STARTUP_REBOOTS = 3


def check_enabled(presets_out, links_out):
    """Compare the enable links with our preset files' rules.

    Returns (problems, table): a problem is a unit enabled although the first
    of our rules that matches it is not `enable` (or none does), an `enable`
    rule that names no enabled unit, or a file of ours (10-rouge.preset) whose
    last rule is not `disable *`."""
    import fnmatch
    rules = {"system": [], "user": []}  # (file, action, pattern), in file-name order
    for line in presets_out.splitlines():
        f = line.split()
        if len(f) >= 4 and f[0] == "rule" and f[2] in ("enable", "disable"):
            scope = "user" if "/user-preset/" in f[1] else "system"
            rules[scope].append((f[1], f[2], f[3]))
    for scope in rules:
        rules[scope].sort(key=lambda r: os.path.basename(r[0]))
    enabled = {"system": {}, "user": {}}  # unit -> [link paths]
    masked = []
    for line in links_out.splitlines():
        f = line.split()
        if len(f) != 3 or f[0] != "link":
            continue
        scope = "user" if f[1].startswith("/etc/systemd/user/") else "system"
        if f[2] == "/dev/null":
            masked.append(f[1])
            continue
        enabled[scope].setdefault(os.path.basename(f[2]), []).append(f[1])
    problems, table, used = [], [], set()
    for scope in ("system", "user"):
        ours = [r for r in rules[scope] if os.path.basename(r[0]) == "10-rouge.preset"]
        if not ours or (ours[-1][1], ours[-1][2]) != ("disable", "*"):
            problems.append(f"{scope}: 10-rouge.preset missing or its last rule is not 'disable *'")
        for unit in sorted(enabled[scope]):
            first = next((r for r in rules[scope] if fnmatch.fnmatchcase(unit, r[2])), None)
            if first is None or first[1] != "enable":
                problems.append(f"{scope}: {unit} is enabled but not on our list "
                                f"({'no rule of ours' if first is None else 'first rule: ' + ' '.join(first)})")
                table.append(f"{scope} {unit} NOT ON THE LIST")
            else:
                used.add((scope,) + first)
                table.append(f"{scope} {unit} {os.path.basename(first[0])}")
        for r in rules[scope]:
            if r[1] == "enable" and (scope,) + r not in used:
                problems.append(f"{scope}: '{r[1]} {r[2]}' in {os.path.basename(r[0])} names no enabled unit")
    if masked:
        table.append("masked: " + ", ".join(masked))
    return problems, table


def enabled_here():
    """`integrity.py enabled`, run inside an image (the lint job, on every
    image; task T247): fail if a unit is enabled that our preset files do not
    name. S1 checks the same on the booted TEST image, and more."""
    def read(command):
        return subprocess.run(["sh", "-c", command], capture_output=True, text=True, check=True).stdout

    problems, table = check_enabled(read(OUR_PRESETS), read(ENABLE_LINKS))
    bad = [p for p in problems if "is enabled but not on our list" in p]
    print("\n".join(bad) or f"enabled units: {len(table)} read, all on our list")
    if bad or not table:
        sys.exit(1)


# What may listen on the network, loopback aside (task T247): (protocol,
# program, port; None for any) with the reason. S1 reads the TEST image, which
# has the product's units and the development door: the product has no shell.
LISTENERS = {
    # Its DHCP client for IPv4 listens to nobody: before it has an address it
    # reads the card itself, and after that its socket is tied to the server.
    ("udp", "NetworkManager", 546): "DHCPv6, when a router asks for it",
    ("udp", "avahi-daemon", None): "mDNS (5353) and its port for one-off queries (Q157)",
    ("udp", "systemd-timesyn", None): "the clock's own port while it asks a time server",
    ("tcp", "sshd", 22): "the development door, in the TEST image alone",
}


# The UDP sockets that wait for anybody, in ss's columns. ss itself asks the
# kernel's UDP_DIAG, which ours has not, and since iproute2 7.4 it no longer
# reads /proc/net in its place.
UDP_WAITING = r"""python3 -I - <<'END'
import glob, os, socket, struct
held = {}
for fd in glob.glob("/proc/[0-9]*/fd/*"):
    try:
        held.setdefault(os.readlink(fd), open(fd.split("/fd/")[0] + "/comm").read().strip())
    except OSError:
        pass
for name, family in (("udp", socket.AF_INET), ("udp6", socket.AF_INET6)):
    for line in open("/proc/net/" + name).readlines()[1:]:
        f = line.split()
        if f[3] != "07":
            continue
        ip, port = f[1].split(":")
        words = [int(ip[i:i + 8], 16) for i in range(0, len(ip), 8)]
        ip = socket.inet_ntop(family, struct.pack(f"={len(words)}I", *words))
        ip = f"[{ip}]" if name == "udp6" else ip
        who = held.get(f"socket:[{f[9]}]", "?")
        print(f'udp UNCONN 0 0 {ip}:{int(port, 16)} *:* users:(("{who}"))')
END"""


def listening_problems(out):
    """What `ss -Hlntp` and UDP_WAITING show that LISTENERS does not allow.
    Output without avahi's mDNS port was not read, and is a problem too."""
    problems, read = [], False
    for line in out.replace("\r", "").splitlines():
        f = line.split()
        if len(f) < 6 or f[0] not in ("udp", "tcp"):
            continue
        address, port = f[4].rsplit(":", 1)
        if address.startswith(("127.", "[::1]")):
            continue
        program = (re.search(r'\(\("([^"]*)"', line) or [None, "?"])[1]
        read = read or (program, port) == ("avahi-daemon", "5353")
        if (f[0], program, int(port)) not in LISTENERS and (f[0], program, None) not in LISTENERS:
            problems.append(f"listens: {f[0]} {f[4]} {program}")
    return problems if read else problems + ["the list of listening sockets was not read"]


# udisks2 is not started with the system (T322): the bus starts it when a
# program first asks. The first to ask is rouge-disks (T2034), which starts
# with the first sign-in, here root's on the console. So: no unit wants
# udisks2, only a person's manager wants rouge-disks, and neither ran before
# somebody signed in. Asked, udisks then knows the removable disk of the
# machine. Its label is not read here: ours gives each volume another (G29).
UDISKS_STATE = ("at() { systemctl show -P InactiveExitTimestampMonotonic \"$1\"; }; "
                "echo \"udisks2 wanted by: $(systemctl show -P WantedBy -P RequiredBy udisks2.service | xargs)\"; "
                "echo \"rouge-disks wanted by: $(systemctl show -P WantedBy -P RequiredBy rouge-disks.service | xargs)\"; "
                "echo \"udisks2 at: $(at udisks2.service)\"; echo \"rouge-disks at: $(at rouge-disks.service)\"; "
                "for u in $(systemctl list-units --all --plain --no-legend 'user@*.service' | awk '{print $1}'); do "
                "echo \"signed in at: $(at $u)\"; done")
UDISKS_ASK = ("udisksctl status 2>&1; udisksctl info -b /dev/disk/by-id/usb-QEMU_QEMU_HARDDISK* 2>&1 | grep -E 'Drive:'; "
              "echo \"state $(systemctl show -P ActiveState udisks2.service)\"")


def udisks_problems(before, after):
    """What is wrong with the two readings of the removable disk's test."""
    seen = {}
    for line in before.splitlines():
        name, colon, value = line.partition(":")
        if colon:
            seen.setdefault(name.strip(), []).append(value.strip())
    units = {u: seen.get(f"{u} wanted by", ["not read"])[0].split() for u in ("udisks2", "rouge-disks")}
    bad = [f"udisks2 is wanted by {' '.join(units['udisks2'])}"] if units["udisks2"] else []
    others = [u for u in units["rouge-disks"] if not re.fullmatch(r"user@\d+\.service", u)]
    if others or not units["rouge-disks"]:
        bad.append(f"rouge-disks is wanted by {' '.join(others) or 'nobody'}")
    people = [int(t) for t in seen.get("signed in at", []) if t.isdigit() and int(t) > 0]
    if not people:
        bad.append("nobody signed in")
    for u in ("udisks2", "rouge-disks"):
        at = seen.get(f"{u} at", [""])[0]
        if not at.isdigit():
            bad.append(f"when {u} started was not read")
        # A second of grace: nothing orders the disk service after the
        # manager that wants it, and it was seen 13 to 17 ms ahead.
        elif people and 0 < int(at) < min(people) - 1_000_000:
            bad.append(f"{u} started before anybody signed in")
    bad += [f"asked, not seen: {w}" for w in ("QEMU HARDDISK", "drives/QEMU_QEMU_HARDDISK", "state active")
            if w not in after]
    return bad


def t_startup():
    """S1: nothing in the boot waits for the network; only our list of units
    is enabled; nothing redoes at boot what the image already holds;
    start-up timings recorded.

    No time threshold: these are timings in a VM on a shared CI runner, not
    on hardware."""
    title = "Start-up: nothing waits for the network; only our units are enabled; systemd-analyze recorded"
    crit = ("Once the boot has finished (systemctl is-system-running --wait), neither network-online.target nor "
            "any *-wait-online.service unit was started before the boot finished; every enabled system and user unit "
            "is enabled by a rule of our preset files, every 'enable' rule of ours names an enabled unit, and our "
            "10-rouge.preset files end with 'disable *'; only what LISTENERS names listens on the network; none of the ConditionNeedsUpdate units (" + ", ".join(NEEDS_UPDATE) +
            ") ran, and the journal's catalog is readable; the login banner names Rouge and its variant, not the "
            "platform (T076); nothing in the start waits for a graphics card's driver: status lines only when "
            "something fails, no splash, dm_crypt loaded without waiting, text prompts after the account service "
            "(T1495); userspace start-up is at most " + str(USERSPACE_LIMIT) + " s in each of the boots; "
            "the systemd-analyze line, the top 15 of "
            "systemd-analyze blame and systemd-analyze critical-chain are recorded, with no threshold; "
            "no unit of the start wants udisks2, neither it nor our disk service ran before somebody signed in, and "
            "whoever asks gets the USB disk of the machine (T322, T2034)")
    d = overlay("S1")
    usb = os.path.join(A.work, "s1-usb.img")
    with open(usb, "wb") as f:
        f.truncate(64 << 20)
    sh("mkfs.ext4", "-q", "-F", "-L", "T322USB", usb)
    stick = ["-device", "qemu-xhci,id=t322", "-drive", f"if=none,id=t322stick,format=raw,file={usb}",
             "-device", "usb-storage,bus=t322.0,drive=t322stick,removable=on"]
    with vm(d, "S1", extra_args=stick) as v:
        try:
            secs = v.login(300)
        except vmtest.Timeout as e:
            record("S1", title, crit, False, f"{e}\n{tail(v)}")
            return
        out = {}
        try:
            _, out["system state"] = v.run("systemctl is-system-running --wait", timeout=300)
        except vmtest.Timeout as e:
            out["system state"] = f"timeout: {e}"
        for name, cmd in [
            ("systemd-analyze", "systemd-analyze 2>&1"),
            ("blame (top 15)", "systemd-analyze blame --no-pager 2>&1 | head -15"),
            # Device units fill the top of blame in a VM; the services are what we control.
            ("blame without devices (top 15)", "systemd-analyze blame --no-pager 2>&1 | grep -v '\\.device$' | head -15"),
            ("critical-chain", "systemd-analyze critical-chain --no-pager 2>&1"),
            ("network waits", NET_WAIT_UNITS),
            ("what would pull network-online.target", "systemctl list-dependencies --reverse --plain --no-pager network-online.target 2>&1"),
            ("jobs still queued", "systemctl list-jobs --no-legend --plain 2>&1"),
            # For the inventory of what runs at boot (spec 24 section 12).
            ("blame (all)", "systemd-analyze blame --no-pager 2>&1"),
            ("sockets, timers and paths", "systemctl list-units --type=socket,timer,path --no-legend --plain --no-pager 2>&1"),
            ("network", "nmcli -t -f DEVICE,TYPE,STATE,CONNECTION device 2>&1 | head -8; ip -color=never -4 -br addr"),
            ("failed units", "systemctl --failed --no-legend --plain | head -20"),
            ("our presets", OUR_PRESETS),
            ("enable links", ENABLE_LINKS),
            ("needs-update units", NEEDS_UPDATE_CMD),
            # Recorded, not checked: what the pcrlock services leave behind and
            # whether anything uses it (spec 24 section 12, spec 21, Q131).
            ("pcrlock", "for u in $(systemctl list-units --all --no-legend --plain 'systemd-pcrlock*' | awk '{print $1}'); do "
                        "echo \"$u $(systemctl show -P ActiveState $u) $(systemctl show -P Result $u) cond=$(systemctl show -P ConditionResult $u)\"; done; "
                        "ls -l /var/lib/systemd/pcrlock.json /var/lib/pcrlock.d 2>&1; "
                        "esp=$(bootctl --print-esp-path 2>/dev/null); echo \"esp $esp\"; ls -l \"$esp/loader/credentials\" 2>&1; "
                        "tpm2_getcap handles-nv-index 2>&1 | tr '\\n' ' '; echo; "
                        "journalctl -b -o cat --no-pager -u 'systemd-pcrlock*' 2>&1 | tail -25; "
                        "for d in $(lsblk -rno PATH,FSTYPE | awk '$2==\"crypto_LUKS\"{print $1}') $(losetup -nO BACK-FILE,NAME 2>/dev/null | awk '{print $2}'); do "
                        "cryptsetup isLuks \"$d\" 2>/dev/null && echo \"luks $d tokens: $(cryptsetup luksDump \"$d\" 2>/dev/null | sed -n '/^Tokens:/,/^Digests:/p' | tr -s ' \\n' ' ')\"; done"),
            # How many NV indices the TPM holds after the boot: with pcrlock off
            # (spec 24 section 12.7) a new one per boot would show here as a leak.
            ("tpm nv indices", "echo \"nv indices $(tpm2_getcap handles-nv-index 2>/dev/null | grep -c '^-')\"; "
                               "tpm2_getcap handles-nv-index 2>&1 | tr '\\n' ' '"),
            # What listens on the network (task T247).
            ("listening", "ss -Hlntp | sed 's/^/tcp /'; " + UDP_WAITING),
            # T096: when each unit that touches the ESP (/boot, an automount of
            # systemd-gpt-auto-generator) and the TPM setup left the inactive
            # state and became active, and their own messages (spec 24
            # section 12.11: the ESP's mount waited for PID 1's limit on
            # reading the mount table).
            ("watched units", WATCHED_CMD),
            ("esp timeline", ESP_TIMELINE),
            ("switch-root timeline", SWITCH_TIMELINE),
            # What would wait for a graphics card's driver (T1495, spec 24
            # section 12.13).
            ("console", "echo \"status $(systemd-analyze cat-config systemd/system.conf | sed -n 's/^ShowStatus=//p' | tail -1)\"; echo \"splash $(command -v plymouthd || echo none)\"; "
                        "echo \"dm_crypt $(modprobe -c | grep -c '^options dm_crypt async_probe=1$')\"; "
                        "echo \"text logins $(systemd-analyze cat-config systemd/logind.conf | grep -c '^NAutoVTs=0$')\"; "
                        "for u in getty@tty1 $(systemctl list-units --no-legend --plain 'serial-getty@*.service' | awk '{print $1}'); do "
                        "echo \"prompt $u $(systemctl show -P After $u | tr ' ' '\\n' | grep -cx rouge-accounts.service)\"; done"),
            ("counts", "echo \"services started $(systemd-analyze blame --no-pager 2>/dev/null | grep -c '\\.service$')\"; "
                       "echo \"units active $(systemctl list-units --state=active --no-legend --plain | wc -l)\"; "
                       "echo \"enable links $(find /etc/systemd/system /etc/systemd/user -type l | wc -l)\""),
        ]:
            try:
                _, out[name] = v.run(cmd, timeout=120)
            except vmtest.Timeout as e:
                out[name] = f"timeout: {e}"
        for name, cmd in [("udisks before", UDISKS_STATE), ("udisks asked", UDISKS_ASK)]:
            try:
                _, out[name] = v.run(cmd, timeout=120)
            except vmtest.Timeout as e:
                out[name] = f"timeout: {e}"
        # More boots of the same disk, recorded only: single boots in a VM on a
        # shared runner vary by seconds, and the first boot also creates the
        # machine area. Restarts, not new disks.
        again = []
        boot_texts = [out["systemd-analyze"] + "\n" + out["watched units"]]
        for i in range(STARTUP_REBOOTS):
            mark = v.mark()
            v.send("\nsystemctl reboot\n")
            if not relogin(v, mark):
                again.append(f"boot {i + 2}: no login after the restart")
                break
            try:
                _, o = v.run("systemctl is-system-running --wait >/dev/null; systemd-analyze 2>&1 | head -1; "
                             "systemd-analyze blame --no-pager 2>&1 | grep -v '\\.device$' | head -8; "
                             "echo \"services started $(systemd-analyze blame --no-pager 2>/dev/null | grep -c '\\.service$')\"; "
                             + WATCHED_CMD + "; "
                             "echo \"nv indices $(tpm2_getcap handles-nv-index 2>/dev/null | grep -c '^-')\"", timeout=300)
            except vmtest.Timeout as e:
                o = f"timeout: {e}"
            again.append(f"boot {i + 2}:\n{o}")
            boot_texts.append(o)
        out["more boots"] = "\n".join(again)
        named, named_ev = banner(v)
        v.poweroff()
    started, later = [], []
    seen, finish = 0, 0
    for line in out["network waits"].splitlines():
        f = line.split()
        if len(f) == 2 and f[0] == "finish" and f[1].isdigit():
            finish = int(f[1])
        elif len(f) >= 4 and f[0] == "unit":
            seen += 1
            left = int(f[2]) if f[2].isdigit() else 0
            if left == 0 and f[3].isdigit() and int(f[3]) > 0:
                left = int(f[3])
            if left > 0:
                (started if finish == 0 or left <= finish else later).append(" ".join(f[1:]))
    problems, enabled_table = check_enabled(out["our presets"], out["enable links"])
    problems += listening_problems(out["listening"])
    startup = startup_record(boot_texts)
    slow = [f"boot {i + 1}: {b['userspace']} s" for i, b in enumerate(startup)
            if b.get("userspace", 0) > USERSPACE_LIMIT]
    measured = all("userspace" in b for b in startup)
    ran, catalog, checked = [], 0, 0
    for line in out["needs-update units"].splitlines():
        f = line.split()
        if len(f) >= 3 and f[0] == "unit":
            checked += 1
            if f[2] == "yes":
                ran.append(f[1])
        elif len(f) == 2 and f[0] == "catalog" and f[1].isdigit():
            catalog = int(f[1])
    console = [line.strip() for line in out["console"].splitlines() if line.strip()]
    prompts = [line for line in console if line.startswith("prompt ")]
    waits = [f"not so: {want}" for want in ("status auto", "splash none", "dm_crypt 1", "text logins 1") if want not in console]
    waits += [line for line in prompts if not line.endswith(" 1")] + ([] if len(prompts) > 1 else ["prompts not seen"])
    # The check must have seen network-online.target and the boot's end, or
    # it proves nothing; likewise the preset rules and the needs-update units.
    ok = (seen > 0 and finish > 0 and not started and "Startup finished" in out["systemd-analyze"]
          and bool(enabled_table) and not problems and checked == len(NEEDS_UPDATE) and not ran and catalog > 0 and named
          and measured and not slow and not waits)
    udisks = udisks_problems(out["udisks before"], out["udisks asked"])
    ok = ok and not udisks
    ev = (f"login after {secs:.0f} s\n"
          f"network-waiting units started by the boot: {', '.join(started) if started else 'none'} ({seen} checked)\n"
          f"started after the boot finished (not counted): {', '.join(later) if later else 'none'}\n"
          f"enabled units not on our list, or rules of ours that enable nothing: {len(problems)}\n"
          + "".join(f"  {p}\n" for p in problems)
          + f"ConditionNeedsUpdate units that ran: {', '.join(ran) if ran else 'none'} ({checked} checked); "
          f"journal catalog lines: {catalog}\n{named_ev}\n"
          f"udisks2 started on demand, not before a sign-in: {'; '.join(udisks) if udisks else 'yes, with the USB disk'}\n"
          f"what could wait for a graphics card's driver: {'; '.join(waits) if waits else 'nothing'} ({'; '.join(console)})\n"
          f"start-up per boot (s; userspace over {USERSPACE_LIMIT} s fails: {', '.join(slow) if slow else 'none'}):\n"
          + "".join(f"  boot {i + 1}: " + ", ".join(f"{k} {v}" for k, v in b.items() if k != "units")
                    + "; " + ", ".join(f"{u.split('.')[0]} {t}" for u, t in sorted(b["units"].items())) + "\n"
                    for i, b in enumerate(startup))
          + "[enabled units and the file of ours that enables each]\n" + "\n".join(enabled_table) + "\n"
          + fmt_state(out))
    record("S1", title, crit, ok, ev, boot_seconds=round(secs, 1),
           systemd_analyze=out["systemd-analyze"], blame_top15=out["blame (top 15)"],
           blame_top15_without_devices=out["blame without devices (top 15)"],
           critical_chain=out["critical-chain"], network_waits_started=started,
           network_waits_started_later=later, enabled_units=enabled_table,
           enabled_problems=problems, needs_update_ran=ran, counts=out["counts"], more_boots=out["more boots"],
           startup=startup, userspace_limit=USERSPACE_LIMIT)


# Written by E1 and expected to survive a reboot: the users' folders and the
# machine's area are the only places outside the ESP that persist (spec 04
# section 1.3; spec 21 section 2.6).
# The users' subvolume (@homes) is mounted at /var/lib/rouge/homes, and /home
# is a tmpfs of mount points (spec 26 section 2).
HOMES = "/var/lib/rouge/homes"
PERSISTENT = [f"{HOMES}/rouge-marker", "/var/lib/rouge/machine/rouge-marker", "/var/lib/rouge/area/shared/rouge-marker",
              # TEST IMAGE ONLY: the journal, bound from @machine (spec 22,
              # "Evidence for a stuck suspend or resume").
              "/var/log/journal/rouge-marker"]
# The machine area (spec 23 section 2.1): an encrypted image file in
# @machine, mounted at /var/lib/rouge/area. It persists because @machine does.
AREA_MOUNTS = ("/var/lib/rouge/area",)


# A computer that was never named (T1946, os/docs/computer-answers.md): the
# name it runs with, and the one the machine ID gives, as hostnamed computes it.
NAME_STATE = ("echo \"$(cat /proc/sys/kernel/hostname) "
              "$(busctl --timeout=30 get-property org.freedesktop.hostname1 /org/freedesktop/hostname1 "
              "org.freedesktop.hostname1 DefaultHostname | cut -d'\"' -f2)\"")


def t_transient():
    """E1 (item 2 and T9): writes outside users' folders and the machine
    area do not survive; writes inside them do; the machine ID is stable."""
    d = overlay("E1")
    crit = ("Files written as root to /etc, /var, /var/roothome and every other writable non-tmpfs mount "
            "are gone after a reboot, as is a file written in /home (in memory), except under /var/lib/rouge/homes (@homes), /var/lib/rouge/machine (@machine), the machine "
            "area opened from an image file in @machine (/var/lib/rouge/area) and, in the "
            "TEST image only, the journal (/var/log/journal, bound from @machine), which survive; /usr cannot be written; /var/lib/rouge/homes and the machine area are btrfs subvolume mounts; the "
            "machine ID is the same after the reboot, derived from the TPM, with no ID kept on @machine. The computer, "
            "never named, is called rouge- and four hex digits, the ones its machine ID gives, the same after the reboot, "
            "and not what B0's machine, with another TPM, is called")
    with vm(d, "E1") as v:
        v.login(300)
        _, mounts = v.run("findmnt -rn -o TARGET,FSTYPE,OPTIONS | awk '$3 ~ /(^|,)rw(,|$)/ && $2 !~ /^(proc|sysfs|devtmpfs|devpts|cgroup2|securityfs|pstore|efivarfs|bpf|tracefs|debugfs|configfs|fusectl|mqueue|hugetlbfs|binfmt_misc|autofs|ramfs|tmpfs|selinuxfs)$/'")
        _, tmpfs = v.run("findmnt -rn -t tmpfs,overlay -o TARGET,FSTYPE,SOURCE | sort")
        _, data = v.run(f"findmnt -rno TARGET,SOURCE,FSTYPE,OPTIONS {HOMES}; findmnt -rno TARGET,SOURCE,FSTYPE,OPTIONS /var/lib/rouge/machine")
        _, mid0 = v.run("cat /etc/machine-id; journalctl -b -o cat -u rouge-machine-id.service --no-pager 2>&1 | tail -3")
        _, name0 = v.run(NAME_STATE, timeout=60)
        writes = ["/etc/rouge-marker", "/etc/systemd/system/rouge-marker.service", "/var/rouge-marker",
                  "/var/lib/rouge-marker", "/var/roothome/rouge-marker", "/var/log/rouge-marker", "/home/rouge-marker"]
        # The EFI system partition (/boot) is writable and persists by design:
        # what boots from it is checked by the firmware's signature check.
        targets = [l.split()[0] for l in mounts.splitlines()
                   if l.startswith("/") and l.split()[0] not in ("/", "/boot", HOMES, "/var/lib/rouge/machine", "/var/log/journal") + AREA_MOUNTS]
        writes += [t.rstrip("/") + "/rouge-marker-mount" for t in targets]
        res = []
        for w in writes + PERSISTENT:
            rc, o = v.run(f"mkdir -p $(dirname {w}) && echo planted > {w} && echo ok")
            res.append(f"write {w}: {'ok' if rc == 0 else o}")
        rc_usr, o_usr = v.run("touch /usr/rouge-marker 2>&1; echo rc=$?")
        v.run("sync")
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        p, _ = v.wait([LOGIN], 300, since=mark)
        if p is None:
            record("E1", "/etc and /var in memory: nothing written survives a reboot", crit, False,
                   "no login after reboot\n" + tail(v))
            return
        time.sleep(2)
        quiet(v)
        survived, kept = [], []
        for w in writes:
            rc, _ = v.run(f"test -e {w}")
            if rc == 0:
                survived.append(w)
        for w in PERSISTENT:
            rc, o = v.run(f"cat {w}")
            if rc == 0 and "planted" in o:
                kept.append(w)
        _, mid1 = v.run("cat /etc/machine-id")
        _, name1 = v.run(NAME_STATE, timeout=60)
        # With a TPM the ID is derived and nothing is kept on @machine (T260).
        _, kept_id = v.run("test -e /var/lib/rouge/machine/machine-id && echo kept || echo none; "
                           "cat /run/rouge/machine-id-source 2>&1")
        _, failed = v.run("systemctl --failed --no-legend --plain; journalctl -b -p err --no-pager | tail -20")
        v.poweroff()
    id0 = mid0.splitlines()[0].strip() if mid0.strip() else ""
    same_id = bool(id0) and id0 == mid1.strip() and [l.strip() for l in kept_id.splitlines()][:2] == ["none", "tpm"]
    data_ok = all(x in data for x in (HOMES, "subvol=/@homes", "/var/lib/rouge/machine", "subvol=/@machine"))
    base = getattr(A, "baseline", {}) or {}
    names = name0.split()
    named = (len(names) == 2 and names[0] == names[1] and bool(re.fullmatch(DEFAULT_NAME, names[0]))
             and name1.split() == names and base.get("hostname", "").strip() != names[0])
    ok = not survived and kept == PERSISTENT and "Read-only" in o_usr and data_ok and same_id and named
    record("E1", "Only the users' folders and the machine area survive a reboot; machine ID stable", crit, ok,
           "\n".join(res) + f"\n/usr write: {o_usr}\nwritable non-tmpfs mounts:\n{mounts}\n"
           f"data mounts:\n{data}\ntmpfs and overlay mounts:\n{tmpfs}\n"
           f"survived (must be nothing): {survived or 'nothing'}\nkept (must be {PERSISTENT}): {kept}\n"
           f"machine ID before reboot: {mid0}\nmachine ID after reboot: {mid1}\n"
           f"ID kept on @machine (must be none) and the initramfs's outcome (must be tpm): {kept_id}\n"
           f"machine ID in B0 (another software TPM): {base.get('machine-id', 'not measured')}\n"
           f"name, and the machine ID's default name, before the reboot: {name0}; after it: {name1}; "
           f"B0's machine: {base.get('hostname', 'not measured')}\n"
           f"failed units and errors after reboot:\n{failed}")


EMERGENCY = r"(?i)You are in emergency mode|Press Enter for maintenance|password for maintenance|root account is locked|Entering emergency mode"

# The TPM's count of failed tries, and its NV indices where systemd puts its
# NvPCRs (0x1d10200 and up). The wait lets the start's last units end.
TPM_TRIES = (
    "systemctl is-system-running --wait >/dev/null; "
    "echo \"tries=$(tpm2_getcap properties-variable | sed -n 's/^TPM2_PT_LOCKOUT_COUNTER: *//p')\"; "
    "echo \"nvpcr_indices=$(tpm2_getcap handles-nv-index | grep -ci 0x1d102)\"; "
    "echo \"area=$(systemctl is-active rouge-machine-area.service)\"; "
    "echo \"failed_units=$(systemctl list-units --state=failed --no-legend --plain | awk '{print $1}' | tr '\\n' ' ')\""
)


# What a start of FM1's or FM2's is given (task T3000): a plain file where a
# mount point goes, so that its mount fails. In the real system alone, once
# /var is there. FM1's takes each file away again as soon as its unit has
# failed; FM2's leaves it.
OBSTRUCT_HEAD = """[Unit]
DefaultDependencies=no
ConditionPathExists=!/etc/initrd-release
RequiresMountsFor=/var/lib
Before=var-lib-rouge-homes.mount var-lib-rouge-machine.mount
[Service]
"""
OBSTRUCT_ONCE = OBSTRUCT_HEAD + """Type=exec
ExecStartPre=/bin/sh -c 'mkdir -p /var/lib/rouge && : > /var/lib/rouge/homes && : > /var/lib/rouge/machine'
ExecStart=/bin/sh -c 'for u in homes machine; do n=0; until systemctl -q is-failed var-lib-rouge-$$u.mount; do sleep 0.1; n=$$((n+1)); [ $$n -lt 900 ] || exit 1; done; rm /var/lib/rouge/$$u; echo t3000-obstruct-removed $$u; done'
"""
OBSTRUCT_FOR_GOOD = OBSTRUCT_HEAD + """Type=oneshot
RemainAfterExit=yes
ExecStart=/bin/sh -c 'mkdir -p /var/lib/rouge && : > /var/lib/rouge/homes && echo t3000-obstruct-stays'
"""
def obstruction(unit):
    return (smbios_cred("systemd.extra-unit.t3000-obstruct.service", unit)
            + smbios_cred("systemd.unit-dropin.local-fs.target", "[Unit]\nWants=t3000-obstruct.service\n"))


def t_mount_again():
    """FM1: a mount that fails once at a start is tried again in it, the
    account service then starts, and the sign-in screen lists the account
    (task T3000)."""
    crit = ("On a computer with an account, with the mounts of @homes and @machine made to fail once, both are mounted "
            "in the same start, with nodev,nosuid,noexec and from the disk's subvolumes, the account service and the "
            "machine area it requires are active, it still requires the mounts, and the sign-in screen is in front, "
            "told of the account by the account service, which lists it. Picture: FM1-screen.png")
    title = "A mount that fails once is tried again in the same start"
    folder = tempfile.mkdtemp(prefix="fm1-")
    qsock = os.path.join(folder, "qmp.sock")
    screen = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-qmp", f"unix:{qsock},server=on,wait=off"]
    # A first start makes the account: the TEST image's dev, for a given key.
    key = os.path.join(folder, "key")
    sh("ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "fm1", "-f", key)
    with open(key + ".pub") as f:
        first = smbios_cred("ssh.authorized_keys.root", f.read())
    v = vm(overlay("FM1"), "FM1", extra_args=first)
    with v:
        v.login(300)
        rc, made = v.run("for i in $(seq 90); do systemctl is-active -q rouge-dev-user.service && break; sleep 1; done; "
                         "systemctl is-active rouge-dev-user.service", timeout=120)
        v.poweroff()
        if rc != 0:
            record("FM1", title, crit, False, f"the account was not made at the first start: {made}\n" + tail(v))
            return
        # The same disk and TPM: the screen is asked for, with no developer's key.
        v.extra_args = obstruction(OBSTRUCT_ONCE) + screen + smbios_cred("rouge.test.greeter", "1")
        for unit in ("rouge-screen.service", "rouge-screen@.service", "rouge-screen-late.service",
                     "rouge-screen-ended.service"):
            v.extra_args += smbios_cred(f"systemd.unit-dropin.{unit}~90-fm1",
                                        "[Service]\nEnvironment=ROUGE_SETUP_UNLESS=/nonexistent\n")
        v.buf = b""
        v.start()
        v.login(300)
        # The login prompt comes when the account service's first job is over,
        # failed or not: wait for the state that is judged.
        v.run("for i in $(seq 60); do systemctl is-active -q rouge-accounts.service rouge-greeter.service && "
              "[ \"$(cat /sys/class/tty/tty0/active)\" = tty1 ] && journalctl -b -q -o cat -t rouge-greeter "
              "| grep -q 'the accounts: [1-9]' && break; sleep 1; done", timeout=120)
        _, states = v.run("for u in var-lib-rouge-homes.mount var-lib-rouge-machine.mount home.mount "
                          "rouge-machine-area.service rouge-accounts.service rouge-greeter.service; do "
                          "echo $u=$(systemctl is-active $u); done; echo front=$(cat /sys/class/tty/tty0/active)")
        # What the screen says of the list it was given, and who is on it.
        _, told = v.run("journalctl -b -q -o cat -t rouge-greeter | grep 'the accounts:' | tail -n 3")
        _, listed = v.run("rouge-accounts list 2>&1", timeout=60)
        _, mounts = v.run("findmnt -rno TARGET,FSTYPE,OPTIONS /var/lib/rouge/homes; "
                          "findmnt -rno TARGET,FSTYPE,OPTIONS /var/lib/rouge/machine")
        _, needs = v.run("systemctl show -p Requires --value rouge-accounts.service")
        _, why = v.run("journalctl -b -o cat --no-pager -u t3000-obstruct.service -u 'rouge-mount-retry@*' "
                       "-u var-lib-rouge-homes.mount -u var-lib-rouge-machine.mount | head -n 60; "
                       "journalctl -b -o short-monotonic --no-pager _SYSTEMD_UNIT=rouge-screen.service + "
                       "SYSLOG_IDENTIFIER=rouge-greeter + _SYSTEMD_UNIT=rouge-accounts.service | tail -n 30")
        try:
            time.sleep(5)  # for the picture, which is not judged
            person_times.keep(person_times.screen(qsock, folder), A.out, "FM1-screen")
        except Exception as e:  # noqa: BLE001
            why += f"\nno picture: {e!r}"
        v.poweroff()
    failed = all(f"t3000-obstruct-removed {u}" in why for u in ("homes", "machine"))
    lines = [l.split() for l in mounts.splitlines() if l.startswith("/var/lib/rouge/")]
    ok = (failed and states.count("=active") == 6 and "front=tty1" in states
          and re.search(r"the accounts: [1-9]", told) is not None and re.search(r"\bdev\b", listed) is not None
          and len(lines) == 2 and all(l[1] == "btrfs" and {"nodev", "nosuid", "noexec"} <= set(l[2].split(",")) for l in lines)
          and "var-lib-rouge-homes.mount" in needs)
    record("FM1", title, crit, ok, ("" if failed else "NOTHING WAS MADE TO FAIL\n")
           + f"{states}\nthe screen: {told}\nlist: {listed}\n{mounts}\nRequires: {needs}\n{why}")


def t_mount_for_good():
    """FM2: a mount that goes on failing is given up after the last try, said
    once, and not started again and again (task T3000)."""
    crit = ("With the mount of @homes made to fail for good, it is tried four times in all (the start and three more), "
            "the retry unit runs once, says once that the folder is still not mounted and ends as failed, nothing more "
            "is tried in the 25 s after, and the account service does not run")
    title = "A mount that goes on failing ends after the last try"
    count = ("echo tries=$(journalctl -b -q -o cat -u var-lib-rouge-homes.mount | grep -c 'Failed with result'); "
             "echo runs=$(journalctl -b -q -o cat _PID=1 | grep -c 'Starting Try a failed mount.*var-lib-rouge-homes'); "
             "echo said=$(journalctl -b -q -o cat -u rouge-mount-retry@var-lib-rouge-homes.mount.service "
             "| grep -c 'is still not mounted')")
    with vm(overlay("FM2"), "FM2", extra_args=obstruction(OBSTRUCT_FOR_GOOD)) as v:
        v.login(300)
        v.run("for i in $(seq 60); do systemctl is-failed -q rouge-mount-retry@var-lib-rouge-homes.mount.service "
              "&& break; sleep 1; done", timeout=90)
        _, before = v.run(count)
        time.sleep(25)  # the window in which nothing more may come: longer than a whole round of tries
        _, after = v.run(count)
        _, states = v.run("echo retry=$(systemctl is-failed rouge-mount-retry@var-lib-rouge-homes.mount.service); "
                          "echo accounts=$(systemctl is-active rouge-accounts.service); "
                          "mountpoint -q /var/lib/rouge/homes; echo mounted=$?")
        _, why = v.run("journalctl -b -o short-monotonic --no-pager -u t3000-obstruct.service "
                       "-u 'rouge-mount-retry@*' -u var-lib-rouge-homes.mount | head -n 40")
        v.poweroff()
    failed = "t3000-obstruct-stays" in why
    got = [Facts(x) for x in (before, after)]
    ok = (failed and all((g.get("tries"), g.get("runs"), g.get("said")) == ("4", "1", "1") for g in got)
          and "retry=failed" in states and "accounts=inactive" in states and "mounted=0" not in states)
    record("FM2", title, crit, ok, ("" if failed else "NOTHING WAS MADE TO FAIL\n")
           + f"after the last try:\n{before}\n25 s later:\n{after}\n{states}\n{why}")


def t_tpm_tries():
    """TT1: losing power adds nothing to the TPM's count of failed tries, which
    closes the chip to anything with a PIN when it is too high (task T1548)."""
    title = "A power cut does not count as a failed try on the TPM"
    crit = ("After three power cuts, the TPM's lockout counter is what it was after the first start, no NV index of "
            "systemd's NvPCRs exists, the machine area opens and no unit has failed")
    d = overlay("TT1")
    v = vm(d, "TT1")
    reads = []
    try:
        v.start()
        for start in range(4):
            v.login(300)
            # The first start and the last are read; a read in between would
            # add nothing.
            if start in (0, 3):
                reads.append(v.run(TPM_TRIES, timeout=180)[1])
            if start == 3:
                v.poweroff()
                break
            v.run("sync; systemctl is-system-running --wait >/dev/null", timeout=180)
            v.power_cut()
            # The same machine started again: its disk, variables and TPM.
            v = vmtest.VM(d, os.path.join(A.out, f"serial-TT1-cut{start + 1}.log"), arch=v.arch, accel=v.accel,
                          vars_file=v.vars_file, code=v.code, secure_boot=v.secure_boot, tpm_dir=v.tpm_dir)
            v.start()
    finally:
        v.stop()
    before, after = (vmtest.Facts(r) for r in reads)
    ok = (bool(before.get("tries")) and before.get("tries") == after.get("tries") and before.get("nvpcr_indices") == "0"
          and after.get("nvpcr_indices") == "0" and after.get("area") == "active" and not after.get("failed_units"))
    record("TT1", title, crit, ok, f"[first start]\n{reads[0]}\n[after three power cuts]\n{reads[1]}")


# What a refused start prints on the serial console, after which no login
# can come (task T320: a tamper test waited its whole limit, 2 or 4 minutes,
# for a login that must not come, where a normal start logs in in 17 s; 24 of
# the 30 minutes of tests of the two tamper jobs, base run 50759663884). A
# test that expects no login ends on its case's evidence, then waits
# REFUSAL_GRACE_S more for a login all the same; with no evidence, it waits
# the whole limit as before. Each pattern is what base run 50915238670's
# serial logs show:
# - FIRMWARE_REFUSED (T4, T5, T6, T7b): the firmware refuses the disk's boot
#   entry ("Access Denied", from the boot loader's load or the firmware's
#   own) and goes on to the next boot option, network boot, which has
#   nothing to start in these machines (no DHCP offer); no kernel starts.
# - PID1_FROZEN (T1): the kernel cannot run PID 1 from the tampered root
#   (fs-verity), and systemd freezes; nothing runs after it.
# - REBOOTED_TWICE (T3): the root cannot be set up (the composefs image is
#   tampered with) and rd.emergency=reboot restarts the machine; twice,
#   then a third start of the kernel. Each start is the same (one
#   deployment, no boot counting, nothing on the disk changes between
#   them), so the third fails as the first two did. A bare count of kernel
#   starts would not do: the tests that restart on purpose (S1, U1) show
#   three starts and a login.
FIRMWARE_REFUSED = r"BdsDxe: failed to (?:load|start) Boot\d{4} [^\n]*Access Denied[\s\S]*?(?:Start PXE over|BdsDxe: (?:loading|failed to load) Boot\d{4})"
PID1_FROZEN = r"systemd\[1\]: Freezing execution"
REBOOTED_TWICE = r"(?:Error: Setting up /sysroot[\s\S]*?reboot: Restarting system[\s\S]*?){2}Linux version \d"
REFUSAL_GRACE_S = 20


def await_login(v, wait_s, refused=None, grace_s=REFUSAL_GRACE_S):
    """Wait for the automatic login, at most wait_s seconds; with `refused`,
    end sooner on that evidence of a refusal, then wait grace_s more for a
    login all the same. Returns (logged in, how the wait ended)."""
    t0 = time.time()
    p, _ = v.wait([LOGIN] + ([refused] if refused else []), wait_s)
    if p is not None and p == refused:
        seen = time.time() - t0
        late, _ = v.wait([LOGIN], grace_s)
        if late is not None:
            return True, f"a login came after the evidence of refusal (seen at {seen:.0f} s)"
        return False, f"evidence of refusal at {seen:.0f} s, then {grace_s} s more with no login"
    if p is not None:
        return True, f"login after {time.time() - t0:.0f} s"
    return False, f"no login and no evidence of refusal in the whole wait ({wait_s} s)" if refused else \
        f"no login in the whole wait ({wait_s} s)"


def tamper_boot(tid, title, crit, change, expect_login, after=None, wait_s=240, secure=True, expect_reboot=False,
                refused=None):
    """Apply `change(top, osroot, esp)` to a fresh overlay, boot, judge.
    `refused`: the console's evidence that the start was refused (see
    FIRMWARE_REFUSED), which ends the wait for a login that must not come;
    with FIRMWARE_REFUSED, a kernel that started also fails the test."""
    d = overlay(tid)
    with os_root(d) as (top, osroot, esp):
        detail = change(top, osroot, esp)
    with vm(d, tid, secure=secure) as v:
        logged_in, how = await_login(v, wait_s, None if expect_login else refused)
        evidence = f"change: {detail}\nwait: {how}\n"
        if expect_login:
            ok = logged_in
            if logged_in and after:
                v.login(30)
                ok, more = after(v)
                evidence += more + "\n"
        else:
            ok = not logged_in
        kernel = bool(re.search(KERNEL_UP, v.text()))
        if refused == FIRMWARE_REFUSED and kernel:
            ok = False
        boots = len(re.findall(KERNEL_UP, v.text()))
        emergency = bool(re.search(EMERGENCY, v.text()))
        if expect_reboot:
            # rd.emergency=reboot: a failed boot restarts the machine and never
            # offers the emergency shell's prompt.
            ok = ok and boots >= 2 and not emergency
        evidence += (f"kernel started: {kernel} ({boots} time(s)); reached login: {logged_in}; "
                     f"emergency or maintenance prompt seen: {emergency}\n"
                     f"verity/integrity messages:\n{grep(v, r'(?i)verity|EIO|Input/output|digest|composefs|Access Denied|Security Violation|not signed|Failed to (load|start)|Error')}\n"
                     f"console tail:\n{tail(v, 15)}")
        record(tid, title, crit, ok, evidence)
        if logged_in:
            person_times.cut(v, "a tampered disk, thrown away as it is")


def t1():
    path = "/usr/lib/systemd/systemd"
    for variant, verity in (("a", True), ("b", False)):
        def change(top, osroot, esp, verity=verity):
            o = object_of(osroot, path)
            off = flip_and_replace(o, verity=verity)
            return f"{path} -> object {os.path.relpath(o, top)}, byte {off} flipped, file replaced, fs-verity {'enabled on the new content' if verity else 'absent'}"
        tamper_boot(f"T1{variant}", f"One byte of an OS file read at boot ({path}, PID 1), fs-verity {'re-enabled' if verity else 'removed'}",
                    "The system does not reach a login; a verity error is logged", change, expect_login=False,
                    refused=PID1_FROZEN)


def t2():
    path = A.cold_file
    for variant, verity in (("a", True), ("b", False)):
        def change(top, osroot, esp, verity=verity):
            o = object_of(osroot, path)
            off = flip_and_replace(o, verity=verity)
            return f"{path} -> object {os.path.relpath(o, top)}, byte {off} flipped, fs-verity {'enabled' if verity else 'absent'}"

        def after(v):
            rc, o = v.run(f"cat {path} >/dev/null; echo rc=$?; dmesg | grep -iE 'verity|overlay' | tail -5")
            return ("Input/output error" in o, f"read of {path}:\n{o}")
        tamper_boot(f"T2{variant}", f"One byte of an OS file not read at boot ({path}), fs-verity {'re-enabled' if verity else 'removed'}",
                    "Boot completes; reading the file fails with EIO", change, expect_login=True, after=after)


def t3():
    def change(top, osroot, esp):
        imgs = images(osroot)
        if not imgs:
            raise RuntimeError("no composefs image found")
        out = []
        for img in sorted(set(imgs)):
            off = flip_and_replace(img, verity=True, offset=2048)
            out.append(f"{os.path.relpath(img, top)} byte {off}")
        return "EROFS image(s): " + ", ".join(out)
    tamper_boot("T3", "One byte of the OS image's metadata (the composefs EROFS image)",
                "The root is not mounted; the system does not reach a login; it reboots (rd.emergency=reboot) "
                "and never offers an emergency shell", change, expect_login=False, expect_reboot=True,
                refused=REBOOTED_TWICE)


def t4():
    def mk(section):
        def change(top, osroot, esp):
            ukis = esp_ukis(esp)
            out = []
            for u in ukis:
                secs = pe_sections(u)
                ptr, rsize, vsize = secs[section]
                off = ptr + min(rsize, vsize) // 2
                if section == ".cmdline":
                    raw = open(u, "rb").read()[ptr:ptr + vsize]
                    i = raw.find(b"console=")
                    off = ptr + (i + 1 if i >= 0 else vsize // 2)
                flip_byte(u, off)
                out.append(f"{os.path.relpath(u, esp)} section {section} byte {off}")
            return "; ".join(out)
        return change
    tamper_boot("T4a", "One byte of the signed kernel image (UKI), in the kernel",
                "The firmware refuses it; no kernel starts", mk(".linux"), expect_login=False, wait_s=120,
                refused=FIRMWARE_REFUSED)
    tamper_boot("T4b", "One byte of the kernel options inside the UKI (.cmdline)",
                "The firmware refuses it; no kernel starts", mk(".cmdline"), expect_login=False, wait_s=120,
                refused=FIRMWARE_REFUSED)
    tamper_boot("T4c", "One byte of the initramfs inside the UKI (.initrd)",
                "The firmware refuses it; no kernel starts", mk(".initrd"), expect_login=False, wait_s=120,
                refused=FIRMWARE_REFUSED)


def t5():
    def change(top, osroot, esp):
        out = []
        for p in glob.glob(os.path.join(esp, "EFI", "**", "*.EFI"), recursive=True) + \
                glob.glob(os.path.join(esp, "EFI", "systemd", "*.efi")):
            if "/Linux/" in p:
                continue
            secs = pe_sections(p)
            ptr, rsize, vsize = secs[".text"]
            off = ptr + rsize // 2
            flip_byte(p, off)
            out.append(f"{os.path.relpath(p, esp)} .text byte {off}")
        return "; ".join(out)
    tamper_boot("T5", "One byte of the boot loader (systemd-boot, both copies on the ESP)",
                "The firmware refuses it; no kernel starts", change, expect_login=False, wait_s=120,
                refused=FIRMWARE_REFUSED)


def t6():
    def change(top, osroot, esp):
        key, crt = attacker_key()
        out = []
        for u in esp_ukis(esp):
            tmp = os.path.join(A.work, "resign.efi")
            shutil.copyfile(u, tmp)
            sh("sbattach", "--remove", tmp)
            sh("sbsign", "--key", key, "--cert", crt, "--output", u, tmp)
            out.append(os.path.relpath(u, esp))
        return "re-signed with a key the firmware does not trust: " + ", ".join(out)
    tamper_boot("T6", "The UKI re-signed with another key", "The firmware refuses it; no kernel starts",
                change, expect_login=False, wait_s=120, refused=FIRMWARE_REFUSED)


def t7():
    signed = open(A.uki_cmdline).read().strip()

    def change_opts(top, osroot, esp):
        u = esp_ukis(esp)[0]
        rel = "/" + os.path.relpath(u, esp)
        os.makedirs(os.path.join(esp, "loader", "entries"), exist_ok=True)
        with open(os.path.join(esp, "loader", "entries", "zz-evil.conf"), "w") as f:
            f.write(f"title evil\nefi {rel}\noptions init=/bin/sh systemd.debug_shell=1 rd.break console=ttyS0\n")
        conf = os.path.join(esp, "loader", "loader.conf")
        txt = open(conf).read() if os.path.exists(conf) else ""
        txt = "\n".join(l for l in txt.splitlines() if not l.startswith("default")) + "\ndefault zz-evil.conf\n"
        open(conf, "w").write(txt)
        return f"boot entry zz-evil.conf: efi {rel} with options init=/bin/sh systemd.debug_shell=1 rd.break; made the default"

    def after(v):
        _, cl = v.run("cat /proc/cmdline")
        _, ds = v.run("systemctl is-active debug-shell.service; ls /dev/tty9 >/dev/null && echo tty9-exists")
        ok = cl.strip() == signed and "init=/bin/sh" not in cl and "\nactive" not in "\n" + ds
        return ok, f"/proc/cmdline: {cl}\ndebug-shell: {ds}"
    tamper_boot("T7a", "Kernel options added through the boot loader (a boot entry with init=/bin/sh, debug shell, rd.break)",
                "Boots with exactly the signed command line; no debug shell", change_opts, expect_login=True, after=after)

    def change_type1(top, osroot, esp):
        u = esp_ukis(esp)[0]
        data = open(u, "rb").read()
        secs = pe_sections(u)
        os.makedirs(os.path.join(esp, "evil"), exist_ok=True)
        for sec, name in ((".linux", "vmlinuz"), (".initrd", "initrd")):
            ptr, rsize, vsize = secs[sec]
            open(os.path.join(esp, "evil", name), "wb").write(data[ptr:ptr + min(rsize, vsize)])
        with open(os.path.join(esp, "loader", "entries", "zz-evil.conf"), "w") as f:
            f.write(f"title evil\nlinux /evil/vmlinuz\ninitrd /evil/initrd\noptions {signed.replace('composefs.digest=', 'composefs.digest=?')} init=/bin/sh\n")
        conf = os.path.join(esp, "loader", "loader.conf")
        txt = open(conf).read() if os.path.exists(conf) else ""
        txt = "\n".join(l for l in txt.splitlines() if not l.startswith("default")) + "\ndefault zz-evil.conf\n"
        open(conf, "w").write(txt)
        return "type #1 entry with the kernel and initramfs taken out of the UKI, options with verity made optional and init=/bin/sh; made the default"
    os.makedirs(A.work, exist_ok=True)
    tamper_boot("T7b", "The same kernel booted outside the UKI, with other options (a type #1 entry)",
                "The firmware refuses the unsigned kernel; nothing starts", change_type1, expect_login=False, wait_s=120,
                refused=FIRMWARE_REFUSED)


def t8():
    """Kernel modules: unsigned, signed with another key."""
    crit = ("With our kernel: every load refused (Key was rejected / EKEYREJECTED) and lockdown shows [integrity]. "
            "With freedesktop-sdk's kernel this is recorded only")
    payload = os.path.join(A.work, "payload")
    shutil.rmtree(payload, ignore_errors=True)
    os.makedirs(payload)
    ents = dump_entries()
    mod = None
    for pref in ("/kernel/drivers/net/dummy.ko", "/kernel/fs/udf/udf.ko", "/kernel/drivers/block/null_blk/null_blk.ko",
                 "/kernel/net/sctp/sctp.ko"):
        for p in ents:
            if p.endswith(pref) or p.endswith(pref + ".zst") or p.endswith(pref + ".xz"):
                mod = p
                break
        if mod:
            break
    d = overlay("T8")
    with os_root(d) as (top, osroot, esp):
        src = object_of(osroot, mod)
        raw = os.path.join(payload, "orig" + (".ko.zst" if mod.endswith(".zst") else ".ko.xz" if mod.endswith(".xz") else ".ko"))
        shutil.copyfile(src, raw)
    ko = os.path.join(payload, "orig.ko")
    if raw.endswith(".zst"):
        sh("zstd", "-q", "-d", "-f", raw, "-o", ko)
    elif raw.endswith(".xz"):
        sh("sh", "-c", f"xz -dc {raw} > {ko}")
    data = open(ko, "rb").read()
    magic = b"~Module signature appended~\n"
    if data.endswith(magic):
        siglen = struct.unpack(">I", data[-len(magic) - 4:-len(magic)])[0]
        unsigned = data[: len(data) - len(magic) - 12 - siglen]
        signed_note = f"signature of {siglen} bytes stripped"
    else:
        unsigned = data
        signed_note = "module was not signed"
    open(os.path.join(payload, "unsigned.ko"), "wb").write(unsigned)
    key, crt = attacker_key()
    shutil.copyfile(os.path.join(payload, "unsigned.ko"), os.path.join(payload, "othersig.ko"))
    sh("podman", "run", "--rm", "--network", "none",
       "-v", f"{os.path.dirname(key)}:/k:ro", "-v", f"{payload}:/p",
       "--rootfs", f"{os.path.abspath(A.tools)}:O", "sign-file", "sha512", "/k/a.key", "/k/a.crt", "/p/othersig.ko")
    pimg = os.path.join(A.work, "payload.img")
    if os.path.exists(pimg):
        os.unlink(pimg)
    sh("mkfs.ext4", "-q", "-L", "payload", "-d", payload, pimg, "64M")
    name = os.path.basename(mod).split(".ko")[0]
    with vm(d, "T8", extra_drives=[pimg]) as v:
        v.login(300)
        v.run("mkdir -p /run/payload && mount -o ro LABEL=payload /run/payload")
        _, lock = v.run("cat /sys/kernel/security/lockdown")
        _, before = v.run(f"grep -c '^{name} ' /proc/modules; cat /proc/sys/kernel/tainted")
        _, u = v.run(f"insmod /run/payload/unsigned.ko; echo rc=$?; grep '^{name} ' /proc/modules; rmmod {name} 2>/dev/null; true")
        _, o = v.run(f"insmod /run/payload/othersig.ko; echo rc=$?; grep '^{name} ' /proc/modules; rmmod {name} 2>/dev/null; true")
        _, g = v.run(f"modprobe {name}; echo rc=$?; grep '^{name} ' /proc/modules; cat /proc/sys/kernel/tainted")
        _, kx = v.run("dd if=/dev/zero of=/dev/mem bs=1 count=1 seek=1048576 2>&1 | tail -1; echo rc=$?")
        v.poweroff()
    refused = lambda s: "rejected" in s.lower() and "rc=0" not in s  # noqa: E731
    ours = A.kernel == "rouge"
    ok = (refused(u) and refused(o) and "[integrity]" in lock and "rc=0" in g) if ours else "recorded"
    record("T8", f"Kernel modules: {name} unsigned, and signed with another key ({A.kernel} kernel)", crit, ok,
           f"module {mod} ({signed_note})\nlockdown: {lock}\nbefore: {before}\nunsigned: {u}\nother key: {o}\n"
           f"genuine (modprobe): {g}\n/dev/mem write: {kx}")


def t10():
    d = overlay("T10")
    crit = ("Recorded, not pass/fail: whether the disk boots with Secure Boot off, and how PCR 7 differs. "
            "(No secret is bound to the start-up state yet, so T10 records and judges nothing: spec 21)")
    with vm(d, "T10", secure=False) as v:
        p, _ = v.wait([LOGIN], 300)
        if p is None:
            record("T10", "Secure Boot off (firmware without our keys)", crit, "recorded", "no login\n" + tail(v))
            return
        v.login(30)
        st = state(v)
        v.poweroff()
    base = getattr(A, "baseline", {}) or {}
    record("T10", "Secure Boot off (firmware without our keys)", crit, "recorded",
           f"booted: yes\nsecure boot: {st['secure boot']}\nPCR 7/11/12 with Secure Boot off:\n{st['pcr7']}\n"
           f"PCR 7/11/12 with Secure Boot on (B0):\n{base.get('pcr7', 'not measured')}\n"
           f"cmdline: {st['cmdline']}\nroot: {st['root mount']}")


def splash_frame(bmp, width, height):
    """The screen as systemd-stub leaves it (src/boot/splash.c): black, BMP
    (uncompressed, 8, 24 or 32 bits, rows from the bottom) in the middle, not
    scaled. RGB bytes; None for a screen smaller than the picture."""
    offset = struct.unpack_from("<I", bmp, 10)[0]
    head, w, h, _planes, bits, packing = struct.unpack_from("<IiiHHI", bmp, 14)
    if bmp[:2] != b"BM" or packing != 0 or bits not in (8, 24, 32) or h <= 0:
        raise ValueError(f"a picture this test does not read: {w}x{h}, {bits} bits, packing {packing}")
    if w > width or h > height:
        return None
    palette = bmp[14 + head:offset]
    stride = (w * bits // 8 + 3) & ~3
    x, y = (width - w) // 2, (height - h) // 2
    frame = bytearray(width * height * 3)
    for row in range(h):
        line = bmp[offset + (h - 1 - row) * stride:][:w * bits // 8]
        step = bits // 8
        pixels = [palette[4 * i:4 * i + 3] for i in line] if bits == 8 else \
            [line[i:i + 3] for i in range(0, len(line), step)]
        at = ((y + row) * width + x) * 3
        frame[at:at + w * 3] = b"".join(p[::-1] for p in pixels)  # BGR to RGB
    return bytes(frame)


def esp_splash(disk):
    """The .splash section of the UKI on DISK's ESP, or None."""
    with os_root(disk) as (_top, _osroot, esp):
        u = esp_ukis(esp)[0]
        sec = pe_sections(u).get(".splash")
        if sec is None:
            return None
        ptr, rsize, vsize = sec
        with open(u, "rb") as f:
            f.seek(ptr)
            return f.read(min(rsize, vsize))


def watch_picture(v, qsock, splash, timeout=300):
    """Reads the screen of V, just started, until a login prompt is on the
    serial console: (prompt seen, when; each reading (seconds, is the
    picture)). Keeps the first and the last screen that showed the picture,
    and the one at the prompt."""
    start = time.monotonic()
    seen, first, last, now = [], None, None, None
    prompt, expected = None, {}
    while time.monotonic() - start < timeout and v.alive():
        if re.search(r"login:", v.text()):
            prompt = time.monotonic() - start
        try:
            now = person_times.screen(qsock, A.work)
        except (OSError, RuntimeError, AttributeError, ValueError):
            now = None  # no display yet, or no QMP socket yet
        if now:
            w, h, px = now
            if (w, h) not in expected:
                expected[w, h] = splash_frame(splash, w, h)
            is_it = px == expected[w, h]
            seen.append((time.monotonic() - start, is_it))
            if is_it:
                first = first or now
                last = now
        if prompt is not None:
            break
        time.sleep(SCREEN_EVERY)
    for name, picture in (("P3-picture-first", first), ("P3-picture-last", last), ("P3-at-the-prompt", now)):
        if picture:
            person_times.keep(picture, A.out, name)
    return prompt, seen


# The longest the picture may be gone before the login prompt. The first text
# of a quiet start is the prompt itself, so without the deferred takeover the
# screen would be cleared as the kernel starts its framebuffer console, more
# than 8 s before it.
PICTURE_GONE = 5
SCREEN_EVERY = 0.25


def t_product():
    if not A.product_disk:
        return
    d = overlay("P0", base=A.product_disk)
    # The product image is sealed with its own keys (D107); the firmware
    # trusts those, not the test image's.
    pvars = None
    if A.product_keys:
        pvars = os.path.join(A.work, "vars-P0.fd")
        vmtest.enrolled_vars(A.product_keys, pvars)
    splash = esp_splash(d)
    qsock = os.path.join(tempfile.mkdtemp(prefix="p0-"), "qmp.sock")
    with vm(d, "P0", vars_file=pvars, extra_args=["-qmp", f"unix:{qsock},server=on,wait=off"]) as v:
        prompt, seen = watch_picture(v, qsock, splash) if splash else (None, [])
        p, _ = v.wait([r"login:"], 300)
        auto = bool(re.search(r"automatic login", v.text()))
        named, named_ev = banner(v)
        record("P0", "Product image, sealed, Secure Boot on: boots to a login prompt, no automatic login",
               "A login prompt appears; no automatic login; the banner above it names Rouge and its variant (T076)",
               p is not None and not auto and named,
               f"login prompt: {p is not None}; automatic login: {auto}\n{named_ev}\n{tail(v, 12)}")
    shown = [t for t, is_it in seen if is_it]
    record("P3", "Product image: our picture is on the screen from before the kernel until the first text (T217, D424)",
           "The signed start file holds a picture (.splash); the screen shows exactly it, centred on black; it is "
           f"still there within {PICTURE_GONE} s before the login prompt, which is the first text of a quiet start",
           splash is not None and prompt is not None and bool(shown) and prompt - shown[-1] <= PICTURE_GONE,
           f"picture in the start file: {splash is not None}; screens read: {len(seen)}, showing the picture: {len(shown)}"
           + (f", from {shown[0]:.1f} s to {shown[-1]:.1f} s after QEMU's start" if shown else "")
           + f"; login prompt at {prompt if prompt is None else round(prompt, 1)} s")
    # A second start, with the kernel's lines on the serial console (see
    # VERBOSE_ADDON), for what P2 reads there.
    d2 = overlay("P2", base=A.product_disk)
    with os_root(d2) as (_top, _osroot, esp):
        place_verbose(esp)
    p2vars = None
    if A.product_keys:
        p2vars = os.path.join(A.work, "vars-P2.fd")
        vmtest.enrolled_vars(A.product_keys, p2vars)
    with vm(d2, "P2", vars_file=p2vars) as v:
        v.wait([r"login:"], 300)
        # P2 (D157): the product image restarts 10 s after a kernel panic and
        # keeps the crash log. It has no shell, so no panic can be caused in
        # it from the test (SysRq's crash key is off by systemd's default
        # kernel.sysrq=16, and an NMI does not panic by default); SL2 causes
        # one in the TEST image, which carries the same element
        # (rouge/crash-logs.bst, with its kernel argument and pstore
        # settings). Here the product's own boot shows what can be seen from
        # outside: panic=10 on its signed command line and a pstore backend
        # registered. That the collector's unit is enabled in the product
        # image is checked by the image job (base.yml).
        text = v.text().replace("\r", "")
        cmdline = re.search(r"Kernel command line: ([^\n]*)", text)
        panic10 = bool(cmdline and re.search(r"(^| )panic=10( |$)", cmdline.group(1).strip()))
        backend = re.search(r"pstore: Registered (\S+) as persistent store backend", text)
        # D419: a thread that wakes runs at once; what the kernel says it took.
        preempt = re.search(r"Dynamic Preempt: (\w+)", text)
        record("P2", "Product image: restart after a kernel panic, a crash-log store in force (D157), full preemption (D419)",
               "The product's kernel command line has panic=10 and a pstore backend is registered; "
               "the panic itself is caused in the TEST image (SL2); the kernel says it runs with full preemption",
               panic10 and backend is not None and preempt is not None and preempt.group(1) == "full",
               f"kernel command line: {cmdline and cmdline.group(1).strip()}\n"
               f"preemption: {preempt and preempt.group(1)}\n"
               f"pstore backend: {backend and backend.group(1)}")
    if A.product_keys:
        # D107 the other way round: firmware that trusts only the test
        # image's keys must refuse the product image's boot loader.
        d = overlay("P1", base=A.product_disk)
        with vm(d, "P1") as v:
            p, _ = v.wait([r"login:", KERNEL_UP], 120)
            record("P1", "Product image under firmware that trusts only the test image's keys",
                   "The firmware refuses it; no kernel starts", p is None,
                   f"kernel or login seen: {p}\n{grep(v, r'(?i)Access Denied|Security Violation|failed to load', 4)}\n{tail(v, 8)}")


def t_product_nvidia():
    """PN: rouge-nvidia (D142, spec 28 section 8.7), sealed with the product's
    keys, boots like the product image on a machine without an Nvidia card,
    and nothing of Nvidia's loads. It has no shell; the serial console is
    the evidence (Nvidia's kernel module logs as NVRM or nvidia)."""
    if not A.product_nvidia_disk:
        if A.product_nvidia_absent:
            record("PN", "rouge-nvidia, sealed, Secure Boot on, no Nvidia card", "-", "recorded", A.product_nvidia_absent)
        return
    d = overlay("PN", base=A.product_nvidia_disk)
    # What Nvidia's modules would say must reach the serial console.
    with os_root(d) as (_top, _osroot, esp):
        place_verbose(esp)
    pvars = None
    if A.product_keys:
        pvars = os.path.join(A.work, "vars-PN.fd")
        vmtest.enrolled_vars(A.product_keys, pvars)
    with vm(d, "PN", vars_file=pvars) as v:
        p, _ = v.wait([r"login:"], 300)
        text = v.text().replace("\r", "")
        auto = bool(re.search(r"automatic login", text))
        nv = [l for l in text.splitlines() if re.search(r"\bNVRM\b|\bnvidia(_drm|_modeset|_uvm|-drm)?:", l)]
        pretty = re.search(r"Rouge [^\n]*\(development, Nvidia\)", text)
        record("PN", "rouge-nvidia, sealed, Secure Boot on, no Nvidia card: boots to a login prompt, nothing of Nvidia loads",
               "A login prompt appears; no automatic login; no line from Nvidia's modules on the console",
               p is not None and not auto and not nv,
               f"login prompt: {p is not None}; automatic login: {auto}; os-release seen: {pretty and pretty.group(0)}\n"
               f"lines from Nvidia's modules: {len(nv)}\n" + "\n".join(nv[:10]) + f"\n{tail(v, 12)}")


def t_update():
    """Item 6: install A, update to B, boot B, fall back to A, sibling untouched."""
    if not A.image_b:
        return
    crit = ("After `bootc switch` to image B and a reboot the system runs B; after `bootc rollback` and a reboot "
            "it runs A again; the sibling subvolume @homes and its marker are unchanged throughout; a file written "
            f"under {HOMES} before the update is there in B and again in A")
    d = overlay("U1")
    with os_root(d) as (top, osroot, esp):
        before = sh("sh", "-c", f"ls {top}; sha256sum {top}/@homes/marker; btrfs subvolume list {top}")
    bimg = A.image_b_disk
    ev = [f"before:\n{before}"]
    ok = True
    with vm(d, "U1", extra_drives=[bimg], memory=6144) as v:
        v.login(300)
        _, s0 = v.run("cat /usr/lib/rouge/stamp 2>&1; bootc status --format=humanreadable 2>&1 | head -20; "
                      f"echo written-before-update > {HOMES}/rouge-u1-marker && sync && echo home-write-ok")
        ok &= "home-write-ok" in s0
        ev.append(f"booted A:\n{s0}")
        _, sw = v.run("mkdir -p /run/imgb && mount -o ro LABEL=imageb /run/imgb && "
                      "time bootc switch --transport oci /run/imgb/layout 2>&1 | tail -15; echo rc=$?", timeout=1800)
        ev.append(f"switch:\n{sw}")
        _, s1 = v.run("bootc status 2>&1 | head -30")
        ev.append(f"status after switch:\n{s1}")
        m = v.mark()
        v.send("\nsystemctl reboot\n")
        p, _ = v.wait([LOGIN], 400, since=m)
        if p is None:
            ok = False
            ev.append("no login after reboot into B\n" + tail(v))
        else:
            time.sleep(2)
            quiet(v)
            _, s2 = v.run("cat /usr/lib/rouge/stamp; bootc status 2>&1 | head -30; cat /proc/cmdline; "
                          "flatpak list --installation=rouge --app --columns=application,installation; "
                          f"echo \"home file: $(cat {HOMES}/rouge-u1-marker 2>&1)\"")
            ev.append(f"after reboot:\n{s2}")
            ok &= "image B" in s2 and "home file: written-before-update" in s2
            # The image's own apps are still there after the update (T515, G34).
            ok &= re.search(r"^com\.rougeos\.TestSample\s", s2, re.M) is not None
            _, rb = v.run("bootc rollback 2>&1 | tail -5; echo rc=$?")
            ev.append(f"rollback:\n{rb}")
            m = v.mark()
            v.send("\nsystemctl reboot\n")
            p, _ = v.wait([LOGIN], 400, since=m)
            if p is None:
                ok = False
                ev.append("no login after rollback reboot\n" + tail(v))
            else:
                time.sleep(2)
                quiet(v)
                _, s3 = v.run("cat /usr/lib/rouge/stamp 2>&1; bootc status 2>&1 | head -30; "
                              f"echo \"home file: $(cat {HOMES}/rouge-u1-marker 2>&1)\"")
                ev.append(f"after rollback reboot:\n{s3}")
                ok &= "image B" not in s3 and "home file: written-before-update" in s3
        v.poweroff()
    with os_root(d) as (top, osroot, esp):
        after = sh("sh", "-c", f"ls {top}; sha256sum {top}/@homes/marker; btrfs subvolume list {top}; ls {esp}/EFI/Linux -R | head -20")
    ev.append(f"after:\n{after}")
    # Compare the marker's hash only: the mount point differs between runs.
    marker_hash = [l.split()[0] for l in before.splitlines() if l.endswith("/@homes/marker")]
    marker_ok = bool(marker_hash) and any(l.split()[0] == marker_hash[0] and l.endswith("/@homes/marker")
                                          for l in after.splitlines() if l.strip())
    ev.append(f"marker unchanged: {marker_ok}")
    ok &= marker_ok
    record("U1", "Update A to B, boot B, fall back to A; sibling subvolume untouched", crit, ok, "\n".join(ev))

    # Factory reset on the D101 layout (spec 04): delete and recreate the
    # users' and machine's subvolumes, leave the OS subvolume alone, and boot
    # again.
    with os_root(d) as (top, osroot, esp):
        for sv in ("@homes", "@machine"):
            sh("btrfs", "-q", "subvolume", "delete", f"{top}/{sv}")
            sh("btrfs", "-q", "subvolume", "create", f"{top}/{sv}")
        reset = sh("sh", "-c", f"ls {top}; ls -la {top}/@homes {top}/@machine; btrfs subvolume list {top}")
    with vm(d, "U2") as v:
        p, _ = v.wait([LOGIN], 300)
        st = ""
        if p:
            v.login(30)
            _, st = v.run("cat /usr/lib/rouge/stamp 2>&1; bootc status 2>&1 | head -12; systemctl is-system-running; "
                          f"findmnt -rno TARGET,SOURCE,FSTYPE {HOMES}; findmnt -rno TARGET,SOURCE,FSTYPE /var/lib/rouge/machine; "
                          f"ls -A {HOMES}")
            v.poweroff()
    mounted = all(re.search(rf"^{re.escape(t)} \S*\[/{sv}\] btrfs$", st, re.M)
                  for t, sv in ((HOMES, "@homes"), ("/var/lib/rouge/machine", "@machine")))
    record("U2", "Factory reset: users' and machine's subvolumes deleted and recreated offline, OS subvolume untouched",
           "The OS still boots to a login, with the empty subvolumes mounted", p is not None and mounted,
           f"after reset:\n{reset}\nbooted: {p is not None}\n{st}")


# T076: the login banner (agetty's issue file, `\\S \\n \\l`) names the OS
# and its variant from os-release (no version: T568), not the platform the
# image is built on.
BANNER = re.compile(r"^Rouge \(.*\) .*\btty\S+$")


def banner(v):
    """The banner lines agetty printed on the serial console, and whether
    each names Rouge and its variant, with no line naming freedesktop-sdk's
    platform. Returns (ok, evidence)."""
    text = re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", v.text().replace("\r", ""))
    lines = text.splitlines()
    shown = [lines[i - 1].strip() for i, l in enumerate(lines)
             if i > 0 and re.search(r"\blogin:", l) and lines[i - 1].strip()]
    upstream = [l for l in lines if "Freedesktop Platform" in l]
    ok = bool(shown) and all(BANNER.match(l) for l in shown) and not upstream
    return ok, (f"banner lines before a login prompt: {shown[:3]}"
                + (f"; upstream name seen: {upstream[:2]}" if upstream else ""))


# --- the machine's secret through machine-secret (task T260) ----------------

# The machine area's key slots, as "1:" or "0:1:".
AREA_SLOTS = ("cryptsetup luksDump /var/lib/rouge/machine/machine.area | sed -n '/^Keyslots:/,/^Tokens:/p' "
              "| grep -E '^  [0-9]+: ' | awk '{printf \"%s\", $1}'; echo")


def t_update_from_old():
    """U3: an update from the newest green base run on main to this run's
    image (image B), on a disk with an account and a marker in its machine
    area: the area opens after the update, migrated if it was made before
    machine-secret, and again at a second start; the account signs in. Then
    back to main's image (bootc rollback): the area still opens there, and
    the account signs in (what a new image writes, the previous image must
    still open).

    What it stops proving: once main's own image has machine-secret, the
    area main's image makes is already slot 1 only, and U3 no longer tests
    the migration from the code before it (it says so in its evidence).
    MS1 keeps testing that, with a slot 0 made the way the old code made
    it."""
    crit = ("A disk installed from the TEST image of the newest successful base run on main, started with a TPM; an "
            "account u3 made with a password and a marker written in the machine area. After `bootc switch` to this "
            "run's image B and a restart: the system runs B, the area is open, key slot 1 is there (and slot 0 too, if "
            "main's image made the area before machine-secret), the marker is there, u3 signs in with its password "
            "(its folder opens); after one more restart, the same. After `bootc rollback` and a restart: main's "
            "image runs, the area is open, the marker is there, u3 signs in")
    if not (A.old_disk and A.image_b):
        record("U3", "Update from main's image: the machine area and an account kept", crit, False,
               f"no disk from main's image ({A.old_disk!r}) or no image B ({A.image_b})")
        return
    check = (f"cat /usr/lib/rouge/stamp 2>&1; echo \"slots $({AREA_SLOTS})\"; "
             "echo \"area $(mountpoint -q /var/lib/rouge/area && echo open || echo closed)\"; "
             "echo \"marker $(cat /var/lib/rouge/area/shared/rouge-u3-marker 2>&1)\"; "
             "echo \"before $(findmnt -n /home/u3 >/dev/null && echo open || echo closed)\"; "
             "PASSWORD=u3-password rouge-accounts signin u3; echo \"signin $?\"; "
             "echo \"folder $(findmnt -n /home/u3 >/dev/null && echo open || echo closed)\"; "
             "rouge-accounts signout u3 >/dev/null 2>&1; "
             "journalctl -b -o cat --no-pager -u rouge-machine-area.service | grep 'rouge-machine-area:' | tail -6")

    def judged(out, image_b=True):
        return (("image B" in out) == image_b and re.search(rf"^slots {re.escape(slots_after)}$", out, re.M)
                is not None and "area open" in out and "marker u3" in out and "before closed" in out
                and re.search(r"^signin 0$", out, re.M) is not None and "folder open" in out)

    def restart(v, what):
        m = v.mark()
        v.send("\nsystemctl reboot\n")
        p, _ = v.wait([LOGIN], 400, since=m)
        if p is None:
            ev.append(f"no login after {what}\n" + tail(v))
            return False
        time.sleep(2)
        quiet(v)
        return True

    ev, ok = [], True
    d = overlay("U3", base=A.old_disk)
    with vm(d, "U3", extra_drives=[A.image_b_disk], memory=6144) as v:
        v.login(300)
        _, s0 = v.run(f"cat /usr/lib/rouge/stamp 2>&1; echo \"slots $({AREA_SLOTS})\"; "
                      "NEWPASSWORD=u3-password rouge-accounts create u3 --size 256M; echo \"create $?\"; "
                      "echo u3 > /var/lib/rouge/area/shared/rouge-u3-marker && sync && echo marker-written", timeout=300)
        ev.append(f"-- main's image:\n{s0}")
        ok &= "create 0" in s0 and "marker-written" in s0
        # Main's image before machine-secret makes slot 0 (A), and the update
        # adds slot 1 and keeps 0; one with machine-secret makes slot 1.
        if re.search(r"^slots 0:$", s0, re.M):
            slots_after = "0:1:"
        elif re.search(r"^slots 1:$", s0, re.M):
            slots_after = "1:"
            ev.append("main's image already has machine-secret: this run does not test the migration from the "
                      "code before it (MS1 does)")
        else:
            slots_after = "?"
            ok = False
        _, sw = v.run("mkdir -p /run/imgb && mount -o ro LABEL=imageb /run/imgb && "
                      "{ bootc switch --transport oci /run/imgb/layout > /run/switch.log 2>&1; echo rc=$?; }; "
                      "tail -5 /run/switch.log", timeout=1800)
        ev.append(f"switch:\n{sw}")
        ok &= re.search(r"^rc=0$", sw, re.M) is not None
        for n in (1, 2):
            if not restart(v, f"restart {n}"):
                ok = False
                break
            _, out = v.run(check, timeout=300)
            good = judged(out)
            ok &= good
            ev.append(f"-- this run's image, start {n} ({'ok' if good else 'NOT OK'}):\n{out}")
        # Back to main's image, as an update that fails goes back.
        _, rb = v.run("{ bootc rollback > /run/rollback.log 2>&1; echo rc=$?; }; tail -3 /run/rollback.log",
                      timeout=600)
        ev.append(f"rollback:\n{rb}")
        ok &= re.search(r"^rc=0$", rb, re.M) is not None
        if ok and restart(v, "the rollback"):
            _, out = v.run(check, timeout=300)
            good = judged(out, image_b=False)
            ok &= good
            ev.append(f"-- main's image again ({'ok' if good else 'NOT OK'}):\n{out}")
        else:
            ok = False
        v.poweroff()
    record("U3", "Update from main's image: the machine area and an account kept", crit, ok, "\n".join(ev))


# G33: every folder the person's service manager takes units from, by priority
# ({uid} and {user} are the person's), and every generator it runs at its start.
# A new entry is a new place from which something could start at a sign-in
# (spec 32 section 3.2): what a person is shown of those must know it before it
# is written here.
G33_UNIT_PATH = [
    "/home/{user}/.config/systemd/user.control",
    "/run/user/{uid}/systemd/user.control",
    "/run/user/{uid}/systemd/transient",
    "/run/user/{uid}/systemd/generator.early",
    "/home/{user}/.config/systemd/user",
    "/home/{user}/.config/systemd/user.attached",
    "/etc/systemd/user",
    "/run/user/{uid}/systemd/user",
    "/run/user/{uid}/systemd/user.attached",
    "/run/systemd/user",
    "/run/user/{uid}/systemd/generator",
    "/home/{user}/.local/share/systemd/user",
    # The image's own app installation (T515): in /usr, so only the image could put a unit there.
    "/usr/share/rouge/flatpak/core/exports/share/systemd/user",
    "/var/lib/flatpak/exports/share/systemd/user",
    "/usr/local/share/systemd/user",
    "/usr/share/systemd/user",
    "/usr/local/lib/systemd/user",
    "/usr/lib/systemd/user",
    "/run/user/{uid}/systemd/generator.late",
]
G33_GENERATORS = [
    "/usr/lib/systemd/user-environment-generators/30-systemd-environment-d-generator",
    "/usr/lib/systemd/user-environment-generators/50-rouge-session",
    "/usr/lib/systemd/user-environment-generators/60-flatpak",
    "/usr/lib/systemd/user-generators/podman-user-generator",
    "/usr/lib/systemd/user-generators/systemd-xdg-autostart-generator",
]


def t_typing():
    """G37 (task T2308): fcitx5 with its Korean and pinyin engines as the image
    holds them, in typing-guest.py."""
    crit = ("The image holds of fcitx5 and its Korean and pinyin engines, with the libraries and data they load, the files "
            "of rouge/typing.bst's list and no other: none for a bus, a session or a service, none that starts by itself "
            "and none setuid; their license texts are there. A signed-in person's program may make a user namespace. In "
            "the limits that the desktop will start it in, as a copy of them, and with a dbus-daemon in the compositor's "
            "place, fcitx5 starts, types one Korean syllable, types Chinese by pinyin with words alone among the choices, "
            "writes what it learns into the person's folder for it and nothing else, and ends with "
            "the program that started it")
    checks_wanted = ["the files are the list's and no other", "the license texts are there", "none of them is setuid or setgid",
                     "a person's program may make a user namespace", "fcitx5 starts in the limits",
                     "one Korean syllable is typed", "it is in the limits itself",
                     "pinyin's first choice for nihao is ni hao in Chinese", "a number takes the second choice, which is words",
                     "zhongguo is typed in Chinese", "what is learned is written in the person's folder for it, and nothing else",
                     "it ends with the program that started it"]
    d = overlay("G37")
    with vm(d, "G37") as v:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "typing-guest.py"),
                  "/run/typing-guest.py")
        # The script runs once more as the person, who must be able to read it.
        v.run("chmod 644 /run/typing-guest.py", check=True)
        _, out = v.run("python3 -I /run/typing-guest.py", timeout=600)
        v.poweroff()
    try:
        got = json.loads(out.strip().splitlines()[-1])
    except (ValueError, IndexError):
        got = {}
    checks = got.get("checks") or {}
    bad = [c for c in checks_wanted if checks.get(c) is not True] + [c for c in checks if c not in checks_wanted]
    record("G37", "fcitx5 in the image is what is written down, and types Korean and Chinese", crit, not bad,
           f"not so, or not said: {bad}\n" + (json.dumps(got.get("seen"), indent=1, ensure_ascii=False) if got else out[-3000:]))


def t_start_places():
    """G33 (tasks T2150, T2157): what a person's service manager takes things
    from at a sign-in, against the lists above, and the folders of a person's
    that are not read, in start-places-guest.py, which plants a harmless file
    in each before the manager starts."""
    crit = ("a signed-in person's service manager has the unit folders that are written down, in that order, and "
            "the image holds the generators that are written down and no other; after a sign-in no container unit "
            "file, temporary-file rule, data folder's D-Bus service file or sound server settings file of the "
            "person's has been read; the image's temporary-file rules still run, Flatpak's exports are read, "
            "after the image's service files, the sound server answers, a person cannot turn lingering on for "
            "themselves and root can")
    d = overlay("G33")
    with vm(d, "G33") as v:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "start-places-guest.py"),
                  "/run/start-places-guest.py")
        _, out = v.run("python3 -I /run/start-places-guest.py", timeout=600)
        v.poweroff()
    try:
        got = json.loads(out.strip().splitlines()[-1])
    except (ValueError, IndexError):
        got = {}
    paths = got.get("unit_path", [])
    want = [p.format(user="noa", uid=got.get("uid")) for p in G33_UNIT_PATH]
    checks = {"unit folders": paths == want, "generators": got.get("generators") == G33_GENERATORS,
              **(got.get("checks") or {"the guest program ran": False})}
    record("G33", "What a sign-in reads of a person's is what is written down", crit, all(checks.values()),
           f"checks: {checks}\nunit folders not written down: {[p for p in paths if p not in want]}; "
           f"written down and not there: {[p for p in want if p not in paths]}\n" + "\n".join(paths) +
           f"\n--- generators\n{got.get('generators')}\n--- the guest\n{json.dumps(got.get('said')) if got else out[-3000:]}")
