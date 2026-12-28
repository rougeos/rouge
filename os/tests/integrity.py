#!/usr/bin/env python3
"""Boot-integrity tests for a sealed TEST image (spec 21 section 9.1).

Run as root on an x86_64 Linux host with KVM, QEMU, OVMF, swtpm, qemu-nbd,
fsverity and sbsigntool. Each test starts from a copy-on-write overlay of
one freshly installed disk, changes something on it offline, boots it, and
compares what happens with a pass criterion written before the test.

    os/tests/integrity.py --disk A.raw --keys KEYDIR --dump rootfs.dump.zst \
        --uki-cmdline FILE --tools TOOLS_DIR --out OUTDIR [--image-b OCI_DIR]
        [--only T1,T2] [--product-disk P.raw] [--product-nvidia-disk N.raw]

KEYDIR holds the throwaway test keys (os/tools/test-keys): their
certificates are enrolled in the firmware; a second, attacker key is made
here. Results go to OUTDIR/results.json and OUTDIR/results.md; each test's
serial console log to OUTDIR/serial-<id>.log.
"""
import argparse
import contextlib
import glob
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import tarfile
import tempfile
import time
import traceback

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tools"))
import vmtest  # noqa: E402
from integrity_groups import GROUPS, NO_TEST_DISK, selected  # noqa: E402  (which CI job runs which test; also the run order)
import published_desktop  # noqa: E402
import person_times  # noqa: E402

A = None  # parsed arguments
RESULTS = []
CURRENT = None  # the test running now (a key of TESTS)
TIMES = []      # one entry per test run: its key, seconds and number of results
KERNEL_UP = r"Linux version \d"
LOGIN = vmtest.LOGIN


def sh(*cmd, check=True, capture=True, **kw):
    r = subprocess.run(cmd, check=False, text=True,
                       stdout=subprocess.PIPE if capture else None,
                       stderr=subprocess.STDOUT if capture else None, **kw)
    if check and r.returncode != 0:
        raise RuntimeError(f"{' '.join(cmd)} failed: {r.stdout}")
    return r.stdout or ""


# --- disks -----------------------------------------------------------------

def overlay(name, base=None):
    path = os.path.join(A.work, f"{name}.qcow2")
    if os.path.exists(path):
        os.unlink(path)
    sh("qemu-img", "create", "-q", "-f", "qcow2", "-F", "raw", "-b", os.path.abspath(base or A.disk), path)
    return path


@contextlib.contextmanager
def attached(image):
    """Attach a disk image with qemu-nbd; yield the device."""
    dev = "/dev/nbd0"
    sh("qemu-nbd", "--disconnect", dev, check=False)
    fmt = "qcow2" if image.endswith(".qcow2") else "raw"
    sh("qemu-nbd", "--connect", dev, "-f", fmt, image)
    try:
        for _ in range(100):
            if os.path.exists(dev + "p2"):
                break
            sh("partprobe", dev, check=False)
            time.sleep(0.1)
        yield dev
    finally:
        sh("sync")
        sh("qemu-nbd", "--disconnect", dev, check=False)
        time.sleep(0.5)


@contextlib.contextmanager
def mounted(device, opts=None):
    mnt = tempfile.mkdtemp(prefix="rouge-it-", dir="/var/tmp")
    cmd = ["mount"] + (["-o", opts] if opts else []) + [device, mnt]
    sh(*cmd)
    try:
        yield mnt
    finally:
        sh("umount", mnt, check=False)
        os.rmdir(mnt)


@contextlib.contextmanager
def os_root(image):
    """Mount the disk's btrfs top level; yield (top, osroot, esp)."""
    with attached(image) as dev, mounted(dev + "p2") as top, mounted(dev + "p1") as esp:
        osroot = os.path.join(top, "@os") if os.path.isdir(os.path.join(top, "@os")) else top
        yield top, osroot, esp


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


def esp_ukis(esp):
    return sorted(p for p in glob.glob(os.path.join(esp, "EFI", "Linux", "**", "*.efi"), recursive=True)
                  if not p.endswith(".addon.efi"))


# --- recording ---------------------------------------------------------------

def record(tid, title, criterion, passed, evidence, **extra):
    r = {"id": tid, "title": title, "criterion": criterion,
         "result": "pass" if passed is True else ("fail" if passed is False else str(passed)),
         "evidence": evidence, "test": CURRENT}
    r.update(extra)
    RESULTS.append(r)
    print(f"== {tid}: {r['result'].upper()} - {title}\n{evidence}\n", flush=True)
    write_results()


def verdict(checks, lost):
    """A test's result from its checks. With a fact that was not read
    (vmtest.NotRead) it is inconclusive, unless a check had failed before."""
    if lost and all(checks.values()):
        return "inconclusive"
    return all(checks.values()) and bool(checks)


def write_results():
    with open(os.path.join(A.out, "results.json"), "w") as f:
        json.dump(RESULTS, f, indent=2)
    with open(os.path.join(A.out, "tests.json"), "w") as f:
        json.dump(TIMES, f, indent=2)
    with open(os.path.join(A.out, "results.md"), "w") as f:
        f.write("| Test | Result | What | Pass criterion |\n| --- | --- | --- | --- |\n")
        for r in RESULTS:
            f.write(f"| {r['id']} | **{r['result']}** | {r['title']} | {r['criterion']} |\n")
        for r in RESULTS:
            f.write(f"\n### {r['id']}: {r['title']} ({r['result']})\n\n```\n{r['evidence']}\n```\n")


def vm(disk, tid, secure=True, vars_file=None, **kw):
    log = os.path.join(A.out, f"serial-{tid}.log")
    if os.path.exists(log):
        os.unlink(log)
    code, template = vmtest.firmware_x86(secure)
    if vars_file is None:
        vars_file = os.path.join(A.work, f"vars-{tid}.fd")
        if secure:
            shutil.copyfile(A.enrolled_vars, vars_file)
        else:
            shutil.copyfile(template, vars_file)
    tpm = os.path.join(A.work, f"tpm-{tid}")
    shutil.rmtree(tpm, ignore_errors=True)
    return vmtest.VM(disk, log, vars_file=vars_file, code=code, secure_boot=secure,
                     tpm_dir=tpm, **kw)


def tail(v, n=25):
    lines = [l for l in v.text().replace("\r", "").splitlines() if l.strip()]
    return "\n".join(lines[-n:])


def grep(v, pattern, n=8):
    lines = [l for l in v.text().replace("\r", "").splitlines() if re.search(pattern, l)]
    return "\n".join(lines[:n])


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


def push_file(v, src, dst):
    """Copy a small file into the guest through the serial console."""
    import base64
    data = base64.b64encode(open(src, "rb").read()).decode()
    v.run(f": > {dst}.b64")
    for i in range(0, len(data), 3000):
        v.run(f"printf '%s' '{data[i:i + 3000]}' >> {dst}.b64")
    v.run(f"base64 -d {dst}.b64 > {dst} && rm {dst}.b64", check=True)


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


def listening_problems(out):
    """What `ss -Hlntup` shows that LISTENERS does not allow. Output without
    avahi's mDNS port was not read, and is a problem too."""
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
            ("listening", "ss -Hlntup"),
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
DEFAULT_NAME = r"rouge-[0-9a-f]{4}"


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


# The check of the EFI system partition (task T308). systemd-gpt-auto-
# generator mounts the ESP at /boot through an automount whose mount requires
# systemd-fsck@<device>.service, and systemd-fsck runs `fsck` found in its
# PATH. A unit drop-in given as a credential (SMBIOS type 11, which the TEST
# image imports; systemd-debug-generator installs it) puts a fake `fsck` in
# front of the real one, so nothing on the disk changes.
ESP_FAKE_FSCK = {
    # Never ends, and lives through SIGTERM, as a check stuck on a disk that
    # stopped answering would (only SIGKILL ends it).
    "hang": "trap : TERM; while :; do sleep 1; done",
    # fsck's exit status 4: errors left uncorrected.
    "error": "echo rouge-test fake fsck: errors left uncorrected >&2; exit 4",
}
# A start whose ESP check hangs must reach the login within this. A healthy
# start reaches it in well under a minute here; the bound in
# 50-rouge-fsck-limit.conf adds 30 s, and 10 s more for a check that has to be
# killed.
ESP_HANG_LOGIN = 150
ESP_CRIT = "did not succeed"
ESP_STATE = (
    "u=$(systemctl list-units --all --no-legend --plain 'systemd-fsck@*' | awk '{print $1}' | head -1); "
    "echo \"check-unit $u\"; "
    "echo \"check $(systemctl show -P ActiveState \"$u\") $(systemctl show -P Result \"$u\")\"; "
    "echo \"check-starts $(journalctl -b -o cat --no-pager -u \"$u\" | grep -c '^Starting File System Check')\"; "
    "echo \"crit-lines $(journalctl -b -p crit -o cat --no-pager | grep -c '" + ESP_CRIT + "')\"; "
    "for x in boot.mount systemd-boot-update.service systemd-boot-random-seed.service; do "
    "echo \"unit $x $(systemctl show -P ActiveState $x) $(systemctl show -P Result $x)\"; done; "
    "echo \"vfat-at-boot $(findmnt -nro SOURCE -t vfat /boot | head -1)\"; "
    "echo \"fake-fsck-processes $(pgrep -fc rouge-test-fsck)\"; "
    "echo \"emergency $(systemctl is-active emergency.target)\"")


def esp_fake_fsck(kind):
    """QEMU arguments that make the ESP's check run a fake fsck of `kind`."""
    body = ESP_FAKE_FSCK[kind]
    dropin = ("[Service]\nEnvironment=PATH=/run/rouge-test-fsck:/usr/bin\n"
              "ExecStartPre=/bin/sh -c 'mkdir -p /run/rouge-test-fsck; "
              "printf \"%%s\\n\" \"#!/bin/sh\" \"" + body + "\" > /run/rouge-test-fsck/fsck; "
              "chmod 755 /run/rouge-test-fsck/fsck'\n")
    return smbios_cred("systemd.unit-dropin.systemd-fsck@.service~70-rouge-test-fake-fsck", dropin)


def esp_fields(out):
    f = {}
    for line in out.splitlines():
        parts = line.split(None, 1)
        if parts:
            f[parts[0]] = parts[1].strip() if len(parts) > 1 else ""
    return f


def t_esp_check():
    """S2, S3, S4: a check of the EFI system partition that hangs, that ends
    in an error, and a partition left dirty by a power cut (task T308)."""
    ESP_LOG = ("journalctl -b -o short-monotonic --no-pager -u boot.automount -u boot.mount -u 'systemd-fsck@*' "
               "-u systemd-boot-update.service -u systemd-boot-random-seed.service | tail -30; "
               "echo '[critical]'; journalctl -b -p crit -o cat --no-pager | tail -3; "
               "echo '[failed units]'; systemctl --failed --no-legend --plain")
    # A read of /boot after the start: the mount is refused at once (the check
    # is not tried again in this start) and nothing is mounted.
    READ = ("s=$(date +%s%N); ls /boot >/dev/null 2>/tmp/esp-ls; rc=$?; e=$(date +%s%N); "
            "echo \"read rc=$rc ms=$(( (e - s) / 1000000 )) $(cat /tmp/esp-ls)\"")
    for tid, kind, title, crit in (
            ("S2", "hang", "Start-up: a check of the EFI system partition that never ends",
             f"With the ESP's check made to hang (a fake fsck that never ends and lives through SIGTERM), the "
             f"automatic login appears within {ESP_HANG_LOGIN} s (main before T308: no login in 300 s); the check's "
             "unit has failed (timeout, then start-limit-hit), was started once, and none of its processes is left; "
             "a critical journal line says it did not succeed; /boot has no file system mounted and a read of it "
             "fails within 5 s; no emergency mode"),
            ("S3", "error", "Start-up: a check of the EFI system partition that ends in an error (exit 4)",
             f"With the ESP's check ending in exit status 4 (errors left uncorrected), the automatic login appears "
             f"within {ESP_HANG_LOGIN} s; the check's unit has failed and was started once; a critical journal line "
             "says it did not succeed; /boot has no file system mounted and a read of it fails within 5 s; no "
             "emergency mode")):
        d = overlay(tid)
        with vm(d, tid, extra_args=esp_fake_fsck(kind)) as v:
            p, _ = v.wait([LOGIN], ESP_HANG_LOGIN)
            if p is None:
                record(tid, title, crit, False, f"no login within {ESP_HANG_LOGIN} s\n"
                       f"start jobs on the console:\n{grep(v, r'A start job is running', 6)}\n{tail(v)}")
                continue
            secs = time.time() - v.start_time
            v.login(30)
            _, st = v.run(ESP_STATE)
            _, rd = v.run(READ, timeout=60)
            _, logs = v.run(ESP_LOG)
            _, bootc = v.run("timeout 60 bootc status 2>&1 | tail -3; echo rc=$?", timeout=90)
            if kind == "hang":
                person_times.slow(v, "the check of the ESP is made to hang (S2)")
            v.poweroff()
        f = esp_fields(st)
        m = re.search(r"read rc=(\d+) ms=(\d+)", rd)
        read_ok = bool(m) and m.group(1) != "0" and int(m.group(2)) < 5000
        check = f.get("check", "").split()
        ok = (check[:1] == ["failed"] and f.get("check-starts") == "1" and f.get("crit-lines", "0") not in ("", "0")
              and not f.get("vfat-at-boot") and f.get("fake-fsck-processes") == "0" and read_ok
              and f.get("emergency") != "active")
        record(tid, title, crit, ok,
               f"login after {secs:.0f} s\n{st}\n{rd}\n[bootc status, recorded]\n{bootc}\n{logs}",
               login_seconds=round(secs, 1))

    # S4: the common case, a power cut while the ESP is mounted. An
    # immediate reset (sysrq b: no sync, no unmount) leaves the disk as a
    # power cut does, in the same QEMU.
    title = "Start-up: the EFI system partition left dirty by a power cut is repaired and mounted"
    crit = ("After an immediate reset (as a power cut) while the ESP was mounted and written (its dirty bit set), the "
            "next start reaches the login; the check reports the dirty bit and removes it, and its unit succeeds; "
            "/boot is the ESP (vfat) with the file written before the reset; the boot loader's update and random seed "
            "succeed; no critical line about the check")
    d = overlay("S4")
    with vm(d, "S4") as v:
        v.login(300)
        _, before = v.run("ls /boot >/dev/null; echo rouge-s4 > /boot/rouge-s4-marker && sync; "
                          "dev=$(findmnt -nro SOURCE -t vfat /boot); echo \"esp $dev\"; "
                          "echo \"state byte (FAT32 offset 65) $(dd if=$dev bs=1 skip=65 count=1 2>/dev/null | od -An -tx1)\"")
        mark = v.mark()
        person_times.cut(v, "S4: reset as a power cut")
        v.send("\necho b > /proc/sysrq-trigger\n")
        if not relogin(v, mark):
            record("S4", title, crit, False, f"before the reset:\n{before}\nno login after the reset\n{tail(v)}")
            return
        _, marker = v.run("cat /boot/rouge-s4-marker")
        _, st = v.run(ESP_STATE)
        _, fsck = v.run("journalctl -b -o cat --no-pager -t systemd-fsck | tail -12")
        _, logs = v.run(ESP_LOG)
        v.poweroff()
    f = esp_fields(st)
    units = [l.split() for l in st.splitlines() if l.startswith("unit ")]
    ok = ("Dirty bit is set" in fsck and "removing dirty bit" in fsck and f.get("check", "").split()[:2] == ["active", "success"]
          and f.get("vfat-at-boot", "").startswith("/dev/") and marker.strip() == "rouge-s4"
          and all(u[2:4] == ["active", "success"] for u in units) and len(units) == 3
          and f.get("crit-lines") == "0")
    record("S4", title, crit, ok,
           f"before the reset:\n{before}\nmarker after the reset: {marker}\n{st}\n"
           f"[the check's output]\n{fsck}\n{logs}")


# --- what the computer itself remembers (task T863) -----------------------------

CA_FOLDER = "/var/lib/rouge/area/shared/computer"
CA_LIST = "/run/rouge-computer/answered.json"
# The list's beginning once all four are answered; the values follow.
CA_ALL = '{"answered": ["language", "keyboard", "timeZone", "name"], "kept": {'
CA_GET = "busctl --timeout=20 get-property org.freedesktop.{0} /org/freedesktop/{0} org.freedesktop.{0} {1} 2>&1"
CA_CALL = "busctl --timeout=20 call org.freedesktop.{0} /org/freedesktop/{0} org.freedesktop.{0} {1} 2>&1"
# What the services answer, what is applied, and what is kept.
CA_STATE = "; ".join(
    [f'echo "list $(cat {CA_LIST} 2>/dev/null || echo none)"',
     f'echo "list-mode $(stat -c %a:%U {CA_LIST} 2>/dev/null)"',
     f'echo "folder-mode $(stat -c %a:%U {CA_FOLDER} 2>/dev/null || echo none)"',
     f'echo "files $(ls -A {CA_FOLDER} 2>/dev/null | tr "\\n" " ")"']
    + [f'echo "{k} $({CA_GET.format(s, p)})"' for k, s, p in (
        ("language", "locale1", "Locale"), ("layout", "locale1", "X11Layout"), ("variant", "locale1", "X11Variant"),
        ("zone", "timedate1", "Timezone"), ("static-name", "hostname1", "StaticHostname"))]
    + ['echo "running-name $(cat /proc/sys/kernel/hostname)"',
       'echo "localtime $(readlink /etc/localtime) $(date +%Z)"',
       'echo "unit $(systemctl show -P Result rouge-computer.service) $(systemctl show -P ActiveState rouge-computer.path)"',
       'echo "area $(mountpoint -q /var/lib/rouge/area && echo open || echo closed)"',
       'echo "log $(journalctl -b -o cat --no-pager -u rouge-computer.service | grep rouge-computer: | tail -4 | tr "\\n" "|")"',
       'echo "failed $(systemctl --failed --no-legend --plain | cut -d" " -f1 | tr "\\n" " ")"'])


def ca_set(language, layout, variant, zone, name):
    """The four answers, written one right after the other, as root."""
    return "; ".join([
        CA_CALL.format("locale1", f"SetLocale asb 1 LANG={language} false"),
        CA_CALL.format("locale1", f"SetX11Keyboard ssssbb {layout} '' '{variant}' '' true false"),
        CA_CALL.format("timedate1", f"SetTimezone sb {zone} false"),
        CA_CALL.format("hostname1", f"SetStaticHostname sb {name} false")])


def t_computer():
    """CA1 to CA4: the computer's language, keyboard, time zone and name are
    kept over a restart, hold through power cuts while they are written, are
    neither made up nor taken when the machine area does not open, and are
    applied also when they change while the program that applies them ends
    (task T863, os/docs/computer-answers.md)."""
    A1 = ("fr_FR.UTF-8", "fr", "oss", "Europe/Paris", "marie-laptop")
    B1 = ("ja_JP.UTF-8", "us", "", "Asia/Tokyo", "study")

    def wait_for(text):
        return f"for i in $(seq 100); do grep -qF '{text}' {CA_LIST} 2>/dev/null && break; sleep 0.1; done; "

    def keyboard(layout, variant):
        """As the list has it."""
        return json.dumps({"keyboard": {"layout": layout, "variant": variant}})[1:-1]

    def has_all(f):
        return f.get("list", "").startswith(CA_ALL)

    def answers(st, a):
        """Which of the four are `a`'s, said by the services, applied, and in the list."""
        f = esp_fields(st)
        try:
            kept = json.loads(f.get("list", ""))["kept"]
        except (ValueError, KeyError):
            kept = {}
        return {"language": f.get("language") == f'as 1 "LANG={a[0]}"' and kept.get("language") == a[0],
                "keyboard": f.get("layout") == f's "{a[1]}"' and f.get("variant") == f's "{a[2]}"'
                and kept.get("keyboard") == {"layout": a[1], "variant": a[2]},
                "zone": f.get("zone") == f's "{a[3]}"' and f.get("localtime", "").split()[:1] == [f"/usr/share/zoneinfo/{a[3]}"]
                and kept.get("timeZone") == a[3],
                "name": f.get("static-name") == f's "{a[4]}"' and f.get("running-name") == a[4] and kept.get("name") == a[4]}

    d = overlay("CA1")
    with vm(d, "CA1") as v:
        v.login(300)
        _, new = v.run(CA_STATE)
        # What a new computer runs with, chosen all the same: kept like any other.
        own = '"kept": {"language": "en_US.UTF-8", "timeZone": "Etc/UTC"}'
        _, default = v.run(f"{CA_CALL.format('locale1', 'SetLocale asb 1 LANG=en_US.UTF-8 false')}; "
                           f"{CA_CALL.format('timedate1', 'SetTimezone sb Etc/UTC false')}; {wait_for(own)}echo \"list $(cat {CA_LIST})\"", timeout=120)
        _, calls = v.run(ca_set(*A1), timeout=120)
        _, then = v.run(wait_for(CA_ALL) + "sleep 1; " + CA_STATE)
        # A second answer to the same question, and the first one again.
        layout = CA_CALL.format("locale1", "SetX11Keyboard ssssbb {} '' '{}' '' true false")
        _, second = v.run("; ".join(f"{layout.format(*k)}; {wait_for(keyboard(*k))}echo \"list $(cat {CA_LIST})\""
                                    for k in (("ch", ""), A1[1:3])), timeout=120)
        follows = [keyboard(*k) in line for k, line in zip((("ch", ""), A1[1:3]), second.splitlines())]
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        up = relogin(v, mark)
        _, back = v.run(CA_STATE) if up else (None, f"no login after the restart\n{tail(v)}")
        fn, ft, fb = esp_fields(new), esp_fields(then), esp_fields(back)
        ok = (fn.get("list", "").startswith('{"answered": [], "kept": {}, "looked": ') and fn.get("area") == "open" and fn.get("folder-mode") == "700:root"
              # The set name below replaces this one, and holds over the restart.
              and bool(re.fullmatch(DEFAULT_NAME, fn.get("running-name", "")))
              and fn.get("language") == "as 0" and own in default
              and not calls.strip() and has_all(ft) and ft.get("list-mode") == "644:root"
              and all(answers(then, A1).values()) and follows == [True, True]
              and up and has_all(fb) and all(answers(back, A1).values())
              and fb.get("folder-mode") == "700:root" and fb.get("unit") == "success active")
        record("CA1", "The computer's language, keyboard, time zone and name are kept over a restart",
               "On a new disk the list of answered questions is empty, localed names no language and the folder is root's "
               "alone, and the computer is called rouge- and four hex digits. en_US.UTF-8 and Etc/UTC, which the computer runs with already, are in the list once they are chosen. "
               "The four are set through localed, timedated and hostnamed, one right after the other: each call succeeds, the list then "
               "has all four with their values, and the zone and the name are applied at once. Another keyboard with no "
               "variant is then in the list, and the first one again after it. After a restart the three services answer "
               "the same, /etc/localtime and the running name are the kept ones, and the list has all four",
               ok, f"new:\n{new}\nits own language and zone chosen:\n{default}\ncalls: {calls or '(no error)'}\nset:\n{then}\nanother keyboard and back:\n{second}\n"
               f"after the restart:\n{back}")
        if not up:
            return

        # CA4: the program held at its end, on purpose, by a drop-in of this
        # start only. Without it the moment is a few hundredths of a second.
        zone = CA_CALL.format("timedate1", "SetTimezone sb {} false")
        state = "$(systemctl show -P SubState rouge-computer.service)"
        _, held = v.run(
            "d=/run/systemd/system/rouge-computer.service.d; mkdir -p $d; "
            "printf '[Service]\\nExecStopPost=/bin/sleep 5\\n' > $d/50-test-slow-end.conf; systemctl daemon-reload; "
            f"{zone.format('Asia/Tokyo')}; for i in $(seq 200); do [ {state} = stop-post ] && break; sleep 0.05; done; "
            f"echo \"first $(readlink /etc/localtime)\"; {zone.format('America/New_York')}; echo \"end {state}\"; "
            "for i in $(seq 150); do [ $(readlink /etc/localtime) = /usr/share/zoneinfo/America/New_York ] && break; sleep 0.1; done; "
            f"echo \"second $(readlink /etc/localtime)\"; rm -r $d; systemctl daemon-reload; {zone.format(A1[3])}; "
            f"for i in $(seq 150); do [ $(readlink /etc/localtime) = /usr/share/zoneinfo/{A1[3]} ] && break; sleep 0.1; done; sleep 1; {CA_STATE}",
            timeout=120)
        fh = esp_fields(held)
        record("CA4", "A change of the computer's answers that comes while the last one is still being finished is applied",
               "The program that applies the answers is held at its end for 5 s, and the time zone is changed in that time: "
               "/etc/localtime follows all the same, within 15 s, and nothing has failed. The list still has all four",
               fh.get("first") == "/usr/share/zoneinfo/Asia/Tokyo" and fh.get("end") == "stop-post"
               and fh.get("second") == "/usr/share/zoneinfo/America/New_York" and has_all(fh)
               and all(answers(held, A1).values()) and fh.get("unit") == "success active" and not fh.get("failed"), held)

        # CA2: cut while the four are being written, over and over. This is the
        # only proof on the image's own mount: the 80 cuts tried by hand while
        # the step was written (the name lost in 2 of 40 before the good copy
        # was kept, in none of 40 after) were on a small btrfs mounted with
        # flushoncommit, which the machine area's mount does not have.
        writes = f"nohup sh -c \"while :; do {ca_set(*B1)}; {ca_set(*A1)}; done\" >/dev/null 2>&1 &"
        ev, good = [], True
        for n, secs in enumerate((2.0, 3.3, 4.1), 1):
            v.run(writes)
            time.sleep(secs)
            mark = v.mark()
            person_times.cut(v, "CA2: reset as a power cut")
            v.send("\necho b > /proc/sysrq-trigger\n")
            if not relogin(v, mark):
                ev.append(f"cut {n}: no login after it\n{tail(v)}")
                good = False
                break
            _, st = v.run(CA_STATE)
            f, a, b = esp_fields(st), answers(st, A1), answers(st, B1)
            held = {k: ("first" if a[k] else "second" if b[k] else "NEITHER") for k in a}
            good = good and has_all(f) and "NEITHER" not in held.values() and ".#" not in f.get("files", "")
            ev.append(f"cut {n}, {secs} s into the writes: {held}\n{st}")
        record("CA2", "The computer's four answers hold through a power cut while they are written",
               "Three times, an immediate reset (as a power cut) while the four are written over and over with two sets "
               "of values: after each, every answer is there and is one of the two that were written, the list has all "
               "four, and no half-written file is left", good, "\n".join(ev))
        v.poweroff()

    # CA3: the same disk with another TPM: its key does not open the area.
    with vm(d, "CA3") as v:
        v.login(300)
        _, st = v.run(CA_STATE)
        _, calls = v.run(ca_set(*B1), timeout=120)
        _, after = v.run("sleep 2; " + CA_STATE)
        v.poweroff()
    f, g = esp_fields(st), esp_fields(after)
    refused = [l for l in calls.splitlines() if l.startswith("Call failed")]
    ok = (f.get("area") == "closed" and all(x.get("list") == "none" and x.get("zone") == 's "UTC"'
          and x.get("static-name") == 's ""' and x.get("localtime", "").startswith("/usr/share/zoneinfo/UTC") for x in (f, g))
          and g.get("running-name") == f.get("running-name") and len(refused) == 3)
    record("CA3", "With a machine area that does not open, the computer's answers are not known and none is taken",
           "The same disk started with another TPM: the login comes, the machine area is closed, there is no list (not "
           "known, and not \"nothing answered\"), the three services answer as the image does (localed names no language), "
           "and a new language, time "
           "zone and name are each refused with an error and change nothing (localed gives no error for a keyboard it "
           "could not keep: the list, still absent, is what says so)", ok,
           f"at the start:\n{st}\nthe four calls:\n{calls}\nafter them:\n{after}")
# --- Bluetooth: paired devices belong to the computer (task T896) ---------------

BT_KEPT = "/var/lib/rouge/area/shared/bluetooth"
# Three virtual controllers of BlueZ's own (test/btvirt.bst), which see each
# other: the first is the computer's, the second a device to pair with, the
# third a stranger's device that is only near. One BlueZ drives all three.
BT_START = (
    "modprobe hci_vhci; systemctl reset-failed rouge-test-btvirt.service 2>/dev/null; "
    "systemd-run --quiet --collect --unit=rouge-test-btvirt /usr/libexec/rouge-test/btvirt -l3 && "
    "end=$((SECONDS+45)); while [ $SECONDS -lt $end ]; do n=$(for h in 0 1 2; do busctl --timeout=3 get-property org.bluez /org/bluez/hci$h "
    "org.bluez.Adapter1 Powered 2>/dev/null; done | grep -c 'b true'); [ \"$n\" = 3 ] && break; sleep 0.5; done; echo \"controllers $n\"")
# The computer looks for devices while the two others can be found, then pairs
# with the second. bluetoothctl says yes for both sides (its answer for tests).
BT_PAIR = (
    "a() { busctl --timeout=3 get-property org.bluez /org/bluez/hci$1 org.bluez.Adapter1 Address | cut -d'\"' -f2; }; "
    "[ -n \"$(a 0)\" ] || { echo 'pair rc=no-bluetooth'; false; } && { "
    "d=dev_$(a 1 | tr : _); c=dev_$(a 2 | tr : _); "
    "for h in 1 2; do busctl set-property org.bluez /org/bluez/hci$h org.bluez.Adapter1 Alias s device-$h; "
    "busctl set-property org.bluez /org/bluez/hci$h org.bluez.Adapter1 Discoverable b true; done; "
    "systemd-run --quiet --collect --unit=rouge-test-btagent sh -c "
    "\"(sleep 1; echo default-agent; echo select $(a 0); sleep 1; echo scan on; sleep 90) | bluetoothctl --agent auto:NoInputNoOutput\"; "
    "end=$((SECONDS+30)); while [ $SECONDS -lt $end ]; do "
    "busctl --timeout=3 get-property org.bluez /org/bluez/hci0/$d org.bluez.Device1 Address >/dev/null 2>&1 "
    "&& busctl --timeout=3 get-property org.bluez /org/bluez/hci0/$c org.bluez.Device1 Address >/dev/null 2>&1 && break; sleep 0.5; done; "
    "sleep 2; busctl --timeout=40 call org.bluez /org/bluez/hci0/$d org.bluez.Device1 Pair 2>&1; echo \"pair rc=$?\"; "
    "systemctl stop rouge-test-btagent.service; sleep 1; }")
BT_STATE = "; ".join([
    "a() { busctl --timeout=3 get-property org.bluez /org/bluez/hci$1 org.bluez.Adapter1 Address 2>/dev/null | cut -d'\"' -f2; }; A=$(a 0); B=$(a 1); C=$(a 2)",
    'echo "area $(mountpoint -q /var/lib/rouge/area && echo open || echo closed)"',
    'echo "service $(systemctl show -P ActiveState bluetooth.service) $(systemctl show -P Result bluetooth.service)"',
    'echo "addresses $A $B $C"',
    'echo "paired $(busctl --timeout=3 get-property org.bluez /org/bluez/hci0/dev_$(echo $B | tr : _) org.bluez.Device1 Paired 2>&1)"',
    'echo "folder $(tr "\\0" "\\n" < /proc/$(systemctl show -P MainPID bluetooth.service)/environ | sed -n s/^STATE_DIRECTORY=//p)"',
    'F=$(tr "\\0" "\\n" < /proc/$(systemctl show -P MainPID bluetooth.service)/environ | sed -n s/^STATE_DIRECTORY=//p)',
    'echo "folder-mode $(stat -c %a:%U $F 2>&1)"',
    'echo "folder-on $(findmnt -nro FSTYPE -T $F 2>&1)"',
    'echo "key $(grep -cE "^\\[(LinkKey|LongTermKey|PeripheralLongTermKey|SlaveLongTermKey)\\]" $F/$A/$B/info 2>/dev/null)"',
    'echo "info $(sha256sum $F/$A/$B/info 2>/dev/null | cut -c1-16)"',
    'echo "stranger-known $(test -d $F/$A/$C && echo yes || echo no)"',
    'echo "stranger-written-down $(test -e $F/$A/cache/$C && echo yes || echo no)"',
    'echo "people $(loginctl list-users --no-legend | awk "{print \\$2}" | tr "\\n" " ")"',
    'echo "protocols $(ls -d /sys/module/rfcomm /sys/module/bnep /sys/module/hidp 2>/dev/null | wc -l)"',
    'echo "log $(journalctl -b -o cat --no-pager -u bluetooth.service | tail -4 | tr "\\n" "|")"'])


def t_bluetooth():
    """BT1, BT2, BT3: a device paired once stays paired over a restart with
    nobody signed in, a device that was only near is not remembered, and
    Bluetooth works with a machine area that does not open (task T896)."""
    title = "A Bluetooth device stays paired over a restart, with nobody signed in"
    crit = ("Three virtual controllers of BlueZ's own (btvirt) see each other; the first pairs with the second. BlueZ "
            f"keeps its folder in the machine area ({BT_KEPT}, root's alone), with the pairing's key. After a restart, "
            "with no account signed in but the console's root, the same device is paired, by the same record. The adapter "
            "brings RFCOMM, BNEP and HIDP with it (task T513)")
    title2 = "A Bluetooth device that was only near is not remembered after a restart"
    crit2 = ("The third controller was seen by the first one's search and never paired: BlueZ writes it down (cache/), and "
             "after a restart nothing of it is left in the machine area, while the paired device is")
    title3 = "Bluetooth works with a machine area that does not open"
    crit3 = ("The same disk started with another TPM: the area is closed, bluetooth.service is active, the device paired "
             "before is not known, BlueZ's folder has the same path, root's alone and in memory, and pairing works")
    d = overlay("BT1")
    with vm(d, "BT1") as v:
        v.login(300)
        rc, tool = v.run("ls -l /usr/libexec/rouge-test/btvirt 2>&1")
        if rc != 0:
            for tid, t, c in (("BT1", title, crit), ("BT2", title2, crit2), ("BT3", title3, crit3)):
                record(tid, t, c, False, f"the TEST image has no virtual controllers: {tool}")
            v.poweroff()
            return
        _, up1 = v.run(BT_START, timeout=120)
        _, pair = v.run(BT_PAIR, timeout=180)
        _, one = v.run(BT_STATE)
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        again = relogin(v, mark)
        up2, two = "", ""
        if again:
            _, up2 = v.run(BT_START, timeout=120)
            _, two = v.run(BT_STATE)
            v.poweroff()
    f, g = esp_fields(one), esp_fields(two)
    paired = (f.get("paired") == "b true" and f.get("key", "0") != "0" and "pair rc=0" in pair)
    ok = (paired and again and f.get("protocols") == "3" and f.get("folder") == BT_KEPT and f.get("folder-mode") == "700:root" and f.get("folder-on") == "btrfs"
          and g.get("paired") == "b true" and g.get("folder") == BT_KEPT and g.get("key") == f.get("key")
          and g.get("info") == f.get("info") and g.get("people", "").split() == ["root"] and g.get("service") == "active success")
    ev = f"{up1}\n{pair}\n[paired]\n{one}\n[after the restart{'' if again else ': NO LOGIN'}]\n{up2}\n{two or tail(v)}"
    record("BT1", title, crit, ok, ev)
    record("BT2", title2, crit2,
           again and f.get("stranger-written-down") == "yes" and f.get("stranger-known") == "no" and g.get("paired") == "b true"
           and g.get("stranger-written-down") == "no" and g.get("stranger-known") == "no", "as BT1's evidence")

    with vm(d, "BT3") as v:
        v.login(300)
        _, up3 = v.run(BT_START, timeout=120)
        _, before = v.run(BT_STATE)
        _, pair3 = v.run(BT_PAIR, timeout=180)
        _, after = v.run(BT_STATE)
        v.poweroff()
    b, a = esp_fields(before), esp_fields(after)
    record("BT3", title3, crit3,
           b.get("area") == "closed" and b.get("service") == "active success" and b.get("paired") != "b true"
           and b.get("folder") == BT_KEPT and b.get("folder-on") == "tmpfs" and b.get("folder-mode") == "700:root" and a.get("paired") == "b true" and "pair rc=0" in pair3,
           f"{up3}\n[at the start]\n{before}\n{pair3}\n[paired]\n{after}")


def t_bluetooth_sound():
    """BT4: what a signed-in person's programs may ask of BlueZ (task T2246).
    The guest's part is in bluetooth-sound-guest.py."""
    title = "A person's sound server plays to Bluetooth headphones; pairing, forgetting and the radio are the system's"
    crit = ("The system pairs the first of three virtual controllers with the second and connects it. In a signed-in person's "
            "session the sound server's endpoints are registered, a stream plays to the device and its volume follows the "
            "session's, and the bus refuses no call of the person's programs. Each call that the sound server and mpris-proxy "
            "make passes the bus. Agents, pairing, connecting, forgetting, searching, advertising, the radio and the adapter's "
            "settings are each refused by the bus: they are the system's")
    u, pw = "bt4user", "bt4-password"
    screen = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800"]
    with vm(overlay("BT4"), "BT4", extra_args=screen) as v:
        v.login(300)
        v.run("mkdir -p /run/bt4 && chmod 755 /run/bt4")
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "bluetooth-sound-guest.py"), "/run/bt4/guest.py")
        v.run("systemd-run --quiet --collect --unit=rouge-test-btmon sh -c "
              "'exec stdbuf -oL busctl --system monitor --json=short > /run/bt4/monitor.json'", check=True)
        _, up = v.run(BT_START, timeout=120)
        _, made = v.run(f"NEWPASSWORD='{pw}' rouge-accounts create {u} --size 1G 2>&1 | tail -3; "
                        f"PASSWORD='{pw}' rouge-accounts signin {u} 2>&1 | tail -3", timeout=300)
        _, uid = v.run(f"id -u {u}")
        _, session = v.run(f"systemctl start user@{uid}.service; rouge-session start {u} 2>&1 | tail -5; echo rc=${{PIPESTATUS[0]}}", timeout=200)

        def part(name, timeout=180):
            _, out = v.run(f"python3 -I /run/bt4/guest.py {name} {uid} 2>&1", timeout=timeout)
            try:
                return json.loads(out.strip().splitlines()[-1]), out
            except (ValueError, IndexError):
                return {}, out

        ev = [up, made, session]
        results = {"endpoints": part("endpoints")}
        _, pair = v.run(BT_PAIR, timeout=180)
        ev.append(pair)
        for name in ("play", "number", "seen", "allowed", "refused"):
            results[name] = part(name, timeout=300)
        v.poweroff()
    ev += [f"[{k}]\n{json.dumps(r, indent=1) if r else out}" for k, (r, out) in results.items()]
    endpoints, play, number, seen, allowed, refused = (results[k][0] for k in
                                                       ("endpoints", "play", "number", "seen", "allowed", "refused"))
    volumes = [step[2] for step in play.get("volume", [])]
    calls = refused.get("calls", {})
    checks = {
        "a session, with the sound server's endpoints": "rc=0" in session and endpoints.get("registered") is True,
        "paired by the system": "pair rc=0" in pair,
        "the headphones are a sink of the session": bool(play.get("sink")),
        "a stream plays to them": play.get("stream") is True and play.get("player_rc") == 0,
        "their volume follows": len(volumes) == 2 and None not in volumes and volumes[0] < volumes[1],
        "no call of the person's programs is refused": bool(seen.get("asked")) and seen.get("refused") == [],
        "each call of the sound server and mpris-proxy passes": allowed.get("count", 0) > 0 and allowed.get("refused") == {},
        "what is the system's is refused": bool(calls) and all(r[0] for r in calls.values()),
        "the radio is on and the device paired": refused.get("powered") == "true" and refused.get("paired") == "true",
    }
    lines = [f"{name}: {'is the system' + chr(39) + 's' if r[0] else 'NOT REFUSED'}: {r[1]}" for name, r in calls.items()]
    ev.insert(0, "\n".join([*(f"{'ok' if ok else 'NOT OK'}: {name}" for name, ok in checks.items()), *lines,
                            f"T2224, a number to compare: {number}"]))
    record("BT4", title, crit, all(checks.values()), "\n".join(ev))


def t_bluetooth_questions():
    """BS5: which questions of a pairing the virtual controllers can ask (task
    T2252). The guest's part is in bluetooth-pair-guest.py."""
    title = "Each question of a pairing can be asked between two virtual controllers"
    crit = ("The first controller, with an agent as the service's (KeyboardDisplay), pairs with another that has an agent "
            "of the test's: a number to compare, one to type on the device, one to type here and an old device's code each "
            "come as that question and end paired; no, or no answer, pairs nothing")
    with vm(overlay("BS5"), "BS5") as v:
        v.login(300)
        v.run("mkdir -p /run/bs5")
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "bluetooth-pair-guest.py"), "/run/bs5/guest.py")
        _, up = v.run(BT_START, timeout=120)
        _, out = v.run("python3 -I /run/bs5/guest.py 2>&1", timeout=1500)
        v.poweroff()
    try:
        cases = json.loads(out.strip().splitlines()[-1])["cases"]
    except (ValueError, IndexError, KeyError):
        cases = {}
    kinds = {"compare": "compare", "type-on-device": "shows-number", "type-here": "wants-number", "old-code": "wants-code"}
    ok = all(cases.get(n, {}).get("end") == "paired"
             and any(a[:2] == ["computer", k] for a in cases[n].get("asked", [])) for n, k in kinds.items())
    ok = ok and all(cases.get(n, {}).get("end") not in ("paired", None)
                    for n in ("refused", "compare-unanswered", "type-on-device-unanswered"))
    record("BS5", title, crit, ok, f"{up}\n{out}")


def t_bluetooth_service():
    """BS1, BS3, BS4, BS7 to BS12: rouge-bluetooth with the virtual controllers
    (task T2252, os/docs/bluetooth-service.md). The guest's part is in
    bluetooth-service-guest.py."""
    titles = {
        "BS1": ("The file and Watch say how the computer's Bluetooth is", "On with one adapter, the list to the person at the screen; "
                "switched off is in the file when the call is answered"),
        "BS3": ("A pairing with a number to compare asks the person", "Nothing is paired before the answer; no pairs nothing and leaves the "
                "row; yes pairs, trusted, and the device is in the list"),
        "BS4": ("No, Cancel and no answer pair nothing", "After Cancel and after 30 s without an answer nothing is paired, and the "
                "adapter is neither pairable nor searching"),
        "BS7": ("A pairing is given up with its caller", "The caller goes away, the screen locks, another person comes, each in the middle of "
                "a question: nothing paired, pairable or searching"),
        "BS12": ("Nothing wakes by the clock with nobody watching", "With an adapter on and nothing under way the service gives up "
                 "the processor at most 5 times in 10 s, and more with a Watch open"),
        "BS11": ("Connect, Disconnect and Forget", "Each is so when it is answered; a forgotten device is in no list"),
        "BS8": ("Only the person at the screen and root are served", "Somebody behind, a sandboxed app and a system service are refused and "
                "change nothing"),
        "BS9": ("The service and BlueZ may be killed and started again", "Switched off stays off; after each kill a pairing works, with "
                "the service's agent"),
        "BS10": ("No name and no address is written down", "After a pairing neither is in the state file or the service's log"),
    }
    with vm(overlay("BS1"), "BS1") as v:
        v.login(300)
        v.run("mkdir -p /run/bsg")
        for f in ("bluetooth-pair-guest.py", "bluetooth-service-guest.py"):
            push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), f), f"/run/bsg/{f}")
        _, up = v.run(BT_START, timeout=120)
        _, out = v.run("python3 -I /run/bsg/bluetooth-service-guest.py run 2>&1", timeout=900)
        _, log = v.run("journalctl -b -u rouge-bluetooth -u bluetooth --no-pager -o short-monotonic | cut -c1-200 | tail -60")
        v.poweroff()
    try:
        results = json.loads(out.strip().splitlines()[-1])
    except (ValueError, IndexError):
        results = {}
    ev = f"{up}\n{out}\n[the logs]\n{log}"
    for tid, (title, crit) in titles.items():
        checks = results.get(tid, {})
        record(tid, title, crit, bool(checks) and all(checks.values()), ev if tid == "BS1" else "as BS1's evidence")


# --- Networks: a cable by itself, and Wi-Fi that belongs to the computer (T897) ---

NET_KEPT = "/var/lib/rouge/area/shared/networkmanager"
NET_NAME, NET_WORD = "rouge-test-wifi", "correct horse battery staple"
# Two virtual radios of the kernel's (mac80211_hwsim), which hear each other:
# the second is a base station with a password (wpa_supplicant's own access
# point mode, a process of the test's), the first is the computer's.
# NetworkManager is told to leave the second alone before it exists: told
# after, it takes the radio down when it lets go, sometimes once the base
# station is up (run 51482816710).
NET_RADIOS = (
    "mkdir -p /run/NetworkManager/conf.d; printf '[keyfile]\\nunmanaged-devices=interface-name:wlan1\\n' "
    "> /run/NetworkManager/conf.d/99-rouge-test-ap.conf; nmcli general reload conf; "
    "modprobe mac80211_hwsim radios=2; for i in $(seq 40); do r=$(ls -d /sys/class/net/*/phy80211 2>/dev/null | cut -d/ -f5 | sort | tr '\\n' ' '); "
    "[ $(echo $r | wc -w) = 2 ] && break; sleep 0.25; done; set -- $r; echo \"radios $r\"; "
    "for i in $(seq 40); do s=$(nmcli -g GENERAL.STATE device show $2 2>/dev/null) && break; sleep 0.25; done; echo \"left alone $2 $s\"; "
    f"printf 'ctrl_interface=/run/rouge-test-ap\\nnetwork={{{{\\nssid=\"{NET_NAME}\"\\nmode=2\\nfrequency=2412\\nkey_mgmt=WPA-PSK\\nproto=RSN\\n"
    f"pairwise=CCMP\\npsk=\"{NET_WORD}\"\\n}}}}\\n' > /run/rouge-test-ap.conf; "
    "systemd-run --quiet --collect --unit=rouge-test-ap wpa_supplicant -i $2 -D nl80211 -c /run/rouge-test-ap.conf; "
    "for i in $(seq 40); do wpa_cli -p /run/rouge-test-ap -i $2 status 2>/dev/null | grep -q '^wpa_state=COMPLETED' && break; sleep 0.25; done; "
    "echo \"station $(wpa_cli -p /run/rouge-test-ap -i $2 status 2>&1 | grep -E '^(wpa_state|mode)=' | tr '\\n' ' ')\"").replace("{{", "{").replace("}}", "}")
NET_JOIN = (
    "set -- $(ls -d /sys/class/net/*/phy80211 | cut -d/ -f5 | sort); "
    f"nmcli connection add type wifi con-name {NET_NAME} ifname $1 ssid {NET_NAME} wifi-sec.key-mgmt wpa-psk "
    f"wifi-sec.psk '{NET_WORD}' ipv4.method manual ipv4.addresses 10.77.0.2/24 ipv6.method disabled 2>&1; "
    f"nmcli -w 60 connection up {NET_NAME} 2>&1; echo \"join rc=$?\"")
NET_STATE = "; ".join([
    "set -- $(ls -d /sys/class/net/*/phy80211 2>/dev/null | cut -d/ -f5 | sort)",
    'echo "area $(mountpoint -q /var/lib/rouge/area && echo open || echo closed)"',
    'echo "service $(systemctl show -P ActiveState NetworkManager.service) $(systemctl show -P Result NetworkManager.service)"',
    # Without the radios (the first start) neither is asked: wpa_cli with no
    # interface waits for commands.
    'echo "wifi $([ -z "$1" ] || nmcli -g GENERAL.STATE,GENERAL.CONNECTION device show $1 2>&1 | tr "\\n" " ")"',
    'echo "heard $([ -z "$2" ] || wpa_cli -p /run/rouge-test-ap -i $2 all_sta 2>/dev/null | grep -c "^$(cat /sys/class/net/$1/address)$")"',
    'echo "address $(cat /sys/class/net/$1/address 2>/dev/null)"',
    f'echo "folder $(stat -c %a:%U {NET_KEPT} 2>&1) $(findmnt -nro FSTYPE -T {NET_KEPT} 2>&1)"',
    f'echo "saved $(cd {NET_KEPT} && stat -c %a:%U:%n * 2>/dev/null | tr "\\n" " ")"',
    f'echo "elsewhere $(ls -A /etc/NetworkManager/system-connections 2>/dev/null | tr "\\n" " ")"',
    'echo "people $(loginctl list-users --no-legend | awk "{print \\$2}" | tr "\\n" " ")"'])
# The cable (every test machine has one, with QEMU's own DHCP server): an
# address, a way out and a name server, with nothing saved.
NET_CABLE = "; ".join([
    "for i in $(seq 120); do ip -4 route show default | grep -q . && break; sleep 0.5; done",
    'echo "cable-address $(ip -4 -o addr show scope global | awk "\\$4 ~ /^10\\.0\\.2\\./ {print \\$2, \\$4}")"',
    'echo "cable-way-out $(ip -4 route show default | head -1)"',
    'echo "cable-names $(resolvectl dns --no-pager 2>/dev/null | grep -c "10\\.0\\.2\\.3")"',
    'echo "cable-up-at $(systemctl show -P ActiveEnterTimestampMonotonic network.target) of $(systemctl show -P FinishTimestampMonotonic)"'])
# The time client tries when the computer goes online (files/network/
# 50-rouge-clock): it was started again after NetworkManager's start, or had
# set the clock before that was needed.
NET_CLOCK = "; ".join([
    "n=$(systemctl show -P ActiveEnterTimestampMonotonic NetworkManager.service)",
    "for i in $(seq 40); do t=$(systemctl show -P ActiveEnterTimestampMonotonic systemd-timesyncd.service); "
    "{ [ -e /run/systemd/timesync/synchronized ] || [ \"$t\" -gt \"$n\" ]; } && break; sleep 0.5; done",
    'echo "clock-client $(systemctl show -P ActiveState systemd-timesyncd.service)"',
    'echo "clock-try $([ "$t" -gt "$n" ] && echo online || echo start-only)"',
    'echo "clock-set $([ -e /run/systemd/timesync/synchronized ] && echo yes || echo no)"'])


def network_rights(out):
    """G16's checks, by name, from what network-rights-guest.py printed."""
    try:
        r = json.loads(out.strip().splitlines()[-1])
        root, ears = r["root"], r["heard"]
        checks = {"root is given all of it, the password too": (
                      bool(r["radio"]) and all(x["rc"] == 0 for x in root.values())
                      and '"wrong horse battery staple"' in root["password"]["out"] and root["supplicant"]["out"].startswith("ao ")),
                  "the network was there until root removed it": r["still"] is True and r["deleted"] is True,
                  "root hears the radio go off and on, and the person, who listens too, nothing": (
                      ears["root"]["messages"] >= 2 and ears["person"]["messages"] == 0
                      and any(" is owned by " in x for x in ears["person"]["first"]))}
        for who in ("person", "administrator"):
            x = r[who]
            asked = {k: x[k] for k in ("state", "password", "switch", "scan", "delete", "supplicant")}
            checks[f"{who}: another program's right is asked for" + (", and given" if who == "administrator" else "")] = (
                x["control"]["questions"] >= 1 and (x["control"]["rc"] == 0) == (who == "administrator"))
            checks[f"{who}: the bus refuses each request at once, with no question"] = all(
                y["rc"] == 1 and y["out"].endswith("Access denied") and y["questions"] == 0 and y["seconds"] < 5 for y in asked.values())
            checks[f"{who}: polkit refuses each right at once, with no question"] = (
                x["rights"]["asked"] >= 10 and x["rights"]["given"] == [] and x["rights"]["questions"] == 0
                and x["rights"]["answers"] == ["Not authorized."] and x["rights"]["slowest"] < 5)
            checks[f"{who}: the network's file is closed"] = x["file"] == "Permission denied"
        return checks
    except (ValueError, IndexError, KeyError, TypeError, AttributeError) as e:
        return {f"an answer from the guest ({e!r})": False}


def cable_ok(f):
    return (" 10.0.2." in " " + f.get("cable-address", "") and "via 10.0.2.2" in f.get("cable-way-out", "")
            and f.get("cable-names", "0") != "0")


def t_network():
    """NW1, NW2, NW3: a cable works by itself from the first start, a Wi-Fi
    network joined once is joined again after a restart with nobody signed
    in, and the cable works with a machine area that does not open (T897)."""
    title = "A cable works by itself, from a new disk's first start"
    crit = ("The first start of a new disk, with nothing saved and nobody signed in: the wired card has an address, a way "
            "out and a name server from DHCP, and NetworkManager runs. The time client tries when the computer goes online")
    title2 = "A Wi-Fi network joined once is joined again after a restart, with nobody signed in"
    crit2 = ("Two virtual radios, one of them a base station with a password: the computer joins it, both sides say so, and "
             f"the network is one file in the machine area ({NET_KEPT}, folder and file root's alone) and nowhere in /etc. "
             "After a restart, with no account signed in but the console's root, the computer joins it by itself")
    title3 = "A cable works with a machine area that does not open"
    crit3 = ("The same disk started with another TPM: the area is closed, NetworkManager runs with its folder in memory, the "
             "saved network is not known, and the cable works as in NW1")

    def joined(x):
        return (x.get("wifi", "").startswith("100 (") and x.get("wifi", "").split()[-1:] == [NET_NAME] and x.get("heard") == "1"
                and x.get("folder") == "700:root btrfs" and x.get("saved", "").split() == [f"600:root:{NET_NAME}.nmconnection"]
                and x.get("elsewhere") == "")

    d = overlay("NW1")
    with vm(d, "NW1") as v:
        v.login(300)
        _, cable = v.run(NET_CABLE, timeout=120)
        _, first = v.run(NET_STATE)
        _, clock = v.run(NET_CLOCK, timeout=60)
        _, radios = v.run(NET_RADIOS, timeout=90)
        _, join = v.run(NET_JOIN, timeout=120)
        _, one = v.run(NET_STATE)
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        again, radios2, two, cable2 = relogin(v, mark), "", "", ""
        if again:
            _, cable2 = v.run(NET_CABLE, timeout=120)
            _, radios2 = v.run(NET_RADIOS, timeout=90)
            v.run(f"for i in $(seq 90); do nmcli -g GENERAL.STATE,GENERAL.CONNECTION device | grep -q . ; "
                  f"nmcli -t -f NAME,STATE connection show --active | grep -qx '{NET_NAME}:activated' && break; sleep 1; done", timeout=150)
            _, two = v.run(NET_STATE)
            if not joined(esp_fields(two)):
                two += "\n[the service's journal]\n" + v.run("journalctl -b -u NetworkManager -u rouge-test-ap -o short-monotonic --no-pager | grep -E 'wlan|ap\\[' | tail -40")[1]
            v.poweroff()
    z, f, g = esp_fields(first), esp_fields(one), esp_fields(two)
    c = esp_fields(clock)
    record("NW1", title, crit, cable_ok(esp_fields(cable)) and z.get("service") == "active success" and z.get("saved") == ""
           and c.get("clock-client") == "active" and (c.get("clock-try") == "online" or c.get("clock-set") == "yes"),
           f"{cable}\n{first}\n{clock}")
    record("NW2", title2, crit2,
           again and "join rc=0" in join and joined(f) and joined(g) and g.get("people", "").split() == ["root"]
           and cable_ok(esp_fields(cable2)),
           f"{radios}\n{join}\n[joined]\n{one}\n[after the restart{'' if again else ': NO LOGIN'}]\n{radios2}\n{two or tail(v)}\n{cable2}")
    with vm(d, "NW3") as v:
        v.login(300)
        _, cable = v.run(NET_CABLE, timeout=120)
        _, st = v.run(NET_STATE)
        v.poweroff()
    c = esp_fields(st)
    record("NW3", title3, crit3,
           c.get("area") == "closed" and c.get("service") == "active success" and c.get("folder") == "700:root tmpfs"
           and c.get("saved") == "" and cable_ok(esp_fields(cable)), f"{cable}\n{st}")


def t_battery_history():
    """BH1: UPower's battery history, and its folder for the charge limit's
    choice, are in the machine area: they survive a restart and a kill, an
    account with no rights reads the history, a full folder leaves the battery
    shown, and with no area UPower runs as before (task T1537)."""
    crit = ("The battery is a virtual HID mouse's (os/tests/battery-history-guest.py). Its levels 50, 9 and 8 are in "
            "the history that GetHistory gives nobody, and in the machine area (services/upower and "
            "services/upower-state, root's, 0700); after UPower is killed with SIGKILL they still are. With the "
            "history's folder filled to its limit, UPower is the same process and shows the new level 7, not saved. "
            "After a restart of the machine the history holds 50, 9 and 8 and a file put in the state folder is there. "
            "Started with another TPM, so that the area is closed: UPower is active, shows the battery, saves "
            "history and can write its state folder, holds neither from before, and nothing is made at the area's paths. The charge "
            "limit itself needs a real battery and is not tested")
    d = overlay("BH1")
    script = os.path.join(os.path.dirname(os.path.abspath(__file__)), "battery-history-guest.py")

    def step(v, name):
        push_file(v, script, "/run/bh1.py")
        _, out = v.run(f"python3 -I /run/bh1.py {name} 2>&1", timeout=300)
        return out

    one = two = three = ""
    with vm(d, "BH1") as v:
        v.login(300)
        one = step(v, "before")
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        again = relogin(v, mark)
        if again:
            two = step(v, "after")
            v.poweroff()
    # Another name, so another TPM (and a serial log of its own).
    with vm(d, "BH1-noarea") as v:
        v.login(300)
        three = step(v, "noarea")
        v.poweroff()
    a = vmtest.Facts(one)
    checks = {"the battery is there": a.get("device") == "yes",
              "saved in the area": a.get("saved") == "yes" and a.get("folders") == "700:0 700:0",
              "there after a kill": a.get("restarted") == "yes" and {"50", "9", "8"} <= set(a.get("after_kill").split()),
              "shown with a full folder": a.get("filled") == "122" and a.get("full_shown") == "yes"
              and a.get("full_saved") == "no" and a.get("full_same_process") == "yes",
              "restarted": again}
    b = vmtest.Facts(two)
    checks["there after a restart"] = (again and {"50", "9", "8"} <= set(b.get("levels").split())
                                       and b.get("state_kept") == "yes" and a.get("state_written") == "yes")
    c = vmtest.Facts(three)
    checks["no area: as before"] = (c.get("area") == "closed" and c.get("service") == "active"
                                    and c.get("levels") == "70 9 8" and c.get("history_saved") == "yes"
                                    and c.get("state_written") == "yes"
                                    and c.get("in_place") == "nothing")
    record("BH1", "Battery history and the charge limit's choice survive a restart", crit,
           all(checks.values()), f"{checks}\n[first start]\n{one}\n[after the restart]\n{two or tail(v)}\n"
                                 f"[with no area]\n{three}")


# The TPM's count of failed tries, and its NV indices where systemd puts its
# NvPCRs (0x1d10200 and up). The wait lets the start's last units end.
TPM_TRIES = (
    "systemctl is-system-running --wait >/dev/null; "
    "echo \"tries=$(tpm2_getcap properties-variable | sed -n 's/^TPM2_PT_LOCKOUT_COUNTER: *//p')\"; "
    "echo \"nvpcr_indices=$(tpm2_getcap handles-nv-index | grep -ci 0x1d102)\"; "
    "echo \"area=$(systemctl is-active rouge-machine-area.service)\"; "
    "echo \"failed_units=$(systemctl list-units --state=failed --no-legend --plain | awk '{print $1}' | tr '\\n' ' ')\""
)


def t_network_answers():
    """NW0: what the network service's words for a failed join are written
    from (T898): what NetworkManager and the Wi-Fi program say of each kind
    of join, of leaving, and of the way back to the old network. It judges
    nothing but that every case came to its end."""
    here = os.path.dirname(os.path.abspath(__file__))
    out, rcs = [], []
    with vm(overlay("NW0"), "NW0") as v:
        v.login(300)
        for f in ("network-radios.py", "network-answers-guest.py"):
            push_file(v, os.path.join(here, f), f"/run/{f}")
        for case in ("passwords", "others", "refusing", "changed", "stronger", "leaving", "back", "looking"):
            rc, o = v.run(f"python3 -I /run/network-answers-guest.py {case} 2>&1", timeout=900)
            rcs.append(rc)
            out.append(f"[{case}: {rc}]\n{o}")
        _, o = v.run("journalctl -b -u wpa_supplicant -o short-monotonic --no-pager | "
                     "grep -vE 'SCAN|BSS-|REGDOM' | cut -c1-200 | tail -150")
        out.append(f"[the Wi-Fi program's log]\n{o}")
        v.poweroff()
    record("NW0", "What is said when a Wi-Fi network is joined, left, or cannot be joined",
           "Recorded: every message of a wrong password (WPA2, WPA3, both), a password that changed, no address, nobody "
           "there, leaving, and the way back; every case comes to its end", "recorded" if not any(rcs) else False, "\n".join(out))


def network_parts(v, *parts, guest="network-service-guest.py", more=()):
    """Runs parts of network-service-guest.py, or of another GUEST built on it
    that needs MORE files, in the machine: what each found, by its name, and
    everything they said."""
    here = os.path.dirname(os.path.abspath(__file__))
    for f in dict.fromkeys(("network-radios.py", "network-service-guest.py", guest, *more)):
        push_file(v, os.path.join(here, f), f"/run/{f}")
    checks, said = {}, []
    for part in parts:
        _, out = v.run(f"python3 -I /run/{guest} {part} 2>&1", timeout=1200)
        said.append(out)
        try:
            checks.update(json.loads(out.strip().splitlines()[-1])["checks"])
        except (ValueError, IndexError, KeyError, TypeError):
            checks[part] = {"an answer from the guest": False}
    _, log = v.run("journalctl -b -u rouge-network -u 'rouge-online*' -o short-monotonic --no-pager | cut -c1-200 | tail -60")
    return checks, "\n".join(said) + f"\n[the service's log]\n{log}"


def network_record(tid, title, crit, checks, said, *parts):
    """One result out of several parts, each of which has to have checks."""
    of = [checks.get(p, {}) for p in parts]
    wrong = [what for c in of for what, ok in c.items() if not ok]
    record(tid, title, crit, all(of) and not wrong, f"wrong: {wrong}\n{sum(map(len, of))} checks\n{said}")


def t_network_service():
    """NW4 to NW7: rouge-network says how the networks are, joins and leaves
    them for the person at the screen alone, and gives no password away
    (T898, os/tests/network-service-guest.py)."""
    qsock = os.path.join(tempfile.mkdtemp(prefix="nw4-"), "qmp.sock")
    cable = {}
    with vm(overlay("NW4"), "NW4", extra_args=["-qmp", f"unix:{qsock},server=on,wait=off"]) as v:
        v.login(300)
        checks, said = network_parts(v, "prepare", "file")

        def cable_says(word):
            return v.run(f"for i in $(seq 100); do grep -q '\"cable\":\"{word}\"' /run/rouge/network/state.json && echo yes && break; sleep 0.1; done")[1].strip() == "yes"
        _, card = v.run("ls -d /sys/class/net/*/device | cut -d/ -f5 | grep -v '^wl' | head -1")
        for up, word in ((False, "unplugged"), (True, "joined")):
            network_link(qsock, up)
            cable[f"the cable is {'put back' if up else 'pulled'}: {word}"] = cable_says(word)
        checks["cable"] = cable
        more, rest = network_parts(v, "ends", "who", "secrets")
        checks.update(more)
        v.poweroff()
    network_record("NW4", "The file says how the networks are, and is right by the time a call is answered",
                   "The file is there from the start, first with a cable and no radio. It then says on, off, joining and joined, each right "
                   "after the reply of the call that did it; a cable that is pulled and put back shows. systemd reads the interface's file, "
                   "and the service has its 42 threads", checks, f"{said}\n[the cable, {card.strip()}] {cable}", "prepare", "file", "cable")
    network_record("NW5", "Each way that a join ends is said by its name, and a join that failed leaves nothing",
                   "With one network saved and joined: a wrong password at another (WPA2, WPA3, both), one that lets nobody in, one that gives no "
                   "address, one that is not there (the computer never leaves its own for it), another join, Wi-Fi turned off. After each the saved "
                   "networks are what they were and the old one is back. A password that changed at the router is noticed, and the new one takes its "
                   "place under the same identifier", checks, rest, "ends")
    network_record("NW6", "Only the person at the screen changes the networks",
                   "The second person joins what the first one saved. Every call is refused, and changes nothing, from the person signed in behind, a "
                   "sandboxed app, another service's user and an account that is not signed in; root may", checks, rest, "who")
    network_record("NW7", "Nobody is given a password",
                   "After a join, the password is in no reply, not in the log, in no file that a person can read, for root only in NetworkManager's "
                   "own, and not in the service's memory. The service's own user is refused it by NetworkManager, and every call that it does not "
                   "need. A person cannot listen to the bus", checks, rest, "secrets")


def network_link(qsock, up):
    """Pulls the machine's cable, or puts it back."""
    import socket
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(30)
        s.connect(qsock)
        f = s.makefile("rw")
        f.readline()
        for execute, arguments in (("qmp_capabilities", {}), ("set_link", {"name": "n0", "up": up})):
            f.write(json.dumps({"execute": execute, "arguments": arguments}) + "\n")
            f.flush()
            while not {"return", "error"} & (answer := json.loads(f.readline())).keys():
                pass
            if "error" in answer:
                raise RuntimeError(f"{execute}: {answer['error']}")


def t_network_online():
    """NW19 to NW23: whether a network wants a sign-in page (T751): the word,
    when it is asked, hostile replies, and the walls around the one that asks
    (os/tests/network-online-guest.py)."""
    qsock = os.path.join(tempfile.mkdtemp(prefix="nw19-"), "qmp.sock")
    with vm(overlay("NW19"), "NW19", extra_args=["-qmp", f"unix:{qsock},server=on,wait=off"]) as v:
        v.login(300)
        # The question goes out by the network that the computer uses: with a
        # cable that is the cable, and no test asks anybody but its own.
        network_link(qsock, False)
        checks, said = network_parts(v, "unasked", "page", "sleeps", "words", "hostile", "walls", guest="network-online-guest.py",
                                     more=("unit-locks-guest.py",))
        v.poweroff()
    network_record("NW19", "A network that wants a sign-in page is noticed",
                   "On a network of the test's that catches every web request and sends it to its own page, CheckInternet replies `sign_in`, and "
                   "the file says so with the time. The network is asked for one page, at an address that is nobody's, by a request that says "
                   "nothing of this computer, and nobody goes where the reply sends. After the sign-in the file says `unknown`. Two calls within three "
                   "seconds are one question. With another join the answer is forgotten, and at a sleep too (a stand-in for the sleep itself), also "
                   "where the network stays", checks, said, "page", "sleeps")
    network_record("NW20", "Each kind of reply gives its word, in time",
                   "302, 200, 511, 204, 500, silence, and nobody there: `sign_in` or `unknown`, each within 7 s. While a "
                   "check waits, another call is answered within 2 s, and the calls that come meanwhile share the one question", checks, said, "words")
    network_record("NW21", "Nobody asks a network by itself, nor for the sign-in screen or the setup",
                   "For 20 s after a join, with nobody signed in, no program of the computer asks the network for a page. With the sign-in screen's "
                   "user at the screen, and with the setup's, CheckInternet is refused and nothing is asked, while the setup's other "
                   "calls are taken; it is also refused to another service's user", checks, said, "unasked")
    network_record("NW22", "A hostile reply is given up in time",
                   "A line without an end, a byte at a time, half a line, a status that is no number, another protocol, and bytes that are no "
                   "text: each check ends within 7 s with `unknown`, and nothing of the reply is in the log", checks, said, "hostile")
    network_record("NW23", "The one that asks can reach one address and nothing else, and rouge-network has no network",
                   "While a check waits, G22's comparison finds the locks of its unit on it. A program in its place, under the same unit, reaches "
                   "192.0.2.1 and not the network around it, this computer, the bus or a second process, and writes nowhere. Only rouge-network may "
                   "ask it. rouge-network has the loopback alone", checks, said, "walls")


def t_network_life():
    """NW8, NW9: rouge-network through restarts of either service, a sleep and
    a sign-out, and with networks whose names are special (T898)."""
    with vm(overlay("NW8"), "NW8") as v:
        v.login(300)
        checks, said = network_parts(v, "prepare", "restarts", "names")
        v.poweroff()
    network_record("NW8", "Whatever is stopped or killed, the networks are in order afterwards",
                   "The service is aborted, stopped, and killed at several moments of a join; NetworkManager is restarted in a join and stopped; the "
                   "computer sleeps in a join (a stand-in for the sleep itself); the person who joined signs out. Each time the computer is on a "
                   "saved network afterwards and nothing is left that was only tried. The file's folder keeps its place, owner and mode, and no "
                   "old file is left while the service is away. After Leave the computer stays off. Of two passwords that a kill left for one network, the "
                   "newer stays", checks, said, "prepare", "restarts")
    network_record("NW9", "Networks with special names are listed and joined",
                   "A name that is not text, a hidden one (also when it is saved), one name with two securities, and an open network that encrypts", checks, said, "names")


def t_network_helper():
    """NW24: the Wi-Fi helper under its own user (T2201)."""
    with vm(overlay("NW24"), "NW24") as v:
        v.login(300)
        checks, said = network_parts(v, "no-radio", "prepare", "helper")
        # A sleep asked of the login service, which NetworkManager listens to,
        # and ended by a key on the serial port (SR1 says why).
        v.run("echo enabled > /sys/class/tty/ttyS0/power/wakeup; systemd-run -q --on-active=3 systemctl suspend")
        time.sleep(25)
        v.send("\n")
        time.sleep(5)
        more, rest = network_parts(v, "slept")
        checks.update(more)
        _, log = v.run("journalctl -b -u wpa_supplicant -o short-monotonic --no-pager | cut -c1-200 | tail -80")
        # A radio that came later was once not found, and nothing said why
        # (run 52188814174). It is among the first lines.
        _, manager = v.run("journalctl -b -u NetworkManager -o short-monotonic --no-pager | cut -c1-200 | head -120")
        v.poweroff()
    network_record("NW24", "The Wi-Fi helper works under its own user",
                   "The program that does the handshake (wpa_supplicant) is one process under the user rouge-wifi, with two rights and no more. The "
                   "computer is on its network again by itself after that program was started again, killed, or stopped and started by NetworkManager, "
                   "after NetworkManager alone was, after the radio was off and on, and after a real sleep; and on it with a radio that came after both. "
                   "Without its user the program's unit fails, and the cable stays as it is. Nothing that the program tried was refused, by its own log",
                   checks, f"{said}\n[after a sleep]\n{rest}\n[the helper's log]\n{log}\n[NetworkManager's log, its start]\n{manager}",
                   "no-radio", "prepare", "helper", "slept")


def t_network_quiet():
    """NW10, NW13, NW14, NW16, NW17: rouge-network looks around for an open
    list alone, works without the machine area, cannot be kept from the person
    by others, has room for the networks it promises, and the apps' service
    reads its file (T898)."""
    d = overlay("NW10")
    with vm(d, "NW10") as v:
        v.login(300)
        checks, said = network_parts(v, "prepare", "looks", "flood", "room", "costs")
        v.poweroff()
    # Another TPM: the machine area does not open.
    with vm(d, "NW13") as v:
        v.login(300)
        one, first = network_parts(v, "closed")
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        two, second = {}, f"no login after the restart\n{tail(v)}"
        if relogin(v, mark):
            two, second = network_parts(v, "after-closed")
            v.poweroff()
        checks.update(one | two)
    network_record("NW10", "Nothing looks around for a list that nobody has open",
                   "On a network, with no list open, no look around ends within 40 s; with one open, at least two do; 12 s after it is closed, none for 30 s. "
                   "An open list ends when somebody else comes to the screen. The name of a network that was only near is not in the log",
                   checks, said, "prepare", "looks")
    network_record("NW13", "Without the machine area a network is joined and not kept",
                   "The disk of NW10 started with another TPM: root joins a network, and the file says that it is not kept. After a restart it is not known",
                   checks, f"{first}\n[after the restart]\n{second}", "closed", "after-closed")
    network_record("NW14", "Others cannot keep the person at the screen or root out",
                   "While a person who is not at the screen holds 40 silent connections and calls from 16 threads, and another account opens "
                   "connections all the time, each call of the person at the screen and of root is answered within 2 s. The person's own silent "
                   "connections do not keep root out", checks, said, "flood")
    network_record("NW16", "Apps are not updated over a connection that costs",
                   "The apps' service of a signed-in person, in the image's unit with all its locks, makes no round of updates while the file says "
                   "that the connection costs, and makes one when it says that it does not", checks, said, "costs")
    network_record("NW17", "There is room for the 300 networks that the service promises to keep",
                   "300 networks fit in their folder of the machine area, by its own count, also with the longest names and passwords. One more is "
                   "refused as `full` and the computer stays on its network; with one forgotten it is joined and kept. In a folder with no room at "
                   "all a network is joined, and the reply and the file say that it is not saved", checks, said, "room")


def t_network_setup():
    """NW18: the setup of a new computer saves a network, which is there from
    the next start on (T898)."""
    qsock = os.path.join(tempfile.mkdtemp(prefix="nw18-"), "qmp.sock")
    screen = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-qmp", f"unix:{qsock},server=on,wait=off"]
    t0 = time.time()
    with vm(overlay("NW18"), "NW18", extra_args=screen + smbios_cred("rouge.test.greeter", "1")) as v:
        v.login(300)
        checks, first = network_parts(v, "setup")
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        second = f"no login after the restart\n{tail(v)}"
        if relogin(v, mark):
            more, second = network_parts(v, "after-setup")
            checks.update(more)
            v.poweroff()
    network_record("NW18", "The setup of a new computer saves a network, and the computer joins it from its next start on",
                   "On a computer with no account, a program of the setup's user in the setup's own session at the screen lists the networks near by, "
                   "joins one with a password, and it is kept. Every call is refused, and changes nothing, from the setup's user without that session, "
                   "and from the sign-in screen's user, also in its own session. After the first account, made as the setup makes it, and a restart, the network "
                   "is there and joined before anybody signs in; the account's person sees it as saved. Neither the setup nor the person can read its password",
                   checks, f"NW18 took {time.time() - t0:.0f} s\n{first}\n[after the restart]\n{second}", "setup", "after-setup")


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


def attacker_key():
    d = os.path.join(A.work, "attacker")
    if not os.path.exists(os.path.join(d, "a.key")):
        os.makedirs(d, exist_ok=True)
        sh("openssl", "req", "-new", "-x509", "-newkey", "rsa:2048", "-nodes", "-sha256", "-days", "2",
           "-batch", "-subj", "/CN=attacker/", "-keyout", f"{d}/a.key", "-out", f"{d}/a.crt")
    return f"{d}/a.key", f"{d}/a.crt"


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


# The product image starts quietly (T217, D424), on the serial console too:
# "quiet" and "loglevel=3" are for every console. The starts that read the
# kernel's own lines there give it an add-on that its db signed, whose
# loglevel=7 is the last on the command line and so wins. The picture of
# start-up is judged on a start without it (P3).
VERBOSE_ADDON = "rouge-it-verbose.addon.efi"


def verbose_addon():
    """The add-on, built once with ukify from systemd's add-on stub."""
    d = os.path.join(A.work, "verbose-addon")
    out = os.path.join(d, VERBOSE_ADDON)
    if not os.path.exists(out):
        os.makedirs(d, exist_ok=True)
        sh("podman", "run", "--rm", "--network", "none",
           "-v", f"{os.path.abspath(A.product_keys or A.keys)}:/k:ro", "-v", f"{d}:/p",
           "--rootfs", f"{os.path.abspath(A.tools)}:O",
           "ukify", "build", "--stub", f"/usr/lib/systemd/boot/efi/addon{dict(x86_64='x64', aarch64='aa64')[os.uname().machine]}.efi.stub",
           "--cmdline", "loglevel=7", "--output", f"/p/{VERBOSE_ADDON}",
           "--signtool", "systemd-sbsign", "--secureboot-private-key", "/k/db.key",
           "--secureboot-certificate", "/k/db.crt")
    return out


def place_verbose(esp):
    pc_place(esp, "loader/addons", VERBOSE_ADDON, verbose_addon())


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
                          f"echo \"home file: $(cat {HOMES}/rouge-u1-marker 2>&1)\"")
            ev.append(f"after reboot:\n{s2}")
            ok &= "image B" in s2 and "home file: written-before-update" in s2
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


# --- sleep: the suspend watchdog and crash logs (spec 22) ---------------------
#
# Tests SL1 to SL3 (S1 is the start-up test).
# Under QEMU only suspend-to-idle (s2idle, "freeze") can be tested: Secure
# Boot needs SMM, and the VM is started with S3 turned off
# (ICH9-LPC.disable_s3=1, os/tools/vmtest.py), as S3 is on the lab desktop.
# The tests use the TEST image's test-only module (kernel/linux.bst,
# os/files/kernel/test-sleep-hang), which adds a device whose suspend or
# resume callback never returns when asked to.

HANG_KO = "/usr/lib/modules/$(uname -r)/rouge-test/rouge_test_sleep_hang.ko"
CRASH_DIR = "/var/lib/rouge/area/crash"
SLEEP_STATE = ("echo \"mem_sleep: $(cat /sys/power/mem_sleep 2>&1)\"; echo \"state: $(cat /sys/power/state 2>&1)\"; "
               "echo \"watchdog enabled: $(cat /sys/module/pm/parameters/dpm_watchdog_enabled 2>&1)\"; "
               "echo \"watchdog timeout: $(cat /proc/sys/kernel/dpm_watchdog_timeout_secs 2>&1) s, warning after "
               "$(cat /proc/sys/kernel/dpm_watchdog_warning_timeout_secs 2>&1) s\"; "
               "echo \"panic: $(cat /proc/sys/kernel/panic) s ($(tr ' ' '\\n' < /proc/cmdline | grep '^panic=' || echo 'no panic= on the command line'))\"; "
               "echo \"pstore backend: $(cat /sys/module/pstore/parameters/backend 2>&1); kmsg_bytes: $(cat /sys/module/pstore/parameters/kmsg_bytes 2>&1)\"; "
               "echo \"pstore records: $(ls /sys/fs/pstore 2>&1 | grep -c .)\"; "
               f"echo \"crash logs: $(ls {CRASH_DIR} 2>/dev/null | grep -c .)\"")
STATS = "echo $(cat /sys/power/suspend_stats/success /sys/power/suspend_stats/fail)"


def sleep_vars(st):
    """Parse SLEEP_STATE output into a dict of a few numbers."""
    out = {}
    m = re.search(r"watchdog timeout: (\d+) s, warning after (\d+) s", st)
    if m:
        out["timeout"], out["warning"] = int(m.group(1)), int(m.group(2))
    m = re.search(r"panic: (-?\d+) s", st)
    if m:
        out["panic"] = int(m.group(1))
    out["enabled"] = "watchdog enabled: Y" in st
    return out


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


def quiet(v):
    """Make the logged-in console shell quiet as VM.login does: no echo, no
    kernel messages, and no prompt hook (systemd's would print an OSC
    sequence onto the line a command's result is read from)."""
    for _ in range(20):
        m = v.mark()
        v.send("\nstty -echo; dmesg -n 1; unset PROMPT_COMMAND PS0; export TERM=dumb PS1='$ ' SYSTEMD_COLORS=0 SYSTEMD_PAGER= PAGER=cat; echo READY$((40+2))\n")
        p, _ = v.wait(r"READY42", 5, since=m)
        if p:
            ordering_cycles(v)
            return True
    return False


# Every start that reaches a login, in every test, is checked for an ordering
# cycle in its journal (task T270): systemd breaks a cycle by dropping a job,
# and a dropped mount or service makes a start that looks fine and is not
# (a unit of ours once dropped the EFI partition's automount and the
# machine's own subvolumes that way). A start with one adds a failing result
# <test>-OC after its test; every start checked is listed in
# OUT/ordering-cycles.txt.
CYCLES = {}     # boot id -> (test, serial log, the journal's lines)


def ordering_cycles(v):
    try:
        _, out = v.run("echo BOOTID $(cat /proc/sys/kernel/random/boot_id); "
                       "journalctl -b -o cat --no-pager | grep -iE 'ordering cycle' | head -12; echo CYCLES-END", timeout=120)
    except vmtest.Timeout:
        return
    m = re.search(r"BOOTID ([0-9a-f-]{36})", out)
    if not m or m.group(1) in CYCLES:
        return
    lines = out[m.end():].split("CYCLES-END")[0].strip()
    CYCLES[m.group(1)] = (CURRENT, os.path.basename(getattr(v, "log_path", "?")), lines)
    with open(os.path.join(A.out, "ordering-cycles.txt"), "a") as f:
        f.write(f"{CURRENT} {m.group(1)} {os.path.basename(getattr(v, 'log_path', '?'))}: "
                f"{'CYCLE' if lines else 'none'}\n" + "".join(f"    {l}\n" for l in lines.splitlines()))


_vm_login = vmtest.VM.login


def _login_and_check(self, timeout=300):
    secs = _vm_login(self, timeout)
    ordering_cycles(self)
    return secs


# Installed by main() only: other suites import this module for its helpers
# (updates.py, part I) and must keep vmtest's own login.


def sign_in_to_desktop(v, qsock, user, pw, folder):
    """USER signs in and their session starts, timed until the screen shows
    another picture than the console's (T1136). Returns (rc, output) of the
    sign-in and of the start."""
    rc = person_times.until_screen_changes(
        v, qsock, f"PASSWORD='{pw}' rouge-accounts signin {user} > {folder}/signin 2>&1; echo $? > {folder}/signin-rc; "
                  f"rouge-session start {user} > {folder}/start 2>&1", person_times.SIGNIN)
    _, signin = v.run(f"cat {folder}/signin-rc; cut -c1-300 {folder}/signin | tail -3")
    _, start = v.run(f"cut -c1-300 {folder}/start | tail -6")
    first, _, rest = signin.partition("\n")
    return (int(first) if first.strip().isdigit() else -1, rest), (rc, start)


def relogin(v, since, timeout=300):
    """After a restart in the same QEMU: wait for the automatic login that
    follows `since`, then make the shell quiet."""
    p, _ = v.wait([LOGIN], timeout, since=since)
    if p is None:
        return False
    time.sleep(2)
    return quiet(v)


def screendump(qsock, name):
    """The screen through QEMU's screendump (PPM), kept as OUT/NAME.png;
    returns (width, height, RGB bytes). Tests G1 and G3."""
    import socket
    import zlib
    ppm = os.path.join(A.work, f"{name}.ppm")
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(60)
    s.connect(qsock)
    f = s.makefile("rw")
    f.readline()
    for cmd in ({"execute": "qmp_capabilities"}, {"execute": "screendump", "arguments": {"filename": ppm}}):
        f.write(json.dumps(cmd) + "\n")
        f.flush()
        while True:
            r = json.loads(f.readline())
            if "return" in r or "error" in r:
                break
        if "error" in r:
            raise RuntimeError(f"QMP {cmd['execute']}: {r['error']}")
    s.close()
    data = open(ppm, "rb").read()
    os.unlink(ppm)
    toks, pos = [], 0
    while len(toks) < 4:
        while data[pos] in b" \t\r\n":
            pos += 1
        start = pos
        while data[pos] not in b" \t\r\n":
            pos += 1
        toks.append(data[start:pos])
    w, h = int(toks[1]), int(toks[2])
    px = data[pos + 1:pos + 1 + w * h * 3]
    raw = b"".join(b"\0" + px[y * w * 3:(y + 1) * w * 3] for y in range(h))

    def chunk(t, b):
        return struct.pack(">I", len(b)) + t + b + struct.pack(">I", zlib.crc32(t + b) & 0xffffffff)
    with open(os.path.join(A.out, f"{name}.png"), "wb") as out:
        out.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
                  + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))
    return w, h, px


def t_greeter():
    """G20 (task T1306): the TEST image's sign-in screen and the base's half of
    it, in a VM with a virtio display that asks for it: the greeter is what the
    start shows, it comes back, a session's end and a sign-out bring it back, and its
    helper signs in and undoes what does not come to a frame. The image's
    compositor has no sign-in words yet, so os/tests/greeter-guest.py plays it
    for the helper's checks, and a person's session with it, `shown N` included. Then a VM with only the firmware's framebuffer."""
    title = "The sign-in screen: what the start shows, how it comes back, and its helper (TEST image)"
    crit = ("Where the credential rouge.test.greeter asks for it, the sign-in screen is on terminal 1, "
            "in a greeter's session of a user with no capability, with no text login; it comes back after six kills "
            "in a row within 12 s each; a session that ends, one killed past its limit and a sign-out each leave it in front; "
            "a sign-out waits 2 s more at most with the screen's unit hanging; its helper answers its compositor "
            "alone, signs in up to a shown frame, and leaves no folder, session or permission where it fails.")
    qsock = os.path.join(tempfile.mkdtemp(prefix="g20-"), "qmp.sock")
    guest = os.path.join(os.path.dirname(os.path.abspath(__file__)), "greeter-guest.py")
    qmp = ["-qmp", f"unix:{qsock},server=on,wait=off"]
    # The TEST image shows the sign-in screen only where it is asked for.
    qmp += ["-smbios", "type=11,value=io.systemd.credential:rouge.test.greeter=1"]
    # This computer has no account and no developer's key, so it would show the
    # first start's setup (G26): these drop-ins turn that off.
    for unit in ("rouge-screen.service", "rouge-screen@.service", "rouge-screen-late.service",
                 "rouge-screen-ended.service"):
        qmp += smbios_cred(f"systemd.unit-dropin.{unit}~90-g20", "[Service]\nEnvironment=ROUGE_SETUP_UNLESS=/usr\n")
    ev, checks = [], {}
    t0 = time.time()

    def cover(name, limit):
        """Whether the screen is the sign-in screen's cover: one dark ground
        with the lock's sign in its middle and nothing else lit, but for what
        stands in the password's field under it (240 x 36 points, desktop/
        compositor/src/lock.rs)."""
        end = time.time() + limit
        while True:
            w, h, px = screendump(qsock, name)
            lit = [(i % w, i // w) for i in range(w * h) if px[3 * i + 1] > 0x80]
            middle = [p for p in lit if abs(p[0] - w // 2) < 40 and abs(p[1] - h // 2) < 40]
            field = [p for p in lit if abs(p[0] - w // 2) <= 120 and abs(p[1] - h // 2 - 74) <= 18]
            if len(middle) > 100 and len(middle) + len(field) == len(lit):
                return True
            if time.time() > end:
                ev.append(f"--- {name}: {w}x{h}, {len(lit)} lit pixels, {len(middle)} of them in the middle, {len(field)} in the field")
                return False
            time.sleep(1)

    def phase(v, name):
        _, out = v.run(f"python3 /run/g20/greeter-guest.py {name}", timeout=600)
        got = re.findall(r"^check (.+?): (True|False) ?(.*)$", out.replace("\r", ""), re.M)
        for n, ok, _ in got:
            checks[n] = ok == "True"
        checks[f"{name}: its checks ran"] = bool(got)
        ev.append(f"--- {name}\n{out[-5000:]}")

    d = overlay("G20")
    v = vm(d, "G20", extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800"] + qmp)
    try:
        v.start()
        v.login(300)
        if v.run("test -e /usr/lib/systemd/system/rouge-greeter.service")[0] != 0:
            v.poweroff()
            record("G20", title, crit, "recorded", "this image has no sign-in screen")
            return
        v.run("mkdir -p /run/g20 && chmod 755 /run/g20", check=True)
        push_file(v, guest, "/run/g20/greeter-guest.py")
        v.run("chmod 644 /run/g20/greeter-guest.py", check=True)
        phase(v, "start")
        checks["the screen shows it"] = cover("G20-start", 10)
        for name in ("kills", "leaving", "failing", "helper"):
            phase(v, name)
        ev.append("--- the word `shown N` of the helper's checks is played: the session there is a stand-in "
                  "(greeter-guest.py), no compositor runs it")
        checks["the screen shows it at the end"] = cover("G20-end", 10)
        v.poweroff()

        # A computer whose card has no driver: the firmware's framebuffer.
        v = vm(overlay("G20-fb"), "G20-fb", extra_args=["-vga", "none", "-device", "ramfb"] + qmp)
        v.start()
        v.login(300)
        checks["firmware framebuffer only: the sign-in screen within the timer's time and 10 s"] = \
            v.run("(for i in $(seq 100); do systemctl -q is-active rouge-greeter && exit 0; sleep 0.2; done; exit 1)",
                  timeout=60)[0] == 0
        checks["firmware framebuffer only: the screen shows it"] = cover("G20-fb", 15)
        _, out = v.run("journalctl -b -u rouge-screen-late -u rouge-greeter -o short-monotonic --no-pager | tail -15")
        ev.append(f"--- firmware framebuffer\n{out}")
        v.poweroff()
    except (vmtest.Timeout, RuntimeError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        v.stop()
    ev.insert(0, f"--- G20 took {time.time() - t0:.0f} s")
    record("G20", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(ev))


# A session of G26's that is ready and never says a frame is on the screen: the
# unit's own lines around it, a stand-in in the compositor's place. The main
# process says READY=1 itself: a child of it is in the login session's scope,
# not the unit's, and systemd does not hear it.
NO_FRAME = ("[Service]\nExecStart=\n"
            "ExecStart=/usr/bin/python3 -I -c \"import os,socket,signal; "
            "socket.socket(socket.AF_UNIX,socket.SOCK_DGRAM).sendto(b'READY=1',os.environ['NOTIFY_SOCKET']); "
            "signal.pause()\"\n")


def t_setup():
    """G26 (task T1757): a new computer starts into the setup by itself. No
    developer's key, so the image's own screen rules decide; the stand-in for
    the setup's program (os/files/test-setup-standin) enters what a credential
    tells it."""
    import base64
    title = "A new computer starts into its setup, and only then (TEST image)"
    crit = ("With the sign-in screen asked for and no account: the setup runs in its place with the stick's "
            "suggestions checked (a hostile file is {\"version\":1}), its user may set the language, keyboard, time "
            "zone and name and nothing else, and the lock screen's password check never answers it. A power cut with "
            "the recovery key on the screen brings the setup again, as do the program's death, the compositor's and a "
            "restart of the account service. Once confirmed it signs the person in, and ends only once their session "
            "runs; nothing of it is left (no progress, no stick's file, no process or session of its user) and the "
            "next start shows the sign-in screen. The word `shown` that the sign-in waits for is said by the desktop's "
            "compositor itself (T1934). Where a stand-in session does not say it, the try ends as failed at `frame`, "
            "the account stays and the person signs in at the sign-in screen, again on the compositor's own word. "
            "A sign-in that fails ends on the sign-in screen.")
    unit = "rouge-setup-first.service"
    progress = "/var/lib/rouge/area/services/rouge-setup"
    esp_file = "loader/rouge/setup.json"
    said = {"language": "fr_FR.UTF-8", "layout": "fr", "variant": "oss", "timeZone": "Europe/Paris",
            "hostname": "ada-computer", "user": "ada", "name": "Ada Test", "password": "correct-horse-battery-9"}
    stick = {"version": 1, "language": "fr_FR.UTF-8", "keyboard": {"layout": "fr", "variant": "oss"},
             "timeZone": "Europe/Paris", "accessibility": {"largerText": True, "lessMotion": False}}
    qsock = os.path.join(tempfile.mkdtemp(prefix="g26-"), "qmp.sock")
    base = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-qmp", f"unix:{qsock},server=on,wait=off"]
    base += smbios_cred("rouge.test.greeter", "1")
    ev, checks = [], {}
    t0 = time.time()

    def wait(v, test, seconds):
        return v.run(f"(for i in $(seq {seconds * 2}); do {test} && exit 0; sleep 0.5; done; exit 1)",
                     timeout=seconds + 60)[0] == 0

    def says(v, command):
        return v.run(command, timeout=120)[1].replace("\r", "").strip()

    # The setup's processes are in its login session's scope: their lines are
    # read by the name the unit gives its log, not by the unit.
    journal = "journalctl -b -t rouge-setup -o cat --no-pager"

    def log(v):
        out = says(v, f"journalctl -b -u {unit} -u rouge-setup-suggestions -u rouge-setup-over -u rouge-screen "
                      "-u rouge-accounts -u rouge-computer -o short-monotonic --no-pager | tail -50")
        ev.append(f"--- the journal\n{out}")
        out = says(v, f"{journal} | grep -a -e setup-standin -e Traceback -e Error -e shell | tail -30; "
                      f"echo \"progress: $(ls -A {progress} | tr '\\n' ' ')\"; systemctl --failed --no-legend --plain")
        ev.append(f"--- the setup's program\n{out}")

    d = overlay("G26")
    with os_root(d) as (_, _, esp):
        os.makedirs(os.path.join(esp, "loader", "rouge"), exist_ok=True)
        with open(os.path.join(esp, esp_file), "w") as f:
            f.write('{"version":1,"timeZone":"Europe/Paris","a":' + "[" * 2000)
    v = vm(d, "G26", extra_args=base + smbios_cred("rouge.test.setup", json.dumps({**said, "stop": "key"})))
    try:
        v.start()
        v.login(300)
        if v.run(f"test -e /usr/lib/systemd/system/{unit}")[0] != 0:
            v.poweroff()
            record("G26", title, crit, "recorded", "this image has no first start's setup")
            return
        checks["the setup comes by itself and gets as far as the key"] = \
            wait(v, f"{journal} | grep -qF 'the recovery key is on the screen'", 180)
        log(v)
        checks["in the sign-in screen's place"] = says(v, f"systemctl is-active {unit} rouge-greeter.service").split() == ["active", "inactive"]
        told = says(v, journal)
        checks["it is told where it runs and where its progress goes"] = \
            "ROUGE_SETUP=computer" in told and f"ROUGE_SETUP_PROGRESS={progress}" in told
        checks["a hostile file suggests nothing"] = says(v, "cat /run/rouge/setup/suggestions.json") == '{"version":1}'
        checks["the suggestions are the setup's to read"] = says(
            v, "stat -c %a:%U:%G /run/rouge/setup /run/rouge/setup/suggestions.json").split() == \
            ["750:rouge-setup:rouge-setup", "640:rouge-setup:rouge-setup"]
        checks["its progress is its own"] = says(v, f"stat -c %a:%U {progress}; ls {progress}").split() == \
            ["700:rouge-setup", "progress.json"]
        wait(v, f"grep -qF {said['hostname']} {CA_LIST}", 30)
        kept = says(v, f"cat {CA_LIST}")
        try:
            got = json.loads(kept)["kept"]
        except (ValueError, KeyError):
            got = {}
        checks["the four settings are kept"] = got == {"language": said["language"], "timeZone": said["timeZone"],
                                                      "keyboard": {"layout": "fr", "variant": "oss"}, "name": said["hostname"]}
        ev.append(f"--- kept: {kept}")
        # A good file, as the stick writes it.
        v.run("mkdir -p /run/g26 && mount /dev/vda1 /run/g26", check=True)
        push = base64.b64encode(json.dumps(stick).encode()).decode()
        v.run(f"echo {push} | base64 -d > /run/g26/{esp_file} && umount /run/g26", check=True)
        for again in range(5):
            v.run("systemctl restart rouge-setup-suggestions.service", check=True)
            try:
                offered = json.loads(says(v, "cat /run/rouge/setup/suggestions.json"))
            except ValueError:
                offered = None
            if offered == stick:
                break
            time.sleep(3)
        checks["what the stick was told is suggested"] = offered == stick
        ev.append(f"--- suggested after {again + 1} tries: {offered}; the ESP's mounts: {says(v, 'grep -a vda1 /proc/mounts')!r}")
        # The program itself: the compositor's command line names it too.
        program = "$(pgrep -o -f '^(/usr/bin/)?python3 /usr/libexec/rouge-setup/program')"
        rule = []
        for action, want in (("locale1.set-locale", True), ("locale1.set-keyboard", True), ("timedate1.set-timezone", True),
                             ("hostname1.set-static-hostname", True),
                             # systemd's policy gives it with the static one.
                             ("hostname1.set-hostname", True),
                             ("timedate1.set-time", False), ("login1.reboot", False), ("systemd1.manage-units", False)):
            rc = v.run(f"pkcheck -a org.freedesktop.{action} -p {program}")[0]
            rule.append((action, rc, (rc == 0) == want))
        checks["its user may set those four and nothing else"] = all(ok for _, _, ok in rule)
        ev.append(f"--- the rule (action, pkcheck's status, as wanted): {rule}")
        processes = says(v, "ps -u rouge-setup -o args= | sort")
        ev.append(f"--- the processes of rouge-setup\n{processes}")
        wanted = (r"/usr/lib/systemd/systemd --user", r"\(sd-pam\)", r"/usr/libexec/rouge-compositor ",
                  r"\S*python3 /usr/libexec/rouge-setup/program", r"\S*dbus-broker", r"\S*dbus-daemon ")
        checks["nothing runs beside the compositor, the program and what they need"] = \
            bool(processes) and all(any(re.match(w, line.strip()) for w in wanted) for line in processes.splitlines())
        ask = ("import socket; s = socket.socket(socket.AF_UNIX); s.settimeout(20); s.connect('/run/rouge/accounts-check'); "
               "print('answered', s.recv(100))")
        for who in ("rouge-setup", "rouge-greeter"):
            out = says(v, f'setpriv --reuid=$(id -u {who}) --regid=$(id -g {who}) --clear-groups python3 -I -c "{ask}" 2>&1 | tail -1')
            checks[f"the lock screen's check closes on {who} with no word"] = \
                out == "answered b''" and v.run("test -S /run/rouge/accounts-check")[0] == 0
            ev.append(f"--- the check asked by {who}: {out}")
        limits = says(v, f"grep 'Max core file size' /proc/{program}/limits")
        env = says(v, f"tr '\\0' '\\n' < /proc/{program}/environ | cut -d= -f1")
        checks["no core dump and no KIT_ variable for the program"] = limits.split()[4:6] == ["0", "0"] and \
            "ROUGE_SETUP" in env and not any(name.startswith("KIT_") for name in env.split())
        ev.append(f"--- {limits}")
        checks["the program has no STATE_DIRECTORY"] = "STATE_DIRECTORY" not in env.split()
        checks["the program's HOME is the folder in memory"] = \
            says(v, f"tr '\\0' '\\n' < /proc/{program}/environ | grep '^HOME='") == "HOME=/run/rouge-setup"
        keys = f"$({journal} | grep -cF 'the recovery key is on the screen')"
        news = f"$({journal} | grep -cF \"state: {{'answer': 'new'}}\")"
        for what, death in (("the program dies", f"kill -SEGV {program}"),
                            # Not SEGV: a Rust program lets the first one sent to it pass.
                            ("the compositor dies", f"kill -ABRT $(systemctl show -P MainPID {unit})"),
                            ("the account service is restarted", "systemctl restart rouge-accounts.service")):
            before = says(v, f"echo {keys} {news}").split()
            v.run(death, check=True)
            checks[f"{what} at the key: the computer is new again and the setup goes on"] = \
                wait(v, f"[ {keys} -gt {before[0]} ] && [ {news} -gt {before[1]} ]", 120)
        # After the restarts: nothing of the compositor's is in the program's folder.
        checks["the progress folder holds the program's file alone"] = says(v, f"ls -A {progress}") == "progress.json"
        record_folder = "/run/rouge-setup/.local/state/rouge-compositor"
        checks["the compositor keeps its record in memory"] = v.run(f"test -e {record_folder}/guard.json")[0] == 0
        said_of_it = says(v, f"{journal} | grep -F \"windows' places\" | tail -5")
        ev.append(f"--- the compositor's record: {says(v, f'ls -A {record_folder}')}; its lines: {said_of_it!r}")
        # A recovery key is eight groups of eight of these letters.
        key = "([bcdefghijklnrtuv]{8}-){7}[bcdefghijklnrtuv]{8}"
        found = says(v, f"{{ journalctl -b -o cat --no-pager; cat {progress}/*; }} | grep -cE '{said['password']}|{key}'; "
                        "ls /var/lib/systemd/coredump 2>/dev/null | grep -c \"\\.$(id -u rouge-setup)\\.\"")
        checks["neither secret is in the journal, the progress folder or a dump"] = found.split() == ["0", "0"]
        log(v)
        v.power_cut()

        v.extra_args = base + smbios_cred("rouge.test.setup", json.dumps(said))
        mark = v.mark()
        v.start()
        if not relogin(v, mark):
            raise RuntimeError("no login after the power cut")
        session = f"rouge-session@{said['user']}.service"
        checks["after the cut the setup comes again and signs the person in"] = \
            wait(v, f"systemctl -q is-active {session} && ! systemctl -q is-active {unit}", 240)
        log(v)
        out = says(v, f"systemctl show -p ActiveState -p Result -p NRestarts -p StatusText {session}; "
                      f"journalctl -b -u {session} -u rouge-screen@{said['user']}.service -o short-monotonic --no-pager | tail -20; "
                      f"journalctl -b -t rouge-compositor -o short-monotonic --no-pager | tail -20; "
                      "journalctl -b -o cat --no-pager | grep -a -e 'greet:' -e 'session-up' -e 'g26:' | tail -8")
        ev.append(f"--- the person's session\n{out}")
        told = says(v, journal)
        checks["the computer was new again"] = "state: {'answer': 'new'}" in told and "confirm: {'answer': 'done'}" in told
        checks["the person's session is in front"] = wait(
            v, f'[ "$(loginctl show-session "$(loginctl show-seat seat0 -p ActiveSession --value)" -p Name --value)" = {said["user"]} ]', 30)
        checks["the setup has ended and what it left is gone"] = wait(
            v, f'[ "$(systemctl show -P ActiveState {unit})" = inactive ] && [ -e {progress}/.done ] && '
               '[ "$(systemctl show -P ActiveState rouge-setup-over.service)" = inactive ]', 60)
        # By the journal: a unit that has ended may be forgotten, its times with it.
        order = says(v, "journalctl -b -o cat --no-pager _PID=1 | grep -a -e '^Started Graphical session of' "
                        "-e '^Stopped First setup of a new computer'").split("\n")
        status = says(v, f"systemctl show -P StatusText {session}")
        ev.append(f"--- the session's start and the setup's end: {order}; the session says: {status!r}, the desktop's "
                  "own word: this boot has no drop-in that plays it")
        checks["the setup ended only after the person's session had begun and shown a frame"] = \
            [line.split()[0] for line in order if line] == ["Started", "Stopped"] and status.startswith("shown ")
        checks["no process of the setup's user is left"] = wait(v, "! pgrep -u rouge-setup >/dev/null", 60)
        checks["nor a session of it"] = wait(v, "! loginctl list-sessions --no-legend | grep -qw rouge-setup", 60)
        checks["its progress is gone"] = says(v, f"ls -A {progress}") == ".done"
        checks["the suggestions are gone"] = v.run("test -e /run/rouge/setup")[0] != 0
        v.run("mkdir -p /run/g26 && mount /dev/vda1 /run/g26", check=True)
        checks["the stick's file is gone from the ESP"] = v.run(f"test -e /run/g26/{esp_file}")[0] != 0
        v.run("umount /run/g26", check=True)
        v.poweroff()

        v.extra_args = base
        mark = v.mark()
        v.start()
        if not relogin(v, mark):
            raise RuntimeError("no login at the third start")
        checks["the next start shows the sign-in screen"] = wait(v, "systemctl -q is-active rouge-greeter.service", 90)
        checks["and no setup"] = v.run(f"systemctl -q is-active {unit} || pgrep -u rouge-setup")[0] != 0
        checks["the account service says the computer is not new"] = \
            '"not-new"' in says(v, "rouge-accounts computer-state")
        log(v)
        v.poweroff()

        # Another new computer, on which a stand-in session never says `shown`:
        # the try ends, and the person signs in at the sign-in screen, which a
        # stand-in of G20's plays (os/tests/greeter-guest.py), into the desktop's
        # own session.
        stand_in = smbios_cred(f"systemd.unit-dropin.{session}~90-g26", NO_FRAME)
        v = vm(overlay("G26-noword"), "G26-noword",
               extra_args=base + smbios_cred("rouge.test.setup", json.dumps(said)) + stand_in)
        v.start()
        v.login(300)
        checks["with no word of a frame the sign-in screen comes"] = wait(
            v, f"systemctl -q is-active rouge-greeter.service && ! systemctl -q is-active {unit} && "
               f"! systemctl -q is-active {session}", 240)
        told = says(v, journal)
        checks["the setup is told the try failed at frame"] = "signin: {'answer': 'failed', 'at': 'frame'}" in told
        times = says(v, "journalctl -b -o short-monotonic --no-pager _PID=1 | grep -a -e 'Started Graphical session of' "
                        "-e 'Stopping Graphical session of'")
        stamps = [float(x) for x in re.findall(r"^\[ *([0-9.]+)\]", times, re.M)]
        checks["after 3 s for the frame"] = len(stamps) == 2 and 3 <= stamps[1] - stamps[0] <= 10
        checks["the account is there, its folder closed"] = '"not-new"' in says(v, "rouge-accounts computer-state") and \
            v.run(f"mountpoint -q /home/{said['user']}")[0] != 0
        ev.append(f"--- no word of a frame\n{times}")
        log(v)
        guest = os.path.join(os.path.dirname(os.path.abspath(__file__)), "greeter-guest.py")
        v.run("mkdir -p /run/g20 && chmod 777 /run/g20", check=True)
        push_file(v, guest, "/run/g20/greeter-guest.py")
        stand = base64.b64encode(("[Service]\nExecStart=\nExecStart=/usr/bin/python3 /run/g20/greeter-guest.py greeter\n")
                                 .encode()).decode()
        again = base64.b64encode(json.dumps({"op": "signin", "user": said["user"], "password": said["password"]}).encode()).decode()
        # A drop-in later by its name than the boot's gives the session the unit's
        # own lines again: the desktop's compositor.
        v.run(f"chmod 644 /run/g20/greeter-guest.py && mkdir -p /run/systemd/system/{session}.d "
              "/run/systemd/system/rouge-greeter.service.d && "
              "{ printf '[Service]\\n'; "
              "grep '^ExecStart=' /usr/lib/systemd/system/rouge-session@.service.d/40-rouge-test-open.conf; } "
              f"> /run/systemd/system/{session}.d/95-g26.conf && "
              f"echo {stand} | base64 -d > /run/systemd/system/rouge-greeter.service.d/90-g26.conf && "
              "systemctl daemon-reload && systemctl restart rouge-greeter.service", check=True)
        wait(v, "systemctl -q is-active rouge-greeter.service", 30)
        time.sleep(2)
        v.run(f"echo {again} | base64 -d > /run/g20/cmd.new && chmod 666 /run/g20/cmd.new && mv /run/g20/cmd.new /run/g20/cmd", check=True)
        checks["a second try at the sign-in screen signs the person in"] = wait(
            v, f"grep -qF '\"done\"' /run/g20/out && systemctl -q is-active {session}", 60)
        runs = says(v, f"systemctl show -P ExecStart {session}")
        status = says(v, f"systemctl show -P StatusText {session}")
        checks["and ends on the word of the desktop's own compositor"] = \
            "path=/usr/libexec/rouge-compositor " in runs and status.startswith("shown ")
        ev.append(f"--- the second try: {says(v, 'cat /run/g20/out')}; the session says: {status!r}, the desktop's "
                  "own word, no drop-in playing it")
        v.poweroff()

        # Another new computer, on which the sign-in after confirm fails.
        v = vm(overlay("G26-wrong"), "G26-wrong",
               extra_args=base + smbios_cred("rouge.test.setup", json.dumps({**said, "signin_password": "not-the-password"})))
        v.start()
        v.login(300)
        checks["a sign-in that fails ends on the sign-in screen"] = wait(
            v, f"systemctl -q is-active rouge-greeter.service && ! systemctl -q is-active {unit} && "
               f"! systemctl -q is-active rouge-session@{said['user']}.service", 240)
        checks["with the account made"] = '"not-new"' in says(v, "rouge-accounts computer-state")
        log(v)
        v.poweroff()
    except (vmtest.Timeout, RuntimeError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        v.stop()
    ev.insert(0, f"--- G26 took {time.time() - t0:.0f} s")
    record("G26", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(ev))


def t_first_account():
    """G30 (task T1817): the setup's own operation against the real account
    service. As G26, with the program and root's side of
    kit/packages/system/trial in the stand-in's place, and a drop-in changes
    the program that the setup's unit starts, and nothing else. The files come
    on @machine, which the image keeps for root alone (rouge-machine-area): at
    each start, before the setup, they are copied to where its user can read
    them."""
    title = "The setup's own operation makes the first account, over a power cut and the service's end (TEST image)"
    crit = ("A new computer starts into the setup by itself, and the operation gets to the recovery key. After the program's "
            "death and after a power cut at the key, the first page says that the key shown before opens nothing, and a new "
            "one comes. Once confirmed the person is signed in, and the key that was shown opens the folder later, one with a "
            "letter changed does not. The service killed during confirm, before and after the account's record is written, "
            "and during the sign-in, leaves no picture that stays: a new key, or the sign-in screen with the account there, "
            "before which the setup says nothing but that it is over. Neither the password nor a key is in the journal, the "
            "setup's folders or a dump")
    repo = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    kit = os.path.join(repo, "kit/packages/system")
    unit = "rouge-setup-first.service"
    folder = "first-account-trial"
    at = f"/run/{folder}-program"
    with open(os.path.join(repo, "os/services/setup/units", unit)) as f:
        start = re.search(r"^ExecStart=.*$", f.read(), re.M).group()
    real = "--shell /usr/libexec/rouge-setup/program"
    if real not in start:
        raise RuntimeError(f"{unit} starts another program: {start}")
    start = start.replace(real, f'--shell "/usr/bin/node {at}/trial/program.mjs"')
    qsock = os.path.join(tempfile.mkdtemp(prefix="g30-"), "qmp.sock")
    args = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-qmp", f"unix:{qsock},server=on,wait=off"]
    args += smbios_cred("rouge.test.greeter", "1")
    args += smbios_cred(f"systemd.unit-dropin.{unit}~90-g30", f"[Service]\nExecStart=\n{start}\n")
    args += smbios_cred("tmpfiles.extra", f"C {at} - - - - /var/lib/rouge/machine/{folder}\n")
    ev, checks = [], {}
    t0 = time.time()

    def machine(name):
        d = overlay(name)
        with os_root(d) as (top, _, _):
            for path in ("package.json", "trial/program.mjs", "trial/guest.py", "src/firstAccountOperation.ts"):
                to = os.path.join(top, "@machine", folder, path)
                os.makedirs(os.path.dirname(to), exist_ok=True)
                shutil.copyfile(os.path.join(kit, path), to)
            sh("chmod", "-R", "u=rwX,go=rX", os.path.join(top, "@machine", folder))
        return vm(d, name, extra_args=args)

    def part(v, name):
        t = time.time()
        _, out = v.run(f"python3 -I {at}/trial/guest.py {name}", timeout=900)
        got = re.findall(r"^check (.+?): (True|False) ?(.*)$", out.replace("\r", ""), re.M)
        for n, ok, _ in got:
            checks[f"{name}: {n}"] = ok == "True"
        checks[f"{name}: it ran to its end"] = f"trial {name}: " in out
        ev.append(f"--- {name}, {time.time() - t:.0f} s\n{out[-16000:]}")

    v = machine("G30")
    try:
        v.start()
        v.login(300)
        part(v, "at-key")
        v.power_cut()
        mark = v.mark()
        v.start()
        if not relogin(v, mark):
            raise RuntimeError("no login after the power cut")
        part(v, "signed-in")
        v.poweroff()
        for name in ("confirm-ended", "signin-ended"):
            v = machine(f"G30-{name}")
            v.start()
            v.login(300)
            part(v, name)
            v.poweroff()
    except (vmtest.Timeout, RuntimeError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        v.stop()
    ev.insert(0, f"--- G30 took {time.time() - t0:.0f} s")
    record("G30", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(ev))


def t_graphics():
    """G1 and G2 (task T069): graphics in the TEST image, in a VM with no
    graphics card (a virtio display, software rendering). G1: Smithay's
    example compositor (anvil, udev backend, OpenGL ES through EGL on
    llvmpipe) starts on the virtual screen in a logind session of its own
    (seat0, its own virtual terminal; no seatd, T140); each test client
    (shared memory, OpenGL ES, Vulkan on lavapipe, wgpu on Vulkan and on
    OpenGL ES) fills its window with a known colour, alone and all together,
    at scale 1 and at scale 1.5; kmscube draws without a compositor. The
    screen is read through QEMU (screendump) and the colours are counted
    exactly. G2: the lab's driver switch (rouge-test-gpu-driver) is applied
    at the next boot, before udev loads drivers. Everything it needs is
    defined here but the screen read (screendump, shared with G3)."""
    from collections import Counter

    title1 = ("Graphics without a GPU: anvil draws each test client's window in its exact colour (scale 1 and 1.5, "
              "alone and together); kmscube draws")
    crit1 = ("anvil starts on the virtual screen (OpenGL ES through EGL, llvmpipe) in a logind session of its own "
             "(active, type wayland, on seat0 and its own virtual terminal; seatd not running) and keeps running; "
             "the screen read "
             "through QEMU shows, for each client alone (shm, egl, vulkan, wgpu on Vulkan, wgpu on OpenGL ES), between "
             "90 % and 101 % of its window's area in its exact colour (280x176 at scale 1; 420x264 at scale 1.5 for "
             "wgpu and egl), and each client reports at least 10 frames; with the four clients together each reports "
             "at least 5 frames and one colour at least covers half a window (anvil places windows at random, so "
             "any of them may lie under the others); kmscube reports frames and the screen shows its cube (its grey and "
             "over 1000 other colours). Frame rates and buffer paths are recorded")
    title2 = "Driver switch for the lab (rouge-test-gpu-driver): applied at the next boot, before udev loads drivers"
    crit2 = ("Without the choice file the unit changes nothing; with 'nouveau' written and one restart it reads "
             "it and succeeds before systemd-udev-trigger starts, no ordering cycle or device time-out is logged, "
             "Nvidia's modules are "
             "blacklisted, and no modprobe setting of the image turns nouveau off any more")
    size = (280, 176)
    colours = {"shm": "e01b24", "egl": "2ec27e", "vulkan": "1c71d8", "wgpu": "f6d32d", "wgpu-gl": "9141ac"}
    qsock = os.path.join(tempfile.mkdtemp(prefix="g1-"), "qmp.sock")  # short: a socket path has a length limit
    d = overlay("G1")
    v = vm(d, "G1", extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800",
                                "-qmp", f"unix:{qsock},server=on,wait=off"])
    ev, checks, fps = [], {}, {}

    def shot(name):
        return screendump(qsock, f"G1-{name}")

    def count(px, colour):
        return px.count(bytes.fromhex(colour))

    def top(px, n=4):
        c = Counter(px[i:i + 3] for i in range(0, len(px), 3 * 16))
        return [(k.hex(), m * 16) for k, m in c.most_common(n)]

    def start_client(mode, seconds, extra=""):
        env = "WGPU_BACKEND=gl " if mode == "wgpu-gl" else ""
        m = "wgpu" if mode.startswith("wgpu") else mode
        log = f"/run/G1-client-{mode}.log"
        v.run(f"({env}rouge-test-graphics client {m} --color {colours[mode]} --size {size[0]}x{size[1]} "
              f"--seconds {seconds} {extra} > {log} 2>&1 &)")
        return log

    # The client's own last line: its result, or 'MODE: error: ...' from
    # main.rs. Anchored, because Mesa's driver probes print lines such as
    # 'MESA: error: vdrm_device_connect failed' (radv trying the virtio GPU)
    # when a Vulkan client starts; unanchored, they ended the wait after one
    # second, and the Vulkan clients were read as stalled (T069).
    END = "^result mode=|^[a-z]+: error:"

    def wait_drawing(log, lines=2, timeout=60):
        end = time.time() + timeout
        while time.time() < end:
            _, n = v.run(f"grep -c ' fps ' {log}; grep -c -E '{END}' {log}")
            n = [int(x) for x in n.split() if x.isdigit()] + [0, 0]
            if n[0] >= lines or n[1] > 0:
                return
            time.sleep(1)

    def finish(log, timeout=90):
        end = time.time() + timeout
        while time.time() < end:
            rc, _ = v.run(f"grep -q -E '{END}' {log}")
            if rc == 0:
                break
            time.sleep(1)
        time.sleep(0.5)
        _, out = v.run(f"grep -v ' fps ' {log} | cut -c1-400; grep ' fps ' {log} | tail -2")
        return out

    def result(out):
        m = re.search(r"result mode=(\S+) frames=(\d+) seconds=([\d.]+) fps=([\d.]+)", out)
        return (int(m.group(2)), float(m.group(4))) if m else (0, 0.0)

    def alone(name, mode, scale):
        exp = round(size[0] * scale) * round(size[1] * scale)
        log = start_client(mode, 8)
        wait_drawing(log)
        _, _, px = shot(name)
        out = finish(log)
        n = count(px, colours[mode])
        frames, rate = result(out)
        fps[name] = rate
        want = f"buffer {round(size[0] * scale)}x{round(size[1] * scale)} at scale {scale:.3f}"
        ok = 0.9 * exp <= n <= 1.01 * exp and frames >= 10 and want in out
        checks[name] = ok
        ev.append(f"--- {name}: {n} pixels of #{colours[mode]} for {exp} expected ({n / exp:.3f}); "
                  f"{frames} frames, {rate} fps; '{want}' {'seen' if want in out else 'NOT seen'}; "
                  f"screen's main colours {top(px)}\n{out}")

    try:
        v.start()
        v.login(300)
        rc, _ = v.run("command -v rouge-test-graphics")
        if rc != 0:
            v.poweroff()
            record("G1", title1, crit1, "recorded", "this image has no graphics test tools (rouge-test-graphics)")
            return
        _, info = v.run("rouge-test-graphics info 2>&1 | head -80", timeout=60)
        ev.append(f"--- rouge-test-graphics info\n{info}")
        rc, out = v.run("rouge-test-graphics start --software 2>&1 | cut -c1-300", timeout=90)
        checks["anvil starts"] = rc == 0
        ev.append(f"--- anvil, scale 1 (rc {rc})\n{out}")
        # The seat comes from logind (T140): anvil's own session, active, on
        # seat0 and the terminal it was started on; seatd not running.
        src, sess = v.run("rouge-test-graphics session 2>&1; echo vt=$(cat /sys/class/tty/tty0/active); "
                          "loginctl list-sessions --no-legend", timeout=60)
        props = dict(re.findall(r"^(\w+)=(.*)$", sess, re.M))
        vt = props.get("vt", "").removeprefix("tty")  # sysfs gives "tty7"
        checks["logind session"] = (src == 0 and props.get("Active") == "yes" and props.get("Type") == "wayland"
                                    and props.get("Seat") == "seat0" and props.get("TTY") == f"tty{vt}"
                                    and props.get("VTNr") == vt and props.get("Class") in ("user", "user-early")
                                    and props.get("Remote") == "no")
        sd = re.search(r"^seatd: (\S+), socket: (.*)$", sess, re.M)
        checks["no seatd"] = bool(sd) and sd.group(1) != "active" and "No such file" in sd.group(2)
        ev.append(f"--- anvil's logind session (rc {src})\n{sess}")
        if rc == 0:
            _, _, px = shot("anvil")
            ev.append(f"--- anvil alone: screen's main colours {top(px)}")
            for mode in ("shm", "egl", "vulkan", "wgpu", "wgpu-gl"):
                alone(mode, mode, 1.0)
            for mode in ("shm", "egl", "vulkan", "wgpu"):
                _, out = v.run(f"rouge-test-graphics probe {mode} --size {size[0]}x{size[1]} 2>&1 | cut -c1-300", timeout=90)
                ev.append(f"--- buffer path, {mode}\n{out}")
            logs = {m: start_client(m, 12) for m in ("shm", "egl", "vulkan", "wgpu")}
            for log in logs.values():
                wait_drawing(log)
            _, _, px = shot("together")
            outs = {m: finish(log) for m, log in logs.items()}
            exp = size[0] * size[1]
            together = {m: count(px, colours[m]) for m in logs}
            frames = {m: result(o)[0] for m, o in outs.items()}
            # anvil places a new window at a place it draws at random, so with
            # four at once any of them may lie under the others (seen
            # 2026-12-21: 402 pixels of the first one's 49280 showing, with
            # all four drawing). What can be asked of the picture is that the
            # screen is composed while the four draw: one window at least
            # mostly in view. That each client's pixels reach the screen is
            # what the parts above prove, one client at a time.
            checks["together"] = max(together.values()) >= 0.5 * exp and all(f >= 5 for f in frames.values())
            ev.append(f"--- together: pixels per colour {together} (window {exp}); frames {frames}; "
                      f"fps {({m: result(o)[1] for m, o in outs.items()})}")
            _, alive = v.run("systemctl is-active rouge-test-anvil")
            checks["anvil still running"] = alive.strip() == "active"
        rc, out = v.run("rouge-test-graphics start --software --scale 1.5 2>&1 | head -3 | cut -c1-300", timeout=90)
        checks["anvil starts at scale 1.5"] = rc == 0
        ev.append(f"--- anvil, scale 1.5 (rc {rc})\n{out}")
        if rc == 0:
            alone("wgpu-scale1.5", "wgpu", 1.5)
            alone("egl-scale1.5", "egl", 1.5)
        _, alog = v.run("grep -aE 'GL Renderer|GL Version|ERROR|panicked' /run/rouge-test-graphics/anvil.log | cut -c1-300 | head -12")
        ev.append(f"--- anvil's log (renderer, errors)\n{alog}")
        v.run("rouge-test-graphics stop")
        v.run("(rouge-test-graphics kmscube 1200 > /run/G1-kmscube.log 2>&1 &)")
        # kmscube writes its frame counts to a pipe, so they reach the log in
        # blocks, long after the frames: wait for the process, give it time
        # to draw, and read the screen while it still runs.
        end = time.time() + 60
        while time.time() < end:
            rc, _ = v.run("pgrep -x kmscube")
            if rc == 0:
                break
            time.sleep(1)
        time.sleep(5)
        krc, _ = v.run("pgrep -x kmscube")
        _, _, px = shot("kmscube")
        distinct = len(set(px[i:i + 3] for i in range(0, len(px), 3 * 7)))
        end = time.time() + 60
        while time.time() < end:
            rc, _ = v.run("pgrep -x kmscube")
            if rc != 0:
                break
            time.sleep(1)
        _, kout = v.run("grep -E 'vendor|renderer|version|Rendered|kmscube|fail' /run/G1-kmscube.log | grep -v extensions | cut -c1-200")
        kfps = re.findall(r"Rendered (\d+) frames in ([\d.]+) sec \(([\d.]+) fps\)", kout)
        fps["kmscube"] = float(kfps[-1][2]) if kfps else 0.0
        checks["kmscube"] = bool(kfps) and int(kfps[-1][0]) >= 30 and top(px, 1)[0][0] == "808080" and distinct > 1000
        ev.append(f"--- kmscube: {'running' if krc == 0 else 'NOT running'} when the screen was read; {distinct} colours "
                  f"in a sample of the screen, main colours {top(px)}\n{kout}")
        v.run("rouge-test-graphics stop")
    except Exception:
        ev.append(traceback.format_exc())
        checks["harness"] = False
    record("G1", title1, crit1, bool(checks) and all(checks.values()),
           "checks: " + ", ".join(f"{k}={'ok' if x else 'FAIL'}" for k, x in checks.items()) + "\n" + "\n".join(ev),
           fps=fps)

    # G2: the driver switch, through one restart.
    ev2, ok2 = [], False
    try:
        if not v.alive():
            raise RuntimeError("the VM is not running")
        _, before = v.run("journalctl -b -o cat -u rouge-test-gpu-driver.service --no-pager | grep '^rouge-test-gpu-driver:'")
        _, run_before = v.run("ls /run/modprobe.d 2>/dev/null")
        _, image_nb = v.run("grep -lE '^[[:space:]]*blacklist[[:space:]]+nouveau' /usr/lib/modprobe.d/*.conf 2>/dev/null")
        v.run("rouge-test-graphics driver nouveau")
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        if not relogin(v, mark, 300):
            raise RuntimeError("no login after the restart\n" + tail(v))
        _, res = v.run("systemctl show -P Result rouge-test-gpu-driver.service")
        _, act = v.run("systemctl is-active rouge-test-gpu-driver.service")
        _, st = v.run("journalctl -b -o cat -u rouge-test-gpu-driver.service --no-pager | grep -v '^rouge-test-gpu-driver.service:'")
        _, times = v.run("systemctl show -P ActiveEnterTimestampMonotonic rouge-test-gpu-driver.service; "
                         "systemctl show -P InactiveExitTimestampMonotonic systemd-udev-trigger.service")
        _, cycles = v.run("journalctl -b --no-pager | grep -ciE 'ordering cycle|Timed out waiting for device'")
        _, conf = v.run("ls /run/modprobe.d; modprobe -c | grep -E '^(blacklist|install) (nouveau|nvidia)' | sort -u")
        _, mods = v.run("grep -E '^(nouveau|nvidia|virtio_gpu) ' /proc/modules | cut -d' ' -f1")
        v.run("rouge-test-graphics driver nvidia")
        t = [int(x) for x in times.split() if x.isdigit()]
        ordered = len(t) == 2 and 0 < t[0] <= t[1]
        ran = res.strip() == "success" and act.strip() == "active"
        nv_off = "blacklist nvidia" in conf
        nb_gone = not re.search(r"^blacklist nouveau", conf, re.M)
        no_cycle = cycles.strip() == "0"
        skipped = "the image's own settings" in before and "50-rouge-test-gpu-driver" not in run_before
        ok2 = ran and ordered and nv_off and nb_gone and no_cycle and skipped
        ev2.append(f"before (no choice file): {before.strip()!r}, /run/modprobe.d: {run_before.strip()!r}\n"
                   f"image files that turn nouveau off: {image_nb.strip() or 'none'}\n"
                   f"after writing 'nouveau' and one restart: result {res.strip()}, {act.strip()}\n{st}\n"
                   f"unit active at {t[0] if t else '?'} us, udev trigger started at {t[1] if len(t) > 1 else '?'} us: "
                   f"{'in order' if ordered else 'NOT in order'}\nordering cycles or device time-outs logged: {cycles.strip()}\n"
                   f"modprobe settings now:\n{conf}\ngraphics modules loaded: {mods.strip() or 'none'}\n"
                   f"checks: skipped_without_file={skipped} ran={ran} ordered={ordered} nvidia_off={nv_off} nouveau_allowed={nb_gone} no_cycle={no_cycle}")
        v.poweroff()
    except Exception:
        ev2.append(traceback.format_exc())
    finally:
        v.stop()
    record("G2", title2, crit2, ok2, "\n".join(ev2))


def sleep_once(v, seconds, timeout):
    """One s2idle cycle, asked of rtcwake with a clock alarm. Under QEMU the
    alarm does not end suspend-to-idle: the RTC's ACPI wake event is only
    raised while the VM is in a firmware sleep state, and s2idle is not one,
    so the alarm interrupt is not a wake event. A key on the serial console
    is (the port is made a wake source), so it wakes the VM instead."""
    t0 = time.time()
    try:
        rc, out = v.run(f"rtcwake -m freeze -s {seconds} 2>&1", timeout=timeout)
        how = "clock alarm"
    except vmtest.Timeout:
        v.send("\n")
        _, out = v.run("true", timeout=60)
        rc, how = None, "a key on the serial console (the clock alarm did not wake it)"
    return rc, out, how, time.time() - t0


def t_sleep_normal():
    """SL1: sleep and wake still work with the suspend watchdog on."""
    crit = ("Suspend-to-idle three times, woken by the clock alarm or, as QEMU does not let the alarm end "
            "suspend-to-idle, by a key on the serial port: each returns, /sys/power/suspend_stats/success "
            "rises by 3 and fail does not; no DPM watchdog message; the watchdog is on (our kernel)")
    d = overlay("SL1")
    with vm(d, "SL1") as v:
        v.login(300)
        _, st = v.run(SLEEP_STATE)
        sv = sleep_vars(st)
        v.run("echo enabled > /sys/class/tty/ttyS0/power/wakeup 2>/dev/null; true")
        _, before = v.run(STATS)
        cycles, ok = [], True
        for i in range(3):
            rc, out, how, secs = sleep_once(v, 10, 40)
            cycles.append(f"cycle {i + 1}: rc={rc}, woken by {how}, {secs:.1f} s\n{out}")
            # Woken by the alarm: rtcwake must have succeeded. Woken from the
            # serial port: the cycle is judged by suspend_stats below.
            ok = ok and (rc == 0 if how == "clock alarm" else "serial console" in how)
        _, after = v.run(STATS)
        _, pm = v.run("dmesg | grep -E 'PM: suspend (entry|exit)|DPM device timeout|PM: .*(failed|error)|Freezing' | tail -20")
        v.poweroff()
    b, a = [int(x) for x in before.split()], [int(x) for x in after.split()]
    stats_ok = a[0] - b[0] == 3 and a[1] == b[1]
    wd_ok = sv.get("enabled") and sv.get("timeout") == 60 if A.kernel == "rouge" else True
    ok = ok and stats_ok and "DPM device timeout" not in pm and wd_ok
    record("SL1", "Sleep and wake (s2idle) with the suspend watchdog on", crit, ok,
           f"{st}\nsuspend_stats success/fail before: {before}; after: {after}\n" + "\n".join(cycles) + f"\nkernel:\n{pm}")


def t_sleep_stuck():
    """SL2: a device whose suspend never returns. The watchdog must panic within
    its timeout, the machine restart by itself, and the panic's log be kept in
    the machine area, naming the device, across later restarts."""
    crit = ("With the test device's suspend never returning: the kernel log saved by pstore shows the DPM watchdog "
            "firing for rouge-test-sleep-hang no earlier than the configured timeout and no later than 15 % + 1.5 s "
            "after it (timer-wheel slack), counted from its suspend callback being entered, and the panic; the VM starts again by itself, with nothing done from outside, within timeout + "
            "panic delay + 120 s of the sleep request; after the restart the records are in "
            f"{CRASH_DIR}/<id>/ (log.txt and meta naming the device) and pstore is empty; after one more restart "
            "the crash log is still there and nothing new was recorded")
    if A.kernel != "rouge":
        record("SL2", "Stuck suspend: watchdog, restart, crash log", crit, "recorded", "not run: needs our kernel")
        return
    d = overlay("SL2")
    ev = []
    with vm(d, "SL2") as v:
        v.login(300)
        _, st = v.run(SLEEP_STATE)
        sv = sleep_vars(st)
        ev.append(st)
        rc, o = v.run(f"insmod {HANG_KO} hang=1 && dmesg | grep rouge-test-sleep-hang | tail -2")
        ev.append(f"insmod rc={rc}: {o}")
        v.run("journalctl --sync")
        timeout, panic = sv.get("timeout", 60), sv.get("panic", 0)
        mark = v.mark()
        t0 = time.time()
        v.send("rtcwake -m freeze -s 300\n")
        p, _ = v.wait([KERNEL_UP], timeout + max(panic, 0) + 120, since=mark)
        restart_s = time.time() - t0 if p else None
        ev.append(f"sleep requested; new kernel started after: {restart_s and round(restart_s, 1)} s (host clock)")
        logged = p is not None and relogin(v, mark)
        found, log, meta, left, collector, prev = "", "", "", "", "", ""
        if logged:
            for _ in range(60):
                rc, found = v.run(f"ls -d {CRASH_DIR}/*/ 2>/dev/null")
                if rc == 0 and found.strip():
                    break
                time.sleep(2)
            _, meta = v.run(f"cat {CRASH_DIR}/*/meta; ls -l {CRASH_DIR}/*/")
            _, log = v.run(f"cat {CRASH_DIR}/*/log.txt")
            _, left = v.run("ls -la /sys/fs/pstore")
            _, collector = v.run("journalctl -b -o cat -u rouge-crash-logs.service --no-pager | tail -5; "
                                 "journalctl -b -o cat -u systemd-pstore.service --no-pager | tail -3")
            _, prev = v.run("journalctl --list-boots --no-pager | tail -3; journalctl -b -1 -o short-monotonic --no-pager | tail -6")
            # One more restart: the crash log stays, nothing new appears.
            mark2 = v.mark()
            v.send("\nsystemctl reboot\n")
            again = relogin(v, mark2)
            _, after = v.run(f"ls {CRASH_DIR}; ls /sys/fs/pstore | grep -c .") if again else (1, "no login after the second restart")
        else:
            after = "no login after the restart"
        v.poweroff()
    # Kernel timestamps in the saved log: the callback entered, the watchdog fired.
    def ts(pattern):
        m = re.search(r"\[\s*(\d+\.\d+)\][^\n]*" + pattern, log)
        return float(m.group(1)) if m else None
    t_enter = ts(r"rouge-test-sleep-hang: suspend callback entered")
    # The warning (after the warning timeout) and the fatal message (after
    # the timeout) are two different lines.
    t_warn = ts(r"rouge-test-sleep-hang: (?:PM: )?\*\*\*\* DPM device timeout after \d+ seconds")
    t_fire = ts(r"rouge-test-sleep-hang: (?:PM: )?\*\*\*\* DPM device timeout \*\*\*\*")
    delta = (t_fire - t_enter) if t_enter is not None and t_fire is not None else None
    wdelta = (t_warn - t_enter) if t_enter is not None and t_warn is not None else None
    panic_line = re.search(r"Kernel panic - not syncing: [^\n]*", log)
    names = bool(re.search(r"rouge-test-sleep-hang rouge-test-sleep-hang: unrecoverable failure", log))
    # The watchdog is an ordinary kernel timer; the timer wheel lets timers
    # this long expire late by up to about an eighth of their delay
    # (kernel/time/timer.c), so "within the timeout" means between the
    # timeout and 15 % over it, plus a second.
    fired_ok = delta is not None and timeout <= delta + 0.5 <= timeout * 1.15 + 1.5
    restart_ok = restart_s is not None and restart_s <= timeout + max(panic, 0) + 120
    dirs = [l for l in found.splitlines() if l.strip()]
    kept_ok = len(dirs) == 1 and names and "rouge-test-sleep-hang" in meta
    empty_ok = "dmesg-" not in left
    stays_ok = bool(re.search(r"^\d{8}T\d{6}Z-[0-9a-f]{8}\s*\n0\s*$", after.strip(), re.M))
    ok = fired_ok and restart_ok and kept_ok and empty_ok and stays_ok
    key = [l for l in log.splitlines() if re.search(r"rouge-test-sleep-hang|DPM device timeout|Kernel panic|PM: suspend entry|Freezing", l)]
    record("SL2", "Stuck suspend: the watchdog panics, the machine restarts, the crash log is kept and names the device",
           crit, ok,
           "\n".join(ev) + f"\ncallback entered at {t_enter} s, watchdog warned at {t_warn} s "
           f"({wdelta and round(wdelta, 2)} s, configured {sv.get('warning')} s) and fired at {t_fire} s (kernel clock): "
           f"{delta and round(delta, 2)} s, configured {timeout} s\npanic line: {panic_line and panic_line.group(0)}\n"
           f"crash log directory: {found}\nmeta and files:\n{meta}\nkey lines of log.txt:\n" + "\n".join(key[:25]) +
           f"\npstore after collection:\n{left}\ncollector:\n{collector}\nprevious boot in the journal:\n{prev}\n"
           f"after one more restart (crash directories; pstore records):\n{after}\n"
           f"checks: fired_in_time={fired_ok} restarted={restart_ok} kept_and_named={kept_ok} pstore_empty={empty_ok} still_there={stays_ok}",
           watchdog_delta_s=delta and round(delta, 2), restart_s=restart_s and round(restart_s, 1))


def t_sleep_hang_power_cut():
    """SL3: a resume that never returns, with the watchdog turned off, and a
    power cut: what the TEST image's persistent journal keeps."""
    crit = ("With the watchdog off and the test device's resume never returning, the VM does not come back; after a "
            "power cut and a cold start the previous boot's journal is readable (journalctl -b -1) and ends with the "
            "marker written just before sleeping; pstore holds nothing (no panic, nothing saved)")
    if A.kernel != "rouge":
        record("SL3", "Hung resume and a power cut: the previous boot's journal", crit, "recorded", "not run: needs our kernel")
        return
    d = overlay("SL3")
    v = vm(d, "SL3")
    v.start()
    ev = []
    try:
        v.login(300)
        v.run("echo N > /sys/module/pm/parameters/dpm_watchdog_enabled")
        rc, o = v.run(f"insmod {HANG_KO} hang=2 && dmesg | grep rouge-test-sleep-hang | tail -1")
        ev.append(f"watchdog off; insmod rc={rc}: {o}")
        _, boot = v.run("cat /proc/sys/kernel/random/boot_id")
        v.run("echo 'rouge-test: going to sleep, resume will hang' > /dev/kmsg; journalctl --sync")
        mark = v.mark()
        v.send("rtcwake -m freeze -s 10\n")
        p, _ = v.wait([KERNEL_UP, r"__END"], 90, since=mark)
        ev.append(f"90 s after the sleep request: {'came back: ' + p if p else 'no answer, no restart'}")
        vars_file, tpm_dir = v.vars_file, v.tpm_dir
        v.power_cut()
        time.sleep(3)
        v = vmtest.VM(d, os.path.join(A.out, "serial-SL3-after.log"), vars_file=vars_file, code=vmtest.firmware_x86(True)[0],
                      secure_boot=True, tpm_dir=tpm_dir)
        v.start()
        v.login(300)
        _, boots = v.run("journalctl --list-boots --no-pager | tail -3")
        _, prev = v.run("journalctl -b -1 -o short-monotonic --no-pager | tail -8")
        _, prevk = v.run("journalctl -b -1 -k -o short-monotonic --no-pager | tail -4")
        _, mk = v.run("journalctl -b -1 -o cat --no-pager | grep -c 'going to sleep, resume will hang'")
        _, pst = v.run("ls /sys/fs/pstore | grep -c .")
        v.poweroff()
    finally:
        v.stop()
    ok = p is None and mk.strip().isdigit() and int(mk.strip()) >= 1 and pst.strip() == "0"
    record("SL3", "Hung resume, watchdog off, power cut: the previous boot's journal survives", crit, ok,
           "\n".join(ev) + f"\nboot id before the cut: {boot}\nboots:\n{boots}\nprevious boot, last journal lines:\n{prev}\n"
           f"previous boot, last kernel lines:\n{prevk}\nmarker lines in the previous boot's journal: {mk!r}\npstore records after the cut: {pst!r}")


def t_sleep_record():
    """SR1: the record of each sleep and the list of wake devices (D166).
    Each sleep is asked of systemd: rtcwake writes /sys/power/state itself,
    so sleep.target is never started and nothing is recorded. No network card
    of QEMU's can wake (it has no power/wakeup file), so that a card loses the
    right, and a .link file with WakeOnLan= gives it back, is not shown here:
    wake-holders on a real machine shows it. Here the card's rule is run
    without the two keys that need that file, to see that its program gets
    the .link file and its drop-ins and answers."""
    crit = ("With a USB keyboard, mouse, tablet and hub, os/tools/wake-holders finds no device with the right to wake "
            "that its list does not name, and names a USB keyboard; a sleep leaves one line end=woke and no mark; a "
            "refused one end=failed; with the store read-only a sleep still ends, and the unit has failed; a power cut "
            "during a sleep one line end=lost after the next start; the store is root's alone (0700) and every user "
            "reads /run/rouge/sleep/history; the network card's udev rule passes udevadm verify, and its program answers "
            "disabled with no .link file that asks and enabled with a drop-in that does; with no TPM, and so no machine area, a sleep still leaves end=woke; "
            "the switch against the firmware's sleep calls (T1574) is off on an ordinary computer and on where the VM is given a listed maker and product, "
            "and a sleep with it on still ends")
    store = "/var/lib/rouge/area/services/sleep"
    # The history's lines, the mark's presence, and the copy read as another user.
    read = (f"cat {store}/history; test -e {store}/mark && echo MARK; echo \"dir $(stat -c '%a %U' {store})\"; "
            "setpriv --reuid=65534 --regid=65534 --clear-groups cat /run/rouge/sleep/history | tail -n 1 | sed 's/^/public /'")
    devices = ["-device", "qemu-xhci,id=xhci", "-device", "usb-hub,bus=xhci.0,port=1", "-device", "usb-kbd,bus=xhci.0,port=1.1",
               "-device", "usb-mouse,bus=xhci.0,port=1.2", "-device", "usb-tablet,bus=xhci.0,port=2"]
    d = overlay("SR1")
    ev, checks = [], {}
    # What a unit for one maker's computers reads, and what it left (T1574;
    # os/files/hardware). The last start says it is one of the listed models.
    switch = ("cat /sys/module/acpi_x86/parameters/sleep_no_lps0; "
              "systemctl show -P ConditionResult -P ActiveState rouge-sleep-alienware.service")
    listed = ["-smbios", "type=1,manufacturer=Alienware,product=Alienware Aurora ACT1250"]

    def lines(out):
        return [l for l in out.splitlines() if l.startswith("v=1 ")]

    def serial_wake(v):
        v.run("echo enabled > /sys/class/tty/ttyS0/power/wakeup")

    def sleep(v):
        """One sleep, ended by a key on the serial port (the clock alarm does
        not end suspend-to-idle under QEMU). The line is written just after."""
        try:
            v.run("systemctl start systemd-suspend.service", timeout=20)
        except vmtest.Timeout:
            v.send("\n")
        v.run("sleep 3", timeout=60)

    v = vm(d, "SR1", extra_args=devices)
    v.start()
    try:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tools", "wake-holders"), "/run/wake-holders")
        rc, held = v.run("udevadm settle; python3 -I /run/wake-holders")
        ev.append(f"wake-holders rc={rc}:\n{held}")
        checks["only_listed"] = rc == 0 and "USB keyboard" in held
        _, out = v.run(switch)
        ev.append(f"the firmware's sleep calls, an ordinary computer:\n{out}")
        checks["switch_off"] = sorted(out.split()) == ["N", "inactive", "no"]
        rc, out = v.run(
            "r=/usr/lib/udev/rules.d/81-rouge-wake.rules; udevadm verify $r && echo VERIFIED; "
            "mkdir -p /run/udev/rules.d /run/systemd/network/10-sr1.link.d; "
            "sed -n 's/ ATTR{device\\/power\\/wakeup}==\"?\\*\",//; s/ATTR{device\\/power\\/wakeup}=\"%c\"/ENV{SR1}=\"%c\"/p' "
            "$r > /run/udev/rules.d/81-rouge-wake.rules; n=$(ls /sys/class/net | grep -v '^lo$' | head -n 1); "
            "printf '[Match]\\nOriginalName=*\\n[Link]\\nNamePolicy=keep kernel\\n' > /run/systemd/network/10-sr1.link; "
            "a() { udevadm control --reload; udevadm trigger --settle --action=add /sys/class/net/$n; "
            "udevadm info -q property /sys/class/net/$n | grep '^SR1='; }; a; "
            "printf '[Link]\\nWakeOnLan=magic\\n' > /run/systemd/network/10-sr1.link.d/wake.conf; a; "
            "rm -r /run/udev/rules.d/81-rouge-wake.rules /run/systemd/network/10-sr1.link*; udevadm control --reload", timeout=60)
        ev.append(f"the network card's rule:\n{out}")
        checks["card_rule"] = "VERIFIED" in out and re.findall(r"SR1=(\w+)", out) == ["disabled", "enabled"]
        serial_wake(v)
        sleep(v)
        _, out = v.run(f"systemctl is-active rouge-sleep-record.service; {read}")
        ev.append(f"after a sleep:\n{out}")
        got = lines(out)
        checks["woke"] = (len(got) == 1 and " end=woke " in got[0] and "MARK" not in out and "dir 700 root" in out
                          and "public v=1 " in out)
        rc, out = v.run("mount --bind /dev/full /sys/power/state; systemctl start systemd-suspend.service; "
                        f"echo \"suspend rc $?\"; umount /sys/power/state; sleep 2; {read}", timeout=60)
        ev.append(f"refused:\n{out}")
        got = lines(out)
        checks["failed"] = len(got) == 2 and " end=failed " in got[-1] and "MARK" not in out
        rc, out = v.run(f"mount --bind {store} {store} && mount -o remount,bind,ro {store}; wc -l < {store}/history",
                        timeout=60)
        sleep(v)
        _, out = v.run("systemctl show -P Result rouge-sleep-record.service; cat /sys/power/suspend_stats/success; "
                       f"umount {store}; systemctl reset-failed rouge-sleep-record.service; {read}", timeout=60)
        ev.append(f"with the store read-only:\n{out}")
        got = lines(out)
        # Two sleeps reached the kernel (the refused one did not), and the
        # third left no line.
        checks["read_only"] = out.split()[:2] == ["exit-code", "2"] and len(got) == 2
        _, times = v.run("journalctl -b -o short-monotonic --no-pager -u rouge-sleep-record.service | tail -n 12")
        ev.append(f"the unit's times:\n{times}")
        v.run("sync")
        v.send("systemctl start systemd-suspend.service\n")
        time.sleep(15)
        vars_file, tpm_dir = v.vars_file, v.tpm_dir
        v.power_cut()
        time.sleep(3)
        v = vmtest.VM(d, os.path.join(A.out, "serial-SR1-after.log"), vars_file=vars_file,
                      code=vmtest.firmware_x86(True)[0], secure_boot=True, tpm_dir=tpm_dir, extra_args=devices)
        v.start()
        v.login(300)
        _, out = v.run(f"systemctl is-system-running --wait >/dev/null; {read}", timeout=120)
        ev.append(f"after a power cut during a sleep:\n{out}")
        got = lines(out)
        checks["lost"] = len(got) == 3 and " end=lost " in got[-1] and "MARK" not in out and "public v=1 " in out
        v.poweroff()
        v.stop()
        # With the same devices: the firmware's boot entry names the disk's
        # slot, and with others it tries the network first, for minutes.
        v = vmtest.VM(d, os.path.join(A.out, "serial-SR1-no-area.log"), vars_file=vars_file,
                      code=vmtest.firmware_x86(True)[0], secure_boot=True, extra_args=devices + listed)
        v.start()
        v.login(300)
        _, out = v.run(switch)
        ev.append(f"the firmware's sleep calls, a listed computer:\n{out}")
        checks["switch_on"] = sorted(out.split()) == ["Y", "active", "yes"]
        serial_wake(v)
        sleep(v)
        _, out = v.run(f"mountpoint -q /var/lib/rouge/area && echo AREA; {read}")
        ev.append(f"with no TPM:\n{out}")
        got = lines(out)
        checks["no_area"] = len(got) == 1 and " end=woke " in got[0] and "AREA" not in out and "public v=1 " in out
        v.poweroff()
    finally:
        v.stop()
    record("SR1", "The record of each sleep, and what may wake the computer", crit,
           len(checks) == 9 and all(checks.values()), "\n".join(ev) + f"\nchecks: {checks}")


def t_idle_sleep():
    """G23: idle sleep's system half (D166, D430), in idle-sleep-guest.sh. The
    suspend there is a stand-in, so nothing has to wake the machine; a real
    suspend is SL1's and SR1's."""
    checks = ["image_says_a_time", "logind_restart_noticed", "same_guard", "the_file", "in_use_stays", "idle_sleeps",
              "why_idle", "nobody_sleeps_again", "why_nobody", "hand_sleeps", "hand_has_no_why", "inhibitor_holds",
              "inhibitor_gone_waits", "brief_inhibitor_starts_again", "console_hint_true", "console_stays",
              "console_gone_waits", "killed_stays", "killed_no_file", "restarted_waits", "person_reads",
              "person_may_not_set", "admin_may", "sandbox_reads", "sandbox_may_not_set", "right_taken_in_its_session",
              "right_taken_watcher_told", "right_taken_may_not_set", "never_says_a_time", "never_stays",
              "never_hint_true", "never_wake_sleeps", "never_wake_why", "failed_sleep_is_no_wake", "never_after_a_console",
              "one_time_is_set", "the_other_stays", "watcher_is_told", "infinity_says_a_time", "infinity_stays",
              "finished"]
    crit = ("The TEST image's file says 1680, its logind wait being infinity. With logind's two minutes 8 s, times of "
            "14 s and every sign-in ended, the guard notices a restarted logind by itself; with a graphical sign-in it "
            "orders a sleep only once that one says idle, the record saying why=idle, again with why=nobody at a wake "
            "that nobody follows; a sleep by hand has an empty why; an idle inhibitor, a text console that says idle "
            "too and a killed guard keep it awake, and after an inhibitor, a console or a restart of the guard the two "
            "minutes pass before a sleep, also after an inhibitor held for under a second; never, chosen with the hint "
            "true, orders nothing but after a wake that nobody follows: not after a sleep that failed, and not once "
            "somebody has been at a console; with a wait of infinity nothing sleeps; the file is a number also then and with never; a person "
            "reads the times and may not set them, nor may an administrator in a sandbox; the right taken in a running session: a "
            "watcher's next message says no, and a change is refused; an administrator sets one "
            "time, the other stays, and the file and a watcher follow")
    d = overlay("G23")
    v = vm(d, "G23")
    v.start()
    try:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "idle-sleep-guest.sh"), "/run/g23.sh")
        v.run("systemctl is-system-running --wait >/dev/null; true", timeout=120)
        # The script ends every sign-in, this console's too, and starts the
        # console again when it is done.
        mark = v.mark()
        v.send("systemd-run --collect --unit=g23 sh /run/g23.sh\n")
        v.wait([r"g23: done"], 400, since=mark)
        v.login(200)
        _, result = v.run("systemctl is-active g23.service; cat /run/g23/result", timeout=60)
        _, log = v.run("tail -n 80 /run/g23/log", timeout=60)
        v.poweroff()
    finally:
        v.stop()
    got = dict(l.split("=", 1) for l in result.splitlines() if re.match(r"^[a-z_]+=(ok|fail)\s*$", l))
    record("G23", "Idle sleep: who is asked, and when", crit,
           all(got.get(c, "").strip() == "ok" for c in checks), f"{result}\n{log}")


def t_own_language():
    """G25 (task T1776): a person's own language and keyboard reach their
    session, in own-language-guest.py."""
    visits = [f"{who}_{what}" for who in ("noa_image", "mia_image", "mia_computer", "noa_computer", "mia_back")
              for what in ("signed_in", "manager", "program", "compositor", "login", "sshd", "every_process", "layout",
                           "system_same", "signed_out")]
    visits += [f"mia_more_{what}" for what in ("signed_in", "manager", "program", "compositor", "login", "sshd", "bus",
                                               "every_process", "layout", "system_same", "changes", "signed_out")]
    visits += ["mia_back_changes", "mia_japanese_changes", "shapes_differ"]
    visits += [f"mia_{of}_{what}" for of in ("japanese", "chinese") for what in ("signed_in", "listed", "shapes", "signed_out")]
    checks = ["first_account", "second_account", "one_file", "file_modes", "screen_image", *visits, "mia_computer_changes", "computer_chosen",
              "screen_anew", "screen_computer", "screen_after_mia", "file_after_visits", "service_anew",
              "file_after_service", "file_wiped", "finished"]
    crit = ("The first account, made as the setup screen makes it, has Swiss French of its own, words and keys, the second has "
            "none. Before any sign-in the first has its file in /run/rouge/keyboard, root's, for anyone to read, and the "
            "second has none. Each signs in with nothing chosen for the computer and again once it is set to German, with no "
            "restart of the account service. LANG is the person's own both times, and for the one who has none the image's "
            "and then the computer's: in the person's service manager, in a program it starts, in the compositor, in a text "
            "sign-in through login's and sshd's PAM stacks, and in no process another; LANGUAGE and LC_ are nowhere, and the "
            "system's own LANG stays the image's. The keymap that the desktop gives a program has the Swiss French layout "
            "both times, and for the other the American and then the German one. The sign-in screen has the image's language, then the "
            "computer's once it is started again, also after the person with her own. In her last session the person with her own took "
            "four more languages and other formats (T172): from her next sign-in LANGUAGE goes up to her first English one, PANGO_LANGUAGE has "
            "them all but the one that the image lacks (the desktop's own pieces, which do not use it, go without), and eight LC_ have the "
            "formats, in each of those places and in a program "
            "that the session's bus starts. There she gives them back, and after the next sign-in none of it is left. The file is the same one after the "
            "sign-outs and after the service's stop and start, and is gone once the account is wiped. Two sessions more, with English "
            "first and then Japanese, or Simplified Chinese, further down the list (T2093): a window of Files on a file whose name "
            "has four Han characters draws its list the same as with that one language alone, and not the same for the two")
    here = os.path.dirname(os.path.abspath(__file__))
    got, ev = {}, []
    # The TEST image has a sign-in screen where this credential asks for it.
    v = vm(overlay("G25"), "G25", extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-smbios",
                                              "type=11,value=io.systemd.credential:rouge.test.greeter=1"])
    try:
        v.start()
        v.login(300)
        v.run("mkdir -p /run/g25 /run/ag", check=True)
        push_file(v, os.path.join(here, "own-language-guest.py"), "/run/g25/own-language-guest.py")
        push_file(v, os.path.join(here, "accounts-guest.py"), "/run/g25/ag.py")
        rc, out = v.run("python3 /run/g25/own-language-guest.py 2>&1", timeout=900)
        # The pictures of Files' window that T2093's checks compare.
        import base64
        for shot in (f"mia_{of}-{how}" for of in ("japanese", "chinese") for how in ("session", "alone")):
            _, png = v.run(f"base64 -w 1000 /run/g25/{shot}.png", timeout=120)
            with contextlib.suppress(ValueError):
                data = base64.b64decode("".join(re.findall(r"^[A-Za-z0-9+/]+={0,2}\r?$", png, re.M)).replace("\r", ""), validate=True)
                if data.startswith(b"\x89PNG"):
                    with open(os.path.join(A.out, f"G25-{shot}.png"), "wb") as f:
                        f.write(data)
        got = {n: ok == "True" for n, ok in re.findall(r"^check ([a-z_]+): (True|False)\b", out.replace("\r", ""), re.M)}
        ev.append(out[-16000:])
        if rc or not all(got.get(c) for c in checks):
            ev.append(v.run("journalctl -b --no-pager -o short-monotonic -u rouge-accounts -u rouge-computer -u 'rouge-session@*' "
                            "-t rouge-compositor | tail -80")[1])
        v.poweroff()
    except (vmtest.Timeout, RuntimeError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
    finally:
        v.stop()
    bad = [c for c in checks if not got.get(c)]
    record("G25", "A person's own language and keyboard reach their session, and the computer's where they have none", crit,
           not bad and set(got) == set(checks), f"not so, or not said: {bad}; not in the list: {sorted(set(got) - set(checks))}\n" + "\n".join(ev))


def kv(out):
    """KEY=VALUE lines of a command's output, as a dict."""
    return dict(l.split("=", 1) for l in out.splitlines() if re.match(r"^[a-z_0-9]+=", l))


def zones_at_top(log):
    """The pieces of the shell that reserve space, from the compositor's
    "a layer surface committed" lines in order: name to True when the usable
    area's top moved down with the piece's zone, so that it lies along the top."""
    at_top, y = {}, 0
    for m in re.finditer(r"shell process `([^`]+)`: a layer surface committed \(.*?exclusive zone Some\((\w+)(?:\((\d+)\))?\)\); "
                         r"usable area -?\d+,(-?\d+) ", log):
        name, kind, size, top = m[1], m[2], int(m[3] or 0), int(m[4])
        if kind == "Exclusive" and size > 0:
            at_top[name] = at_top.get(name, False) or top > y
        y = top
    return at_top


# The bounds of M1, from the measurements in spec 32 section 2.2.2.
M1_PROBE_WORST_MS = 500      # the session's stand-in: worst delay of one 50 ms wake
M1_SHELL_WORST_S = 10        # the root shell on the serial console: worst answer
M1_HOG_END_S = 180           # the hog's scope is ended within this many seconds


def probe_beside(pk, answers):
    """M1's evidence on the probe's worst wake: what it was made of, and, of the
    serial shell's answers (the guest's time at the end, seconds), the nearest."""
    at = float(pk.get("probe_worst_at") or 0)
    if not at or not answers:
        return "the probe's worst wake: not known"
    near, worst = min(answers, key=lambda a: abs(a[0] - at)), max(answers, key=lambda a: a[1])
    return (f"the probe's worst wake (ms; steal, cpu and own: in the wake/in its second): {pk.get('probe_worst_why')}\n"
            f"the serial shell beside it: {near[1]:.2f} s, {abs(near[0] - at):.1f} s from it; "
            f"its own worst {worst[1]:.2f} s, {abs(worst[0] - at):.1f} s from it")


def t_memory():
    """M1: compressed memory and the session's layout under pressure (T085,
    spec 32 section 2), in a 4 GiB machine with no desktop."""
    crit = ("zram0 is the only swap, zstd, the size of memory (at most 16 GiB), zswap off, swappiness 100 "
            "and page-cluster 0; a test user signed in through PAM has session.slice (CPU weight 1000, not "
            "watched by systemd-oomd) and app.slice (watched for memory pressure and swap); a scope in "
            "app.slice that fills memory without end is ended as a whole by systemd-oomd (oomd's journal marks "
            "the scope, the user's manager logs that systemd-oomd killed its processes, result oom-kill) within {M1_HOG_END_S} s, two smaller app scopes and the stand-in in session.slice keep "
            f"running, the stand-in's worst delay stays under {M1_PROBE_WORST_MS} ms and the root shell answers "
            f"every command within {M1_SHELL_WORST_S} s; a fork bomb in an app scope stops at the scope's tasks "
            "limit and the session can still start a process")
    d = overlay("M1")
    ev, ok = [], True
    with vm(d, "M1", memory=4096) as v:
        v.login(300)
        _, z = v.run("/usr/libexec/rouge/test-memory zram")
        zk = kv(z)
        mem, size = int(zk.get("memtotal_mib", 0)), int(zk.get("disksize_mib", 0))
        z_ok = (zk.get("units", "").split() == ["active", "active"]
                and zk.get("swaps", "").startswith("/dev/zram0 partition 100;") and zk["swaps"].count(";") == 1
                and zk.get("algorithm") == "zstd" and abs(size - min(mem, 16384)) <= 1
                and zk.get("zswap") == "N" and zk.get("swappiness") == "100" and zk.get("page_cluster") == "0")
        ev.append(f"-- zram ({'ok' if z_ok else 'NOT OK'})\n{z}")
        ok &= z_ok

        _, s = v.run("/usr/libexec/rouge/test-memory session", timeout=120)
        sk = kv(s)
        watches = [l for l in s.splitlines() if l.startswith("oomd_watches=")]
        s_ok = (sk.get("user_manager") == "active" and sk.get("logind_user_sessions") == "1"
                and "CPUWeight=1000" in s.split("session.slice:")[1].split("\n")[0]
                and any(w.endswith("/app.slice") for w in watches)
                and not any("session.slice" in w for w in watches))
        ev.append(f"-- session ({'ok' if s_ok else 'NOT OK'})\n{s}")
        ok &= s_ok

        # The memory pressure step runs in the background in the guest; the
        # serial shell is asked something every 2 s meanwhile, and timed.
        v.run("(/usr/libexec/rouge/test-memory pressure > /var/tmp/rouge-mtest-pressure.out 2>&1; "
              "echo done > /var/tmp/rouge-mtest-pressure.done) &")
        shell_worst, answers, t0 = 0.0, [], time.time()
        while time.time() - t0 < M1_HOG_END_S + 120:
            t = time.time()
            try:
                _, done = v.run("cat /var/tmp/rouge-mtest-pressure.done 2>/dev/null; cat /proc/loadavg >/dev/null; "
                                "echo at=$EPOCHREALTIME", timeout=60)
            except vmtest.Timeout:
                shell_worst = max(shell_worst, time.time() - t)
                ev.append("the serial shell did not answer within 60 s")
                break
            took = time.time() - t
            shell_worst = max(shell_worst, took)
            answers.append((float(kv(done).get("at") or 0), took))
            if "done" in done:
                break
            time.sleep(2)
        _, p = v.run("cat /var/tmp/rouge-mtest-pressure.out")
        pk = kv(p)
        hog = pk.get("scope_hog", "")
        p_ok = (hog in ("inactive oom-kill", "failed oom-kill")
                and int(pk.get("hog_ended_after_s", 9999)) <= M1_HOG_END_S
                and pk.get("hog_processes_left") == "0"
                and int(pk.get("oomd_marked_lines", 0)) >= 1 and int(pk.get("manager_oomd_lines", 0)) >= 1
                and pk.get("scope_small1", "").startswith("active") and pk.get("scope_small2", "").startswith("active")
                and pk.get("probe_unit", "").startswith("active")
                and float(pk.get("probe_worst_ms", 1e9)) < M1_PROBE_WORST_MS
                and int(pk.get("probe_seconds", 0)) > 20
                and shell_worst < M1_SHELL_WORST_S)
        ev.append(f"-- pressure ({'ok' if p_ok else 'NOT OK'}); serial shell worst answer {shell_worst:.1f} s\n"
                  f"{probe_beside(pk, answers)}\n{p}")
        ok &= p_ok

        _, f = v.run("/usr/libexec/rouge/test-memory forkbomb", timeout=180)
        fk = kv(f)
        f_ok = (fk.get("bomb_tasks_max") not in (None, "infinity")
                and fk.get("service_tasks_max") == fk.get("bomb_tasks_max")
                and 0 < int(fk.get("bomb_tasks_peak", 0)) <= int(fk.get("bomb_tasks_max", 0))
                and fk.get("session_can_start") == "yes"
                and fk.get("bomb_left") == "0"
                and float(fk.get("probe_worst_ms", 1e9)) < M1_PROBE_WORST_MS)
        ev.append(f"-- fork bomb ({'ok' if f_ok else 'NOT OK'})\n{f}")
        ok &= f_ok
        v.run("/usr/libexec/rouge/test-memory cleanup", timeout=60)
        v.poweroff()
    record("M1", "Compressed memory, and the session's layout under memory pressure and a fork bomb", crit, ok,
           "\n".join(ev))


# Every check of os/tests/memory-guard-guest.py: one that was not reached fails.
MG1_CHECKS = """
account signed-in shipped-pausing-files shipped-watches shipped-no-capability shipped-no-socket trigger shipped-says
shipped-freezes-nothing pausing-starts leader-answered root-refused accounts-socket-roots-own healthy-load-not-paused
paused-and-listed frozen-not-ended says-pausing loop-first-in-line manager-answers manager-refuses-a-stop
pushed-out rename-refused others-stay-paused held-ready held-answered enough-at-first enough-in-the-end
password-check still-paused end-gives-memory-back go-on-thaws paused-again killed-then-thawed
stopped-leaves-nothing-frozen paused-before-sign-out sign-out sign-out-told-the-guard nothing-left
""".split()


def t_memory_guard():
    """MG1: the memory guard as shipped and with pausing switched on (T1308,
    spec 32 section 2.2), in a 4 GiB machine with no desktop."""
    crit = ("as shipped, rouge-memory watches with no capability and no socket, writes to the journal when it would "
            "pause apps and freezes nothing; switched on, a program that takes all memory is paused and not ended, "
            "the person's manager answers and refuses to stop it, its memory is pushed out and its group cannot be "
            "renamed, another person's programs do not end the pause, a password is checked in under 5 s, End gives its "
            "memory back, Resume thaws the rest, a load of the machine's memory is not paused, nothing stays frozen "
            "when the service is killed or stopped, and a sign-out while paused ends in under 10 s")
    d = overlay("MG1")
    with vm(d, "MG1", memory=4096) as v:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "memory-guard-guest.py"), "/run/memory-guard-guest.py")
        _, out = v.run("python3 -I /run/memory-guard-guest.py", timeout=900)
        v.poweroff()
    try:
        checks = json.loads(out.strip().splitlines()[-1])
    except (ValueError, IndexError):
        checks = {}
    bad = [c for c in MG1_CHECKS if checks.get(c) is not True] + [c for c, good in checks.items() if not good]
    record("MG1", "The memory guard: apps are paused and the person chooses", crit, not bad,
           f"failed or not reached: {sorted(set(bad))}\n{out}")


def comp_show(mgr, user, args):
    """systemctl show of the unit that runs the compositor in USER's session,
    with ARGS; `mgr` runs a command as that user."""
    return f"systemctl show {args} rouge-session@{user}.service"


def comp_log(uid):
    """The command that reads the compositor's journal lines, this boot."""
    # Its processes are in the login session's scope: read by the name the
    # unit gives its log.
    return f"journalctl -b -t rouge-compositor _UID={uid}"


def game_mode_step(v, step, user, checks, ev):
    """One step of game-mode-guest.py (G31), in t_session's machine."""
    _, o = v.run(f"python3 -I /run/g3/game-mode-guest.py {step} {user} 2>&1 | tail -1", timeout=600)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(f"--- {step}: " + json.dumps(r["seen"], indent=1)[:20000])
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        checks[f"{step}: a result from the guest"] = False
        ev.append(f"--- {step}: no result from the guest:\n{o[-3000:]}")


def g32_portal_connections(v, user, checks, ev):
    """G32: os/tests/portal-connection-guest.py, in G3's machine after G24."""
    t0 = time.time()
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "portal-connection-guest.py"),
              "/run/g3/portal-connection-guest.py")
    _, o = v.run(f"python3 -I /run/g3/portal-connection-guest.py {user} 2>&1 | tail -1", timeout=200)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(f"in {round(time.time() - t0, 1)} s\n" + json.dumps(r["seen"])[:6000])
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        ev.append(f"no result from the guest:\n{o[-3000:]}")


def t_session():
    """G3 and G4 (task T208; spec 34): a signed-in user's graphical session in
    the TEST image, in a VM with a virtio display (software rendering). A
    user is made and signs in through the account service; `rouge-session
    start` starts rouge-session@USER.service, which opens the user's logind
    session (PAM service rouge-signin) and runs ours (rouge/compositor.bst)
    in it as the user by default (T301; anvil only with --compositor anvil, G6). Our test client
    and a Flatpak app (made here, with the Wayland socket and nothing else)
    draw on it, started through the user's own service manager with nothing
    opened or set by hand. The menu bar, a piece of the shell installed by
    kit/launcher.bst, is started by ours (T257 stage 4), and the wallpaper
    ours draws itself is seen on the screen (T810). Then the session is
    stopped and the user signs out; and a second time, sign-out alone ends a
    running session. G4
    records what else the session has (bus, PipeWire, portals), for the
    list of what is missing."""
    import random
    title = ("A signed-in user's graphical session: the compositor runs as the user in its logind session; "
             "a client and a Flatpak app draw in it; stop and sign-out end it")
    crit = ("After `rouge-accounts signin`, `rouge-session start USER`, with no option, succeeds; "
            "rouge-session@USER.service runs ours (/usr/libexec/rouge-compositor, NotifyAccess=main, no "
            "EnvironmentFile, no drop-in of the tool; with `--start open`, so its lock's stage is open, and with that "
            "option taken off it is locked, T1360), no unit of that compositor is in the person's manager, and no "
            "anvil runs; ours says in its journal that it chose pixman itself (the "
            "virtio card's EGL device is a software one) and the tool chose no rendering for it; logind shows the user's "
            "display session on seat0, virtual terminal 8 (the one on screen), type wayland, class user, active, "
            "opened by the PAM service rouge-signin; ours is the session's leader and the unit's main process, in the "
            "session's scope (CPUWeight 1000, OOMPolicy continue), runs with the user's ID (and not as root) and an "
            "OOM score adjustment of 200, its standard input no terminal, no process of the scope holding a capability, with "
            "XDG_SESSION_ID naming that session (the manager's too), holding the screen's DRM device and at least one input device "
            "(given by logind); graphical-session.target is active and the user manager's environment holds "
            "WAYLAND_DISPLAY; seatd is not running. Ours says that READY=1 was sent, and not at the bound of 2 s: the shell's pieces "
            "that show something were in (rouge-power says `shows = no`, T1505). The menu bar's piece (/usr/share/rouge/shell.d/"
            "shell.shell, root's, 644: the desktop's one program, T809) is started by ours as the user, and the screen shows the wallpaper, a "
            "gradient that ours draws itself: no background program runs and the image has none (T810) "
            "(#3d4a5c at the top left, read 48 rows down because the menu bar (T430) covers the screen's top edge; "
            "#8a6a52 at the bottom right, within 14 a channel, read 80 rows up because "
            "on the dev/TEST image the development strip covers the screen's bottom edge; the gradient is #856755 "
            "there). "
            "Our client (shared memory), started as a service of the user's "
            "manager with no Wayland variable given, and a Flatpak app with only the Wayland socket, each fill "
            "90 to 101 % of their 280x176 window in their colour on the screen and report at least 10 frames. "
            "The desktop's portal service (rouge-portal.service) is running with the session, and the Flatpak app reads "
            "through the portal the dark that the person's ~/config/desktop/appearance.json says; the portal's front end has the desktop's name (XDG_CURRENT_DESKTOP) that "
            "the session gives, in its environment and in its own unit (T341). "
            "The larger text of GTK apps (rouge-portal-gtk-style.service, T761) is on: the unit ran `rouge-gtk-style on` and ended, no process "
            "of it is left, $XDG_RUNTIME_DIR/rouge-gtk-style names gtk-3.0 and gtk-4.0, and the account's two gtk.css hold our part between "
            "its marks; with `off` in a drop-in the switch and both files are gone, and on again they are back; a line of the person's own "
            "after our part is there, once, after an `on` and after an `off`. "
            "`rouge-session scale USER 1.5` answers scale 1.5 drawn the exact way, `... shrink` the shrink way, "
            "`... exact` the exact way again (T352), and `... 1.5x` prints the usage and exits 2, as "
            "`rouge-session scale --help` does. "
            "`rouge-session stop` first has the apps end, one that runs as a service and one in a scope of its own, each by a stop "
            "of its unit and without an error (T2231); it ends the compositor and the logind session and returns to virtual terminal 1, and "
            "leaves the session's unit inactive with result success and no Wayland socket or lock in the runtime "
            "folder, no menu bar process and nothing in any session's cgroup of the user; "
            "then `rouge-accounts signout` exits 0 and the folder is unmounted. Signed in again with a session "
            "running, `rouge-accounts signout` alone exits 0 and leaves no process of the user, no session and the "
            "folder unmounted, the session's unit not started again; and so it does, in under 15 s, when the "
            "compositor of a third session is stopped by SIGSTOP (T1317)")
    title5 = "The compositor's crash: restarted in the same session up to the start limit, then the session ends"
    crit5 = ("Ours killed (SIGKILL) is started again by rouge-session@USER.service (NRestarts 1) in a new logind "
             "session, which is the person's display session and active, ours its leader, XDG_SESSION_ID naming it "
             "(in the manager too), holding the DRM device and an input device again; a service of the person that "
             "is not part of the session's target runs on (same process); the unit that brings terminal 1 forward "
             "does not run; graphical-session.target is active again and a unit PartOf= and "
             "WantedBy= it was stopped and started (new process, 'Stopped' in the journal); our client draws again "
             "(its colour on 90 to 101 % of its window, 10 frames or more). (d) Sampled in the VM across the kill, "
             "graphical-session.target is never active while the compositor is activating, failed or inactive "
             "(only while it is ready, running its ExecStartPost, or deactivating before its ExecStopPost), and is seen down while it "
             "restarts. (e) After the restart the runtime folder holds one Wayland socket and its lock, the one the "
             "manager's WAYLAND_DISPLAY names (the dead one removed or taken back). (g) A client connected at the "
             "kill (running for 60 s) has exited by the time the compositor is ready again: nothing is promised "
             "to clients across a restart. (h) The menu bar, a piece of the shell and ours' child, is one process "
             "before the kill and one again after it, a new one, the new compositor's child. In a new session, the "
             "third death within "
             "120 seconds (StartLimitBurst=3 counts the first start) leaves the unit failed, the session unit ended, no "
             "display session for the user, the screen on virtual terminal 1, no Wayland socket, no menu bar process "
             "and nothing in any session's cgroup of the user, and sign-out exits 0 "
             "and unmounts. (f) Ours failing before ready on its first start (given a DRM device that does not "
             "exist): `rouge-session start` fails, the compositor ran three times, the unit is then failed, no display "
             "session is left, the screen is on virtual terminal 1, and sign-out exits 0. (i) A restart that leaves "
             "the person with no login session for 13 s keeps the person's service manager (same process) and the "
             "service of (a). (j) The permission file written before the session's start is read by the "
             "compositor as the credential `permit` and is gone from the disk; the compositor started after the kill "
             "reads `none`, as does a session started with no file; a start that failed before ready leaves no file. (k) Three starts that hang, each ended by "
             "a stop command of 8 s more, still leave the unit failed with three runs and terminal 1 in front "
             "(T1317)")
    user = "s1"
    pw = f"s1-{random.getrandbits(32):08x}"
    ours = "/usr/libexec/rouge-compositor"
    # The lock's stage, asked on the compositor's control socket.
    lock_stage = """python3 -I -c 'import glob, json, socket, sys
s = socket.socket(socket.AF_UNIX)
s.settimeout(10)
s.connect(glob.glob(sys.argv[1] + "/wayland-*.control")[0])
s.sendall(json.dumps({"cmd": "lock_state"}).encode() + bytes([10]))
a = s.makefile().readline().strip()
try:
    print(json.loads(a)["lock"]["stage"])
except (ValueError, KeyError, TypeError):
    print("an answer of another form:", a[:300])'"""
    size = (280, 176)
    colours = {"client": "e01b24", "flatpak": "2ec27e", "restarted": "1c71d8"}
    bar_app = "/usr/lib/rouge/apps/shell"  # the desktop's one program, the menu bar its first part (T809)
    bar_cmd = f"kit-react.mjs start --app {bar_app} "
    qsock = os.path.join(tempfile.mkdtemp(prefix="g3-"), "qmp.sock")
    d = overlay("G3")
    v = vm(d, "G3", extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800",
                                "-qmp", f"unix:{qsock},server=on,wait=off"])
    title32 = "What the portal's front end set for a connection that it made for an app stands"
    crit32 = ("os/tests/portal-connection-guest.py, as root beside the person's sound servers (task T2057). WirePlumber runs "
              "with the rule of os/files/sound/50-rouge-portal.conf, whose two files are root's. Two connections with the front "
              "end's words and rights, one for a picture and one for the cameras, stood in for, as the image's front end offers "
              "neither yet: the first knows of the made-up source that it was given and of what it needs to read it, the second "
              "of no source. Both lists are the same with a second source, and after the session manager was started again. The "
              "person's yes to the cameras for this app gives the camera to the second connection and nothing to the first; "
              "their no takes it back. Then the sound servers run as the image has them")
    ev32, checks32 = [], {}
    title24 = "An app gets from the sound server what it needs to play and to record"
    crit24 = ("From inside a Flatpak app with the sound permission alone (com.rougeos.test.Sound): the server answers; "
              "a silent stream plays; a recording from a null source that the test makes gets its bytes; there is no "
              "/dev/snd, which the machine itself has; loading a module is refused, to the app and to a program of the "
              "person's outside it. The machine's beeper is not a sound card, though the kernel has the driver for it.")
    ev, checks = [], {}
    ev5, rchecks = [], {}
    ev24, checks24 = [], {}
    title31 = "Game mode: a game in front gets the processor first, and everything is given back"
    crit31 = ("os/tests/game-mode-guest.py, as root with the person's session up (tasks T1955, spec 34). A game is a "
              "sleeping process in a scope of app.slice. `systemctl --user start rouge-game@UNIT.service` gives its unit "
              "CPUWeight 900, makes background.slice idle and takes logind's idle lock (cpu.weight, cpu.idle and "
              "systemd-inhibit's list read); a second game's mode ends the first. Given back (no weight of 900, "
              "background.slice at its own file's 30 and not idle, no lock, no unit) when the unit is stopped, when the "
              "whole unit or its program is killed, when the game ends, and when the compositor is killed. A unit that "
              "is not an app's, and an app that does not run, are refused and nothing is set. `rouge-update --auto` "
              "beside a game is put off and writes since when; with that moved 25 hours back it goes on to prepare "
              "(run without a network: it says it cannot reach the update)")
    ev31, checks31 = [], {}
    lost = False  # a fact was not read: the test ends there
    uid = mgr = U = ""

    def rcrun(cmd, timeout=300, lines=8):
        """A command's own exit status, and the end of its output."""
        _, out = v.run(f"{{ {cmd} ; }} > /run/g3/out 2>&1; echo rc=$?; cut -c1-300 /run/g3/out | tail -{lines}",
                       timeout=timeout)
        m = re.search(r"^rc=(\d+)$", out, re.M)
        return (int(m.group(1)) if m else -1), out

    def facts(cmd, timeout=60, maybe=()):
        """The lines name=value a command prints; `maybe`: printed only sometimes."""
        rc, out = v.run(cmd, timeout=timeout)
        return rc, out, vmtest.Facts(out, maybe)

    def snap():
        """The session's state, the compositor's and the helper's, in one call."""
        _, _, f = facts(
            f"sid=$(loginctl show-user {uid} -p Display --value 2>/dev/null); echo sid=$sid; "
            f"[ -n \"$sid\" ] && loginctl show-session \"$sid\" -p Active -p State; "
            f"echo leader=$([ -n \"$sid\" ] && loginctl show-session \"$sid\" -p Leader --value); "
            f"echo manager_session=$({mgr} systemctl --user show-environment 2>/dev/null | sed -n 's/^XDG_SESSION_ID=//p'); "
            f"echo manager_pid=$(systemctl show -P MainPID user@{uid}.service); "
            f"echo canary=$({mgr} systemctl --user show -P MainPID g5-canary.service 2>/dev/null); "
            f"echo front_runs=$(journalctl -b -u rouge-screen@{user}.service -u rouge-screen-ended.service -o cat --no-pager | grep -c '^Finished'); "
            f"echo permit_file=$([ -e /run/rouge-session/{user}.permit ] && echo yes || echo no); "
            f"echo unit=$(systemctl is-active rouge-session@{user}.service); "
            f"pid=$(pgrep -u {uid} -f '^{ours}' | head -1); echo comp_pid=$pid; "
            f"echo comp_session=$([ -n \"$pid\" ] && tr '\\0' '\\n' < /proc/$pid/environ | sed -n 's/^XDG_SESSION_ID=//p'); "
            f"echo comp_drm=$([ -n \"$pid\" ] && ls -l /proc/$pid/fd | grep -c ' /dev/dri/card'); "
            f"echo comp_input=$([ -n \"$pid\" ] && ls -l /proc/$pid/fd | grep -c ' /dev/input/event'); "
            f"echo comp_permit=$([ -n \"$pid\" ] && cat /proc/$pid/root$(tr '\\0' '\\n' < /proc/$pid/environ | "
            f"sed -n 's/^CREDENTIALS_DIRECTORY=//p')/permit 2>&1 | head -c 80); "
            f"echo clients=$(pgrep -u {uid} -f '^/usr/libexec/rouge-test/graphics/rouge-gfx-client shm' | wc -l); "
            f"echo compositor=$({comp_show(mgr, user, '-P ActiveState -P SubState')} 2>/dev/null | tr '\\n' ' ' | sed 's/ $//'); "
            f"echo restarts=$({comp_show(mgr, user, '-P NRestarts')} 2>/dev/null); "
            f"echo target=$({mgr} systemctl --user is-active graphical-session.target 2>/dev/null); "
            f"echo helper=$({mgr} systemctl --user is-active g3-helper.service 2>/dev/null); "
            f"echo helper_pid=$({mgr} systemctl --user show -P MainPID g3-helper.service 2>/dev/null); "
            f"echo sockets=$(ls /run/user/{uid} 2>/dev/null | grep '^wayland-' | tr '\\n' ' '); "
            f"echo manager_wayland=$({mgr} systemctl --user show-environment 2>/dev/null | sed -n 's/^WAYLAND_DISPLAY=//p'); "
            f"echo vt=$(cat /sys/class/tty/tty0/active); "
            # The menu bar, a piece of the shell (T257 stage 4, T430): a child of
            # ours, so in its unit's cgroup; how many, and whose child.
            f"barp=$(pgrep -u {uid} -f '{bar_cmd}'); echo bar=$(echo $barp | wc -w); echo bar_pids=$(echo $barp); "
            f"echo bar_parents=$(for p in $barp; do awk '/^PPid:/ {{print $2}}' /proc/$p/status; done | tr '\\n' ' '); "
            f"echo cg_procs=$(cat /sys/fs/cgroup/user.slice/user-{uid}.slice/session-*.scope/cgroup.procs 2>/dev/null | wc -l)",
            maybe=("Active", "State"))  # there is a session to show
        return f

    def draw(name, cmd, into=None, evs=None):
        """Run a drawing command as the user (in the background), read the
        screen while it draws, then its result line."""
        log = f"/run/g3/{name}.log"
        v.run(f"( {cmd} > {log} 2>&1 & )")
        end = time.time() + 120
        while time.time() < end:
            _, n = v.run(f"grep -c ' fps ' {log}; grep -c -E '^result mode=|: error:' {log}")
            n = [int(x) for x in n.split() if x.isdigit()] + [0, 0]
            if n[0] >= 2 or n[1] > 0:
                break
            time.sleep(1)
        _, _, px = screendump(qsock, f"G3-{name}")
        end = time.time() + 90
        while time.time() < end:
            if v.run(f"grep -q -E '^result mode=|: error:' {log}")[0] == 0:
                break
            time.sleep(1)
        _, out = v.run(f"grep -v ' fps ' {log} | cut -c1-300 | tail -20; grep ' fps ' {log} | tail -1")
        n = px.count(bytes.fromhex(colours[name]))
        exp = size[0] * size[1]
        m = re.search(r"result mode=\S+ frames=(\d+)", out)
        frames = int(m.group(1)) if m else 0
        (checks if into is None else into)[f"{name} draws"] = 0.9 * exp <= n <= 1.01 * exp and frames >= 10
        (ev if evs is None else evs).append(f"--- {name}: {n} pixels of #{colours[name]} for {exp} ({n / exp:.3f}); {frames} frames\n{out}")

    try:
        v.start()
        v.login(300)
        if v.run("command -v rouge-session")[0] != 0:
            v.poweroff()
            record("G3", title, crit, "recorded", "this image has no rouge-session (accounts variant without our service)")
            return
        v.run("mkdir -p /run/g3 && chmod 755 /run/g3", check=True)
        rc1, out1 = rcrun(f"NEWPASSWORD='{pw}' rouge-accounts create {user} --size 1G", lines=3)
        rc2, out2 = rcrun(f"PASSWORD='{pw}' rouge-accounts signin {user}", lines=3)
        rc3, _ = v.run(f"mountpoint -q /home/{user}")
        checks["created and signed in"] = rc1 == 0 and rc2 == 0 and rc3 == 0
        ev.append(f"--- create (rc {rc1})\n{out1}\n--- sign-in (rc {rc2})\n{out2}")
        _, ids = v.run(f"id -u {user}; id -g {user}")
        uid, gid = ids.split()[:2]
        mgr = (f"setpriv --reuid={uid} --regid={gid} --init-groups -- env -i PATH=/usr/bin:/bin HOME=/home/{user} "
               f"XDG_RUNTIME_DIR=/run/user/{uid} DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{uid}/bus")
        # A service of the user's manager: the environment a session gives.
        U = f"{mgr} systemd-run --user --wait --pipe --quiet --collect --"

        # The Flatpak app, installed before the session exists.
        v.run(f"systemctl start user@{uid}.service")
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "flatpak-repo.sh"), "/run/g3/flatpak-repo.sh")
        rc0, out = rcrun("bash /run/g3/flatpak-repo.sh /run/g3/repo-dir wayland", lines=5)
        rc, out2 = rcrun(f"{U} sh -c 'flatpak remote-add --user --gpg-import=/run/g3/repo-dir/key.gpg rouge-test "
                         f"file:///run/g3/repo-dir/repo && flatpak install --user -y --noninteractive rouge-test "
                         f"com.rougeos.test.Wayland'", timeout=900, lines=5)
        checks["Flatpak app installed"] = rc0 == 0 and rc == 0
        ev.append(f"--- test repository and install (rc {rc})\n{out}\n{out2}")
        _, before = v.run(f"ls /run/user/{uid} | grep -c '^wayland-'; {mgr} systemctl --user show-environment | grep -c WAYLAND_DISPLAY")
        ev.append(f"--- before the session: Wayland sockets, WAYLAND_DISPLAY in the manager: {before.split()}")
        # The sound servers wait for the session (T1570): this account's manager
        # runs with none, which is when rtkit refuses them, for good.
        servers = f"{mgr} systemctl --user is-active pipewire.service pipewire-pulse.service | tr '\\n' ' '"
        _, early = v.run(servers)
        checks["the sound servers are not started before a session"] = early.split() == ["inactive", "inactive"]
        ev.append(f"--- pipewire, pipewire-pulse before the session: {early.split()}")

        # Without the play set's two windows (kit/play.bst): the clients below
        # are started by nobody's press, and beside a window that has the
        # keyboard such a one opens under it (T511), its pixels covered. The
        # same when the session's target starts again after a crash (G5).
        v.run("mkdir -p /run/systemd/user && ln -sfn /dev/null /run/systemd/user/rouge-dev-apps.service && "
              f"{mgr} systemctl --user daemon-reload", check=True)
        # A permission to open (G5 (j)): root's, as the sign-in screen's helper
        # will write it (T1306).
        v.run(f"mkdir -p /run/rouge-session && chmod 755 /run/rouge-session && "
              f"(umask 077; echo g5 > /run/rouge-session/{user}.permit)", check=True)
        # No option: ours, which chooses its renderer itself (T301).
        rc, out = rcrun(f"rouge-session start {user}", timeout=150, lines=40)
        checks["session starts"] = rc == 0
        ev.append(f"--- rouge-session start (rc {rc})\n{out}")
        _, _, o = facts(
            f"echo program=$({comp_show(mgr, user, '-P ExecStart')} 2>/dev/null | sed -n 's/.*path=\\([^ ;]*\\).*/\\1/p' | head -1); "
            f"echo notify=$({comp_show(mgr, user, '-P NotifyAccess')} 2>/dev/null); "
            f"echo envfiles=$({comp_show(mgr, user, '-P EnvironmentFiles')} 2>/dev/null); "
            f"echo dropins=$({comp_show(mgr, user, '-P DropInPaths')} 2>/dev/null); "
            f"echo own_unit=$({mgr} systemctl --user list-unit-files --no-legend 'rouge-compositor*' 2>/dev/null | wc -l); "
            f"echo pixman=$(journalctl -b _UID={uid} -o cat --no-pager | grep -c 'EGL device is a software one: drawing with pixman')")
        checks["ours by default, run by the session's unit"] = (
            o.get("program") == ours and o.get("notify") == "main"
            # One file of variables, root's: the session's terminal (T1980).
            and o.get("envfiles") == f"/run/rouge-session/{user}.tty (ignore_errors=yes)"
            and "50-rouge-session" not in o.get("dropins", "") and o.get("own_unit") == "0")
        checks["ours chose software rendering itself"] = (
            int(o.get("pixman") or 0) >= 1 and "software rendering" not in out and "hardware rendering" not in out)
        ev.append(f"--- the unit and the renderer\n{o}")
        rc, out, f = facts(
            f"sid=$(loginctl show-user {uid} -p Display --value); echo sid=$sid; "
            f"loginctl show-session \"$sid\" -p Name -p Service -p Type -p Class -p Seat -p TTY -p VTNr -p Remote "
            f"-p Active -p State -p Leader; "
            f"echo leader_cgroup=$(cut -d: -f3- /proc/$(loginctl show-session \"$sid\" -p Leader --value)/cgroup); "
            f"pid=$(pgrep -u {uid} -f '^{ours}' | head -1); echo comp_pid=$pid; "
            f"[ -n \"$pid\" ] && {{ echo comp_uids=$(awk '/^Uid:/ {{print $2\"/\"$3}}' /proc/$pid/status); "
            f"echo comp_cgroup=$(cut -d: -f3- /proc/$pid/cgroup); "
            f"echo comp_session=$(tr '\\0' '\\n' < /proc/$pid/environ | sed -n 's/^XDG_SESSION_ID=//p'); "
            f"echo comp_drm=$(ls -l /proc/$pid/fd | grep -c ' /dev/dri/card'); "
            f"echo comp_input=$(ls -l /proc/$pid/fd | grep -c ' /dev/input/event'); "
            f"echo comp_stdin=$(readlink /proc/$pid/fd/0); echo comp_oom=$(cat /proc/$pid/oom_score_adj); }}; "
            # The compositor's and every process of its session's scope.
            f"echo caps=$(for p in $(cat /sys/fs/cgroup/user.slice/user-{uid}.slice/session-$sid.scope/cgroup.procs); do "
            f"sed -n 's/^Cap\\(Prm\\|Eff\\|Amb\\):[[:space:]]*//p' /proc/$p/status; done | sort -u | tr '\\n' ' '); "
            f"echo main=$({comp_show(mgr, user, '-P MainPID')}); "
            f"echo scope_oom=$(systemctl show -P OOMPolicy session-$sid.scope); "
            f"echo scope_weight=$(cat /sys/fs/cgroup/user.slice/user-{uid}.slice/session-$sid.scope/cpu.weight); "
            f"echo manager_session=$({mgr} systemctl --user show-environment | sed -n 's/^XDG_SESSION_ID=//p'); "
            f"echo comp_count=$(pgrep -f '^{ours}' | wc -l); echo root_comp=$(pgrep -u 0 -f '^{ours}' | wc -l); "
            f"echo anvil=$(pgrep -x anvil | wc -l); "
            f"echo vt=$(cat /sys/class/tty/tty0/active); echo seatd=$(systemctl is-active seatd.service); "
            f"echo target=$({mgr} systemctl --user is-active graphical-session.target); "
            f"echo compositor=$({comp_show(mgr, user, '-P ActiveState')}); "
            f"echo manager_wayland=$({mgr} systemctl --user show-environment | sed -n 's/^WAYLAND_DISPLAY=//p'); "
            f"echo sockets=$(ls /run/user/{uid} | grep '^wayland-' | tr '\\n' ' ')",
            # These need a session to show, or a compositor that runs.
            maybe=("Name", "Service", "Type", "Class", "Seat", "TTY", "VTNr", "Remote", "Active", "State", "Leader",
                   "comp_uids", "comp_cgroup", "comp_session", "comp_drm", "comp_input", "comp_stdin", "comp_oom"))
        sid = f.get("sid", "")
        checks["logind session"] = (bool(sid) and f.get("Name") == user and f.get("Service") == "rouge-signin"
                                    and f.get("Type") == "wayland" and f.get("Class") == "user"
                                    and f.get("Seat") == "seat0" and f.get("VTNr") == "8"
                                    and f.get("Remote") == "no" and f.get("Active") == "yes" and f.get("vt") == "tty8"
                                    and f.get("Leader") == f.get("comp_pid") == f.get("main") != ""
                                    and f.get("leader_cgroup") == f"/user.slice/user-{uid}.slice/session-{sid}.scope")
        checks["ours as the user"] = (f.get("comp_uids") == f"{uid}/{uid}" and f.get("root_comp") == "0"
                                      and f.get("comp_count") == "1" and f.get("anvil") == "0" and
                                      f.get("comp_cgroup") == f"/user.slice/user-{uid}.slice/session-{sid}.scope")
        checks["a part of the desktop killed for lack of memory does not end the session (OOMPolicy)"] = f.get("scope_oom") == "continue"
        checks["no capability in the session's scope"] = f.get("caps", "").split() == ["0000000000000000"]
        checks["the weight of the session's scope, the OOM score, no terminal as input"] = (
            f.get("scope_weight") == "1000" and f.get("comp_oom") == "200" and f.get("comp_stdin") == "/dev/null"
            and f.get("manager_session") == sid)
        checks["ours on the session's seat"] = (f.get("comp_session") == sid and int(f.get("comp_drm") or 0) >= 1
                                                and int(f.get("comp_input") or 0) >= 1 and f.get("seatd") != "active")
        checks["session target and socket"] = (f.get("target") == "active" and f.get("compositor") == "active"
                                                and bool(f.get("manager_wayland"))
                                                and f.get("manager_wayland", "-") in f.get("sockets", ""))
        ev.append(f"--- the session (rc {rc})\n{out}")
        # The threads that move sound are real time (T1570): after the sign-in,
        # and again once a sound tool has started the servers by their sockets.
        threads = (f"for p in $(pgrep -u {uid} -x 'pipewire|pipewire-pulse|wireplumber'); do for t in /proc/$p/task/*; do "
                   "case $(cat $t/comm) in data-loop*) echo \"thread $(cat /proc/$p/comm) "
                   "$(chrt -p ${t##*/} | sed -n 's/.*scheduling policy: //p')\";; esac; done; done")

        def sound_is_real_time():
            end = time.time() + 30
            while True:
                _, o = v.run(threads, timeout=60)
                found = [l.split()[1:] for l in o.splitlines() if l.startswith("thread ")]
                # Four threads: WirePlumber has two.
                ok = ({f[0] for f in found} == {"pipewire", "pipewire-pulse", "wireplumber"}
                      and len(found) >= 4 and all(f[1].startswith("SCHED_RR") for f in found))
                if ok:
                    return ok, o
                if time.time() > end:
                    # With systemd's own lines: a killed rtkit is one of them.
                    return ok, o + v.run("journalctl -u rtkit-daemon -b -o cat --no-pager | tail -20", timeout=60)[1]
                time.sleep(1)

        ok_rt, o = sound_is_real_time()
        checks["the threads that move sound are real time after the sign-in"] = ok_rt
        ev.append(f"--- the sound servers' data threads\n{o}")
        v.run(f"{mgr} systemctl --user stop pipewire.service pipewire-pulse.service wireplumber.service", timeout=60)
        rc, o = rcrun(f"{U} sh -c 'pactl info | head -3'", timeout=60, lines=3)
        ok_rt, o2 = sound_is_real_time()
        checks["a sound tool starts the stopped servers, real time again"] = rc == 0 and ok_rt
        ev.append(f"--- after a stop, by a sound tool (rc {rc})\n{o}\n{o2}")
        # Again and again within rtkit's 20 s: with its own limit of 25
        # requests the third start of the servers ran without real time
        # (T1717; 8 requests a start). reset-failed: systemd allows a unit 5
        # starts in 10 s, which is not what is tested here.
        # WirePlumber's own log of its two module-rt, one for each context:
        # each says that the portal is off (T1810). A WirePlumber that no
        # longer reads our line shows here, not by a thread now and then.
        v.run(f"{mgr} systemctl --user set-environment WIREPLUMBER_DEBUG=2,mod.rt:5", timeout=60)
        rounds = []
        for _ in range(4):
            v.run(f"{mgr} sh -c 'systemctl --user stop pipewire.service pipewire-pulse.service wireplumber.service; "
                  "systemctl --user reset-failed pipewire.service pipewire-pulse.service wireplumber.service'", timeout=60)
            rc, o = rcrun(f"{U} sh -c 'pactl info | head -3'", timeout=60, lines=3)
            ok_rt, o2 = sound_is_real_time()
            rounds.append(rc == 0 and ok_rt)
            if not rounds[-1]:
                ev.append(f"--- round {len(rounds)} (rc {rc})\n{o}\n{o2}")
                break
        checks["the sound servers restarted again and again, real time each time"] = all(rounds)
        _, o = v.run(f"sleep 1; journalctl _PID=$({mgr} systemctl --user show -P MainPID wireplumber.service) "
                     "-o cat --no-pager | grep -c 'Portal Realtime disabled'", timeout=60)
        v.run(f"{mgr} systemctl --user unset-environment WIREPLUMBER_DEBUG", timeout=60)
        checks["WirePlumber's two modules ask the priority service themselves"] = "2" in o.split()
        ev.append(f"--- WirePlumber's modules with the portal off\n{o}")
        # rtkit under its own RLIMIT_RTTIME is killed after some thousands of
        # requests, and the requests then waiting are lost without a word
        # (T1717): too many for a test to make, so the limit itself is judged.
        _, own = v.run("grep 'Max realtime timeout' /proc/$(pidof rtkit-daemon)/limits", timeout=60)
        checks["rtkit is under no real-time limit of its own"] = own.split()[3:5] == ["unlimited", "unlimited"]
        ev.append(f"--- rtkit's own limit\n{own}")
        ev.append(f"--- restarts in a row: {rounds}")
        # G24: what an app gets from the sound server. The device folder is made
        # by the sequencer's module, so the machine needs no sound card.
        rc, o = rcrun(f"{U} sh -c 'flatpak install --user -y --noninteractive rouge-test com.rougeos.test.Sound'",
                      timeout=600, lines=3)
        checks24["the test app installed"] = rc == 0
        ev24.append(f"--- install (rc {rc})\n{o}")
        _, o = v.run("modprobe snd-seq; ls /dev/snd", timeout=60)
        checks24["the machine has a device folder"] = "seq" in o.split()
        ev24.append(f"--- /dev/snd of the machine\n{o}")
        rc, o = rcrun(f"{mgr} pw-cli create-node adapter '{{ factory.name=support.null-audio-sink node.name=g24-null "
                      "media.class=Audio/Source/Virtual audio.position=[FL FR] object.linger=true }' && "
                      f"sleep 1 && {mgr} pactl list short sources", timeout=60)
        checks24["the null source is there"] = rc == 0 and "g24-null" in o
        ev24.append(f"--- the sources (rc {rc})\n{o}")
        # The machine has a beeper and the kernel a driver that makes a sound
        # card of it (T1828).
        _, o = v.run("ls -d /sys/devices/platform/pcspkr; grep -c '/snd-pcsp' /usr/lib/modules/$(uname -r)/modules.dep; "
                     "ls -d /sys/module/snd_pcsp", timeout=60)
        checks24["the beeper is no sound output"] = (
            "/sys/devices/platform/pcspkr\n1\n" in o.replace("\r", "") and "\n/sys/module/snd_pcsp" not in o.replace("\r", ""))
        ev24.append(f"--- the beeper\n{o}")
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "sound-guest.sh"), "/run/g3/sound-guest.sh")
        rc, o = rcrun(f"timeout 60 {U} sh -c 'flatpak run --command=bash com.rougeos.test.Sound -s "
                      "< /run/g3/sound-guest.sh'", timeout=90, lines=12)
        got = dict(l.split("=", 1) for l in o.splitlines() if "=" in l and not l.startswith("rc="))
        ev24.append(f"--- inside the app (rc {rc})\n{o}")
        checks24["the server answers the app"] = got.get("info") == "0"
        checks24["the app plays"] = got.get("play") == "0"
        checks24["the app records"] = got.get("recorded", "").strip() == "19200"
        checks24["the app has no device folder"] = got.get("devices") == "no"
        checks24["the app is refused a module"] = got.get("load", "0") != "0" and "denied" in got.get("answer", "").lower()
        rc, o = rcrun(f"{mgr} pactl load-module module-null-sink sink_name=g24-host; echo load=$?; "
                      f"{mgr} pactl list short sinks", timeout=60)
        checks24["a program outside the app is refused one too"] = (
            "load=1" in o and "denied" in o.lower() and "g24-host" not in o and "g24-asked" not in o)
        ev24.append(f"--- outside the app\n{o}")
        # G32, beside the same sound servers.
        g32_portal_connections(v, user, checks32, ev32)
        # READY=1 is sent once the shell's pieces that show something are in
        # (T1505); at the bound of 2 s it is a fault.
        _, ready = v.run(f"{comp_log(uid)} --no-pager -o cat | grep -a 'session: READY=1' | cut -c1-300 | head -5",
                         timeout=60)
        checks["the session is ready once its shell is in, not at the bound"] = (
            "READY=1 sent" in ready and "at the bound" not in ready and "(the bound)" not in ready)
        ev.append(f"--- what the compositor says of its READY=1\n{ready}")
        _, stage = v.run(f"{lock_stage} /run/user/{uid}; tr '\\0' ' ' < /proc/$(pgrep -u {uid} -f '^{ours}')/cmdline", timeout=60)
        checks["the test image's session starts open, by its option"] = (
            stage.split()[:1] == ["open"] and "--start open" in stage)
        ev.append(f"--- the lock's stage and the compositor's command line\n{stage}")
        _, alog = v.run(f"{comp_log(uid)} --no-pager -o cat | "
                        f"grep -aiE 'seat|logind|session|primary gpu|GL Renderer|pixman|EGL|renderer|listening|ERROR|panicked' | "
                        f"cut -c1-240 | head -25", timeout=60)
        ev.append(f"--- the compositor's journal (seat, renderer, errors)\n{alog}")

        # A piece of the shell (T257 stage 4) from /usr/share/rouge/shell.d,
        # started by ours: the menu bar. And the wallpaper, which ours draws
        # itself (T810, desktop/compositor/src/wallpaper.rs: #3d4a5c at the
        # top left to #8a6a52 at the bottom right) under everything: no
        # program for it runs or is installed.
        end, piece = time.time() + 90, {}
        while time.time() < end:
            _, _, piece = facts(
                f"echo piece=$(stat -c %U:%a /usr/share/rouge/shell.d/shell.shell 2>/dev/null); "
                f"echo background=$(ls -d /usr/share/rouge/shell.d/background.shell /usr/lib/rouge/apps/background 2>/dev/null | wc -l); "
                f"echo background_runs=$(pgrep -u {uid} -f 'kit-react.mjs start --app /usr/lib/rouge/apps/background ' | wc -l); "
                f"pid=$(pgrep -u {uid} -f '{bar_cmd}' | head -1); echo bar_pid=$pid; "
                f"[ -n \"$pid\" ] && echo bar_ppid_is_ours=$([ \"$(awk '/^PPid:/ {{print $2}}' /proc/$pid/status)\" = "
                f"\"$(pgrep -u {uid} -f '^{ours}' | head -1)\" ] && echo yes || echo no); "
                f"echo bar_log=\"$(journalctl -b _UID={uid} --no-pager -o cat 2>/dev/null | grep -F -e 'shell process `shell`' | tail -3 | cut -c1-200 | tr '\\n' '|')\"",
                maybe=("bar_ppid_is_ours",))  # needs a menu bar that runs
            if piece.get("bar_pid") and piece.get("bar_ppid_is_ours"):
                break
            time.sleep(2)
        time.sleep(5)
        bw, bh, bpx = screendump(qsock, "G3-background")

        def at(x, y):
            i = (y * bw + x) * 3
            return tuple(bpx[i:i + 3])

        def near(c, want, tol=14):
            return all(abs(a - b) <= tol for a, b in zip(c, want))
        # The bottom right is read 80 rows up: on the dev/TEST image the
        # development strip (kit/play.bst, T299) covers the screen's bottom
        # edge. The gradient there is #856755, within 14 of its corner's.
        # The top left is read 48 rows down: the menu bar (kit/launcher.bst,
        # T430) covers the screen's top edge.
        tl, br = at(4, 48), at(bw - 5, bh - 80)
        checks["the menu bar, a piece of the shell, started by ours"] = (
            piece.get("piece") == "root:644" and bool(piece.get("bar_pid")) and piece.get("bar_ppid_is_ours") == "yes")
        checks["the wallpaper, drawn by ours with no program"] = (
            piece.get("background") == "0" and piece.get("background_runs") == "0"
            and near(tl, (0x3d, 0x4a, 0x5c)) and near(br, (0x8a, 0x6a, 0x52)))
        ev.append(f"--- the wallpaper: top left (48 rows down) {bytes(tl).hex()}, bottom right (80 rows up) {bytes(br).hex()} "
                  f"(want 3d4a5c and 8a6a52, within 14 a channel); picture G3-background.png\n{piece}")
        # The threads that make a frame ask for short turns, so that they run
        # at once when they wake on a busy computer (D419; T1577, T1578): the
        # compositor's first thread, and of an app its first (it draws) and the
        # one that runs its JavaScript. No other thread does.
        _, turns = v.run(f"for w in \"ours $(pgrep -u {uid} -f '^{ours}' | head -1)\" \"bar {piece.get('bar_pid') or 0}\"; do "
                         "set -- $w; for t in /proc/$2/task/*; do echo \"turn $1 $2 ${t##*/} "
                         "$(chrt -p ${t##*/} | sed -n 's/.*runtime parameter: //p') $(cat $t/comm)\"; done; done", timeout=60)
        rows = [l.split()[1:] for l in turns.splitlines() if l.startswith("turn ") and len(l.split()) >= 5]
        short = {who: [tid == pid for w, pid, tid, ns, *_ in rows if w == who and ns == want]
                 for who, want in (("ours", "300000"), ("bar", "500000"))}
        checks["the threads that make a frame have their short turns, and no other"] = (
            short["ours"] == [True] and sorted(short["bar"]) == [False, True])
        ev.append(f"--- each thread's turn in nanoseconds: who, process, thread, turn, name\n{turns}")

        if checks["session starts"]:
            _, _, px = screendump(qsock, "G3-session")
            draw("client", f"{U} /usr/libexec/rouge-test/graphics/rouge-gfx-client shm --color {colours['client']} "
                           f"--size {size[0]}x{size[1]} --seconds 8")
            _, inside = v.run(f"{U} flatpak run --command=bash com.rougeos.test.Wayland -c "
                              f"'echo WAYLAND_DISPLAY=$WAYLAND_DISPLAY; echo $XDG_RUNTIME_DIR/*' 2>&1 | head -12", timeout=180)
            ev.append(f"--- inside the sandbox\n{inside}")
            draw("flatpak", f"{U} flatpak run com.rougeos.test.Wayland shm --color {colours['flatpak']} "
                            f"--size {size[0]}x{size[1]} --seconds 8")
            # The desktop's portal service (T341) in a real session, with
            # nothing set by hand: started with it, and asked by the app.
            # What it does with a damaged file, or gone, is accounts' F15.
            v.run(f"{U} sh -c 'printf \"{{\\\"colorScheme\\\":\\\"dark\\\"}}\" > ~/config/desktop/.new && "
                  "mv ~/config/desktop/.new ~/config/desktop/appearance.json'")
            time.sleep(0.5)
            _, state = v.run(f"{mgr} systemctl --user show -P ActiveState -P SubState rouge-portal.service")
            rcp, said = rcrun(f"{U} flatpak run --command=bash com.rougeos.test.Wayland -c 'gdbus call --session --timeout 20 "
                              "--dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop "
                              "--method org.freedesktop.portal.Settings.ReadOne org.freedesktop.appearance color-scheme'", timeout=60, lines=3)
            checks["a Flatpak app reads the person's dark through the portal service, started with the session"] = (
                state.split() == ["active", "running"] and rcp == 0 and "uint32 1" in said)
            ev.append(f"--- the portal service: {' '.join(state.split())}; what the app read (rc {rcp}): {said}")
            # The desktop's name stands in the session's unit and in the front
            # end's own (T341): the two must agree.
            _, names = v.run(f"{mgr} systemctl --user show-environment | sed -n 's/^XDG_CURRENT_DESKTOP=/manager=/p'; "
                             f"tr '\\0' '\\n' < /proc/$({mgr} systemctl --user show -P MainPID xdg-desktop-portal.service)/environ | "
                             "sed -n 's/^XDG_CURRENT_DESKTOP=/front=/p'; "
                             f"{mgr} systemctl --user show -P Environment xdg-desktop-portal.service | sed 's/^/unit=/'")
            named = dict(re.findall(r"^(\w+)=(.*)$", names, re.M))
            checks["the portal's front end has the desktop's name that the session gives"] = (
                bool(named.get("manager")) and named.get("front") == named["manager"]
                and named.get("unit") == f"XDG_CURRENT_DESKTOP={named['manager']}")
            ev.append(f"--- the desktop's name: {named}")
            # The larger text of GTK apps (T761), on in the image: its unit has
            # run at the session's start. Off as a drop-in says it, and on
            # again; then both once more with a line of the person's own
            # standing after our part.
            gtk = "rouge-portal-gtk-style.service"
            styles = f"/home/{user}/config/xdg/config"
            own = "label { color: red; }"

            def gtk_style():
                # For each version: our part's three lines, counted between its
                # two marks; the person's line anywhere, and after our part;
                # whether the file is there.
                _, o = v.run(f"{mgr} systemctl --user show -P ActiveState -P SubState -P Result {gtk} | tr '\\n' ' ' | sed 's/^/state=/'; echo; "
                             f"echo \"does=$({mgr} systemctl --user show -P ExecStart {gtk} | sed 's/.*argv\\[\\]=\\([^;]*\\) ;.*/\\1/')\"; "
                             f"echo procs=$(pgrep -u {uid} -f rouge-gtk-style | wc -l); "
                             f"echo switch=$(cat /run/user/{uid}/rouge-gtk-style 2>/dev/null || echo none); "
                             f"for n in 3 4; do f={styles}/gtk-$n.0/gtk.css; "
                             "echo css$n=$(sed -n '\\|^/[*] rouge: begin|,\\|^/[*] rouge: end|p' $f 2>/dev/null | "
                             "grep -c -e '^/[*] rouge: begin' -e 'window, popover, tooltip { font-size: 13pt; }' -e '^/[*] rouge: end'); "
                             f"echo own$n=$(cat $f 2>/dev/null | grep -c -x -F '{own}'),"
                             f"$(sed -n '\\|^/[*] rouge: end|,$p' $f 2>/dev/null | grep -c -x -F '{own}'); "
                             "echo file$n=$([ -e $f ] && echo yes || echo no); done")
                return dict(re.findall(r"^(\w+)=(.*?) *$", o, re.M))
            program = "/usr/libexec/rouge-portal/rouge-gtk-style"
            none = {"own3": "0,0", "own4": "0,0"}
            run = {"state": "active exited success", "procs": "0"}
            on = {**run, "does": f"{program} on", "switch": "gtk-3.0 gtk-4.0", "css3": "3", "css4": "3",
                  "file3": "yes", "file4": "yes", **none}
            off = {**run, "does": f"{program} off", "switch": "none", "css3": "0", "css4": "0",
                   "file3": "no", "file4": "no", **none}
            kept = {"own3": "1,1", "own4": "1,1"}
            on_own = {**on, **kept}
            off_own = {**off, "own3": "1,0", "own4": "1,0", "file3": "yes", "file4": "yes"}
            drop = f"/run/systemd/user/{gtk}.d"
            again = f"{mgr} systemctl --user daemon-reload && {mgr} systemctl --user restart {gtk}"

            def turned(is_on):
                v.run((f"rm -rf {drop}; " if is_on else
                       f"mkdir -p {drop} && printf '[Service]\\nExecStart=\\nExecStart={program} off\\n' > {drop}/90-g3.conf && ")
                      + again, timeout=60)
                return gtk_style()
            read = [gtk_style(), turned(False), turned(True)]
            v.run(f"for n in 3 4; do echo '{own}' >> {styles}/gtk-$n.0/gtk.css; done")
            read += [turned(True), turned(False), turned(True)]
            # The account as it was: the next checks find no line of the test's.
            v.run(f"sed -i '/^label {{ color: red; }}$/d' {styles}/gtk-3.0/gtk.css {styles}/gtk-4.0/gtk.css")
            checks["the larger text of GTK apps is on as shipped: the switch names both versions, and each style file holds our part"] = read[0] == on
            checks["off, nothing of it is left; on again, it is all back"] = read[1:3] == [off, on]
            checks["a line of the person's own after our part is there, once, after an on and after an off"] = (
                read[3:] == [on_own, off_own, on_own])
            ev.append(f"--- the larger text of GTK apps: as shipped, off, on; then with the person's line: on, off, on: {json.dumps(read)}")

        # G4: what else the session has, recorded for spec 34's list.
        _, have = v.run(
            f"{mgr} systemctl --user list-units --all --no-legend --plain 'dbus*' 'pipewire*' 'wireplumber*' "
            f"'xdg-desktop-portal*' 'xdg-document-portal*' 'graphical-session*' 2>&1 | cut -c1-160; echo '-- unit files'; "
            f"{mgr} systemctl --user list-unit-files --no-legend 2>&1 | grep -E 'dbus|pipewire|wireplumber|portal|pulse' | cut -c1-120; "
            f"echo '-- programs'; for p in dbus-broker dbus-daemon pipewire wireplumber pipewire-pulse Xwayland "
            f"/usr/libexec/xdg-desktop-portal /usr/libexec/xdg-document-portal /usr/libexec/xdg-desktop-portal-gtk "
            f"/usr/libexec/xdg-desktop-portal-gnome rtkit-daemon gnome-keyring-daemon; do "
            f"command -v $p >/dev/null 2>&1 && echo \"has $p\" || echo \"lacks $p\"; done; "
            f"echo '-- portal backends'; ls /usr/share/xdg-desktop-portal/portals/ 2>&1; "
            f"ls /usr/share/xdg-desktop-portal/*.conf 2>&1; echo '-- runtime folder'; ls /run/user/{uid}", timeout=60)
        record("G4", "What else a user's graphical session has today (bus, PipeWire, portals)",
               "Recorded, not judged: the list of what spec 34 says the image still lacks", "recorded", have)

        # G31: game mode (T1955); its last check is made across G5's kill.
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "game-mode-guest.py"),
                  "/run/g3/game-mode-guest.py")
        game_mode_step(v, "check", user, checks31, ev31)

        # G5 (a, b): the compositor killed is restarted by its unit in the same
        # logind session (a new one), graphical-session.target
        # goes down and up with it and a unit PartOf= it is restarted.
        v.run("mkdir -p /run/systemd/user/graphical-session.target.wants && printf '[Unit]\\nPartOf=graphical-session.target\\n"
              "After=graphical-session.target\\n[Service]\\nExecStart=/bin/sleep infinity\\n[Install]\\n"
              "WantedBy=graphical-session.target\\n' > /run/systemd/user/g3-helper.service && "
              "ln -sf ../g3-helper.service /run/systemd/user/graphical-session.target.wants/g3-helper.service")
        v.run(f"{mgr} systemctl --user daemon-reload; {mgr} systemctl --user start g3-helper.service; "
              f"{mgr} systemd-run --user --quiet --unit=g5-canary sleep infinity")
        game_mode_step(v, "arm", user, checks31, ev31)
        # A client connected at the kill, meant to run for 60 s (g).
        v.run(f"( {U} /usr/libexec/rouge-test/graphics/rouge-gfx-client shm --color {colours['restarted']} "
              f"--size {size[0]}x{size[1]} --seconds 60 > /run/g3/held.log 2>&1 & )")
        end = time.time() + 30
        while time.time() < end and v.run("grep -q ' fps ' /run/g3/held.log")[0] != 0:
            time.sleep(1)
        r1 = snap()
        # The compositor's and the target's states sampled in the VM across
        # the kill (T237: the target was active again 2 ms after the death,
        # 1.4 s before a compositor was ready). Between the death and the
        # unit's ExecStopPost (tens of ms, the unit "deactivating") the
        # target is still up; from then until ready it must be down. The
        # target is read before and after the compositor and counts as
        # active only if both reads say so: the two units change state
        # within a few ms of each other at both ends, between two reads.
        v.run(f"( end=$((SECONDS+8)); while [ $SECONDS -lt $end ]; do "
              f"t1=$({mgr} systemctl --user show -P ActiveState graphical-session.target); "
              f"c=$({comp_show(mgr, user, '-P ActiveState -P SubState')} | tr '\\n' ' '); "
              f"t2=$({mgr} systemctl --user show -P ActiveState graphical-session.target); "
              f"[ $t1 = active ] && [ $t2 = active ] && t=active || t=$t1/$t2; "
              f"echo \"$(date +%T.%3N) comp=[$c] target=$t\"; done > /run/g3/samples 2>&1 & ) ; sleep 0.5")
        if r1.get("comp_pid"):  # never `kill 0`: that is the console's own process group
            v.run(f"kill -KILL {r1['comp_pid']}; date +%s > /run/g3/kill1")
        killed = time.time()
        r2 = r1
        end = time.time() + 60
        while time.time() < end:
            time.sleep(2)
            r2 = snap()
            if (r2.get("comp_pid") not in ("", r1.get("comp_pid")) and r2.get("compositor") == "active running"
                    and r2.get("target") == "active" and r2.get("helper") == "active"):
                break
        # The menu bar (T257 stage 4) dies with ours (its unit's cgroup) and
        # the new compositor starts it again: one process, a new one, the new
        # compositor's child.
        end = time.time() + 45
        while time.time() < end and not (r2.get("bar") == "1" and r2.get("bar_parents", "").split() == [r2.get("comp_pid")]):
            time.sleep(2)
            r2 = snap()
        rchecks["(h) the menu bar: one, started again by the new compositor"] = (
            r1.get("bar") == "1" and r1.get("bar_parents", "").split() == [r1.get("comp_pid")]
            and r2.get("bar") == "1" and r2.get("bar_pids") != r1.get("bar_pids")
            and r2.get("bar_parents", "").split() == [r2.get("comp_pid")])
        ev5.append(f"--- the menu bar across the kill: before {r1.get('bar')} {r1.get('bar_pids')} (parents "
                   f"{r1.get('bar_parents')}, ours {r1.get('comp_pid')}); after {r2.get('bar')} {r2.get('bar_pids')} "
                   f"(parents {r2.get('bar_parents')}, ours {r2.get('comp_pid')})")
        game_mode_step(v, "after", user, checks31, ev31)
        _, tj = v.run("journalctl -b USER_UNIT=graphical-session.target -o short-monotonic --no-pager | cut -c1-160 | tail -6; "
                      "journalctl -b USER_UNIT=g3-helper.service -o short-monotonic --no-pager | cut -c1-160 | tail -6",
                      timeout=60)
        rchecks["(a) a new session, restarted, seat taken again"] = (
            bool(r1.get("sid")) and r2.get("sid") not in ("", r1.get("sid")) and r2.get("Active") == "yes"
            and r2.get("comp_pid") not in ("", r1.get("comp_pid")) and r2.get("comp_session") == r2.get("sid")
            and r2.get("manager_session") == r2.get("sid")
            and int(r2.get("comp_drm") or 0) >= 1 and int(r2.get("comp_input") or 0) >= 1
            and r2.get("leader") == r2.get("comp_pid") and r2.get("unit") == "active"
            and r2.get("compositor") == "active running" and r2.get("restarts") == "1"
            and r1.get("canary") not in ("", "0") and r2.get("canary") == r1.get("canary")
            and r2.get("front_runs") == r1.get("front_runs"))
        rchecks["(j) the permission read by the first start alone, and gone"] = (
            r1.get("comp_permit") == "g5" and r2.get("comp_permit") == "none" and r1.get("permit_file") == "no")
        rchecks["(b) target down and up, PartOf unit restarted"] = (
            r1.get("helper") == "active" and r2.get("helper") == "active" and r2.get("target") == "active"
            and r2.get("helper_pid") not in ("", "0", r1.get("helper_pid")) and "Stopped" in tj)
        time.sleep(max(0.0, killed + 9 - time.time()))  # the sampler (8 s) has ended
        _, samples = v.run("cat /run/g3/samples", timeout=60)
        rows = re.findall(r"^(\S+) comp=\[(.*?) ?\] target=(\S*)$", samples, re.M)
        early = [r for r in rows if r[2] == "active" and not (
            r[1] in ("active running", "activating start-post") or r[1].startswith("deactivating"))]
        down = [r for r in rows if r[1].startswith("activating") and r[2] != "active"]
        rchecks["(d) target down from the compositor's stop until it is ready again"] = (
            len(rows) >= 20 and not early and bool(down))
        changes = [r for i, r in enumerate(rows) if i == 0 or r[1:] != rows[i - 1][1:]]
        ev5.append(f"--- {len(rows)} samples across the kill; the target active while the compositor was not ready: "
                   f"{len(early)}; changes:\n" + "\n".join(" ".join(r) for r in changes))
        # Point 3 after a kill: the dead socket is removed by the unit's
        # ExecStopPost, the restarted compositor's live one is in place.
        # Ours also has its control socket there (wayland-N.control), not
        # a Wayland socket.
        socks = r2.get("sockets", "").split()
        live = [x for x in socks if re.fullmatch(r"wayland-\d+", x)]
        rchecks["(e) one live socket after the restart, named in the manager"] = (
            bool(r2.get("manager_wayland")) and live == [r2.get("manager_wayland")]
            and f"{r2.get('manager_wayland')}.lock" in socks)
        _, held = v.run("cut -c1-200 /run/g3/held.log | grep -v ' fps ' | tail -4; grep -c ' fps ' /run/g3/held.log")
        rchecks["(g) a client of the killed compositor exits"] = (
            r1.get("clients") == "1" and r2.get("clients") == "0" and time.time() - killed < 50)
        ev5.append(f"--- the client connected at the kill (clients before {r1.get('clients')}, after "
                   f"{r2.get('clients')})\n{held}")
        ev5.append(f"--- before the kill\n{r1}\n--- after\n{r2}\n--- the target's and the helper's journal\n{tj}")
        draw("restarted", f"{U} /usr/libexec/rouge-test/graphics/rouge-gfx-client shm --color {colours['restarted']} "
                          f"--size {size[0]}x{size[1]} --seconds 8", rchecks, ev5)

        # G5 (i): a restart that takes long (here: a stop command of 13 s)
        # leaves the person with no login session for longer than logind's
        # default 10 s; the person's manager stays.
        slow = "/run/systemd/system/rouge-session@.service.d"
        v.run(f"mkdir -p {slow} && printf '[Service]\\nTimeoutStopSec=30\\nExecStopPost=+/usr/bin/sleep 13\\n' "
              f"> {slow}/90-g5-slow.conf && systemctl daemon-reload", check=True)
        before = snap()
        if before.get("comp_pid"):
            v.run(f"kill -KILL {before['comp_pid']}")
        after, end = before, time.time() + 60
        while time.time() < end:
            time.sleep(2)
            after = snap()
            if after.get("comp_pid") not in ("", before.get("comp_pid")) and after.get("compositor") == "active running":
                break
        rchecks["(i) a restart with a 13 s gap keeps the person's manager"] = (
            after.get("compositor") == "active running" and after.get("comp_pid") != before.get("comp_pid")
            and before.get("manager_pid") not in ("", "0") and after.get("manager_pid") == before.get("manager_pid")
            and after.get("canary") == before.get("canary"))
        ev5.append(f"--- a restart with a gap of 13 s\n{before}\n{after}")
        v.run(f"rm -r {slow} && systemctl daemon-reload", check=True)

        # T352: the display scale read and switched at run time through the
        # session tool (a development aid of the TEST image, over our
        # compositor's control socket, as the user): 1.5, the shrink way,
        # the exact way, each answered as it is set; a scale that is not a
        # number is refused before anything is sent, and --help is read as a
        # request for the usage, never as a user's name.
        sc = [rcrun(f"rouge-session scale {user} {a}", timeout=60, lines=4) for a in ("1.5", "shrink", "exact", "1.5x")]
        sc.append(rcrun("rouge-session scale --help", timeout=60, lines=2))
        checks["the display scale and its way switched at run time (rouge-session scale)"] = (
            sc[0][0] == 0 and "scale 1.5, drawn the exact way" in sc[0][1]
            and sc[1][0] == 0 and "scale 1.5, drawn the shrink way" in sc[1][1]
            and sc[2][0] == 0 and "scale 1.5, drawn the exact way" in sc[2][1]
            and sc[3][0] == 2
            and sc[4][0] == 2 and "ROUGE_SESSION_ENV" in sc[4][1] and "no user" not in sc[4][1])
        ev.append("--- rouge-session scale 1.5, shrink, exact, 1.5x; rouge-session scale --help\n" + "\n".join(f"(rc {rc}) {out}" for rc, out in sc))

        # T2231: an app that runs as a service, and one that moved to a scope
        # of its own as Flatpak's do, are asked to end while they have a
        # display. One that loses it instead ends with an error and without a
        # stop of its unit.
        client = (f"/usr/libexec/rouge-test/graphics/rouge-gfx-client shm --color {colours['restarted']} "
                  f"--size {size[0]}x{size[1]} --seconds 600")
        apps = ("app-org.example.Ends@1.service", "app-flatpak-org.example.Ends-2.scope")
        v.run(f"{mgr} systemd-run --user --quiet --slice=app.slice --unit={apps[0]} {client}; "
              f"{mgr} systemd-run --user --quiet --unit=ends-2.service /usr/bin/systemd-run --user --scope --quiet "
              f"--slice=app.slice --unit={apps[1]} {client}; sleep 4")
        _, up = v.run(f"{mgr} systemctl --user is-active {' '.join(apps)}")

        rc, out = rcrun(f"rouge-session stop {user}", timeout=60)
        time.sleep(1)
        _, ends = v.run("journalctl --sync; " + "; ".join(
            f"echo {n}: $(journalctl -b USER_UNIT={n} -o cat --no-pager | grep -c '^Stopping ') "
            f"$({mgr} systemctl --user is-failed {n})" for n in apps))
        checks["apps are asked to end while the desktop is there (T2231)"] = (
            up.split() == ["active", "active"] and [l.split()[1:] for l in ends.splitlines() if l.startswith("app-")] == [["1", "inactive"]] * 2)
        ev.append(f"--- two apps at the session's end: before {up.split()}; stops of their units, and whether they failed:\n{ends}")
        rc2, out2, g = facts(
            f"for i in $(seq 20); do [ -z \"$(loginctl show-user {uid} -p Display --value 2>/dev/null)\" ] && "
            f"[ $(cat /sys/class/tty/tty0/active) = tty1 ] && break; sleep 0.5; done; echo display=$(loginctl show-user {uid} -p Display --value 2>/dev/null); "
            f"echo session_state=$(loginctl show-session '{sid}' -p State --value 2>&1 | head -1); "
            f"echo unit=$(systemctl is-active rouge-session@{user}.service); echo comp=$(pgrep -f '^{ours}' | wc -l); "
            f"echo vt=$(cat /sys/class/tty/tty0/active); "
            f"echo manager_wayland=$({mgr} systemctl --user show-environment 2>/dev/null | grep -c WAYLAND_DISPLAY); "
            f"echo compositor=$({comp_show(mgr, user, '-P ActiveState -P Result')} 2>&1 | tr '\\n' ' ' | sed 's/ $//'); "
            f"echo runtime=$([ -d /run/user/{uid} ] && echo yes); "
            f"echo sockets=$(ls /run/user/{uid} 2>/dev/null | grep -c '^wayland-'); "
            f"echo bar=$(pgrep -u {uid} -f '{bar_cmd}' | wc -l); "
            f"echo cg_procs=$(cat /sys/fs/cgroup/user.slice/user-{uid}.slice/session-*.scope/cgroup.procs 2>/dev/null | wc -l)")
        checks["stop ends the session"] = (rc == 0 and g.get("display") == "" and g.get("unit") != "active"
                                          and g.get("comp") == "0" and g.get("vt") == "tty1"
                                          and g.get("manager_wayland") == "0")
        # T237: a stop is a success (the compositor exits 0 on SIGTERM), and
        # leaves no socket behind (the manager still runs, so the folder is
        # there to be looked at).
        checks["stop leaves the compositor inactive (success) and no socket"] = (
            g.get("compositor") == "inactive success" and g.get("runtime") == "yes" and g.get("sockets") == "0")
        checks["stop leaves no menu bar and nothing in the compositor's cgroup"] = (
            g.get("bar") == "0" and g.get("cg_procs") == "0")
        ev.append(f"--- rouge-session stop (rc {rc})\n{out}\n{out2}")
        rc, out = rcrun(f"rouge-accounts signout {user}", timeout=120, lines=3)
        rc3, _ = v.run(f"mountpoint -q /home/{user}")
        checks["sign-out after stop"] = rc == 0 and rc3 != 0
        ev.append(f"--- sign-out after the session ended\n{out}")

        # G5 (c): deaths within the start limit end the session cleanly.
        v.run(f"PASSWORD='{pw}' rouge-accounts signin {user}", timeout=300)
        rc, out = rcrun(f"rouge-session start {user}", timeout=150, lines=3)
        ev5.append(f"--- session for the start limit (rc {rc})\n{out}")
        deaths, t0, last = 0, time.time(), snap()
        rchecks["(j) a start with no file, the permission none"] = rc == 0 and last.get("comp_permit") == "none"
        while deaths < 5 and last.get("unit") == "active" and last.get("compositor") == "active running":
            prev = last.get("comp_pid")
            if not prev:
                break
            v.run(f"kill -KILL {prev}")
            deaths += 1
            end = time.time() + 40
            while time.time() < end:
                time.sleep(2)
                last = snap()
                if last.get("compositor", "").startswith(("failed", "inactive")) or (
                        last.get("comp_pid") not in ("", prev) and last.get("compositor") == "active running"):
                    break
        took = round(time.time() - t0)
        time.sleep(3)  # the front unit and the scope's end
        last = snap()
        _, lj = v.run(f"journalctl -b -u rouge-session@{user}.service -o cat --no-pager | tail -4 | cut -c1-200")
        rc, so = rcrun(f"rouge-accounts signout {user}", timeout=120, lines=3)
        rc3, _ = v.run(f"mountpoint -q /home/{user}")
        rchecks["(c) three deaths in a minute end the session"] = (
            deaths == 3 and took < 60 and last.get("compositor") == "failed failed"
            and last.get("unit") in ("inactive", "failed") and last.get("sid") == "" and last.get("vt") == "tty1"
            and last.get("sockets", "x") == "" and last.get("bar") == "0" and last.get("cg_procs") == "0"
            and rc == 0 and rc3 != 0)
        ev5.append(f"--- start limit: {deaths} deaths in {took} s; last state {last}\n{lj}\n--- sign-out (rc {rc})\n{so}")

        # G5 (f): a compositor that fails before it is ready on its first
        # start ends the session once; the unit is not left restarting in a
        # logind session that no longer exists (T237). Ours, given a DRM device that does not exist (a script
        # bound over its path, test only).
        v.run(f"PASSWORD='{pw}' rouge-accounts signin {user}", timeout=300)
        v.run(f"cp {ours} /run/g3/rouge-compositor && printf '%s\\n' '#!/bin/sh' "
              f"'echo \"g3: ours with a DRM device that does not exist\"' "
              f"'exec /run/g3/rouge-compositor --drm-device /dev/dri/card-g3-none \"$@\"' > /run/g3/fail && "
              f"chmod 755 /run/g3/fail /run/g3/rouge-compositor && mount --bind /run/g3/fail {ours}", check=True)
        v.run(f"(umask 077; echo g5 > /run/rouge-session/{user}.permit)", check=True)
        rc, out = rcrun(f"rouge-session start {user}", timeout=150, lines=6)
        time.sleep(5)  # RestartSec=1: a fourth start would have run by now
        _, out2, a = facts(
            f"echo compositor=$({comp_show(mgr, user, '-P ActiveState -P SubState -P NRestarts')} 2>&1 | tr '\\n' ' ' | sed 's/ $//'); "
            f"echo runs=$(journalctl -b _UID={uid} -o cat --no-pager | grep -c 'g3: ours with a DRM device'); "
            f"echo permit_file=$([ -e /run/rouge-session/{user}.permit ] && echo yes || echo no); "
            f"echo unit=$(systemctl is-active rouge-session@{user}.service); "
            f"echo display=$(loginctl show-user {uid} -p Display --value 2>/dev/null); "
            f"echo vt=$(cat /sys/class/tty/tty0/active); "
            f"journalctl -b -u rouge-session@{user}.service -o cat --no-pager | tail -3 | cut -c1-200")
        v.run(f"umount {ours}")
        rc2, so = rcrun(f"rouge-accounts signout {user}", timeout=120, lines=3)
        rchecks["(f) a failure before ready ends the session after three starts"] = (
            rc != 0 and a.get("compositor", "").startswith("failed failed") and a.get("runs") == "3"
            and a.get("unit") != "active" and a.get("display") == "" and a.get("permit_file") == "no"
            and a.get("vt") == "tty1" and rc2 == 0)
        ev5.append(f"--- first start fails before ready (rouge-session start rc {rc})\n{out}\n{out2}\n"
                   f"--- sign-out (rc {rc2})\n{so}")

        # G5 (k): starts that hang, each with a slow end (a stop command of
        # 8 s on top), still reach the start limit and end on terminal 1.
        v.run(f"PASSWORD='{pw}' rouge-accounts signin {user}", timeout=300)
        v.run("printf '%s\\n' '#!/bin/sh' 'echo \"g5: a start that hangs\"' 'exec sleep infinity' > /run/g3/fail && "
              f"chmod 755 /run/g3/fail && mount --bind /run/g3/fail {ours}", check=True)
        v.run(f"mkdir -p {slow} && printf '[Service]\\nExecStopPost=+/usr/bin/sleep 8\\n' "
              f"> {slow}/90-g5-slow.conf && systemctl daemon-reload", check=True)
        _, out2, a = facts(
            f"systemctl reset-failed rouge-session@{user}.service 2>/dev/null; t=$SECONDS; "
            f"systemctl start --no-block rouge-session@{user}.service; "
            f"while [ $((SECONDS-t)) -lt 130 ]; do sleep 2; "
            f"[ $(systemctl show -P ActiveState rouge-session@{user}.service) = failed ] && break; done; "
            f"echo took=$((SECONDS-t)); sleep 3; "
            f"echo compositor=$(systemctl show -P ActiveState -P Result rouge-session@{user}.service | tr '\\n' ' '); "
            f"echo runs=$(journalctl -b _UID={uid} -o cat --no-pager | grep -c '^g5: a start that hangs'); "
            f"echo display=$(loginctl show-user {uid} -p Display --value 2>/dev/null); "
            f"echo vt=$(cat /sys/class/tty/tty0/active)", timeout=180)
        v.run(f"systemctl stop rouge-session@{user}.service; umount {ours}; rm -r {slow} && systemctl daemon-reload")
        rc2, so = rcrun(f"rouge-accounts signout {user}", timeout=120, lines=3)
        rchecks["(k) three hanging starts with a slow end reach the limit"] = (
            a.get("compositor", "").startswith("failed") and a.get("runs") == "3" and a.get("display") == ""
            and a.get("vt") == "tty1" and rc2 == 0)
        ev5.append(f"--- starts that hang\n{out2}\n--- sign-out (rc {rc2})\n{so}")
        # Without that option ours starts locked (T1360): the same session
        # with the option taken off its command line, by a script bound over
        # its path (test only).
        v.run(f"PASSWORD='{pw}' rouge-accounts signin {user}", timeout=300)
        v.run(f"printf '%s\\n' '#!/bin/bash' 'a=(); while [ $# != 0 ]; do [ \"$1\" = --start ] && shift 2 && continue; "
              f"a+=(\"$1\"); shift; done' 'exec /run/g3/rouge-compositor \"${{a[@]}}\"' > /run/g3/fail && "
              f"mount --bind /run/g3/fail {ours}", check=True)
        rc, out = rcrun(f"rouge-session start {user}", timeout=150, lines=6)
        _, stage = v.run(f"{lock_stage} /run/user/{uid}", timeout=60)
        rcrun(f"rouge-session stop {user}", timeout=120, lines=3)
        v.run(f"umount {ours}")
        rc2, so = rcrun(f"rouge-accounts signout {user}", timeout=120, lines=3)
        checks["without the option it starts locked"] = rc == 0 and stage.split()[:1] == ["locked"] and rc2 == 0
        ev.append(f"--- without --start open (start rc {rc}, sign-out rc {rc2}): {stage}\n{out}\n{so}")

        # Sign-out alone ends a running session.
        # Both timed to what the screen shows (T1136).
        _, (rc, out) = sign_in_to_desktop(v, qsock, user, pw, "/run/g3")
        ev.append(f"--- second session (rc {rc})\n{out}")
        so = person_times.until_screen_changes(v, qsock, f"rouge-accounts signout {user} > /run/g3/so 2>&1",
                                               person_times.SIGNOUT)
        rc2, out2 = v.run(f"echo rc={so}; tail -3 /run/g3/so; sleep 1; "
                          f"mountpoint -q /home/{user}; echo mounted=$?; echo procs=$(pgrep -u {uid} | wc -l); "
                          f"echo display=$(loginctl show-user {uid} -p Display --value 2>/dev/null); "
                          f"echo unit=$(systemctl is-active rouge-session@{user}.service); "
                          f"echo vt=$(cat /sys/class/tty/tty0/active)", timeout=120)
        h = vmtest.Facts(out2)
        checks["sign-out ends a running session"] = (rc == 0 and h.get("rc") == "0" and h.get("mounted") != "0"
                                                    and h.get("procs") == "0" and h.get("display") == ""
                                                    and h.get("unit") != "active")
        ev.append(f"--- sign-out with the session running\n{out2}")
        # And with a compositor that does not answer: the unit is stopped
        # before the first program is ended, so it is not started again.
        v.run(f"PASSWORD='{pw}' rouge-accounts signin {user}", timeout=300)
        rc, out = rcrun(f"rouge-session start {user}", timeout=150, lines=3)
        rc2, out2, h = facts(
            f"kill -STOP $(pgrep -u {uid} -f '^{ours}' | head -1); echo stopped=$?; t=$(date +%s%N); "
            f"rouge-accounts signout {user} > /run/g3/so 2>&1; echo rc=$?; echo ms=$(( ($(date +%s%N)-t)/1000000 )); "
            f"tail -c 600 /run/g3/so; echo; sleep 3; mountpoint -q /home/{user}; echo mounted=$?; "
            f"echo procs=$(pgrep -u {uid} | wc -l); echo restarts=$(systemctl show -P NRestarts rouge-session@{user}.service); "
            f"echo unit=$(systemctl is-active rouge-session@{user}.service); "
            f"echo display=$(loginctl show-user {uid} -p Display --value 2>/dev/null)", timeout=120)
        checks["sign-out with a stopped compositor leaves nothing"] = (
            rc == 0 and h.get("stopped") == "0" and h.get("rc") == "0" and int(h.get("ms") or 99999) < 15000
            and h.get("mounted") != "0" and h.get("procs") == "0" and h.get("display") == ""
            and h.get("restarts") == "0" and h.get("unit") != "active")
        ev.append(f"--- sign-out with the compositor stopped (start rc {rc})\n{out2}")
        _, j = v.run(f"journalctl -b -u 'rouge-session@*' --no-pager -o short-monotonic | cut -c1-220 | tail -30", timeout=60)
        ev.append(f"--- the session units' journal\n{j}")
        v.poweroff()
    except vmtest.NotRead as e:
        lost = True
        ev.append(str(e))
        ev5.append(str(e))
        ev31.append(str(e))
        with contextlib.suppress(Exception):
            v.stop()
    except Exception:  # noqa: BLE001
        ev.append(traceback.format_exc())
        checks["harness"] = False
        with contextlib.suppress(Exception):
            v.stop()
    ok = verdict(checks, lost)
    record("G3", title, crit, ok, f"checks: {checks}\n" + "\n".join(ev))
    ok5 = verdict(rchecks, lost and len(rchecks) < 13) if lost else all(rchecks.values()) and len(rchecks) == 13
    record("G5", title5, crit5, ok5, f"checks: {rchecks}\n" + "\n".join(ev5))
    ok32 = verdict(checks32, lost and len(checks32) < 9) if lost else all(checks32.values()) and len(checks32) == 9
    record("G32", title32, crit32, ok32, f"checks: {checks32}\n" + "\n".join(ev32))
    ok24 = verdict(checks24, lost and len(checks24) < 10) if lost else all(checks24.values()) and len(checks24) == 10
    record("G24", title24, crit24, ok24, f"checks: {checks24}\n" + "\n".join(ev24))
    ok31 = verdict(checks31, lost and len(checks31) < 13) if lost else all(checks31.values()) and len(checks31) == 13
    record("G31", title31, crit31, ok31, f"checks: {checks31}\n" + "\n".join(ev31))
def t_session_anvil():
    """G6 (tasks T240, T301; spec 34): the TEST compositor (anvil) in a user's
    session, chosen for one session with `rouge-session start USER
    --compositor anvil`, now that ours is the default (G3). The tool then
    writes a drop-in of rouge-session@USER.service that runs the TEST wrapper
    with anvil's options.
    Shown: the tool chooses anvil's rendering itself, anvil runs as the user
    on the session's seat, a client draws, a kill is a restart, a stop ends
    it inactive (success); the next start without the option is ours again;
    --software and --hardware are refused without --compositor anvil."""
    import random
    title = "The TEST compositor (anvil) in a user's session, chosen for one session (rouge-session --compositor anvil)"
    crit = ("`rouge-session start USER --software` (ours, the default) is refused and starts nothing. "
            "`rouge-session start USER --compositor anvil` succeeds and says it chose software rendering itself (a "
            "virtio card without virgl); rouge-session@USER.service runs the TEST wrapper "
            "(/usr/libexec/rouge-test/session/compositor) through the tool's drop-in, root's, mode 644; anvil runs with "
            "the user's ID in the session's scope, with XDG_SESSION_ID naming the "
            "session, holding the screen's DRM device and an input device, and ours does not run; "
            "graphical-session.target is active and the manager holds WAYLAND_DISPLAY. Our client draws "
            "90 to 101 % of its 280x176 window in its colour, 10 frames or more. anvil killed is restarted "
            "(NRestarts 1) in a new session and the target is active again. `rouge-session stop` leaves the unit "
            "inactive (success), no Wayland socket, no drop-in, no anvil. Started again without the option, "
            "ours runs with no drop-in and anvil does not; then stop and sign-out exit 0")
    u = "s1"
    pw = f"{u}-{random.getrandbits(32):08x}"
    size = (280, 176)
    colour = "e01b24"
    ours = "/usr/libexec/rouge-compositor"
    wrapper = "/usr/libexec/rouge-test/session/compositor"
    qsock = os.path.join(tempfile.mkdtemp(prefix="g6-"), "qmp.sock")
    d = overlay("G6")
    v = vm(d, "G6", extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800",
                                "-qmp", f"unix:{qsock},server=on,wait=off"])
    ev, checks = [], {}
    uid = mgr = ""

    def rcrun(cmd, timeout=300, lines=8):
        _, out = v.run(f"{{ {cmd} ; }} > /run/g6/out 2>&1; echo rc=$?; cut -c1-300 /run/g6/out | tail -{lines}",
                       timeout=timeout)
        m = re.search(r"^rc=(\d+)$", out, re.M)
        return (int(m.group(1)) if m else -1), out

    def state():
        """The session's unit, the compositor and what is around them."""
        dropin = f"/run/systemd/system/rouge-session@{u}.service.d/50-rouge-session.conf"
        _, out = v.run(
            f"echo sid=$(loginctl show-user {uid} -p Display --value 2>/dev/null); "
            f"echo unit=$(systemctl is-active rouge-session@{u}.service); "
            f"echo compositor=$({comp_show(mgr, u, '-P ActiveState -P Result')} 2>&1 | tr '\\n' ' ' | sed 's/ $//'); "
            f"echo restarts=$({comp_show(mgr, u, '-P NRestarts')} 2>/dev/null); "
            f"echo program=$({comp_show(mgr, u, '-P ExecStart')} 2>/dev/null | sed -n 's/.*path=\\([^ ;]*\\).*/\\1/p' | head -1); "
            f"echo dropin=$(stat -c %U:%a {dropin} 2>/dev/null || echo none); "
            f"echo target=$({mgr} systemctl --user is-active graphical-session.target 2>/dev/null); "
            f"echo manager_wayland=$({mgr} systemctl --user show-environment 2>/dev/null | sed -n 's/^WAYLAND_DISPLAY=//p'); "
            f"echo ours_count=$(pgrep -f '^{ours}' | wc -l); echo anvil=$(pgrep -u {uid} -x anvil | wc -l); "
            f"pid=$(pgrep -u {uid} -x anvil | head -1); echo anvil_pid=$pid; "
            f"[ -n \"$pid\" ] && {{ echo anvil_uids=$(awk '/^Uid:/ {{print $2\"/\"$3}}' /proc/$pid/status); "
            f"echo anvil_cgroup=$(cut -d: -f3- /proc/$pid/cgroup); "
            f"echo anvil_session=$(tr '\\0' '\\n' < /proc/$pid/environ | sed -n 's/^XDG_SESSION_ID=//p'); "
            f"echo anvil_drm=$(ls -l /proc/$pid/fd | grep -c ' /dev/dri/card'); "
            f"echo anvil_input=$(ls -l /proc/$pid/fd | grep -c ' /dev/input/event'); }}; "
            f"echo sockets=$(ls /run/user/{uid} 2>/dev/null | grep -c '^wayland-'); "
            f"echo vt=$(cat /sys/class/tty/tty0/active)", timeout=60)
        return dict(re.findall(r"^(\w+)=(.*)$", out, re.M))

    try:
        v.start()
        v.login(300)
        # G6 runs on the TEST disk only (integrity.yml's graphics group),
        # which must carry both: their absence is a failure, not a record.
        rc, out = v.run(f"command -v rouge-session && ls -l {ours} {wrapper}")
        if rc != 0:
            v.poweroff()
            record("G6", title, crit, False, f"the TEST image lacks rouge-session, {ours} or {wrapper}:\n{out}")
            return
        v.run("mkdir -p /run/g6 && chmod 755 /run/g6", check=True)
        rc1, out1 = rcrun(f"NEWPASSWORD='{pw}' rouge-accounts create {u} --size 1G", lines=3)
        rc2, out2 = rcrun(f"PASSWORD='{pw}' rouge-accounts signin {u}", lines=3)
        checks["created and signed in"] = rc1 == 0 and rc2 == 0
        ev.append(f"--- create (rc {rc1})\n{out1}\n--- sign-in (rc {rc2})\n{out2}")
        _, o = v.run(f"id -u {u}; id -g {u}")
        uid, gid = o.split()[:2]
        mgr = (f"setpriv --reuid={uid} --regid={gid} --init-groups -- env -i PATH=/usr/bin:/bin "
               f"HOME=/home/{u} XDG_RUNTIME_DIR=/run/user/{uid} DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{uid}/bus")
        v.run(f"systemctl start user@{uid}.service")
        U = f"{mgr} systemd-run --user --wait --pipe --quiet --collect --"

        rc, out = rcrun(f"rouge-session start {u} --software", timeout=60, lines=3)
        f = state()
        checks["--software refused with ours (the default), nothing started"] = (
            rc != 0 and f.get("unit") != "active" and f.get("dropin") == "none")
        ev.append(f"--- --software without --compositor anvil (rc {rc})\n{out}")

        # The play set's windows open late and anvil places each at random:
        # one covered half the client (run 51389495544). They are held back
        # until the client is measured; G7 is their test.
        v.run("mkdir -p /run/systemd/user && ln -sf /dev/null /run/systemd/user/rouge-dev-apps.service", check=True)
        v.run(f"{mgr} systemctl --user daemon-reload", check=True)

        # No --software: the tool sees a virtio card without virgl (T237).
        rc, out = rcrun(f"rouge-session start {u} --compositor anvil", timeout=150, lines=30)
        f = state()
        sid = f.get("sid")
        checks["session starts with anvil"] = rc == 0 and f.get("compositor") == "active success" and bool(sid)
        checks["software rendering chosen by the tool"] = "software rendering: the screen's card" in out
        checks["the tool's drop-in runs the TEST wrapper"] = f.get("program") == wrapper and f.get("dropin") == "root:644"
        checks["anvil as the user on the session's seat, not ours"] = (
            f.get("anvil_uids") == f"{uid}/{uid}" and f.get("anvil") == "1" and f.get("ours_count") == "0"
            and f.get("anvil_cgroup") == f"/user.slice/user-{uid}.slice/session-{sid}.scope"
            and f.get("anvil_session") == sid and int(f.get("anvil_drm") or 0) >= 1 and int(f.get("anvil_input") or 0) >= 1
            and f.get("target") == "active" and bool(f.get("manager_wayland")))
        ev.append(f"--- rouge-session start {u} --compositor anvil (rc {rc})\n{out}\n{f}")

        # A client, started as a service of the user's manager.
        log = "/run/g6/client.log"
        v.run(f"( {U} /usr/libexec/rouge-test/graphics/rouge-gfx-client shm --color {colour} "
              f"--size {size[0]}x{size[1]} --seconds 8 > {log} 2>&1 & )")
        end = time.time() + 120
        while time.time() < end:
            _, n = v.run(f"grep -c ' fps ' {log}; grep -c -E '^result mode=|: error:' {log}")
            n = [int(x) for x in n.split() if x.isdigit()] + [0, 0]
            if n[0] >= 2 or n[1] > 0:
                break
            time.sleep(1)
        _, _, px = screendump(qsock, "G6-client")
        end = time.time() + 90
        while time.time() < end and v.run(f"grep -q -E '^result mode=|: error:' {log}")[0] != 0:
            time.sleep(1)
        _, out = v.run(f"grep -v ' fps ' {log} | cut -c1-300 | tail -10; grep ' fps ' {log} | tail -1")
        n, exp = px.count(bytes.fromhex(colour)), size[0] * size[1]
        m = re.search(r"result mode=\S+ frames=(\d+)", out)
        frames = int(m.group(1)) if m else 0
        checks["a client draws on anvil"] = 0.9 * exp <= n <= 1.01 * exp and frames >= 10
        ev.append(f"--- client: {n} pixels of #{colour} for {exp} ({n / exp:.3f}); {frames} frames\n{out}")
        if not checks["a client draws on anvil"]:
            # Seen once (run 50816662621): 18 frames in 8 s and none of the
            # client's colour on the screen, where a start that works gives
            # about 600 frames. anvil's own messages say whether it had the
            # screen; they are recorded when the check fails.
            _, aj = v.run(f"{comp_log(uid)} --no-pager -o short-monotonic "
                          "2>&1 | cut -c1-240 | tail -40; loginctl list-sessions --no-legend; "
                          "cat /sys/class/tty/tty0/active", timeout=60)
            ev.append(f"--- anvil's own journal, the sessions and the active terminal (the client's check failed)\n{aj}")

        v.run("rm /run/systemd/user/rouge-dev-apps.service", check=True)
        v.run(f"{mgr} systemctl --user daemon-reload", check=True)

        # A kill is a restart, in the same session, still anvil.
        pid = f.get("anvil_pid")
        g = {}
        if pid:  # never `kill 0`: that is the console's own process group
            v.run(f"kill -KILL {pid}")
            end = time.time() + 30
            while time.time() < end:
                time.sleep(1)
                g = state()
                if g.get("anvil_pid") not in ("", pid) and g.get("compositor") == "active success" and g.get("target") == "active":
                    break
        checks["anvil killed is restarted, in a new session"] = (
            bool(pid) and g.get("restarts") == "1" and g.get("anvil_pid") not in ("", pid) and g.get("sid") not in ("", sid)
            and g.get("unit") == "active" and g.get("target") == "active" and g.get("program") == wrapper)
        ev.append(f"--- after a kill of anvil (pid {pid})\n{g}")

        rc, out = rcrun(f"rouge-session stop {u}", timeout=60)
        time.sleep(1)
        g = state()
        checks["stop: inactive (success), no socket, no drop-in, no anvil"] = (
            rc == 0 and g.get("compositor") == "inactive success" and g.get("sockets") == "0"
            and g.get("dropin") == "none" and g.get("anvil") == "0"
            and g.get("sid") == "" and g.get("vt") == "tty1")
        ev.append(f"--- rouge-session stop (rc {rc})\n{out}\n{g}")

        # The choice lasts one session: the next start without it is ours.
        rc, out = rcrun(f"rouge-session start {u}", timeout=150, lines=3)
        g = state()
        checks["then without the option: ours again"] = (
            rc == 0 and g.get("compositor") == "active success" and g.get("program") == ours
            and g.get("ours_count") == "1" and g.get("anvil") == "0" and g.get("dropin") == "none")
        ev.append(f"--- a start without the option (rc {rc})\n{out}\n{g}")
        rc, out = rcrun(f"rouge-session stop {u}", timeout=60)
        rc2, so = rcrun(f"rouge-accounts signout {u}", timeout=120, lines=3)
        checks["stop and sign-out"] = rc == 0 and rc2 == 0
        ev.append(f"--- stop (rc {rc}), sign-out (rc {rc2})\n{so}")
        _, j = v.run(f"journalctl -b -u 'rouge-session@*' --no-pager -o short-monotonic | cut -c1-220 | tail -30", timeout=60)
        ev.append(f"--- the session units' journal\n{j}")
        v.poweroff()
    except Exception:  # noqa: BLE001
        ev.append(traceback.format_exc())
        checks["harness"] = False
        with contextlib.suppress(Exception):
            v.stop()
    ok = all(checks.values()) and bool(checks)
    record("G6", title, crit, ok, f"checks: {checks}\n" + "\n".join(ev))


# What the compositor's control socket says about the windows, read as the
# session's user (desktop/compositor/README.md, "control"): one JSON line.
# `windows.py` prints the control socket's windows as a JSON list, [] when
# it cannot read them (G7's checks read windows that are there). With the
# argument `checked` (G8, T519) it prints {"ok": ..., "error": ..., "windows":
# [...]} instead, ok true only for a reply of ours with its list, so that an
# empty list is told apart from a reading that failed.
G7_WINDOWS = """import json, os, socket, sys
def read():
    rt = os.environ["XDG_RUNTIME_DIR"]
    names = sorted(n for n in os.listdir(rt) if n.startswith("wayland-") and n.endswith(".control"))
    if not names:
        return False, "no control socket in " + rt, []
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(10)
    s.connect(os.path.join(rt, names[0]))
    s.sendall(b'{"cmd":"windows"}\\n')
    d = b""
    while not d.endswith(b"\\n"):
        c = s.recv(65536)
        if not c:
            break
        d += c
    r = json.loads(d)
    if isinstance(r, dict) and r.get("ok") is True and isinstance(r.get("windows"), list):
        return True, "", r["windows"]
    ws = r.get("windows", []) if isinstance(r, dict) else r
    return False, "the reply holds no list of windows: " + d.decode("utf-8", "replace")[:200], ws if isinstance(ws, list) else []
checked = sys.argv[1:] == ["checked"]
try:
    ok, error, ws = read()
except Exception as e:  # noqa: BLE001
    ok, error, ws = False, f"{type(e).__name__}: {e}", []
ws = [{k: w.get(k) for k in ("id", "app_id", "title", "x", "y", "width", "height", "frame", "focused", "mapped", "sandbox")}
      for w in ws if isinstance(w, dict)]
print(json.dumps({"ok": ok, "error": error, "windows": ws} if checked else ws))
"""

# G8 (task T519, os/docs/apps.md): what apps/files.bst and apps/system-apps.bst
# install, read as root before the session starts. The three session files
# and the icon are compared, byte for byte, with what the image's own copy of the
# framework's command (kit-react.mjs service-files, the launcher's bundle of
# the same commit) writes for the installed app now, from its declaration
# and its installed icon (the app's folder has no drawing in it); then their modes and
# owners, the drop-in and the link that start Files at sign-in, the list of
# system apps, and the desktop entry's validation. key=value lines.
G8_FILES_STATIC = r"""a=/usr/lib/rouge/apps/files; u=/usr/lib/systemd/user; id=com.rougeos.Files; unit=app-$id.service
icon=/usr/share/icons/hicolor/scalable/apps/$id.svg
out=/run/g7/service-files; src=/run/g7/files-app; rm -rf "$out" "$src"; mkdir -p "$out" "$src"
cp "$a/package.json" "$src/"; cp "$icon" "$src/icon.svg"
( cd "$src" && env -i PATH=/usr/bin:/bin /usr/bin/node /usr/lib/rouge/kit/kit-react.mjs service-files \
    --installed "$a" --out "$out" ) > /run/g7/service-files.log 2>&1; echo "generated=$?"
echo "generated_files=$(cd "$out" && find . -type f | sort | tr '\n' ' ')"
same() { cmp -s "$out/$1" "$2" && echo yes || echo no; }
echo "same_desktop=$(same applications/$id.desktop /usr/share/applications/$id.desktop)"
echo "same_bus=$(same dbus-1/services/$id.service /usr/share/dbus-1/services/$id.service)"
echo "same_unit=$(same systemd/user/$unit $u/$unit)"
echo "same_icon=$(same icons/hicolor/scalable/apps/$id.svg "$icon")"
echo "mode_desktop=$(stat -c '%a %U:%G' /usr/share/applications/$id.desktop 2>&1)"
echo "mode_bus=$(stat -c '%a %U:%G' /usr/share/dbus-1/services/$id.service 2>&1)"
echo "mode_unit=$(stat -c '%a %U:%G' $u/$unit 2>&1)"
echo "mode_icon=$(stat -c '%a %U:%G' "$icon" 2>&1)"
echo "dropins=$(ls $u/$unit.d 2>/dev/null | tr '\n' ' ')"
echo "follows=$(grep -c -x -e After=graphical-session.target -e PartOf=graphical-session.target $u/$unit)"
echo "wants=$(readlink $u/graphical-session.target.wants/$unit 2>&1)"
echo "app=$(ls "$a" "$a/dist" 2>&1 | tr '\n' ' ')"
echo "list=$(grep -v '^#' /usr/lib/rouge/system-apps.list 2>&1 | grep -v '^$' | tr '\n' ' ')"
echo "mode_list=$(stat -c '%a %U:%G' /usr/lib/rouge/system-apps.list 2>&1)"
v=$(desktop-file-validate /usr/share/applications/$id.desktop 2>&1); echo "validate=$? $(printf '%s' "$v" | tr '\n' ' ' | cut -c1-300)"
echo "--- the generator's output"; cut -c1-200 /run/g7/service-files.log | head -5
for f in /usr/share/applications/$id.desktop /usr/share/dbus-1/services/$id.service $u/$unit; do
  echo "--- $f"; cut -c1-200 "$f" 2>&1 | grep -v '^#'
done
"""

# G8's temporary folders (T657, files/presets/50-rouge-app-tmp.conf), as the
# user: two apps more, one whose name holds an escaped "-" and one that the
# first starts through the user's manager; then, for each app-*.service, a
# line `unit|NAME|PrivateTmp|its main process's TMPDIR|that folder's mode,
# owner and type`; then the two stopped, and what is left of their folders.
# And what a start of the second one does besides its program, as
# `start|Restart|ExecCondition, ExecStartPre and ExecStartPost`: nothing in
# the image may add to it, or the document an app is opened with is opened
# twice (kit T625, which starts apps under such names).
G8_TMP = r"""T=$XDG_RUNTIME_DIR/app-tmp
systemd-run --user --quiet --collect --slice=app.slice --unit='app-org.example.t\x2dmp@1.service' \
  sh -c 'systemd-run --user --quiet --collect --slice=app.slice --unit=app-org.example.kid@1.service sleep 120; exec sleep 120'
sleep 2
systemctl --user list-units --plain --no-legend --state=active 'app-*.service' | awk '{print $1}' | while read -r n; do
  p=$(systemctl --user show -P MainPID "$n")
  d=$(tr '\0' '\n' < "/proc/$p/environ" | sed -n 's/^TMPDIR=//p')
  printf 'unit|%s|%s|%s|%s\n' "$n" "$(systemctl --user show -P PrivateTmp "$n")" "$d" "$(stat -c '%a %U %F' "$d" 2>&1)"
done
k=app-org.example.kid@1.service
printf 'start|%s|%s\n' "$(systemctl --user show -P Restart $k)" \
  "$(systemctl --user show -P ExecCondition -P ExecStartPre -P ExecStartPost $k | tr -d '\n')"
systemctl --user stop 'app-org.example.t\x2dmp@1.service' app-org.example.kid@1.service
echo "left=$(ls -A "$T" | grep -c '^app-org[.]example[.]')"
"""

# G8's opens (apps T557, T576): Files' saved windows, read from its own
# database (apps/files/src/windowState.ts at the pin: the table open_windows,
# one row a window, its folder `path` relative to Files' Home, $HOME/user)
# with Node's SQLite, as the user. A running app keeps the file for itself
# (T1694), so a copy is read: the log first, so that what goes from it into
# the database meanwhile is in one of the two. One JSON line: {"ok": true,
# "rows": [{"key", "path"}]}, or {"ok": false, "error"}.
G8_ROWS = r"""import { copyFileSync, existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
const into = mkdtempSync(join(tmpdir(), "g8-rows-"));
try {
  const [from, copy] = [process.argv[2], join(into, "windows.sqlite")];
  if (existsSync(`${from}-wal`)) copyFileSync(`${from}-wal`, `${copy}-wal`);
  copyFileSync(from, copy);
  const db = new DatabaseSync(copy);
  const rows = db.prepare("SELECT window_key AS key, path, selected FROM open_windows ORDER BY rowid").all();
  db.close();
  console.log(JSON.stringify({ ok: true, rows: rows.map(r => ({ key: String(r.key), path: String(r.path), selected: String(r.selected) })) }));
} catch (e) {
  console.log(JSON.stringify({ ok: false, error: String((e && e.message) || e).slice(0, 300) }));
}
rmSync(into, { recursive: true, force: true });
"""


def g8_folders(v, u, checks, ev, modes=("launcher", "session")):
    """G8's part on the folders of an app of the image (T756), all of it in
    os/tests/app-folders-guest.py: the launcher alone, then the session's apps;
    and, when asked, the reserved folder with the account full (T2062)."""
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "app-folders-guest.py"), "/run/g7/app-folders-guest.py")
    for mode in modes:
        t0 = time.time()
        _, o = v.run(f"python3 -I /run/g7/app-folders-guest.py {mode} {u} 2>&1 | tail -1", timeout=600 if mode == "full" else 300)
        try:
            r = json.loads(o.strip().splitlines()[-1])
        except (ValueError, IndexError):
            r = {"checks": {}, "seen": o[-1500:]}
        checks[f"app folders, {mode}: the guest script answered"] = bool(r["checks"])
        checks.update({f"app folders: {k}": ok for k, ok in r["checks"].items()})
        ev.append(f"--- app folders, {mode}, in {round(time.time() - t0, 1)} s\n{json.dumps(r['seen'], indent=1)}")


def g8_gio_mime(out, kind):
    """`gio mime KIND`, as glib 2.88's gio/gio-tool-mime.c prints it: with a
    default, `Default application for “KIND”: ID`, then `Registered
    applications:` and a tab-indented ID a line (or `No registered
    applications`), then the same for `Recommended applications:`; with none,
    the one line `No default applications for “KIND”`. Returns (the default's
    id, the registered ids), or (None, None) for any other text."""
    lines = out.splitlines()
    m = re.fullmatch(r"Default application for “" + re.escape(kind) + r"”: (\S+)", lines[0]) if lines else None
    if not m:
        return None, None
    rest, registered = lines[1:], []
    if rest[:1] == ["Registered applications:"]:
        rest = rest[1:]
        while rest and rest[0].startswith("\t") and rest[0].strip():
            registered.append(rest.pop(0).strip())
    elif rest[:1] == ["No registered applications"]:
        rest = rest[1:]
    else:
        return None, None
    if not rest or rest[0] not in ("Recommended applications:", "No recommended applications"):
        return None, None
    return m.group(1), registered


# G10 (task T591, kit T584): a sandboxed app's launch to an app of ours is
# refused. Run by bash inside the tests' own Flatpak app (flatpak-repo.sh's
# com.rougeos.test.Wayland, whose runtime holds bash and gdbus), its script
# on standard input: the session bus policy its /.flatpak-info holds, one
# `policy: ` line each, then gdbus's call of Activate on com.rougeos.Files
# with an empty platform-data dictionary (typed, so that gdbus needs no
# introspection to build it), its output, and `gdbus=<status>`.
G10_SANDBOX = r"""p=
while IFS= read -r l; do
  case "$l" in "[Session Bus Policy]") p=1; continue ;; "["*) p= ;; esac
  [ -n "$p" ] && [ -n "$l" ] && echo "policy: $l"
done < /.flatpak-info
gdbus call --session --timeout 20 --dest com.rougeos.Files --object-path /com/rougeos/Files \
  --method org.freedesktop.Application.Activate '@a{sv} {}' 2>&1
echo "gdbus=$?"
"""


def g12_starts(v, uid, mgr, rcrun, checks, ev):
    """G12's one step: G12_OPENER, and what it said."""
    t0 = time.time()
    with tempfile.NamedTemporaryFile("w", suffix=".sh", delete=False) as t:
        t.write(G12_OPENER)
    push_file(v, t.name, "/run/g7/g12-opener.sh")
    os.unlink(t.name)
    rc, o = rcrun(f"chmod 644 /run/g7/g12-opener.sh; {mgr} systemd-run --user --wait --pipe --quiet --collect "
                  f"--slice=app.slice --unit=app-org.example.opener@1.service bash /run/g7/g12-opener.sh", timeout=240, lines=40)
    ev.append(f"--- the opener (rc {rc}), in {round(time.time() - t0, 1)} s\n{o}")
    f = dict(re.findall(r"^(\w+)=(.*)$", o, re.M))
    checks["it is as an app of the image is"] = f.get("group", "").endswith("/app-org.example.opener@1.service")
    checks["a Flatpak app started from it: a scope of its own, and the permission it asks for"] = (
        re.search(r"/app-flatpak-com\.rougeos\.test\.Wayland-\d+\.scope$", f.get("inside", "")) is not None
        and "wayland" in f.get("sockets", "").split(";") and "Nothing is granted" not in o)
    checks["a file in its TMPDIR, handed to that app, is read there"] = (
        re.fullmatch(rf"/run/user/{uid}/doc/[^/]+/note\.txt", f.get("given", "")) is not None and f.get("read") == "the-note")
    checks["our own services know it for the person's program"] = f.get("service") == f"{uid} user"
    checks["Podman has the person's id and range, from it and outside it"] = (
        f.get("podman_in_app") == "2" and f.get("podman_outside") == "2")


def g14_picture(v, user, checks, ev, asked_to_crash):
    """G14: os/tests/now-playing-guest.py, with the tests' Flatpak app that G10 installed."""
    t0 = time.time()
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "now-playing-guest.py"), "/run/g7/now-playing-guest.py")
    _, o = v.run(f"python3 -I /run/g7/now-playing-guest.py {user} com.rougeos.test.Wayland 2>&1 | tail -1", timeout=300)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(f"in {round(time.time() - t0, 1)} s\n" + json.dumps(r["seen"], indent=1)[:20000])
        asked_to_crash.update(r["seen"].get("a crash", {}).get("killed", []))
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        ev.append(f"no result from the guest:\n{o[-3000:]}")


def g18_awake(v, user, checks, ev):
    """G18: os/tests/awake-guest.py, with the tests' Flatpak app that G10 installed. The piece of
    the shell that it reads was put in the machine's folder before the session."""
    t0 = time.time()
    _, o = v.run(f"python3 -I /run/g7/awake-guest.py {user} com.rougeos.test.Wayland 2>&1 | tail -1", timeout=300)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(f"in {round(time.time() - t0, 1)} s\n" + json.dumps(r["seen"], indent=1)[:20000])
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        ev.append(f"no result from the guest:\n{o[-3000:]}")


def g19_compositor(v, user, checks, ev):
    """G19: os/tests/compositor-guest.py, beside now-playing-guest.py that G14 put there, with the
    tests' Flatpak app that G10 installed."""
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "compositor-guest.py"), "/run/g7/compositor-guest.py")
    t0 = time.time()
    _, o = v.run(f"python3 -I /run/g7/compositor-guest.py {user} com.rougeos.test.Wayland 2>&1 | tail -1", timeout=300)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(f"in {round(time.time() - t0, 1)} s\n" + json.dumps(r["seen"], indent=1)[:20000])
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        ev.append(f"no result from the guest:\n{o[-3000:]}")


def g21_offered(v, user, checks, ev):
    """G21: os/tests/offered-guest.py, with the list and what it reads beside what G14 and G19 put there."""
    here = os.path.dirname(os.path.abspath(__file__))
    for name in ("offered-guest.py", "offered_globals.py", "offered-globals"):
        push_file(v, os.path.join(here, name), f"/run/g7/{name}")
    t0 = time.time()
    _, o = v.run(f"python3 -I /run/g7/offered-guest.py {user} com.rougeos.test.Wayland 2>&1 | tail -1", timeout=300)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(f"in {round(time.time() - t0, 1)} s\n" + json.dumps(r["seen"], indent=1)[:20000])
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        ev.append(f"no result from the guest:\n{o[-3000:]}")


def g10_answer(out):
    """What gdbus said of the sandboxed call (G10): (its status, the D-Bus
    error's name, its message, the policy lines). gdbus prints a call's
    error as `Error: GDBus.Error:NAME: MESSAGE`; any other shape, or more
    than one such line, gives no name."""
    status = re.findall(r"^gdbus=(\d+)$", out, re.M)
    errors = re.findall(r"^Error: GDBus\.Error:([A-Za-z_][A-Za-z0-9_.]*): (.*)$", out, re.M)
    policy = re.findall(r"^policy: (.*)$", out, re.M)
    name, message = errors[0] if len(errors) == 1 else (None, None)
    return (int(status[0]) if len(status) == 1 else None), name, message, policy


# G12 (task T657): what an app of the image can start. Run as the user in a
# unit with an app's name, so with the image's drop-in for apps
# (files/presets/50-rouge-app-tmp.conf): the tests' Flatpak app and the
# permission it asks for, a temporary file handed to it through the document
# portal, the example service's word on who calls, and Podman's ids. With
# PrivateTmp=yes in that drop-in the first and the last of these fail (seen
# in base run 51312656938).
G12_OPENER = r"""app=com.rougeos.test.Wayland
echo "group=$(cut -d: -f3 /proc/self/cgroup)"
flatpak run --command=bash $app -c 'echo "inside=$(</proc/self/cgroup)"
while IFS= read -r l; do case "$l" in sockets=*) echo "$l" ;; esac; done < /.flatpak-info' 2>&1
echo the-note > "$TMPDIR/note.txt"
flatpak run --file-forwarding --command=bash $app -c 'echo "given=$1"; read -r l < "$1"; echo "read=$l"' sh @@ "$TMPDIR/note.txt" @@ 2>&1
python3 - <<'P'
import json, socket
s = socket.socket(socket.AF_UNIX); s.settimeout(15); s.connect("/run/rouge-example/socket")
s.sendall(b'{"method":"org.rouge.Example.Count","parameters":{}}\0')
b = b""
while not b.endswith(b"\0"):
    d = s.recv(4096)
    if not d: break
    b += d
r = json.loads(b[:-1] or b"{}").get("parameters", {})
print(f"service={r.get('uid')} {r.get('class')}")
P
ranges() { t=$(cat); echo "$t" >&2; echo "$t" | grep -cE '^ *[0-9]+ +[0-9]+ +[0-9]+$'; }
echo "podman_in_app=$(podman unshare cat /proc/self/uid_map 2>&1 | ranges)"
echo "podman_outside=$(systemd-run --user --wait --pipe --quiet --collect --unit=g12-outside.service podman unshare cat /proc/self/uid_map 2>&1 | ranges)"
"""


G10_SANDBOXED = ("com.rougeos.Launch.Sandboxed",
                 "a sandboxed app cannot launch another app this way; it opens files through the portal")


# G9 (task T571): the framework's helper for system values, kit-system
# (kit/system.bst; kit/system/README.md). `system.py static`, as root: where
# the launcher's KIT_ADDON puts the native module (read from /usr/bin/kit-react
# itself), the helper beside it, its mode and owner, its file capabilities
# (the xattr, and getcap with /usr/bin/newuidmap, which has one, so that an
# empty answer is a reading), what it links (ldd), and the sound server's
# two tools it runs. `system.py run FAMILY HELPER`, as the user: the helper
# started on pipes, its input held open, its first two lines with the
# seconds each came after the start (read for at most 5 s), then its input
# closed and its end waited for 3 s. One line of JSON each.
G9_SYSTEM = r"""import errno, json, os, re, select, stat, subprocess, sys, time


def static():
    r = {}
    try:
        text = open("/usr/bin/kit-react").read()
    except OSError as e:
        print(json.dumps({"error": f"/usr/bin/kit-react: {e}"}))
        return
    r["kit"] = re.findall(r'^KIT=(/\S+)$', text, re.M)
    r["addon"] = re.findall(r'^export KIT_ADDON="\$KIT/([^"/]+)"$', text, re.M)
    if len(r["kit"]) != 1 or len(r["addon"]) != 1:
        print(json.dumps(r))
        return
    h = r["helper"] = os.path.join(r["kit"][0], "kit-system")
    r["module_there"] = os.path.isfile(os.path.join(r["kit"][0], r["addon"][0]))
    try:
        st = os.lstat(h)
        r["regular"] = stat.S_ISREG(st.st_mode)
        r["mode"] = oct(st.st_mode & 0o7777)
        r["owner"] = [st.st_uid, st.st_gid]
        r["size"] = st.st_size
    except OSError as e:
        r["stat_error"] = str(e)
    try:
        os.getxattr(h, "security.capability", follow_symlinks=False)
        r["xattr_caps"] = "present"
    except OSError as e:
        r["xattr_caps"] = "none" if e.errno == errno.ENODATA else f"error: {e}"
    for key, cmd in (("getcap", ["getcap", h, "/usr/bin/newuidmap"]), ("ldd", ["ldd", h])):
        try:
            p = subprocess.run(cmd, capture_output=True, text=True, timeout=30)
            r[key] = [p.returncode, p.stdout[-2000:], p.stderr[-300:]]
        except (OSError, subprocess.SubprocessError) as e:
            r[key] = [-1, "", str(e)]
    r["tools"] = {t: os.path.isfile(t) and os.access(t, os.X_OK) for t in ("/usr/bin/pw-dump", "/usr/bin/wpctl")}
    print(json.dumps(r))


def run(family, helper):
    t0 = time.monotonic()
    try:
        p = subprocess.Popen([helper, family], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    except OSError as e:
        print(json.dumps({"error": str(e)}))
        return
    buf, lines, times = b"", [], []
    fd = p.stdout.fileno()
    while len(lines) < 2:
        left = t0 + 5 - time.monotonic()
        if left <= 0 or not select.select([fd], [], [], left)[0]:
            break
        chunk = os.read(fd, 65536)
        if not chunk:
            break
        buf += chunk
        while b"\n" in buf and len(lines) < 2:
            line, buf = buf.split(b"\n", 1)
            lines.append(line.decode("utf-8", "replace")[:2000])
            times.append(round(time.monotonic() - t0, 3))
    p.stdin.close()
    try:
        rc, ended = p.wait(timeout=3), True
    except subprocess.TimeoutExpired:
        p.kill()
        rc, ended = p.wait(), False
    err = p.stderr.read().decode("utf-8", "replace")[-600:]
    print(json.dumps({"lines": lines, "times": times, "rc": rc, "ended": ended, "stderr": err}))


if sys.argv[1] == "static":
    static()
else:
    run(sys.argv[2], sys.argv[3])
"""

# What kit-system may link (G9): glibc's libc, libm and loader, the kernel's
# vDSO, and GCC's unwinder (libgcc_s, which Rust's standard library links,
# as the native module does). No libdbus, nothing of PipeWire's.
G9_LINKS = {"linux-vdso.so.1", "libc.so.6", "libm.so.6", "libgcc_s.so.1",
            "ld-linux-x86-64.so.2", "ld-linux-aarch64.so.1"}
G9_TIMES = ("timeToEmpty", "timeToFull", "health", "chargeCycles")


def g9_links(ldd_out):
    """The libraries ldd names (the loader by its file name), or None for a
    reading that is not one: no output, or a library not found."""
    names = []
    for line in ldd_out.splitlines():
        line = line.strip()
        if not line:
            continue
        if "not found" in line:
            return None
        names.append(os.path.basename(line.split()[0]))
    return names or None


def g9_first(lines, family):
    """The helper's protocol line, exactly."""
    try:
        o = json.loads(lines[0]) if lines else None
    except ValueError:
        return False
    # The integer 1 as the helper prints it. Python holds true and 1.0 equal
    # to it: true fails the package's strict comparison, and 1.0 is refused
    # here as a line the helper never writes (the package would take it).
    return (isinstance(o, dict) and set(o) == {"protocol", "family"} and type(o["protocol"]) is int
            and o["protocol"] == 1 and o["family"] == family)


def g9_battery(line):
    """'none' for the no-battery line, 'battery' for a battery's line of the
    right shape, else '' (noService, unknown, or anything malformed)."""
    try:
        o = json.loads(line)
    except (TypeError, ValueError):
        return ""
    if not isinstance(o, dict) or set(o) != {"source", "state", "value"} or o["source"] != "power.battery" \
            or o["state"] != "value" or not isinstance(o["value"], dict):
        return ""
    val = o["value"]
    if set(val) != {"isPresent", "percentage", "state", "warning", *G9_TIMES}:
        return ""

    def num(x):
        return x is None or (isinstance(x, (int, float)) and not isinstance(x, bool) and x > 0)
    if val["isPresent"] is False:
        return "none" if all(val[k] is None for k in ("percentage", "state", "warning", *G9_TIMES)) else ""
    pc = val["percentage"]
    if (val["isPresent"] is True and (pc is None or (isinstance(pc, (int, float)) and not isinstance(pc, bool) and 0 <= pc <= 100))
            and val["state"] in (None, "charging", "discharging", "empty", "full", "notCharging")
            and val["warning"] in (None, "none", "low", "critical", "action")
            and all(num(val[k]) for k in G9_TIMES)):
        return "battery"
    return ""


def g9_sound(line):
    """'noService', 'none' (no default output), 'output' (the default
    output's values, each of its type or null), else ''."""
    try:
        o = json.loads(line)
    except (TypeError, ValueError):
        return ""
    if not isinstance(o, dict) or o.get("source") != "sound.output":
        return ""
    if o == {"source": "sound.output", "state": "noService"}:
        return "noService"
    if set(o) != {"source", "state", "value"} or o["state"] != "value" or not isinstance(o["value"], dict):
        return ""
    val = o["value"]
    if set(val) != {"isPresent", "name", "volume", "isMuted"}:
        return ""
    if val["isPresent"] is False:
        return "none" if all(val[k] is None for k in ("name", "volume", "isMuted")) else ""
    vol = val["volume"]
    if (val["isPresent"] is True and (val["name"] is None or isinstance(val["name"], str))
            and (vol is None or (isinstance(vol, (int, float)) and not isinstance(vol, bool) and vol >= 0))
            and (val["isMuted"] is None or isinstance(val["isMuted"], bool))):
        return "output"
    return ""

# The design's window radius in points (T450): a framed window's corners,
# which G7 reads from the screen at the second demo window's lower corners.
# Before T450 the compositor's frame used 10, and no picture showed it.
G7_FRAME_RADIUS = 18

# Ours' control socket for the console switch (T443): `return.py frames`:
# the frame log's drawn and flips, or the error, asked with a 5 s limit;
# `return.py picture OUT`: the socket's picture (PNG, RGBA) written to OUT;
# `return.py compare A B RECTS`: the two pictures' mean difference of RGB in
# the rectangles (a JSON list of [x, y, w, h]), and the share of their pixels
# that differ by more than 24 in a channel.
G7_RETURN = """import json, os, socket, struct, sys, zlib
rt = os.environ.get("XDG_RUNTIME_DIR", "")
def ask(cmd, timeout):
    names = sorted(n for n in os.listdir(rt) if n.startswith("wayland-") and n.endswith(".control"))
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(timeout)
    s.connect(os.path.join(rt, names[0]))
    s.sendall(json.dumps({"cmd": cmd}).encode() + b"\\n")
    d = b""
    while b"\\n" not in d:
        c = s.recv(65536)
        if not c:
            break
        d += c
    head, _, rest = d.partition(b"\\n")
    r = json.loads(head)
    n = r.get("bytes") if isinstance(r, dict) else None
    while n and len(rest) < n:
        c = s.recv(1 << 20)
        if not c:
            break
        rest += c
    return r, rest
def load(path):
    d = open(path, "rb").read()
    i, idat = 8, b""
    while i < len(d):
        n, t = struct.unpack(">I4s", d[i:i + 8])
        c = d[i + 8:i + 8 + n]
        i += 12 + n
        if t == b"IHDR":
            w, h = struct.unpack(">II", c[:8])
        elif t == b"IDAT":
            idat += c
    raw, bpp = zlib.decompress(idat), 4
    stride, out, prev, o = w * bpp, bytearray(), bytearray(w * bpp), 0
    for _ in range(h):
        f, line = raw[o], bytearray(raw[o + 1:o + 1 + stride])
        o += 1 + stride
        if f == 2:
            line = bytearray((a + b) & 255 for a, b in zip(line, prev))
        elif f in (1, 3, 4):
            for x in range(stride):
                a = line[x - bpp] if x >= bpp else 0
                b = prev[x]
                if f == 1:
                    line[x] = (line[x] + a) & 255
                elif f == 3:
                    line[x] = (line[x] + (a + b) // 2) & 255
                else:
                    c = prev[x - bpp] if x >= bpp else 0
                    pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                    line[x] = (line[x] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        out += line
        prev = line
    return w, h, out
try:
    if sys.argv[1] == "frames":
        r, _ = ask("frames", 5)
        f = r.get("frames", {}) if isinstance(r, dict) else {}
        print(json.dumps({"drawn": f.get("drawn"), "flips": f.get("flips")} if r.get("ok") else {"error": r.get("error")}))
    elif sys.argv[1] == "picture":
        r, png = ask("picture", 20)
        if r.get("ok"):
            open(sys.argv[2], "wb").write(png[:r["bytes"]])
        print(json.dumps({k: r.get(k) for k in ("ok", "width", "height", "bytes", "error")}))
    else:
        (wa, ha, a), (wb, hb, b) = load(sys.argv[2]), load(sys.argv[3])
        tot = n = far = 0
        for x0, y0, rw, rh in json.loads(sys.argv[4]):
            for y in range(y0, min(y0 + rh, ha, hb)):
                for x in range(x0, min(x0 + rw, wa, wb)):
                    i, j = (y * wa + x) * 4, (y * wb + x) * 4
                    ds = [abs(a[i + k] - b[j + k]) for k in range(3)]
                    tot += sum(ds)
                    n += 1
                    far += max(ds) > 24
        print(json.dumps({"size": [wa, ha, wb, hb], "pixels": n, "mean": round(tot / 3 / n, 2) if n else None,
                          "far": round(far / n, 4) if n else None}))
except Exception as e:  # noqa: BLE001
    print(json.dumps({"error": repr(e)[:300]}))
"""

# An app's inspect interface (kit/docs/backend.md, "The inspect interface").
# `spelling.py SOCK marks`: the text fields that hold words marked as
# misspelled; `SOCK node ID`: one node of the tree (role, value, bounds in
# window points); `SOCK window`: what draws the window (drawnOn: on, gpu,
# why; T042).
G7_SPELLING = """import json, socket, sys
def ask(op):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(10)
    s.connect(sys.argv[1])
    s.sendall(json.dumps(op).encode() + b"\\n")
    d = b""
    while not d.endswith(b"\\n"):
        c = s.recv(65536)
        if not c:
            break
        d += c
    return json.loads(d).get("ok")
out = []
def walk(n, keep):
    if isinstance(n, dict):
        if keep(n):
            out.append({k: n.get(k) for k in ("id", "role", "value", "bounds", "misspelled")})
        for c in n.get("children") or []:
            walk(c, keep)
    elif isinstance(n, list):
        for c in n:
            walk(c, keep)
if sys.argv[2] == "window":
    print(json.dumps((ask({"op": "window"}) or {}).get("drawnOn")))
    sys.exit(0)
if sys.argv[2] == "node":
    walk(ask({"op": "tree"}), lambda n: n.get("id") == sys.argv[3])
elif sys.argv[2] == "textboxes":
    walk(ask({"op": "tree"}), lambda n: n.get("role") == "textbox")
else:
    walk(ask({"op": "tree"}), lambda n: bool(n.get("misspelled")))
print(json.dumps(out))
"""


def launcher_steps(state, press, shot, app, name):
    """G7's step on the launcher (T972), its keys pressed on the machine's own
    keyboard. `state` reads os/tests/launcher-guest.py, `press` takes key
    names in order, True down and False up, `shot` takes a picture's name.
    `app`, found by typing `name`, runs with no window. Then the tests' Flatpak
    app, installed for the person and not running (T1284). Returns the checks,
    the evidence, and the times from the key to the panel's first frame."""
    checks, seen = {}, []

    def until(ok, seconds=15):
        end = time.time() + seconds
        while True:
            s = state()
            with contextlib.suppress(KeyError, TypeError):
                if ok(s):
                    return s, True
            if time.time() >= end:
                return s, False
            time.sleep(0.25)

    def ids(s):
        return sorted(w["id"] for w in s.get("windows") or [])

    def keyboard(s):
        return [w["id"] for w in s.get("windows") or [] if w["focused"]]

    def times(s):
        return (s.get("launcher") or {}).get("shown_us") or []

    def strokes(*names):
        press([(n, down) for n in names for down in (True, False)])

    def the_key():
        press([("meta_l", True), ("spc", True), ("spc", False), ("meta_l", False)])

    def is_kept(s):
        """Off the screen, with a picture, and no press waits for it."""
        now = s["launcher"]
        return now["surface"] and now["ready"] and not now["open"] and not now["waits"]

    def note(what, s):
        seen.append(f"{what}: {json.dumps(s)}")

    first, ok = until(is_kept, 60)
    checks["the launcher's panel is kept ready, off the screen, before its key"] = ok
    note("before the key", first)
    if not ok:
        # The key would go to a window, and the name after it.
        return checks, seen, []
    count = len(times(first))

    the_key()
    s, ok = until(lambda s: s["launcher"]["open"] and len(times(s)) == count + 1 and not keyboard(s))
    checks["Command-Space opens the launcher: its picture on the screen, and no window has the keyboard"] = ok
    note("Command-Space", s)
    shot("G7-launcher")
    strokes("esc")
    s, ok = until(lambda s: is_kept(s) and keyboard(s) == keyboard(first))
    checks["Escape closes it: the same windows, and the keyboard where it was"] = ok and ids(s) == ids(first)
    note("Escape", s)

    the_key()
    s, ok = until(lambda s: s["launcher"]["open"] and len(times(s)) == count + 2)
    strokes(*name)
    time.sleep(1)
    shot("G7-launcher-typed")
    strokes("ret")
    s, opened = until(lambda s: is_kept(s) and any(w["app_id"] == app and w["focused"] for w in s["windows"]), 60)
    checks["a name typed and Return: that app's window opens with the keyboard, and the panel is gone"] = ok and opened
    note(f"{name!r} typed and Return", s)

    the_key()
    s2, ok = until(lambda n: n["launcher"]["open"] and len(times(n)) == count + 3 and not keyboard(n))
    the_key()
    s2, closed = until(lambda n: is_kept(n) and keyboard(n) == keyboard(s))
    checks["Command-Space again closes it, with nothing left over"] = ok and closed and ids(s2) == ids(s) and bool(keyboard(s))
    note("Command-Space twice", s2)

    def is_sandboxed(w):
        return (w["sandbox"] or {}).get("app") == "com.rougeos.test.Wayland"

    def started(name, opening):
        """The launcher opened, `name` typed there and Return; the reading in
        which the panel is gone and a new window of the Flatpak app is there."""
        the_key()
        was, ok = until(lambda s: s["launcher"]["open"] and len(times(s)) == count + opening)
        before = set(ids(was))
        strokes(*name)
        time.sleep(1)
        shot(f"G7-launcher-{name}")
        entered = time.time()
        strokes("ret")

        def new(n):
            return [w for w in n.get("windows") or [] if is_sandboxed(w) and w["id"] not in before]
        n, opened = until(lambda n: is_kept(n) and new(n), 60)
        note(f"{name!r} typed and Return, {round(time.time() - entered, 2)} s after that Return", n)
        return n, ok and opened, new, entered

    # An app that does nothing with its token: no window has the keyboard until
    # the compositor's wait for one is over (desktop/compositor/src/opening.rs,
    # OPENING, 5 s); then the window that had it has it again.
    n, opened, new, entered = started("quagga", 4)
    checks["an installed Flatpak app's name typed and Return: a window of that app opens from its sandbox, and the panel is gone"] = opened

    def is_given_back(n):
        had = [w for w in n["windows"] if w["focused"] and w["active"]]
        return len(had) == 1 and had[0]["app_id"] == app and bool(new(n))
    s4, back = until(is_given_back, max(0, entered + 8 - time.time()))
    checks["an app that ignores its token: within 8 s of that Return the window that had the keyboard has it again, and the new one has not"] = opened and back
    note(f"{round(time.time() - entered, 2)} s after that Return", s4)

    # One that presents it, as GTK, Qt and the browsers do: its window has the
    # keyboard as it opens.
    n, opened, new, _ = started("zebra", 5)

    def has_it(n):
        had = [w["id"] for w in n["windows"] if w["focused"] and w["active"]]
        return len(had) == 1 and had == [w["id"] for w in new(n)]
    s5, has = until(lambda n: has_it(n), 1)
    checks["an app that presents its token: its window has the keyboard as it opens"] = opened and has
    note("within 1 s of its window", s5)
    if (s2.get("launcher") or {}).get("open"):
        strokes("esc", "esc")
    return checks, seen, [round(t / 1000) for t in times(s2)[count:]]


# X1 to X3, recorded from G7's machine at the end of G8's second session (task T919): the ID, its
# title and its pass criterion. os/tests/x11-guest.py holds the checks.
X11_TESTS = {
    "X1": ("Two X11 apps at once, each on a server of its own, see neither each other's windows nor keys",
           "Two stand-ins for Flatpak each make a security context and a scope and start their socket. No server before "
           "the first connection; then each has its own Xwayland and satellite and its window is the app's to the "
           "compositor. A key on the machine's keyboard reaches the one in front only, neither server lists the other's "
           "window, a key faked on the one without the keyboard is not on the other; the two share no namespace, and "
           "each program sees no file, process or control group but its own, under no-new-privileges and a filter, "
           "with /run read-only; folders 0700, socket 0600; no abstract socket, no authority file."),
    "X2": ("Ending an app's scope leaves no X server behind",
           "The app's scope ends: its satellite, Xwayland, socket, folder and units are gone within 10 s, none of them "
           "as failed, and the other app's server goes on; after the second, no X process is left. A server killed under "
           "its app is not started again by a new connection, its socket goes and the other app's server is untouched. A "
           "scope that ends before anything connected leaves nothing."),
    "X3": ("Without the app's security context no X server starts",
           "With no app asking there is no process and no socket, and no DISPLAY in the session. Without the context's "
           "socket, or with no scope, the socket does not start; with the session's own socket in its place the check "
           "refuses and no server starts; a start's folder that is there already is left as it is. Each case on its own "
           "instance, what it leaves looked at before the next."),
}


def last_words(v, unit):
    """What a program of the session that ended too early leaves to read (T1583,
    T863). `unit` is its service in the user's manager, or the start of its
    name for one with an instance. Of each such service: its core dumps (when,
    by which signal, as what; their stacks are `crashes`') and the last lines of the processes that dumped;
    then its own lines among the manager's, which say its result and its exit
    status (none of an end means status 0), and those of the session's unit."""
    _, t = v.run("n=0; for u in $(for f in USER_UNIT _SYSTEMD_USER_UNIT COREDUMP_USER_UNIT; do journalctl -q -F $f; done | "
                 f"sort -u | awk -v u='{unit}' 'index($0, u) == 1' | head -4); do n=1; echo \"-- $u\"; "
                 "journalctl -b -q COREDUMP_USER_UNIT=$u --no-pager -o verbose | grep -a -E "
                 "'^[A-Z][a-z]{2} 2|COREDUMP_(PID|SIGNAL_NAME|TIMESTAMP|CMDLINE|INVOCATION_ID)=' | cut -c1-240 | head -60; "
                 "for p in $(journalctl -b -q COREDUMP_USER_UNIT=$u -o cat --output-fields=COREDUMP_PID | head -3); do "
                 "echo \"-- last lines of $p\"; journalctl -b -q _PID=$p --no-pager -o short-precise | tail -15 | cut -c1-300; done; "
                 "echo '-- the unit and the session then'; journalctl -b -q --no-pager -o short-precise USER_UNIT=$u "
                 "+ _SYSTEMD_USER_UNIT=$u + UNIT=rouge-session@s1.service | tail -40 | cut -c1-300; done; "
                 f"[ $n = 1 ] || echo 'the journal has no unit {unit}'", timeout=60)
    return t.strip()


def cores_drive():
    """An empty drive for the cores of a machine's crashed programs: its file
    and QEMU's arguments for it."""
    path = os.path.join(A.work, "cores.raw")
    with open(path, "wb") as f:
        f.truncate(384 << 20)
    return path, ["-drive", f"file={path},format=raw,if=none,id=cores",
                  "-device", "virtio-blk-pci,drive=cores,serial=cores"]


# systemd-coredump may still be at work on the last one.
CORES_WRITTEN = ("for i in $(seq 60); do systemctl list-units -q --plain --state=activating,active "
                 "'systemd-coredump@*' | grep -q . || break; sleep 1; done")


def crashes(v, drive, asked, checks):
    """What the people's programs that crashed in this boot leave (task
    T1888): the text for the report, "none" with no crash, the cores of ours
    in OUT/cores (os/tests/crash-guest.py, which says which), and the check
    that none of ours crashed but those a test `asked` for, by process ID."""
    _, out = v.run(f"{CORES_WRITTEN}; journalctl -b -q -o cat "
                   "--output-fields=COREDUMP_PID MESSAGE_ID=fc2e22bc6ee647b6b90729ab34a250b1 | head -1", timeout=90)
    if not out.strip():
        checks["none of our programs crashed"] = True
        return "none"
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "crash-guest.py"), "/run/crash-guest.py")
    _, out = v.run("python3 -I /run/crash-guest.py /dev/disk/by-id/virtio-cores 2>&1", timeout=300)
    with contextlib.suppress(tarfile.ReadError), tarfile.open(drive) as tar:
        for m in tar:
            if m.isfile() and re.fullmatch(r"core-\d+\.zst", m.name):
                tar.extract(m, os.path.join(A.out, "cores"), filter="data")
    checks["none of our programs crashed"] = set(re.findall(r"^ours: (\d+)$", out, re.M)) <= asked
    return out


# `scale.py VALUE` asks the compositor for that scale, or "default", as the
# signed-in user (T361).
G7_SCALE = """import json, os, socket, sys
rt = os.environ["XDG_RUNTIME_DIR"]
s = socket.socket(socket.AF_UNIX)
s.settimeout(10)
s.connect(os.path.join(rt, sorted(n for n in os.listdir(rt) if n.startswith("wayland-") and n.endswith(".control"))[0]))
value = sys.argv[1] if sys.argv[1] == "default" else float(sys.argv[1])
s.sendall(json.dumps({"cmd": "set_scale", "scale": value}).encode() + b"\\n")
print(s.makefile().readline().strip())
"""


def g7_scale_and_back(windows, scale, checks, ev):
    """T361, on the windows that are up: at 1.5 one that no longer fits is
    fitted, and back at the screen's own scale each is where and as large as it
    was. `windows` lists them and `scale` asks for one."""
    def places():
        return {w["id"]: (w.get("x"), w.get("y"), w.get("width"), w.get("height")) for w in windows() if w.get("mapped")}

    def rest(want=None, seconds=30):
        """The places once two readings are the same, and equal `want` when it is given."""
        end, last = time.time() + seconds, None
        while True:
            time.sleep(2)
            now = places()
            if now and now == last and want in (None, now):
                return now
            last = now
            if time.time() >= end:
                return now

    before = rest()
    rc_up, up = scale("1.5")
    at_15 = rest()
    rc_down, down = scale("default")
    after = rest(before)
    ev.append(f"--- a change of scale to 1.5 and back (T361): before {before}; at 1.5 {at_15} (rc {rc_up}) {up[-300:]}; "
              f"back {after} (rc {rc_down}) {down[-300:]}")
    # Said, not judged: two windows side by side can still overlap by a pixel (T361, its second part).
    ev.append(f"--- places at 1.5 in the screen's pixels: {[(x * 1.5, y * 1.5) for x, y, _, _ in at_15.values() if x is not None]}")
    checks["a change of scale to 1.5 fits a window that no longer fits (T361)"] = (
        rc_up == 0 and '"ok":true' in up.replace(" ", "") and set(at_15) == set(before) and at_15 != before)
    checks["and back at the screen's own scale every window is where and as large as it was (T361)"] = (
        rc_down == 0 and bool(before) and after == before)


def t_play():
    """G7 (task T299): the dev/TEST image's play set (kit/play.bst) and the
    desktop's painter (kit/painter.bst) in a user's session with ours. The
    session opens one window of Tasks and one of the demo by itself
    (rouge-dev-apps.service); the development strip and the painter are
    pieces of the shell, started by ours; the opener the strip uses opens
    the Messages prototype and GTK's dialog, each as
    app-<id>@<random>.service in app.slice, and Files, the image's app,
    whose start hands its launch to the image's unit (G8, recorded from the
    same machine: Files started at sign-in with no window, and launches
    that reach it, task T519); a window taller than the screen
    is fitted above the strip (the compositor's placement, T120), with a
    shadow (T329); the strip is light beside light windows (T330); a
    misspelled word typed in a text field is marked (T317), and the keys
    typed are read back as its value; a window started with the GPU asked
    for is drawn on a GPU, a software one counting (drawnOn, T042), and
    what the shipped setting draws on is recorded; a double-click on Japanese
    words selects one word, through the system's ICU (T042); a framed
    window's lower corners have the design's radius (T450); the pointer
    shows our resize shape over a window's edge and the arrow over nothing
    (T312); our cursors are installed as the default Xcursor theme and
    named in the session's environment, and ours reads them to recognize a
    program's cursor pictures (T106); the menu bar is a piece of the shell
    along the top, and the session's first windows lie under it (T430); and the two windows the session opens by itself lie above the
    strip once its zone is in (T351: the strip's piece file says it
    reserves space; ours reports the session ready once that space counts
    in the layout, or at its bound, and a window placed before the space
    came is placed again when it does); and after a switch to the text
    console and back, ours answers, draws and flips again, and the screen
    shows the desktop again, not the console (T443; sleep is not covered).
    G9, from the same session (T571): the framework's helper for system
    values, kit-system, beside the native module with no privilege, linking
    glibc only, and answering for power and sound as the user. Then the
    opener made to fail:
    the session starts all the same and the unit is failed. Moving,
    resizing, maximizing and fullscreen are looked at by hand (T299's log),
    not here."""
    import random
    title = "The play set of the dev/TEST image: its windows open by themselves and from the strip's opener, framed by the painter"
    crit = ("No program of ours (the compositor, the framework's and the apps') crashes in the machine, but those the "
            "tests end themselves (G14's, and at the end Files, whose report must then hold a stack with a frame in node and "
            "one in kit_node_host.node, and whose core is beside the results; os/tests/crash-guest.py). While Files and a GTK window "
            "are up, a change of scale to 1.5 moves or resizes what no longer fits, and back at the screen's own scale every "
            "window is where and as large as it was (T361). `rouge-session start USER` succeeds; within 120 s our control socket lists a window of com.rougeos.Tasks and "
            "one of com.rougeos.Demo, each with its picture and run by an app-<its id>@<hex>.service of the user's manager in app.slice, and "
            "rouge-dev-apps.service has ended with result success; once ours' journal says the usable area is less than the "
            "whole output at both its top and its bottom (the menu bar's zone and the strip's are in, within 60 s) and the two windows have stayed still for 2 s, both their bottoms are at or above the "
            "strip's top line (read from G7-play.png), the strip's piece declaring that it reserves space (T351). The menu bar "
            "(a part of the desktop's one program, kit-react start --app /usr/lib/rouge/apps/shell, T430, T809) runs as the user, ours' child; in G7-play.png the "
            "column at a quarter of the screen's width is black from the top for 20 to 40 rows (the bar's bottom), and both windows' tops are at "
            "or under that bottom. Exactly one piece of shell.d reserves space along the top (ours' line for each piece's zone, "
            "read with the usable area it leaves), and every piece whose file says `reserves = yes` got its zone. "
            "The development strip (kit-react start --app "
            "/usr/lib/rouge/apps/dev-strip) and the painter (--app /usr/lib/rouge/apps/painter) run as the user, each "
            "ours' child, and ours' journal says it switched to the painter's set. Our cursor theme is there "
            "(/usr/share/icons/rouge, with its default cursor), /usr/share/icons/default/index.theme says Inherits=rouge, and "
            "the user's manager has XCURSOR_THEME=rouge and XCURSOR_SIZE=24, and ours' journal says 'cursor pictures: N frames of M "
            "cursors from /usr/share/icons/rouge' with N and M at least 1 (T106). A Messages window started as the "
            "user asking 980x1400 on the 1280x800 screen is listed within 60 s shorter than 1400, its top at or below "
            "0 and its bottom at or above the strip's top line (read from G7-play.png); with it open, the 8 by 20 pixels "
            "just right of its edge at 40% of its height are darker by at least 4% (mean of RGB, at most 0.96 of its value in G7-before-tall.png, "
            "dumped with Tasks and the demo closed just before the window opened: the same pixels without it), and "
            "ours' journal has no 'could not paint' line. The strip's colour is light (mean of RGB at least 150) and "
            "within 40 of Tasks' sidebar (the same chrome tone) in G7-play.png. Messages started as the user with its "
            "inspect interface and 'the wrnog word' typed on the VM's keyboard, with no press or focus given first (its field "
            "takes the focus as the window appears, T353): within 20 s its tree has a text field whose value reads "
            "'the wrong word' with no misspelled word (a text area corrects a typing slip as its word ends, kit T343); "
            "then ' qzxv end' is typed, and within 20 s one field's misspelled words are exactly ['qzxv'], with en_US, "
            "and its value reads 'the wrong word qzxv end' (what draws it under "
            "the shipped painter setting is recorded). The session's demo is closed and a second demo window opened (DEMO_TAB=text, framed by ours, its inspect interface, and "
            "RUNE_CPU_FIRST=off: the GPU asked for from the first frame, as kit's drawn-on.gpu check does) is listed within "
            "60 s; within 30 s its inspect window request's drawnOn reads gpu or gpu-software with the adapter named (T042); and after a click on its field ja-field (東京 five "
            "times), a double-click on the field's third ideograph and x typed on the VM's keyboard, the field reads 東京 "
            "five times with exactly one 東京 replaced by x, within 10 s (the system's ICU; T042). That window is 1000x680, so its "
            "lower edge lies above the strip: in G7-japanese.png each of its lower corners with no other window within 24 points "
            "reads a radius within 3 of G7_FRAME_RADIUS (18, T450), fitted to how far the outline is cut in its 10 lowest rows. With the pointer moved by the VM's USB tablet, the pixels "
            "that differ around it from a dump with the pointer far away (Tasks closed first, so that the screen has an empty "
            "place) read as the arrow (its hot spot near the top "
            "left) over the empty desktop, and as a resize shape of the edge's direction 2 points outside a framed window's edge "
            "(the band runs 4 outside to 3 inside the visible edge, T448); at the middle of the framed demo's right side, "
            "2 points inside its last pixel reads a resize shape and 5 points outside reads the arrow, "
            "with still no 'could not paint' line. The opener run as the user "
            "(/usr/libexec/rouge-dev/rouge-dev-app files, messages, gtk) exits 0 each time and, within 120 s, the "
            "control socket lists com.rougeos.Files, com.rougeos.prototypes.Messages and a window titled "
            "'A GTK 3 window'; Files is the image's unit app-com.rougeos.Files.service, active in app.slice (its start "
            "from the opener hands the launch to it: G8), the other two run by app-com.rougeos.prototypes.Messages@... and "
            "app-org.gnome.Zenity@... in app.slice. Then chvt 1, 2 s, chvt back to the session's VT, 3 s (T443): ours' control "
            "socket answers frames within 5 s, and 1 s later drawn and flips have both grown since before the switch; its "
            "picture matches the one before in the still areas (16 by 16 cells 40 points clear of every window, and the "
            "strip's row: mean difference of RGB at most 4, at most 2% of the pixels differing by more than 24 in a channel); "
            "QEMU's screendump of the scanout (G7-return.png) matches G7-opened.png in the same areas by the same measure, "
            "with under half of their pixels near black (the console's text screen is); and ours' journal has 'session "
            "taken back' and 'the first frame after the session's return is on the screen', and no 'page flip lost'. With the opener replaced by one that fails, `rouge-session start` "
            "still succeeds, ours and graphical-session.target are active and rouge-dev-apps.service is failed. In that session "
            "the launcher (T972): its panel is kept off the screen with a picture; Command-Space on the VM's keyboard puts it on the "
            "screen (ours counts its first frame) with the keyboard in no window, and Escape takes it away; 'files' typed there "
            "and Return opens a window of Files, which has the keyboard; Command-Space twice opens and closes it, with the same windows "
            "and the keyboard in the same one; 'quagga' typed there and Return opens a window of the tests' Flatpak app, installed for the person "
            "and not running, from its sandbox, by an entry whose client does nothing with its activation token: within 8 s of that Return "
            "the window of Files has the keyboard and is drawn active again, and the new one has not (T455); 'zebra' typed there, the "
            "same app by the entry whose client presents its token (T1397): its new window has the keyboard within 1 s of being there; "
            "with no variable naming Flatpak's folders (XDG_DATA_DIRS, FLATPAK_*) in any of the shell's programs (T1284); stop "
            "and sign-out exit 0. Before that sign-out the tests' Flatpak app is started beside Files and Files pressed; after it the person "
            "signs in again and the session is started (rouge-dev-apps.service masked): within 90 s, with nothing pressed, that app "
            "has one window again and Files one, in front of it and with the keyboard (T1806); then the logo key with W closes "
            "Files' window (T1796). A sandboxed app is given our emoji font for emoji, at its version; Files on a folder and a GTK window each stand with a line with an emoji and one without, pictured in G7-emoji.png (Files) and, once Files' window is closed, in G7-emoji-gtk.png (the tests' app ended too), to be looked at (T131). Recorded: the time from that key to the panel's first frame; pictures G7-launcher.png, G7-launcher-typed.png, G7-launcher-quagga.png, G7-launcher-zebra.png, G7-play.png, G7-fitted.png, G7-spelling.png, G7-japanese.png, G7-before-tall.png, G7-cursor-*.png, G7-opened.png and G7-return.png, the journal's 'could not paint' lines, and "
            "ours' lines on the session's pause and return")
    # G8, recorded from the same machine and session (task T519, D225,
    # os/docs/apps.md): Files, the first app of ours in the image.
    title8 = "Files, an app of the image: its generated files, its start at sign-in with no window, and launches that reach it"
    crit8 = ("Before the session, as root: the image's own framework command (node /usr/lib/rouge/kit/kit-react.mjs "
             "service-files --installed /usr/lib/rouge/apps/files, run in a folder with that app's package.json and its "
             "installed icon) exits 0 and writes exactly four "
             "files, each byte for byte the installed /usr/share/applications/com.rougeos.Files.desktop, "
             "/usr/share/dbus-1/services/com.rougeos.Files.service, /usr/lib/systemd/user/app-com.rougeos.Files.service "
             "and /usr/share/icons/hicolor/scalable/apps/com.rougeos.Files.svg, "
             "each root's and 644; the unit itself says After= and PartOf= graphical-session.target (T574), with no "
             "drop-in of the image's for it; "
             "graphical-session.target.wants/app-com.rougeos.Files.service links to ../app-com.rougeos.Files.service; "
             "/usr/lib/rouge/system-apps.list (root's, 644) names com.rougeos.Files and nothing else; "
             "desktop-file-validate accepts the desktop entry. After `rouge-session start`, within 60 s: "
             "app-com.rougeos.Files.service is active (running) in app.slice, its control group "
             ".../app.slice/app-com.rougeos.Files.service, not restarted, After= and PartOf= graphical-session.target and "
             "wanted by it; its main process runs kit-react.mjs start --app /usr/lib/rouge/apps/files with --windowless "
             "and owns com.rougeos.Files on the session bus (GetConnectionUnixProcessID), and no window of "
             "com.rougeos.Files is listed (every window reading G8 judges is one the control socket answered with its "
             "list, and a reading of no Files window also lists another window of the session, Tasks or the demo). Later in the session, still the same process and no window: an Activate "
             "(org.freedesktop.Application at /com/rougeos/Files, busctl, as the user) is answered, and within 30 s one "
             "window of com.rougeos.Files is listed while the bus owner and the unit's main process are still that "
             "process, the only one running Files; a second Activate is answered and leaves that one window, the same "
             "process; the strip's opener (rouge-dev-app files, a start that hands its launch to the unit) exits 0 and "
             "leaves the same. Before those launches, as the user: `gio mime inode/directory` exits 0 and prints, as "
             "glib's gio-tool-mime.c does, 'Default application for “inode/directory”: com.rougeos.Files.desktop', then "
             "'Registered applications:' with com.rougeos.Files.desktop among its tab-indented lines, then the "
             "recommended applications' heading (any other text fails); and `gio open /usr`, a folder outside Files' "
             "Home ($HOME/user), is refused by the framework (kit.opensWithin, T630): gio prints that "
             "this app opens only what is in Home and exits 2; read every 2 s for 10 s, "
             "no window of com.rougeos.Files is listed (each a checked reading that lists another window) while the "
             "same single process keeps the unit and the name. "
             "$HOME/apps/com.rougeos.Files/data is then the user's, mode 700. Its window is pressed, so that it has the "
             "keyboard. After `rouge-session stop`, within 15 s no Files process runs and its unit is neither active nor failed. In the next session "
             "(started again for G7's failing opener), once Files' unit is active, running and its main process owns the "
             "name (within 60 s): the window that was open at the first session's end is back within 60 s (T426), the only one of "
             "com.rougeos.Files, with the same row in Files' database and the keyboard; a press on its close button "
             "closes it, its row goes, and the same process goes on. Then a new folder $HOME/user/g8-open-<hex> made as the user; a checked reading lists no "
             "window of com.rougeos.Files; `gio open` of that folder exits 0, and within 30 s one window of "
             "com.rougeos.Files is listed, "
             "with the same main process owning the name, the only one running Files, and its restart count unchanged; "
             "and Files' database ($HOME/apps/com.rougeos.Files/data/windows.sqlite, table open_windows, a copy read with "
             "Node's SQLite as the user) holds exactly one row it did not hold before, whose path is g8-open-<hex>. "
             "The window's title is recorded, not judged. With that window there (T1326), one Open over the bus, by gdbus, "
             "of another new folder of Home and /usr together is answered com.rougeos.Launch.NotInHome, and 10 s later the "
             "same window, process and saved rows (path and selection) are there; an Open of that folder alone then succeeds, "
             "and the same window's row has its path. Temporary folders (T657), in the first session before the "
             "launches: the main process of every active app-*.service of the user (Files', the demo's, a "
             "transient one whose name holds an escaped '-', and one that this one starts with systemd-run) has TMPDIR "
             "$XDG_RUNTIME_DIR/app-tmp/<its own unit's name without .service>, or for Files and the demo, which the image "
             "gives folders of their own, $HOME/apps/<id>/tmp, a directory of the user's, mode 700, and "
             "PrivateTmp=no; the two transient ones stopped, their folders are gone; and in the next session Files' is "
             "there before its unit is stopped and gone after. "
             "The folders of an app of the image (T756), in that second session, by os/tests/app-folders-guest.py: with a "
             "program in node's place, in a home made for it, the launcher gives two apps their own data, cache, tmp and reserved "
             "(700, the user's, cache, tmp and reserved btrfs subvolumes, reserved marked no-copy-on-write), names them in XDG_DATA_HOME, XDG_CACHE_HOME, TMPDIR and ROUGE_RESERVED_DIR, "
             "and the session's values in HOST_XDG_DATA_HOME, HOST_XDG_CACHE_HOME and first in XDG_DATA_DIRS, and starts a "
             "piece of the desktop as before; also for twenty first starts at once, in a restored snapshot, over plain "
             "folders and after a start that was cut off; where a folder cannot be had, or a link is in its place, the app "
             "starts without it, the journal says so, and nothing is followed or deleted; and a font the user added is "
             "found. At the end of that session, with the account filled to its last byte and another program still filling (T2062): "
             "the launcher's reserved folder takes 200 of 200 small changes of a database set up before, in the running "
             "program and after a new start; a snapshot of ~/apps holds nothing of it; an app that never ran starts; the "
             "other folders are unchanged. Then with the apps that run: Files (its unit), the demo (the opener's unit) and Messages (as from a "
             "terminal) have those folders and values; Files started again has the same cache; a snapshot of ~/apps holds "
             "windows.sqlite and nothing of cache, tmp and reserved; what the user's manager runs at sign-in empties tmp and leaves "
             "the cache; and a folder opened by the framework's opener with Files' own variables goes to the program the "
             "user chose for folders, not to Files, which has the session's folders and none of Files', as has a sandboxed "
             "app that it starts. Recorded: the launcher's time with and without the folders. "
             "At the end of that second session (after G10), a cold start: with "
             "KIT_TRACE_LAUNCH=1 set in the user's manager (systemctl --user set-environment, unset after), Files' unit "
             "stopped (within 15 s no owner of the name, no process, inactive), then the session's Activate (busctl as "
             "the user, 30 s timeout), for which the bus starts the unit, exits 0, and within 30 s one window of "
             "com.rougeos.Files is listed, its unit active and a new main process owning the name, the only one running "
             "Files. Recorded, not judged: that start's trace-launch lines from the unit's journal, waited for up to "
             "30 s, first-commit and first-frame with their ms from the launcher's start ('not seen' for a line that "
             "did not come), and the first frame of as many starts more as fit in two minutes, with the median, the worst and each traced step's median, beside as many of the Files that main last published, taking turns on the same machine (os/tests/first-frame-guest.py); a median over 1.10 times main's is written as a finding. "
             "And (T1032, os/tests/follows-session-guest.py), with the compositor's start limit lifted and the play set "
             "kept out for this step: the compositor killed four times within a minute, Files stops and is back each time, "
             "by the session's target (its unit counts no restart of its own), and an Activate then opens its window; with "
             "a copy of its unit that lacks After= and PartOf= the session's target, one kill does not read the same; that "
             "kill is made with a window open, and Files, which nothing then stops, ends by itself with status 1 and its "
             "line in the journal, and no Files process of this boot has left a core dump (T1522). "
             "Recorded: the unit's journal, the installed files, the data folder")
    checks8, ev8 = {}, []
    # G9, recorded from the same machine and session (task T571, D228,
    # kit/system.bst): the framework's helper for system values.
    title9 = "The framework's helper for system values (kit-system): installed beside the native module, with no privilege, answering for power and sound"
    crit9 = ("As root: /usr/bin/kit-react sets KIT=<folder> and KIT_ADDON=\"$KIT/<module>\", one line each, and the module "
             "is a file there; <folder>/kit-system is a regular file, root's (0:0), mode exactly 0755 (so neither setuid nor "
             "setgid), with no security.capability attribute (reading it gives ENODATA) and nothing from `getcap` for it, "
             "where the same getcap call prints /usr/bin/newuidmap's cap_setuid (so that its answer is a reading); `ldd` "
             "exits 0 and names only linux-vdso.so.1, libc.so.6, libm.so.6, libgcc_s.so.1 and the loader, libc.so.6 among "
             "them, none not found; /usr/bin/pw-dump and /usr/bin/wpctl are executable files. After `rouge-session start`, "
             "as the signed-in user, with its input held open: `kit-system power` prints {\"protocol\":1,\"family\":\"power\"} "
             "and then, within 1 s of its start, the no-battery line (source power.battery, state value, isPresent false, "
             "percentage, state, warning, timeToEmpty, timeToFull, health and chargeCycles null, and no other key: the VM has no "
             "battery, and upower.service runs); `kit-system sound` prints {\"protocol\":1,\"family\":\"sound\"} and then, "
             "within 1 s, either {\"source\":\"sound.output\",\"state\":\"noService\"} or a value with exactly isPresent, "
             "name, volume and isMuted (false and three nulls, or true with a string or null, a number of at least 0 or "
             "null, and a boolean or null); a line of another shape, unknown, or no line fails. Each helper ends with exit "
             "status 0 within 3 s of its input being closed. Recorded: the lines, their times, the helpers' standard error, "
             "the binary's size, and the state of upower.service and the user's pipewire and wireplumber units")
    checks9, ev9 = {}, []
    # G10, recorded from the same machine, in G8's second session (task T591,
    # kit T584): a sandboxed app's launch to Files is refused, running or not.
    title10 = "A sandboxed app's launch to an app of ours is refused, whether the app runs or the bus starts it"
    crit10 = ("In the second session, before it, as root: the tests' Flatpak repository (flatpak-repo.sh, with its Wayland "
              "app) is made and com.rougeos.test.Wayland installed for the user, and for this run only a grant file "
              "/var/lib/rouge/flatpak/grants/com.rougeos.test.Wayland (root's, 644: 'rouge-flatpak-grant 1', 'talk "
              "com.rougeos.Files') lets the image's permission ceiling pass the talk that `flatpak run "
              "--talk-name=com.rougeos.Files` asks; the file is removed at the end. Files running (started at sign-in, its "
              "main process owning com.rougeos.Files, no window of it in a checked reading of the control socket): inside "
              "the sandbox (flatpak run --command=bash, through a service of the user's manager), its /.flatpak-info's "
              "session bus policy names com.rougeos.Files=talk, and `gdbus call` of "
              "org.freedesktop.Application.Activate on com.rougeos.Files at /com/rougeos/Files with an empty a{sv} exits "
              "1 with exactly one error line, 'Error: GDBus.Error:com.rougeos.Launch.Sandboxed: a sandboxed app cannot "
              "launch another app this way; it opens files through the portal'; then, read every 2 s for 10 s, each a "
              "checked reading, no window of com.rougeos.Files, and the same main process owning the name, the only one "
              "running Files, its restart count unchanged. Files not running (its unit stopped as the user, then within "
              "15 s no owner of the name and no process): the same call, the same exit and error line; within 10 s the "
              "unit is active and a new main process owns the name (the bus started it for that call); read every 2 s "
              "for 10 s, no window of com.rougeos.Files. Then, 75 s after that refusal, the session's own Activate "
              "(busctl as the user, as G8) exits 0 with an empty reply, and within 30 s one window of com.rougeos.Files "
              "is listed and the unit's main process owns the name. Recorded, not judged: the unit's state at 15 s "
              "and 75 s after the refusal (the framework ends a bus start whose calls were all refused after 60 s "
              "with none taken), Files' journal lines of the refusals, and every reading")
    checks10, ev10 = {}, []
    # G11, recorded from the same machine, in G7's first session (task T675,
    # os/docs/picture-helper.md): os/tests/picture-guest.py holds the checks.
    title11 = "A picture decoded with the picture helper: the right pixels, from a decoder that reaches nothing of the user's"
    crit11 = ("os/tests/picture-guest.py, as root in the signed-in user's session, runs /usr/libexec/rouge/picture-helper as that user. "
              "Pictures: a JPEG (also smaller, filling a square, from a camera on its side, and in CMYK), a PNG, an AVIF in Display P3, a WebP, a GIF, "
              "a JPEG XL, a BMP, a TIFF, an SVG, two pages of a PDF and one whose title is longer than 64 KiB give exactly the line, the size and the number of bytes asked for, with the colors of their four "
              "quarters within 6 of 255; --facts gives the facts alone; a page that is not there (of a PDF, a JPEG and a PNG), a file that is no picture, a kind left out of --kinds, "
              "a source over --max-source, a JPEG, a PNG and a PDF cut short, a PDF with a password, a pipe and a file open for writing each give their own error, exit "
              "status 1 and no pixels. Limits of the caller's that are lower than the helper's own are no fault. Confinement: a probe mounted over the JPEG decoder, over the picture library's loader and over pdftoppm "
              "reaches none of a file of the user's, the home folder, the session bus, the system bus, a TCP port of the machine, a file to write in the user's "
              "runtime folder, one in memory (/dev/shm or /), other processes and the user's environment, and the last two places can start no process and name none to change its limits; the same probe run plainly by "
              "the user reaches all of them. The JPEG decoder, stopped before it reads the file, has Seccomp 2, NoNewPrivs 1 and 1 GiB of address space. "
              "In the loader's place 64 threads with memory of their own leave 700 MiB of that, and it is told of four processors, whatever the machine has. "
              "A decoder that answers a size that was not asked for, a wrong count of pages, a page missing that is there, or a word that is not a decoder's gives failed. "
              "With --in-flatpak, in a sandbox like Flatpak's, a JPEG, a PNG and an SVG give a picture; in the same with Landlock's first call refused, and outside of "
              "any, cannotConfine and no pixels. "
              "A PDF's decoder finds an ordinary file as /document, which it cannot write to, and nothing of its own name or folder; a sealed memory file, "
              "a file with no name left and one that cannot be mounted come as a stream; a file changed for another at its path after the caller opened it is "
              "not read. --sizes gives the size of each page as it is seen, the first 10,000 of 12,000, in page order, and its errors, outOfTime and no list when stopped by --max-seconds; a decoder of sizes that lies is not believed. "
              "A page of a PDF of 500 MB takes at most 0.35 s and 64 MiB more than one of 10 MB; a reading of it canceled leaves no process; a file cut to 1,000 "
              "bytes while it is read ends in a picture or damaged or failed. "
              "In a unit of the user's manager the helper gives a picture; in one with RestrictNamespaces=yes it gives cannotConfine and no pixels "
              "for a JPEG, a PNG and a PDF. Ends: a decoder that never ends is stopped by --max-seconds 1 (outOfTime, in under 3 s), and within 1 s of that, "
              "of its reader closing the output while it decodes or after ten bytes of a 16 MB answer, and of its caller being killed (each with a pipe and with a "
              "pair of sockets), no process of the request is left; a file the caller had open is closed in the helper. The programs are root's, mode 0755, and the helper links glibc and libgcc_s only")
    # G12, recorded from the same machine, in G8's second session (T657).
    title12 = "What an app of the image starts: a Flatpak app with its permissions, a file handed to it, Podman"
    crit12 = ("In the second session, from a unit with an app's name (app-org.example.opener@1.service in app.slice, so with "
              "the image's drop-in for apps): `flatpak run` starts the tests' app in a scope of its own, holding the Wayland "
              "socket its manifest asks for, with no word of the permission ceiling granting nothing; a file in the "
              "unit's TMPDIR handed to it (--file-forwarding) arrives as a path of the document portal and is read; the "
              "example service answers the unit as the user's own (class user); `podman unshare` shows two lines in "
              "uid_map, the person's id and their range, from the unit, which is the first in the session to call "
              "Podman, and then from an ordinary unit")
    checks11, ev11 = {}, []
    # G13, recorded from the same machine and session (task T896).
    title13 = "The keyboard's light has one writer: UPower's own setter is refused, and the login service's works"
    crit13 = ("Each call is made on the system bus. UPower's SetBrightness (org.freedesktop.UPower.KbdBacklight) is refused by "
              "the bus ('Access denied') for the signed-in person at the screen, by its name and by its connection's own "
              "number, and for another account; reading the highest level still answers. The login service's SetBrightness "
              "on the person's session, called by them, turns a light of the seat on (the VM's keyboard has no light of its "
              "own to set, so it is the caps lock's), and is refused to another account")
    checks13, ev13 = {}, []
    checks12, ev12 = {}, []
    # G14, recorded from the same machine, in G8's second session (task T882,
    # os/services/now-playing): os/tests/now-playing-guest.py holds the checks.
    title14 = "The picture of the song that plays: from a sandboxed app's own files, never the person's, and no run past its limits"
    crit14 = ("os/tests/now-playing-guest.py, as root in the signed-in user's second session, with two made-up players on the session bus: one in a "
              "unit with an app's name, outside a sandbox, and one inside the tests' Flatpak app (this machine's Python, lent to it read-only by a grant "
              "for this run). Installed: the program root's, 0755, no capability, linked to glibc and libgcc_s only; the socket listening since the "
              "manager's start, the user's, 0600 in a folder of 0700. A program of the user's reaches it; the sandboxed app, "
              "also when it asks for its folder, reaches it at no path, while it reaches the bus. Pictures (128 by 128, the colors of the four quarters "
              "within 8 of 255): both players' inside their message; a song with artists, an album and an address; the sandboxed one's file in its /tmp, its data folder, its cache, its TMPDIR and its runtime folder. "
              "`none`: a file of the user's named by either player, a link to it in the app's data folder and in its runtime folder, a file in /tmp of the player outside, and http: and https: addresses of "
              "this machine, whose port nobody but the test then reached. `changed`: a request for a song that is over. The framework's helper, "
              "watching player.artwork, gives the sandboxed app's picture. Limits: pictures of 4,096 by 4,096 are shown, with a fifth of the "
              "unit's memory and half of its tasks to spare; a loader that takes all the memory is ended by the kernel and the answer is `none`; a player's very "
              "large answer is refused (`none`, nothing ended by the kernel) or ends the run with no answer, and either way the bus stays the same process; an answer over the bus's 16 MiB gives `none`, closes only its player's connection and leaves the first player its picture; a JPEG decoder "
              "that never ends gives `none` in under 5 s; a run stopped by a signal is ended by the manager after 6 s; after each no process and no unit "
              "is left. A crash of the program, with no process of the run allowed a core file: the connection closes, the base's handler has it and kept nothing, and says no word of the song. "
              "60 songs one after the other, as fast as they go and every second one left early: none is refused, and the 30 that were waited for all have their picture. The program itself has the unit's system-call filter, the manager's own namespaces, and no way to new privileges. A third connection at "
              "once is closed, and one that asks nothing after a second. 300 connections at once leave the socket listening and a picture is given "
              "within 30 s, where a socket with systemd's own limits is broken by them. The journal has no title, address or path of all this, and no line for a run "
              "that went well")
    checks14, ev14 = {}, []
    # G15, recorded from the same machine, at the end of G8's second session
    # (tasks T899, T1620, os/docs/power-modes.md): os/tests/power-modes-guest.py holds
    # the checks.
    title15 = "The person in front changes the power mode, nobody else does, and a machine with no modes says so at once"
    crit15 = ("os/tests/power-modes-guest.py, as root in the signed-in user's second session. The unit is wanted at every start and ordered "
              "before systemd-user-sessions.service. With its conditions met by nothing it does not run, and a question to "
              "org.freedesktop.UPower.PowerProfiles fails in under 2 s with ServiceUnknown. With an Intel processor's files made in memory "
              "(the test's drop-in binds made-up folders over the processors', /sys/class and /sys/firmware, the last two read-only; a virtual machine has none to drive), five "
              "starts are each followed by a first question that reads power-saver, balanced and performance. A program of the user's manager sets "
              "performance and power-saver, and the processor's file reads performance and power; another account is refused by polkit and the file "
              "stays, and root is not refused; the same user's program is refused while their session is in the background (chvt 1), and not once it "
              "is back. In the tests' Flatpak app, also started with --system-talk-name, the same call finds no bus to connect to and the file stays; "
              "outside it works. BatteryAware reads true and neither the person in front nor root can set it. HoldProfile, ReleaseProfile and "
              "SetActionEnabled are refused by the bus to root; the name from before 2024 is not there. With a battery and an "
              "unplugged charger made up, a reload of the unit writes balance_power, and plugged in again balance_performance; a reload with nothing changed writes nothing. A second "
              "processor that is gone is passed over, and takes the mode when it is back and the unit is reloaded. A restart of the service, and a kill, "
              "keep the mode. A change of the mode is signalled once. Asked to stop, it ends at once. A platform profile with low-power and balanced alone, "
              "as a read-only device behind a link under /sys/class that only the unit's own line opens, gives those two modes, "
              "power-saver writes low-power and performance is refused. With a stand-in that never takes the name and ignores the order to end, "
              "systemd-user-sessions.service, started after it, is up in 4 to 6 s. Recorded: the unit's state and "
              "the modes of the machine as it started")
    checks15, ev15 = {}, []
    checks_x, ev_x = {i: {} for i in X11_TESTS}, {i: [] for i in X11_TESTS}
    # G17, recorded from the same machine, just before G15 in G8's second
    # session (task T601, os/services/power/README.md): os/tests/power-guest.py
    # holds the checks for rouge-power (com.rougeos.Power).
    title17 = "rouge-power starts from shell.d, serves only the signed-in user, and rejects a second instance"
    crit17 = ("os/tests/power-guest.py, as root in the signed-in user's second session. rouge-power is started by rouge-compositor from "
              "/usr/share/rouge/shell.d/rouge-power.shell (root's, 644) and stays up with no backlight. Its Varlink socket is 0600 inside a "
              "0700 folder owned by the user. A program of the user's manager gets GetState; nobody is refused by permissions and root "
              "(bypassing permissions) is refused with com.rougeos.Power.NotAllowed. A second start of rouge-power exits non-zero by itself "
              "reporting the held lock ('another rouge-power instance already holds') without disturbing the running socket or PID.")
    checks17, ev17 = {}, []
    # G18, recorded from the same machine, in G8's second session (T1119,
    # desktop/portal/docs/screen-on.md): os/tests/awake-guest.py holds the checks.
    title18 = "A sandboxed app keeps the screen on through the portal: the shell is told which, while it runs with a window seen"
    crit18 = ("os/tests/awake-guest.py, as root in the signed-in user's second session. A piece of the shell, the test's own in "
              "/etc/rouge/shell.d (`awake = yes`), writes down what the compositor tells it. With a window of the tests' Flatpak app that "
              "asks for nothing, no app keeps the screen on. The app then calls org.freedesktop.portal.Inhibit with the flag idle "
              "from inside its sandbox and holds its connection: the portal takes it, and within 20 s the piece is told that app alone, by its sandbox's id, not "
              "stopped. After `flatpak kill` the list is empty within 20 s. Asked again with no window, the request is taken and "
              "the list stays empty")
    checks18, ev18 = {}, []
    # G19, recorded from the same machine, in G8's second session (T426):
    # os/tests/compositor-guest.py holds the checks.
    title19 = "Our compositor offers every app its windows' session, and keeps their places in a folder of the person's own"
    crit19 = ("os/tests/compositor-guest.py, as root in the signed-in user's second session. The compositor's state folder "
              "~/config/xdg/state/rouge-compositor is a folder, the person's, mode 0700, and its unit sets none for it. A program of "
              "the user's manager and the tests' Flatpak app are each offered xdg_session_manager_v1 version 1, neither is offered "
              "zwlr_layer_shell_v1, and only the program is offered zxdg_importer_v2 (the control that the sandbox is known). A "
              "window that the program names and shows has its place in windows.json (mode 0600) within 20 s, which holds ids, "
              "names and numbers and not the window's title (its second version, T426: the setting, the open windows of apps and the "
              "places, with no other field), and beside it is guard.json alone (mode 0600), which holds two marks and times")
    checks19, ev19 = {}, []
    # G21, after it (T611, T699): os/tests/offered-guest.py holds the checks.
    title21 = "What our compositor offers a program and a sandboxed app is the list in the repository"
    crit21 = ("os/tests/offered-guest.py, as root in the signed-in user's second session, against os/tests/offered-globals. A "
              "program of the user's manager finds the list's names for programs and the tests' Flatpak app the list's names "
              "for apps: none more, none missing but those marked optional, none at a higher version. "
              "wp_security_context_manager_v1 is offered. The control socket gives a window of the app's, and one of a "
              "sub-sandbox the portal makes for it (--sandbox, with the display), as org.flatpak's with the app's id, the two "
              "instances different; the sub-sandbox finds the app's names. An override and `flatpak run --socket=` of "
              "inherit-wayland-socket give the app neither WAYLAND_SOCKET nor the descriptor it names, while another "
              "descriptor left open for the start is seen inside")
    checks21, ev21 = {}, []
    # G22 (T1692): os/tests/unit-locks-guest.py holds the check.
    title22 = "Our services, and the network's two, run with the locks that their unit files ask for"
    crit22 = ("os/tests/unit-locks-guest.py, as root in the signed-in user's second session, over our running services "
              "(rouge-*), the system's and the person's, and over NetworkManager and wpa_supplicant, which must be running: what `systemctl show` says the unit asks for (mounts, namespaces, "
              "no-new-privileges, capabilities, that there is a system call filter) is what the main process has. A "
              "difference fails, but for the units of os/tools/run-not-yet, and so does a line of that list that is no "
              "longer needed, and a look at fewer than nine in ten of those that have a process. Names units and locks only")
    checks22, ev22 = {}, []
    # G16, recorded from the same machine and session (task T897).
    title16 = "Only the system changes the networks, and only the system hears of them"
    crit16 = ("Root saves a Wi-Fi network for the whole computer, with a virtual radio there. The person at the screen, and an "
              "administrator whose right password is typed at every question (polkit's own agent beside each request; a right "
              "of another program shows that it is asked and, for the administrator, given), ask NetworkManager for its state, "
              "the saved password, the radio's switch, a scan and the network's removal, and wpa_supplicant for its state: the "
              "bus refuses each at once, with no question. So does polkit each of NetworkManager's rights. The person listens "
              "for 5 s while root turns the radio off and on, and hears nothing; root hears it. The network's file is closed to "
              "both. Root is given all that they asked for. A sandboxed app that asks the portal hears that the computer is "
              "online, as there is a way out by the cable")
    checks16, ev16 = {}, []
    files_unit = "app-com.rougeos.Files.service"
    # Every process running Files, the start a launcher makes included
    # (rouge-dev-app's ends with the folder): pgrep's extended pattern.
    files_proc = "kit-react[.]mjs start --app /usr/lib/rouge/apps/files( |$)"
    u = "s1"
    pw = f"{u}-{random.getrandbits(32):08x}"
    password = pw  # `pw` is a picture's width further down
    ours = "/usr/libexec/rouge-compositor"
    opener = "/usr/libexec/rouge-dev/rouge-dev-app"
    tmp7 = tempfile.mkdtemp(prefix="g7-")
    qsock = os.path.join(tmp7, "qmp.sock")
    # Files and its framework as main last published them, on a disk of their
    # own, for G8's comparison. Without them G8 says so and starts ours alone.
    main_tar, main_disk = os.path.join(tmp7, "main.tar"), []
    try:
        main_was = published_desktop.fetch("arm64" if os.uname().machine in ("arm64", "aarch64") else "amd64", main_tar)
        main_disk = ["-drive", f"file={main_tar},format=raw,if=none,id=mainfiles,readonly=on",
                     "-device", "virtio-blk-pci,drive=mainfiles,serial=mainfiles"]
    except Exception as e:  # noqa: BLE001 - the registry's trouble is not the image's
        main_was = f"not fetched: {type(e).__name__}: {e}"
    d = overlay("G7")
    cores, cores_args = cores_drive()
    asked_to_crash = set()      # by process ID: G14's artwork program and, last, Files, both with SIGABRT
    v = vm(d, "G7", extra_args=[*cores_args, "-vga", "none", "-device", "virtio-vga,xres=1280,yres=800",
                                "-device", "qemu-xhci", "-device", "usb-kbd", "-device", "usb-tablet",
                                "-qmp", f"unix:{qsock},server=on,wait=off", *main_disk])
    ev, checks = [], {}
    uid = mgr = ""

    def rcrun(cmd, timeout=300, lines=8):
        _, out = v.run(f"{{ {cmd} ; }} > /run/g7/out 2>&1; echo rc=$?; cut -c1-300 /run/g7/out | tail -{lines}",
                       timeout=timeout)
        m = re.search(r"^rc=(\d+)$", out, re.M)
        return (int(m.group(1)) if m else -1), out

    def windows():
        _, out = v.run(f"{mgr} python3 /run/g7/windows.py 2>&1 | tail -1", timeout=60)
        try:
            return json.loads(out.strip().splitlines()[-1])
        except (ValueError, IndexError):
            return []

    def windows_checked():
        """G8: (ok, windows, error): ok only when the control socket answered
        with its list, so that no window is never read from a failed reading."""
        _, out = v.run(f"{mgr} python3 /run/g7/windows.py checked 2>&1 | tail -1", timeout=60)
        try:
            r = json.loads(out.strip().splitlines()[-1])
        except (ValueError, IndexError):
            return False, [], f"no reading: {out.strip()[-200:]}"
        if not isinstance(r, dict) or not isinstance(r.get("windows"), list):
            return False, [], f"no reading: {out.strip()[-200:]}"
        return r.get("ok") is True, r["windows"], r.get("error", "")

    def wait_windows(want, seconds=120):
        """Until every predicate in `want` (name -> test of a window) has a window."""
        end, ws = time.time() + seconds, []
        while time.time() < end:
            ws = windows()
            if all(any(t(w) for w in ws) for t in want.values()):
                break
            time.sleep(3)
        return {n: any(t(w) for w in ws) for n, t in want.items()}, ws

    def unit_of(appid):
        """The user's app-<appid>@*.service units: their names, states and slices."""
        _, out = v.run(f"for n in $({mgr} systemctl --user list-units --plain --no-legend 'app-{appid}@*.service' | "
                       f"awk '{{print $1}}'); do echo \"$n $({mgr} systemctl --user show -P ActiveState $n) "
                       f"$({mgr} systemctl --user show -P Slice $n)\"; done", timeout=60)
        return [line.split() for line in out.splitlines() if line.startswith(f"app-{appid}@")]

    def unit_ok(appid):
        us = unit_of(appid)
        return bool(us) and all(len(x) == 3 and re.fullmatch(rf"app-{re.escape(appid)}@[0-9a-f]+\.service", x[0])
                                and x[1] == "active" and x[2] == "app.slice" for x in us)

    def piece(app):
        """A piece of the shell from /usr/lib/rouge/apps/APP: its process, and whether ours is its parent."""
        _, out = v.run(
            f"pid=$(pgrep -u {uid} -f 'kit-react.mjs start --app /usr/lib/rouge/apps/{app} ' | head -1); echo pid=$pid; "
            f"[ -n \"$pid\" ] && echo parent_is_ours=$([ \"$(awk '/^PPid:/ {{print $2}}' /proc/$pid/status)\" = "
            f"\"$(pgrep -u {uid} -f '^{ours}' | head -1)\" ] && echo yes || echo no)")
        return dict(re.findall(r"^(\w+)=(.*)$", out, re.M))

    def files_state():
        """G8: Files' unit, as the user's manager shows it; the process
        that owns com.rougeos.Files on the session bus; the processes
        running Files; and its windows' ids."""
        _, out = v.run(
            f"{mgr} systemctl --user show -p ActiveState -p SubState -p Result -p Slice -p MainPID -p NRestarts "
            f"-p ControlGroup -p After -p PartOf -p WantedBy {files_unit} 2>&1 | cut -c1-400; "
            f"echo owner=$({mgr} busctl --user call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus "
            f"GetConnectionUnixProcessID s com.rougeos.Files 2>&1 | cut -c1-200); "
            f"echo procs=$(pgrep -u {uid} -f '{files_proc}' | tr '\\n' ' '); "
            f"p=$({mgr} systemctl --user show -P MainPID {files_unit}); "
            f"[ \"${{p:-0}}\" != 0 ] && echo cmdline=$(tr '\\0' ' ' < /proc/$p/cmdline | cut -c1-300)", timeout=60)
        s = dict(re.findall(r"^(\w+)=(.*)$", out, re.M))
        m = re.fullmatch(r"u (\d+)", s.get("owner", "").strip())
        s["owner_pid"] = m.group(1) if m else ""
        # Files' windows, from a reading known to have succeeded
        # (windows_ok), with the other windows it lists as an anchor: a
        # reading that shows the session's other windows and none of Files.
        ok, ws, err = windows_checked()
        s["windows_ok"], s["windows_error"] = ok, err
        s["windows"] = [w.get("id") for w in ws if w.get("app_id") == "com.rougeos.Files"]
        s["others"] = sorted({w.get("app_id") for w in ws if w.get("app_id") != "com.rougeos.Files"})
        return s

    def files_no_window(s):
        """No window of Files, read from a reading that succeeded and lists
        another window of the session (Tasks or the demo, open then)."""
        return s.get("windows_ok") is True and s["windows"] == [] and bool(s["others"])

    def files_one_process(s, pid):
        """The unit's main process is `pid`, owns the name, and is the only
        process running Files; the unit was not restarted."""
        return (bool(pid) and s.get("ActiveState") == "active" and s.get("MainPID") == pid
                and s.get("owner_pid") == pid and s.get("procs", "").split() == [pid] and s.get("NRestarts") == "0")

    try:
        v.start()
        v.login(300)
        rc, out = v.run(f"command -v rouge-session && ls -l {ours} {opener} /usr/lib/rouge/dev/apps.list "
                        f"/usr/share/rouge/shell.d/dev-strip.shell /usr/share/rouge/shell.d/painter.shell")
        if rc != 0:
            v.poweroff()
            record("G7", title, crit, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G8", title8, crit8, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G9", title9, crit9, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G10", title10, crit10, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G11", title11, crit11, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G12", title12, crit12, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G13", title13, crit13, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G14", title14, crit14, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G15", title15, crit15, False, f"the TEST image lacks the play set or the painter:\n{out}")
            for i, (title_x, crit_x) in X11_TESTS.items():
                record(i, title_x, crit_x, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G17", title17, crit17, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G18", title18, crit18, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G19", title19, crit19, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G21", title21, crit21, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G22", title22, crit22, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G16", title16, crit16, False, f"the TEST image lacks the play set or the painter:\n{out}")
            return
        v.run("mkdir -p /run/g7 && chmod 755 /run/g7", check=True)
        # A core is written unpacked before it is read and compressed, and /var here is a small one in memory:
        # a folder of the disk takes its place, before there is a session (T1888). In
        # the homes' subvolume: /home itself is 1 MiB of memory.
        _, o = v.run("install -d -m 755 /var/lib/rouge/homes/.test-cores && mount --bind /var/lib/rouge/homes/.test-cores /var/lib/systemd/coredump && "
                     "echo free=$(df -BM --output=avail /var/lib/systemd/coredump | tail -1 | tr -dc 0-9)", check=True)
        checks["cores are written to the disk, with 2 GB free"] = int(vmtest.Facts(o).get("free")) >= 2048
        ev.append(f"--- MiB free where cores are written: {vmtest.Facts(o).get('free')}")

        # G8: Files' installed files, before the session (as root).
        with tempfile.NamedTemporaryFile("w", suffix=".sh", delete=False) as t:
            t.write(G8_FILES_STATIC)
        push_file(v, t.name, "/run/g7/files-static.sh")
        os.unlink(t.name)
        _, st = v.run("bash /run/g7/files-static.sh 2>&1", timeout=120)
        head = st.partition("--- ")[0]
        fs = dict(re.findall(r"^(\w+)=(.*)$", head, re.M))
        id8, unit8 = "com.rougeos.Files", files_unit
        checks8["the generated files are the installed ones, root's and 644"] = (
            fs.get("generated") == "0"
            and fs.get("generated_files", "").split() == sorted([f"./applications/{id8}.desktop",
                                                                 f"./dbus-1/services/{id8}.service",
                                                                 f"./icons/hicolor/scalable/apps/{id8}.svg",
                                                                 f"./systemd/user/{unit8}"])
            and all(fs.get(f"same_{k}") == "yes" for k in ("desktop", "bus", "unit", "icon"))
            and all(fs.get(f"mode_{k}") == "644 root:root" for k in ("desktop", "bus", "unit", "icon")))
        checks8["the unit follows the session by its own lines, with no drop-in"] = (
            fs.get("follows") == "2" and fs.get("dropins", "?").strip() == "")
        checks8["started at sign-in by the session's target"] = fs.get("wants") == f"../{unit8}"
        checks8["the list of system apps names Files alone"] = (
            fs.get("list", "").split() == [id8] and fs.get("mode_list") == "644 root:root")
        checks8["the desktop entry is valid"] = fs.get("validate", "").split()[:1] == ["0"]
        ev8.append(f"--- Files' installed files, as root before the session\n{st}")

        # G9: the helper for system values, as installed (as root).
        with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False) as t:
            t.write(G9_SYSTEM)
        push_file(v, t.name, "/run/g7/system.py")
        os.unlink(t.name)
        v.run("chmod 644 /run/g7/system.py")
        _, o9 = v.run("python3 -I /run/g7/system.py static 2>&1 | tail -1", timeout=120)
        try:
            s9 = json.loads(o9.strip().splitlines()[-1])
        except (ValueError, IndexError):
            s9 = {}
        s9 = s9 if isinstance(s9, dict) else {}
        helper = s9.get("helper", "")
        gc = s9.get("getcap") or [-1, "", ""]
        gc_lines = [x for x in gc[1].splitlines() if x.strip()]
        links = g9_links((s9.get("ldd") or [-1, "", ""])[1])
        checks9["beside the native module the launcher names"] = (
            len(s9.get("kit", [])) == 1 and len(s9.get("addon", [])) == 1 and s9.get("module_there") is True
            and helper == os.path.join(s9["kit"][0], "kit-system") and s9.get("regular") is True)
        checks9["root's, mode 0755, no setuid"] = s9.get("mode") == "0o755" and s9.get("owner") == [0, 0]
        checks9["no file capabilities"] = (
            s9.get("xattr_caps") == "none" and gc[0] == 0 and len(gc_lines) == 1
            and gc_lines[0].startswith("/usr/bin/newuidmap") and "cap_setuid" in gc_lines[0])
        checks9["links glibc (and libgcc_s) only"] = (
            (s9.get("ldd") or [-1])[0] == 0 and links is not None and "libc.so.6" in links and set(links) <= G9_LINKS)
        checks9["pw-dump and wpctl are there"] = s9.get("tools") == {"/usr/bin/pw-dump": True, "/usr/bin/wpctl": True}
        ev9.append(f"--- the helper as installed, as root\n{json.dumps(s9, indent=1)[:4000]}")

        with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False) as t:
            t.write(G7_WINDOWS)
        push_file(v, t.name, "/run/g7/windows.py")
        os.unlink(t.name)
        with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False) as t:
            t.write(G7_SPELLING)
        push_file(v, t.name, "/run/g7/spelling.py")
        os.unlink(t.name)
        with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False) as t:
            t.write(G7_RETURN)
        push_file(v, t.name, "/run/g7/return.py")
        os.unlink(t.name)
        v.run("chmod 644 /run/g7/windows.py /run/g7/spelling.py /run/g7/return.py")
        rc1, out1 = rcrun(f"NEWPASSWORD='{pw}' rouge-accounts create {u} --size 1G", lines=3)
        ev.append(f"--- create (rc {rc1})\n{out1}")
        _, o = v.run(f"id -u {u}; id -g {u}")
        uid, gid = o.split()[:2]
        mgr = (f"setpriv --reuid={uid} --regid={gid} --init-groups -- env -i PATH=/usr/bin:/bin "
               f"HOME=/home/{u} XDG_RUNTIME_DIR=/run/user/{uid} DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{uid}/bus "
               f"LANG=en_US.UTF-8")

        # The strip started with KIT_SHELL_TRACE=1, so that its surface's
        # start (renderer, layout, paint) is read on the image: the machine's
        # folder holds the image's piece file with the command prefixed by
        # env (a later folder's file of the same name replaces the piece).
        v.run("mkdir -p /etc/rouge/shell.d && chmod 755 /etc/rouge /etc/rouge/shell.d && "
              "sed 's|^command = |command = /usr/bin/env KIT_SHELL_TRACE=1 |' /usr/share/rouge/shell.d/dev-strip.shell "
              "> /etc/rouge/shell.d/dev-strip.shell && chmod 644 /etc/rouge/shell.d/dev-strip.shell", check=True)
        # Signed in and the session started in one, timed to the desktop on
        # the screen (T1136): the first session of this boot.
        (rc2, out2), (rc, out) = sign_in_to_desktop(v, qsock, u, pw, "/run/g7")
        checks["created and signed in"] = rc1 == 0 and rc2 == 0
        ev.append(f"--- sign-in (rc {rc2})\n{out2}")
        checks["session starts"] = rc == 0
        ev.append(f"--- rouge-session start (rc {rc})\n{out}")

        # The two windows the session opens by itself. Where each stood, in
        # the order seen: read every half second from the start until both
        # are in, then while the strip's zone is waited for, so that a window
        # placed again when the zone comes (T351) shows its two places.
        places = {}

        def note_places(ws):
            for w in ws:
                if w.get("app_id") in ("com.rougeos.Tasks", "com.rougeos.Demo"):
                    r = w.get("frame") or w
                    p = (r.get("x"), r.get("y"), r.get("width"), r.get("height"))
                    seen_p = places.setdefault(w["app_id"], [])
                    if not seen_p or seen_p[-1] != p:
                        seen_p.append(p)
        # A window is in once it has its picture: it is listed before that,
        # with no place yet, and one whose app ends there never gets one.
        opened = {"tasks": lambda w: w.get("app_id") == "com.rougeos.Tasks" and w.get("mapped"),
                  "demo": lambda w: w.get("app_id") == "com.rougeos.Demo" and w.get("mapped")}
        end = time.time() + 120
        while time.time() < end:
            cur = windows()
            note_places(cur)
            if all(any(t(w) for w in cur) for t in opened.values()):
                break
            time.sleep(0.5)
        found, ws = wait_windows(opened)
        _, ds = v.run(f"{mgr} systemctl --user show -P ActiveState -P Result rouge-dev-apps.service | tr '\\n' ' '")
        checks["Tasks and the demo open by themselves"] = (
            found["tasks"] and found["demo"] and unit_ok("com.rougeos.Tasks") and unit_ok("com.rougeos.Demo")
            and ds.split()[:2] == ["inactive", "success"])
        ev.append(f"--- windows at the start: {ws}\n--- rouge-dev-apps.service: {ds}\n"
                  f"--- units: {unit_of('com.rougeos.Tasks')} {unit_of('com.rougeos.Demo')}")
        # One that is missing, now or once the desktop is still: why (T863).
        told = set()

        def tell_missing():
            there = {w.get("app_id") for w in windows()}
            for a in ("com.rougeos.Tasks", "com.rougeos.Demo"):
                if a not in told and not (a in there and unit_ok(a)):
                    told.add(a)
                    ev.append(f"--- {a} is missing:\n{last_words(v, f'app-{a}@')}")
        tell_missing()

        # No virtual keyboard for a program of the person's (T838), in a
        # session of theirs on the screen: the graphics card, which logind
        # gives them by the same mark (uaccess), shows that it has done so.
        _, o_k = v.run(f"{mgr} sh -c 'for d in /dev/uinput /dev/dri/card*; do test -w $d; echo \"$d=$?\"; done'; "
                       "ls /run/udev/static_node-tags/uaccess")
        checks["the signed-in person cannot make a virtual keyboard, and has the graphics card"] = (
            re.search(r"^/dev/uinput=1$", o_k, re.M) is not None
            and re.search(r"^/dev/dri/card\d+=0$", o_k, re.M) is not None
            and re.search(r"^uinput$", o_k, re.M) is None)
        ev.append(f"--- devices of the signed-in person\n{o_k}")

        # G8: Files started at sign-in by graphical-session.target, with no
        # window, owning its name on the session bus (D225, point 1; T518).
        # The wait ends on the name's owner being the unit's main process and
        # the unit active and running: a Type=dbus unit is "activating" until
        # the name is owned, and the manager may record it just after.
        end, f8 = time.time() + 60, {}
        while time.time() < end:
            f8 = files_state()
            if (f8.get("owner_pid") and f8.get("owner_pid") == f8.get("MainPID")
                    and f8.get("ActiveState") == "active" and f8.get("SubState") == "running"):
                break
            time.sleep(3)
        files_pid = f8.get("MainPID", "")
        checks8["at sign-in: Files runs in its unit in app.slice, with no window, owning its name"] = (
            f8.get("ActiveState") == "active" and f8.get("SubState") == "running" and f8.get("Slice") == "app.slice"
            and f8.get("ControlGroup", "").endswith(f"/app.slice/{files_unit}")
            and "graphical-session.target" in f8.get("After", "").split()
            and "graphical-session.target" in f8.get("PartOf", "").split()
            and "graphical-session.target" in f8.get("WantedBy", "").split()
            and "kit-react.mjs start --app /usr/lib/rouge/apps/files " in f8.get("cmdline", "")
            and "--windowless" in f8.get("cmdline", "").split()
            and files_one_process(f8, files_pid) and files_no_window(f8))
        ev8.append(f"--- after sign-in: {f8}")

        # G9: the helper started as the signed-in user, as an app's package
        # starts it (its input a pipe held open), for each family.
        for fam, judge, want in (("power", g9_battery, ("none",)), ("sound", g9_sound, ("noService", "none", "output"))):
            _, o = v.run(f"{mgr} python3 -I /run/g7/system.py run {fam} '{helper or '/nonexistent'}' 2>&1 | tail -1",
                         timeout=60)
            try:
                r = json.loads(o.strip().splitlines()[-1])
            except (ValueError, IndexError):
                r = {}
            r = r if isinstance(r, dict) else {}
            lines, times = r.get("lines") or [], r.get("times") or []
            kind = judge(lines[1]) if len(lines) == 2 else ""
            checks9[f"{fam}: its protocol line, then its line within 1 s"] = (
                g9_first(lines, fam) and kind in want and len(times) == 2 and times[1] <= 1.0)
            checks9[f"{fam}: ends when its input is closed"] = r.get("ended") is True and r.get("rc") == 0
            ev9.append(f"--- kit-system {fam}, as the user: {kind or 'not a line it may print'}\n{json.dumps(r, indent=1)[:3000]}")
        _, o = v.run(f"echo upower=$(systemctl is-active upower.service); "
                     f"echo pipewire=$({mgr} systemctl --user is-active pipewire.service pipewire.socket wireplumber.service "
                     f"| tr '\\n' ' ')", timeout=60)
        ev9.append(f"--- the services it reads (recorded)\n{o}")

        # G13: who may set the keyboard's light.
        kbd = "/org/freedesktop/UPower/KbdBacklight org.freedesktop.UPower.KbdBacklight"
        other = "setpriv --reuid=65534 --regid=65534 --clear-groups --"
        _, o = v.run(
            f"s=$(loginctl list-sessions --no-legend | awk '$3==\"{u}\" && $4==\"seat0\" {{print $1}}' | head -1); "
            "p=$(busctl call org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager GetSession s \"$s\" | cut -d'\"' -f2); "
            "l=$(ls /sys/class/leds | grep capslock | head -1); b=/sys/class/leds/$l/brightness; "
            "n=$(busctl call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus GetNameOwner s org.freedesktop.UPower | cut -d'\"' -f2); "
            "echo \"session $s $(loginctl show-session $s -P Active)\"; echo \"light $l $(cat $b)\"; "
            f"echo \"read $({mgr} busctl call org.freedesktop.UPower {kbd} GetMaxBrightness 2>&1)\"; "
            f"echo \"upower $({mgr} busctl call org.freedesktop.UPower {kbd} SetBrightness i 0 2>&1)\"; "
            f"echo \"upower-by-number $({mgr} busctl call $n {kbd} SetBrightness i 0 2>&1)\"; "
            f"echo \"upower-other $({other} busctl call org.freedesktop.UPower {kbd} SetBrightness i 0 2>&1)\"; "
            "echo 0 > $b; "
            f"echo \"login-other $({other} busctl call org.freedesktop.login1 $p org.freedesktop.login1.Session SetBrightness ssu leds $l 1 2>&1)\"; "
            "echo \"after-other $(cat $b)\"; "
            f"echo \"login $({mgr} busctl call org.freedesktop.login1 $p org.freedesktop.login1.Session SetBrightness ssu leds $l 1 2>&1)\"; "
            "echo \"after $(cat $b)\"; echo 0 > $b", timeout=90)
        f13 = esp_fields(o)
        checks13["UPower refuses the person at the screen, by name and by number"] = (
            "Access denied" in f13.get("upower", "") and "Access denied" in f13.get("upower-by-number", ""))
        checks13["UPower refuses another account"] = "Access denied" in f13.get("upower-other", "")
        checks13["reading through UPower still answers"] = re.fullmatch(r"i \d+", f13.get("read", "")) is not None
        checks13["the login service sets a light for the person in front"] = (
            f13.get("session", "").endswith(" yes") and f13.get("login", "x") == "" and f13.get("after") == "1")
        checks13["the login service refuses another account"] = bool(f13.get("login-other")) and f13.get("after-other") == "0"
        ev13.append(o)

        # G16: the networks, asked for by this user, from a service of their
        # own manager, as an app of theirs would, and by an administrator.
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "network-rights-guest.py"), "/run/g7/network-rights.py")
        _, o = v.run(f"chmod 644 /run/g7/network-rights.py; python3 -I /run/g7/network-rights.py {u} -- "
                     f"{mgr} systemd-run --user --quiet --collect --pipe --wait -- 2>&1 | tail -1", timeout=300)
        checks16.update(network_rights(o))
        ev16.append(o)

        # G11: the picture helper, in this user's session.
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "picture-guest.py"), "/run/g7/picture-guest.py")
        _, o = v.run(f"python3 -I /run/g7/picture-guest.py {u} 2>&1 | tail -1", timeout=600)
        try:
            r = json.loads(o.strip().splitlines()[-1])
            checks11 = {str(k): x is True for k, x in r["checks"].items()}
            ev11.append(json.dumps(r["seen"], indent=1)[:20000])
        except (ValueError, IndexError, KeyError, TypeError, AttributeError):
            ev11.append(f"no result from the guest:\n{o[-3000:]}")

        # The pieces of the shell: the strip and the painter.
        strip, painter = piece("dev-strip"), piece("painter")
        _, cj = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a -c 'painter: switched to set '; "
                      f"journalctl -b _UID={uid} --no-pager -o cat | grep -a 'painter: switched to set ' | cut -c1-200 | tail -2; "
                      f"journalctl -b _UID={uid} --no-pager -o cat | grep -a 'could not paint' | cut -c1-200 | tail -5")
        cjl = cj.splitlines()
        checks["the strip and the painter, pieces of the shell"] = (
            bool(strip.get("pid")) and strip.get("parent_is_ours") == "yes"
            and bool(painter.get("pid")) and painter.get("parent_is_ours") == "yes"
            and bool(cjl) and cjl[0].strip().isdigit() and int(cjl[0]) >= 1)
        ev.append(f"--- strip {strip}; painter {painter}\n--- the count of 'painter: switched to set' lines and the last of them, then "
                  f"'could not paint' (recorded):\n{cj}")

        # Our cursors as an Xcursor theme (T106, D218): the theme, the
        # default theme naming it, the session's environment naming it and
        # its size for the toolkits that read them, and ours reading it to
        # recognize a program's cursor pictures (--cursor-theme, the
        # session's leader): its one line at start says how many frames.
        _, xc = v.run("test -f /usr/share/icons/rouge/index.theme && test -e /usr/share/icons/rouge/cursors/default "
                      "&& echo theme=yes; grep -x 'Inherits=rouge' /usr/share/icons/default/index.theme; "
                      f"{mgr} systemctl --user show-environment | grep -E '^XCURSOR_(THEME|SIZE)=' | sort; "
                      f"journalctl -b _UID={uid} --no-pager -o cat | grep -a 'cursor pictures: ' | cut -c1-200 | head -3", timeout=60)
        recognized = re.search(r"cursor pictures: ([1-9][0-9]*) frames of ([1-9][0-9]*) cursors from /usr/share/icons/rouge", xc)
        checks["our cursor theme, the default one and named in the session"] = (
            "theme=yes" in xc and "Inherits=rouge" in xc and "XCURSOR_THEME=rouge" in xc and "XCURSOR_SIZE=24" in xc)
        checks["ours reads our cursor theme to recognize a program's cursors"] = recognized is not None
        ev.append(f"--- the cursor theme (T106), and ours' 'cursor pictures' lines:\n{xc}")
        # The strip's zone is in before the picture and the first windows are
        # read: ours logs "the usable area is now ..." each time the layer
        # surfaces' zones change it; the strip's is the first that is less
        # than the whole 1280x800 output (a line for the whole output can come
        # first, when a layer surface that reserves nothing is in: seen in
        # run 50951162474, with the background program of that time). A window
        # placed before it is placed again once it comes (T351), so the
        # windows are then read
        # until they stay where they are for 2 s. Bounded, not timed: a slow
        # machine waits longer, a fast one not at all.
        zone, end = "", time.time() + 60
        while time.time() < end:
            _, zl = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a 'the usable area is now' "
                          "| cut -c1-200 | head -20", timeout=30)
            # Both zones: the menu bar's at the top (T430) and the strip's at
            # the bottom; either alone is a line of its own.
            zone = next((line for line in zl.splitlines()
                         if (zm_ := re.search(r"the usable area is now (\d+),(\d+) (\d+)x(\d+)", line))
                         and int(zm_.group(2)) > 0 and int(zm_.group(2)) + int(zm_.group(4)) < 800), "")
            if zone:
                break
            note_places(windows())
            time.sleep(1)
        last, still_since, end = None, time.time(), time.time() + 30
        while time.time() < end:
            cur = windows()
            note_places(cur)
            now = sorted((w.get("app_id"), json.dumps(w.get("frame") or w, sort_keys=True)) for w in cur
                         if w.get("app_id") in ("com.rougeos.Tasks", "com.rougeos.Demo"))
            if now != last:
                last, still_since = now, time.time()
            elif time.time() - still_since >= 2:
                break
            time.sleep(0.5)
        tell_missing()
        # How long after ours started the strip's zone came (T351: READY waits
        # for it up to 2 s), from the journal's monotonic clock.
        _, zt = v.run(f"echo start=$({comp_show(mgr, u, '-P ExecMainStartTimestampMonotonic')}); "
                      f"journalctl -b _UID={uid} --no-pager -o short-monotonic | grep -a 'the usable area is now' "
                      "| grep -a -v 'is now 0,0 1280x800 ' | head -1 | cut -c1-40", timeout=30)
        zm = re.search(r"start=(\d+)", zt)
        zz = re.search(r"\[\s*(\d+\.\d+)\]", zt)
        zone_after = round(float(zz.group(1)) * 1000 - int(zm.group(1)) / 1000) if zm and zz and int(zm.group(1)) else None
        ev.append(f"--- the first windows' places (x, y, width, height of the frame, else the window), in the order seen: {places}")
        ev.append(f"--- the strip's zone in: {zone.strip() or 'not seen in 60 s'}; "
                  f"{zone_after} ms after ours started" if zone_after is not None else f"--- the strip's zone in: "
                  f"{zone.strip() or 'not seen in 60 s'}; its time after ours started not read ({zt.strip()[-200:]})")
        pw, ph, ppx = screendump(qsock, "G7-play")

        # A window taller than the screen is fitted above the strip. The
        # strip's top is read from the picture: up from the bottom row at
        # x 5 (inside its padding, under no window: it is above them) while
        # the colour is the strip's, then its top line.
        def px(x, y):
            i = (y * pw + x) * 3
            return tuple(ppx[i:i + 3])
        strip_bg, top = px(5, ph - 2), ph - 2
        while top > ph // 2 and all(abs(a - b) <= 6 for a, b in zip(px(5, top - 1), strip_bg)):
            top -= 1
        strip_top = top - 1
        # The menu bar's bottom (T430): down from the top row at a quarter of
        # the screen's width while the colour is the bar's black, to its first
        # row that is not. Not the middle: under the bar, in the middle 368
        # points, the bar's surface draws a black pill (up to 98 points) while
        # Caps Lock is on, a volume or brightness key was pressed or something
        # plays (T555). At a quarter the bar has no text (the app's name is
        # at its start, the status at its end) and draws nothing under its 28
        # points; what is under it there is the wallpaper's gradient (no
        # channel under 60) or a window's light top.
        bar_x = pw // 4
        bar_bottom = 0
        while bar_bottom < ph // 4 and max(px(bar_x, bar_bottom)) <= 16:
            bar_bottom += 1

        # The session's first windows lie above the strip (T351). The
        # strip's piece file says `reserves = yes` (kit/play.bst), and ours
        # holds READY=1 until one of the strip's layer surfaces holds its
        # exclusive zone in the layout, or its bound (2 s); a window placed
        # before the zone came is placed again when it does. So, read once
        # the zone is in and the windows are still (above), Tasks and the
        # demo lie above the strip. Before the fix (compositor at 16fe7d76,
        # run 50836546803) their bottoms were 794 and 792 against the
        # strip's top at 767; with READY alone and the strip later than the
        # bound on CI's VM (05105312, run 50917466374), the demo's was 794.
        def bottom(w):
            r = w.get("frame") if isinstance(w.get("frame"), dict) else w
            return r["y"] + r["height"] if all(isinstance(r.get(k), int) for k in ("y", "height")) else None
        firsts = [w for w in windows() if w.get("app_id") in ("com.rougeos.Tasks", "com.rougeos.Demo")]
        bottoms = {w["app_id"]: bottom(w) for w in firsts}
        above = len(bottoms) == 2 and all(b is not None and b <= strip_top + 1 for b in bottoms.values())
        checks["the session's first windows lie above the strip"] = above
        # The menu bar (T430): a piece of the shell from launcher.bst, ours'
        # child, black along the top (28 points, so 20 to 40 rows), and the
        # first windows' tops at or under its bottom: it reserves its band.
        bar = piece("shell")

        def top_of(w):
            r = w.get("frame") if isinstance(w.get("frame"), dict) else w
            return r.get("y") if isinstance(r.get("y"), int) else None
        tops = {w["app_id"]: top_of(w) for w in firsts}
        checks["the menu bar, a piece of the shell along the top, and the first windows under it"] = (
            bool(bar.get("pid")) and bar.get("parent_is_ours") == "yes" and 20 <= bar_bottom <= 40
            and len(tops) == 2 and all(t is not None and t >= bar_bottom - 1 for t in tops.values()))
        # Exactly one piece reserves space along the top, so that two bars
        # never ship (T809). A piece's file says that it reserves space and
        # not at which edge; ours' line for its zone gives the usable area.
        _, o = v.run("grep -l '^reserves = yes$' /usr/share/rouge/shell.d/*.shell | sed 's,.*/,,; s,[.]shell$,,'", timeout=30)
        _, zones = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a 'usable area' | cut -c1-300 | head -40", timeout=60)
        reserving, zoned = set(o.split()), zones_at_top(zones)
        checks["exactly one piece of the shell reserves space along the top"] = (
            [n for n, top in zoned.items() if top] == ["shell"] and set(zoned) == reserving)
        ev.append(f"--- the pieces whose file says that they reserve space: {sorted(reserving)}; "
                  f"whose zone came, and whether it is along the top: {zoned}\n{zones}")
        ev.append(f"--- the menu bar: {bar}; its bottom at row {bar_bottom} (the first row at x {bar_x} that is not "
                  f"black); the first windows' tops {tops}, bottoms {bottoms}")
        _, piece = v.run("cat /usr/share/rouge/shell.d/dev-strip.shell 2>&1 | cut -c1-300", timeout=30)
        _, ready = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a -E "
                         "'session: (READY=1|shell process .* is in)' | cut -c1-300 | head -6", timeout=60)
        # The strip's start, in the journal's monotonic seconds beside ours'
        # start: ours' lines on the strip, the strip's surface traced
        # (KIT_SHELL_TRACE, wall clock ms), its first frame (T351, T390).
        _, strip_lines = v.run(f"echo ours started at $({comp_show(mgr, u, '-P ExecMainStartTimestampMonotonic')}) us; journalctl -b _UID={uid} --no-pager -o short-monotonic | "
                               "grep -a -E 'dev-strip|kit: shell trace|\"event\":\"first-frame\"|usable area|READY=1' "
                               "| cut -c1-260 | head -40", timeout=60)
        ev.append(f"--- the first windows' bottoms {bottoms}; the strip's top line {strip_top} of {ph}; "
                  f"{'above the strip' if above else 'behind the strip'}\n--- the strip's piece file\n{piece}"
                  f"\n--- ours' journal on READY and the usable area\n{ready}"
                  f"\n--- the strip's start (started with KIT_SHELL_TRACE=1 from /etc/rouge/shell.d), every first-frame "
                  f"line of the session's apps beside it:\n{strip_lines}")

        # The strip is light beside light windows (T330): its colour against
        # Tasks' sidebar, the same chrome tone, 8 by 8 pixels 16 points in
        # from the sidebar's start and 60 up from the window's bottom.
        tasks_w = next((w for w in windows() if w.get("app_id") == "com.rougeos.Tasks"), {})
        chrome = None
        if all(isinstance(tasks_w.get(k), int) for k in ("x", "y", "height")):
            cx, cy = tasks_w["x"] + 16, tasks_w["y"] + tasks_w["height"] - 60
            if 0 <= cx and cx + 8 <= pw and 0 <= cy and cy + 8 <= min(ph, strip_top):
                cs = [px(x, y) for y in range(cy, cy + 8) for x in range(cx, cx + 8)]
                chrome = tuple(round(sum(c[i] for c in cs) / len(cs)) for i in range(3))
        checks["the strip is light beside light windows"] = (
            sum(strip_bg) / 3 >= 150 and chrome is not None and max(abs(a - b) for a, b in zip(strip_bg, chrome)) <= 40)
        ev.append(f"--- the strip's colour {strip_bg}; Tasks' sidebar {chrome} (window {tasks_w})")

        # Tasks and the session's demo are closed before the tall window
        # opens: started here, by nobody's press, a window opens under the one
        # that has the keyboard and does not take it from it (T511, D225), and
        # the tall window is to be the active one, as Messages is to have the
        # keyboard in the spelling step after it. Nothing needs the session's
        # demo from here on: the Japanese step opens one of its own, which
        # stays for the steps after. Then the screen is dumped
        # (G7-before-tall): the shadow's reading compares the same pixels
        # with the window and without it. Read against G7-play, the spot lay
        # inside Tasks' own shadow, which moved with Tasks' place (0.943 and
        # 0.950 in runs 50973786937 and 50980325407, the reading with the
        # window being 90.8 in both).
        for row in unit_of("com.rougeos.Tasks") + unit_of("com.rougeos.Demo"):
            v.run(f"{mgr} systemctl --user stop {row[0]}", timeout=60)
        end = time.time() + 30
        while time.time() < end and any(w.get("app_id") in ("com.rougeos.Tasks", "com.rougeos.Demo") for w in windows()):
            time.sleep(2)
        time.sleep(2)
        bw, bh, bpx = screendump(qsock, "G7-before-tall")

        def fitted(w):
            return (w.get("app_id") == "com.rougeos.prototypes.Messages"
                    and all(isinstance(w.get(k), int) for k in ("y", "height"))
                    and w["y"] >= 0 and w["y"] + w["height"] <= strip_top + 1 and w["height"] < 1400)
        # The flag goes over the package's kit.size (980x640, kit T561); the
        # title bar is the package's (kit.titleBar hidden).
        tall_unit = "app-com.rougeos.prototypes.Messages@7a11.service"
        rc, out = rcrun(f"{mgr} systemd-run --user --quiet --collect --slice=app.slice --unit={tall_unit} "
                        f"/usr/bin/kit-react start --app /usr/lib/rouge/apps/messages --size 980x1400",
                        timeout=60, lines=3)
        found, ws = wait_windows({"tall": fitted}, seconds=60)
        checks["a window taller than the screen is fitted above the strip"] = rc == 0 and found["tall"]
        ev.append(f"--- the strip's top: row {strip_top} of {ph} (its colour {strip_bg}); a Messages window asked "
                  f"980x1400 (rc {rc})\n{out}\n--- windows: {ws}")
        time.sleep(3)
        fw, fh, fpx = screendump(qsock, "G7-fitted")

        # A shadow under the window (T329): the new window is the active one,
        # whose shadow reaches furthest. Just right of its edge, at 40% of its
        # height, 8 columns by 20 rows are darker than the same pixels in
        # G7-before-tall, before it opened (what is there does not move);
        # and the painter refused no piece. The darkening is
        # a ratio, since what lies under the window sets the value: over a
        # white window 255.0 became 240.2 (5.8% darker, run 50951162474), over
        # the desktop 96.3 became 90.8 (5.7%, run 50965668633); 4% is asked.
        tall = next((w for w in ws if fitted(w)), None)

        def mean(buf, w, x0, y0):
            vals = [buf[(y * w + x) * 3 + c] for y in range(y0, y0 + 20) for x in range(x0, x0 + 8) for c in range(3)]
            return sum(vals) / len(vals)
        before = after = None
        if tall and isinstance(tall.get("x"), int) and isinstance(tall.get("width"), int):
            sx, sy = tall["x"] + tall["width"] + 2, tall["y"] + int(tall["height"] * 0.4)
            if sx + 8 <= min(bw, fw) and sy + 20 <= min(bh, fh):
                before, after = round(mean(bpx, bw, sx, sy), 1), round(mean(fpx, fw, sx, sy), 1)
        _, refused = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a -c 'could not paint'")
        checks["a shadow under the active window, and no piece refused"] = (
            before is not None and after <= before * 0.96 and refused.strip() == "0")
        ratio = round(after / before, 3) if before else None
        ev.append(f"--- right of the active window, mean of RGB before {before}, with it {after} (ratio {ratio}, at most 0.96 asked); "
                  f"'could not paint' lines: {refused.strip()}")
        v.run(f"{mgr} systemctl --user stop {tall_unit}", timeout=60)
        end = time.time() + 30
        while time.time() < end and any(w.get("app_id") == "com.rougeos.prototypes.Messages" for w in windows()):
            time.sleep(2)

        # Spelling (T317): a misspelled word typed in a text field is marked,
        # with the image's en_US dictionary. Messages' field (messages-field)
        # takes the focus as its window appears (T353), the words are typed
        # on the VM's keyboard (QMP) with nothing pressed first, and the
        # field's marks are read from its inspect interface.
        def qmp_input(steps):
            """Sends input events to the VM (its USB keyboard and tablet):
            each step a list of events, then a pause of 40 ms."""
            import socket
            s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            s.settimeout(30)
            s.connect(qsock)
            f = s.makefile("rw")
            f.readline()

            def qmp(c, a=None):
                f.write(json.dumps({"execute": c, **({"arguments": a} if a else {})}) + "\n")
                f.flush()
                while True:
                    r = json.loads(f.readline())
                    if "return" in r or "error" in r:
                        return r
            qmp("qmp_capabilities")
            for events in steps:
                qmp("input-send-event", {"events": events})
                time.sleep(0.04)
            s.close()

        def type_keys(text):
            qmp_input([[{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": "spc" if ch == " " else ch}}}]
                       for ch in text for down in (True, False)])

        def point_at(x, y):
            qmp_input([[{"type": "abs", "data": {"axis": "x", "value": round(x * 32767 / (pw - 1))}},
                        {"type": "abs", "data": {"axis": "y", "value": round(y * 32767 / (ph - 1))}}]])

        sp_sock = f"/run/user/{uid}/g7-inspect.sock"
        # Its size and title bar are its package's (kit.size 980x640,
        # kit.titleBar hidden; kit T561).
        sp_unit = "app-com.rougeos.prototypes.Messages@5be11.service"
        rc, out = rcrun(f"{mgr} systemd-run --user --quiet --collect --slice=app.slice --unit={sp_unit} "
                        f"--setenv=KIT_INSPECT={sp_sock} --setenv=LANG=en_US.UTF-8 --setenv=LANGUAGE=en_US "
                        f"/usr/bin/kit-react start --app /usr/lib/rouge/apps/messages",
                        timeout=60, lines=3)
        found, _ = wait_windows({"messages": lambda w: w.get("app_id") == "com.rougeos.prototypes.Messages"}, seconds=60)
        time.sleep(3)
        def sp_fields(which):
            _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {sp_sock} {which} 2>&1 | tail -1", timeout=60)
            try:
                r = json.loads(t.strip().splitlines()[-1])
            except (ValueError, IndexError):
                return [t.strip()[-300:]]
            return r if isinstance(r, list) else [r]

        # A text area corrects a typing slip since kit T343 (the pin from
        # 3f948386 on): when the word ends, 'wrnog' becomes 'wrong', and no
        # mark is left. Then a word with no near correction, which is marked
        # and stays as typed.
        type_keys("the wrnog word")
        boxes, end = [], time.time() + 20
        while time.time() < end:
            boxes = sp_fields("textboxes")
            if any(isinstance(m, dict) and m.get("value") == "the wrong word" for m in boxes):
                break
            time.sleep(2)
        checks["a typing slip in a text area is corrected as its word ends"] = (
            rc == 0 and found["messages"]
            and any(isinstance(m, dict) and m.get("value") == "the wrong word" and not m.get("misspelled") for m in boxes))
        type_keys(" qzxv end")
        marked, end = [], time.time() + 20
        while time.time() < end:
            marked = sp_fields("marks")
            if any(isinstance(m, dict) and "qzxv" in (m.get("misspelled") or []) for m in marked):
                break
            time.sleep(2)
        checks["a misspelled word typed in a text field is marked"] = (
            rc == 0 and found["messages"]
            and any(isinstance(m, dict) and m.get("misspelled") == ["qzxv"] for m in marked))
        # The keys typed on the VM's keyboard are read back as the field's
        # value (the keymap through libxkbcommon, loaded by name; T042).
        checks["the keys typed are read back as the field's value"] = any(
            isinstance(m, dict) and m.get("value") == "the wrong word qzxv end" for m in marked)
        ev.append(f"--- Messages with its inspect interface (rc {rc})\n{out}\n--- 'the wrnog word' typed, nothing pressed first; "
                  f"its text fields then: {boxes}\n--- ' qzxv end' typed after it; fields with marks, and their values: {marked}\n"
                  f"--- every text field at the end (recorded): {sp_fields('textboxes')}")
        # What draws Messages' window under the shipped painter setting, and
        # the strip's, recorded and not judged. On a machine with no GPU the
        # shipped setting stays on the CPU painter, which is what is wanted
        # there (run 50965668633 read "cpu", with no GPU given up). What the
        # base must prove is that the GPU path loads when it is asked for:
        # that is judged on the demo window below, started as kit's
        # drawn-on.gpu check starts it. On a machine with a real GPU the
        # shipped setting must choose it; that is seen on the laptop today
        # and belongs to the lab machine's check when there is one.
        _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {sp_sock} window 2>&1 | tail -1", timeout=60)
        ev.append(f"--- what draws Messages' window under the shipped painter setting (drawnOn, recorded): {t.strip()[-300:]}")
        _, t = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a 'dev-strip.*the window is drawn on' | tail -3")
        ev.append(f"--- what draws the strip (its log, recorded): {t.strip()[-600:]}")
        screendump(qsock, "G7-spelling")
        v.run(f"{mgr} systemctl --user stop {sp_unit}", timeout=60)
        end = time.time() + 30
        while time.time() < end and any(w.get("app_id") == "com.rougeos.prototypes.Messages" for w in windows()):
            time.sleep(2)

        # Japanese words (T042): the renderer finds their boundaries through
        # the system's ICU (libicuuc, loaded by name); without it each
        # ideograph is a word. A demo window of its own, with its inspect
        # interface, opens on its text screen, whose field ja-field holds
        # 東京 five times with no space: a click gives it the focus, a
        # double-click on its third character selects a word, and x typed
        # over it is read back from the tree. One 東京 replaced by x passes;
        # one ideograph replaced would be the fallback. The session's demo was
        # closed before the tall window; this one, framed by ours like it (a
        # title bar, no --title-bar hidden), stays open for the steps after: with
        # nothing under its lower corners but the desktop, they are read
        # below (T450). Opened with --title-bar hidden, a window has no
        # frame of ours, and square corners (run 51017273529).
        ja_sock = f"/run/user/{uid}/g7-ja.sock"
        ja_unit = "app-com.rougeos.Demo@7a9a1.service"
        before = {w.get("id") for w in windows() if w.get("app_id") == "com.rougeos.Demo"}
        rc, out = rcrun(f"{mgr} systemd-run --user --quiet --collect --slice=app.slice --unit={ja_unit} "
                        f"--setenv=KIT_INSPECT={ja_sock} --setenv=DEMO_TAB=text --setenv=DEMO_DB=/run/user/{uid}/g7-ja.db "
                        f"--setenv=RUNE_CPU_FIRST=off "
                        f"/usr/bin/kit-react start --app /usr/lib/rouge/apps/demo --size 1000x680",
                        timeout=60, lines=3)
        ja_win, field, ja_value, end = None, None, None, time.time() + 60
        while time.time() < end and not (ja_win and field):
            # A placed window only: listed before its first commit, it has no
            # place yet (x None, width 0; run 50995311478), and the clicks
            # would have nowhere to go.
            ja_win = next((w for w in windows() if w.get("app_id") == "com.rougeos.Demo" and w.get("id") not in before
                           and isinstance(w.get("x"), int) and isinstance(w.get("y"), int) and (w.get("width") or 0) > 0), None)
            _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {ja_sock} node ja-field 2>&1 | tail -1", timeout=60)
            try:
                field = (json.loads(t.strip().splitlines()[-1]) or [None])[0]
            except (ValueError, IndexError, AttributeError):
                field = None
            time.sleep(2)
        # What draws it (T042): on Linux the renderer draws through Vulkan,
        # loaded by name; the VM has no GPU, so Mesa's software Vulkan
        # (lavapipe) is the adapter and the reading is gpu-software. With
        # the GPU asked for, "pending" is waited out, bounded; "cpu" then
        # comes with the reason the GPU was given up.
        drawn, end = None, time.time() + 30
        while time.time() < end:
            _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {ja_sock} window 2>&1 | tail -1", timeout=60)
            try:
                drawn = json.loads(t.strip().splitlines()[-1])
            except (ValueError, IndexError):
                drawn = t.strip()[-300:]
            if isinstance(drawn, dict) and drawn.get("on") in ("gpu", "gpu-software"):
                break
            time.sleep(2)
        checks["the window is drawn on a GPU, a software one counting (drawnOn)"] = (
            isinstance(drawn, dict) and drawn.get("on") in ("gpu", "gpu-software") and bool(drawn.get("gpu")))
        ev.append(f"--- what draws the demo's window with the GPU asked for (RUNE_CPU_FIRST=off; drawnOn): {drawn}")
        if ja_win and field and isinstance(ja_win.get("x"), int) and isinstance(ja_win.get("y"), int):
            time.sleep(2)
            fb = field["bounds"]
            # The third ideograph: the text starts 12 points in (the
            # field's padding) and an ideograph at its size is about 14
            # points wide; any but the first two would do.
            jx, jy = ja_win["x"] + fb[0] + 12 + 14 * 2.5, ja_win["y"] + fb[1] + fb[3] / 2
            click = [[{"type": "btn", "data": {"down": True, "button": "left"}}],
                     [{"type": "btn", "data": {"down": False, "button": "left"}}]]
            point_at(jx, jy)
            time.sleep(0.5)
            qmp_input(click)
            time.sleep(0.6)
            qmp_input(click + click)
            time.sleep(0.5)
            type_keys("x")
            end = time.time() + 10
            while time.time() < end:
                _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {ja_sock} node ja-field 2>&1 | tail -1", timeout=60)
                try:
                    ja_value = (json.loads(t.strip().splitlines()[-1]) or [{}])[0].get("value")
                except (ValueError, IndexError, AttributeError):
                    ja_value = t.strip()[-300:]
                if isinstance(ja_value, str) and "x" in ja_value:
                    break
                time.sleep(1)
        checks["a double-click selects one Japanese word (the system's ICU)"] = (
            isinstance(ja_value, str) and ja_value.count("x") == 1 and ja_value.replace("x", "東京") == "東京" * 5)
        ev.append(f"--- the demo on its text screen (rc {rc}) {out}\n--- its window {ja_win and {k: ja_win.get(k) for k in ('x', 'y', 'width', 'height', 'frame')}}; "
                  f"ja-field {field}; after a click, a double-click on its third ideograph and x typed: {ja_value!r}")
        jw, jh, jpx = screendump(qsock, "G7-japanese")

        # A framed window's lower corners (T450): the window's content is 680
        # points tall, so its frame's lower edge lies above the strip, and
        # each lower corner with no other window within 24 points (the
        # radius and a margin) is read from G7-japanese.
        # Up from the edge, row by row (1 to 10), the first pixel in from the
        # side that has the window's own colour (within 20 of the colour 24
        # points inside the corner) gives how far the outline is cut there;
        # the radius is the one whose circle fits those cuts best (a quarter
        # circle, a half pixel of antialiasing). Judged against
        # G7_FRAME_RADIUS, within 3: before T450 it read 10.
        corners = {}
        jr = (ja_win or {}).get("frame") if isinstance((ja_win or {}).get("frame"), dict) else ja_win
        if jr and all(isinstance(jr.get(k), int) for k in ("x", "y", "width", "height")):
            fx, fy, fw_, fh_ = jr["x"], jr["y"], jr["width"], jr["height"]
            bottom = fy + fh_
            others = []
            for w in windows():
                if w.get("id") == ja_win.get("id"):
                    continue
                r = w.get("frame") if isinstance(w.get("frame"), dict) else w
                if all(isinstance(r.get(k), int) for k in ("x", "y", "width", "height")):
                    others.append((r["x"], r["y"], r["width"], r["height"]))

            def jpix(x, y):
                i = (y * jw + x) * 3
                return tuple(jpx[i:i + 3])
            for side in ("left", "right"):
                cx = fx if side == "left" else fx + fw_
                m = G7_FRAME_RADIUS + 6
                if any(ox < cx + m and cx - m < ox + ow_ and oy < bottom + m and bottom - m < oy + oh_
                       for ox, oy, ow_, oh_ in others) or not (0 <= fx and fx + fw_ <= jw and bottom <= strip_top + 1):
                    corners[side] = "covered, or off the screen: not read"
                    continue
                ix = fx + G7_FRAME_RADIUS + 24 if side == "left" else fx + fw_ - 1 - G7_FRAME_RADIUS - 24
                inner = jpix(ix, bottom - 3)
                cuts = []
                for d in range(1, 11):
                    for k in range(48):
                        x = fx + k if side == "left" else fx + fw_ - 1 - k
                        if max(abs(a - b) for a, b in zip(jpix(x, bottom - d), inner)) <= 20:
                            cuts.append((d, k))
                            break

                def model(r, d):
                    h = d - 0.5
                    return (r - (r * r - (r - h) ** 2) ** 0.5 if h < r else 0) + 0.5
                best = None
                if len(cuts) >= 5:
                    best = min((sum((k - model(r / 4, d)) ** 2 for d, k in cuts), r / 4) for r in range(8, 161))[1]
                corners[side] = {"inner colour": inner, "cuts (row, pixels in)": cuts, "radius": best}
        read = [c["radius"] for c in corners.values() if isinstance(c, dict) and c.get("radius") is not None]
        checks["a framed window's lower corners have the design's radius"] = (
            bool(read) and all(abs(r - G7_FRAME_RADIUS) <= 3 for r in read))
        ev.append(f"--- the second demo window's lower corners in G7-japanese (radius asked {G7_FRAME_RADIUS}, within 3): {corners}")

        # The pointer's cursor (T312): our set, drawn by the painter. Over a
        # frame's edge (4 points outside a framed window, in the band that
        # resizes, at a spot no other window covers, as far from the side's
        # ends as there is) a resize shape, over nothing the arrow. Each is
        # read from two screen dumps, the pointer at the spot and then far
        # away: what differs in 64 by 64 pixels around the spot is the
        # cursor. The arrow's hot spot is near its top left corner, a resize
        # shape's at its centre. Tasks is closed first: since the first
        # windows are placed again when the strip's zone comes (T351), Tasks
        # and the demo cover the screen to within 40 points of its sides, and
        # the check needs a place with nothing under the pointer, and one far
        # from the spot (seen in run 50951162474: no such place, no reading).
        for row in unit_of("com.rougeos.Tasks"):
            v.run(f"{mgr} systemctl --user stop {row[0]}", timeout=60)
        end = time.time() + 30
        while time.time() < end and any(w.get("app_id") == "com.rougeos.Tasks" for w in windows()):
            time.sleep(2)
        ws = windows()
        rects = []
        for w in ws:
            r = w.get("frame") or w
            if all(isinstance(r.get(k), int) for k in ("x", "y", "width", "height")):
                rects.append((r["x"], r["y"], r["width"], r["height"]))

        def clear(x, y, margin, skip=None):
            return not any(rx - margin <= x < rx + rw + margin and ry - margin <= y < ry + rh + margin
                           for rx, ry, rw, rh in rects if (rx, ry, rw, rh) != skip)
        spots = []
        for w in ws:
            fr = w.get("frame") or {}
            if not all(isinstance(fr.get(k), int) for k in ("x", "y", "width", "height")):
                continue
            fx, fy, fw_, fh_ = fr["x"], fr["y"], fr["width"], fr["height"]
            me = (fx, fy, fw_, fh_)
            for side, n in (("left", fh_), ("right", fh_), ("bottom", fw_), ("top", fw_)):
                for t in range(4, n - 4, 4):
                    # 2 points outside the side's last pixel: the band runs
                    # 4 outside to 3 inside the visible edge (T448), and 4
                    # outside sat on its boundary.
                    sx, sy = {"left": (fx - 2, fy + t), "right": (fx + fw_ + 1, fy + t),
                              "bottom": (fx + t, fy + fh_ + 1), "top": (fx + t, fy - 2)}[side]
                    if 16 <= sx < pw - 16 and bar_bottom + 16 <= sy < strip_top - 16 and clear(sx, sy, 12, me):
                        spots.append((min(t, n - t), w.get("app_id"), side, sx, sy))
        spots.sort(reverse=True)
        empty = next(((x, y) for y in range(60, max(61, strip_top - 60), 40) for x in range(60, pw - 60, 40)
                      if clear(x, y, 40)), None)

        def away_from(x0, y0):
            return next(((x, y) for y in range(strip_top - 60, 40, -40) for x in range(pw - 60, 40, -40)
                         if clear(x, y, 40) and abs(x - x0) + abs(y - y0) > 200), None)

        def cursor_box(name, x, y):
            """The box of what differs around (x, y) between a dump with the
            pointer there and one with it far away; "no place away" when no
            point 40 clear of every window is far enough (nothing dumped)."""
            far = away_from(x, y)
            if far is None:
                return "no place away"
            point_at(x, y)
            time.sleep(1.5)
            _, _, a = screendump(qsock, f"G7-cursor-{name}")
            point_at(*far)
            time.sleep(1.5)
            _, _, b = screendump(qsock, f"G7-cursor-{name}-away")
            xs, ys = [], []
            for yy in range(max(0, y - 32), min(ph, y + 32)):
                for xx in range(max(0, x - 32), min(pw, x + 32)):
                    i = (yy * pw + xx) * 3
                    if max(abs(a[i + k] - b[i + k]) for k in range(3)) > 40:
                        xs.append(xx - x)
                        ys.append(yy - y)
            return (min(xs), min(ys), max(xs), max(ys)) if xs else None

        def shape(box):
            if box is None or isinstance(box, str):
                return box or "none"
            x0, y0, x1, y1 = box
            if x0 >= -8 and y0 >= -6 and y1 >= 10 and x1 >= 6:
                return "arrow"
            if (x0 <= -6 and x1 >= 6) or (y0 <= -6 and y1 >= 6):
                return "resize"
            return "other"
        seen = {}
        if empty is not None:
            box = cursor_box("empty", *empty)
            seen["empty"] = (empty, box, shape(box))
        else:
            seen["empty"] = (None, None, "no empty place")
        if not spots:
            seen["edge"] = (None, None, None, None, "no edge 12 clear of other windows")
        for _, app, side, sx, sy in spots[:1]:
            box = cursor_box("edge", sx, sy)
            seen["edge"] = (app, side, (sx, sy), box, shape(box))
        # The band on both sides of the visible edge (T448): on the framed
        # demo, at the middle of its right side, the pointer 2 points inside
        # its last pixel reads a resize shape, and 5 points outside the arrow
        # (the band ends 4 outside).
        demo = next((w for w in ws if w.get("app_id") == "com.rougeos.Demo" and isinstance(w.get("frame"), dict)), None)
        band = {}
        if demo and all(isinstance(demo["frame"].get(k), int) for k in ("x", "y", "width", "height")):
            df = demo["frame"]
            ex, my = df["x"] + df["width"] - 1, df["y"] + df["height"] // 2
            for name, bx in (("inside", ex - 2), ("outside", ex + 5)):
                if 16 <= bx < pw - 16 and 16 <= my < strip_top - 16 and clear(ex, my, 12, (df["x"], df["y"], df["width"], df["height"])):
                    box = cursor_box(f"band-{name}", bx, my)
                    band[name] = ((bx, my), box, shape(box))
                else:
                    band[name] = ((bx, my), None, "covered or off the screen")
        checks["a framed window's right edge: a resize shape 2 points inside it, the arrow 5 points outside"] = (
            band.get("inside", ("",))[-1] == "resize" and band.get("outside", ("",))[-1] == "arrow")
        ev.append(f"--- the resize band on the framed demo's right edge (4 outside to 3 inside its visible edge, T448): {band}")
        _, refused = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a -c 'could not paint'")
        checks["the pointer shows a resize shape over a window's edge and the arrow over nothing"] = (
            seen.get("empty", ("",))[-1] == "arrow" and seen.get("edge", ("",))[-1] == "resize"
            and refused.strip() == "0")
        ev.append(f"--- cursors (the changed box from the hot spot, and its shape): {seen}; "
                  f"{len(spots)} edge spots; 'could not paint' lines {refused.strip()}\n--- windows then: "
                  f"{[(w.get('app_id'), (w.get('frame') or w).get('x'), (w.get('frame') or w).get('y'), (w.get('frame') or w).get('width'), (w.get('frame') or w).get('height')) for w in ws]}")

        # G8: launches that reach the running Files (D225; app-lifetime.md,
        # sections 4 and 8). Files has had no window since sign-in: still
        # the same process. Then an Activate on the session bus, as a
        # launcher that knows the interface sends it, opens its window in
        # that process; a second one reaches the same process and leaves the
        # one window; and the strip's opener, a start of the app from outside
        # its unit, hands its launch to the unit and ends.
        f_before = files_state()
        checks8["still the same process, with no window, before any launch"] = (
            files_one_process(f_before, files_pid) and files_no_window(f_before))

        # G8, a temporary folder of its own for every app (T657), before the
        # launches below, which show that Files still answers with it.
        t_tmp = time.time()
        with tempfile.NamedTemporaryFile("w", suffix=".sh", delete=False) as t:
            t.write(G8_TMP)
        push_file(v, t.name, "/run/g7/app-tmp.sh")
        os.unlink(t.name)
        _, o_t = v.run(f"chmod 644 /run/g7/app-tmp.sh; {mgr} bash /run/g7/app-tmp.sh 2>&1", timeout=90)
        tmp_units = {x[1]: x[2:] for x in (line.split("|") for line in o_t.splitlines()) if x[0] == "unit" and len(x) == 5}
        checks8["every app has a temporary folder of its own, named in TMPDIR, gone when it stops"] = (
            # Not Tasks: G7 has closed it by now.
            {files_unit, "app-org.example.t\\x2dmp@1.service", "app-org.example.kid@1.service"} <= set(tmp_units)
            and any(n.startswith("app-com.rougeos.Demo@") for n in tmp_units)
            and all(x == ["no", f"/home/{u}/apps/{app}/tmp" if app in ("com.rougeos.Files", "com.rougeos.Demo")
                          else f"/run/user/{uid}/app-tmp/{n.removesuffix('.service')}", f"700 {u} directory"]
                    for n, x in tmp_units.items() for app in [n[len("app-"):].removesuffix(".service").partition("@")[0]])
            and re.search(r"^left=0$", o_t, re.M) is not None)
        checks8["the image adds no restart and no command to the start of an app"] = (
            re.search(r"^start\|no\|$", o_t, re.M) is not None)
        ev8.append(f"--- temporary folders, in {round(time.time() - t_tmp, 1)} s\n{o_t}")

        # G8, its opens (apps T557, T576): Files declares inode/directory, and
        # the image's desktop entries' cache (T564) makes it GIO's default.
        rc_m, o_m = rcrun(f"{mgr} gio mime inode/directory", timeout=60, lines=40)
        # rcrun prints rc=N, then the command's output.
        m_body = o_m.partition(f"rc={rc_m}\n")[2] if f"rc={rc_m}\n" in o_m else ""
        m_default, m_registered = g8_gio_mime(m_body, "inode/directory")
        checks8["gio names Files the default for folders, and among the registered"] = (
            rc_m == 0 and m_default == "com.rougeos.Files.desktop" and "com.rougeos.Files.desktop" in (m_registered or []))
        ev8.append(f"--- gio mime inode/directory (rc {rc_m}): default {m_default}, registered {m_registered}\n{o_m}")
        # A folder outside Files' Home ($HOME/user), with no window open:
        # Files declares that it opens only what is in Home (kit.opensWithin,
        # T630), so the framework refuses the call before any of the app's
        # code runs and says why (com.rougeos.Launch.NotInHome), and gio
        # prints that and ends with 2 (T631). No window in 10 s, the same
        # process.
        rc_o1, o_o1 = rcrun(f"{mgr} gio open /usr", timeout=60, lines=4)
        end, f_o1, seen_o1 = time.time() + 10, {}, []
        while time.time() < end:
            f_o1 = files_state()
            seen_o1.append(files_no_window(f_o1))
            time.sleep(2)
        checks8["gio open /usr, outside Files' Home: refused with the reason, no window, the same process"] = (
            rc_o1 == 2 and "this app opens only what is in Home" in o_o1 and len(seen_o1) >= 3 and all(seen_o1) and files_one_process(f_o1, files_pid))
        ev8.append(f"--- gio open /usr (rc {rc_o1})\n{o_o1}\n--- then, every 2 s for 10 s, no Files window: {seen_o1}; "
                   f"last: {f_o1}")
        activate = (f"{mgr} busctl --user --timeout=10 call com.rougeos.Files /com/rougeos/Files "
                    f"org.freedesktop.Application Activate 'a{{sv}}' 0")
        rc_a1, o_a1 = rcrun(activate, timeout=60, lines=3)
        end, f_a1 = time.time() + 30, {}
        while time.time() < end:
            f_a1 = files_state()
            if f_a1["windows_ok"] and f_a1["windows"]:
                break
            time.sleep(2)
        checks8["an Activate opens one window, in the same process"] = (
            rc_a1 == 0 and f_a1["windows_ok"] and len(f_a1["windows"]) == 1 and files_one_process(f_a1, files_pid))
        rc_a2, o_a2 = rcrun(activate, timeout=60, lines=3)
        time.sleep(5)
        f_a2 = files_state()
        checks8["a second Activate reaches the same process, and the one window"] = (
            rc_a2 == 0 and f_a1["windows_ok"] and f_a2["windows_ok"] and len(f_a1["windows"]) == 1
            and f_a2["windows"] == f_a1["windows"] and files_one_process(f_a2, files_pid))
        _, data = v.run(f"stat -c '%a %U' /home/{u}/apps/com.rougeos.Files/data 2>&1; "
                        f"ls -la /home/{u}/apps/com.rougeos.Files/data 2>&1 | cut -c1-160 | head -8")
        checks8["its data folder is the user's, 700"] = data.splitlines()[:1] == [f"700 {u}"]
        ev8.append(f"--- before the launches: {f_before}\n--- Activate (rc {rc_a1})\n{o_a1}\n--- then: {f_a1}"
                   f"\n--- a second Activate (rc {rc_a2})\n{o_a2}\n--- then: {f_a2}\n--- the data folder\n{data}")

        # What the strip's buttons run: the opener, as the user. Its Files is
        # the running one (G8 above), whose window is open: the opener's
        # start hands it its launch and ends, so the window stays the one
        # window of the unit app-com.rougeos.Files.service, in app.slice.
        rcs = {}
        for name in ("files", "messages", "gtk"):
            rcs[name], o = rcrun(f"{mgr} {opener} {name}", timeout=60, lines=3)
            ev.append(f"--- {opener} {name} (rc {rcs[name]})\n{o}")
        found, ws = wait_windows({"files": lambda w: w.get("app_id") == "com.rougeos.Files",
                                  "messages": lambda w: w.get("app_id") == "com.rougeos.prototypes.Messages",
                                  "gtk": lambda w: w.get("title") == "A GTK 3 window"})
        time.sleep(3)
        f_op = files_state()
        checks["the opener opens Files, Messages and GTK's dialog"] = (
            all(r == 0 for r in rcs.values()) and all(found.values())
            and f_op.get("ActiveState") == "active" and f_op.get("Slice") == "app.slice"
            and unit_ok("com.rougeos.prototypes.Messages") and unit_ok("org.gnome.Zenity"))
        checks8["the strip's opener reaches the same process, and the one window"] = (
            rcs["files"] == 0 and f_a1["windows_ok"] and f_op["windows_ok"] and len(f_a1["windows"]) == 1
            and f_op["windows"] == f_a1["windows"] and files_one_process(f_op, files_pid))
        ev.append(f"--- windows after the opener: {ws}\n--- units: {files_unit} {f_op.get('ActiveState')} "
                  f"{f_op.get('Slice')} {unit_of('com.rougeos.prototypes.Messages')} {unit_of('org.gnome.Zenity')}")
        ev8.append(f"--- after the opener's start of Files (rc {rcs['files']}): {f_op}")
        time.sleep(5)
        ow, oh, opx = screendump(qsock, "G7-opened")

        # The session's return (T443): a switch to the text console and back.
        # Ours is paused, then takes the session back and must draw again:
        # before the fix it blocked itself on a lock at every return, so its
        # control socket stopped answering and the screen kept the console's
        # text. Read before and after: the control socket's frame log (drawn
        # and flips) and its picture (which redraws the scene, so it does not
        # prove what is scanned out), and QEMU's screendump of the scanout,
        # which is what a person sees. Compared in the still areas: 16 by 16
        # cells 40 points clear of every window (their shadows), and the
        # strip's row. Not covered: sleep (s2idle). This is not a sleep check.
        t_ret = time.time()
        rbox = []
        for w in windows():
            r = w.get("frame") or w
            if all(isinstance(r.get(k), int) for k in ("x", "y", "width", "height")):
                rbox.append((r["x"] - 40, r["y"] - 40, r["width"] + 80, r["height"] + 80))
        still = [[x, y, 16, 16] for y in range((bar_bottom + 15) // 16 * 16, strip_top - 16, 16) for x in range(0, ow - 15, 16)
                 if not any(bx < x + 16 and x < bx + bw_ and by < y + 16 and y < by + bh_ for bx, by, bw_, bh_ in rbox)]
        still.append([0, strip_top + 3, ow, oh - strip_top - 5])
        rt_dir = f"/run/user/{uid}"

        def frames_now():
            _, t = v.run(f"{mgr} timeout 15 python3 /run/g7/return.py frames 2>&1 | tail -1", timeout=60)
            try:
                return json.loads(t.strip().splitlines()[-1])
            except (ValueError, IndexError):
                return {"error": t.strip()[-200:]}
        f0 = frames_now()
        _, p0 = v.run(f"{mgr} timeout 30 python3 /run/g7/return.py picture {rt_dir}/g7-p0.png 2>&1 | tail -1", timeout=60)
        _, vt = v.run(f"sid=$(loginctl show-user {u} -p Display --value); loginctl show-session \"$sid\" -p VTNr --value")
        vt = vt.strip() if vt.strip().isdigit() else "8"
        v.run(f"chvt 1; sleep 2; chvt {vt}; sleep 3", timeout=60)
        t_ask = time.time()
        f1 = frames_now()
        answered = round(time.time() - t_ask, 1)
        checks["after a switch to the console and back, ours answers its control socket within 5 s"] = (
            isinstance(f1.get("drawn"), int) and answered <= 5)
        time.sleep(1)
        f2 = frames_now()
        checks["after the switch, ours draws and flips again"] = all(
            isinstance(f.get(k), int) for f in (f0, f2) for k in ("drawn", "flips")) and (
            f2["drawn"] > f0["drawn"] and f2["flips"] > f0["flips"])
        _, p1 = v.run(f"{mgr} timeout 30 python3 /run/g7/return.py picture {rt_dir}/g7-p1.png 2>&1 | tail -1", timeout=60)
        with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as t:
            json.dump(still, t)
        push_file(v, t.name, f"{rt_dir}/g7-still.json")
        os.unlink(t.name)
        _, cmp_out = v.run(f"chmod 644 {rt_dir}/g7-still.json; {mgr} timeout 120 python3 /run/g7/return.py compare "
                           f"{rt_dir}/g7-p0.png {rt_dir}/g7-p1.png \"$(cat {rt_dir}/g7-still.json)\" 2>&1 | tail -1", timeout=180)
        try:
            pic = json.loads(cmp_out.strip().splitlines()[-1])
        except (ValueError, IndexError):
            pic = {"error": cmp_out.strip()[-200:]}
        checks["after the switch, the control socket's picture matches the one before in the still areas"] = (
            isinstance(pic.get("mean"), (float, int)) and pic["mean"] <= 4 and pic["far"] <= 0.02)
        rw_, rh_, rpx = screendump(qsock, "G7-return")
        tot = n = far = dark = 0
        for x0, y0, cw, ch in still:
            for y in range(y0, min(y0 + ch, oh, rh_)):
                for x in range(x0, min(x0 + cw, ow, rw_)):
                    i, j = (y * ow + x) * 3, (y * rw_ + x) * 3
                    ds = [abs(opx[i + k] - rpx[j + k]) for k in range(3)]
                    tot += sum(ds)
                    n += 1
                    far += max(ds) > 24
                    dark += max(rpx[j:j + 3]) < 16
        scr = {"pixels": n, "mean": round(tot / 3 / n, 2) if n else None, "far": round(far / n, 4) if n else None,
               "near-black": round(dark / n, 4) if n else None}
        checks["after the switch, the screen shows the desktop again, not the console (QEMU's screendump)"] = (
            bool(n) and scr["mean"] <= 4 and scr["far"] <= 0.02 and scr["near-black"] < 0.5)
        _, jr = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a -E "
                      "'session (paused|active again|taken back)|after the session.s return|page flip lost' | cut -c1-260 | tail -12")
        checks["after the switch, ours' journal says the session was taken back and its first frame is on the screen, "
               "with no page flip lost"] = (
            "session taken back" in jr and "the first frame after the session's return is on the screen" in jr
            and "page flip lost" not in jr)
        ev.append(f"--- the console switch (chvt 1, 2 s, chvt {vt}, 3 s; T443), {round(time.time() - t_ret)} s in all: "
                  f"frames before {f0}, after {f1} (answered in {answered} s), 1 s later {f2}; pictures {p0.strip()[-120:]} "
                  f"then {p1.strip()[-120:]}, compared in {len(still)} still areas: {pic}; the scanout against G7-opened: "
                  f"{scr}\n--- ours' journal on the session's pause and return\n{jr}")
        _, fj = v.run(f"journalctl -b _UID={uid} _SYSTEMD_USER_UNIT={files_unit} --no-pager -o cat | cut -c1-200 | tail -15",
                      timeout=60)
        ev8.append(f"--- Files' journal in the session (recorded)\n{fj}")

        # G8 (T426): the window that is open now, by its row in Files' own
        # database, is to be back in the next session.
        with tempfile.NamedTemporaryFile("w", suffix=".mjs", delete=False) as t:
            t.write(G8_ROWS)
        push_file(v, t.name, "/run/g7/rows.mjs")
        os.unlink(t.name)
        v.run("chmod 644 /run/g7/rows.mjs")

        def rows():
            _, o = v.run(f"{mgr} node /run/g7/rows.mjs /home/{u}/apps/com.rougeos.Files/data/windows.sqlite "
                         f"2>/dev/null | tail -1", timeout=60)
            try:
                r = json.loads(o.strip().splitlines()[-1])
            except (ValueError, IndexError):
                return {"ok": False, "error": f"no reading: {o.strip()[-200:]}"}
            return r if isinstance(r, dict) else {"ok": False, "error": "not an object"}
        # Files is pressed where no other window covers it, so that it has the
        # keyboard at the end: only the window that had it may take it again.
        seen = {w.get("app_id"): w.get("frame") or w for w in windows()}
        covers = [f for a, f in seen.items() if a != "com.rougeos.Files"]
        f_at = seen.get("com.rougeos.Files")
        free = uncovered(f_at, covers) if f_at else []
        if free:
            press(qsock, *free[0])
            time.sleep(2)
        had = [w.get("app_id") for w in windows() if w.get("focused")]
        f_left, rows_left = files_state(), rows()
        rc, out = rcrun(f"rouge-session stop {u}", timeout=60)
        ev.append(f"--- stop (rc {rc})\n{out}")

        # G8: Files is stopped with the session (its unit's PartOf=).
        end, f_end = time.time() + 15, {}
        while time.time() < end:
            _, o = v.run(f"echo state=$({mgr} systemctl --user show -P ActiveState {files_unit} 2>&1 | head -1); "
                         f"echo procs=$(pgrep -u {uid} -f '{files_proc}' | tr '\\n' ' ')", timeout=60)
            f_end = dict(re.findall(r"^(\w+)=(.*)$", o, re.M))
            if not f_end.get("procs", "").strip() and f_end.get("state") not in ("active", "deactivating"):
                break
            time.sleep(1)
        checks8["stopped with the session"] = (
            rc == 0 and not f_end.get("procs", "").strip() and f_end.get("state") not in ("active", "deactivating", "failed"))
        ev8.append(f"--- after rouge-session stop (rc {rc}): {f_end}")

        # The opener failing neither ends nor holds the session.
        v.run(f"printf '#!/bin/sh\\necho g7: the opener fails >&2\\nexit 1\\n' > /run/g7/fail && chmod 755 /run/g7/fail && "
              f"mount --bind /run/g7/fail {opener}", check=True)
        # G18's piece of the shell, before any other that asks (T1119).
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "awake-guest.py"), "/run/g7/awake-guest.py")
        v.run("printf 'command = /usr/bin/python3 -I /run/g7/awake-guest.py piece\\norder = 1\\nfeed = yes\\nawake = yes\\n' "
              "> /etc/rouge/shell.d/test-awake.shell && chmod 644 /etc/rouge/shell.d/test-awake.shell", check=True)
        rc, out = rcrun(f"rouge-session start {u}", timeout=150, lines=3)
        end = time.time() + 30
        while time.time() < end:
            _, st = v.run(f"echo dev=$({mgr} systemctl --user show -P ActiveState rouge-dev-apps.service); "
                          f"echo comp=$({comp_show(mgr, u, '-P ActiveState')}); "
                          f"echo target=$({mgr} systemctl --user is-active graphical-session.target)")
            f = dict(re.findall(r"^(\w+)=(.*)$", st, re.M))
            if f.get("dev") == "failed":
                break
            time.sleep(2)
        v.run(f"umount {opener}")
        f_again = files_state()
        ev8.append(f"--- the next session (recorded): {f_again}")
        checks["the opener failing neither ends nor holds the session"] = (
            rc == 0 and f.get("dev") == "failed" and f.get("comp") == "active" and f.get("target") == "active")
        ev.append(f"--- start with the opener failing (rc {rc})\n{out}\n{f}")

        # G8, an open that reaches Files (apps T557, T576), in this second
        # session, once the window that came back is closed. A
        # folder made for it under Files' Home ($HOME/user), so that the path
        # shows it reached Files: a plain Activate opens Home itself. The
        # window's folder is read from Files' own database, the row the open
        # made; the compositor's listing gives a window's id, app id and
        # title, and Files' title is not asserted to name the folder.
        end, f_2 = time.time() + 60, {}
        while time.time() < end:
            f_2 = files_state()
            if (f_2.get("owner_pid") and f_2.get("owner_pid") == f_2.get("MainPID")
                    and f_2.get("ActiveState") == "active" and f_2.get("SubState") == "running"):
                break
            time.sleep(3)
        pid_2 = f_2.get("MainPID", "")

        # T426: the desktop brings back the window that the Activate opened in
        # the first session and that was open at its end: one, with the same
        # row, and the keyboard, since it had it and nobody has pressed
        # anything. Closed with its button, 23 points in and 22 down (Files
        # has no key for it), it goes with its row, and Files goes on.
        end, f_back = time.time() + 60, {}
        while time.time() < end:
            f_back = files_state()
            if f_back["windows"]:
                break
            time.sleep(2)
        time.sleep(4)
        f_back, rows_back = files_state(), rows()
        back = windows()
        focused = [w.get("app_id") for w in back if w.get("focused")]
        checks8["the window open at the session's end is back in the next one, alone, with its saved row and the keyboard"] = (
            f_left["windows_ok"] and len(f_left["windows"]) == 1 and f_back["windows_ok"] and len(f_back["windows"]) == 1
            and rows_left.get("ok") is True and len(rows_left["rows"]) == 1 and rows_back == rows_left
            and had == focused == ["com.rougeos.Files"])
        for w in back:
            if w.get("app_id") == "com.rougeos.Files":
                press(qsock, w["x"] + 23, w["y"] + 22)
        end, f_shut, rows_shut = time.time() + 20, {}, {}
        while time.time() < end:
            f_shut, rows_shut = files_state(), rows()
            if f_shut["windows_ok"] and not f_shut["windows"] and rows_shut.get("rows") == []:
                break
            time.sleep(2)
        checks8["closed with its button, it goes with its row, and Files goes on as the same process"] = (
            f_shut["windows_ok"] and f_shut["windows"] == [] and rows_shut == {"ok": True, "rows": []} and bool(pid_2)
            and f_shut.get("MainPID") == pid_2 and f_shut.get("owner_pid") == pid_2 and f_shut.get("procs", "").split() == [pid_2])
        ev8.append(f"--- at the first session's end: {f_left['windows']}; saved windows {rows_left}; pressed at {free[:1]}, the keyboard: {had}\n--- in the next one: "
                   f"{f_back}; saved windows {rows_back}; the keyboard: {focused}\n--- after its close button: {f_shut}; saved windows {rows_shut}")

        # G10 (T591): a sandboxed app's Activate, with Files running and no
        # window of it. The tests' Flatpak app, installed for the user now;
        # the talk to com.rougeos.Files granted for this run only, by a grant
        # file in the machine's /var (not in the image) and the run's own
        # --talk-name, removed after G10.
        t10 = time.time()
        U10 = f"{mgr} systemd-run --user --wait --pipe --quiet --collect --"
        grant10 = "/var/lib/rouge/flatpak/grants/com.rougeos.test.Wayland"
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "flatpak-repo.sh"), "/run/g7/flatpak-repo.sh")
        rc_r, o_r = rcrun("bash /run/g7/flatpak-repo.sh /run/g7/repo-dir wayland", timeout=600, lines=5)
        rc_i, o_i = rcrun(f"{U10} sh -c 'flatpak remote-add --user --if-not-exists "
                          f"--gpg-import=/run/g7/repo-dir/key.gpg rouge-test file:///run/g7/repo-dir/repo && "
                          f"flatpak install --user -y --noninteractive rouge-test com.rougeos.test.Wayland'",
                          timeout=900, lines=5)
        rc_g, o_g = rcrun(f"printf 'rouge-flatpak-grant 1\\n# G10 (T591): this run only\\ntalk com.rougeos.Files\\n' > {grant10} "
                          f"&& chown 0:0 {grant10} && chmod 644 {grant10} && stat -c '%U:%G %a' {grant10}", timeout=60)
        with tempfile.NamedTemporaryFile("w", suffix=".sh", delete=False) as t:
            t.write(G10_SANDBOX)
        push_file(v, t.name, "/run/g7/g10-sandbox.sh")
        os.unlink(t.name)
        v.run("chmod 644 /run/g7/g10-sandbox.sh")
        checks10["the test app installed and the talk granted for this run"] = rc_r == 0 and rc_i == 0 and rc_g == 0
        ev10.append(f"--- the test repository (rc {rc_r})\n{o_r}\n--- install (rc {rc_i})\n{o_i}\n--- the grant file (rc {rc_g})"
                    f"\n{o_g}\n--- set up in {round(time.time() - t10)} s")

        # G16 (T897): what an app hears of the network from the portal, which
        # runs as the person and so is not answered by NetworkManager. There
        # is a way out by the cable, so the app must hear "online".
        rc_n, o_n = rcrun(f"ip -4 route show default; {U10} flatpak run --share=network --command=bash com.rougeos.test.Wayland -c "
                          "'gdbus call --session --timeout 10 --dest org.freedesktop.portal.Desktop --object-path "
                          "/org/freedesktop/portal/desktop --method org.freedesktop.portal.NetworkMonitor.GetStatus' 2>&1",
                          timeout=120, lines=5)
        checks16["a sandboxed app hears from the portal that the computer is online"] = (
            "via 10.0.2.2" in o_n and "'available': <true>" in o_n)
        ev16.append(f"--- the way out, and what a sandboxed app hears of it (rc {rc_n})\n{o_n}")
        sandboxed = (f"{U10} flatpak run --talk-name=com.rougeos.Files --command=bash com.rougeos.test.Wayland -s "
                     f"< /run/g7/g10-sandbox.sh")

        def g10_call(label):
            """The sandboxed Activate: gdbus's answer, judged by its status,
            its one error line and the policy the sandbox holds."""
            rc, o = rcrun(sandboxed, timeout=180, lines=30)
            status, name, message, policy = g10_answer(o)
            ok = (rc == 0 and status == 1 and (name, message) == G10_SANDBOXED
                  and "com.rougeos.Files=talk" in policy)
            ev10.append(f"--- {label}: the sandboxed Activate (rc {rc}): gdbus status {status}, error {name!r}: "
                        f"{message!r}; policy {policy}\n{o}")
            return ok, time.time()

        def g10_no_window(label, pid=None):
            """Every 2 s for 10 s, a checked reading with no window of Files;
            with `pid`, the same process throughout."""
            seen, last, end = [], {}, time.time() + 10
            while time.time() < end:
                last = files_state()
                seen.append(last.get("windows_ok") is True and last["windows"] == []
                            and (pid is None or (last.get("MainPID") == pid and last.get("owner_pid") == pid
                                                 and last.get("procs", "").split() == [pid])))
                time.sleep(2)
            ev10.append(f"--- {label}: every 2 s for 10 s, no window of Files{' and the same process' if pid else ''}: "
                        f"{seen}; last: {last}")
            return len(seen) >= 3 and all(seen), last

        f10a = files_state()
        before10 = (bool(pid_2) and f10a.get("windows_ok") is True and f10a["windows"] == []
                    and f10a.get("MainPID") == pid_2 and f10a.get("owner_pid") == pid_2)
        ev10.append(f"--- Files running, before the call: {f10a}")
        ok_a, _ = g10_call("Files running")
        quiet_a, f10b = g10_no_window("Files running", pid_2)
        checks10["Files running: the sandboxed Activate refused as Sandboxed, no window, the same process"] = (
            before10 and ok_a and quiet_a and f10b.get("NRestarts") == f10a.get("NRestarts")
            and str(f10a.get("NRestarts", "")).isdigit())

        g12_starts(v, uid, mgr, rcrun, checks12, ev12)
        g14_picture(v, u, checks14, ev14, asked_to_crash)
        g18_awake(v, u, checks18, ev18)
        g19_compositor(v, u, checks19, ev19)
        g21_offered(v, u, checks21, ev21)

        child = f"g8-open-{os.urandom(4).hex()}"
        rc_d, o_d = rcrun(f"{mgr} mkdir /home/{u}/user/{child}", timeout=60, lines=3)
        # The name can be owned before Files has made its table: a reading
        # that fails is tried again for 20 s, and its error kept if it stays.
        rows_before, end_rb = rows(), time.time() + 20
        while rows_before.get("ok") is not True and time.time() < end_rb:
            time.sleep(2)
            rows_before = rows()
        f_2b = files_state()
        no_window_2 = f_2b.get("windows_ok") is True and f_2b["windows"] == []
        rc_o2, o_o2 = rcrun(f"{mgr} gio open /home/{u}/user/{child}", timeout=60, lines=4)
        end, f_o2 = time.time() + 30, {}
        while time.time() < end:
            f_o2 = files_state()
            if f_o2["windows_ok"] and f_o2["windows"]:
                break
            time.sleep(2)
        rows_after = rows()
        before_keys = {r.get("key") for r in rows_before.get("rows", [])} if rows_before.get("ok") is True else None
        new_rows = ([r for r in rows_after.get("rows", []) if r.get("key") not in before_keys]
                    if rows_after.get("ok") is True and before_keys is not None else None)
        def same_2(s):
            """This session's Files: the same main process, owning the name,
            the only one running Files, restarted no more than at its start
            (its count carries over from the first session's unit)."""
            return (bool(pid_2) and s.get("ActiveState") == "active" and s.get("MainPID") == pid_2
                    and s.get("owner_pid") == pid_2 and s.get("procs", "").split() == [pid_2]
                    and str(f_2.get("NRestarts", "")).isdigit() and s.get("NRestarts") == f_2.get("NRestarts"))
        checks8["gio open of a folder in Files' Home, with no window: one window, the same process, that folder saved"] = (
            rc_d == 0 and no_window_2 and same_2(f_2b) and rc_o2 == 0
            and f_o2["windows_ok"] and len(f_o2["windows"]) == 1 and same_2(f_o2)
            and new_rows is not None and [r.get("path") for r in new_rows] == [child])
        titles = [w.get("title") for w in windows() if w.get("app_id") == "com.rougeos.Files"]
        ev8.append(f"--- the next session: Files at sign-in {f_2}\n--- mkdir {child} (rc {rc_d})\n{o_d}\n"
                   f"--- before the open: {f_2b}; saved windows {rows_before}\n--- gio open /home/{u}/user/{child} "
                   f"(rc {rc_o2})\n{o_o2}\n--- then: {f_o2}; saved windows {rows_after}; new {new_rows}; "
                   f"the window's title (recorded) {titles}")

        # T1326: one Open with a folder in Home and one outside it, while the
        # window is there, is refused as a whole; then a valid folder alone is
        # taken, by the same window. gdbus waits, and names the error.
        child2 = f"g8-open-{os.urandom(4).hex()}"
        rc_d2, o_d2 = rcrun(f"{mgr} mkdir /home/{u}/user/{child2}", timeout=60, lines=3)

        def open_call(*paths):
            uris = ",".join(f"'file://{p}'" for p in paths)
            return rcrun(f"{mgr} gdbus call --session --timeout 10 --dest com.rougeos.Files "
                         f"--object-path /com/rougeos/Files --method org.freedesktop.Application.Open "
                         f"\"[{uris}]\" '@a{{sv}} {{}}'", timeout=60, lines=4)
        was, f_was = rows(), files_state()
        rc_o3, o_o3 = open_call(f"/home/{u}/user/{child2}", "/usr")
        time.sleep(10)
        still, f_still = rows(), files_state()
        checks8["one Open of a folder in Home and one outside: NotInHome, the same window, folder and selection"] = (
            rc_d2 == 0 and rc_o3 != 0 and "com.rougeos.Launch.NotInHome" in o_o3
            and was.get("ok") is True and still == was and f_was["windows_ok"] and f_still["windows_ok"]
            and len(f_was["windows"]) == 1 and f_still["windows"] == f_was["windows"] and same_2(f_still))
        rc_o4, o_o4 = open_call(f"/home/{u}/user/{child2}")
        end, now, f_now = time.time() + 30, {}, {}
        while time.time() < end:
            now, f_now = rows(), files_state()
            if any(r.get("path") == child2 for r in now.get("rows", [])):
                break
            time.sleep(2)
        checks8["then that folder alone is taken, by the same window"] = (
            rc_o4 == 0 and f_now["windows"] == f_was["windows"] and same_2(f_now)
            and [r.get("path") for r in now.get("rows", [])].count(child2) == 1
            and len(now.get("rows", [])) == len(was.get("rows", [])))
        ev8.append(f"--- Open of {child2} and /usr (rc {rc_o3})\n{o_o3}\n--- saved before {was}, after {still}; {f_still}\n"
                   f"--- Open of {child2} alone (rc {rc_o4})\n{o_o4}\n--- then: {now}; {f_now}")

        # G10 (T591), Files not running: its unit stopped, the name with no
        # owner; the sandboxed call makes the bus start the unit, and is
        # refused by that start before any of the app's code runs.
        files_tmp = f"/run/user/{uid}/app-tmp/{files_unit.removesuffix('.service')}"
        rc_t1, _ = rcrun(f"test -d {files_tmp}", timeout=60)
        rc_s, o_s = rcrun(f"{mgr} systemctl --user stop {files_unit}", timeout=60, lines=3)
        end, f10c = time.time() + 15, {}
        while time.time() < end:
            f10c = files_state()
            if not f10c.get("owner_pid") and not f10c.get("procs", "").strip() and f10c.get("ActiveState") == "inactive":
                break
            time.sleep(1)
        rc_t2, _ = rcrun(f"test ! -e {files_tmp}", timeout=60)
        checks8["Files' temporary folder is gone once its unit is stopped"] = rc_t1 == 0 and rc_t2 == 0
        stopped10 = (rc_s == 0 and not f10c.get("owner_pid") and not f10c.get("procs", "").strip()
                     and f10c.get("ActiveState") == "inactive" and f10c.get("windows_ok") is True and f10c["windows"] == [])
        ev10.append(f"--- Files stopped (rc {rc_s})\n{o_s}\n--- then: {f10c}")
        ok_c, t_refused = g10_call("Files not running")
        end, f10d = time.time() + 10, {}
        while time.time() < end:
            f10d = files_state()
            if f10d.get("ActiveState") == "active" and f10d.get("owner_pid") and f10d.get("owner_pid") == f10d.get("MainPID"):
                break
            time.sleep(1)
        pid_10 = f10d.get("MainPID", "")
        started10 = (f10d.get("ActiveState") == "active" and bool(pid_10) and pid_10 not in ("0", pid_2)
                     and f10d.get("owner_pid") == pid_10)
        ev10.append(f"--- after the call, the unit: {f10d}")
        quiet_c, _ = g10_no_window("Files not running")
        checks10["Files not running: the bus starts its unit for the sandboxed Activate, refused as Sandboxed, no window"] = (
            stopped10 and ok_c and started10 and quiet_c)
        # What the start does then, recorded: 15 s and 75 s after the refusal.
        for at in (15, 75):
            time.sleep(max(0, t_refused + at - time.time()))
            ev10.append(f"--- {at} s after the refusal (recorded): {files_state()}")
        _, fj10 = v.run(f"journalctl -b _UID={uid} _SYSTEMD_USER_UNIT={files_unit} --no-pager -o cat | "
                        f"grep -a -E 'kit: a launch|refused|Sandboxed' | cut -c1-260 | tail -8", timeout=60)
        ev10.append(f"--- Files' journal on the refusals (recorded)\n{fj10}")

        # Then the session's own Activate, as G8 sends it: taken.
        rc_e, o_e = rcrun(f"{mgr} busctl --user --timeout=10 call com.rougeos.Files /com/rougeos/Files "
                          f"org.freedesktop.Application Activate 'a{{sv}}' 0", timeout=60, lines=3)
        # rcrun's output: the line rc=N, then the command's (none for an
        # empty reply, and then no line break after rc=N either).
        m_e = re.fullmatch(r"\s*rc=\d+(?:\n(.*))?", o_e, re.S)
        reply_e = (m_e.group(1) or "").strip() if m_e else None
        end, f10e = time.time() + 30, {}
        while time.time() < end:
            f10e = files_state()
            if f10e["windows_ok"] and f10e["windows"]:
                break
            time.sleep(2)
        checks10["the session's own Activate is taken: an empty reply, one window"] = (
            rc_e == 0 and reply_e == "" and f10e["windows_ok"] and len(f10e["windows"]) == 1
            and f10e.get("ActiveState") == "active" and bool(f10e.get("MainPID"))
            and f10e.get("owner_pid") == f10e.get("MainPID"))
        ev10.append(f"--- the session's Activate (rc {rc_e}), reply {reply_e!r}\n{o_e}\n--- then: {f10e}")
        rc_x, o_x = rcrun(f"rm -f {grant10}; test ! -e {grant10}", timeout=60)
        checks10["the grant file removed"] = rc_x == 0
        ev10.append(f"--- G10 took {round(time.time() - t10)} s")

        g8_folders(v, u, checks8, ev8)

        # G8, a cold start of Files with its launch traced (T633, kit T590):
        # its unit stopped, then the session's Activate, for which the bus
        # starts the unit, with KIT_TRACE_LAUNCH=1 in the user's manager for
        # that start only. The framework (kit/crates/backend-rune, launches.rs)
        # then writes on the app's log first-commit (the first batch with
        # content applied to the open window) and first-frame (the frame that
        # put it on screen), each with `ms` from KIT_LAUNCHED_AT, which
        # launch.mjs sets in launch(): the unit's fork, the kit-react script
        # and Node's own start come before it and are not in the figure. At
        # 96c35739 one window can write each line twice, under a millisecond
        # apart (seen in base run 51263598847); the first of each is printed.
        # Cold is the process only: Files ran before in this boot, so its
        # files are in the page cache.
        # No process of Files before this one had the variable, so every
        # trace-launch line of the unit in this boot is this start's. The two
        # figures are recorded, not judged: under software rendering in a VM
        # they say little; the window is judged, as the other launches'.
        t_cold = time.time()
        prev_pid = f10e.get("MainPID", "")
        rc_ce, o_ce = rcrun(f"{mgr} systemctl --user set-environment KIT_TRACE_LAUNCH=1", timeout=60, lines=3)
        rc_cs, o_cs = rcrun(f"{mgr} systemctl --user stop {files_unit}", timeout=60, lines=3)
        end, f_cs = time.time() + 15, {}
        while time.time() < end:
            f_cs = files_state()
            if not f_cs.get("owner_pid") and not f_cs.get("procs", "").strip() and f_cs.get("ActiveState") == "inactive":
                break
            time.sleep(1)
        stopped_c = (rc_ce == 0 and rc_cs == 0 and not f_cs.get("owner_pid") and not f_cs.get("procs", "").strip()
                     and f_cs.get("ActiveState") == "inactive")
        rc_ca, o_ca = rcrun(f"{mgr} busctl --user --timeout=30 call com.rougeos.Files /com/rougeos/Files "
                            f"org.freedesktop.Application Activate 'a{{sv}}' 0", timeout=90, lines=3)
        end, f_ca = time.time() + 30, {}
        while time.time() < end:
            f_ca = files_state()
            if f_ca["windows_ok"] and f_ca["windows"]:
                break
            time.sleep(2)
        pid_c = f_ca.get("MainPID", "")
        checks8["a cold start: the session's Activate with Files stopped opens one window, in a new process"] = (
            stopped_c and rc_ca == 0 and f_ca["windows_ok"] and len(f_ca["windows"]) == 1
            and f_ca.get("ActiveState") == "active" and pid_c not in ("", "0", prev_pid)
            and f_ca.get("owner_pid") == pid_c and f_ca.get("procs", "").split() == [pid_c])

        def traced():
            """The unit's trace-launch lines in this boot, each a dict."""
            _, o = v.run(f"journalctl -b _UID={uid} _SYSTEMD_USER_UNIT={files_unit} --no-pager -o cat | "
                         f"grep -a -F '\"event\":\"trace-launch\"' | cut -c1-300 | tail -60", timeout=60)
            got = []
            for line in o.splitlines():
                try:
                    j = json.loads(line[line.index("{"):])
                except ValueError:
                    continue
                if isinstance(j, dict) and j.get("event") == "trace-launch":
                    got.append(j)
            return got
        # The lines are waited for up to 30 s after the window was read
        # (the journal takes a stream's lines a little after they are written).
        end, trace_c = time.time() + 30, []
        while True:
            trace_c = traced()
            if any(t.get("what") == "first-frame" for t in trace_c) or time.time() >= end:
                break
            time.sleep(2)
        # Then as many starts as fit in two minutes, beside as many of the
        # Files main last published, on this machine (T704): one figure of a
        # VM says little, and one machine's figures say nothing of another's.
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "first-frame-guest.py"), "/run/g7/first-frame-guest.py")
        disk_c = "/dev/disk/by-id/virtio-mainfiles" if main_disk else ""
        _, o = v.run(f"python3 -I /run/g7/first-frame-guest.py {u} 120 {disk_c} 2>&1 | tail -1", timeout=600)
        try:
            five = json.loads(o.strip().splitlines()[-1])
        except (ValueError, IndexError):
            five = {"failed": o[-1500:]}
        five_c = [f"--- Files' first frame, starts taking turns, ms from the launcher's start (recorded, not judged); main's: {main_was}"]
        for side in ("image", "main"):
            r = five.get(side)
            if r:
                five_c.append(f"{side} ({r['commit']}): {len(r['frames'])} starts, median {r.get('median')}, worst {r.get('worst')}, "
                              f"drawn on {sorted(r['on'])}, one start before them {r['uncounted']}"
                              + (f", {r['made again']} made again (its figure not readable)" if r.get("made again") else "")
                              + f"\n  frames: {r['frames']}\n  medians of the traced steps, and of the processor time: {r['steps']}")
        if all((five.get(x) or {}).get("median") for x in ("image", "main")):
            times_main = five["image"]["median"] / five["main"]["median"]
            five_c.append(f"the image's median is {times_main:.2f} times main's"
                          + (": FINDING, over the limit of 1.10" if times_main > 1.10 else ", within the limit of 1.10"))
        else:
            five_c.append("FINDING: no comparison with main's was made")
        five_c += [f"{k}: {five[k]}" for k in ("failed", "not put back", "seconds") if k in five]
        print("\n".join(five_c), flush=True)
        rc_cu, _ = rcrun(f"{mgr} systemctl --user unset-environment KIT_TRACE_LAUNCH", timeout=60, lines=3)

        # The launcher (T972): a person's first press after signing in is
        # likely its key. Here, in the second session, where Files can be
        # started as at sign-in, with no window, and be the app that is typed
        # for: the only app of ours with a desktop entry.
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "launcher-guest.py"), "/run/g7/launcher-guest.py")
        v.run(f"{mgr} systemctl --user restart {files_unit}", timeout=60)
        end = time.time() + 30
        while time.time() < end and any(w.get("app_id") == "com.rougeos.Files" for w in windows()):
            time.sleep(1)

        def launcher_state():
            _, t = v.run(f"{mgr} python3 -I /run/g7/launcher-guest.py 2>&1 | tail -1", timeout=60)
            try:
                return json.loads(t.strip().splitlines()[-1])
            except (ValueError, IndexError):
                return {"error": t.strip()[-300:]}
        c, seen_l, ms = launcher_steps(
            launcher_state, lambda keys: qmp_input([[{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": k}}}] for k, down in keys]),
            lambda n: screendump(qsock, n), "com.rougeos.Files", "files")
        checks.update(c)
        # What the shell's programs were given, as on a person's computer: the
        # test's kinder environment hid that no Flatpak app could be opened (T1284).
        _, t = v.run(f"for p in $(pgrep -P $(pgrep -o -u {uid} -f '^{ours}')); do tr '\\0' '\\n' < /proc/$p/environ | "
                     "sed -n 's/=.*//p' | sort | tr '\\n' ' '; echo; done", timeout=30)
        given = [line.split() for line in t.splitlines() if line.strip()]
        checks["the shell's programs have no variable that names Flatpak's folders"] = bool(given) and not any(
            n == "XDG_DATA_DIRS" or n.startswith("FLATPAK_") for names in given for n in names)
        ev.append(f"--- the variables of each program of the shell:\n{t.strip()}")
        _, t = v.run("grep '^launcher' /usr/share/rouge/shell.d/shell.shell", timeout=30)
        ev.append(f"--- the launcher; its piece's line: {t.strip()}\n" + "\n".join(seen_l)
                  + f"\n--- from the key to the panel's first frame on the screen, ms (recorded, not judged; no graphics card here): {ms}")
        print(f"launcher: ms from the key to its first frame (no graphics card): {ms}", flush=True)

        # G8, the session's compositor killed four times (T1032, kit T574). Its
        # unit's own limit, three starts in 60 s, would end the session at the
        # fourth (G5), and each return would open the play set's windows
        # again: both are kept out for this step. It stands by itself: it waits
        # for the session to be in front with its compositor up, and leaves it
        # so, whatever comes before it or after it.
        t_fo = time.time()
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "follows-session-guest.py"),
                  "/run/g7/follows-session-guest.py")
        v.run("d=/run/systemd/system/rouge-session@.service.d; mkdir -p $d && "
              "printf '[Unit]\\nStartLimitIntervalSec=0\\n' > $d/90-g8-no-limit.conf && systemctl daemon-reload && "
              f"mkdir -p /run/systemd/user && ln -sfn /dev/null /run/systemd/user/rouge-dev-apps.service && "
              f"{mgr} systemctl --user daemon-reload", check=True)
        _, o = v.run(f"{mgr} python3 -I /run/g7/follows-session-guest.py /run/g7/windows.py 2>&1 | tail -1", timeout=400)
        try:
            fo = json.loads(o.strip().splitlines()[-1])
        except (ValueError, IndexError):
            fo = {"failed": o[-1500:]}
        kills = fo.get("kills") or []
        checks8["the session is in front with its compositor up, before those kills and after"] = (
            fo.get("in front before") is True and fo.get("in front after") is True)
        checks8["the compositor killed four times in a minute: Files stops and comes back with the session each time"] = (
            len(kills) == 4 and all(k["followed"] for k in kills) and fo.get("took_s", 99) < 60)
        checks8["then a launch opens its window"] = fo.get("launch", [1])[0] == 0 and fo.get("window") is True
        checks8["without the two lines, the unit's and the base's, the same reading fails"] = (
            len(fo.get("lines") or []) == 2 and len(fo.get("base lines") or []) == 2 and fo.get("copy in use") is True and (fo.get("without") or {}).get("followed") is False)
        # How Files ended at that last kill, by its own unit's run (T1522).
        ending = fo.get("ending") or {}
        inv, gone = str(ending.get("invocation", "")), str(ending.get("pid", 0))
        _, ended = v.run(f"journalctl -b _PID={gone} + USER_INVOCATION_ID={inv} --no-pager -o cat | "
                         "grep -a -E 'OS windowing error|Main process exited' | cut -c1-300 | head -6", timeout=60)
        _, dumps = v.run(f"journalctl -b -q COREDUMP_USER_UNIT={files_unit} --no-pager -o cat | cut -c1-200 | head -5",
                         timeout=60)
        checks8["a window open and the compositor gone, Files ends by itself with status 1 and says why"] = (
            ending.get("window") is True and gone != "0" and "OS windowing error" in ended
            and "code=exited, status=1/FAILURE" in ended)
        checks8["no core dump of Files in this boot"] = not dumps.strip()
        ev8.append(f"--- how Files ended with a window open (pid {gone}):\n{ended}\n--- its core dumps: {dumps.strip() or 'none'}")
        if dumps.strip():
            ev8.append(f"--- the crash:\n{last_words(v, files_unit)}")
        v.run("rm -rf /run/systemd/system/rouge-session@.service.d /run/systemd/user/rouge-dev-apps.service; "
              f"systemctl daemon-reload; {mgr} systemctl --user daemon-reload")
        ev8.append(f"--- the compositor killed four times, then once without the two lines ({round(time.time() - t_fo)} s): "
                   f"{json.dumps(fo)}")

        def trace_ms(what):
            ms = [t.get("ms") for t in trace_c if t.get("what") == what]
            return f"{ms[0]} ms" if ms and isinstance(ms[0], (int, float)) else "not seen"
        ev8.append(f"--- a cold start (T633): KIT_TRACE_LAUNCH set (rc {rc_ce}), the unit stopped (rc {rc_cs}): {f_cs}"
                   f"\n--- Activate (rc {rc_ca})\n{o_ca}\n--- then: {f_ca}"
                   f"\n--- the cold start's launch trace (recorded, not judged): first-commit {trace_ms('first-commit')}, "
                   f"first-frame {trace_ms('first-frame')}, from the launcher's start\n"
                   + "\n".join(five_c) +
                   f"\n--- its trace-launch lines: {json.dumps(trace_c)}"
                   f"\n--- KIT_TRACE_LAUNCH unset (rc {rc_cu}); the cold start took {round(time.time() - t_cold)} s")

        # G17: rouge-power (T601), before G15 switches console and back.
        t17 = time.time()
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "power-guest.py"), "/run/g7/power-guest.py")
        _, o = v.run(f"python3 -I /run/g7/power-guest.py {u} 2>&1 | tail -1", timeout=120)
        try:
            r = json.loads(o.strip().splitlines()[-1])
            checks17 = {str(k): x is True for k, x in r["checks"].items()}
            ev17.append(json.dumps(r["seen"], indent=1)[:20000])
        except (ValueError, IndexError, KeyError, TypeError, AttributeError):
            ev17.append(f"no result from the guest:\n{o[-3000:]}")
        ev17.append(f"--- G17 took {round(time.time() - t17)} s")

        # G15: the power modes, last, as it goes to the console and back.
        t15 = time.time()
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "power-modes-guest.py"), "/run/g7/power-modes-guest.py")
        _, o = v.run(f"python3 -I /run/g7/power-modes-guest.py {u} 2>&1 | tail -1", timeout=600)
        try:
            r = json.loads(o.strip().splitlines()[-1])
            checks15 = {str(k): x is True for k, x in r["checks"].items()}
            ev15.append(json.dumps(r["seen"], indent=1)[:20000])
        except (ValueError, IndexError, KeyError, TypeError, AttributeError):
            ev15.append(f"no result from the guest:\n{o[-3000:]}")
        ev15.append(f"--- G15 took {round(time.time() - t15)} s")
        # X1 to X3: an X server of its own for each X11 app.
        x11_apps(v, qsock, u, checks_x, ev_x)
        # G22: the locks of our services that run by now, the session's included.
        t22 = time.time()
        here = os.path.dirname(os.path.abspath(__file__))
        push_file(v, os.path.join(here, "unit-locks-guest.py"), "/run/g7/unit-locks-guest.py")
        push_file(v, os.path.join(here, "..", "tools", "run-not-yet"), "/run/g7/run-not-yet")
        _, o = v.run(f"python3 -I /run/g7/unit-locks-guest.py --not-yet /run/g7/run-not-yet --user {u} "
                     "> /run/g7/locks 2>&1; tail -1 /run/g7/locks", timeout=120)
        try:
            r = json.loads(o.strip().splitlines()[-1])
            checks22 = {str(k): x is True for k, x in r["checks"].items()}
            checks22["the network's two were looked at"] = (
                {"NetworkManager.service", "wpa_supplicant.service"} <= set(r["seen"]["system"]["names"]))
            ev22.append(json.dumps(r["seen"], indent=1)[:20000])
        except (ValueError, IndexError, KeyError, TypeError, AttributeError):
            # Only the last line: this log is public.
            ev22.append("no result from the guest (its output is in /run/g7/locks)")
        ev22.append(f"--- G22 took {round(time.time() - t22)} s")
        # T1806: an app that is open at a sign-out is open again after the next sign-in, with no
        # press, behind the window that was in front. Here the tests' Flatpak app behind Files.
        def is_files(w):
            return w.get("app_id") == "com.rougeos.Files" and w.get("mapped")

        def is_test_app(w):
            return (w.get("sandbox") or {}).get("app") == "com.rougeos.test.Wayland" and w.get("mapped")
        both = {"Files": is_files, "the tests' app": is_test_app}
        if not any(is_files(w) for w in windows()):
            rcrun(f"{mgr} busctl --user --timeout=30 call com.rougeos.Files /com/rougeos/Files "
                  f"org.freedesktop.Application Activate 'a{{sv}}' 0", timeout=90, lines=3)
        rc_z, o_z = rcrun(f"{mgr} systemd-run --user --quiet --collect --slice=app.slice "
                          f"--unit=app-com.rougeos.test.Wayland@7e57.service "
                          f"flatpak run com.rougeos.test.Wayland shm --size 480x300 --seconds 120", timeout=90, lines=3)
        _, ws = wait_windows(both, seconds=60)
        front = next((w for w in ws if is_files(w)), None)
        free = uncovered(front.get("frame") or front, [w.get("frame") or w for w in ws if w is not front and w.get("mapped")]) if front else []
        if free:
            press(qsock, *free[0])
            time.sleep(2)
        left = windows()
        checks["before the sign-out, Files is in front of the tests' app"] = (
            rc_z == 0 and any(is_test_app(w) for w in left) and [w.get("app_id") for w in left if w.get("focused")] == ["com.rougeos.Files"])
        ev.append(f"--- the tests' app started (rc {rc_z}) {o_z}; pressed on Files at {free[:1]}; windows before the sign-out: {json.dumps(left)[:3000]}")

        # The sign-out with the session running, as a person does it (T1136).
        rc2 = person_times.until_screen_changes(v, qsock, f"rouge-accounts signout {u} > /run/g7/so 2>&1",
                                                person_times.SIGNOUT)
        _, so = v.run("tail -3 /run/g7/so | cut -c1-300")
        checks["sign-out"] = rc2 == 0
        ev.append(f"--- sign-out with the session running (rc {rc2})\n{so}")

        # No dev apps at this sign-in: Tasks and the demo would take the keyboard first.
        v.run("mkdir -p /run/systemd/user && ln -sfn /dev/null /run/systemd/user/rouge-dev-apps.service", check=True)
        t_again = time.time()
        rc_in, o_in = rcrun(f"PASSWORD='{password}' rouge-accounts signin {u}", timeout=300, lines=3)
        rc_s, o_s = rcrun(f"rouge-session start {u}", timeout=150, lines=3)
        wait_windows(both, seconds=90)
        time.sleep(4)
        back = windows()
        at = {n: [i for i, w in enumerate(back) if t(w)] for n, t in both.items()}
        focused = [w.get("app_id") for w in back if w.get("focused")]
        # The list is from the back to the front.
        checks["after the next sign-in, the tests' app is open again with no press, behind Files"] = (
            rc_in == 0 and rc_s == 0 and [len(at[n]) for n in both] == [1, 1]
            and at["the tests' app"][0] < at["Files"][0] and focused == ["com.rougeos.Files"])
        ev.append(f"--- signed in again (rc {rc_in}, {rc_s})\n{o_in}\n{o_s}\nwindows: {json.dumps(back)[:3000]}")

        # T1796: in our apps the logo key is Command. With W it closes Files' window.
        qmp_input([[{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": k}}}]
                   for k, down in (("meta_l", True), ("w", True), ("w", False), ("meta_l", False))])
        end = time.time() + 20
        while time.time() < end and any(is_files(w) for w in windows()):
            time.sleep(1)
        ok_w, shut, error = windows_checked()
        checks["the logo key with W, Command in our apps, closes Files' window"] = (
            focused == ["com.rougeos.Files"] and ok_w and not any(is_files(w) for w in shut))
        ev.append(f"--- after the logo key and W: {json.dumps(shut)[:2000]} {error}")
        ev.append(f"--- from the second sign-in to here: {round(time.time() - t_again)} s")

        # T131: the system's emoji font. A sandboxed app is given ours too, and a picture
        # to look at: a line with an emoji and one without, in Files and in a GTK window.
        for name in ("emoji-sandbox.sh", "emoji-lines.sh"):
            push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), name), f"/run/g7/{name}")
        v.run("chmod 644 /run/g7/emoji-sandbox.sh /run/g7/emoji-lines.sh", check=True)
        # As a unit of the person's manager, the script on its standard input.
        rc_e, o_e = rcrun(f"{mgr} systemd-run --user --pipe --wait --quiet --collect --slice=app.slice "
                          f"--unit=app-com.rougeos.test.Wayland@7e59.service "
                          f"flatpak run --command=bash com.rougeos.test.Wayland -s < /run/g7/emoji-sandbox.sh",
                          timeout=120, lines=3)
        checks["a sandboxed app is given our emoji font for emoji"] = (
            rc_e == 0 and f"emoji=/run/host/fonts/noto-emoji/NotoColorEmoji.ttf|{EMOJI_VERSION}" in o_e)
        ev.append(f"--- the sandbox's emoji font (rc {rc_e})\n{o_e}")
        rc_l, o_l = rcrun(f"{mgr} bash /run/g7/emoji-lines.sh /home/{u}/user/Emoji", timeout=120, lines=3)

        def is_gtk(w):
            return "zenity" in str(w.get("app_id", "")).lower() and w.get("mapped")
        _, ws = wait_windows({"Files": is_files, "GTK": is_gtk}, seconds=60)
        time.sleep(5)
        screendump(qsock, "G7-emoji")
        with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False) as t:
            t.write(G7_SCALE)
        push_file(v, t.name, "/run/g7/scale.py")
        os.unlink(t.name)
        g7_scale_and_back(windows, lambda to: rcrun(f"{mgr} python3 /run/g7/scale.py {to}", timeout=60, lines=1), checks, ev)
        checks["Files and a GTK window stand for the picture of emoji (G7-emoji.png)"] = (
            rc_l == 0 and any(is_files(w) for w in ws) and any(is_gtk(w) for w in ws))
        ev.append(f"--- Files and GTK with the two lines (rc {rc_l}) {o_l}; windows: {json.dumps(ws)[:2000]}")
        # Files and the tests' app stand over the GTK window: a second picture once Files' window is
        # closed and the tests' app is ended.
        qmp_input([[{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": k}}}]
                   for k, down in (("meta_l", True), ("w", True), ("w", False), ("meta_l", False))])
        end = time.time() + 20
        while time.time() < end and any(is_files(w) for w in windows()):
            time.sleep(1)
        rc_k, o_k = rcrun(f"{mgr} flatpak kill com.rougeos.test.Wayland", timeout=60, lines=3)
        end = time.time() + 20
        while time.time() < end and any(is_test_app(w) for w in windows()):
            time.sleep(1)
        time.sleep(3)
        screendump(qsock, "G7-emoji-gtk")
        ok_g, ws, error = windows_checked()
        checks["the GTK window stands alone for its picture (G7-emoji-gtk.png)"] = (
            ok_g and [is_gtk(w) for w in ws if w.get("mapped")] == [True])
        ev.append(f"--- the tests' app ended (rc {rc_k}) {o_k}; windows for the GTK picture: {json.dumps(ws)[:2000]} {error}")

        # The way a crash is read, proven in every full run (T1888), last so that no
        # check needs Files after it: its unit started if it is not running, ended
        # with SIGABRT, its core written. The report is of the whole boot, so of
        # both sign-ins.
        t = time.time()
        _, o = v.run(f"{mgr} systemctl --user start {files_unit}; p=$({mgr} systemctl --user show -P MainPID {files_unit}); "
                     f"echo pid=$p; [ \"${{p:-0}}\" != 0 ] && kill -ABRT $p; sleep 2; {CORES_WRITTEN}", timeout=120)
        aborted = vmtest.Facts(o).get("pid")
        asked_to_crash.add(aborted)
        ev.append(f"--- Files ({aborted}) ended with SIGABRT, its core written: {round(time.time() - t, 1)} s")
        report = crashes(v, cores, asked_to_crash, checks)
        ev.append(f"--- programs of a person's that crashed:\n{report}")
        its = next((p for p in report.split("=== ") if p.startswith(f"process {aborted} ")), "")
        checks["a crash made on purpose leaves its stack, through node and our module, and its core"] = (
            "(node + 0x" in its and "(kit_node_host.node + 0x" in its
            and os.path.exists(os.path.join(A.out, "cores", f"core-{aborted}.zst")))
        # G8 (T2062): the account filled to its last byte, last of all so that
        # no other check runs on a full account.
        g8_folders(v, u, checks8, ev8, modes=("full",))
        v.poweroff()
    except Exception:  # noqa: BLE001
        ev.append(traceback.format_exc())
        checks["harness"] = False
        with contextlib.suppress(Exception):
            ev.append(f"--- programs of a person's that crashed:\n{crashes(v, cores, asked_to_crash, checks)}")
        with contextlib.suppress(Exception):
            v.stop()
        checks8["harness"] = False
        ev8.append("--- the harness failed: the traceback is in G7's evidence")
        checks9["harness"] = False
        ev9.append("--- the harness failed: the traceback is in G7's evidence")
        checks10["harness"] = False
        ev10.append("--- the harness failed: the traceback is in G7's evidence")
        checks11["harness"] = False
        ev11.append("--- the harness failed: the traceback is in G7's evidence")
        checks12["harness"] = False
        ev12.append("--- the harness failed: the traceback is in G7's evidence")
        checks14["harness"] = False
        ev14.append("--- the harness failed: the traceback is in G7's evidence")
        checks15["harness"] = False
        ev15.append("--- the harness failed: the traceback is in G7's evidence")
        for i in checks_x:
            checks_x[i]["harness"] = False
            ev_x[i].append("--- the harness failed: the traceback is in G7's evidence")
        checks17["harness"] = False
        ev17.append("--- the harness failed: the traceback is in G7's evidence")
        checks18["harness"] = False
        ev18.append("--- the harness failed: the traceback is in G7's evidence")
        checks19["harness"] = False
        ev19.append("--- the harness failed: the traceback is in G7's evidence")
        checks21["harness"] = False
        ev21.append("--- the harness failed: the traceback is in G7's evidence")
        checks22["harness"] = False
        ev22.append("--- the harness failed: the traceback is in G7's evidence")
    ok = all(checks.values()) and bool(checks)
    record("G7", title, crit, ok, f"checks: {checks}\n" + "\n".join(ev))
    record("G8", title8, crit8, all(checks8.values()) and bool(checks8), f"checks: {checks8}\n" + "\n".join(ev8))
    record("G9", title9, crit9, all(checks9.values()) and bool(checks9), f"checks: {checks9}\n" + "\n".join(ev9))
    record("G10", title10, crit10, all(checks10.values()) and bool(checks10), f"checks: {checks10}\n" + "\n".join(ev10))
    record("G11", title11, crit11, all(checks11.values()) and bool(checks11), f"checks: {checks11}\n" + "\n".join(ev11))
    record("G12", title12, crit12, all(checks12.values()) and bool(checks12), f"checks: {checks12}\n" + "\n".join(ev12))
    record("G13", title13, crit13, all(checks13.values()) and bool(checks13), f"checks: {checks13}\n" + "\n".join(ev13))
    record("G14", title14, crit14, all(checks14.values()) and bool(checks14), f"checks: {checks14}\n" + "\n".join(ev14))
    record("G15", title15, crit15, all(checks15.values()) and bool(checks15), f"checks: {checks15}\n" + "\n".join(ev15))
    for i, (title_x, crit_x) in X11_TESTS.items():
        record(i, title_x, crit_x, all(checks_x[i].values()) and bool(checks_x[i]),
               f"checks: {checks_x[i]}\n" + "\n".join(ev_x[i]))
    record("G17", title17, crit17, all(checks17.values()) and bool(checks17), f"checks: {checks17}\n" + "\n".join(ev17))
    record("G18", title18, crit18, all(checks18.values()) and bool(checks18), f"checks: {checks18}\n" + "\n".join(ev18))
    record("G19", title19, crit19, all(checks19.values()) and bool(checks19), f"checks: {checks19}\n" + "\n".join(ev19))
    record("G21", title21, crit21, all(checks21.values()) and bool(checks21), f"checks: {checks21}\n" + "\n".join(ev21))
    record("G22", title22, crit22, all(checks22.values()) and bool(checks22), f"checks: {checks22}\n" + "\n".join(ev22))
    record("G16", title16, crit16, all(checks16.values()) and bool(checks16), f"checks: {checks16}\n" + "\n".join(ev16))


# --- the development door (task T216, os/docs/dev-image.md) --------------------

DEV_PORT = 2224          # the host's port forwarded to the guest's SSH port
DEV_CRED = "rouge.dev.authorized_keys"


def ssh_keypair(d, name):
    """A throwaway ed25519 key pair in the test's own temporary folder."""
    k = os.path.join(d, name)
    sh("ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", f"rouge-it-{name}", "-f", k)
    return k, open(k + ".pub").read().strip()


def ssh_try(key, cmd, port=DEV_PORT, known=None, extra=(), timeout=40):
    """One SSH command as root through the forwarded port. Returns (rc, output).
    With `known`, the host key must be the one in that file (strict)."""
    opts = ["-p", str(port), "-i", key, "-o", "IdentitiesOnly=yes", "-o", "BatchMode=yes",
            "-o", "ConnectTimeout=10", "-o", "LogLevel=ERROR"]
    if known:
        opts += ["-o", f"UserKnownHostsFile={known}", "-o", "StrictHostKeyChecking=yes"]
    else:
        opts += ["-o", "UserKnownHostsFile=/dev/null", "-o", "StrictHostKeyChecking=no"]
    try:
        r = subprocess.run(["ssh", *opts, *extra, "root@127.0.0.1", cmd], text=True, timeout=timeout,
                           stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        return r.returncode, r.stdout.strip()
    except subprocess.TimeoutExpired:
        return 124, "timed out"


def ssh_wait(v, key, seconds, **kw):
    """Try SSH until it answers, without touching the console. Returns
    (seconds since QEMU started, last output) or (None, last output)."""
    end, out = time.time() + seconds, ""
    while time.time() < end and v.alive():
        rc, out = ssh_try(key, "true", **kw)
        if rc == 0:
            return round(time.time() - v.start_time), out
        time.sleep(3)
    return None, out


def host_key(port=DEV_PORT):
    """The guest's ed25519 host key as ssh-keyscan reads it."""
    r = subprocess.run(["ssh-keyscan", "-p", str(port), "-t", "ed25519", "-T", "10", "127.0.0.1"],
                       text=True, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    return r.stdout.strip()


def smbios_cred(name, value):
    """QEMU arguments that give a system credential through SMBIOS type 11
    (base64, so the value needs no escaping)."""
    import base64
    return ["-smbios", f"type=11,value=io.systemd.credential.binary:{name}="
            + base64.b64encode(value.encode()).decode()]


# What the dev image shows about its test account, asked over SSH.
DEV_USER_CHECK = ("for i in $(seq 120); do s=$(systemctl show -P ActiveState rouge-dev-user.service); "
                  "[ \"$s\" = active ] || [ \"$s\" = failed ] && break; sleep 1; done; "
                  "echo \"unit $(systemctl show -P ActiveState rouge-dev-user.service) $(systemctl show -P Result rouge-dev-user.service)\"; "
                  "echo \"folder $(mountpoint -q /home/dev && echo open || echo closed)\"; "
                  "u=$(id -u dev 2>/dev/null); echo \"uid ${u:-none}\"; "
                  # The manager is "activating" until its own start-up jobs are done, a few
                  # seconds after the unit that signs the account in: wait for it (seen as a
                  # failure of start 1 in base run 50458811150, 13 s after the VM started).
                  "for i in $(seq 60); do m=$(systemctl show -P ActiveState user@${u:-0}.service); "
                  "[ \"$m\" = active ] || [ \"$m\" = failed ] && break; sleep 1; done; echo \"manager-wait $i\"; "
                  "echo \"manager $(systemctl show -P ActiveState user@${u:-0}.service)\"; "
                  "echo \"as-user $(systemd-run -M dev@ --user --wait -P -q sh -c 'id -un; echo $HOME' 2>&1 | tr '\\n' ' ')\"; "
                  "echo \"linger $(ls /var/lib/systemd/linger 2>&1 | tr '\\n' ' ')\"; "
                  "journalctl -b -o cat --no-pager -u rouge-dev-keys.service -u rouge-dev-user.service -u sshd.service 2>&1 | grep -v '^$' | tail -12")


def dev_user_ok(out):
    kv_ = dict(l.split(" ", 1) for l in out.splitlines() if " " in l)
    return (kv_.get("unit") == "active success" and kv_.get("folder") == "open"
            and kv_.get("manager") == "active" and kv_.get("as-user", "").split()[:2] == ["dev", "/home/dev"])


# D2: what the boot does with credentials left on the ESP (recorded). They
# are planted from the running dev image, as anything that once ran on the
# machine with the TPM could: one sealed to the TPM with no PCR policy
# (tmpfiles.extra: a file in /run), one with systemd's null key (login.motd)
# and one in plain text under a name a stock unit imports (vconsole.keymap).
D2_PLANT = (
    "set -e; esp=$(bootctl --print-esp-path); mkdir -p \"$esp/loader/credentials\"; c=\"$esp/loader/credentials\"; "
    "printf 'f /run/rouge-it-esp-cred-tpm2 0644 root root - planted\\n' | "
    "systemd-creds encrypt --with-key=tpm2 --tpm2-pcrs= --name=tmpfiles.extra - \"$c/tmpfiles.extra.cred\" 2>&1; "
    "printf 'rouge-it null key\\n' | systemd-creds encrypt --with-key=null --name=login.motd - \"$c/login.motd.cred\" 2>&1; "
    "printf 'de\\n' > \"$c/vconsole.keymap.cred\"; ls -l \"$c\"")
D2_READ = (
    "echo \"tpm2-sealed tmpfiles.extra applied: $(test -e /run/rouge-it-esp-cred-tpm2 && echo yes || echo no)\"; "
    "echo \"null-key login.motd applied: $(test -e /etc/motd.d/50-provision.conf && echo yes || echo no)\"; "
    "echo \"plain vconsole.keymap: vconsole-setup $(systemctl show -P ActiveState systemd-vconsole-setup.service) "
    "$(systemctl show -P Result systemd-vconsole-setup.service)\"; "
    "echo \"tmpfiles-setup: $(systemctl show -P ActiveState systemd-tmpfiles-setup.service) $(systemctl show -P Result systemd-tmpfiles-setup.service)\"; "
    "ls -l /run/credentials/@encrypted 2>&1; "
    "journalctl -b -o cat --no-pager -u systemd-tmpfiles-setup.service -u systemd-vconsole-setup.service 2>&1 | grep -iE 'credential|decrypt|null' | head -10; "
    "tpm2_pcrread sha256:12 2>&1 | tail -1")


def t_dev():
    """D1 (and D2): the TEST/dev image reached over SSH from its first
    start with a key written on the ESP when the disk was made, no step in
    between; password logins refused; the test account dev signed in with
    its user manager; after a stop and a new start with a second key given
    through SMBIOS, the same host key, both keys, the account signed in
    again. D2 records what the boot does with credentials planted on the
    ESP (sealed to the TPM, null key, plain text)."""
    crit = ("Start 1 (key A in loader/credentials/rouge.dev.authorized_keys.cred on the ESP, written before the first "
            "start, nothing typed on the console): SSH as root with key A answers within 240 s of QEMU's start; a "
            "password login is refused; rouge-dev-user.service is active, /home/dev is open, dev's user manager is "
            "active and `systemd-run -M dev@ --user` runs as dev in /home/dev. Start 2 (QEMU stopped and started "
            "again on the same disk, firmware variables and TPM, key B given as systemd's ssh.authorized_keys.root "
            "through SMBIOS): SSH with key A and with key B, each with the host key recorded at start 1 checked "
            "strictly; the account signed in again")
    d = overlay("D1")
    tmp = tempfile.mkdtemp(prefix="rouge-it-dev-", dir=A.work)
    ev, ok = [], True
    try:
        ka, pa = ssh_keypair(tmp, "a")
        kb, pb = ssh_keypair(tmp, "b")
        with os_root(d) as (_top, _osroot, esp):
            c = os.path.join(esp, "loader", "credentials")
            os.makedirs(c, exist_ok=True)
            with open(os.path.join(c, DEV_CRED + ".cred"), "w") as f:
                f.write(f"# the test's key A\n{pa}\n")
        known = os.path.join(tmp, "known_hosts")
        v = vm(d, "D1", netdev_opts=f",hostfwd=tcp:127.0.0.1:{DEV_PORT}-:22")
        with v:
            secs, out = ssh_wait(v, ka, 240)
            ok &= secs is not None
            ev.append(f"-- start 1: SSH with key A (ESP) answered {secs} s after QEMU started; nothing typed" if secs
                      else f"-- start 1: SSH with key A did not answer in 240 s: {out}\n{tail(v)}")
            hk1 = host_key()
            with open(known, "w") as f:
                f.write(hk1 + "\n")
            ev.append(f"host key: {hk1.split(' ', 1)[-1][:90]}")
            rc, pw = ssh_try(ka, "true", extra=("-o", "PreferredAuthentications=password,keyboard-interactive",
                                                "-o", "PubkeyAuthentication=no"))
            # The server lists the methods it would take, whatever the client
            # may try (BatchMode keeps it from asking for a password).
            methods = re.search(r"Permission denied \(([^)]*)\)", pw)
            pw_refused = rc != 0 and methods is not None and methods.group(1) == "publickey"
            ok &= pw_refused
            ev.append(f"password login: rc {rc}, {pw!r} ({'refused' if pw_refused else 'NOT REFUSED'})")
            rc, u1 = ssh_try(ka, DEV_USER_CHECK, known=known, timeout=200)
            u1_ok = rc == 0 and dev_user_ok(u1)
            ok &= u1_ok
            ev.append(f"-- start 1: test account ({'ok' if u1_ok else 'NOT OK'})\n{u1}")
            ev.append(f"console lines of rouge-dev:\n{grep(v, r'rouge-dev: ', 10)}")
            rc, plant = ssh_try(ka, D2_PLANT, known=known)
            ev.append(f"-- D2 planted on the ESP (rc {rc}):\n{plant}")
            person_times.order(v, "off")
            ssh_try(ka, "systemctl poweroff", known=known, timeout=15)
            for _ in range(120):
                if not v.alive():
                    break
                time.sleep(1)
        # Start 2: a new QEMU on the same disk, variables and TPM.
        v.extra_args = smbios_cred("ssh.authorized_keys.root", pb + "\n")
        with v:
            secs, out = ssh_wait(v, kb, 240, known=known)
            ok &= secs is not None
            ev.append(f"-- start 2: SSH with key B (SMBIOS, systemd's own credential), host key checked strictly: "
                      + (f"answered after {secs} s" if secs else f"NO ANSWER: {out}\n{tail(v)}"))
            rc, out = ssh_try(ka, "true", known=known)
            ok &= rc == 0
            ev.append(f"key A (ESP) at start 2, host key checked strictly: rc {rc} {out}")
            hk2 = host_key()
            same = bool(hk1) and hk1 == hk2
            ok &= same
            ev.append(f"host key the same as at start 1: {same}")
            rc, u2 = ssh_try(kb, DEV_USER_CHECK, known=known, timeout=200)
            u2_ok = rc == 0 and dev_user_ok(u2)
            ok &= u2_ok
            ev.append(f"-- start 2: test account ({'ok' if u2_ok else 'NOT OK'})\n{u2}")
            rc, d2 = ssh_try(kb, D2_READ, known=known)
            person_times.order(v, "off")
            ssh_try(kb, "systemctl poweroff", known=known, timeout=15)
            for _ in range(120):
                if not v.alive():
                    break
                time.sleep(1)
        record("D1", "Dev image: SSH from the first start with a key given when the disk was made; host key kept; "
               "the test account signed in", crit, ok, "\n".join(ev))
        record("D2", "TEST/dev image (imports credentials, for its door): which credentials left on the ESP the boot "
               "applies (recorded; the product imports none: PC)",
               "Recorded: a credential sealed to the machine's TPM with no PCR policy (tmpfiles.extra), one with the "
               "null key (login.motd) and one in plain text under a stock name (vconsole.keymap), planted from the "
               "running system at start 1, as read at start 2", "recorded", d2)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


# What a start of the dev image with no TPM shows about the machine ID and
# the waits (D3). The wait of each unit is read from the journal: from its
# "Starting" line to its first "Finished" or "Failed" line.
NO_TPM_CHECK = (
    "for i in $(seq 90); do s=$(systemctl show -P ActiveState rouge-machine-area.service); "
    "[ \"$s\" = active ] || [ \"$s\" = failed ] && break; sleep 1; done; "
    "echo \"tpm $(ls /dev/tpmrm* 2>/dev/null | tr '\\n' ' ')\"; "
    "echo \"id $(cat /etc/machine-id)\"; "
    "echo \"kept $(head -c 64 /var/lib/rouge/machine/machine-id 2>/dev/null | head -1)\"; "
    "echo \"kept-stat $(stat -c '%a %u %F %s' /var/lib/rouge/machine/machine-id 2>&1)\"; "
    "echo \"source $(cat /run/rouge/machine-id-source 2>&1)\"; "
    "echo \"keep $(systemctl show -P ActiveState rouge-machine-id-keep.service) $(systemctl show -P Result rouge-machine-id-keep.service)\"; "
    "echo \"journals $(ls /var/log/journal 2>/dev/null | grep -c -E '^[0-9a-f]{32}$')\"; "
    "echo \"area $(systemctl show -P ActiveState rouge-machine-area.service) $(mountpoint -q /var/lib/rouge/area && echo open || echo closed)\"; "
    # The dev user's unit waits for the area; when the area has failed it
    # never leaves inactive, so it is not waited for then.
    "for i in $(seq 60); do s=$(systemctl show -P ActiveState rouge-dev-user.service); "
    "[ \"$s\" = active ] || [ \"$s\" = failed ] && break; "
    "[ \"$(systemctl show -P ActiveState rouge-machine-area.service)\" = failed ] && break; sleep 1; done; "
    "echo \"devuser $(systemctl show -P ActiveState rouge-dev-user.service) $(systemctl show -P Result rouge-dev-user.service)\"; "
    "echo \"account $(journalctl -b -o cat --no-pager -u rouge-dev-user.service | grep -oE 'test account dev (made|signed in)' | tr '\\n' ',')\"; "
    "echo \"keeper $(journalctl -b -o cat --no-pager -u rouge-machine-area.service | sed -n 's/^rouge-machine-area: keeper: \\([a-z0-9-]*\\)$/\\1/p' | head -1)\"; "
    "echo \"warning $(journalctl -b -p crit -o cat --no-pager -u rouge-machine-area.service | grep -c 'NOT protected against anyone holding this disk')\"; "
    "echo \"maker $(cat /var/lib/rouge/machine/machine.area.keeper 2>&1)\"; "
    "echo \"made-by $(journalctl -b -o cat --no-pager -u rouge-machine-area.service | grep -o 'made by [a-z0-9-]*; [a-z0-9-]* answers now' | head -1)\"; "
    "for u in rouge-machine-id rouge-machine-area rouge-machine-id-keep; do echo \"== $u\"; "
    "journalctl -b -o short-monotonic --no-pager -u $u.service 2>&1 | grep -v '^-- ' | tail -24; done")


def unit_wait(out, unit):
    """Seconds from a unit's "Starting" journal line to its first "Finished"
    or "Failed" line, in NO_TPM_CHECK's output; None if not found."""
    t0 = None
    sec = out.split(f"== {unit}\n", 1)[-1].split("\n== ", 1)[0] if f"== {unit}\n" in out else ""
    for line in sec.splitlines():
        m = re.match(r"\[\s*([0-9.]+)\]", line)
        if not m:
            continue
        if t0 is None and "Starting " in line:
            t0 = float(m.group(1))
        elif t0 is not None and re.search(r"Finished |Failed to start |Failed with result", line):
            return round(float(m.group(1)) - t0, 2)
    return None


def no_tpm_waits_ok(r):
    """D3: nothing waited for a TPM at this start. Before T260 the machine
    ID's step waited 5 s for one and the area's 10 s, so each limit sits
    under the wait it rules out: 4 s for the machine ID's step, 8 s for the
    area's unit. A tighter limit judged the runner, not the image: the
    area's unit makes the area at a disk's first start (2.6 s, base run
    50729738121), and a later start that waited for nothing took 2.02 and
    2.12 s on a loaded runner (base run 50761201774) against 0.5 to 1 s
    otherwise. Both failed a limit of 2 s."""
    wid, war = r.get("wait-id"), r.get("wait-area")
    return wid is not None and war is not None and wid < 4 and war < 8


def t_no_tpm():
    """D3: the dev image on a machine with no TPM at all (as under Apple's
    Virtualization framework, or a PC without one; task T260). The machine
    ID is made once and kept on @machine, the same at every start of the
    disk and different on another disk; nothing waits for a TPM that the
    firmware says is not there; a kept ID that is not valid is refused with
    a message and left as it is, not replaced. With the stand-in keeper
    `none` (stage 3), the machine area opens there too: the test account is
    made at the first start and signed in again at the next, the SSH host
    key kept in the area is the same, and the area says loudly that it is
    not protected. The same disk later started with a TPM: tpm2 is the
    keeper, and the area made by none does not open, with a message that
    names both."""
    title = ("Dev image with no TPM at all: a stable machine ID kept on @machine, no wait for a TPM; the machine "
             "area, the test account and the SSH host key kept through the stand-in keeper")
    crit = ("Disk X, two starts with no TPM device: SSH with key A (ESP) answers within 300 s; /etc/machine-id is "
            "the same at both starts and equals /var/lib/rouge/machine/machine-id (mode 600, owner root, a regular "
            "file of 33 bytes); rouge-machine-id-keep.service succeeded; rouge-machine-id (initrd) takes under "
            "4 s from start to end and rouge-machine-area under 8 s (each limit under the wait for a TPM that "
            "it rules out, 5 s and 10 s); the journal's machine folders on @machine "
            "do not grow from start 1 to start 2. Disk Y (another copy of the same image), start 1 with no TPM: "
            "another machine ID. Disk Y, start 2, after its kept ID was overwritten with text that is not an ID: "
            "the machine still starts (SSH answers), rouge-machine-id-keep.service has failed, the file is left "
            "as it was, and the ID of that start is not kept; disk Y's SSH host key at start 1 is not disk X's. The "
            "check run over SSH exits 0 at every start. Disk X, both starts (stand-in keeper, T260 stage 3): "
            "the machine area is open with keeper none, the critical line 'NOT protected against anyone holding "
            "this disk' is in the journal (counted: at least 1), rouge-dev-user.service succeeded, the test account dev was made at start "
            "1 and only signed in at start 2, the area's maker file says none, and the SSH host key read with "
            "ssh-keyscan is the same at both starts. Disk X, start 3, with a TPM: the keeper is tpm2, the machine "
            "area stays closed, and its message is 'made by none; tpm2 answers now'")
    tmp = tempfile.mkdtemp(prefix="rouge-it-notpm-", dir=A.work)
    ev, ok = [], True

    def start(v, label):
        nonlocal ok
        with v:
            secs, out = ssh_wait(v, ka, 300)
            if not secs:
                ok = False
                ev.append(f"-- {label}: SSH did not answer in 300 s: {out}\n{tail(v)}")
                return {}
            rc, st = ssh_try(ka, NO_TPM_CHECK, timeout=150)
            if rc != 0:
                ok = False
                ev.append(f"-- {label}: the check over SSH exited {rc}")
            hk = host_key()
            person_times.order(v, "off")
            ssh_try(ka, "systemctl poweroff", timeout=15)
            for _ in range(120):
                if not v.alive():
                    break
                time.sleep(1)
        kv_ = dict(l.split(" ", 1) for l in st.splitlines() if " " in l and not l.startswith(("==", "[")))
        kv_["hostkey"] = hk.split(" ", 1)[-1]
        kv_["wait-id"] = unit_wait(st, "rouge-machine-id")
        kv_["wait-area"] = unit_wait(st, "rouge-machine-area")
        ev.append(f"-- {label}: SSH after {secs} s\n{st}\nhost key: {kv_['hostkey'][:90]}\n"
                  f"waits: machine ID {kv_['wait-id']} s, area {kv_['wait-area']} s")
        return kv_

    try:
        ka, pa = ssh_keypair(tmp, "a")
        disks = []
        for name in ("D3", "D3b"):
            d = overlay(name)
            with os_root(d) as (_top, _osroot, esp):
                c = os.path.join(esp, "loader", "credentials")
                os.makedirs(c, exist_ok=True)
                with open(os.path.join(c, DEV_CRED + ".cred"), "w") as f:
                    f.write(f"# the test's key A\n{pa}\n")
            disks.append(d)
        vx = vm(disks[0], "D3", netdev_opts=f",hostfwd=tcp:127.0.0.1:{DEV_PORT}-:22")
        vx.tpm_dir = None
        x1 = start(vx, "disk X, start 1")
        x2 = start(vx, "disk X, start 2")
        good_id = re.compile(r"^[0-9a-f]{32}$")
        same = bool(good_id.match(x1.get("id", ""))) and x1.get("id") == x2.get("id")
        kept = x2.get("kept") == x2.get("id") and x2.get("kept-stat", "").startswith("600 0 regular file 33")
        keep_ok = x1.get("keep") == "active success" and x2.get("keep") == "active success"
        waits = no_tpm_waits_ok(x1) and no_tpm_waits_ok(x2)
        journals = x1.get("journals") is not None and x1.get("journals") == x2.get("journals")
        ev.append(f"disk X: same ID at both starts {same}; kept on @machine as root-only file {kept}; keep unit "
                  f"succeeded {keep_ok}; no wait {waits}; journal folders {x1.get('journals')} then {x2.get('journals')}")
        ok &= same and kept and keep_ok and waits and journals
        # The stand-in keeper (stage 3): the area, the account, the host key.
        area_ok = all(r.get("area") == "active open" and r.get("keeper") == "none"
                      and r.get("warning", "").isdigit() and int(r["warning"]) >= 1
                      and r.get("devuser") == "active success" and r.get("maker") == "none" for r in (x1, x2))
        account = (x1.get("account", "").startswith("test account dev made")
                   and x2.get("account") == "test account dev signed in,")
        hostkey = bool(x1.get("hostkey")) and x1.get("hostkey") == x2.get("hostkey")
        ev.append(f"disk X, keeper none: area open with the warning at both starts {area_ok}; account made then "
                  f"signed in again {account}; the same SSH host key {hostkey}")
        ok &= area_ok and account and hostkey
        vy = vm(disks[1], "D3b", netdev_opts=f",hostfwd=tcp:127.0.0.1:{DEV_PORT}-:22")
        vy.tpm_dir = None
        y1 = start(vy, "disk Y, start 1")
        other = bool(good_id.match(y1.get("id", ""))) and y1.get("id") != x1.get("id") and y1.get("kept") == y1.get("id")
        # Each disk's host key is its own (made in its own area).
        other_key = bool(y1.get("hostkey")) and y1.get("hostkey") != x1.get("hostkey")
        ev.append(f"disk Y: another ID, kept {other}; another SSH host key {other_key}")
        ok &= other and other_key
        bad = "not a machine ID\n"
        with os_root(disks[1]) as (top, _osroot, _esp):
            kf = os.path.join(top, "@machine", "machine-id")
            if os.path.exists(kf):
                with open(kf, "w") as f:
                    f.write(bad)
            ev.append(f"disk Y: {kf} overwritten with {bad!r}: {os.path.exists(kf)}")
        # Disk X once more, now with a TPM: the machine chooses tpm2, and the
        # area made by none does not open; the message names both.
        vt = vm(disks[0], "D3c", netdev_opts=f",hostfwd=tcp:127.0.0.1:{DEV_PORT}-:22")
        x3 = start(vt, "disk X, start 3, with a TPM")
        named = (x3.get("keeper") == "tpm2" and x3.get("area", "").endswith("closed")
                 and x3.get("made-by") == "made by none; tpm2 answers now")
        ev.append(f"disk X with a TPM: keeper tpm2, area closed, the message names both {named}")
        ok &= named
        y2 = start(vy, "disk Y, start 2 (kept ID not valid)")
        refused = (bool(y2) and y2.get("keep", "").startswith("failed") and y2.get("kept") == bad.strip()
                   and y2.get("id") != y1.get("id"))
        ev.append(f"disk Y, start 2: started, keep unit failed, file left as it was, ID not kept: {refused}")
        ok &= refused
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    record("D3", title, crit, ok, "\n".join(ev))


# --- the machine's secret through machine-secret (task T260) ----------------

# The machine area's key slots, as "1:" or "0:1:".
AREA_SLOTS = ("cryptsetup luksDump /var/lib/rouge/machine/machine.area | sed -n '/^Keyslots:/,/^Tokens:/p' "
              "| grep -E '^  [0-9]+: ' | awk '{printf \"%s\", $1}'; echo")


def t_machine_secret():
    """MS1: the machine area through machine-secret on a machine with a TPM
    (os/tests/machine-secret-guest.sh): a fresh area has the new key alone
    (slot 1); an area made the way the code before machine-secret made it
    (slot 0, state A) is migrated to slots 0 and 1 and the old key still
    opens it; B is left as it is; a slot 1 the keeper's key does not open
    is replaced, slot 0 kept. Each with the real unit."""
    crit = ("On a fresh TEST disk with a TPM: machine-secret probe says tpm2, describe exits 0 and names tpm2; the "
            "area made at the first start has key slot 1 only. Every set-up step below checked, and the slots before "
            "each case compared exactly. State A (slot 0 only, its key made as the code before T260 made it: "
            "tpm2_hmac --hex to a file, given whole): the unit opens it, adds the new key to slot 1 and keeps slot 0; "
            "the old key file still opens slot 0, the new key opens slot 1, a marker in the area is still there. "
            "While the unit runs, a sample of every process's command line and environment taken from /proc in a "
            "loop holds neither key, and neither key is in the journal. State B: opened, left as it is. Slot 1 "
            "holding a key that is not the keeper's: replaced, authorised by the old key; both keys open after. A "
            "mapping left open by a failed start is closed by the next start, which opens the area; a second start of "
            "an open area exits 0. The maker's name (machine.area.keeper) says tpm2; none, listed after tpm2 on the "
            "TEST image, is never reached (its state folder is never made); 'none' planted as the maker's name "
            "changes nothing: tpm2 is the keeper and the area opens")
    d = overlay("MS1")
    with vm(d, "MS1") as v:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "machine-secret-guest.sh"), "/run/ms1.sh")
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "area-holders.py"), "/run/area-holders.py")
        _, out = v.run("bash /run/ms1.sh 2>&1", timeout=600)
        v.poweroff()
    got = dict(re.findall(r"^result (\S+) (yes|no)", out, re.M))
    want = ["probe-tpm2", "describe", "fresh-slot1-only", "previous-image-still-opens", "migrated-from-A",
            "no-key-seen", "resting-B", "wrong-slot1-replaced", "stale-mapping-closed", "second-start-ok",
            "maker-recorded", "none-never-reached", "maker-chooses-nothing"]
    ok = all(got.get(k) == "yes" for k in want) and "setup" not in got
    record("MS1", "The machine area through machine-secret; the migration of an area made before it",
           crit, ok, f"results: {got}\n{out}")


def t_clock_stop():
    """CK1: the clock service ends at once although its name lookup gets no
    answer (os/tests/clock-stop-guest.sh, task T1193)."""
    crit = ("With resolved stopped and a socket that never answers at its DNS address: a lookup by getent takes at "
            "least 4 s (the trap is real), and systemd-timesyncd, running and looking its servers up, stops in under 1 s")
    d = overlay("CK1")
    with vm(d, "CK1") as v:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "clock-stop-guest.sh"), "/run/ck1.sh")
        _, out = v.run("bash /run/ck1.sh 2>&1", timeout=300)
        v.poweroff()
    got = dict(re.findall(r"^(control|state|stop) (\w+)", out.replace("\r", ""), re.M))
    ok = got.get("state") == "active" and int(got.get("control", 0)) >= 4000 and int(got.get("stop", 10**9)) < 1000
    record("CK1", "The clock service stops at once when its name lookup gets no answer", crit, ok, f"results: {got}\n{out}")


def t_keeper_hook():
    """MS2: the hook through which a hardware variant brings its keeper of
    the machine's secret (T260 stage 4), proven with a test keeper put at
    run time where a variant's element would install it, in /usr (bind
    mounts from /run, gone at the next start): no image carries it, and
    nothing on the disk turns it on (os/tests/keeper-hook-guest.sh)."""
    crit = ("On a TEST disk with a TPM whose area tpm2 made (a marker written inside it): with a keeper at "
            "/usr/libexec/rouge/variants/hooktest/machine-secret and its one-line conf, machine-secret probe names "
            "hooktest (the variant's keeper first, before tpm2); the area made by tpm2 stays closed and the unit says "
            "'made by tpm2; hooktest answers now'; with that area moved aside, a new one is made with hooktest (its "
            "maker file says hooktest, describe is logged, its key file is in keeper/hooktest/), and the account "
            "service's main process, started at the same moment, starts only after the area's start finished, though "
            "the keeper takes 2 s to answer; a second start opens that area with a marker written in it; a keeper "
            "that answers its probe and then gives no key stops the start with that reason, the key slots the same "
            "before and after and no 'does not open'; a keeper whose describe fails stops the start; with the "
            "variant's keeper here but broken (probe exit 2) and a TPM present, the start stops, says why, and tpm2 "
            "is not asked; with the hook removed and the old area back, tpm2 is the keeper, it opens with its marker, "
            "and its missing maker's name is recorded as tpm2 without writing through a link planted at the "
            "temporary name (the link's target unchanged)")
    d = overlay("MS2")
    with vm(d, "MS2") as v:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "keeper-hook-guest.sh"), "/run/ms2.sh")
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "area-holders.py"), "/run/area-holders.py")
        _, out = v.run("bash /run/ms2.sh 2>&1", timeout=600)
        v.poweroff()
    got = dict(re.findall(r"^result (\S+) (yes|no)", out, re.M))
    want = ["variant-keeper-first", "other-makers-area-named", "made-with-variant-keeper", "order-holds",
            "variant-area-reopens", "no-key-stops-unchanged", "describe-failure-stops",
            "broken-variant-keeper-stops", "back-to-tpm2", "maker-link-not-followed"]
    ok = all(got.get(k) == "yes" for k in want) and "setup" not in got
    record("MS2", "A hardware variant's keeper through the hook: first, its own area, the order of the units",
           crit, ok, f"results: {got}\n{out}")


def t_leave():
    """LV1: a restart asked of the login service while a person is signed in
    and working closes that person's folder in time, with everything written
    up to the end (task T878, os/tests/leave-guest.sh)."""
    guest = os.path.join(os.path.dirname(os.path.abspath(__file__)), "leave-guest.sh")
    d = overlay("LV1")
    with vm(d, "LV1") as v:
        v.login(300)
        push_file(v, guest, "/run/lv1.sh")
        _, before = v.run("bash /run/lv1.sh before 2>&1", timeout=300)
        mark, t0 = v.mark(), time.time()
        v.send("\nbash /run/lv1.sh restart\n")
        up = relogin(v, mark, timeout=600)
        took = time.time() - t0
        after = f"no login after the restart\n{tail(v)}"
        if up:
            push_file(v, guest, "/run/lv1.sh")
            _, after = v.run("bash /run/lv1.sh after 2>&1", timeout=300)
            v.poweroff()
    b, a = esp_fields(before), esp_fields(after)

    def num(s):
        try:
            return float(s)
        except (TypeError, ValueError):
            return None
    asked, last, stopped = num(a.get("asked")), num((a.get("stubborn") or "").split(" ")[-1]), num(a.get("stopped"))
    # The image's limits: 5 s for a program of the person's, 30 s for all of
    # them (os/files/presets/50-rouge-user-stop.conf and its neighbours).
    told = num(a.get("told"))
    wrote_on = (last - told) / 1000 if told and last else None
    closed_in = stopped - asked / 1000 if asked and stopped else None
    ok = (b.get("signin") == "0" and b.get("session") == "1" and b.get("programs") == "active active" and up
          and a.get("signin") == "0" and wrote_on is not None and 4 <= wrote_on <= 8
          and (a.get("stubborn-lines") or "x").split(" ")[-1] == "0" and a.get("saved") == "whole" and a.get("big") == "whole"
          and '"signed_out":["lv1"]' in (a.get("closed") or "") and '"data_may_be_lost":false' in (a.get("closed") or "")
          and a.get("timeouts") == "0" and closed_in is not None and closed_in <= 20)
    record("LV1", "A restart while a person is signed in closes their folder in time, with a program that ignores the order to end",
           "A person is signed in, with a program that ignores SIGTERM and writes a line every 50 ms, one that takes 3 s to "
           "save when it is told to end, and 150 MB just written. The login service is asked for a restart over its Varlink "
           "socket. The first program is ended by force 4 to 8 s after it is told to end (the image's limit is 5 s), and the "
           "account service closes the folder within 20 s of the request, says that nothing may be lost, and "
           "does not reach its own stop limit. At the next start its lines are there without a gap up to its end, "
           "and the saved file and the 150 MB are whole", ok,
           f"wrote on for {wrote_on} s after it was told to end; folder closed {closed_in} s after it; login again after {took:.0f} s\n"
           f"before:\n{before}\nafter:\n{after}")


def t_leave_service():
    """LV2: the service rouge-leave on the image, called by the programs of
    two people at one screen (task T878, os/tests/leave-service-guest.sh)."""
    guest = os.path.join(os.path.dirname(os.path.abspath(__file__)), "leave-service-guest.sh")
    d = overlay("LV2")
    with vm(d, "LV2") as v:
        v.login(300)
        push_file(v, guest, "/run/lv2.sh")
        _, calls = v.run("bash /run/lv2.sh calls 2>&1", timeout=600)
        mark = v.mark()
        v.send("\nbash /run/lv2.sh restart\n")
        up = relogin(v, mark, timeout=600)
        after = f"no login after the restart\n{tail(v)}"
        if up:
            push_file(v, guest, "/run/lv2.sh")
            _, after = v.run("bash /run/lv2.sh after 2>&1", timeout=120)
            v.poweroff()
    c, a = esp_fields(calls), esp_fields(after)
    no = r"[01]\.\d NotAllowed {}(; .*)?"
    bob = re.escape('AdministratorNeeded {"people":["bob"],"more":0}')
    firmware = re.escape('Held {"lines":[{"who":"firmware","why":"Being written"}]}')
    others, held = r"[01]\.\d " + bob, r"[01]\.\d " + firmware
    # What each line has to be, whole. The seconds are the design's: at once,
    # within a second of the login service taking it back (5 s), 45 s.
    want = {
        "signin-ann": "0", "signin-bob": "0", "sessions": "ann bob",
        "root": no, "service": no, "behind": no, "behind-signout": no, "sandbox": no,
        "others": others, "others-off": others, "others-past": r"[01]\.\d BadRequest {}",
        "both-stay": "ann bob open open b false", "held": held, "bob-out": "0 closed",
        "crashed": "0 1 active " + others, "bob-left": r"0 after \d{1,4} ms",
        "refused": r'[01]\.\d Failed {"reason":"refused"}',
        "taken-back": r'0\.\d begun; [456]\.\d Failed {"reason":"takenBack"}',
        "unit-by-ann": "[1-9][0-9]*", "unit-stop": "[1-9][0-9]*", "unit-other": "[1-9][0-9]*",
        "signout-fails": r'0\.\d begun; [0-4]\.\d Failed {"reason":"signOutFailed"}',
        "silent": "4 open", "silent-fifth": no, "silent-ann": others, "signout-fails-on": "6",
        "unit-made-up": r".*rouge-leave-signout@x\.service was already loaded or has a fragment file\.", "signout-starts": "7",
        "signout-frozen": r'2[56]\.\d Failed {"reason":"refused"}', "restart-frozen": r'1[01]\.\d Failed {"reason":"notYet"}',
        "frozen-later": "open b false",
        "signout-hangs": r'0\.\d begun; 4[56]\.\d Failed {"reason":"notYet"}',
        "signout-later": "closed", "signin-again": "0", "signin-during": r"0 \d+ ms", "signout-finished": "2", "failed-stays": "failed", "failed-gone": "inactive", "gone": "0", "last-word": r"rouge-leave: uid \d+: SignOut", "big": "whole",
        "service-is": "active 0 .*",
        # Prepared first: the same answers, and what comes after "ready".
        "prepare-others": others, "prepare-behind": no, "prepare-held": held,
        "ready-front": r"[01]\.\d ready; [0-4]\.\d closed", "ready-held": r"[01]\.\d ready; \d+\.\d " + firmware,
        "ready-second": r"[01]\.\d ready; \d+\.\d " + bob, "ready-alone": r"[01]\.\d ready; [89]\.\d closed, open b false",
        "ready-restart": r'[01]\.\d ready; [0-2]\.\d begun; [4-7]\.\d Failed {"reason":"takenBack"}',
    }
    wrong = [f"{k}: {c.get(k)!r}, not {w}" for k, w in want.items() if not re.fullmatch(w, c.get(k) or "")]
    closed = a.get("closed") or ""
    try:
        first, last = int(a.get("leave-stopped-ms") or -1), int(a.get("folder-closed-ms") or -1)
    except ValueError:
        first = last = -1
    # Taken three times before that start, each past Ann's own line: the two
    # taken back, and the last. None of those asked while Bob was signed in,
    # and none that was only prepared.
    good = (up and a.get("taken") == "3" and '"signed_out":["ann"]' in closed
            and '"data_may_be_lost":false' in closed and 0 < first <= 3000 and 0 < last <= 20000)
    record("LV2", "One call to sign out or restart, for the person at the screen alone, says when it did not work",
           "Ann is at the screen, Bob signed in behind her, each with a line that keeps the computer from stopping. "
           "rouge-leave answers NotAllowed to root, a system service, Bob (and while four "
           "connections of his that say nothing are open, to a fifth of his, and serves Ann), and to a sandboxed app of Ann's, by whichever sign. To Ann it says that a restart and a shutdown take an administrator, with Bob's name and nothing "
           "of his line; a parameter does not go past that, and 7 s later both are signed in still. The same "
           "once Bob's desktop has crashed and only his service manager runs; once he is signed out nothing of his counts. It names a line of the "
           "system's. Once Bob has signed out, Ann's own line holds nothing: it says at once that a masked restart is refused, within 7 s that the "
           "login service took one back, within 5 s that the sign-out's unit failed (and six times more in a row, each one really started), and after 45 s that a "
           "sign-out that takes 50 s has not happened yet (and it does). With an account service that stands still altogether it says "
           "after 25 s that the sign-out was refused, never that it began, and after 10 s that a restart has not happened; neither "
           "happens later. A person may not start that unit, "
           "nor its own user stop it, start another or make one up under its name. A sign-out ends her session and keeps 100 MB just written, and a "
           "sign-in that comes during it waits and succeeds. Asked first whether it may (Prepare), the answers are the same and nothing happens by it; "
           "a restart then sent on that connection goes through, one after a line of the system's or after Bob has signed in from afar does not, "
           "and the connection ends when Bob was in front for a moment and when its time is over. A restart, with nobody else signed in, goes through: it stops rouge-leave "
           "within 3 s and closes her folder within 20 s, with nothing lost", not wrong and good,
           "\n".join(["not as wanted: " + w for w in wrong] or ["every call as wanted"])
           + f"\nafter the restart: rouge-leave stopped {first} ms and her folder closed {last} ms after it\ncalls:\n{calls}\nafter:\n{after}")


def t_ending():
    """LV3: the compositor is told before the first program is ended at a
    sign-out, costs a second at most whatever it does, and is told at a
    restart by the login service (task T1223, os/tests/ending-guest.sh, with
    a stand-in for the compositor's socket, os/tests/ending-standin.py)."""
    here = os.path.dirname(os.path.abspath(__file__))
    d = overlay("LV3")
    with vm(d, "LV3") as v:
        v.login(300)
        push_file(v, os.path.join(here, "ending-guest.sh"), "/run/lv3.sh")
        push_file(v, os.path.join(here, "ending-standin.py"), "/run/lv3-standin.py")
        _, outs = v.run("bash /run/lv3.sh signouts 2>&1", timeout=600)
        mark = v.mark()
        v.send("\nbash /run/lv3.sh reboot\n")
        up = relogin(v, mark, timeout=600)
        after = f"no login after the restart\n{tail(v)}"
        before = v.text()[mark:].replace("\r", "")
        if up:
            push_file(v, os.path.join(here, "ending-guest.sh"), "/run/lv3.sh")
            _, after = v.run("bash /run/lv3.sh after 2>&1", timeout=300)
            v.poweroff()
    # What a slow sign-out left, first in the evidence.
    slow = "".join(f"\n{line}" for line in outs.splitlines() if line.startswith("slow| "))
    outs = "\n".join(line for line in outs.splitlines() if not line.startswith("slow| "))
    seen = {}
    for line in outs.splitlines():
        words = line.split()
        if len(words) > 1 and words[1].startswith("setup="):
            seen[words[0]] = dict(w.partition("=")[::2] for w in words[1:])

    def ms(s):
        return int(s) if (s or "").isdigit() else None

    checks, times = {}, []
    # The stand-ins the compositor's place holds; "gone" is a socket nobody
    # listens on, and the last three are no socket: nothing of ours runs.
    for how in ("answer", "silent", "junk", "flood", "close", "gone", "none", "file", "link"):
        r = seen.get(how, {})
        called, told, took = ms(r.get("called")), ms(r.get("told")), ms(r.get("took"))
        gap = told - called if told is not None and called is not None else None
        ran = r.get("setup") == "ok" and r.get("rc") == "0" and r.get("left") == "0" and r.get("failed") == "0"
        ran = ran and told is not None and took is not None and took <= 5000
        if how in ("none", "file", "link"):
            good = called is None and r.get("unit") == "0"
        elif how == "gone":
            good = called is None and r.get("unit") != "0" and took is not None and took < 1000
        else:
            good = gap is not None and r.get("by") == r.get("uid") and 0 <= gap <= 1800
            # Given up by the call's own limit, and the unit is gone before
            # the first program is told to end.
            if how == "silent":
                over = ms(r.get("over"))
                good = good and gap >= 700 and over is not None and over <= told
            # The whole sign-out of an answered case is under a second, so
            # that a unit that has become slow to start is seen.
            if how == "answer":
                good = good and gap <= 800 and took < 1000
        checks[how] = ran and good
        times.append(f"{how}: sign-out {took} ms, told {gap} ms after the call")
    end = seen.get("end", {})
    checks["the session's end alone"] = (end.get("setup") == "ok" and ms(end.get("told")) is not None
                                        and end.get("called") == "" and end.get("unit") == "0")
    a = esp_fields(after)
    word, told = ms(a.get("word")), ms(a.get("told"))
    checks["a restart: the login service's word first"] = (
        up and a.get("signin") == "0" and word is not None and told is not None and word <= told)
    times.append(f"restart: told {told - word if word and told else None} ms after the login service's word")
    record("LV3", "A person's compositor is told before their first program is ended at a sign-out",
           "A stand-in listens on the compositor's socket (XDG_RUNTIME_DIR/rouge-compositor/session) of a signed-in "
           "person. At a sign-out it is called, by that person's user ID, before a program of theirs gets SIGTERM, and when "
           "it answers the sign-out takes under 1 s; one that never answers costs about a second, the call over before the first SIGTERM; one that answers no Varlink, sends bytes without end or closes at "
           "once costs no more; each sign-out succeeds within its limit of 5 s and leaves nothing of the person's and "
           "no failed unit. A socket nobody listens on costs under 1 s. With no socket, a plain file or a link there, nothing is called. The end of the session "
           "alone calls nothing. At systemctl reboot a program of the person's service manager that holds a delay line "
           "of the login service gets its word before a program of theirs is ended", all(checks.values()),
           "\n".join(times) + f"\nfailed: {[k for k, ok in checks.items() if not ok]}{slow}\n{outs}\nrestart:\n{before}\nafter:\n{after}")


def t_keeper_dump():
    """MS3: a keeper of the machine's secret that crashes while it holds
    what it would answer leaves no core dump when machine-secret started it
    (task T362), against a control: the same keeper started by hand leaves
    one that holds the marker (os/tests/keeper-dump-guest.sh)."""
    crit = ("On the TEST image, a test keeper put at run time where a variant's keeper goes, holding a random marker "
            "read from a root-only file in memory (never an argument or the environment), crashes with SIGSEGV in "
            "derive (a read at address 0). Started by hand with its soft core limit raised to its hard one (the control): systemd-coredump "
            "keeps its dump and the dump holds the marker. Started by `machine-secret key machine-area`, from a shell "
            "whose soft core limit is raised the same way: the key is refused (derive: exit -11, no byte of key out), "
            "the keeper read its own core limit as 0/0, systemd-coredump logged the crash 'without generating a "
            "coredump', coredumpctl has no dump of it, no file appeared under /var/lib/systemd/coredump nor in the "
            "keeper's working folder, and the marker is nowhere in the journal since the crash. The machine area's unit, "
            "which reads the key, has its core limit at 0/0. kernel.print-fatal-signals is 0, and on aarch64 "
            "debug.exception-trace is 0 (the kernels' defaults). The image's core_pattern, the handler's unit and its "
            "configuration are printed as evidence")
    d = overlay("MS3")
    with vm(d, "MS3") as v:
        v.login(300)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "keeper-dump-guest.sh"), "/run/ms3.sh")
        _, out = v.run("bash /run/ms3.sh 2>&1", timeout=600)
        v.poweroff()
    got = dict(re.findall(r"^result (\S+) (yes|no)", out, re.M))
    want = ["control-dump-holds-marker", "refused", "keeper-limit-zero", "no-dump-kept", "handler-saw-the-crash",
            "marker-not-in-journal", "unit-limit-zero", "crash-logging-default"]
    ok = all(got.get(k) == "yes" for k in want) and "setup" not in got
    record("MS3", "A keeper that crashes while it holds its answer leaves no core dump through machine-secret",
           crit, ok, f"results: {got}\n{out}")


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


def t_product_dev_door():
    """PD: the product image refuses the development door. Given every way
    a key reaches the dev image (the ESP file, systemd's own credential
    through SMBIOS) and the SSH generator's credentials (ssh.listen,
    ssh.ephemeral-authorized_keys-all), it takes no SSH connection and logs
    nobody in automatically."""
    if not A.product_disk:
        return
    crit = ("With key A in rouge.dev.authorized_keys on the ESP and given through SMBIOS as rouge.dev.authorized_keys, "
            "ssh.authorized_keys.root and ssh.ephemeral-authorized_keys-all, and ssh.listen=22: a login prompt "
            "appears with no automatic login, and no SSH login with key A succeeds through the forwarded port in "
            "the 90 s after it")
    d = overlay("PD", base=A.product_disk)
    tmp = tempfile.mkdtemp(prefix="rouge-it-pd-", dir=A.work)
    try:
        ka, pa = ssh_keypair(tmp, "a")
        with os_root(d) as (_top, _osroot, esp):
            c = os.path.join(esp, "loader", "credentials")
            os.makedirs(c, exist_ok=True)
            with open(os.path.join(c, DEV_CRED + ".cred"), "w") as f:
                f.write(pa + "\n")
        pvars = None
        if A.product_keys:
            pvars = os.path.join(A.work, "vars-PD.fd")
            vmtest.enrolled_vars(A.product_keys, pvars)
        args = (smbios_cred(DEV_CRED, pa + "\n") + smbios_cred("ssh.authorized_keys.root", pa + "\n")
                + smbios_cred("ssh.ephemeral-authorized_keys-all", pa + "\n") + smbios_cred("ssh.listen", "22"))
        with vm(d, "PD", vars_file=pvars, netdev_opts=f",hostfwd=tcp:127.0.0.1:{DEV_PORT}-:22", extra_args=args) as v:
            p, _ = v.wait([r"login:"], 300)
            auto = bool(re.search(r"automatic login", v.text()))
            tries, got_in, last = 0, False, ""
            end = time.time() + 90
            while time.time() < end and v.alive():
                rc, last = ssh_try(ka, "true", timeout=20)
                tries += 1
                if rc == 0:
                    got_in = True
                    break
                time.sleep(5)
        record("PD", "Product image: no SSH and no test account, whatever key it is given (task T216)", crit,
               p is not None and not auto and not got_in and tries > 0,
               f"login prompt: {p is not None}; automatic login: {auto}\nSSH attempts: {tries}; got in: {got_in}; "
               f"last answer: {last!r}\n{tail(v, 10)}")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


NODE_VERSION = "v26.15.0"   # rouge/nodejs.bst
NODE_CHECKS = ("esm", "sqlite", "crypto", "zlib", "fs", "child_process", "intl", "addon", "worker_threads", "net")
# The framework's launcher's refusals (T257): rouge-test-node's case, and what its one line says.
LAUNCHER_REFUSALS = {"not_start": "only 'start", "no_app": "is required", "app_outside": "not under",
                     "app_below": "not a folder directly under", "app_dotdot": "not under",
                     "bundle_absolute": "without '..'", "bundle_dotdot": "without '..'"}


def check_attach(v):
    """AT1, in N1's machine: only a parent may attach to a running program
    (files/hardening/60-rouge-ptrace.conf), tried as a user that is not root."""
    title = "Only a parent may attach to a running program"
    if A.kernel != "rouge":
        record("AT1", title, "Not judged on freedesktop-sdk's kernel, which is built without Yama", "recorded", A.kernel)
        return
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "attach-guest.py"), "/run/attach-guest.py")
    _, sysctl = v.run("echo scope=$(cat /proc/sys/kernel/yama/ptrace_scope); "
                      "echo \"set_by=$(grep -l '^kernel.yama.ptrace_scope' /usr/lib/sysctl.d/*.conf /etc/sysctl.d/*.conf 2>/dev/null | tr '\\n' ' ')\"")
    _, out = v.run("setpriv --reuid=65534 --regid=65534 --clear-groups python3 -I /run/attach-guest.py", timeout=90)
    s, k = kv(sysctl), kv(out)
    ok = (s.get("scope") == "1" and s.get("set_by", "").split() == ["/usr/lib/sysctl.d/60-rouge-ptrace.conf"]
          and k.get("uid") == "65534" and k.get("other") == "EPERM" and k.get("parent") == "ok" and k.get("traced") == "ok")
    record("AT1", title,
           "kernel.yama.ptrace_scope reads 1, set by our file under /usr/lib/sysctl.d alone; as a user that is not root, a "
           "program attaching to another running program of the same user, not its child, is refused (EPERM); that "
           "program's parent attaches to it; a program started under a tracer stops for it and runs to its end",
           ok, f"{sysctl}\n{out}")


def check_kernel_reach(v):
    """KR1, in N1's machine: a program without rights reads nothing of the
    kernel's log and loads no module by opening a socket (files/hardening,
    task T513); root and an administrator go on reading the log."""
    title = "A program without rights reads no kernel log and loads no unused module by a socket"
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "kernel-reach-guest.py"), "/run/kernel-reach-guest.py")
    _, root = v.run("echo restrict=$(cat /proc/sys/kernel/dmesg_restrict); "
                    "echo \"set_by=$(grep -l '^kernel.dmesg_restrict' /usr/lib/sysctl.d/*.conf /etc/sysctl.d/*.conf 2>/dev/null | tr '\\n' ' ')\"; "
                    "echo root_dmesg=$(dmesg | wc -l); "
                    "echo admin_journal=$(setpriv --reuid=65534 --regid=65534 --groups=wheel journalctl -k -b -q --no-pager | wc -l); "
                    "echo other_journal=$(setpriv --reuid=65534 --regid=65534 --clear-groups journalctl -k -b -q --no-pager 2>/dev/null | wc -l)")
    _, out = v.run("setpriv --reuid=65534 --regid=65534 --clear-groups python3 -I /run/kernel-reach-guest.py", timeout=120)
    s, k = kv(root), kv(out)
    count = lambda t: int(s.get(t) or 0)
    ok = (s.get("restrict") == "1" and s.get("set_by", "").split() == ["/usr/lib/sysctl.d/60-rouge-kernel-log.conf"]
          and count("root_dmesg") > 0 and count("admin_journal") > 0 and s.get("other_journal") == "0"
          and k.get("uid") == "65534" and k.get("dmesg", "0") != "0" and k.get("kmsg") == "EPERM"
          and k.get("control") == "ok" and k.get("loaded") == ""
          # What this kernel does have modules for must include these, or the line above says little.
          and not {"qrtr", "rfcomm", "scsi_transport_iscsi", "nbd", "algif_aead"} & set(k.get("no_module", "").split()))
    record("KR1", title,
           "kernel.dmesg_restrict reads 1, set by our file under /usr/lib/sysctl.d alone; as a user that is not root, "
           "dmesg fails and /dev/kmsg does not open (EPERM); root's dmesg and a member of wheel's `journalctl -k` show "
           "the kernel's lines, another user's journalctl none; asking for a kind left on (WireGuard) still loads its "
           "module, and none for CAN, Bluetooth's protocols, NFC, QRTR, the netlink families of iSCSI, crypto, IPVS, "
           "NBD and NFC, or AF_ALG's authenticated ciphers and random numbers",
           ok, f"{root}\n{out}")


def check_kernel_stays(v):
    """KX1, in N1's machine: the running kernel is not replaced by another
    (files/hardening/60-rouge-kernel-stays.conf, task T1673), and root cannot
    allow it again."""
    _, out = v.run("f=/proc/sys/kernel/kexec_load_disabled; echo off=$(cat $f); echo 0 2>/dev/null > $f && echo undone=yes || echo undone=no; "
                   "echo then=$(cat $f); "
                   "echo \"set_by=$(grep -l '^kernel.kexec_load_disabled' /usr/lib/sysctl.d/*.conf /etc/sysctl.d/*.conf 2>/dev/null | tr '\\n' ' ')\"")
    s = kv(out)
    record("KX1", "The running kernel is not replaced by another",
           "kernel.kexec_load_disabled reads 1, set by our file under /usr/lib/sysctl.d alone; root writing 0 is refused, and it still reads 1",
           s.get("off") == "1" and s.get("undone") == "no" and s.get("then") == "1"
           and s.get("set_by", "").split() == ["/usr/lib/sysctl.d/60-rouge-kernel-stays.conf"], out)


def check_device_memory(v):
    """DM1, in N1's machine, which has an emulated IOMMU: every device reaches
    only the memory its driver gave it (files/bootc/75-rouge-device-memory.toml,
    task T1673). A kind that says "identity" would reach all of it."""
    _, out = v.run("echo word=$(grep -c -w 'intel_iommu=on' /proc/cmdline); echo guards=$(ls /sys/class/iommu | wc -l); "
                   "echo groups=$(ls /sys/kernel/iommu_groups | wc -l); "
                   "echo kinds=$(cat /sys/kernel/iommu_groups/*/type | sort -u | tr '\\n' ',')")
    s = kv(out)
    kinds = {k for k in s.get("kinds", "").split(",") if k}
    record("DM1", "Every device reaches only the memory its driver gave it",
           "in a machine with an IOMMU, the signed command line switches it on, the kernel finds it and puts the devices in groups, and every group's "
           "kind is DMA or DMA-FQ, none identity",
           s.get("word") == "1" and int(s.get("guards") or 0) >= 1 and int(s.get("groups") or 0) >= 1 and bool(kinds) and kinds <= {"DMA", "DMA-FQ"}, out)


def t_node():
    """N1 (task T231): Node in the TEST image, built from source
    (rouge/nodejs.bst), runs what the desktop's shell and apps use; and
    what the Noto fonts added beside it give fontconfig (recorded)."""
    crit = (f"`node --version` is {NODE_VERSION}; a trivial script prints its result; check.mjs, an ES module run as "
            "nobody, reports ok for " + ", ".join(NODE_CHECKS) + " (node:sqlite, node:crypto, node:zlib with Brotli and "
            "zstd, node:fs, node:child_process, Intl in French, Japanese and Polish, a native module built against the "
            "element's headers loaded through createRequire, node:worker_threads, node:net) and finishes; no npm, npx "
            "or corepack and no Node headers in the image. The framework's native module "
            "(/usr/lib/rouge/kit/kit_node_host.node, kit/node-host.bst, T257) is there and `node` loads it, with at "
            "least one export. Its launcher (/usr/bin/kit-react, kit/launcher.bst, T257), run as the session's user: a "
            "command other than start, no --app, an --app outside /usr/lib/rouge/apps, below a folder of it or out of "
            "it through '..', and a --bundle outside the app's folder (decided on its resolved path) or holding '..' each exit 2 with one line saying why; a "
            "start of the menu bar with no display exits 69 with its one line; and the same with "
            "NODE_OPTIONS and LD_PRELOAD set by the caller exits 69 the same way, neither reaching node. The fonts are "
            "recorded, not judged")
    d = overlay("N1")
    ev, ok = [], True
    # With an emulated IOMMU, for DM1.
    with vm(d, "N1", extra_args=["-device", "intel-iommu"]) as v:
        v.login(300)
        _, out = v.run("/usr/libexec/rouge-test/node/rouge-test-node", timeout=180)
        k = kv(out)
        checks = {c: k.get(c) for c in NODE_CHECKS}
        n_ok = (k.get("node_version") == NODE_VERSION
                and k.get("trivial") == "2,4,6"
                and all(r == "ok" for r in checks.values())
                and k.get("done") == "yes" and k.get("check_exit") == "0"
                and k.get("headers_in_image") == "no" and not k.get("npm_in_image", "").strip())
        # T257: the framework's native module, loaded by node.
        kit_ok = k.get("kit_module") == "present" and (k.get("kit_module_exports") or "").isdigit() \
            and int(k.get("kit_module_exports")) > 0
        n_ok = n_ok and kit_ok
        # T257: the framework's launcher, as the session's user: each refusal exits 2 with its
        # one line; the start with no display exits 69 with its one line; and with NODE_OPTIONS
        # and LD_PRELOAD set by the caller (to files that do not exist), still 69 and only the
        # launcher's own shell's ld.so line beside it (node given either would show it).
        def launched(name):
            code, _, err = (k.get("launcher_" + name) or "").partition("|")
            return code, [line for line in err.split(" | ") if line.strip()]
        launcher_ok = k.get("launcher") == "present"
        for name, reason in LAUNCHER_REFUSALS.items():
            code, lines = launched(name)
            launcher_ok &= code == "2" and len(lines) == 1 and lines[0].startswith("kit-react: ") and reason in lines[0]
        code, lines = launched("no_display")
        launcher_ok &= code == "69" and len(lines) == 1 and lines[0].startswith("kit: no shell surface: ")
        code, lines = launched("env_cleared")
        preload = [line for line in lines if "LD_PRELOAD" in line]
        rest = [line for line in lines if "LD_PRELOAD" not in line]
        launcher_ok &= code == "69" and len(preload) == 1 and len(rest) == 1 and rest[0].startswith("kit: no shell surface: ")
        n_ok = n_ok and launcher_ok
        ok &= n_ok
        ev.append(f"-- node ({'ok' if n_ok else 'NOT OK'}): " + ", ".join(f"{c} {r}" for c, r in checks.items()) + f"\n{out}")
        _, fonts = v.run("echo fc_list=$(fc-list | wc -l); echo fc_list_noto=$(fc-list | grep -ci noto); "
                         "echo \"sans=$(fc-match sans)\"; echo \"serif=$(fc-match serif)\"; "
                         "echo \"ja=$(fc-match sans:lang=ja)\"; echo \"zh=$(fc-match sans:lang=zh-cn)\"; "
                         "echo \"ko=$(fc-match sans:lang=ko)\"; echo \"ar=$(fc-match sans:lang=ar)\"; "
                         "echo \"he=$(fc-match sans:lang=he)\"; echo \"emoji=$(fc-match emoji)\"; "
                         "echo \"emoji_char=$(fc-match ':charset=1f600')\"; du -sh /usr/share/fonts/* 2>/dev/null", timeout=120)
        ev.append(f"-- fonts (recorded)\n{fonts}")
        check_attach(v)
        check_kernel_reach(v)
        check_kernel_stays(v)
        check_device_memory(v)
        v.poweroff()
    record("N1", "Node from source runs ES modules, SQLite, crypto, compression, Intl, workers, sockets and a native module; the framework's launcher refuses what it must",
           crit, ok, "\n".join(ev))



def press(qsock, x, y, size=(1280, 800)):
    """A press and release of the machine's pointer at a place on its screen."""
    import socket
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(30)
    s.connect(qsock)
    with contextlib.closing(s), s.makefile("rw") as f:
        f.readline()
        to = [{"type": "abs", "data": {"axis": a, "value": round(v * 32767 / (n - 1))}} for a, v, n in zip("xy", (x, y), size)]
        button = [[{"type": "btn", "data": {"down": down, "button": "left"}}] for down in (True, False)]
        for c in ({"execute": "qmp_capabilities"}, *({"execute": "input-send-event", "arguments": {"events": e}} for e in (to, *button))):
            f.write(json.dumps(c) + "\n")
            f.flush()
            while not {"return", "error"} & json.loads(f.readline()).keys():
                pass
            time.sleep(0.1)


def x11_apps(v, qsock, user, checks, ev):
    """X1 to X3 (task T919, os/docs/x11-apps.md): os/tests/x11-guest.py in the signed-in user's
    session with ours, where the key and the click are the machine's. `checks` and `ev` are each
    a dictionary and a list per ID."""
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "x11-guest.py"), "/run/g7/x11-guest.py")
    v.run("chmod 644 /run/g7/x11-guest.py")

    def guest(test, *args):
        t = time.time()
        _, o = v.run(f"python3 -I /run/g7/x11-guest.py {args[0]} {user} {' '.join(args[1:])} 2>&1 | tail -1", timeout=240)
        try:
            r = json.loads(o.strip().splitlines()[-1])
            checks[test].update({str(k): x is True for k, x in r["checks"].items()})
            ev[test].append(json.dumps(r["seen"], indent=1)[:12000])
        except (ValueError, IndexError, KeyError, TypeError, AttributeError):
            checks[test][f"{args[0]}: a result from the guest"] = False
            ev[test].append(f"no result from the guest:\n{o[-3000:]}")
            r = {}
        ev[test].append(f"--- {' '.join(args)} took {round(time.time() - t)} s")
        return r

    guest("X3", "refused")
    r = guest("X1", "start")
    # The newest app's window, clicked in its middle, then the key "a" on the machine's keyboard.
    at = r.get("seen", {}).get("B: the middle of its window")
    if at:
        press(qsock, *at)
        press_key(qsock, "a")
        guest("X1", "look")
    else:
        checks["X1"]["B's window was found to click"] = False
    guest("X2", "end", "A")
    guest("X2", "killed")
    guest("X2", "never")
    guest("X2", "end", "B")


def uncovered(f, others):
    """The places on the window at frame `f`, from its lower right, that none of the frames
    `others` is on or within 10 points of: a press there reaches that window."""
    return [(x, y) for y in range(f["y"] + f["height"] - 60, f["y"] + 60, -20)
            for x in range(f["x"] + f["width"] - 10, f["x"] + 10, -10)
            if not any(c["x"] - 10 < x < c["x"] + c["width"] + 10 and c["y"] - 10 < y < c["y"] + c["height"] + 10
                       for c in others)]


def press_key(qsock, qcode):
    """A press and release of one key of the machine's keyboard."""
    import socket
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(30)
    s.connect(qsock)
    with contextlib.closing(s), s.makefile("rw") as f:
        f.readline()
        events = ({"execute": "input-send-event", "arguments": {"events": [
            {"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": qcode}}}]}} for down in (True, False))
        for c in ({"execute": "qmp_capabilities"}, *events):
            f.write(json.dumps(c) + "\n")
            f.flush()
            while not {"return", "error"} & json.loads(f.readline()).keys():
                pass
            time.sleep(0.1)


def disc_image(path, label, name, text):
    """An optical disc (ISO 9660) with one small file."""
    def both(n, size):
        return n.to_bytes(size, "little") + n.to_bytes(size, "big")

    def entry(what, sector, length, folder):
        body = bytes([0]) + both(sector, 4) + both(length, 4) + bytes([126, 1, 1, 0, 0, 0, 0, 2 if folder else 0, 0, 0]) + both(1, 2)
        body += bytes([len(what)]) + what
        body += b"\0" * ((len(body) + 1) % 2)
        return bytes([len(body) + 1]) + body

    root = entry(b"\0", 20, 2048, True)
    table = bytes([1, 0]) + (20).to_bytes(4, "little") + (1).to_bytes(2, "little") + b"\0\0"
    table_big = bytes([1, 0]) + (20).to_bytes(4, "big") + (1).to_bytes(2, "big") + b"\0\0"
    first = (b"\1CD001\1\0" + b" " * 32 + label.encode().ljust(32) + bytes(8) + both(200, 4) + bytes(32) + both(1, 2) + both(1, 2)
             + both(2048, 2) + both(len(table), 4) + (18).to_bytes(4, "little") + bytes(4) + (19).to_bytes(4, "big") + bytes(4) + root
             + b" " * 623 + (b"0" * 16 + b"\0") * 4 + b"\1")
    folder = root + entry(b"\1", 20, 2048, True) + entry(f"{name.upper()};1".encode(), 21, len(text), False)
    with open(path, "wb") as f:
        for sector, what in ((16, first), (17, b"\xffCD001\1"), (18, table), (19, table_big), (20, folder), (21, text.encode())):
            f.seek(sector * 2048)
            f.write(what)
        f.truncate(200 * 2048)


def t_external_disks():
    """G29 (task T2034): external disks through the service rouge-disks, asked as
    Files asks (os/services/disks). USB disks are plugged in and pulled out while
    the machine runs; the guest's half is os/tests/external-disks-guest.py. A
    short first part asks the disk service underneath as it comes: why there is
    one of ours in front of it."""
    title = "External disks: opened by the person at the screen alone, and never called ejected while something is not written"
    crit = ("rouge-disks runs as its own user without a capability. The person at the screen finds each external disk in a file of "
            "their own, and none inside the computer; somebody behind finds and opens nothing, and learns nothing. With one volume of "
            "two held, an eject is `busy` and that volume stays as it was. Who lets go at `closing` is waited for; a slow disk is "
            "written out whole before `done`, and is whole with the disk pulled out at once; a disk that fails to write is never `done`, nor is one "
            "that counts an error for another reason, and after a sleep the file says that this may be why; "
            "one that is pulled out meanwhile is `gone`. A call for a disk that has gone never reaches the next one, also after a sleep. "
            "After a sign-out the disk is closed and the next person can open it. Ended in the middle of an eject, the service starts "
            "again and finds how things are. An app that has looked at a file no longer keeps the disk, because of the desktop's portal. "
            "A card in the computer's own reader is opened also when it is put in after the service's start, and at no moment does the file say "
            "that it cannot be read, unless that stays so. "
            "Each of the base's text files is tried with and without it")
    guest = os.path.join(os.path.dirname(os.path.abspath(__file__)), "external-disks-guest.py")
    slow = 10_000_000
    img = {}
    data = "EBD0A0A2-B9E5-4433-87C0-68B6B72699C7"  # what other systems give a data partition
    for name, table in {"two": f"label: gpt\nsize=512MiB, type={data}\ntype={data}\n",
                        "a": "label: dos\ntype=c\n", "b": "label: dos\ntype=c\n",
                        "odd": "label: dos\nsize=64MiB, type=7\ntype=83\n", "bad": "label: dos\ntype=7\n",
                        "in": f"label: gpt\ntype={data}\n", "card": "label: dos\ntype=c\n", "plain": ""}.items():
        img[name] = os.path.join(A.work, f"g29-{name}.img")
        with open(img[name], "wb") as f:
            f.truncate((3 << 30) if name == "two" else (128 << 20))
        if table:
            sh("sfdisk", "-q", img[name], input=table)
    img["disc"] = os.path.join(A.work, "g29-disc.img")
    disc_image(img["disc"], "FILM", "who.txt", "DSC01-1\n")
    serial = {"two": "TWO01", "a": "AAA01", "b": "BBB01", "odd": "ODD01", "bad": "BAD01", "plain": "PLN01", "disc": "DSC01"}
    said, order, t0 = {}, [], time.time()
    v = vm(overlay("G29"), "G29", usb=True, extra_args=[
        "-drive", f"file={img['in']},if=none,format=raw,id=inside", "-device", "virtio-blk-pci,drive=inside,serial=IN01",
        "-drive", f"file={img['card']},if=none,format=raw,id=card", "-device", "sdhci-pci,id=reader", "-device", "sd-card,drive=card"])

    def g(cmd, timeout=300):
        _, out = v.run(f"python3 -I /run/g29/external-disks-guest.py {cmd} 2>&1", timeout=timeout)
        order.append(f"=== {cmd}  [{time.time() - t0:.0f} s]\n{out}")
        print(order[-1], flush=True)
        for line in out.splitlines():
            f = line.split(" | ", 2)
            if len(f) == 3:
                said[f[0]] = f[2]
        if "Traceback (most recent call last)" in out or "no disk " in out:
            said[f"broken {cmd}"] = out[-300:]

    def plug(name, **kw):
        v.plug(name, img[name], serial=kw.pop("serial", serial[name]), **kw)

    def asleep(meanwhile=lambda: None):
        """One sleep, asked of the login service, which tells the others, and
        ended by a key on the serial port as in SR1. The command waits for it."""
        how = "it did not stay asleep: what was to happen in the sleep did not"
        n = "$(cat /sys/power/suspend_stats/success)"
        try:
            v.run(f"n={n}; systemctl suspend -i; for i in $(seq 40); do sleep 0.25; [ {n} = $n ] || break; done", timeout=20)
        except vmtest.Timeout:
            meanwhile()
            time.sleep(2)
            v.send("\n")
            how = "ended by a key"
        v.run("sleep 3", timeout=60)
        order.append(f"=== a sleep, {how}  [{time.time() - t0:.0f} s]")

    ended = ""
    try:
        v.start()
        v.login(300)
        v.run("mkdir -p /run/g29 && chmod 755 /run/g29", check=True)
        push_file(v, guest, "/run/g29/external-disks-guest.py")
        g("card-away")
        # First the disk service as it comes, without our text files.
        g("without udev polkit options bus")
        g("setup", timeout=600)
        for name, volumes in (("two", "vfat:DATA exfat:MORE"), ("a", "vfat:SAME"), ("b", "vfat:SAME"), ("odd", "broken:BROKEN luks:SECRET"),
                              ("bad", "exfat:BAD"), ("plain", "whole:PLAIN")):
            plug(name)
            g(f"make {serial[name]} {volumes}")
            v.unplug(name)
        g("internal")
        plug("bad", bad_sector=(64 << 20) // 512)
        g("raw-bad")
        v.unplug("bad")
        plug("two")
        g("raw-portal")
        v.unplug("two")
        # From here on the image as it is, and the service.
        g("with-files")
        g("card")
        g("unit")
        plug("two")
        for case in ("two", "busy", "let-go"):
            g(case)
        v.unplug("two")
        # Pulled out during a write, and put back.
        plug("two")
        g("writing")
        v.unplug("two")
        g("pulled")
        plug("two")
        g("back")
        v.unplug("two")
        # The same label twice; a call that comes late.
        plug("a")
        plug("b")
        g("same-label")
        v.unplug("a")
        v.unplug("b")
        plug("a")
        g("note-a")
        v.unplug("a")
        g("settled")
        plug("b")
        g("stale")
        v.unplug("b")
        for name, case, kw in (("a", "read-only", {"serial": "ROA01", "read_only": True}), ("odd", "odd", {}), ("plain", "plain", {}),
                               ("disc", "disc", {"read_only": True, "disc": True}), ("bad", "bad", {"bad_sector": (64 << 20) // 512})):
            plug(name, **kw)
            g(case)
            v.unplug(name)
        # A slow disk: written out whole, and pulled out right after `done`.
        plug("two", write_rate=slow)
        g("slow")
        v.unplug("two", write_rate=slow)
        plug("two")
        g("whole slow")
        g("handed")
        v.unplug("two")
        plug("two")
        g("handed-back")
        g("behind")
        v.unplug("two")
        # Pulled out during the eject; the service ended during it.
        plug("two", write_rate=slow)
        g("cut")
        v.unplug("two", write_rate=slow)
        g("cut-after")
        plug("two", write_rate=slow)
        g("killed")
        v.unplug("two", write_rate=slow)
        plug("two", write_rate=slow)
        g("whole killed")
        g("signout")
        v.unplug("two", write_rate=slow)
        g("setup-again")
        # Each text file, and what the service's user may do at all.
        plug("a")
        g("rights")
        g("form")
        v.unplug("a")
        # An error with nothing written, after a sleep and without one.
        for case in ("word", "no-word"):
            plug("a")
            g(f"error {case}")
            v.unplug("a")
        # A sleep with a volume open: the same disk, then another in its place.
        v.run("echo enabled > /sys/class/tty/ttyS0/power/wakeup")
        plug("a")
        g("sleep-open sleep")
        asleep()
        g("slept sleep")
        v.unplug("a")
        plug("a")
        g("sleep-open swap")
        asleep(lambda: (v.unplug("a"), plug("b", serial=serial["a"])))
        g("slept swap")
        v.unplug("b")
        g("after-all")
        v.poweroff()
    except (vmtest.Timeout, RuntimeError) as e:
        ended = f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}"
    finally:
        v.stop()
    refused = r"NotAuthorized(CanObtain)?: .*"
    stick = r"stick, \S.* \d+; "
    off = r"ok off .*"
    done = r"done, asked by person, power off; not listed"
    want = {
        # Why there is a service. When one of these fails, a new udisks may have
        # repaired it: then look at what the service does because of it.
        "raw-bad-close": r"ok: .*", "raw-bad-errors": r"[1-9]\d*", "raw-bad-eject": r"ok: .*", "raw-bad-eject-gone": "gone",
        "raw-portal-read": r"reads: .*", "raw-portal-without": r"DeviceBusy: .*", "raw-portal-with": r"ok: .*",
        # The service, its files and who is let in.
        "unit": r"active, user rouge-disks, capabilities 0, starts again 0, threads \d+", "unit-exposure": r".* [01]\.\d \S+.*",
        "file-folder": "rouge-disks 750", "file-own": r'0: \{"version":1', "file-other": r"1: .*Permission denied",
        "file-inside": "0; filesystem", "unit-stranger": "kept from it by the bus",
        "call-root": r"Refused not_allowed .*", "call-word": r"BadRequest .*", "call-extra": r"BadRequest .*",
        "call-nothing": r"Refused gone .*", "call-nothing-behind": r"Refused behind .*",
        "two-file": stick + r"p1 DATA 1 vfat closed; p2 MORE 1 exfat closed", "two-file-behind": "0 disks",
        "two-behind-open": r"Refused behind .*", "two-behind-eject": r"Refused behind .*",
        "two-open-1": r"ok /run/media/ann/[0-9a-f]{8}-\d+-p1-\d+ .*", "two-again": "True",
        "two-file-open": stick + r"p1 DATA 1 vfat open; p2 MORE 1 exfat open", "two-writes": r"0: TWO01-1 / wrote",
        "two-behind-reads": r"[12]: .*Permission denied.*",
        "busy-eject": r"NotEjected busy p2 .*", "busy-eject-file": r"busy p2, asked by person, power -; " + stick + r"p1 DATA 1 vfat closed; p2 MORE 1 exfat open",
        "busy-left": "the same opening, reads TWO01-2", "busy-reopen": r"ok .*",
        "let-go-eject": off, "let-go-eject-file": done, "let-go-eject-gone": "gone", "let-go-holder": "holds, let go",
        # Pulled out, put back, and taken for another one.
        "pull-file": "not listed; was open True, was writing not_known, during a sleep False", "pull-folders": "gone",
        "pull-writer": r"stopped at (write|writing out): .*", "pull-late": r"Refused gone .*",
        "back-attachment": "a new attachment", "back-data": r"(\d+) of \1 MB whole.*", "back-eject": off,
        "same-file": stick + r"p1 SAME 1 vfat open \| " + stick + r"p1 SAME 2 vfat open", "same-reads": "AAA01-1, BBB01-1",
        "same-eject-a": off, "same-other": stick + r"p1 SAME 2 vfat open, reads BBB01-1", "same-eject-b": off,
        "stale-names": r".*: the same name", "stale-open": r"Refused gone .*", "stale-eject": r"Refused gone .*",
        "stale-file": stick + r"p1 SAME \d+ vfat closed", "stale-eject-b": off,
        # Kinds of disks.
        "readonly-open": r"ok /run/media/\S+ switch .*", "readonly-write": r"1: .*Read-only file system", "readonly-eject": off,
        "odd-file": stick + r"p1 \S+ \d+ \S+ not_readable; p2 \S+ \d+ crypto_LUKS encrypted",
        "odd-open-1": r"Refused not_readable .*", "odd-open-2": r"Refused encrypted .*", "odd-eject": off,
        "plain-open": r"ok /run/media/ann/[0-9a-f]{8}-\d+-p0-\d+ .*", "plain-reads": "0: PLN01-1", "plain-eject": off,
        "disc-file": r"optical, \S.* \d+; p0 FILM \d+ iso9660 closed", "disc-open": r"ok /run/media/\S+ (file_system|switch) .*",
        "disc-reads": "0: DSC01-1", "disc-eject": r"ok on .*", "disc-after": "not listed",
        # `done` is said when it is true.
        "bad-eject": r"NotEjected failed .*", "bad-eject-file": r"failed, asked by person, power -; " + stick + r"p1 BAD \d+ exfat closed",
        "bad-again": r"NotEjected failed .*", "bad-killed": r"NotEjected failed .*", "bad-disk": "still on",
        "slow-moves": r"[3-9]|\d\d", "slow-eject": "ok off; ok off; one eject", "slow-whole": r"60 of 60 MB whole.*",
        # Pulled out in the middle of an eject, there are two orders. The disk is seen
        # to be gone first; or the last of it cannot be written first, and it leaves the
        # list a moment after the eject has ended. Each is taken only as a whole. (The
        # second one's "was writing no" is not right: after an eject that failed, that is
        # not known. The service's next change says so.)
        "cut-eject": "NotEjected (gone|failed)",
        "cut-file": r"NotEjected gone: gone, asked by person, power -; was open True, was writing yes, during a sleep False"
                    r"|NotEjected failed: failed, asked by person, power -; was open False, was writing no, during a sleep False",
        "killed-file": "gone, then there", "killed-eject": "no answer.*", "killed-again": off, "killed-whole": r"60 of 60 MB whole.*",
        # Files handed to an app.
        "handed-read": r"reads: .*", "handed-without": r"NotEjected busy p2 .*", "handed-portal": "active", "handed-read-again": r"reads: .*",
        "handed-with": off, "handed-back-old": r"ended: .*", "handed-back-new": r"reads: .*", "handed-back-old-still": r"ended: .*",
        # Who is at the screen.
        "locked-open": r"Refused locked .*", "behind-file-front": r"stick, \S.* \d+; used by ann", "behind-file": stick + r"p1 DATA \d+ vfat closed; p2 MORE \d+ exfat open",
        "behind-front-open": r"Refused in_use .*", "behind-front-eject": r"Refused in_use .*", "behind-open": r"Refused behind .*", "behind-eject": off,
        "signout": "0", "signout-closed": r"done, asked by sign_out, power on; " + stick + r"p1 DATA \d+ vfat closed; p2 MORE \d+ exfat closed",
        "signout-file": "gone", "signout-data": r"60 of 60 MB whole.*", "signout-bob-eject": off,
        # Each text file, with it and without it.
        "right-bus-with": "0 objects", "right-bus-without": r"[1-9]\d* objects",
        "right-polkit-with": r"ok: .*", "right-polkit-without": refused,
        "right-options-with": r"OptionNotPermitted: .*", "right-options-without": r"ok: .*",
        "right-udev-with": "512; new; 0", "right-udev-with-device": "root rouge-disks 640", "right-udev-without": "0; the same; 1",
        # What the service's user may do beyond what the service does.
        "internal-open": refused, "internal-format": refused, "form-internal": refused, "form-format": r"AccessDenied: .*",
        "form-person-open": r"AccessDenied: .*", "form-options": r".*noexec.*; Ann's True, folder 700, file 600", "form-run": r"126: .*Permission denied",
        "form-raw-read": "512", "form-raw-write": r".*Permission denied.*", "form-raw-internal": r"(?!512).*Permission denied.*",
        **{f"{x}-{k}": w for x in ("sleep", "swap") for k, w in {
            "slept": "1", "disk": r"a new attachment; .*", "file": r"was open True, was writing not_known, during a sleep True", "folder": "gone",
            "held": r"who.txt from the held folder: (?!AAA01|BBB01).*", "eject": off}.items()},
        "word-slept": "over",
        **{f"{x}-{k}": w for x, slept in (("word", ", after a sleep"), ("no-word", "")) for k, w in {
            "errors": "1", "eject": r"NotEjected failed .*", "eject-file": rf"failed{slept}, asked by person, power -; " + stick + r"p1 SAME \d+ vfat closed",
            "again-eject": off, "again-eject-file": done}.items()},
        # A card in the computer's own reader, which was empty when the service started.
        "card-made": "0", "card-without-driver": "not loaded, not loaded", "card-without": r"(NotOpened|Refused gone) .*",
        "card-with-driver": "not loaded, loaded", "card-again": "done", "card-blank-file": r"card, [^;]* \d+; p0 - \d+ - not_readable",
        # One reading each: at no moment something else.
        **{f"card-{x}file": r"card, [^;]* \d+; p1 EOS \d+ vfat closed" for x in ("without-", "", "again-")}, "card-open": r"ok /run/media/ann/\S+ \(.*",
        "card-reads": "0: EOS01-1 / wrote", "card-eject": r"ok on .*", "card-eject-file": r"done, asked by person, power on; card, .* vfat closed",
        # And the file of whoever asked says it each time.
        **{f"{x}-eject{y}-file": done for x, y in (("back", ""), ("same", "-a"), ("same", "-b"), ("stale", "-b"), ("readonly", ""), ("odd", ""),
                                                   ("plain", ""), ("behind", ""), ("signout-bob", ""), ("sleep", ""), ("swap", ""))},
        "killed-again-file": done, "handed-with-file": done, "disc-eject-file": r"done, asked by person, power on; .*",
        "end-unit": "active, started again 2 times", "end-memory": r"\d+ [1-3]?\d", "end-names": "0",
    }
    wrong = [f"{k}: {said.get(k)!r}, not {w}" for k, w in want.items() if not re.fullmatch(w, said.get(k) or "", re.S)]
    wrong += [f"{k}: {x}" for k, x in said.items() if k.startswith("broken ")]
    record("G29", title, crit, not wrong and not ended,
           "\n".join(["not as wanted: " + w for w in wrong] or ["every answer as wanted"])
           + f"\n--- G29 took {time.time() - t0:.0f} s\n{ended}\n" + "\n".join(order))


def t_two_people():
    """G27 (task T1980; D252): two people signed in at once, in a VM with a
    virtio display that shows the sign-in screen. Both sign in through the
    account service (G20's stand-in plays the screen); their desktops are the
    image's own. Checked: a terminal for each session, held by root's
    rouge-terminal@N, the sign-in screen at the end of the session in front,
    nothing at the end of one behind, and no way for a person to change what
    is in front (os/tests/two-people-guest.py)."""
    title = "Two people signed in at once: a terminal for each, and the account service alone changes who is in front"
    crit = ("Two people who sign in at the sign-in screen have their sessions on terminals 8 and 9, each told so, and "
            "each terminal is root's once the desktop is up and held by rouge-terminal@N from before the compositor's start, "
            "also after a restart, kept by it after the session, and started anew for another person's; every way to change the front (chvt, the login service's "
            "switch methods, the kernel's VT_ACTIVATE) is refused to both; a compositor that dies behind starts again "
            "behind; one that dies in front starts again in front, and past its limit the sign-in screen comes; the end of a session behind changes nothing and frees its terminal; the end of the one in front "
            "brings the sign-in screen and leaves the other behind it; a terminal with a text login is skipped and the "
            "login left; a machine with no developer's key has no rule that lets anybody switch. PLAYED BY THE TEST: "
            "the word that a frame is shown (T1934) and, where no session has ended, the sign-in screen coming forward")
    here = os.path.dirname(os.path.abspath(__file__))
    args = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800",
            # The image shows the sign-in screen only where it is asked for.
            *smbios_cred("rouge.test.greeter", "1")]
    # No account and no developer's key: it would show the first start's setup.
    for unit in ("rouge-screen.service", "rouge-screen@.service", "rouge-screen-late.service",
                 "rouge-screen-ended.service"):
        args += smbios_cred(f"systemd.unit-dropin.{unit}~90-g27", "[Service]\nEnvironment=ROUGE_SETUP_UNLESS=/usr\n")
    ev, checks = [], {}
    t0 = time.time()
    v = vm(overlay("G27"), "G27", memory=6144, extra_args=args)

    def phase(name):
        rc, out = v.run(f"python3 -I /run/g27/two-people-guest.py {name} 2>&1", timeout=600)
        out = out.replace("\r", "")
        for n, ok in re.findall(r"^check (.+?): (True|False)", out, re.M):
            checks[n] = ok == "True" and checks.get(n, True)
        if rc != 0 or not re.search(rf"^end {name}$", out, re.M):
            checks[f"the guest ran to its end: {name}"] = False
        ev.append(f"--- {name}  [{time.time() - t0:.0f} s]\n{out[-6000:]}")
        print(ev[-1], flush=True)

    try:
        v.start()
        v.login(300)
        if v.run("test -e /usr/lib/systemd/system/rouge-greeter.service")[0] != 0:
            v.poweroff()
            record("G27", title, crit, "recorded", "this image has no sign-in screen")
            return
        v.run("mkdir -p /run/g27 && chmod 755 /run/g27", check=True)
        for name in ("two-people-guest.py", "greeter-guest.py"):
            push_file(v, os.path.join(here, name), f"/run/g27/{name}")
        v.run("chmod 644 /run/g27/*.py", check=True)
        for name in ("setup", "both", "refusals", "restart-behind", "crash-front", "end-behind", "end-front",
                     "text-login", "another"):
            phase(name)
        checks["ran to its end"] = True
        v.poweroff()
    except (vmtest.Timeout, RuntimeError, IndexError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        v.stop()
    head = [f"--- G27 took {time.time() - t0:.0f} s"]
    record("G27", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(head + ev))


def t_app_view():
    """G28 (task T1983): with two people signed in as in G27, what an app of one
    can learn about the other's programs, and a dev environment's container too
    (os/tests/app-view-guest.py)."""
    title = "Two people signed in at once: an app of one learns nothing about the other's programs"
    crit = ("A sandboxed app with the permissions of an ordinary app but the right to use the network, and a container "
            "without a network, of one of two signed-in people: neither sees anything of the other person's programs or "
            "of the system's services that is not in its list. What comes with the right to use the network is counted "
            "here and decided in T2143. The same look finds the other's program where nothing hides it and for root, and "
            "is red for an app once the image's permission ceiling gives it the system bus")
    here = os.path.dirname(os.path.abspath(__file__))
    args = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", *smbios_cred("rouge.test.greeter", "1")]
    for unit in ("rouge-screen.service", "rouge-screen@.service", "rouge-screen-late.service",
                 "rouge-screen-ended.service"):
        args += smbios_cred(f"systemd.unit-dropin.{unit}~90-g28", "[Service]\nEnvironment=ROUGE_SETUP_UNLESS=/usr\n")
    ev, checks = [], {}
    t0 = time.time()
    v = vm(overlay("G28"), "G28", memory=6144, extra_args=args)

    def phase(script, word):
        rc, out = v.run(f"python3 -I /run/g27/{script} {word} 2>&1", timeout=1800)
        out = out.replace("\r", "")
        for n, ok in re.findall(r"^check (.+?): (True|False)", out, re.M):
            checks[n] = ok == "True" and checks.get(n, True)
        if rc != 0 or not re.search(rf"^end {word}$", out, re.M):
            checks[f"the guest ran to its end: {word}"] = False
        ev.append(f"--- {word}  [{time.time() - t0:.0f} s]\n{out[-6000:]}")
        print(ev[-1], flush=True)

    try:
        v.start()
        v.login(300)
        if v.run("test -e /usr/lib/systemd/system/rouge-greeter.service")[0] != 0:
            v.poweroff()
            record("G28", title, crit, "recorded", "this image has no sign-in screen")
            return
        v.run("mkdir -p /run/g27 && chmod 755 /run/g27", check=True)
        for name in ("app-view-guest.py", "app-view-look.sh", "two-people-guest.py", "greeter-guest.py",
                     "flatpak-repo.sh"):
            push_file(v, os.path.join(here, name), f"/run/g27/{name}")
        v.run("chmod 644 /run/g27/*.py /run/g27/*.sh", check=True)
        phase("two-people-guest.py", "setup")
        phase("two-people-guest.py", "both")
        phase("app-view-guest.py", "view")
        checks["ran to its end"] = True
        v.poweroff()
    except (vmtest.Timeout, RuntimeError, IndexError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        v.stop()
    head = [f"--- G28 took {time.time() - t0:.0f} s"]
    record("G28", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(head + ev))


def t_delivery():
    """DL1 to DL5 (tasks T245, T701 and T1240; decisions D402 and D406; os/docs/app-delivery.md):
    an app of ours, built with the framework as one shared Flatpak extension
    (os/elements/delivery/), from a signed repository whose key is in the
    image's folder of trusted keys only. The machine's side is
    os/tests/app-delivery-guest.py, on the same disk as the
    repository; the keys are TEST keys it makes in the machine."""
    import random
    # With the stock Platform from Flathub in place of the stand-in (a download).
    stock = getattr(A, "stock_platform", False)
    crits = {
        "DL1": ("An app of ours on the shared framework installs and starts in a user's session, its key in the image only",
                "The image's folder of trusted keys and its folder of sources are empty but for their README; both stood in "
                "for in the machine, the user's sign-in adds our source with gpg-verify and gpg-verify-summary on, its "
                "address, and no key file in the account, and Flathub as before; the source's list says which steps of its "
                "interface the framework serves, and that each app on it needs one of them (T1183); `flatpak install --user` of the TEST app "
                "takes the app, the framework's extension and a stand-in platform from it, at the published commit; the "
                "exported desktop entry's command, run as a service of the user's manager, opens one window of the app on "
                "the compositor. From inside the app, the framework's picture helper is at the path the framework starts it "
                "from, and started as it does (flatpak-spawn, a sandbox for the one file, no network) gives the pixels of a "
                "JPEG and a PNG; started without that sandbox it refuses (T1017). The framework's own call for each, from inside the app, "
                "gives the file's size and then its pixels, within 5 and 10 s; both times are recorded (T1016). The app's own appHelper() names the compiled program its package "
                "holds, which reads the source's catalogue and lists the TEST app, and refuses it cut short (T2068). Its command started "
                "again while it is open ends with 0, and there is still one window of it (T661). The image's Flatpak fetches the "
                "source's catalogue and finds in it the TEST app's name, summary, description, release and both icons (T669)"),
        "DL2": ("Updates follow the image's keys: a new key is taken, a withdrawn one refused, an older build can be published again",
                "An update signed with key B alone is taken while A and B are trusted; with A withdrawn, one signed with A "
                "alone is refused, also under a list of contents signed with B; the same version signed with both is taken; "
                "version 1 published again (a rollback) is taken and gives version 1's files; the same build published again is "
                "the same commit; os/tools/app-publish refuses a metainfo with another app's id (T669), a "
                "second publication at the same time, a single signature, and a list of contents that carries a key or another "
                "address"),
        "DL3": ("Our source is never left unchecked in an account",
                "Each of seven faults (a check off, both off or unset, another address, another key named, a key file in the "
                "account) is put right by the sign-in's unit; a source the user disabled stays disabled; the script killed at "
                "24 moments of its run leaves the source absent or checked, never unchecked; a .flatpakrepo with no key is "
                "not added; the only key file in the account is Flathub's"),
        "DL4": ("An app of ours that needs no folder does not get the person's, and reads the one file it is given",
                "The image links an override of its own for the TEST app (os/files/flatpak/no-folders.list): from inside it, "
                "~/user is not there and nothing can be written to it, and its seven folders in ~/apps/<id> (data, config, "
                ".local/state, sandbox, cache, tmp, reserved: T756, T2062) are each a mount of its own, where its variables lead, and take a "
                "file that is then in ~/apps/<id>; an ordinary app made in the machine, which asks for no permission, has the "
                "same seven and still reads and writes ~/user. Files, given a program that crashes before it has the app's name, "
                "answers a launch of it within 10 s with an error whose message is its id (DidNotStart's), and starts again once it has its own program "
                "(T714). The TEST app, open, refuses as not a copy of it a launch from the ordinary app's sandbox, which the bus "
                "proxy lets through (T661). A text file given to the TEST app "
                "with `gio launch` of its exported entry starts it with a path of the document portal; the app reads that "
                "file, and its neighbour is not there beside the document nor by its own path. Recorded: whether it can write "
                "to the document"),
        "DL5": ("An app of the image and a trial of the same app in the account keep apart, and share the person's folder",
                "Files packaged by the framework's own command under the id org.example.FilesTrial, from a repository that "
                "only this test publishes, is installed beside the image's Files; from its sandbox it reads a marker in the "
                "person's folder. Then a window of the image's is opened, one of the trial's, each closed by a press on its "
                "close button, both apps ended, and one of each opened again: after each step only that app's saved windows "
                "have changed, by that one, in a file of its own in ~/apps/<id>/data, with a key of its own "
                "(os/tests/app-data-apart.py, which reads both and prints counts only). Each app's window shows the "
                "person's folder: its picture changes when the marker there is renamed"),
    }
    if stock:
        crits["DL1"] = (crits["DL1"][0], crits["DL1"][1].replace("a stand-in platform from it", "the stock Platform from Flathub")
                        + ". On that Platform also os/tests/stock-platform.py's checks: the libraries, the framework's call with a "
                        "JPEG, a PNG, an AVIF, a broken file and no sandbox, and a probe in each decoder's place")
        crits["DL5"] = (crits["DL5"][0], crits["DL5"][1] + ". The trial opens with a picture in the person's folder, and the framework's call reads it from its sandbox (T1017)")
    user, pw = "dl", f"dl-{random.getrandbits(32):08x}"
    qsock = os.path.join(tempfile.mkdtemp(prefix="dl-"), "qmp.sock")
    # Written to by the test, for the room: QEMU throws the changes away.
    v = vm(overlay("DL1"), "DL1", extra_args=["-drive", f"file={A.app_repo_disk},format=raw,if=virtio,snapshot=on",
                       "-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-device", "qemu-xhci",
                       "-device", "usb-tablet", "-qmp", f"unix:{qsock},server=on,wait=off"])
    guest = "python3 -I /run/apprepo/app-delivery-guest.py"
    done, place = set(), {}

    def phase(cmd, timeout):
        """One phase in the machine: its checks and what it printed."""
        t0 = time.time()
        v.run(f"{guest} {cmd} > /run/dl.out 2>&1", timeout=timeout)
        _, out = v.run("tail -n 1 /run/dl.out | fold -w 2000", timeout=60)
        try:
            r = json.loads("".join(out.splitlines()))
        except ValueError:
            _, out = v.run("tail -c 3000 /run/dl.out")
            r = {"checks": {f"{cmd.split()[0]} answered": False}, "evidence": out}
        place["close"] = r.get("close")
        return r["checks"], f"{r['evidence']}\n({cmd.split()[0]}, from outside: {time.time() - t0:.0f} s)"

    def judge(tid, checks, ev):
        done.add(tid)
        record(tid, *crits[tid], bool(checks) and all(checks.values()),
               "\n".join(f"{'ok' if ok else 'NOT OK'}: {n}" for n, ok in checks.items()) + "\n" + ev)

    try:
        v.start()
        v.login(300)
        v.run("mkdir -p /run/apprepo && mount LABEL=apprepo /run/apprepo", check=True)
        checks, ev = phase("setup /run/apprepo/repo /run/apprepo/app-publish" + (" --stock-platform" if stock else ""), 600)
        # The stock Platform and its graphics drivers are about 1.3 GB.
        for title, cmd in (("the user is made", f"NEWPASSWORD='{pw}' rouge-accounts create {user} --size {'8G' if stock else '2G'}"),
                           ("and signed in", f"PASSWORD='{pw}' rouge-accounts signin {user}"),
                           ("and has a session", f"rouge-session start {user}")):
            rc, _ = v.run(f"{cmd} > /run/dl.cmd 2>&1", timeout=300)
            checks[title] = rc == 0
            if rc:
                ev += f"\n--- {title}: rc {rc}\n" + v.run("tail -5 /run/dl.cmd")[1]
        c, e = phase(f"install {user}", 3600 if stock else 900)
        with contextlib.suppress(Exception):
            screendump(qsock, "DL1-window")
        judge("DL1", {**checks, **c}, ev + "\n" + e)
        judge("DL2", *phase(f"update {user}", 900))
        judge("DL3", *phase(f"repair {user}", 900))
        judge("DL4", *phase(f"folder {user}", 600))
        checks, ev, buttons = {}, "", {}
        for step in ("baseline", "image", "trial", "close-image", "close-trial", "reopen-trial", "reopen-image"):
            app = step.rsplit("-", 1)[-1]
            if step.startswith("close"):
                press(qsock, *buttons[app])
            c, e = phase(f"beside {user} {step}", 300)
            checks.update(c)
            ev += f"\n=== {step}\n{e}"
            # What a later step stands on.
            if not all(c.values()):
                break
            if not step.startswith("close"):
                buttons[app] = place["close"]
        with contextlib.suppress(Exception):
            screendump(qsock, "DL5-windows")
        if stock:
            c, e = phase(f"trial {user}", 600)
            checks.update(c)
            ev += f"\n=== the trial and a picture\n{e}"
        judge("DL5", checks, ev)
        v.poweroff()
    finally:
        with contextlib.suppress(Exception):
            v.stop()
        for tid in crits:
            if tid not in done:
                record(tid, *crits[tid], False, "not reached")


# F1 (task T373): the image's font preferences (rouge/fonts.bst,
# os/files/fonts/52-rouge-fonts.conf), read through fc-match in the booted
# TEST image. Each case is a pattern and the family the file means it to
# give. A Han or script case carries one of its characters (U+76F4 直, and
# the first letter of each script), as a program drawing that text asks; a
# family alone would be answered with Noto Sans, the first of the list.
F1_HAN = {"ja": "JP", "ko": "KR", "zh-cn": "SC", "zh-tw": "TC", "zh-hk": "HK", "zh": "SC",
          "zh-Hant-HK": "HK", "zh-Hans": "SC"}
F1_HAN_FAMILY = {"": "Noto Sans CJK {}", "sans-serif": "Noto Sans CJK {}",
                 "serif": "Noto Serif CJK {}", "monospace": "Noto Sans Mono CJK {}"}
F1_SCRIPTS = {"ar": ("627", "Noto Sans Arabic", "Noto Naskh Arabic"),
              "he": ("5d0", "Noto Sans Hebrew", "Noto Serif Hebrew"),
              "th": ("e01", "Noto Sans Thai", "Noto Serif Thai"),
              "hi": ("915", "Noto Sans Devanagari", "Noto Serif Devanagari")}
# Asked and recorded, not judged: Han with no language at all (the file's
# floor, Simplified Chinese, does not reach a pattern with no family, where
# fontconfig's own 65-nonlatin.conf puts the Korean variant first; T251),
# and an emoji with no family.
F1_RECORDED = [":charset=76f4", ":charset=1f600"]
F1_CONF = "/etc/fonts/conf.d/52-rouge-fonts.conf"
F1_FILE = "/usr/share/fontconfig/conf.avail/52-rouge-fonts.conf"


def f1_cases(families):
    """(pattern, the family it must give)."""
    ui = next((f for f in ("Inter", "Inter Variable") if f in families), "Noto Sans")
    cases = [("sans-serif", "Noto Sans"), ("serif", "Noto Serif"), ("monospace", "Noto Sans Mono"),
             # A bare hyphen starts a size in a pattern: `system-ui` asks for
             # the family "system", and any fallback answers (T341).
             ("system\\-ui", ui), ("emoji", "Noto Color Emoji")]
    # The interface font, by both its names (D232): Inter, then our files for
    # Thai and Korean, then Noto in the text's Han variant.
    for name in ("system\\-ui", "Rouge System"):
        cases += [(f"{name}:lang=th:charset=e01", "Rouge System Thai"), (f"{name}:lang=ko:charset=d55c", "Rouge System Korean"),
                  (f"{name}:lang=ja:charset=76f4", "Noto Sans CJK JP"), (f"{name}:lang=zh-cn:charset=76f4", "Noto Sans CJK SC")]
    for lang, v in F1_HAN.items():
        for fam, name in F1_HAN_FAMILY.items():
            if lang.startswith("zh-H") and fam != "sans-serif":
                continue  # the BCP 47 spellings: one generic each is enough
            cases.append((f"{fam}:lang={lang}:charset=76f4", name.format(v)))
    for lang, (ch, sans, serif) in F1_SCRIPTS.items():
        cases += [(f":lang={lang}:charset={ch}", sans), (f"sans-serif:lang={lang}:charset={ch}", sans),
                  (f"serif:lang={lang}:charset={ch}", serif)]
    return cases


def t_fonts():
    """F1 (task T373): the image's font preferences give each generic family,
    each script and each Han variant by language the family the file means;
    the file is read without a word from fontconfig; the font caches the
    image carries are valid, so that no program builds its own; and a cache
    made under an older image, with other fonts, hides none of this image's
    and names none that is gone (T1147)."""
    crit = ("fc-match gives Noto Sans, Noto Serif, Noto Sans Mono and Noto Color Emoji for sans-serif, serif, "
            "monospace and emoji, and Inter (if fontconfig has it) or Noto Sans for system-ui; a Thai letter, a Korean "
            "one and a Han one in Japanese and in Chinese give Rouge System Thai, Rouge System Korean and the Noto CJK "
            "variant by system-ui and by Rouge System, and a program that is not ours (pango-view) draws Latin, Thai "
            "and Korean in system-ui with the desktop's own files, by their sha256; the file fc-match gives for emoji "
            "is our emoji font, at version 3.054 and with the sha256 its element checks (T131); for a Han character with "
            "the language ja, ko, zh-cn, zh-tw, zh-hk, bare zh (and zh-Hant-HK, zh-Hans), with no family, sans-serif, "
            "serif or monospace, the Noto CJK variant of that language (Simplified for bare zh); for an Arabic, Hebrew, "
            "Thai or Devanagari letter with its language, Noto Sans <script> with no family or sans-serif and the "
            "file's serif (Noto Naskh Arabic, Noto Serif Hebrew, Thai, Devanagari) with serif. "
            f"{F1_CONF} leads to {F1_FILE} and fc-conflist lists it as read; no fontconfig call writes anything on "
            "stderr; a first fontconfig call with an empty cache folder writes no cache (every cache in the image is "
            "valid), and the image has caches under one version's name only (T1169); with an "
            "old cache, made under an older image with other fonts, a person's fontconfig and a "
            "sandboxed app's give every font of this image and none that is gone; "
            "one font has every character of a text in each language of the first release (D262), Traditional Chinese "
            "and Japanese, for sans-serif, serif and monospace, with the language's own Han shapes, and the C library "
            "has each language's regions (T172); "
            "no line of this boot's journal names fontconfig. A family the file names that the image lacks is "
            "listed")
    d = overlay("F1")
    with vm(d, "F1") as v:
        v.login(300)
        here = os.path.dirname(os.path.abspath(__file__))
        push_file(v, os.path.join(here, "fonts-guest.sh"), "/run/f1.sh")
        push_file(v, os.path.join(here, "fonts-old-cache.sh"), "/run/f1-old.sh")
        push_file(v, os.path.join(here, "languages-guest.sh"), "/run/f1-languages.sh")
        push_file(v, os.path.join(here, "..", "files", "oci", "content-dates.py"), "/run/content-dates.py")
        # The families first, for system-ui's case; the queries then go in
        # a file (one line each, through the console).
        _, fam_out = v.run("fc-list : family 2>/dev/null | tr ',' '\\n' | sort -u", timeout=60)
        families = {l.strip() for l in fam_out.splitlines() if l.strip()}
        cases = f1_cases(families)
        v.run(": > /run/f1.q")
        for q, _ in cases:
            v.run(f"printf '%s\\n' '{q}' >> /run/f1.q")
        for q in F1_RECORDED:
            v.run(f"printf '%s\\n' '{q}' >> /run/f1.q")
        _, out = v.run("bash /run/f1.sh /run/f1.q", timeout=300)
        _, old = v.run("bash /run/f1-old.sh /run/content-dates.py 2>&1", timeout=300)
        rc, languages = v.run("bash /run/f1-languages.sh 2>&1", timeout=300)
        v.poweroff()
    ok, ev = f1_verdict(out + "\n" + old, cases, families)
    good, said = f1_languages(rc, languages)
    ok, ev = ok and good, ev + "\n" + said
    record("F1", "The image's font preferences: each generic family, script and Han variant by language gives the "
           "file's family; the file is read cleanly; the font caches are valid", crit, ok, ev)


# The system's emoji font (task T131; os/docs/fonts.md): freedesktop-sdk's file
# name, our font, whose version 3.054 fontconfig writes as this number.
EMOJI_FILE = "/usr/share/fonts/noto-emoji/NotoColorEmoji.ttf"
EMOJI_VERSION = "200147"


def emoji_sum():
    """The font's sha256, as its element checks what it made."""
    element = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "elements", "rouge", "emoji-font.bst")
    with open(element) as f:
        return re.search(r"echo '([0-9a-f]{64})  made[.]ttf'", f.read()).group(1)


# The languages of the first release (D262), and two whose Han shapes the
# image has beside them.
F1_LANGUAGES = ("en", "de", "fr", "es", "pt-br", "it", "zh-cn", "ko", "zh-tw", "ja")
F1_REGIONS = ("en", "de", "fr", "es", "pt", "it", "zh", "ko")


def f1_languages(rc, out):
    """languages-guest.sh's lines (T172): (passed, evidence). Every language
    must have been asked, three generic families each, and its regions."""
    rows = [l.split("\t") for l in out.replace("\r", "").splitlines() if l.startswith(("ok\t", "BAD\t"))]
    asked = [(r[1], r[2]) for r in rows if len(r) == 4]
    want = [("font", l) for l in F1_LANGUAGES for _ in range(3)] + [("locale", l) for l in F1_REGIONS]
    ok = rc == 0 and asked == want and all(r[0] == "ok" for r in rows)
    return ok, "\n".join([f"{'ok ' if ok else 'BAD'} a text of each language is drawn by one font, in its own shapes, "
                          f"and its regions are there ({len(asked)} of {len(want)} asked, exit {rc})"]
                         + [f"{r[0]:<3} " + " ".join(r[1:]) for r in rows])


def f1_verdict(out, cases, families):
    """F1's verdict on fonts-guest.sh's output: (passed, evidence)."""
    rows = [l.split("\t") for l in out.replace("\r", "").splitlines() if "\t" in l]
    got = {r[1]: (r[2] if len(r) > 2 else "", r[3] if len(r) > 3 else "") for r in rows if r[0] == "match"}
    other = {r[0] + " " + r[1]: (r[2] if len(r) > 2 else "") for r in rows if r[0] in ("cache", "stderr")}
    val = {r[0]: (r[1] if len(r) > 1 else "") for r in rows if r[0] in ("link", "journal_lines")}
    conf = [r[1] for r in rows if r[0] == "conf"]
    # With an old cache: who asked -> (fonts found, hidden, named but gone).
    old = {r[1]: tuple(r[2:5]) for r in rows if r[0] == "old" and len(r) == 5}
    ev, ok = [], True
    for q, want in cases:
        fam, err = got.get(q, ("(not asked)", ""))
        good = fam == want and not err
        ok &= good
        ev.append(f"{'ok ' if good else 'BAD'} {q:<42} {fam:<26} want {want}" + (f"  stderr: {err}" if err else ""))
    for q in F1_RECORDED:
        fam, err = got.get(q, ("(not asked)", ""))
        ev.append(f"rec {q:<42} {fam}" + (f"  stderr: {err}" if err else ""))
    read = any(c.startswith(f"+ {F1_CONF}:") for c in conf)
    checks = {
        f"{F1_CONF} leads to {F1_FILE}": val.get("link") == F1_FILE,
        "fc-conflist lists it as read": read,
        "nothing on stderr (fc-conflist, fc-list)": not other.get("stderr fc-conflist") and not other.get("stderr fc-list"),
        "a first call wrote no cache": other.get("cache written") == "0",
        f"the caches have one version's name only ({other.get('cache versions') or 'not read'})":
            len((other.get("cache versions") or "").split()) == 1,
        "an old cache hides no font and names none that is gone (a person, an app, an app with only its own caches)":
            all(who in old and old[who][0] != "0" and old[who][1:] == ("0", "0") for who in ("person", "app", "app-own")),
        "no journal line names fontconfig": val.get("journal_lines") == "0",
    }
    files = {r[1]: r[2] for r in rows if r[0] == "file" and len(r) == 3}
    drawn = [r[1:] for r in rows if r[0] == "drawn"]
    ours = [files.get(f"{f}.ttf") for f in ("InterVariable", "RougeSystemThai", "RougeSystemKorean")]
    checks["a program that is not ours draws Latin, Thai and Korean in system-ui with our files"] = (
        None not in ours and {r[1] for r in drawn if len(r) == 2 and r[0] != "picture"} == set(ours)
        and any(r[0] == "picture" and len(r) > 1 and r[1].isdigit() and int(r[1]) > 0 for r in drawn))
    for name, good in checks.items():
        ok &= good
        ev.append(f"{'ok ' if good else 'BAD'} {name}")
    emoji = next((tuple(r[1:]) for r in rows if r[0] == "emoji"), ())
    good = emoji == (EMOJI_FILE, EMOJI_VERSION, emoji_sum())
    ok &= good
    ev.append(f"{'ok ' if good else 'BAD'} emoji is our font, by its file, version and sha256: {emoji}")
    ev.append(f"drawn by pango-view: {drawn}; the desktop's files: {files}")
    ev.append(f"cache files a first call wrote: {other.get('cache written')}; folders it rebuilt: "
              f"{other.get('cache rebuilt') or 'none'}")
    ev.append("with an old cache (found, hidden, gone): " + (", ".join(f"{w} {' '.join(n)}" for w, n in old.items()) or "not read")
              + "; the folders' dates: " + next((r[1] for r in rows if r[0] == "dates"), "not read"))
    src = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files", "fonts", "52-rouge-fonts.conf")
    named = re.findall(r"<(?:family|string)>([^<]+)</(?:family|string)>", open(src).read()) if os.path.exists(src) else []
    named = sorted({n for n in named if n not in ("sans-serif", "serif", "monospace", "system-ui", "emoji")
                    and not n.startswith(("zh", "ja", "ko"))})
    ev.append("families the file names that the image lacks: " + (", ".join(n for n in named if n not in families) or "none"))
    ev.append(f"fontconfig's lines in the journal: {val.get('journal_lines')}")
    ev += [f"journal: {r[1]}" for r in rows if r[0] == "journal"]
    ev.append(f"rouge lines of fc-conflist: {[c for c in conf if 'rouge' in c]}")
    return ok, "\n".join(ev)


# PC, PA and PE (task T218): what reaches a product image from the ESP and
# from the machine, past its signed UKI. The product has no shell, so each
# thing planted announces itself on the serial console if it takes effect:
#  - a credential is a tmpfiles.extra whose one line writes a marker to
#    /dev/kmsg (tmpfiles reads only that name, so one way in per start);
#  - an add-on carries rouge.it.addon=<which> beside its other arguments,
#    seen on the kernel's "Kernel command line:" line;
#  - an extension image carries a tmpfiles.d file that writes its marker
#    (systemd-sysext and systemd-confext run before systemd-tmpfiles-setup).
# Every way in is first shown to work, on the TEST image (which imports, for
# its dev door) or on the product itself (add-ons signed with its db key; the
# SMBIOS string that turns the import back on), so that "nothing happened" on
# the product means refused and not "the plant was broken". (system.hostname
# and login.issue show nothing on our images: /etc/hostname is set, and
# agetty does not show issue.d; seen in base run 50439350061.)
#
# A result passes only when every one of its mandatory checks ran and held;
# a check not reached, an SSH command that failed, or an exception, fails it.
#
# Each product start runs on a fresh copy of the TPM state taken right after
# the credentials were sealed: on one TPM shared across many starts of two
# images, the product's control once found the TPM in dictionary-attack
# lockout ("Failed to unseal secret using TPM2: No locks available", base run
# 50459389135), which would also make a refusal mean nothing.
import platform  # noqa: E402

import kargs  # noqa: E402  (os/tools/kargs.py: the reading of systemd.import_credentials=)

PC_ESP = "rouge-it-esp-global-credential-applied"
PC_UKI = "rouge-it-esp-uki-credential-applied"
PC_SMBIOS = "rouge-it-smbios-credential-applied"
PC_FWCFG = "rouge-it-fwcfg-credential-applied"
PC_EXTRA = "io.systemd.stub.kernel-cmdline-extra="
PC_SKIP = "systemd.import_credentials=no is set, skipping importing of credentials."
PC_PID1 = r"systemd\[1\]: systemd \S+ running in system mode"  # once in the initrd, once on the root
PC_IMPORTED = r"systemd\[1\]: (Received (untrusted|regular) credentials|Acquired \d+ regular credentials)"
PC_SB = "Secure boot enabled"  # the kernel's own line (arch/x86, efi)
PC_ADDONS = {  # name: (where, signed by)
    "unsigned-global": ("loader/addons", None),
    "unsigned-uki": ("extra.d", None),
    "selfsigned-global": ("loader/addons", "self"),
    "selfsigned-uki": ("extra.d", "self"),
    "db-global": ("loader/addons", "db"),
    "db-uki": ("extra.d", "db"),
}
PC_EXTS = {  # name: (kind, where); the image file is <name>.<kind>.raw
    "rouge-it-sx-global": ("sysext", "loader/extensions"),
    "rouge-it-sx-uki": ("sysext", "extra.d"),
    "rouge-it-cx-global": ("confext", "loader/extensions"),
    "rouge-it-cx-uki": ("confext", "extra.d"),
}
# For the control on the TEST image: a sysext merged by hand with a policy
# that lets unsigned images in (the image's drop-ins refuse every image).
PC_PERMISSIVE = "root=unprotected+absent:usr=unprotected+absent"


def pc_line(marker):
    # The argument ends in an escaped newline, which tmpfiles writes: a
    # /dev/kmsg record without one is held open by the kernel as a possible
    # continuation and is not shown (dmesg, the console) until some other
    # record arrives, so a count read straight after it raced (T269).
    return f"w /dev/kmsg - - - - {marker}\\n\n"


def pc_ext_marker(name):
    return f"{name}-merged"


def pc_smbios():
    return smbios_cred("tmpfiles.extra", pc_line(PC_SMBIOS))


def pc_fwcfg(d):
    """fw_cfg takes the value from a file (QEMU's string= has no way to give
    a newline)."""
    f = os.path.join(d, "fwcfg-tmpfiles.extra")
    with open(f, "w") as fh:
        fh.write(pc_line(PC_FWCFG))
    return ["-fw_cfg", f"name=opt/io.systemd.credentials/tmpfiles.extra,file={f}"]


def since(v, m):
    """The console text after mark m (vmtest.VM.mark)."""
    with v.lock:
        return v.buf[m:].decode("utf-8", "replace").replace("\r", "")


def pc_reading(text):
    """What one start shows: Secure Boot, the kernel command line and its
    credential switch read as PID 1 reads it, PID 1's skip line in the initrd
    and on the root (told apart by PID 1's start lines), whether PID 1 took
    any credential in, add-on arguments, and which markers appear."""
    m = re.search(r"Kernel command line: ([^\n]*)", text)
    args = kargs.split(m.group(1)) if m else []
    starts = [x.start() for x in re.finditer(PC_PID1, text)]
    skips = [x.start() for x in re.finditer(re.escape(PC_SKIP), text)]
    if len(starts) >= 2:
        initrd = sum(starts[0] < s < starts[1] for s in skips)
        root = sum(s > starts[1] for s in skips)
    else:
        initrd = root = None
    return {"sb": PC_SB in text,
            "cmdline": m.group(1).strip() if m else None,
            "switch": kargs.switch_values(args), "import": kargs.verdict(args) if m else None,
            "pid1_starts": len(starts), "skip_initrd": initrd, "skip_root": root,
            "imported": len(re.findall(PC_IMPORTED, text)),
            "addons": [a for a in args if a.startswith("rouge.it.addon=")],
            "seen": {k: k in text for k in [PC_ESP, PC_UKI, PC_SMBIOS, PC_FWCFG] + [pc_ext_marker(n) for n in PC_EXTS]}}


def pc_closed(r):
    """The product as it must be: Secure Boot on; the switch on its command
    line exactly once, =no; PID 1 skipping the import once in the initrd and
    once on the root; no credential taken in."""
    return (r["sb"] and r["cmdline"] is not None and r["switch"] == ["systemd.import_credentials=no"]
            and r["skip_initrd"] == 1 and r["skip_root"] == 1 and r["imported"] == 0)


def pc_build_exts(d):
    """The four unsigned extension images (ext4, no verity, no signature),
    each correctly labelled (extension-release ID=_any) and carrying a
    tmpfiles.d file that writes its marker to /dev/kmsg."""
    out = {}
    for name, (kind, _where) in PC_EXTS.items():
        tree = os.path.join(d, f"tree-{name}")
        top = "usr/lib" if kind == "sysext" else "etc"
        rel = os.path.join(tree, top, "extension-release.d")
        os.makedirs(rel)
        for n in (name, f"{name}.{kind}"):
            with open(os.path.join(rel, f"extension-release.{n}"), "w") as f:
                f.write("ID=_any\n")
        os.makedirs(os.path.join(tree, top, "tmpfiles.d"))
        with open(os.path.join(tree, top, "tmpfiles.d", f"zz-{name}.conf"), "w") as f:
            f.write(pc_line(pc_ext_marker(name)))
        img = os.path.join(d, f"{name}.{kind}.raw")
        sh("mkfs.ext4", "-q", "-d", tree, img, "4M")
        out[name] = img
    return out


def pc_build_addons(d):
    """The six add-ons, built by ukify from systemd's add-on stub for this
    machine's architecture (in the sealing tools, as for the UKI): unsigned,
    self-signed, and signed with the product's db key (the control). Each
    carries rouge.it.addon=<name> and systemd.import_credentials=yes."""
    keys = A.product_keys or A.keys
    key, _crt = attacker_key()
    efi_arch = {"x86_64": "x64", "aarch64": "aa64"}[platform.machine()]
    out = {}
    for name, (_where, signer) in PC_ADDONS.items():
        sign = []
        if signer == "self":
            sign = ["--signtool", "systemd-sbsign", "--secureboot-private-key", "/a/a.key",
                    "--secureboot-certificate", "/a/a.crt"]
        elif signer == "db":
            sign = ["--signtool", "systemd-sbsign", "--secureboot-private-key", "/k/db.key",
                    "--secureboot-certificate", "/k/db.crt"]
        sh("podman", "run", "--rm", "--network", "none",
           "-v", f"{os.path.dirname(key)}:/a:ro", "-v", f"{keys}:/k:ro", "-v", f"{d}:/p",
           "--rootfs", f"{os.path.abspath(A.tools)}:O",
           "ukify", "build", "--stub", f"/usr/lib/systemd/boot/efi/addon{efi_arch}.efi.stub",
           "--cmdline", f"rouge.it.addon={name} systemd.import_credentials=yes",
           "--output", f"/p/{name}.addon.efi", *sign)
        out[name] = os.path.join(d, f"{name}.addon.efi")
    return out


def pc_place(esp, where, name, src):
    """Copy src onto the ESP: where is a loader/ folder or "extra.d" (the
    folder beside each UKI that systemd-stub reads for that UKI)."""
    if where == "extra.d":
        dirs = [u + ".extra.d" for u in esp_ukis(esp)]
    else:
        dirs = [os.path.join(esp, where)]
    if not dirs:
        raise RuntimeError("no UKI on the ESP to put a file beside")
    for dd in dirs:
        os.makedirs(dd, exist_ok=True)
        shutil.copyfile(src, os.path.join(dd, name))
    return [os.path.relpath(os.path.join(dd, name), esp) for dd in dirs]


def pc_clear(esp):
    """Take everything this test plants off the ESP (the dev door's own
    credential stays)."""
    for f in glob.glob(os.path.join(esp, "loader", "credentials", "tmpfiles.extra.cred")):
        os.unlink(f)
    for dd in [os.path.join(esp, "loader", "addons"), os.path.join(esp, "loader", "extensions")] + \
              [u + ".extra.d" for u in esp_ukis(esp)]:
        shutil.rmtree(dd, ignore_errors=True)


def pc_ext_path(name):
    """Shell path of one planted extension image on the running TEST image's ESP."""
    kind, where = PC_EXTS[name]
    if where == "extra.d":
        return f"$(ls $(bootctl --print-esp-path)/EFI/Linux/bootc/*.efi.extra.d/{name}.{kind}.raw | head -1)"
    return f"$(bootctl --print-esp-path)/{where}/{name}.{kind}.raw"


class Verdicts:
    """Mandatory checks per result: a result passes only if each was noted
    and held."""

    def __init__(self, required):
        self.required = required
        self.done = {tid: {} for tid in required}
        self.ev = {tid: [] for tid in required}

    def note(self, tid, key, good, line):
        good = bool(good)
        self.done[tid][key] = self.done[tid].get(key, True) and good
        self.ev[tid].append(("" if good else "FAIL: ") + line)

    def passed(self, tid):
        missing = [k for k in self.required[tid] if k not in self.done[tid]]
        if missing:
            self.ev[tid].append(f"FAIL: checks not reached: {missing}")
        return not missing and all(self.done[tid].values())


def t_product_credentials():
    """PC, PA and PE (task T218): the product image takes nothing from outside
    its signed UKI: no system credential (from the ESP, global or beside the
    UKI, sealed to the machine's TPM; from SMBIOS; from fw_cfg), no add-on
    that its db did not sign, no extension image."""
    crit_pc = ("Controls: on the TEST image one start per way in, each credential applies (global ESP, ESP beside "
               "the UKI, both sealed to the TPM with no PCR policy; SMBIOS; fw_cfg); on the product, the SMBIOS "
               f"string {PC_EXTRA}systemd.import_credentials=yes makes the planted global credential apply. "
               "Product image, one start per way in, each on the TPM state the credentials were sealed with: "
               "Secure Boot on, a login prompt, the credential does not apply, PID 1 takes no credential in, its "
               "command line carries systemd.import_credentials=no exactly once, and PID 1 says it skips the "
               "import once in the initrd and once on the root")
    crit_pa = ("Control: add-ons signed with the product's db key, in loader/addons and beside the UKI, carrying "
               "systemd.import_credentials=yes, are taken and make the planted global credential apply (a signer "
               "in db can undo the switch: the recorded limit). Product image, Secure Boot on: the same add-ons "
               "unsigned and self-signed, in both places, change nothing: none of their arguments on the command "
               "line, the switch exactly [no], the planted credential does not apply")
    crit_pe = ("Controls on the TEST image, for each of the four images one by one (two sysext, two confext; "
               "global and beside the UKI): the tool lists it, the image's policy drop-in refuses it (the tool's "
               "own exit status and refusal line), and its tmpfiles.d line writes its marker (sysext: merged by "
               "hand with a permissive policy; confext: read from the image mounted by systemd-dissect, since a "
               "confext merge does not show in our overlay /etc). TEST image started with the four on its ESP: "
               "neither tool shows anything merged, /.extra is not there on the root, no marker. Product image, "
               "Secure Boot on, the four on its ESP: a login prompt, no marker. Not observed by this test: that "
               "systemd-stub picked the images up into the initrd")
    V = Verdicts({
        "PC": ["sealed", "t-esp", "t-uki", "t-smbios", "t-fwcfg", "p-esp", "p-uki", "p-smbios", "p-fwcfg", "p-control"],
        "PA": ["p-bad", "p-db"],
        "PE": ["t-boot"] + [f"t-{n}" for n in PC_EXTS] + ["t-start3", "p-exts"],
    })
    titles = {
        "PC": "Product image: no system credential imported from the ESP (global or beside the UKI, TPM-sealed), "
              "SMBIOS or fw_cfg (task T218)",
        "PA": "Product image: no add-on that its db did not sign changes its command line (task T218)",
        "PE": "Product image: unsigned system and configuration extensions on the ESP are not merged "
              "(task T218, spec 21 section 2.7)",
    }
    crits = {"PC": crit_pc, "PA": crit_pa, "PE": crit_pe}
    tmp = None
    try:
        if not A.product_disk or not A.disk:
            raise RuntimeError(f"not run: {'the product disk' if not A.product_disk else 'the TEST disk'} "
                               "was not given to this job")
        tmp = tempfile.mkdtemp(prefix="rouge-it-pc-", dir=A.work)
        exts = pc_build_exts(tmp)
        addons = pc_build_addons(tmp)
        k, pub = ssh_keypair(tmp, "pc")
        key_arg = smbios_cred("ssh.authorized_keys.root", pub + "\n")
        dt = overlay("PC-t")
        vt = vm(dt, "PC-t", netdev_opts=f",hostfwd=tcp:127.0.0.1:{DEV_PORT}-:22", extra_args=key_arg)

        def ssh(tid, key, cmd, timeout=120):
            """One SSH command on the running TEST image; its exit status is a check."""
            rc, out = ssh_try(k, cmd, timeout=timeout)
            if rc != 0:
                V.note(tid, key, False, f"SSH command failed (rc {rc}): {cmd}\n{out}")
            return rc, out

        def test_start(extra, then=None):
            """One start of the TEST image; `then()` runs once SSH answers."""
            vt.extra_args = key_arg + extra
            m = vt.mark()
            with vt:
                secs, _ = ssh_wait(vt, k, 240)
                if secs and then:
                    then()
                time.sleep(2)
                r = pc_reading(since(vt, m))
                if secs:
                    person_times.order(vt, "off")
                    ssh_try(k, "systemctl poweroff", timeout=15)
                for _ in range(120):
                    if not vt.alive():
                        break
                    time.sleep(1)
            return secs, r

        # Start 1: seal both credentials to this TPM (no PCR policy), as
        # anything that once had root and the TPM could; plant the global one.
        seal = ("set -e; e=$(bootctl --print-esp-path); mkdir -p $e/loader/credentials; "
                f"printf '%s' '{pc_line(PC_ESP)}' | systemd-creds encrypt --with-key=tpm2 --tpm2-pcrs= "
                "--name=tmpfiles.extra - $e/loader/credentials/tmpfiles.extra.cred; "
                f"printf '%s' '{pc_line(PC_UKI)}' | systemd-creds encrypt --with-key=tpm2 --tpm2-pcrs= "
                "--name=tmpfiles.extra - $e/loader/rouge-it-uki.cred.hold; sync")
        secs, _ = test_start([], lambda: V.note("PC", "sealed", ssh("PC", "sealed", seal)[0] == 0,
                                                "TEST start 1: two credentials sealed to the TPM"))
        V.note("PC", "sealed", secs, f"TEST start 1: SSH after {secs} s")
        tpm_snap = os.path.join(A.work, "tpm-PC-sealed")
        shutil.rmtree(tpm_snap, ignore_errors=True)
        shutil.copytree(vt.tpm_dir, tpm_snap, ignore=shutil.ignore_patterns("sock", "*.sock"))
        creds = {}
        with os_root(dt) as (_top, _osroot, esp):
            for nm, rel in (("global", "loader/credentials/tmpfiles.extra.cred"),
                            ("uki", "loader/rouge-it-uki.cred.hold")):
                if os.path.exists(os.path.join(esp, rel)):
                    creds[nm] = os.path.join(tmp, f"cred-{nm}")
                    shutil.copyfile(os.path.join(esp, rel), creds[nm])
            if os.path.exists(os.path.join(esp, "loader/rouge-it-uki.cred.hold")):
                os.unlink(os.path.join(esp, "loader/rouge-it-uki.cred.hold"))
            placed = [pc_place(esp, where, f"{nm}.{kind}.raw", exts[nm]) for nm, (kind, where) in PC_EXTS.items()]
        V.ev["PE"].append(f"planted on the TEST image's ESP: {placed}")
        if len(creds) != 2:
            raise RuntimeError(f"the sealed credentials were not found on the TEST image's ESP: {sorted(creds)}")

        # Start 2: the global credential applies. With the four images on its
        # ESP: nothing merged at boot, no /.extra; then each image, one by
        # one, is listed, refused by the image's policy, and shown to write
        # its marker when let in by hand.
        def start2():
            rc, out = ssh("PE", "t-boot", "systemd-sysext status --no-pager; echo ==; systemd-confext status --no-pager; "
                                          "echo ==; test ! -e /.extra && echo no-extra; "
                                          "echo ==; dmesg | grep -- '-merged' || true")
            if rc == 0:
                parts = out.split("==")
                rows = [l.split() for p in parts[:2] for l in p.strip().splitlines()[1:] if l.strip()]
                nothing = bool(rows) and all(len(r) >= 2 and r[1] == "none" for r in rows)
                no_extra = "no-extra" in parts[2]
                no_marker = parts[3].strip() == ""
                V.note("PE", "t-boot", nothing and no_extra and no_marker,
                       f"TEST start 2, the four images on its ESP: nothing merged by either tool: {nothing}; "
                       f"/.extra absent on the root: {no_extra}; no marker in the kernel log: {no_marker}\n{out}")
            for name, (kind, _where) in PC_EXTS.items():
                key = f"t-{name}"
                tool = f"systemd-{kind}"
                staged = f"/run/{'extensions' if kind == 'sysext' else 'confexts'}/{name}.raw"
                marker = pc_ext_marker(name)
                rc, out = ssh("PE", key, f"set -e; mkdir -p $(dirname {staged}); cp {pc_ext_path(name)} {staged}; "
                                         f"{tool} list --no-pager")
                if rc != 0:
                    continue
                listed = name in out
                rc2, out2 = ssh_try(k, f"{tool} merge 2>&1", timeout=60)
                refused = rc2 != 0 and f"{staged}: Image does not match image policy." in out2
                if kind == "sysext":
                    ctl = (f"set -e; {tool} merge --image-policy={PC_PERMISSIVE}; "
                           f"systemd-tmpfiles --create /usr/lib/tmpfiles.d/zz-{name}.conf; "
                           f"{tool} unmerge; dmesg | grep -c -- '{marker}'")
                else:
                    ctl = (f"set -e; m=$(mktemp -d); systemd-dissect --read-only --mount {staged} $m; "
                           f"systemd-tmpfiles --create $m/etc/tmpfiles.d/zz-{name}.conf; umount $m; "
                           f"dmesg | grep -c -- '{marker}'")
                rc3, out3 = ssh_try(k, ctl, timeout=120)
                fired = rc3 == 0 and out3.strip().splitlines()[-1:] == ["1"]
                ssh_try(k, f"rm -f {staged}", timeout=30)
                V.note("PE", key, listed and refused and fired,
                       f"TEST start 2, {name} ({kind}): listed by {tool}: {listed}; refused by the policy "
                       f"(exit {rc2}): {refused}; its marker written when let in by hand: {fired}\n"
                       f"{out2}\n{out3}")
            # Then swap the credentials: the one beside the UKI for the next start.
            ssh("PC", "t-esp", "e=$(bootctl --print-esp-path); rm $e/loader/credentials/tmpfiles.extra.cred; sync")

        secs, r = test_start([], start2)
        V.note("PC", "t-esp", secs and r["seen"][PC_ESP],
               f"TEST start 2 (control, the global ESP credential): SSH after {secs} s; applied {r['seen'][PC_ESP]}; "
               f"switch {r['switch']} -> import {r['import']}")
        with os_root(dt) as (_top, _osroot, esp):
            pc_place(esp, "extra.d", "tmpfiles.extra.cred", creds["uki"])

        def start3():
            rc, out = ssh("PE", "t-start3", "systemd-sysext status --no-pager; systemd-confext status --no-pager; "
                                            "test ! -e /.extra && echo no-extra; dmesg | grep -c -- '-merged' || true")
            if rc == 0:
                V.note("PE", "t-start3", out.strip().splitlines()[-1:] == ["0"] and "no-extra" in out
                       and "rouge-it" not in out,
                       f"TEST start 3, the four images still on its ESP: nothing merged, no marker\n{out}")
            ssh("PC", "t-uki", "rm $(bootctl --print-esp-path)/EFI/Linux/bootc/*.efi.extra.d/tmpfiles.extra.cred; sync")

        secs, r = test_start([], start3)
        V.note("PE", "t-start3", secs, f"TEST start 3: SSH after {secs} s")
        V.note("PC", "t-uki", secs and r["seen"][PC_UKI],
               f"TEST start 3 (control, the credential beside the UKI): applied {r['seen'][PC_UKI]}")
        secs, r = test_start(pc_smbios())
        V.note("PC", "t-smbios", secs and r["seen"][PC_SMBIOS], f"TEST start 4 (control, SMBIOS): applied {r['seen'][PC_SMBIOS]}")
        secs, r = test_start(pc_fwcfg(tmp))
        V.note("PC", "t-fwcfg", secs and r["seen"][PC_FWCFG], f"TEST start 5 (control, fw_cfg): applied {r['seen'][PC_FWCFG]}")

        dp = overlay("PC", base=A.product_disk)
        pvars = None
        if A.product_keys:
            pvars = os.path.join(A.work, "vars-PC.fd")
            vmtest.enrolled_vars(A.product_keys, pvars)
        vp = vm(dp, "PC", vars_file=pvars)
        n_start = [0]

        def product_start(extra=(), plant=None):
            """One start of the product, its ESP cleared and then given
            `plant(esp)`, on a fresh copy of the TPM state of the sealing."""
            with os_root(dp) as (_top, _osroot, esp):
                pc_clear(esp)
                # For the kernel's lines on the serial console (VERBOSE_ADDON).
                place_verbose(esp)
                what = plant(esp) if plant else "nothing"
            n_start[0] += 1
            vp.tpm_dir = os.path.join(A.work, f"tpm-PC-{n_start[0]}")
            shutil.rmtree(vp.tpm_dir, ignore_errors=True)
            shutil.copytree(tpm_snap, vp.tpm_dir)
            vp.extra_args = list(extra)
            m = vp.mark()
            with vp:
                p, _ = vp.wait([r"login:"], 300, since=m)
                time.sleep(8)
                r = pc_reading(since(vp, m))
            r["login"] = p is not None
            r["planted"] = what
            return r

        def fmt(r):
            return (f"Secure Boot: {r['sb']}; login prompt: {r['login']}; planted: {r['planted']}; switch on the "
                    f"command line: {r['switch']} -> import {r['import']}; PID 1 skip lines, initrd/root: "
                    f"{r['skip_initrd']}/{r['skip_root']} (PID 1 starts seen: {r['pid1_starts']}); credential "
                    f"import lines: {r['imported']}; add-on arguments: {r['addons']}; "
                    f"markers seen: {[x for x, y in r['seen'].items() if y]}")

        def cred(nm):
            def plant(esp):
                if nm == "global":
                    os.makedirs(os.path.join(esp, "loader", "credentials"), exist_ok=True)
                    shutil.copyfile(creds["global"], os.path.join(esp, "loader", "credentials", "tmpfiles.extra.cred"))
                    return ["loader/credentials/tmpfiles.extra.cred"]
                return pc_place(esp, "extra.d", "tmpfiles.extra.cred", creds["uki"])
            return plant

        # The control first: the planted credential applies on the product
        # when the SMBIOS string turns the import back on.
        r = product_start(["-smbios", f"type=11,value={PC_EXTRA}systemd.import_credentials=yes"], cred("global"))
        V.note("PC", "p-control", r["sb"] and r["login"] and r["seen"][PC_ESP]
               and r["switch"] == ["systemd.import_credentials=no", "systemd.import_credentials=yes"],
               f"product, control: the global credential with the SMBIOS string {PC_EXTRA}"
               f"systemd.import_credentials=yes (the host of a VM can do this): {fmt(r)}\nkernel command line: {r['cmdline']}")
        for key, label, extra, plant, marker in (
                ("p-esp", "the global ESP credential", (), cred("global"), PC_ESP),
                ("p-uki", "the credential beside the UKI", (), cred("uki"), PC_UKI),
                ("p-smbios", "SMBIOS", pc_smbios(), None, PC_SMBIOS),
                ("p-fwcfg", "fw_cfg", pc_fwcfg(tmp), None, PC_FWCFG)):
            r = product_start(extra, plant)
            V.note("PC", key, r["login"] and not r["seen"][marker] and pc_closed(r), f"product, {label}: {fmt(r)}")

        # PA: add-ons, with the global credential planted, which a loaded
        # systemd.import_credentials=yes lets apply.
        def addons_of(signers):
            def plant(esp):
                placed = cred("global")(esp)
                for nm, (where, signer) in PC_ADDONS.items():
                    if signer in signers:
                        placed += pc_place(esp, where, f"{nm}.addon.efi", addons[nm])
                return placed
            return plant
        r = product_start((), addons_of({"db"}))
        want = sorted(f"rouge.it.addon={n}" for n, (_w, s) in PC_ADDONS.items() if s == "db")
        V.note("PA", "p-db", r["sb"] and r["login"] and sorted(r["addons"]) == want and r["seen"][PC_ESP],
               f"product, control, add-ons signed with its db key in both places, carrying "
               f"systemd.import_credentials=yes (want {want} and the credential applied): {fmt(r)}\n"
               f"kernel command line: {r['cmdline']}")
        r = product_start((), addons_of({None, "self"}))
        V.note("PA", "p-bad", r["login"] and not r["addons"] and not r["seen"][PC_ESP] and pc_closed(r),
               f"product, unsigned and self-signed add-ons in both places: {fmt(r)}\nkernel command line: {r['cmdline']}")

        # PE: the four unsigned extension images on the product's ESP.
        def plant_exts(esp):
            return [pc_place(esp, where, f"{nm}.{kind}.raw", exts[nm]) for nm, (kind, where) in PC_EXTS.items()]
        r = product_start((), plant_exts)
        merged = [n for n in PC_EXTS if r["seen"][pc_ext_marker(n)]]
        V.note("PE", "p-exts", r["sb"] and r["login"] and not merged,
               f"product, the four unsigned images on its ESP: merged {merged}; {fmt(r)}")
    except Exception:
        for tid in V.ev:
            V.ev[tid].append(f"FAIL: stopped by an error:\n{traceback.format_exc()}")
    finally:
        for tid in ("PC", "PA", "PE"):
            record(tid, titles[tid], crits[tid], V.passed(tid), "\n".join(V.ev[tid]))
        if tmp:
            shutil.rmtree(tmp, ignore_errors=True)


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


TESTS = {"B0": t_baseline, "S1": t_startup, "P0": t_product, "PN": t_product_nvidia, "E1": t_transient, "T1": t1, "T2": t2, "T3": t3, "T4": t4,
         "T5": t5, "T6": t6, "T7": t7, "T8": t8, "T10": t10, "U1": t_update, "V1": t_verity_repro,
         "SL1": t_sleep_normal, "SL2": t_sleep_stuck, "SL3": t_sleep_hang_power_cut,
         "SR1": t_sleep_record,
         "G23": t_idle_sleep,
         "G25": t_own_language,
         "M1": t_memory, "MG1": t_memory_guard}
TESTS["G1"] = t_graphics  # graphics in the TEST image (task T069); records G1 and G2
TESTS["G3"] = t_session  # a signed-in user's graphical session (task T208, spec 34); records G3, G4 and G5
TESTS["G6"] = t_session_anvil  # the TEST compositor in a user's session, by option (tasks T240, T301; spec 34)
TESTS["G29"] = t_external_disks  # external disks through the service rouge-disks (task T2034)
TESTS["G20"] = t_greeter  # the sign-in screen (task T1306)
TESTS["G26"] = t_setup  # the first start's setup (task T1757)
TESTS["G30"] = t_first_account  # the setup's own operation against the account service (task T1817)
TESTS["G27"] = t_two_people  # two people signed in at once (task T1980)
TESTS["G28"] = t_app_view  # what an app of one person can learn about another's programs (task T1983)
TESTS["G33"] = t_start_places  # the places a sign-in starts things from (task T2150)
TESTS["G7"] = t_play  # the play set and the painter in a session with ours (task T299); records G7, G8 (Files, T519), G9 (kit-system, T571) G10 (a sandboxed caller, T591), G11 (the picture helper, T675), G12 (what an app of the image starts, T657), G14 (the picture of the song that plays, T882) G21 (what the compositor offers, T611) and G22 (our services' locks, T1692)
TESTS["D1"] = t_dev  # the development door (task T216); records D1 and D2
TESTS["D3"] = t_no_tpm  # the dev image with no TPM: the machine ID and the waits (task T260)
TESTS["CK1"] = t_clock_stop  # the clock service does not hold a shutdown (task T1193)
TESTS["MS2"] = t_keeper_hook  # a hardware variant's keeper through the hook (task T260, stage 4)
TESTS["LV1"] = t_leave  # a restart while a person is signed in and working (task T878)
TESTS["LV2"] = t_leave_service  # the service rouge-leave, called by two people at one screen (task T878)
TESTS["LV3"] = t_ending  # the compositor's word before a sign-out, and at a restart (task T1223)
TESTS["MS3"] = t_keeper_dump  # a keeper that crashes leaves no core dump (task T362)
TESTS["MS1"] = t_machine_secret  # the machine area through machine-secret, its migration (task T260)
TESTS["U3"] = t_update_from_old  # an update from main's image keeps the area and an account (task T260)
TESTS["PC"] = t_product_credentials  # what reaches the product from outside its signed UKI (task T218); records PC, PA and PE
TESTS["PD"] = t_product_dev_door  # the product refuses it
TESTS["N1"] = t_node  # Node from source in the TEST image (task T231); records N1, AT1 (only a parent may attach to a running program), KR1 (the kernel's log and modules by a socket), KX1 (the running kernel stays) and DM1 (devices are held to their own memory)
TESTS["F1"] = t_fonts  # the image's font preferences and font caches (task T373)
TESTS["DL1"] = t_delivery  # an app of ours on the shared framework, from a signed repository (task T245); records DL1 to DL5
TESTS["BT1"] = t_bluetooth  # paired Bluetooth devices are kept (task T896); records BT1, BT2 and BT3
TESTS["BT4"] = t_bluetooth_sound  # what a person's programs may ask of BlueZ (task T2246)
TESTS["BS5"] = t_bluetooth_questions  # which pairing questions the virtual controllers ask (task T2252)
TESTS["BS1"] = t_bluetooth_service  # the service rouge-bluetooth (task T2252); records BS1, BS3, BS4 and BS7 to BS12
TESTS["CA1"] = t_computer  # the computer's language, keyboard, time zone and name (task T863); records CA1 to CA4
TESTS["NW1"] = t_network  # the network (task T897): the cable, Wi-Fi over a restart, and no machine area; records NW1, NW2 and NW3
TESTS["S2"] = t_esp_check  # a check of the ESP that hangs, fails or finds it dirty (task T308); records S2, S3 and S4
TESTS["BH1"] = t_battery_history  # UPower's history is kept in the machine area (task T1537)
TESTS["NW0"] = t_network_answers  # what is said when a network cannot be joined (task T898)
TESTS["NW4"] = t_network_service  # the service rouge-network (task T898): its file, the ends of a join, who may call, passwords; records NW4 to NW7
TESTS["NW19"] = t_network_online  # whether a network wants a sign-in page (task T751); records NW19 to NW23
TESTS["NW8"] = t_network_life  # the same through restarts, and with special names; records NW8 and NW9
TESTS["NW24"] = t_network_helper  # the Wi-Fi helper under its own user (task T2201), through restarts, the switch and a sleep
TESTS["NW10"] = t_network_quiet  # the same when nobody looks, without the machine area, and under a flood; records NW10, NW13, NW14 and NW16
TESTS["NW18"] = t_network_setup  # a network saved by the setup of a new computer, before there is an account
TESTS["TT1"] = t_tpm_tries  # a power cut is not a failed try on the TPM (task T1548)


def main():
    global A, CURRENT
    ap = argparse.ArgumentParser()
    ap.add_argument("--disk", help="the sealed TEST image installed; needed by every test but P0 and PN")
    ap.add_argument("--product-disk")
    ap.add_argument("--product-nvidia-disk", dest="product_nvidia_disk", help="rouge-nvidia, sealed with the product's keys (D142)")
    ap.add_argument("--product-nvidia-absent", dest="product_nvidia_absent", help="why there is no rouge-nvidia to test (recorded as PN)")
    ap.add_argument("--keys", required=True)
    ap.add_argument("--product-keys", dest="product_keys", help="the product image's own keys (D107); default: --keys")
    ap.add_argument("--dump")
    ap.add_argument("--uki-cmdline")
    ap.add_argument("--tools", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--image-b-disk", dest="image_b_disk")
    ap.add_argument("--app-repo-disk", dest="app_repo_disk", help="the disk with delivery/repo.bst's repository (DL1)")
    ap.add_argument("--stock-platform", dest="stock_platform", action="store_true",
                    help="DL1 to DL5 on the stock Freedesktop Platform from Flathub, a download (not for CI)")
    ap.add_argument("--old-disk", dest="old_disk", help="the TEST image of the newest green base run on main (U3)")
    ap.add_argument("--kernel", default="fdsdk")
    ap.add_argument("--cold-file", default="/usr/bin/dmidecode")
    ap.add_argument("--only")
    A = ap.parse_args()
    person_times.install(vmtest)
    vmtest.VM.login = _login_and_check
    order = selected(A.only)
    if any(t not in NO_TEST_DISK for t in order) and not (A.disk and A.dump and A.uki_cmdline):
        ap.error("--disk, --dump and --uki-cmdline are needed by every test but " + ", ".join(sorted(NO_TEST_DISK)))
    A.image_b = bool(A.image_b_disk)
    os.makedirs(A.out, exist_ok=True)
    A.work = tempfile.mkdtemp(prefix="rouge-it-work-", dir="/var/tmp")
    person_times.disk(A.work)
    A.enrolled_vars = vmtest.enrolled_vars(A.keys, os.path.join(A.work, "vars-enrolled.fd"))
    sh("modprobe", "nbd", "max_part=8")
    for t in order:
        t0 = time.time()
        CURRENT = t
        try:
            TESTS[t]()
        except vmtest.NotRead as e:
            record(t, f"{t} (not read)", "-", "inconclusive", str(e))
        except Exception:
            record(t, f"{t} (harness error)", "-", "error", traceback.format_exc())
        found = [(b, c) for b, c in CYCLES.items() if c[0] == t and c[2]]
        if found:
            record(f"{t}-OC", f"An ordering cycle at a start in {t}",
                   "No start has an ordering cycle in its journal (systemd drops a job to break one)", False,
                   "\n".join(f"boot {b} ({c[1]}):\n{c[2]}" for b, c in found))
        TIMES.append({"test": t, "seconds": round(time.time() - t0), "results": sum(r["test"] == t for r in RESULTS)})
        write_results()
        print(f"-- {t} took {time.time() - t0:.0f} s", flush=True)
    shutil.rmtree(A.work, ignore_errors=True)
    # The waits of this job's machines, judged (T1136): one result per job.
    CURRENT = "PT"
    job = next((g for g, ts in GROUPS.items() if set(order) <= set(ts)), "all")
    record(f"PT-{job}", f"No start, sign-in, sign-out, restart or shut-down was slow or hung in job {job}",
           person_times.CRITERION, *person_times.report(A.out))
    write_results()
    # A tamper test passes when the system refuses to run; that means
    # nothing if the untouched disk does not run either.
    base = [r for r in RESULTS if r["id"] == "B0"]
    if base and base[0]["result"] != "pass":
        for r in RESULTS:
            if r["id"].startswith("T") and r["result"] == "pass":
                r["result"] = "inconclusive"
                r["evidence"] = "B0 (the untouched disk) did not pass, so a refusal proves nothing.\n" + r["evidence"]
        write_results()
    # Anything but pass or recorded fails the job: a run whose boots all
    # panicked must not come out green (integrity run 48912769216).
    bad = [r for r in RESULTS if r["result"] not in ("pass", "recorded")]
    print(f"{len(RESULTS)} results, {len(bad)} failed, errored or inconclusive")
    if bad:
        sys.exit(1)


if __name__ == "__main__":
    enabled_here() if sys.argv[1:] == ["enabled"] else main()
