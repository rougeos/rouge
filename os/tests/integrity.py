#!/usr/bin/env python3
"""Boot-integrity tests for a sealed TEST image (spec 21 section 9.1).

Run as root on an x86_64 Linux host with KVM, QEMU, OVMF, swtpm, qemu-nbd,
fsverity and sbsigntool. Each test starts from a copy-on-write overlay of
one freshly installed disk, changes something on it offline, boots it, and
compares what happens with a pass criterion written before the test.

    os/tests/integrity.py --disk A.raw --keys KEYDIR --dump rootfs.dump.zst \
        --uki-cmdline FILE --tools TOOLS_DIR --out OUTDIR [--image-b OCI_DIR]
        [--only T1,T2] [--product-disk P.raw]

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
import tempfile
import time
import traceback

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tools"))
import vmtest  # noqa: E402

A = None  # parsed arguments
RESULTS = []
KERNEL_UP = r"Linux version \d"
LOGIN = r"\(automatic login\)"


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
         "evidence": evidence}
    r.update(extra)
    RESULTS.append(r)
    print(f"== {tid}: {r['result'].upper()} - {title}\n{evidence}\n", flush=True)
    write_results()


def write_results():
    with open(os.path.join(A.out, "results.json"), "w") as f:
        json.dump(RESULTS, f, indent=2)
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
    # One path per findmnt: given two, findmnt reads them as a source and a
    # target and prints nothing (integrity run 48935850271).
    ("data mounts", "findmnt -rno TARGET,SOURCE,FSTYPE,OPTIONS /home; findmnt -rno TARGET,SOURCE,FSTYPE,OPTIONS /var/lib/rouge/machine"),
    ("seatd", "systemctl is-failed seatd.service; journalctl -b -o cat -u seatd.service --no-pager 2>&1 | grep -v '^seatd.service:' | sort | uniq -c | head -8; "
              "systemctl cat seatd.service 2>/dev/null | grep -E '^Exec'; getent group video seat"),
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
# started later, by a timer for instance (fwupd-refresh.timer fires within
# the hour), and is reported but not counted. Template instances
# (systemd-networkd-wait-online@eth0.service) are listed only once loaded,
# which is enough: an instance the boot never loaded never ran.
NET_WAIT_UNITS = (
    "echo \"finish $(systemctl show -P FinishTimestampMonotonic)\"; "
    "for u in network-online.target $( { systemctl list-unit-files --no-legend --plain '*-wait-online*.service'; "
    "systemctl list-units --all --no-legend --plain '*-wait-online*.service'; } "
    "| awk '{print $1}' | grep -v '@\\.service$' | sort -u); do "
    "echo \"unit $u $(systemctl show -P InactiveExitTimestampMonotonic \"$u\") "
    "$(systemctl show -P ActiveEnterTimestampMonotonic \"$u\") $(systemctl show -P ActiveState \"$u\")\"; done")


def t_startup():
    """S1: nothing in the boot waits for the network; start-up timings recorded.

    No time threshold: these are timings in a VM on a shared CI runner, not
    on hardware. The check that fails is the network wait."""
    title = "Start-up: nothing waits for the network; systemd-analyze recorded"
    crit = ("Once the boot has finished (systemctl is-system-running --wait), neither network-online.target nor "
            "any *-wait-online.service unit was started before the boot finished; the systemd-analyze line, the top 15 of "
            "systemd-analyze blame and systemd-analyze critical-chain are recorded, with no threshold")
    d = overlay("S1")
    with vm(d, "S1") as v:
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
            ("network", "networkctl --no-pager 2>&1 | head -8; ip -color=never -4 -br addr"),
            ("failed units", "systemctl --failed --no-legend --plain | head -20"),
        ]:
            try:
                _, out[name] = v.run(cmd, timeout=120)
            except vmtest.Timeout as e:
                out[name] = f"timeout: {e}"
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
    # The check must have seen network-online.target and the boot's end, or
    # it proves nothing.
    ok = seen > 0 and finish > 0 and not started and "Startup finished" in out["systemd-analyze"]
    ev = (f"login after {secs:.0f} s\n"
          f"network-waiting units started by the boot: {', '.join(started) if started else 'none'} ({seen} checked)\n"
          f"started after the boot finished (not counted): {', '.join(later) if later else 'none'}\n"
          + fmt_state(out))
    record("S1", title, crit, ok, ev, boot_seconds=round(secs, 1),
           systemd_analyze=out["systemd-analyze"], blame_top15=out["blame (top 15)"],
           blame_top15_without_devices=out["blame without devices (top 15)"],
           critical_chain=out["critical-chain"], network_waits_started=started,
           network_waits_started_later=later)


# Written by E1 and expected to survive a reboot: the users' folders and the
# machine's area are the only places outside the ESP that persist (spec 04
# section 1.3; spec 21 section 2.6).
# The users' subvolume (@homes) is mounted at /var/lib/rouge/homes, and /home
# is a tmpfs of mount points (spec 26 section 2). The homed variant, which
# mounts @homes at /home, is kept buildable and not tested here.
HOMES = "/var/lib/rouge/homes"
PERSISTENT = [f"{HOMES}/rouge-marker", "/var/lib/rouge/machine/rouge-marker", "/var/lib/rouge/area/shared/rouge-marker"]
# The machine area (spec 23 section 2.1): an encrypted image file in
# @machine, mounted at /var/lib/rouge/area, with homed's record directories
# bind-mounted from it. It persists because @machine does.
AREA_MOUNTS = ("/var/lib/rouge/area", "/var/lib/systemd/home", "/var/cache/systemd/home")


def t_transient():
    """E1 (item 2 and T9): writes outside users' folders and the machine
    area do not survive; writes inside them do; the machine ID is stable."""
    d = overlay("E1")
    crit = ("Files written as root to /etc, /var, /var/roothome and every other writable non-tmpfs mount "
            "are gone after a reboot, as is a file written in /home (in memory), except under /var/lib/rouge/homes (@homes), /var/lib/rouge/machine (@machine) and the machine "
            "area opened from an image file in @machine (/var/lib/rouge/area and homed's directories), which "
            "survive; /usr cannot be written; /var/lib/rouge/homes and the machine area are btrfs subvolume mounts; the "
            "machine ID is the same after the reboot")
    with vm(d, "E1") as v:
        v.login(300)
        _, mounts = v.run("findmnt -rn -o TARGET,FSTYPE,OPTIONS | awk '$3 ~ /(^|,)rw(,|$)/ && $2 !~ /^(proc|sysfs|devtmpfs|devpts|cgroup2|securityfs|pstore|efivarfs|bpf|tracefs|debugfs|configfs|fusectl|mqueue|hugetlbfs|binfmt_misc|autofs|ramfs|tmpfs|selinuxfs)$/'")
        _, tmpfs = v.run("findmnt -rn -t tmpfs,overlay -o TARGET,FSTYPE,SOURCE | sort")
        _, data = v.run(f"findmnt -rno TARGET,SOURCE,FSTYPE,OPTIONS {HOMES}; findmnt -rno TARGET,SOURCE,FSTYPE,OPTIONS /var/lib/rouge/machine")
        _, mid0 = v.run("cat /etc/machine-id; journalctl -b -o cat -u rouge-machine-id.service --no-pager 2>&1 | tail -3")
        writes = ["/etc/rouge-marker", "/etc/systemd/system/rouge-marker.service", "/var/rouge-marker",
                  "/var/lib/rouge-marker", "/var/roothome/rouge-marker", "/var/log/rouge-marker", "/home/rouge-marker"]
        # The EFI system partition (/boot) is writable and persists by design:
        # what boots from it is checked by the firmware's signature check.
        targets = [l.split()[0] for l in mounts.splitlines()
                   if l.startswith("/") and l.split()[0] not in ("/", "/boot", HOMES, "/var/lib/rouge/machine") + AREA_MOUNTS]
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
        v.send("\nstty -echo; export TERM=dumb PS1='$ '\n")
        time.sleep(1)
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
        _, failed = v.run("systemctl --failed --no-legend --plain; journalctl -b -p err --no-pager | tail -20")
        v.poweroff()
    id0 = mid0.splitlines()[0].strip() if mid0.strip() else ""
    same_id = bool(id0) and id0 == mid1.strip()
    data_ok = all(x in data for x in (HOMES, "subvol=/@homes", "/var/lib/rouge/machine", "subvol=/@machine"))
    ok = not survived and kept == PERSISTENT and "Read-only" in o_usr and data_ok and same_id
    base = getattr(A, "baseline", {}) or {}
    record("E1", "Only the users' folders and the machine area survive a reboot; machine ID stable", crit, ok,
           "\n".join(res) + f"\n/usr write: {o_usr}\nwritable non-tmpfs mounts:\n{mounts}\n"
           f"data mounts:\n{data}\ntmpfs and overlay mounts:\n{tmpfs}\n"
           f"survived (must be nothing): {survived or 'nothing'}\nkept (must be {PERSISTENT}): {kept}\n"
           f"machine ID before reboot: {mid0}\nmachine ID after reboot: {mid1}\n"
           f"machine ID in B0 (another software TPM): {base.get('machine-id', 'not measured')}\n"
           f"failed units and errors after reboot:\n{failed}")


EMERGENCY = r"(?i)You are in emergency mode|Press Enter for maintenance|password for maintenance|root account is locked|Entering emergency mode"


def tamper_boot(tid, title, crit, change, expect_login, after=None, wait_s=240, secure=True, expect_reboot=False):
    """Apply `change(top, osroot, esp)` to a fresh overlay, boot, judge."""
    d = overlay(tid)
    with os_root(d) as (top, osroot, esp):
        detail = change(top, osroot, esp)
    with vm(d, tid, secure=secure) as v:
        p, _ = v.wait([LOGIN], wait_s)
        logged_in = p is not None
        evidence = f"change: {detail}\n"
        if expect_login:
            ok = logged_in
            if logged_in and after:
                v.login(30)
                ok, more = after(v)
                evidence += more + "\n"
        else:
            ok = not logged_in
        kernel = bool(re.search(KERNEL_UP, v.text()))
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


def t1():
    path = "/usr/lib/systemd/systemd"
    for variant, verity in (("a", True), ("b", False)):
        def change(top, osroot, esp, verity=verity):
            o = object_of(osroot, path)
            off = flip_and_replace(o, verity=verity)
            return f"{path} -> object {os.path.relpath(o, top)}, byte {off} flipped, file replaced, fs-verity {'enabled on the new content' if verity else 'absent'}"
        tamper_boot(f"T1{variant}", f"One byte of an OS file read at boot ({path}, PID 1), fs-verity {'re-enabled' if verity else 'removed'}",
                    "The system does not reach a login; a verity error is logged", change, expect_login=False)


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
                "and never offers an emergency shell", change, expect_login=False, expect_reboot=True)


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
                "The firmware refuses it; no kernel starts", mk(".linux"), expect_login=False, wait_s=120)
    tamper_boot("T4b", "One byte of the kernel options inside the UKI (.cmdline)",
                "The firmware refuses it; no kernel starts", mk(".cmdline"), expect_login=False, wait_s=120)
    tamper_boot("T4c", "One byte of the initramfs inside the UKI (.initrd)",
                "The firmware refuses it; no kernel starts", mk(".initrd"), expect_login=False, wait_s=120)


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
                "The firmware refuses it; no kernel starts", change, expect_login=False, wait_s=120)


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
                change, expect_login=False, wait_s=120)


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
                "The firmware refuses the unsigned kernel; nothing starts", change_type1, expect_login=False, wait_s=120)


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
            "(No TPM-held secret exists yet, so T10's criterion in spec 21 cannot be tested)")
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
    with vm(d, "P0", vars_file=pvars) as v:
        p, _ = v.wait([r"login:"], 300)
        auto = bool(re.search(r"automatic login", v.text()))
        record("P0", "Product image, sealed, Secure Boot on: boots to a login prompt, no automatic login",
               "A login prompt appears; no automatic login", p is not None and not auto,
               f"login prompt: {p is not None}; automatic login: {auto}\n{tail(v, 12)}")
    if A.product_keys:
        # D107 the other way round: firmware that trusts only the test
        # image's keys must refuse the product image's boot loader.
        d = overlay("P1", base=A.product_disk)
        with vm(d, "P1") as v:
            p, _ = v.wait([r"login:", KERNEL_UP], 120)
            record("P1", "Product image under firmware that trusts only the test image's keys",
                   "The firmware refuses it; no kernel starts", p is None,
                   f"kernel or login seen: {p}\n{grep(v, r'(?i)Access Denied|Security Violation|failed to load', 4)}\n{tail(v, 8)}")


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
            v.send("\nstty -echo; export TERM=dumb PS1='$ '\n")
            time.sleep(1)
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
                v.send("\nstty -echo; export TERM=dumb PS1='$ '\n")
                time.sleep(1)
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


TESTS = {"B0": t_baseline, "S1": t_startup, "P0": t_product, "E1": t_transient, "T1": t1, "T2": t2, "T3": t3, "T4": t4,
         "T5": t5, "T6": t6, "T7": t7, "T8": t8, "T10": t10, "U1": t_update, "V1": t_verity_repro}


def main():
    global A
    ap = argparse.ArgumentParser()
    ap.add_argument("--disk", required=True)
    ap.add_argument("--product-disk")
    ap.add_argument("--keys", required=True)
    ap.add_argument("--product-keys", dest="product_keys", help="the product image's own keys (D107); default: --keys")
    ap.add_argument("--dump", required=True)
    ap.add_argument("--uki-cmdline", required=True)
    ap.add_argument("--tools", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--image-b-disk", dest="image_b_disk")
    ap.add_argument("--kernel", default="fdsdk")
    ap.add_argument("--cold-file", default="/usr/bin/dmidecode")
    ap.add_argument("--only")
    A = ap.parse_args()
    A.image_b = bool(A.image_b_disk)
    os.makedirs(A.out, exist_ok=True)
    A.work = tempfile.mkdtemp(prefix="rouge-it-work-", dir="/var/tmp")
    A.enrolled_vars = vmtest.enrolled_vars(A.keys, os.path.join(A.work, "vars-enrolled.fd"))
    sh("modprobe", "nbd", "max_part=8")
    order = ["B0", "S1", "V1", "P0", "E1", "T1", "T2", "T3", "T4", "T5", "T6", "T7", "T8", "T10", "U1"]
    if A.only:
        order = [t for t in order if t in A.only.split(",")]
    for t in order:
        t0 = time.time()
        try:
            TESTS[t]()
        except Exception:
            record(t, f"{t} (harness error)", "-", "error", traceback.format_exc())
        print(f"-- {t} took {time.time() - t0:.0f} s", flush=True)
    shutil.rmtree(A.work, ignore_errors=True)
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
    main()
