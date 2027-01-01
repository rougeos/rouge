#!/usr/bin/env python3
"""Accounts tests on a sealed TEST image (specs 23 and 26): the ordinary
path, the stress test of spec 04 section 14.1, Parts A to F, and Part P,
interrupted password changes (spec 26 section 12).

Run on a Linux host with QEMU and swtpm (x86_64 with KVM in CI; aarch64
under HVF works for development). The disk is an installed TEST image
(os/tools/make-disk-subvol); each part starts from a copy-on-write overlay
of it with a TPM of its own, which persists across that part's reboots (the
machine area's key comes from it).

    os/tests/accounts.py --disk test.raw --out OUTDIR --parts O,A,B-power,...
        [--keys KEYDIR] [--short] [--arch aarch64 --accel hvf --code F --vars-template F]
    os/tests/accounts.py check | jobs | args --job JOB | wanted
        [--mode short|full] [--parts JSON]   (the table of the parts, for accounts.yml)

Parts: O (the ordinary path), FP (Flatpak: F1 to F3, F5 to F13, F15, F17 to F20, F22 to F30, F32, F33, F34, os/tests/flatpak-guest.py;
F35 and F36, os/tests/x11-flatpak-guest.py; F37, os/tests/media-grant-guest.py; F39,
os/tests/mixed-open-guest.py;
F14 and F31, os/tests/apps-service-guest.py), T32 (the translator for 32-bit programs in an app's sandbox: TS1, os/tests/translate-32-sandbox-guest.py), SV (the
service skeleton rouge-example: SV1 to SV18, os/tests/service-guest.py), AN (rouge-answers, what each person said an
app may do: AN1 to AN8, os/tests/answers-guest.py), RP (a start that waits for that
answer: RP1 to RP9, os/tests/permissions-guest.py), CT (containers: CT1 to CT11,
os/tests/containers-guest.py), AD (rouge-audio-dsp: AD1 to AD3,
os/tests/audio-dsp-guest.py), HC (the hard conditions: HC1 to HC7,
os/tests/hard-conditions-guest.py), SP (only the system's programs outside a
sandbox: SP1 to SP6, os/tests/system-programs-guest.py), A, B-power, B-restart, B-frontend, CDE, F,
P-power and P-kill. In the full run the long ones are split over several jobs,
NAME-1, NAME-2 and on (FULL_SHARES), and C has a job apart from D and E, so
that each job ends within 50 minutes.
B-restart is what B-homed was with homed: the account service restarted
during a request, as homed was (spec 26 section 12).
--short runs the per-build version of spec 04 section 14.1: 50 rounds and
20 interruptions (7, 7 and 6 of the three kinds), and Parts C to F and P
scaled down in the same proportion; the results say which counts were run.

Every request's time is read on every machine and judged, one record a part,
RT-<part> (os/tests/request_times.py: the limits are there).

Inside the guest, os/tests/accounts-guest.py does the work through the
account service's client. Results: OUTDIR/results.json and results.md
(one record per test or part), OUTDIR/stress-results.txt (one line per part
with its counts and verdict), serial logs and the guest's journal as
forwarded to its second console (journal-<part>.log). Exits non-zero if any
result is not a pass.

The parts and what they share are in accounts_*.py beside this file, which keeps the table of the parts and main:
  accounts_lib.py: what the accounts test's parts share: the results, and
    the test machine (Box).
  accounts_flatpak.py: the Flatpak parts of the accounts test, FP and F4,
    with their judges.
  accounts_services.py: the parts of the accounts test for services: SV, AN,
    RP, AD, DT and SP.
"""
import argparse
import atexit
import functools
import json
import os
import random
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
sys.path.insert(0, HERE)
import vmtest  # noqa: E402
import request_times  # noqa: E402
import person_times  # noqa: E402
import accounts_lib  # noqa: E402
import accounts_flatpak  # noqa: E402
import accounts_services  # noqa: E402
from accounts_lib import *  # noqa: E402,F401,F403
from accounts_flatpak import *  # noqa: E402,F401,F403
from accounts_services import *  # noqa: E402,F401,F403

# The files that share() reaches.
MODULES = (
    accounts_lib, accounts_flatpak, accounts_services)


def share(name, value):
    """Gives NAME this value here and in every file of the test that has it.
    The test is several files, each with its own names: a plain assignment in
    one is not seen in the others. What replaces one of them from outside
    (os/tools/mac-vm) does it with this."""
    for m in MODULES:
        if name in vars(m):
            setattr(m, name, value)
    globals()[name] = value


# Full counts, spec 04 section 14.1. --short: the per-build version.
# Part P (spec 26 section 12): password changes interrupted, half at each
# step boundary of spec 26 section 6.1 in turn, half at random moments.
# Full: 300 power cuts and 350 kills of the service in Part P.
FULL = {"A": 1000, "B": 100, "C": 1, "C_meta": 25, "D": 200, "E": 100, "F": 100, "F_power": 10, "P_power": 300, "P_kill": 350}
SHORT = {"A": 50, "B": 7, "C": 1, "C_meta": 3, "D": 14, "E": 7, "F": 7, "F_power": 2, "P_power": 14, "P_kill": 14}
B_SHORT_SPLIT = {"power": 7, "restart": 7, "frontend": 6}
# The full test's parts that do not fit one job (task T2270: 50 minutes, the
# preparation included): what each of their jobs runs, one number a job, the
# names NAME-1, NAME-2 and on. A part's numbers together are its full count
# (FULL; B's is per kind): `check` holds them to it. F's are even, so that
# half of each job's restarts have the records emptied, and F_power's are its
# power cuts.
FULL_SHARES = {
    "A": (500, 500),
    "B-power": (34, 33, 33),
    "B-frontend": (50, 50),
    "F": (52, 48),
    "F_power": (6, 4),
    "P-power": (50, 50, 50, 50, 50, 50),
    "P-kill": (88, 88, 87, 87),
}
# The FULL count each row of FULL_SHARES divides.
SHARED_COUNT = {"A": "A", "B-power": "B", "B-frontend": "B", "F": "F", "F_power": "F_power",
                "P-power": "P_power", "P-kill": "P_kill"}
# Where a password change (spec 26 section 6.1) is interrupted: after each
# step 1 to 7, and "in7", inside step 7 (the old slot's destruction): the
# service is held after step 6 and let go, and the interruption follows a
# random 0 to 5 ms later (if the change has ended by then, the attempt did
# not land and is tried again). Which password must open the folder afterwards:
# the old one before the commit at step 4, the new one from it.
P_STEPS = [1, 2, 3, 4, 5, 6, 7, "in7"]
P_COMMIT = 4

# Events the guest reports that are information, not a failure.
INFO_EVENTS = {"C-signout-refused", "C-signin-refused-disk-full", "A-password-changed-despite-error",
               "info-freeze-failed", "info-cut-not-in-flight"}


def count_events(evs):
    c = {}
    for e in evs:
        c[e["kind"]] = c.get(e["kind"], 0) + 1
    return c


def cut_mark(text, opid):
    """The guest's cut mark for `opid` (exactly that one): (inflight, froze)
    as it read them with the service frozen, or None."""
    m = re.search(rb"OP CUT " + re.escape(opid.encode()) + rb" inflight=([01]) froze=([01])\b", text)
    return (m.group(1) == b"1", m.group(2) == b"1") if m else None


def cut_events(seen, text, opid):
    """What is noted about one power cut: no mark seen (a harness error), a
    freeze that failed, or a request not in flight (both counted, not
    failures: such a cut is just not counted as landed)."""
    if not seen:
        return [{"t": time.time(), "kind": "harness-no-cut-mark", "op": opid}]
    c = cut_mark(text, opid)
    if c is None:
        return [{"t": time.time(), "kind": "harness-bad-cut-mark", "op": opid}]
    out = []
    if not c[1]:
        out.append({"t": time.time(), "kind": "info-freeze-failed", "op": opid})
    elif not c[0]:
        out.append({"t": time.time(), "kind": "info-cut-not-in-flight", "op": opid})
    return out


def power_landed(text, opid):
    """A power cut counts only if the guest asked for it with the service
    frozen and its own log showing the request started and not ended
    (crash re-check, finding 2), and no reply was seen before the machine
    died."""
    c = cut_mark(text, opid)
    if not c or not all(c):
        return False
    return re.search(rb"OP END " + re.escape(opid.encode()) + rb" ", text) is None


def expect_after_random_cut(seen, text, opid):
    """Which password must open after a power cut at a random moment: "new"
    only when the guest saw the change answered "done" before the cut (a
    change that was reported done must survive it); otherwise "either". A
    cut that did not land (the freeze failed, the request was not in flight)
    does not say that the change had finished: with a failed freeze the
    service ran on until the cut, and a request not in flight may not have
    reached the service yet."""
    if seen and re.search(rb"OP END " + re.escape(opid.encode()) + rb" ok ", text):
        return "new"
    return "either"


def verdict(evs, crashes, extra_fail=False):
    bad = [e for e in evs if e["kind"] not in INFO_EVENTS]
    if any(e["kind"].startswith("harness") for e in bad):
        return "error"
    return "fail" if bad or crashes or extra_fail else "pass"


def summarize(evs, crashes):
    c = count_events([e for e in evs if e["kind"] not in INFO_EVENTS])
    lines = [f"{k}: {v}" for k, v in sorted(c.items())]
    for e in evs[:15]:
        lines.append(json.dumps(e)[:600])
    if crashes:
        lines.append(f"crash or assertion lines: {len(crashes)}")
        lines += crashes[:10]
    return "\n".join(lines)


def fails(evs, prefix):
    return sum(1 for e in evs if e["kind"].startswith(prefix))


def std_counts(evs, crashes):
    return {"fail1": fails(evs, "fail1"), "fail2": fails(evs, "fail2"), "fail3": fails(evs, "fail3"),
            "fail4": len(crashes), "fail5": fails(evs, "fail5")}


# --- the ordinary path ---------------------------------------------------------

# O29 (T188): the disk the machine is given for it, and the bounds. Before
# T188, in this VM: the space step 22.7 s, the sign-in 24.3 s, the sign-out
# 9.0 s; after: 0.39, 1.5 and 0.2 to 0.45 s (spec 26 section 10, "Pieces").
# The bounds are about eight times the fixed code's, for a loaded runner.
LARGE_DISK = 1 << 40
LARGE_BOUNDS = {"space": 3.0, "signin": 10.0, "signout": 10.0, "leak_mib": 64, "closed_mib": 2048, "short_mib": 16}


def large_ok(ld):
    rounds = ld.get("rounds") or []
    if len(rounds) != 2 or (ld.get("grow") or {}).get("partition_bytes", 0) < LARGE_DISK // 2:
        return False
    num = lambda d, k: d.get(k) if isinstance(d.get(k), (int, float)) else 99
    for r in rounds:
        si, so = r.get("signin") or {}, r.get("signout") or {}
        if not (si.get("ok") and so.get("ok") and so.get("outcome") == "closed"):
            return False
        # Grown to most of the partition: the space step really set it aside.
        if num(si, "fs_size") < LARGE_DISK // 2:
            return False
        if not (num(si, "space_seconds") < LARGE_BOUNDS["space"] and num(si, "seconds") < LARGE_BOUNDS["signin"]):
            return False
        # The folder is given all that is above the reserve, so what is left
        # right after is close to it: 0.3 to 1.2 MiB more in eight runs,
        # and 0.1 MiB less once (2026-12-24). The service itself corrects
        # nothing that is smaller than its band, 1 GiB on this partition.
        after = r.get("space_after_signin") or {}
        free, reserve = after.get("partition_free"), after.get("reserve")
        if not (isinstance(free, int) and isinstance(reserve, int) and free >= reserve - (LARGE_BOUNDS["short_mib"] << 20)):
            return False
        if r.get("rebalances"):
            return False
        if not num(so, "seconds") < LARGE_BOUNDS["signout"]:
            return False
        # What the closed folder holds: what it used, plus a margin (spec 26
        # section 10, "What a closed folder holds"); not an eighth of the disk.
        if not (isinstance(r.get("used_before_signout"), int) and isinstance(r.get("image_allocated"), int)
                and r["image_allocated"] <= r["used_before_signout"] + (LARGE_BOUNDS["closed_mib"] << 20)):
            return False
    beyond = [r["partition_used"] - r["image_allocated"] for r in rounds]
    return beyond[1] - beyond[0] < LARGE_BOUNDS["leak_mib"] << 20

# What a password's key slot has: passes, KiB, threads (os/accounts/src/luks.rs).
PASSWORD_SLOT = ("12", "524288", "4")


def password_slots(dump):
    """These numbers of every argon2id slot in a luksDump."""
    return re.findall(r"PBKDF:\s*argon2id\s+Time cost:\s*(\d+)\s+Memory:\s*(\d+)\s+Threads:\s*(\d+)", dump)


def standard_folders_ok(sf):
    """O30: what the guest read of a new account (u1) and an older one (u2)."""
    new, old = sf.get("new", {}), sf.get("old", {})
    home = "/home/u1/user"
    glib = {"documents": f"{home}/Documents", "download": f"{home}/Downloads", "public": "/home/u1", "templates": "/home/u1",
            **{k: home for k in ("desktop", "music", "pictures", "videos")}}
    keys = {"DOCUMENTS": "user/Documents", "DOWNLOAD": "user/Downloads", "PROJECTS": "user/Projects",
            "PUBLICSHARE": "", "TEMPLATES": "", **{k: "user" for k in ("DESKTOP", "MUSIC", "PICTURES", "VIDEOS")}}
    lines = sorted(f'XDG_{k}_DIR="$HOME/{v}"' for k, v in keys.items())
    return (new.get("home") == {d: f"40700 {new.get('ids')}" for d in ("Documents", "Downloads", "Projects")}
            and new.get("file") == f"100600 {new.get('ids')}"
            and sorted((new.get("text") or "").splitlines()) == lines
            and new.get("glib") == glib
            and all((sf.get(k) or {}).get("ok") is True for k in ("stripped", "out", "in"))
            and list(old.get("home", {})) == ["documents"] and "file" in old and old["file"] is None
            and old.get("glib") == {**dict.fromkeys(glib), "desktop": "/home/u2/Desktop"})


def o36():
    """T2027. The release of /boot when idle must not be answered in the middle
    of a shut-down: the service manager answers it only once boot.mount has
    stopped, which waits for services whose own stop walks over /boot. The
    test asks for a release after 1 s idle by a drop-in of its own, named to
    sort before ours, which turns it off again; and a unit of its own holds
    boot.mount's stop for 5 s, then makes a private view of the file system,
    as several services do at their stop. Without ours: 90 s for each."""
    b = Box("O36")
    b.boot()
    b.run("mkdir -p /etc/systemd/system/boot.automount.d && "
          "printf '[Automount]\\nTimeoutIdleSec=1\\n' > /etc/systemd/system/boot.automount.d/10-test.conf && "
          "printf '[Unit]\\nAfter=boot.mount\\n[Service]\\nType=oneshot\\nRemainAfterExit=yes\\n"
          "ProtectSystem=strict\\nTimeoutStopSec=60\\nExecStart=/usr/bin/true\\nExecStop=/usr/bin/sleep 5\\n"
          "ExecStopPost=/usr/bin/true\\n' > /etc/systemd/system/o36-holds-boot.service && "
          "systemctl stop boot.mount boot.automount && systemctl daemon-reload && "
          "systemctl start boot.automount o36-holds-boot.service", check=True)
    _, said = b.run("systemctl show boot.automount -p TimeoutIdleUSec -p DropInPaths")
    b.read_times()
    b.times.end()
    b.v.send("\nls /boot > /dev/null\n")
    t0 = time.monotonic()
    b.v.send("\nsystemctl poweroff\n")
    while b.v.alive() and time.monotonic() - t0 < 300:
        time.sleep(0.5)
    took = time.monotonic() - t0
    b.v.stop()
    b.v = None
    # What it costs: the partition is in use whenever the power is lost, and is
    # then checked at the next start.
    b.boot()
    b.run("ls /boot > /dev/null", check=True)
    b.power_cut()
    b.boot()
    _, checked = b.run("ls /boot/EFI > /dev/null && echo usable; "
                       "journalctl -b -o short-monotonic --no-pager -u 'systemd-fsck@*'; "
                       "systemctl show -p ExecMainStartTimestampMonotonic -p ExecMainExitTimestampMonotonic "
                       "$(systemctl list-units --all --plain --no-legend 'systemd-fsck@*' | cut -d' ' -f1)")
    b.poweroff()
    record("O36", "A shut-down is not held by /boot's release when idle (T2027)",
           "with a release asked for after 1 s idle by the test, ours keeps boot.automount's at never, and a shut-down "
           "ordered just after /boot was used, with its unmount held for 5 s, ends within 30 s; after a power cut with "
           "the partition mounted, it is usable at the next start (the check's lines are recorded)",
           "TimeoutIdleUSec=infinity" in said and took < 30 and "usable" in checked,
           f"took {took:.1f} s\n{said}\nafter the power cut:\n{checked}")


def part_o():
    b = Box("O")
    b.boot()

    rc, out = b.run("systemctl is-active rouge-machine-area.service rouge-accounts.service; "
                    "cryptsetup status rouge-machine-area | grep -E 'type|cipher|size|loop|device'; "
                    "stat -c '%s %n' /var/lib/rouge/machine/machine.area; "
                    "findmnt -rno TARGET,SOURCE,FSTYPE,OPTIONS /var/lib/rouge/area; "
                    "echo \"area: $(ls -A /var/lib/rouge/area | tr '\\n' ' ')\"; ls -lA /var/lib/rouge/area/accounts; "
                    "stat -c '%a %U %n' /var/lib/rouge/area/accounts/key; "
                    "ls -l /run/systemd/userdb/; "
                    "cryptsetup luksDump /var/lib/rouge/machine/machine.area | grep -E '^Keyslots|^  [0-9]+: luks2|^Tokens' ; "
                    "journalctl -b -o cat -u rouge-machine-area --no-pager | tail -5")
    ok = (out.count("active") >= 2 and "btrfs" in out and "accounts" in out and "shared" in out
          and "LUKS2" in out and "600 root" in out and "com.rougeos.Accounts" in out
          and re.search(r"^area: accounts crash services shared *$", out, re.M) is not None)
    size_ok = re.search(r"^134217728 ", out, re.M) is not None
    record("O1", "The machine area: created at first boot, opened through the TPM, holds shared/, accounts/, crash/ and services/",
           "rouge-machine-area and rouge-accounts active; a 128 MiB LUKS2 image with btrfs inside, mounted; "
           "accounts/ with the root-only signing key; the service's userdb socket present; no cards/ (homed's)",
           ok and size_ok, out)

    res = b.ag("setup", "u1:admin", "u2")["result"]
    allowed = ["apps", "config", "user"]
    ok = all(r.get("root") == allowed for r in res.values())
    rc, out = b.run("d=/var/lib/rouge/homes; [ -d $d ] || d=/home; "
                    "for u in u1 u2; do echo \"$u: $(ls -la $d/$u.home | awk '{print $1, $5}') "
                    "$(du -B1 $d/$u.home | cut -f1) $(lsattr $d/$u.home 2>/dev/null | cut -c1-22)\"; done; "
                    "getent passwd u1 u2; getent group u1 u2; id u1; id u2; id -Gn u1; id -Gn u2; "
                    "getent shadow u1 || echo 'u1: no shadow entry'; "
                    "rouge-accounts list")
    _, dump = b.run("cryptsetup luksDump /var/lib/rouge/homes/u1.home | grep -E '^Version|^Label|^Subsystem|"
                    "^  [0-9]+: (luks2|rouge-account)|PBKDF|Cipher:|Time cost|Memory|Threads|Iterations'")
    users_ok = re.search(r"^u1:[^:]*:\d+:\d+:[^:]*:/home/u1:", out, re.M) and \
        re.search(r"^u2:[^:]*:\d+:\d+:[^:]*:/home/u2:", out, re.M)
    groups = [l for l in out.splitlines() if re.fullmatch(r"[\w ]+", l.strip() or "-")]
    wheel_ok = any("wheel" in l.split() and l.split()[0] == "u1" for l in groups) and not any(
        "wheel" in l.split() and l.split()[0] == "u2" for l in groups)
    sh_line = next((l for l in out.splitlines() if l.startswith("u1:") and l.count(":") >= 8), None)
    shadow_ok = "u1: no shadow entry" in out or (sh_line is not None and sh_line.split(":")[1][:1] in ("!", "*"))
    record("O2", "Create two users through the service; the system knows them through userdb",
           "each folder is a LUKS2 image with btrfs inside, its password slot and its volume key's digest with the fixed "
           "numbers (T1135); its root holds exactly apps, config and user "
           "(spec 04 section 1.1, D25); getent and id know both users from the service (userdb), u1 in wheel "
           "(administrator) and u2 not; no usable password hash in the shadow database (locked or absent)",
           ok and bool(users_ok) and wheel_ok and shadow_ok and password_slots(dump) == [PASSWORD_SLOT]
           # The recovery key's slot and the volume key's digest.
           and re.findall(r"Iterations:\s*(\d+)", dump) == ["1000", "1000"],
           json.dumps(res, indent=1) + f"\nusers {bool(users_ok)} wheel {wheel_ok} shadow {shadow_ok}\n" + out + "\n" + dump)

    b.ag("prep", "u1", "in")
    sf = b.ag("standardfolders", "u1", "u2")["result"]
    record("O30", "A new account has Documents, Downloads and Projects, and an existing one is not changed (D407)",
           "at u1's first sign-in Home (user/) holds exactly Documents, Downloads and Projects, directories of the "
           "user's, 0700; ~/config/xdg/config/user-dirs.dirs, the user's, 0600, names the three, Home for desktop, "
           "music, pictures and videos, and $HOME/ (disabled) for public and templates; from the session GLib answers "
           "the same (the folder's root for the disabled two; it knows no projects folder). u2, made to look like an older account (the three folders and the file removed, a folder "
           "documents made), has after a sign-out and a sign-in only that folder and no file; what GLib answers then is "
           "Desktop in the folder's root, and nothing for the others",
           standard_folders_ok(sf), json.dumps(sf, indent=1))
    rw = b.ag("root-write", "u1")["result"]
    rc, out = b.run("findmnt -R -o TARGET,FSTYPE,OPTIONS /home/u1 | cut -c1-90; "
                    "btrfs subvolume list /home/u1; blkid -o value -s TYPE /dev/mapper/home-u1; "
                    "ls -la /home/u1")
    r = rw.get("res", {})
    ok = rw.get("ok") and all(r.get(k) in ("EROFS", "EACCES", "EPERM") for k in ("file", "dir", "rename", "symlink")) \
        and r.get("user/") == "ok" and "btrfs" in out and "crypto_LUKS" not in out
    record("O3", "A user cannot write in their folder's root",
           "signed in, the user's attempts to create a file, a directory, a symlink and to rename user/ in "
           "the root all fail; writing in user/ works",
           ok, json.dumps(rw) + "\n" + out)

    for u in ("u1", "u2"):
        if u == "u2":
            b.ag("prep", "u2", "in")
        b.ag("write", u)
        b.ag("write", u)
    # D158: with both signed in, u2 cannot read or write anything of u1's,
    # even after u1 opens it all up.
    x = b.ag("crossuser", "u1", "u2", timeout=600)["result"]
    record("O26", "One account cannot read or write another's folder (D158)",
           "with u1 and u2 signed in, after u1 sets mode 777 (666 on files) and an ACL naming u2 on the tops "
           "of apps, config and user and on a file in each (and tries the same on the folder's top), u2 cannot "
           "list, stat, open, create, make a directory in, rename or delete anything under /home/u1, its top "
           "included",
           x.get("judged_ok") is True, json.dumps(x, indent=1)[:12000])
    sw = b.ag("sharedwritable", timeout=1200)["result"]
    record("O27", "Recorded (D158 finding): places that survive a restart where two accounts could both write",
           "recorded, not judged: group- or world-writable entries on the persistent file systems (users' "
           "folders excluded), and what /etc, /var and /tmp are mounted as",
           "recorded", json.dumps(sw, indent=1)[:12000])
    b.ag("prep", "u1", "out")
    b.ag("prep", "u2", "out")
    # A password change and the administrator flag, before the reboot.
    newpw = f"u1-changed-{random.getrandbits(32):08x}"
    b.state["users"]["u1"]["alt"] = [newpw]
    p = b.ag("op", "o-passwd", "passwd", "u1", newpw)["result"]
    a_on = b.ag_raw("rouge-accounts admin u2 on")
    a_off = b.ag_raw("rouge-accounts admin u2 off")
    a_last = b.ag_raw("rouge-accounts admin u1 off")
    rc, before = b.run("sha256sum /var/lib/rouge/area/accounts/key; cat /etc/machine-id; "
                       "rouge-accounts list")
    _, slots = b.run("cryptsetup luksDump /var/lib/rouge/homes/u1.home | grep -E 'PBKDF|Time cost|Memory|Threads'")
    ok = p.get("ok") and '"ok":true' in a_on and '"ok":true' in a_off and "last administrator" in a_last \
        and password_slots(slots) == [PASSWORD_SLOT]
    record("O4", "Change a password (without the recovery key); mark an account administrator and back",
           "passwd succeeds with the current password only, and its slot has the fixed numbers (T1135); admin on and "
           "off succeed; demoting the last administrator is refused (D131)",
           ok, json.dumps(p)[:800] + "\n" + slots + "\n" + a_on + "\n" + a_off + "\n" + a_last)

    r = b.ag("stopanswers", "u2", timeout=900)["result"]
    opening = {k: r.pop(k) for k in ("held_opening", "left_while_held", "all_out_opening", "stop_waits_for_it", "opening_answer",
                                     "left_after", "stop_opening")}
    ok = (r["held"] and r["stop_waits"] and r["answered"][0] is True and ["signout", True] in r["end_lines"]
          and r["stop"].get("rc") == 0 and r["held_for_good"] and r["unanswered"]
          and r["stop_bounded"].get("rc") == 0 and 2 <= r["stop_bounded"]["s"] < 10)
    record("O34", "The service's stop waits for the answers of the requests under way, and not for ever (T2027)",
           "a sign-out held where its lock is dropped, let go 1 s into the stop: the stop is still waiting then, the "
           "sign-out is answered and has its end line in ops.log; a request never let go holds the stop 2 s and "
           "not more (the stop is over within 10 s)",
           ok, json.dumps({k: v for k, v in r.items() if "queued" not in k and k not in ("held_under_lock", "all_out",
                           "open_after_the_stop")}, indent=1))

    ok = (r["held_under_lock"] and r["queued"] and r["all_out"] and r["stop_queued"].get("rc") == 0
          and r["queued_answer"][0] is False and "was not opened" in r["queued_answer"][1].get("error", "")
          and refused_by_the_stop(r["queued_answer"][1]) and r["open_after_the_stop"] == [False, []])
    record("O35", "A sign-in that waits its turn while everyone is signed out opens nothing (T2027)",
           "a sign-in that waits for the account's lock behind a sign-out held under it, then the service's stop, then "
           "the hold let go: the sign-in is refused Busy before its folder is opened, and at the end no folder of the "
           "account is mounted and no mapping of it is left",
           ok, json.dumps(r, indent=1))

    # Done, or refused because its resize was told to end: both are answers.
    signed_in, answer = opening["opening_answer"]
    how = "done" if signed_in else "refused by the stop" if refused_by_the_stop(answer) else "neither done nor refused by the stop"
    ok = (opening["held_opening"] and all(opening["left_while_held"]) and opening["all_out_opening"] and opening["stop_waits_for_it"]
          and not how.startswith("neither") and opening["stop_opening"].get("rc") == 0 and opening["left_after"] == [[], []])
    record("O37", "The service's stop waits for a sign-in that is opening its folder, and closes it (T2455)",
           "a sign-in held with its volume open and mounted, let go 5 s after the stop has begun to sign everyone out, which "
           "is longer than the 2 s that O34 judges: the stop is still waiting then, the sign-in is answered (done, or refused "
           "Busy by the stop), the stop ends with 0, and no mapping of the folder and no mount of it is left",
           ok, f"the sign-in was {how}\n" + json.dumps(opening, indent=1))

    b.poweroff()
    b.boot()
    chk = b.ag("check", "--rk", "u1", "--ctx", "O5")
    rc, after = b.run("sha256sum /var/lib/rouge/area/accounts/key; cat /etc/machine-id; "
                      "rouge-accounts list")
    evs = chk["new_events"]
    key_same = before.splitlines()[:2] == after.splitlines()[:2]
    ok = not evs and key_same and chk["result"]["u1"].get("password") == "new" \
        and chk["result"]["u1"].get("recovery_key_opens") is True
    record("O5", "Both users sign in after a reboot, with their (changed) passwords; their files are there",
           "after a clean reboot: both sign in with their current passwords, every file written and synced "
           "before is unchanged, the folder root is locked, sign-out closes it; the area's signing key and the "
           "machine ID are the same as before the reboot; the recovery key opens u1's folder",
           ok, f"check: {json.dumps(chk['result'])}\nevents: {json.dumps(evs)[:1500]}\nbefore:\n{before}\nafter:\n{after}")

    w1 = b.ag_raw("rouge-accounts wipe u1")
    w2 = b.ag_raw("rouge-accounts wipe u2")
    rc, gone = b.run("rouge-accounts list; ls -A /home; ls -A /var/lib/rouge/area/accounts/users; "
                     "getent passwd u2 || echo 'u2: no such user'; ls /dev/mapper")
    if '"ok":true' in w2:
        b.state["users"].pop("u2", None)
        b.guest_fresh = False
    chk = b.ag("check", "--ctx", "O6")
    ok = "last administrator" in w1 and '"ok":true' in w2 and "u2" not in gone.replace("u2: no such user", "") \
        and not chk["new_events"]
    record("O6", "Wipe an account; the last administrator cannot be wiped",
           "wiping u1, the only administrator, is refused (D131); wiping u2 succeeds and leaves no record, "
           "image, folder or user; u1 is untouched (signs in, files unchanged)",
           ok, w1 + "\n" + w2 + "\n" + gone + "\n" + json.dumps(chk["result"]))

    b.poweroff()
    b.boot()
    chk = b.ag("check", "--ctx", "O7")
    rc, out = b.run("rouge-accounts list; ls -A /home /var/lib/rouge/area/accounts/users")
    ok = not chk["new_events"] and "u2" not in out
    record("O7", "After another reboot the wiped account stays gone and the other is unchanged",
           "u2 absent; u1 signs in, files unchanged", ok, out + "\n" + json.dumps(chk["result"]))

    # The LUKS header (the first 16 MiB): the data area changes whenever it
    # is mounted, the header only if the area were made again.
    rc, sha_before = b.run("head -c 16M /var/lib/rouge/machine/machine.area | sha256sum")
    b.poweroff()
    other_tpm = os.path.join(A.work, "tpm-O-other")
    shutil.rmtree(other_tpm, ignore_errors=True)
    b.boot(tpm=other_tpm, prepare=False)
    _, failed = b.run("systemctl is-failed rouge-machine-area.service")
    _, active = b.run("systemctl is-active rouge-accounts.service")
    _, mapper = b.run("ls /dev/mapper")
    _, sha_after = b.run("head -c 16M /var/lib/rouge/machine/machine.area | sha256sum")
    _, log = b.run("journalctl -b -o cat -u rouge-machine-area --no-pager | tail -4")
    out = "\n".join([failed, active, mapper, sha_after, log])
    ok = failed.strip() == "failed" and "active" not in active.replace("inactive", "") \
        and "rouge-machine-area" not in mapper and sha_before.split()[0] == sha_after.split()[0]
    b.poweroff()
    record("O8", "The machine area does not open with another TPM, and is left untouched",
           "booted with a different (fresh) TPM: rouge-machine-area fails, the service does not run, "
           "the area's LUKS header is unchanged", ok, out)

    b.boot()
    chk = b.ag("check", "--ctx", "O9")
    ok = not chk["new_events"]
    record("O9", "Back on the original TPM, the area opens and the account works again",
           "u1 signs in, files unchanged", ok, json.dumps(chk["result"]))

    # Sign-in through PAM (spec 26 section 9): the wrong password refused,
    # the right one opens the folder.
    u1 = b.state["users"]["u1"]
    bad = b.ag("pam", "u1", "not-the-password")["result"]
    good = b.ag("pam", "u1", u1["pw"])["result"]
    gate = b.ag("pam-closing", "u1", timeout=600)["result"]
    b.ag("prep", "u1", "out")
    notes = b.ag("notes", "u1", "u32", timeout=600)["result"]
    one, two = notes.get("later_other", {}), notes.get("later_user", {})
    record("O32", "The last sign-in and what a sign-out could not save",
           "`list` ranks by last sign-in whoever signed in last and says of neither that anything was not saved; after "
           "a sign-out that says data_may_be_lost it says so of that account, its place unchanged, until the "
           "account's next sign-in",
           one.get("u32", {}).get("last_signin", 0) > (one.get("u1", {}).get("last_signin") or 0) > 0
           and two.get("u1", {}).get("last_signin", 0) > (two.get("u32", {}).get("last_signin") or 0) > 0
           and not any(two.get(u, {}).get("unsaved") for u in ("u1", "u32"))
           and notes.get("lost_signout") is True and notes.get("unsaved", {}).get("unsaved") is True
           and notes.get("unsaved", {}).get("state") == "inactive" and notes.get("unsaved_same_place") is True
           and notes.get("after_next_signin", {}).get("unsaved") is False, json.dumps(notes))
    cut = b.ag("logcut", "u33", timeout=1200)["result"]
    record("O33", "A folder whose log cannot be played back opens without it, and the session is told",
           "a closed folder left as by a power cut, its log damaged: the service is killed once the log is set aside; "
           "the next sign-in opens the folder with what was committed and without what was only in the log; the journal "
           "has the line before and the line after; /run/rouge/notices/<uid>.json says it, readable by that account and "
           "by no other; it is gone at sign-out and says false at the sign-in after. The log is set aside only on the "
           "kernel's own words for it: a new kernel that words them otherwise turns this red",
           cut.get("opened") == 0 and cut.get("damaged", 0) > 0 and cut.get("held") is True and cut.get("signin") is True
           and cut.get("files") == [True, False] and cut.get("told") == {"last_changes_lost": True}
           and cut.get("rights") == [0, True, "0o440"] and cut.get("read_own") == 0 and cut.get("read_other") != 0
           and cut.get("journal") == [1, 1] and cut.get("signout") is True and cut.get("after_signout") is None
           and cut.get("next_signin") is True and cut.get("after_next_signin") == {"last_changes_lost": False}
           and cut.get("last_signout") is True, json.dumps(cut))
    record("O31", "No session begins in a folder that is closing",
           "the account step of PAM passes while the folder is open, is refused while a sign-out is held before the "
           "unmount and once the folder is closed, and the sign-out then ends well",
           gate.get("open") == 0 and gate.get("held") is True and gate.get("closing") not in (0, None)
           and gate.get("closed") not in (0, None) and gate.get("signout", {}).get("ok") is True, json.dumps(gate))
    ok = bad.get("start") == 0 and bad.get("authenticate", 0) != 0 and not bad.get("open_after") \
        and good.get("authenticate") == 0 and good.get("acct_mgmt") == 0 and good.get("open_after") is True
    record("O11", "Sign in through PAM (the service rouge-signin)",
           "pam_authenticate refuses a wrong password and leaves the folder closed; with the right one it "
           "succeeds, pam_acct_mgmt succeeds, and the folder is open",
           ok, f"wrong: {json.dumps(bad)}\nright: {json.dumps(good)}")

    # Disk use (spec 26 section 10, Q121): recorded, and the folder must give
    # back what it freed by the time it is signed out.
    du = b.ag("diskuse", "u1", timeout=1200)["result"]
    sp = du.get("space_signed_in") or {}
    shrink = (du.get("signout") or {}).get("shrink") or {}
    ok = (sp.get("rule_gap") == 0 and sp.get("rule_pending") == 0 and du.get("allocated_signed_in", 0) >= sp.get("fs_size", 1 << 62)
          and du.get("grew_mib", 1 << 30) <= 16 and du.get("given_back_mib", 0) >= 200
          and shrink.get("to", 1 << 62) < shrink.get("from", 0))
    record("O12", "Disk use (D155): a folder's file system is set aside while open and given back at sign-out",
           "signed in, every byte of the folder's file system is allocated in its image (rule_gap 0, and rule_pending 0 once synced); writing "
           "256 MiB takes at most 16 MiB more on the partition (the space was already set aside); after deleting "
           "it and signing out, the image holds at least 200 MiB less than while signed in (the shrink and the punch of the image's tail; there is no trim since review 5); "
           "the sign-out's shrink ran in the service as shipped (not dumpable; the btrfs program reaches the "
           "folder through /proc/PID/fd/N): its reply's shrink.to is below shrink.from",
           ok, json.dumps(du, indent=1))

    # Review 2 of D155, finding 2: a sign-out that fails after the folder
    # was forgotten and shrunk does not leave it open, unwatched and
    # with holes (the test hook makes the close, then the re-adoption, fail).
    sf = b.ag("signoutfail", "u1", timeout=1200)["result"]
    a_sp, b_sp = sf.get("a_space") or {}, sf.get("b_space_after") or {}
    b_in = sf.get("b_signin") or {}
    ok = ((sf.get("a_signout") or {}).get("ok") is False and sf.get("a_open") is True and a_sp.get("rule_gap") == 0 and a_sp.get("rule_pending") == 0
          and (sf.get("b_signout") or {}).get("ok") is False and sf.get("b_open") is True and sf.get("b_space_before") is None
          and b_in.get("ok") is True and b_in.get("already") is True and b_in.get("adopted_bytes") == 0
          and b_sp.get("rule_gap") == 0 and b_sp.get("rule_pending") == 0
          and (sf.get("final_signout") or {}).get("ok") is True and sf.get("final_open") is False)
    record("O28", "A failed sign-out does not leave the folder open with holes and unwatched (D155, review 2)",
           "when the close fails after the shrink, the folder stays open, watched, with every block of its "
           "file system allocated (rule_gap 0, rule_pending 0 once synced); when the re-adoption fails too, the folder has no holes to "
           "allocate (no trim since review 5), so the next sign-in finds it open with nothing left to "
           "allocate (adopted_bytes 0) and watches it (rule_gap 0, rule_pending 0); the sign-out after that succeeds",
           ok, json.dumps(sf, indent=1))

    # The system reserve (D155, spec 26 section 10) is sized from what one
    # OS image takes on the partition: measured here, on the image as built.
    sz = b.ag("imagesize", timeout=600)["result"]
    record("O25", "Measured: what one OS image takes on the partition (for the system reserve)",
           "the sizes are read (du of the image stores, btrfs usage) and the service reports its reserve",
           bool(sz.get("space", {}).get("reserve")) and any(k.startswith("/sysroot") for k in sz),
           json.dumps(sz, indent=1))

    # Security review finding 1: what a disk holder plants on the users'
    # partition does not reach the running system.
    h = b.ag("hostile", timeout=1800)["result"]
    record("O13", "A link planted where a folder's mount point was does not get the folder bound elsewhere",
           "with a link to /run/ag-target at the user's name on the users' partition, the sign-in does not bind "
           "anything on /run/ag-target", h["a"].get("created") and h["a"].get("bound_over_target") is False, json.dumps(h, indent=1))
    record("O14", "Creating an account does not follow a link planted at its name",
           "with a link to /run/ag-chmod (mode 0755) at the new user's name, creating the account leaves its mode 0755",
           h["b"].get("created") is True and h["b"].get("target_mode") == "0o755", json.dumps(h["b"]))
    record("O15", "Wiping an account whose image was replaced by a link destroys nothing else",
           "with u7.home replaced by a symbolic link to u8.home, and again by a hard link to it, wiping u7 "
           "leaves u8 signing in with its password",
           h["c"].get("created") is True and h["c"].get("other_still_opens") is True
           and h["c2"].get("created") is True and h["c2"].get("other_still_opens") is True,
           json.dumps({"symbolic": h["c"], "hard": h["c2"]}))

    # Security review findings 2 and 6 (spec 26 section 18): a secret is
    # accepted only for the account's own image and slots.
    bd = b.ag("binding", timeout=3600)["result"]
    rf, ct = bd.get("refused", {}), bd.get("controls", {})
    controls = all(ct.get(k) for k in ("own_password", "new_password", "slot_added", "slot_replaced"))
    note = json.dumps(bd, indent=1)
    record("O16", "Another image under an account's name does not sign in, with its own passphrase",
           "u5's image put at u6's name: u6 with u5's password is refused, closed and already open; u6's own image "
           "still opens with u6's password", controls and rf.get("swapped_closed") and rf.get("swapped_open"), note)
    record("O17", "An earlier copy of the image, restored after a password change, does not open with the old password",
           "closed and already open", controls and rf.get("restored_closed") and rf.get("restored_open"), note)
    record("O18", "A key slot added with the right volume key does not sign in",
           "a slot added with cryptsetup luksAddKey at a free number, then one put at the recovery slot's number: "
           "each passphrase is refused, closed and already open",
           controls and all(rf.get(k) for k in ("forged_closed", "forged_open", "forged1_closed", "forged1_open")), note)
    record("O19", "A wiped account's image put back is not taken back in",
           "after a wipe, the image put back and the service restarted: no account, and its password is refused "
           "(the already-open case does not apply: a wiped account is signed out)",
           (bd.get("wipe") or [False])[0] is True and bd.get("restarted") is True
           and rf.get("wiped_not_taken_back") and rf.get("wiped_closed"), note)

    # Security re-review (spec 26 section 19, third table).
    rr = b.ag("rereview", timeout=3600)["result"]
    u0 = rr.get("uid0", {})
    ctl, bad = u0.get("control", {}), u0.get("uid0", {})
    record("O20", "A record naming UID 0, planted in the machine area, gives no session",
           "control: the same record with the account's own ID signs in; with UID 0 (and GID 0) userdb does not "
           "serve the name, u1 is still listed, the sign-in and pam_authenticate are refused, nothing is mounted, and "
           "getent passwd 0 is still root alone",
           ctl.get("signin") is True and bad.get("getent") == "" and bad.get("others_listed") is True
           and bad.get("signin") is False
           and bad.get("mounted") is False and bad.get("pam", {}).get("authenticate", 0) != 0
           and u0.get("getent_0", "").startswith("root:") and "\n" not in u0.get("getent_0", ""),
           json.dumps(u0, indent=1))
    sg = rr.get("segment", {})
    record("O21", "An image whose data segment was changed is refused at sign-in",
           "segment 0 set to cipher_null-ecb at another offset, both header copies' checksums fixed: the sign-in "
           "with the account's own password is refused with ImageMismatch and no device is mapped (what "
           "libcryptsetup does with that header and the volume key is recorded)",
           sg.get("signin") is False and "ImageMismatch" in (sg.get("error") or "") and sg.get("mapped") is False,
           json.dumps(sg, indent=1))
    pp = rr.get("propagation") or {}
    r1, r2 = pp.get("signout1_reply") or {}, pp.get("signout2_reply") or {}
    r3 = pp.get("signout3_reply") or {}
    first = lambda k: (pp.get(k) or [False])[0] is True
    fd = pp.get("fd_after_signout") if isinstance(pp.get("fd_after_signout"), dict) else {}
    sl = (pp.get("after_signout") or {})
    record("O22", "A folder held by another user's namespaces is closed at sign-out (Q144)",
           "u13 keeps three user and mount namespaces: one made before u12 signs in (private), one made before as a "
           "slave of the host's mounts, and one made after (it holds copies of u12's mounts and reads a known file "
           "through them). While they live: u12's sign-out, just after a 64 MiB write, succeeds, flushed, shut down "
           "and retired, with no data_may_be_lost; reading the file through the holder fails with EIO, and so do "
           "pread, sendfile and splice on a descriptor the holder opened before; writing there fails; the slave "
           "namespace has no mount of u12's left and cannot read the file; no mapping of u12's has a crypt target or "
           "shows a key (dmsetup table --showkeys), no libcryptsetup key is in /proc/keys, no loop device is left on "
           "the image, and the name is free; the next sign-in succeeds with the file and the 64 MiB write intact, on "
           "a file system other than the holder's; a sign-out with a write confirmed stuck (the helper reports it in "
           "progress and the file is still empty; its buffer is mapped from a FUSE file whose server never answers) "
           "by a process it does not end succeeds within 120 s, flushed, shut down and retired, with no key left; a "
           "sign-out nothing holds, just after a 64 MiB write, is not shut down and loses nothing (the write is "
           "there at the next sign-in); the wipe succeeds, the image is gone and its volume-key check is revoked; "
           "once the namespaces end, nothing of u12's is mapped. Recorded, not judged: a mapping of the file made "
           "through the holder before the sign-out, read after",
           bool(pp.get("created")) and pp.get("written") is True and pp.get("held_reads_before") is True
           and first("signin1") and first("signout1")
           and r1.get("shut_down") is True and bool(r1.get("retired")) and r1.get("flushed") is True
           and r1.get("data_may_be_lost") is False
           and pp.get("unreadable_after_signout") is True and str(pp.get("write_after_signout", "")).startswith("error")
           and pp.get("fd_ready") == "open" and all(fd.get(k) == "error: EIO" for k in ("pread", "sendfile", "splice"))
           and sl.get("slave_mounts") == [] and str(sl.get("slave_read", "")).startswith("error")
           and pp.get("no_key_after_signout") is True and pp.get("keys_after_signout") == []
           and pp.get("loops_after_signout") == [] and pp.get("name_free_after_signout") is True
           and first("signin2") and pp.get("intact") is True and pp.get("own_file_system") is True
           and pp.get("big1_kept") is True
           and pp.get("stuck_writing") is True and first("signout2")
           and (pp.get("signout2_seconds") or 999) < 120 and r2.get("shut_down") is True and bool(r2.get("retired"))
           and r2.get("flushed") is True and r2.get("data_may_be_lost") is False and pp.get("no_key_after_signout2") is True
           and first("signin3") and first("signout3") and r3.get("shut_down") is False and r3.get("flushed") is None
           and r3.get("data_may_be_lost") is False and first("signin4") and pp.get("big3_kept") is True
           and first("signout4") and first("wipe")
           and pp.get("image_gone") is True and pp.get("revoked") is True and pp.get("nothing_mapped_at_end") is True,
           json.dumps({"propagation": pp, "userdbd": rr.get("userdbd")}, indent=1))

    # Crash re-check, finding 4 (spec 26 section 6.1): the way out of NeedsRepair.
    nr = b.ag("needsrepair", timeout=1800)["result"]
    bad = lambda t: t and t[0] is False and str(t[1] or "").startswith("BadPassword:")
    record("O23", "An account in need of repair is repaired with its recovery key",
           "a password change held after step 2 while the old password slot is destroyed from outside, then the "
           "service killed: the start keeps the new slot and the intent, a password change is refused with "
           "NeedsRepair, both passwords are refused as BadPassword, the recovery key signs in; repair with a "
           "password is refused, with the recovery key it succeeds; the new password then signs in, the change's "
           "password does not, the recovery key still does, two slots are left, no intent; a second repair is refused",
           nr.get("created") and nr.get("held") and (nr.get("killslot") or [1])[0] == 0
           and nr.get("intent_kept") is True and len(nr.get("slots_after_start") or []) == 2
           and nr.get("passwd_refused", "").startswith("NeedsRepair")
           and bad(nr.get("old")) and bad(nr.get("new")) and (nr.get("rk") or [False])[0] is True
           and (nr.get("repair_with_a_password") or [True])[0] is False
           and (nr.get("repair") or [False])[0] is True and (nr.get("repaired") or [False])[0] is True
           and nr.get("mounted") is True and bad(nr.get("new_after")) and (nr.get("rk_after") or [False])[0] is True
           and len(nr.get("slots_after") or []) == 2 and nr.get("intent_after") is False
           and (nr.get("repair_again") or [True])[0] is False,
           json.dumps(nr, indent=1))

    # T188: on a large disk, setting a folder's space aside must stay cheap.
    # The machine's disk made 1 TB (its overlay, sparse; the base disk is
    # untouched), booted again, the users' partition grown to it in the
    # guest. Last in this part: nothing after it depends on the disk's size.
    b.poweroff()
    sh("qemu-img", "resize", "-q", b.disk, str(LARGE_DISK))
    b.boot()
    ld = b.ag("largedisk", "u29", timeout=1200)["result"]
    record("O29", "Sign-in and sign-out stay quick on a 1 TB partition (T188)",
           f"the users' partition grown to about 1 TB and an account made on it (its image the whole partition); two rounds of sign-in, 12 s signed in, an 8 MiB write, sign-out: "
           f"the sign-in's space step under {LARGE_BOUNDS['space']} s and the whole sign-in under {LARGE_BOUNDS['signin']} s; "
           f"the machine at most {LARGE_BOUNDS['short_mib']} MiB below its reserve right after it; no rebalance in the next 12 s (nothing changed); "
           f"the sign-out under {LARGE_BOUNDS['signout']} s; "
           f"the closed image at most what the folder used before the sign-out plus {LARGE_BOUNDS['closed_mib']} MiB; "
           f"what the partition holds beyond the image grows by less than {LARGE_BOUNDS['leak_mib']} MiB from the first "
           f"sign-out to the second (no leak)",
           large_ok(ld), json.dumps(ld, indent=1))

    crashes = b.crash_hits + b.console_crashes()
    ran = b.homed_ran
    b.poweroff()
    record("O10", "No service crash during the ordinary path, and homed never ran",
           "no crash or assertion lines; at every boot, systemd-homed, systemd-homework and homectl did not run "
           "and homed's userdb socket did not exist",
           not crashes and not ran, ("\n".join(crashes[:20]) or "no crash") + "\nhomed: " + (json.dumps(ran)[:2000] or "never ran"))
    o36()


def record_times(part, host=None, disk=None):
    """The part's requests, judged: no part passes with a slow one, nor with
    none collected (task T1117)."""
    requests = [r for b in BOXES for r in b.times.requests]
    bad, lines = request_times.judge(requests, [f"{b.name}: {f}" for b in BOXES for f in b.times.faults],
                                     host=host, disk=disk)
    if host:
        for r in requests:
            r["host"] = host
    BOXES.clear()
    TIMES.extend(requests)
    with open(os.path.join(A.out, "request-times.json"), "w") as f:
        json.dump(TIMES, f)
    record(f"RT-{part}", f"No request to the account service was slow in part {part}",
           "the slowest request of each kind is within its limit (os/tests/request_times.py, LIMITS), by the service's own "
           "log; what the test held, killed or cut is left out and counted; every other request that began also ended; "
           "the service's journal names each request over the service's own limit, and no other",
           not bad, "\n".join(bad + lines))


def ag_raw(self, cmd):
    rc, out = self.run(cmd + " 2>&1", timeout=600)
    return out.strip()


Box.ag_raw = ag_raw


# --- the stress test --------------------------------------------------------------

def new_box(name, disk=None):
    b = Box(name)
    if disk:
        sh("qemu-img", "resize", "-q", b.disk, disk)
    b.state["seed"] = A.seed
    b.boot()
    res = b.ag("setup", "u1:admin", "u2", "u3")
    if res["new_events"]:
        raise RuntimeError(f"setup failed: {res}")
    return b


def finish(b, part, counts, extra_fail=False, note=""):
    crashes = b.crash_hits + b.console_crashes() + [f"homed ran: {json.dumps(h)[:300]}" for h in b.homed_ran]
    evs = b.events()
    counts = dict(counts)
    counts.update(std_counts(evs, crashes))
    v = verdict(evs, crashes, extra_fail)
    line = stress_line(part, v, counts)
    record(f"S-{part}", f"Stress test, Part {part}", "spec 04 section 14.1: no fail condition, limits met",
           v if v != "pass" else True, line + "\n" + note + "\n" + summarize(evs, crashes), counts=counts)


def share_of(name, job, count):
    """What the job `job` (from 0) of the part `name` runs, or all of the
    count `count` where the part runs as one."""
    return COUNTS[count] if job is None else FULL_SHARES[name][job]


def job_name(name, job):
    return name if job is None else f"{name}-{job + 1}"


def part_a(job=None):
    n = share_of("A", job, "A")
    name = job_name("A", job)
    b = new_box(name)
    t0 = time.time()
    res = b.ag("partA", str(n), timeout=n * 60 + 3600)["result"]
    b.crashscan("0")
    b.poweroff()
    pr = res.get("probe", {}).values()
    counts = {"rounds": f"{res['rounds']}/{n}", "ops": res["ops"], "failed_ops": res["failed_ops"],
              "probe_attempts": sum(p["attempts"] for p in pr),
              "probe_in_window": sum(p["got_in_window"] for p in pr),
              "window_ms_max": max([p["window_ms_max"] for p in pr] or [0]),
              "passwd_s_median": res["passwd_s"]["median"], "signin_s_median": res["signin_s"]["median"],
              "signout_s_median": res["signout_s"]["median"],
              "seconds": round(time.time() - t0)}
    note = json.dumps(res, indent=1)
    finish(b, name, counts, extra_fail=res["rounds"] != n, note=note)


def part_c_ended(cr):
    """Part C's D155 cases reached their ends (spec 31 section 5): every
    large write into a full partition stopped at write() with ENOSPC, with
    fsync and syncfs succeeding; every sign-out said `closed`; every file
    accepted was there at the next sign-in; the second user got back what
    the first gave; the metadata rounds all ran; no kernel error, in a
    kernel log that was seen to be readable with the partition full. (Each
    failure is also an event of its own; this catches a case that did not
    run at all.)"""
    p, two, snap, meta = (cr.get(k) or {} for k in ("partition", "two", "snapshot", "meta"))
    clean = lambda w: isinstance(w, dict) and w.get("stopped_by") == "ENOSPC" and w.get("fsync") == 0 and w.get("syncfs") == 0
    return (clean(p.get("write")) and p.get("kept") is True and (p.get("signout") or {}).get("outcome") == "closed"
            and clean((two.get("write") or {}).get("c1")) and clean((two.get("write") or {}).get("c2"))
            and all(two.get(k) is True for k in ("kept_c1_c-two", "kept_c2_c-two", "kept_c2_c-two-more", "kept_c2_c-two-last"))
            and clean(snap.get("write")) and snap.get("kept") is True and snap.get("kept_in_snapshot") is True
            and meta.get("rounds") == COUNTS["C_meta"] and meta.get("failed_rounds") == 0
            and not any(x.get("kernel") for x in (p, two, snap))
            and p.get("kernel_log_read") is True)


def died_ok(s):
    """A shrink was cancelled by the end of the service, and no try left
    anything worse. A run in which none was under way, or each had ended
    before it could be cancelled, fails (T2875)."""
    tries = s.get("tries") or []
    return ("error" not in s and s.get("cancelled_a_shrink") is True and s.get("signout") == "closed"
            # The resizer ended by itself each time: cancelled (10), no room
            # (11), not started (12) or done (0); and nothing else crashed.
            and all(t["resizer_status"] in (0, 10, 11, 12) for t in tries)
            and not any(t["other_crashes"] for t in tries)
            and all(t["writable"] and t["whole"] and not t["read_only"] and not t["kernel"]
                    and t["answers_s"] is not None and t["answers_s"] < 30 for t in tries))


def part_cde(only=("C", "D", "E")):
    """Parts C, D and E, or those named in `only`, on one machine: the full
    test runs C in a job of its own."""
    # 2 GiB more than the test disk's 12. The users' partition stays as it was
    # for the parts; S-C-died, the last, grows into them. What the image leaves
    # of 12 GiB was not enough for it once the image had grown.
    b = new_box("CDE", disk="14G")
    if "C" in only:
        run_part_c(b)
    if "D" in only:
        run_part_d(b)
    if "E" in only:
        run_part_e(b)
    b.poweroff()


def run_part_c(b):
    t0 = time.time()
    c = b.ag("partC", str(COUNTS["C_meta"]), timeout=3600 + COUNTS["C_meta"] * 900)
    b.crashscan("0")
    ev_c = list(b.events())
    b.state["events"] = []
    b.guest_fresh = False
    cr = c["result"] if isinstance(c.get("result"), dict) else {}
    cases = [v for v in cr.values() if isinstance(v, dict)]
    # Counted separately (limit 7): requests refused while the disk was full,
    # and sign-ins once space was freed (fail condition 1 if one fails).
    full_refused = sum(1 for v in cases for k in ("passwd", "update", "signout_full", "signin_full")
                       if k in v and v[k] != "ok")
    after = [v["signin_after_free"] for v in cases if "signin_after_free" in v]
    after_ok = sum(1 for x in after if x in ("old", "new", "ok"))
    checked = [v for v in cases if isinstance(v.get("check"), dict)]
    rk = sum(1 for v in checked if v["check"].get("recovery_key_opens"))
    finish_sub(b, "C", {"cases": len(cases), "refused_while_full": full_refused,
                        "signin_while_full_refused": sum(1 for v in cases if v.get("signin_full", "ok") != "ok"),
                        "signin_after_free": f"{after_ok}/{len(after)}",
                        # The partition case ends one of two ways: the sign-in
                        # refused while full, then working once space is freed;
                        # or the sign-in working while full, then a write and a
                        # sign-out that either keep the write or say
                        # closed_data_may_be_lost (a silent loss is fail 2).
                        "full_write_stopped_by": ((cr.get("partition") or {}).get("write") or {}).get("stopped_by"),
                        "full_signout": ((cr.get("partition") or {}).get("signout") or {}).get("outcome"),
                        "full_signin_while_full": (cr.get("partition") or {}).get("signin_full"),
                        "two_users_handed_back_mib": (((cr.get("two") or {}).get("write_after") or {}).get("bytes", 0)) >> 20,
                        "meta_rounds": f"{(cr.get('meta') or {}).get('rounds')}/{COUNTS['C_meta']}",
                        "meta_failed_rounds": (cr.get("meta") or {}).get("failed_rounds"),
                        "recovery_key_opens": f"{rk}/{len(checked)}",
                        "seconds": round(time.time() - t0)},
               ev_c, json.dumps(c["result"], indent=1), extra_fail=after_ok != len(after) or not part_c_ended(cr))


def run_part_d(b):
    t0 = time.time()
    d = b.ag("partD", str(COUNTS["D"]), timeout=COUNTS["D"] * 120 + 1800)
    b.crashscan("0")
    ev_d = list(b.events())
    b.state["events"] = []
    b.guest_fresh = False
    pairs = sum(v["pairs"] for v in d["result"].values())
    refused = sum(v["refused_or_failed"] for v in d["result"].values())
    finish_sub(b, "D", {"pairs": f"{pairs}/{COUNTS['D']}", "refused_or_failed": refused, "seconds": round(time.time() - t0)},
               ev_d, json.dumps(d["result"], indent=1), extra_fail=pairs != COUNTS["D"])


def run_part_e(b):
    t0 = time.time()
    e = b.ag("partE", str(COUNTS["E"]), timeout=COUNTS["E"] * 120 + 1800)
    b.crashscan("0")
    ev_e = list(b.events())
    r = e["result"]
    finish_sub(b, "E", {"signouts": f"{r['ok']}/{COUNTS['E']}", "failed": r["failed"],
                        "deactivate_s_max": round(r["deactivate_s_max"], 2),
                        "end_programs_s_max": round(r["end_programs_s_max"], 2),
                        "running": "/".join(str(r["running_at_signout"][k]) for k in ("files", "sandbox", "container")),
                        "seconds": round(time.time() - t0)},
               ev_e, json.dumps(r, indent=1), extra_fail=r["ok"] != COUNTS["E"])
    # Task T178. Last, after the parts' crash scans: the ABRT is its own.
    s = b.ag("shrinkDied", timeout=3600)["result"]
    record("S-C-died", "The account service ended during a shrink (T178)",
           "a shrink under way is cancelled; it answers again within 30 s, the folder is writable, its files are whole",
           died_ok(s), json.dumps(s, indent=1))


def finish_sub(b, part, counts, evs, note, extra_fail=False):
    # Crashes are counted once, against the part during which they appeared.
    crashes = b.crash_hits + b.console_crashes() + [f"homed ran: {json.dumps(h)[:300]}" for h in b.homed_ran]
    new = crashes[getattr(b, "_crash_seen", 0):]
    b._crash_seen = len(crashes)
    counts = dict(counts)
    counts.update(std_counts(evs, new))
    v = verdict(evs, new, extra_fail)
    line = stress_line(part, v, counts)
    record(f"S-{part}", f"Stress test, Part {part}", "spec 04 section 14.1: no fail condition, limits met",
           v if v != "pass" else True, line + "\n" + note + "\n" + summarize(evs, new), counts=counts)


def ops_plan(n):
    """Part B: n requests of one kind of interruption, at least a third of
    them password changes."""
    k = -(-n // 3)
    rest = n - k
    plan = ["passwd"] * k + ["signin"] * (rest // 3 + (rest % 3 > 0)) + ["update"] * (rest // 3 + (rest % 3 > 1)) \
        + ["signout"] * (rest // 3)
    plan = plan[:n]
    random.shuffle(plan)
    return plan


def console_marks(b):
    t = b.journal_text()
    return {m.group(1): m.group(0) for m in re.finditer(r"AGMARK \d+ OP (?:START|END) (\S+).*", t)}, t


def wait_mark(b, text, timeout):
    end = time.time() + timeout
    while time.time() < end:
        if text in b.journal_text():
            return True
        time.sleep(0.05)
    return False


def watch_console(b, offset, text, timeout):
    """Wait, polling every 2 ms, until `text` appears in the second
    console's log after `offset`."""
    end = time.time() + timeout
    data = b""
    with open(b.journal, "rb") as f:
        f.seek(offset)
        while time.time() < end:
            chunk = f.read()
            if chunk:
                data += chunk
                if text.encode() in data:
                    return True
            else:
                time.sleep(0.002)
    return False


def power_calibrate(b, users):
    """For power cuts, timed from the host: when, after the host launches a
    request, it is seen to start and to end (three of each kind)."""
    seen = {}
    for k in ("signin", "update", "passwd", "signout"):
        starts, ends = [], []
        for j in range(3):
            user = users[j % len(users)]
            b.ag("prep", user, {"signin": "out", "signout": "in"}.get(k, "in"))
            opid = f"cal-{k}-{j}"
            args = ["op", opid, k, user]
            if k == "passwd":
                newpw = f"{user}-{random.getrandbits(48):012x}"
                b.state["users"][user]["alt"] = [newpw]
                b.guest_fresh = False
                args.append(newpw)
            b.ag(*args, background=True)
            t = time.time()
            ok_s = wait_mark(b, f"OP START {opid} ", 60)
            ts = time.time() - t
            ok_e = wait_mark(b, f"OP END {opid} ", 600)
            te = time.time() - t
            if ok_s and ok_e:
                starts.append(ts)
                ends.append(te)
            # Let the request's own bookkeeping finish, then read the state.
            b.run("for i in $(seq 100); do pgrep -f 'ag.py.*op' >/dev/null || break; sleep 0.1; done", timeout=60)
            b.pull_state()
        starts.sort()
        ends.sort()
        seen[k] = (starts[len(starts) // 2] if starts else 0.0, ends[len(ends) // 2] if ends else 1.0)
    print(f"-- power-cut timing from launch (start, end) s: {seen}", flush=True)
    return seen


def refused_by_the_stop(reply):
    """The one refusal that a clean stop is expected to give a request (T2027):
    `Busy`, because everyone is being signed out."""
    error = (reply or {}).get("error", "")
    return error.startswith("Busy: ") and error.endswith("stopped: the folder is being closed")


def part_b(kind, job=None):
    n = B_SHORT_SPLIT[kind] if A.short else share_of(f"B-{kind}", job, "B")
    name = job_name(f"B-{kind}", job)
    b = new_box(name)
    cal = b.ag("calibrate", timeout=900)["result"]
    dur = {k: sorted(v)[len(v) // 2] for k, v in cal.items()}
    users = sorted(b.state["users"])
    pcal = {}
    landed = {"passwd": 0, "signin": 0, "update": 0, "signout": 0}
    tried = dict(landed)
    inflight = {"completed": 0, "failed": 0, "refused": 0}
    t0 = time.time()
    attempts = 0
    plan = ops_plan(n)
    rk_opens, rk_total = 0, 0
    i = 0
    spaces = [("start", b.ag("space")["result"])]
    # An interruption that comes after the request has finished does not
    # count: the request is tried again (a new random moment) until n have
    # landed during a request, up to 3n attempts.
    while sum(landed.values()) < n and attempts < 3 * n:
        op = plan[sum(landed.values()) % len(plan)] if sum(landed.values()) < len(plan) else random.choice(list(landed))
        attempts += 1
        i += 1
        opid = f"{kind}-{i}"
        user = random.choice(users)
        want = {"signin": "out", "signout": "in"}.get(op) or random.choice(["in", "out"])
        b.ag("prep", user, want, timeout=600)
        u = b.state["users"][user]
        newpw = None
        args = ["op", opid, op, user]
        if op == "passwd":
            newpw = f"{user}-{random.getrandbits(48):012x}"
            u["alt"] = [newpw]
            args.append(newpw)
            b.guest_fresh = False
        pre_state = json.loads(json.dumps(b.state))
        tried[op] += 1
        if kind == "power":
            # The guest marks the moment on its second console, a random time
            # into the request; the host, watching that file, kills QEMU at
            # once. The cut landed if the request's end mark is not before it.
            if len(args) == 4:
                args.append("")
            after = random.uniform(0.0, 0.95) * max(dur.get(op, 1.0), 0.02)
            b.read_times()
            offset = os.path.getsize(b.journal) if os.path.exists(b.journal) else 0
            b.ag(*args, "power", f"{after:.4f}", background=True)
            seen = watch_console(b, offset, f"OP CUT {opid} ", dur.get(op, 1.0) + 120)
            b.power_cut(under=(op, user))
            with open(b.journal, "rb") as f:
                f.seek(offset)
                text = f.read()
            was_landed = seen and power_landed(text, opid)
            # The state goes back to before the request (a deep copy), so
            # what is noted about the cut is added after.
            b.state = pre_state
            b.state["events"] += cut_events(seen, text, opid)
            b.state["pace"].setdefault(user, []).append(time.time())
            b.boot()
        else:
            # The guest restarts or kills the service itself, at an exact
            # moment into the request, and measures whether it landed during it.
            if len(args) == 4:
                args.append("")
            after = random.uniform(0.0, 0.95) * max(dur.get(op, 1.0), 0.02)
            r = b.ag(*args, kind, f"{after:.4f}", timeout=1800)["result"]
            was_landed = bool(r.get("landed"))
            if kind == "restart" and was_landed:
                # A clean stop waits for the request in flight: it should
                # complete. One that failed is a finding, reported with its
                # error, not a miss.
                if r.get("ok"):
                    inflight["completed"] += 1
                elif refused_by_the_stop(r.get("reply")):
                    inflight["refused"] += 1
                else:
                    inflight["failed"] += 1
                    # The guest's state is this one's copy at its next command.
                    b.guest_fresh = False
                    b.state["events"].append({"t": time.time(), "kind": "restart-request-failed", "op": opid,
                                              "request": op, "reply": r.get("reply")})
        if was_landed:
            landed[op] += 1
        rk_total += 1
        chk = b.ag("check", "--rk", user, "--ctx", f"B-{opid}", timeout=1800)
        r = chk["result"].get(user, {})
        if r.get("recovery_key_opens"):
            rk_opens += 1
        # Limit 7: the same request then succeeds (a sign-in and a sign-out
        # are the check's own first steps).
        u = b.state["users"][user]
        if op == "passwd" and newpw and u["pw"] != newpw:
            b.ag("prep", user, random.choice(["in", "out"]))
            u = b.state["users"][user]
            u["alt"] = [newpw]
            b.guest_fresh = False
            again = b.ag("op", f"{opid}-again", "passwd", user, newpw)["result"]
            if not again.get("ok"):
                b.state["events"].append({"t": time.time(), "kind": "fail7-same-request-still-fails", "op": opid,
                                          "reply": again.get("reply")})
                b.guest_fresh = False
        elif op == "update":
            again = b.ag("op", f"{opid}-again", "update", user)["result"]
            if not again.get("ok"):
                b.state["events"].append({"t": time.time(), "kind": "fail7-same-request-still-fails", "op": opid,
                                          "reply": again.get("reply")})
                b.guest_fresh = False
        b.ag("prep", user, "out")
        if attempts % 10 == 0:
            sp = b.ag("space")["result"]
            spaces.append((attempts, sp))
            print(f"-- {name}: {attempts} attempts, landed {landed}, /home free {sp.get('free', 0) >> 20} MiB", flush=True)
            write_results()
    b.crashscan("0")
    # Crashes caused by Part B's own kills are not counted (spec): a killed
    # service shows as status=9/KILL, which the pattern does not match.
    b.poweroff()
    total = sum(landed.values())
    counts = {"landed": f"{total}/{n}", "attempts": attempts,
              "passwd": landed["passwd"], "signin": landed["signin"], "update": landed["update"],
              "signout": landed["signout"], "recovery_key_opens": f"{rk_opens}/{rk_total}",
              "boots": b.boots, "seconds": round(time.time() - t0)}
    if kind == "restart":
        counts["inflight_completed"] = inflight["completed"]
        counts["inflight_failed"] = inflight["failed"]
        counts["inflight_refused"] = inflight["refused"]
    need_passwd = -(-n // 3)
    note = f"calibrated durations (s): {json.dumps(cal)}\npower-cut timing: {json.dumps(pcal)}\ntried: {json.dumps(tried)}"
    note += "\n/home free (MiB) at start and every 10 attempts: " + ", ".join(
        f"{a}:{sp.get('free', 0) >> 20}" for a, sp in spaces)
    note += "\nspace at the end: " + json.dumps(spaces[-1][1])[:3000]
    if kind == "restart":
        failed = [e for e in b.state["events"] if e.get("kind") == "restart-request-failed"]
        note += f"\nin-flight requests during a restart: {inflight['completed']} completed, {inflight['failed']} failed, {inflight['refused']} refused because everyone was being signed out"
        note += "".join(f"\n  failed: {json.dumps(e)[:400]}" for e in failed)
    finish(b, name, counts, extra_fail=total < n or landed["passwd"] < need_passwd or rk_opens != rk_total, note=note)


def part_f(job=None):
    n, n_power = share_of("F", job, "F"), share_of("F_power", job, "F_power")
    name = job_name("F", job)
    b = new_box(name)
    t0 = time.time()
    emptied_idx = list(range(1, n, 2))  # every second restart: records emptied
    present_idx = list(range(0, n, 2))
    power = set(random.sample(present_idx, n_power // 2) + random.sample(emptied_idx, n_power - n_power // 2))
    done = {"present": 0, "emptied": 0, "power_cut": 0}
    adopted_ok = 0
    provisional = 0
    for i in range(n):
        empty = i in emptied_idx
        cut = i in power
        if cut and not empty:
            # Signed in when the power goes.
            for u in random.sample(sorted(b.state["users"]), 2):
                b.ag("prep", u, "in")
        if empty:
            b.ag("empty-records", timeout=300)
        pre = json.loads(json.dumps(b.state))
        if cut:
            b.read_times()
            b.power_cut()
            b.state = pre
        else:
            b.poweroff()
        b.boot()
        rc, out = b.run("rouge-accounts list", timeout=120)
        try:
            listed = {u["user"]: u for u in last_json(out)["users"]}
        except (ValueError, IndexError, KeyError):
            listed = {}
        want = set(b.state["users"])
        if set(listed) != want:
            b.state["events"].append({"t": time.time(), "kind": "fail6-accounts-not-known", "restart": i,
                                      "listed": sorted(listed), "emptied": empty})
            b.guest_fresh = False
        b.ag("check", "--ctx", f"F{i + 1}{'-emptied' if empty else ''}{'-cut' if cut else ''}", timeout=1800)
        # The administrator flag, once every user has signed in again (a
        # folder taken back in has only a provisional record until then).
        rc, out = b.run("rouge-accounts list", timeout=120)
        try:
            after = {u["user"]: u for u in last_json(out)["users"]}
        except (ValueError, IndexError, KeyError):
            after = {}
        adm_before = {u: listed.get(u, {}).get("admin") for u in want}
        adm_after = {u: after.get(u, {}).get("admin") for u in want}
        if adm_after != {u: b.state["users"][u]["admin"] for u in want}:
            b.state["events"].append({"t": time.time(), "kind": "fail6-admin-changed", "restart": i,
                                      "admin_after_signin": adm_after})
            b.guest_fresh = False
        elif empty and set(listed) == want:
            adopted_ok += 1
        if empty and adm_before != adm_after:
            provisional += 1
        done["emptied" if empty else "present"] += 1
        done["power_cut"] += cut
        if (i + 1) % 10 == 0:
            print(f"-- {name}: {i + 1}/{n} restarts", flush=True)
            write_results()
    b.crashscan("0")
    b.poweroff()
    counts = {"restarts": f"{i + 1}/{n}", "present": done["present"], "emptied": done["emptied"],
              "power_cut": done["power_cut"], "taken_back_in": f"{adopted_ok}/{done['emptied']}",
              "admin_unknown_until_signin": f"{provisional}/{done['emptied']}",
              "boot_s_max": max(b.boot_seconds), "seconds": round(time.time() - t0)}
    finish(b, name, counts, extra_fail=adopted_ok != done["emptied"])


def part_p(kind, job=None):
    """Part P (spec 26 section 12): password changes interrupted by a power
    cut (kind power) or by killing the service (kind kill). Half of them at
    each step boundary of spec 26 section 6.1 in turn, by the service's test
    hook; half at random moments into the request. After each, both
    passwords are tried on the closed folder: one must open it (fail
    condition 1), never both, and at a step boundary the one the spec says
    (fail condition X); the recovery key must still open it; then the usual
    check of every user (files, lock, sign-out)."""
    count = "P_power" if kind == "power" else "P_kill"
    n = share_of(f"P-{kind}", job, count)
    name = job_name(f"P-{kind}", job)
    b = new_box(name)
    cal = b.ag("calibrate", timeout=900)["result"]
    dur = sorted(cal["passwd"])[len(cal["passwd"]) // 2]
    users = sorted(b.state["users"])
    # One plan for the whole count, of which a job takes its own stretch: the
    # jobs together then go through the steps as one run would.
    first = 0 if job is None else sum(FULL_SHARES[f"P-{kind}"][:job])
    plan = []
    for i in range(first, first + n):
        plan.append(("step", P_STEPS[(i // 2) % len(P_STEPS)]) if i % 2 == 0 else ("random", None))
    t0 = time.time()
    landed, attempts = 0, 0
    by_step = {str(s): 0 for s in P_STEPS}
    by_step["random"] = 0
    table = {k: {"old": 0, "new": 0, "both": 0, "neither": 0, "inconclusive": 0} for k in by_step}
    outcome = {"old": 0, "new": 0, "both": 0, "neither": 0, "inconclusive": 0}
    rk_ok = 0
    left = []
    i = 0
    while landed < n and attempts < 3 * n:
        how, step = plan[landed]
        attempts += 1
        i += 1
        opid = f"P{kind}-{i}"
        user = random.choice(users)
        b.ag("prep", user, random.choice(["in", "out"]), timeout=600)
        u = b.state["users"][user]
        old = u["pw"]
        newpw = f"{user}-{random.getrandbits(48):012x}"
        u["alt"] = [newpw]
        b.guest_fresh = False
        if how != "step":
            after = f"{random.uniform(0.0, 0.95) * max(dur, 0.02):.4f}"
        elif step == "in7":
            after = f"step:6+{random.uniform(0.0, 0.005):.4f}"
        else:
            after = f"step:{step}"
        interrupt = "power" if kind == "power" else "kill"
        pre_state = json.loads(json.dumps(b.state))
        if kind == "power":
            b.read_times()
            offset = os.path.getsize(b.journal) if os.path.exists(b.journal) else 0
            b.ag("op", opid, "passwd", user, newpw, interrupt, after, background=True)
            seen = watch_console(b, offset, f"OP CUT {opid} ", dur + 180)
            b.power_cut(under=("passwd", user))
            with open(b.journal, "rb") as f:
                f.seek(offset)
                text = f.read()
            was_landed = seen and power_landed(text, opid)
            reached = text.find(f"OP REACHED {opid}".encode()) >= 0
            b.state = pre_state
            b.state["events"] += cut_events(seen, text, opid)
            b.boot()
        else:
            r = b.ag("op", opid, "passwd", user, newpw, interrupt, after, timeout=1800)["result"]
            was_landed = bool(r.get("landed"))
            reached = bool(r.get("reached"))
        expect = "either"
        if how == "step":
            expect = "new" if step == "in7" or step >= P_COMMIT else "old"
            if not reached:
                # The service never reached the step: a harness or service fault.
                # (Reached, but the change ended before the interruption: not
                # landed, tried again, like any other.)
                b.state["events"].append({"t": time.time(), "kind": "harness-step-not-reached", "op": opid,
                                          "step": step})
                b.guest_fresh = False
        elif kind == "power":
            expect = expect_after_random_cut(seen, text, opid)
        elif not was_landed:
            expect = "new"  # the change finished before the interruption
        pc = b.ag("pwcheck", user, old, newpw, expect, timeout=600)["result"]
        o = pc["opens"]
        key = "both" if o["old"] and o["new"] else ("old" if o["old"] else ("new" if o["new"] else "neither"))
        if pc.get("errors"):
            # A sign-in failed for a reason other than a refused password:
            # nothing is known about that password (a fail, never "rejected").
            key = "inconclusive"
        if was_landed:
            landed += 1
            label = str(step) if how == "step" else "random"
            by_step[label] += 1
            table[label][key] += 1
            outcome[key] += 1
            rk_ok += bool(pc.get("recovery_key_opens"))
            left.append(f"{how}:{step or after}:{key}")
        b.ag("check", "--ctx", f"{name}-{opid}", timeout=1800)
        if attempts % 10 == 0:
            print(f"-- {name}: {attempts} attempts, landed {landed}/{n}, outcomes {outcome}", flush=True)
            write_results()
    b.crashscan("0")
    b.poweroff()
    evs = b.events()
    counts = {"landed": f"{landed}/{n}", "attempts": attempts,
              "at_step": "/".join(str(by_step[str(s)]) for s in P_STEPS), "random": by_step["random"],
              "old_opens": outcome["old"], "new_opens": outcome["new"], "both_open": outcome["both"],
              "neither": outcome["neither"], "inconclusive": outcome["inconclusive"],
              "image_mismatch": fails(evs, "failX-image-mismatch"), "failX": fails(evs, "failX"),
              "recovery_key_opens": f"{rk_ok}/{landed}", "boots": b.boots, "seconds": round(time.time() - t0)}
    # One line per step for spec 26 section 13: landed, then which opened.
    counts["by_step"] = ";".join(f"{k}:{by_step[k]}:{t['old']}/{t['new']}/{t['both']}/{t['neither']}/{t['inconclusive']}"
                                 for k, t in table.items())
    note = (f"by step (landed:old/new/both/neither/inconclusive): {counts['by_step']}\n"
            f"calibrated passwd seconds: {cal['passwd']}\neach interruption (how:step or moment:which opened "
            f"afterwards):\n" + " ".join(left))
    finish(b, name, counts, extra_fail=landed < n or rk_ok != landed or outcome["both"] or outcome["neither"]
           or outcome["inconclusive"], note=note)


# --- the hard conditions (task T1117) --------------------------------------------

HC = os.path.join(HERE, "hard-conditions-guest.py")
HC_KEPT = "/var/lib/rouge/homes/.ag-kept"
HC_CONDITIONS = {
    "HC1": ("commit", "over and over, a commit of the partition is begun and the service made to ask for another one while "
            "it is written; during each request, or the 2 s from its start, at least one is not heard by btrfs at first "
            "(before T1107, a creation then took 34 s)"),
    "HC2": ("writing", "another account is signed in and writes and flushes without a pause, at least 8 MiB during each request, "
            "or in the second it began in"),
    "HC3": ("full", "another account is signed in, whose folder has been given all the free space above the system's reserve and is "
            "filled again before each request; at most 1 GiB is then free in it and on the partition together, so the new "
            "folder's first space comes from it or from the reserve"),
    "HC4": ("two", "two accounts make each request at the same moment, and both are at work at once"),
    "HC5": ("restart", "each request is made within 3 s of a start of the service: after a restart, or for the sign-out after a "
            "kill, which leaves the folder open"),
    "HC6": ("start", "the first request is made as soon as the machine's console answers, the others at once after it, all "
            "within 60 s of the service's start"),
    "HC7": ("many", "eight accounts are tried at once with wrong passwords, then three of them again and again, while a fourth "
            "signs in, and all of them while it signs out; the service stays the same process, none of it is ended for memory "
            "and it never holds 1000 MiB"),
}


def part_hc():
    """HC1 to HC7: what a person waits for, at the moments when it is most
    likely to be slow, each made on purpose and shown to have been."""
    b = Box("HC")
    b.boot()
    b.push(HC, "/run/ag/hc.py")
    for tid, (cond, how) in HC_CONDITIONS.items():
        t0 = time.time()
        if cond == "start":
            b.run(f"mkdir -p {HC_KEPT} && cp /run/ag/ag.py /run/ag/hc.py /run/ag/guest_lib.py {HC_KEPT}/ && sync", check=True)
            b.poweroff()
            b.boot(prepare=False)
            b.run(f"mkdir -p /run/ag && cp {HC_KEPT}/* /run/ag/", check=True)
        _, out = b.run(f"python3 /run/ag/hc.py {cond} 2>> /run/ag/driver.err", timeout=900)
        if cond == "start":
            b.prepare()
            b.prepared = True
        try:
            r = last_json(out)
        except ValueError:
            _, err = b.run("tail -c 3000 /run/ag/driver.err", timeout=60)
            record(tid, f"Hard condition: {cond} (harness error)", "-", "error", out[-2000:] + "\n" + err)
            continue
        slow = [q for q in r["requests"] if not q["ok"] or q["seconds"] > request_times.limit(q["op"], r["condition"])]
        what = "A person signs in and out while" if cond == "many" else "An account is made, signed in to, its password changed, signed out of and wiped"
        record(tid, f"{what} {r['condition']}",
               f"{how}; every request succeeds, within its limit as its caller sees it (os/tests/request_times.py)",
               r["shown"] and not slow, "\n".join(json.dumps(q) for q in r["requests"]) + f"\n{time.time() - t0:.0f} s in all")
    lock_checks(b)
    b.crashscan("0")
    b.poweroff()


LK = {
    "LK1": ("The lock screen's password check says right or wrong and changes nothing", "asked by the leader of a session "
            "of rouge-signin: the right password and the recovery key are right, another is wrong, signed out and signed "
            "in; the image's header, the area, the mapping and loop devices are as they were, but for the recovery key's "
            "use, which is written down; also with either header copy damaged; the service killed during a check "
            "leaves no loop device"),
    "LK2": ("Only that leader is answered", "closed with no answer: a child of the leader, a sandbox, a second "
            "connection, the leader of another PAM service's session, root; the person's other programs cannot connect; "
            "another account's leader is told the password is wrong; the leader is answered still"),
    "LK3": ("A flood and silence do not keep the lock screen out", "1,000 connections of another program, one that may connect, are closed with "
            "no thread for them; the leader connects and checks during a flood, one from inside its session too; "
            "its silent connection stays; half a "
            "password and silence ends the connection after 10 s"),
    "LK4": ("An accent typed composed or separate is one password", "after creation, a change and a repair, a check "
            "takes all three ways of writing it, with another space too"),
    "LK5": ("Too little memory is said, and no program is ended for a check", "without swap and with less free than a "
            "check needs: not available, memory; the recovery key is right; the kernel ended nothing; free again, the password is right"),
    "LK6": ("A check beside other requests", "two accounts at once are both answered; a sign-out that comes during a "
            "check waits for that check and no longer"),
    "WT1": ("Wrong passwords wait, and a recovery key does not", "at the lock screen: three tries are free, the fourth is "
            "too early even with the right password, also after a restart of the service; the recovery key is right "
            "during the wait, a wrong one is not counted; a right answer sets the count back (task T1307)"),
    "WT2": ("A wrong password is counted before it is answered", "the service killed right after the answer, and between "
            "the count and the answer: the count is there"),
    "WT3": ("A count goes with its account and its password", "a wipe removes it, a new account of the name starts "
            "at none, a change of password and a repair set it back, and no password may have a recovery key's form"),
}


def lock_checks(b):
    """LK1 to LK6 (task T1305) and WT1 to WT3 (T1307), on part HC's machine."""
    try:
        got = b.ag("lock")["result"]
    except Exception:  # noqa: BLE001
        got = {tid: ("error", traceback.format_exc()) for tid in LK}
    for tid in LK:
        record(tid, *LK[tid], *got.get(tid, (False, "not run")))


FA = {
    "FA1": ("A new computer is known as new, and only its setup screen can ask", "State says new; the socket is "
            "rouge-setup's, 0600; another user cannot connect, root is closed without an answer; admin, size and any other "
            "field is refused, and so is a name of the system's; nothing is made"),
    "FA2": ("The recovery key comes before the account, and without a yes there is none", "after the key: no account "
            "in the list, other requests answered in under 2 s, a second creation told busy; the connection dropped, another line sent, the "
            "service killed, or another request for that name: no folder, record, note of the creation or ID range is "
            "left, and the computer is still new; the last of these is told to start again. So is one whose name root gave "
            "to another account meanwhile: that account and both files of ID ranges are untouched"),
    "FA3": ("The first account is whole, and the last of its kind", "Create and Confirm; the one account, an "
            "administrator's, with its name, language, keyboard, privacy answers and ID ranges; when the session of the setup's sign-in starts its row says that the personal setup is due; it signs in with the password and with the recovery "
            "key, not with an earlier key; State says not new and a second Create is refused, after a restart of the service too"),
    "FA4": ("No key and no password in a log", "this start's journal and the service's own logs have none of the keys "
            "that were shown, nor the password, nor the city"),
}


def part_fa():
    """FA1 to FA4 (task T863), on a machine without accounts."""
    b = Box("FA")
    b.boot()
    try:
        got = b.ag("first")["result"]
    except Exception:  # noqa: BLE001
        got = {tid: ("error", traceback.format_exc()) for tid in FA}
    for tid in FA:
        record(tid, *FA[tid], *got.get(tid, (False, "not run")))
    b.crashscan("0")
    b.poweroff()


# --- Containers (task T215) --------------------------------------------------------

CG = os.path.join(HERE, "containers-guest.py")
CT_BEFORE = ["CT1", "CT2", "CT3", "CT5", "CT10", "CT11", "CT6", "CT7", "CT9"]
CT_AFTER = ["CT4", "CT8"]
CT_TITLES = {
    "CT1": ("Each account has its own subordinate IDs", "/etc/subuid and /etc/subgid, root's and 0644, give each of "
            "two signed-in accounts exactly one range of 65536 IDs, of the fixed rule, version 1 (0x70000000 + (ID - "
            "1000) x 0x40000); podman unshare's uid_map and gid_map are the account's own ID and that range; "
            "newuidmap and newgidmap carry cap_setuid and cap_setgid; the ranges the image's systemd was built with "
            "(userdbctl's boundaries) leave the block 0x70000000 to the last range's empty slots alone"),
    "CT2": ("A container with several users inside, made and run with no network", "an image imported from the "
            "image's own programs and built (a RUN step gives files to 1000:1000 and 2000:3000) as the account; "
            "inside, it runs as 1000 and the three files have their three owners; a chown at run time works; from "
            "the host the layer's file is the range's ID 1999:2999 and the running container's process 999:999"),
    "CT3": ("Ranges overlap nothing, and an account can take no other's", "no two ranges overlap; none touches the "
            "system's IDs, nspawn's or nsresourced's container ranges, the foreign range or 2^31 and above; "
            "newuidmap maps an account's own range (the control) and refuses another's and one ID more than its own; "
            "the account cannot write /etc/subuid"),
    "CT4": ("The same ranges after a restart", "the account signs in again; its lines, the third account's and its "
            "maps in podman unshare are the same; the image built before still runs and its files keep their IDs, "
            "inside and from the host"),
    "CT5": ("Storage inside the account's folder only", "Podman's storage is config/xdg/data/containers/storage, its "
            "run root in /run/user/UID; the folder's root is still apps, config, user; no file of the account's ID or "
            "range on any disk outside /home (what is in /tmp, /var/tmp and /dev/shm is recorded)"),
    "CT6": ("Sign-out with containers running leaves none behind", "two containers up (one whose process 1 runs as a "
            "user inside and ignores SIGTERM, one as root inside); the sign-out succeeds, no process of the account's "
            "ID or range is left, the folder is closed"),
    "CT7": ("An account with container storage is wiped, and its range given to no one this boot", "with an image "
            "and a running container, the wipe succeeds and leaves no process of its ID or range, and the journal "
            "names it as slow (its programs have 5 s to end); its lines leave both files; after a restart of the "
            "service, an account created gets neither its ID nor its range"),
    "CT8": ("The service's own operations on a folder holding subordinate IDs' files", "a sign-out (its shrink) and a "
            "sign-in (its space steps) succeed; the layer's file keeps its IDs; the image still runs"),
    "CT9": ("The service fails closed on its two files and its list of given IDs", "at a creation's first step "
            "(the test hook), the new ID is on the list and its lines in both files; while the list, or /etc/subuid, "
            "cannot be written (a copy bound over it), no account is created, a wipe still goes through and its "
            "line goes at the next refresh; the mode of both files is repaired when only it was wrong"),
    "CT10": ("A container reads no kernel log and loads no unused module", "as root inside a container, dmesg fails, "
             "while root on the machine reads the log; asking netlink for the nbd family, which the kernel has as a "
             "module, loads nothing, and the kernel answers that there is no such family (task T513)"),
    "CT11": ("A container that asks for the card opens it, one that does not reaches none", "on the machine's virtio "
             "card: --device system/gpu=all gives the render node alone, opened as the container's root and as another "
             "user; a container that did not ask has no graphics device; nvidia.com/gpu is refused; podman info lists "
             "the name; the account cannot write a description. It opens the node and does not draw (task T1562)"),
}


GB_DISK = "20G"


def gb_in(a):
    return a.get("ok") is True and a.get("files_whole") is True and a.get("rule") is True


def gb_out(o):
    return o.get("ok") is True and o.get("outcome") == "closed" and not (o.get("shrink") or {}).get("error")


def gb_alone_ok(r):
    s = r["signout"].get("shrink") or {}
    return (r.get("created") is True and len(r.get("accounts") or []) == 1 and gb_in(r["signin"]) and gb_out(r["signout"]) and gb_in(r["again"])
            and "moved" not in s and s.get("to", 0) == s.get("cut") and s.get("to", 0) > 3 << 30 and s.get("seconds", 1e9) < 3)


def gb_waits_ok(r):
    """Every request within its limit (request_times.py), made during a
    shrink; those that wait for the space lock ended it, and a sign-out did
    not. The new account's folder is usable and grows at a later pass, and
    the sign-outs are clean."""
    limits = {"signin": 5, "create": 7, "first": 5, "signout": 5}
    if not (r.get("created") is True and all(
            (r.get(k) or {}).get("ok") is True and r[k]["resize_under_way"] and r[k]["client_seconds"] <= limit
            and r[k]["shrink_ended_for_it"] is (k != "signout") for k, limit in limits.items())):
        return False
    f = r["first"]
    return (f.get("free_mib", 0) >= 128 and f.get("size_mib_after_pass", 0) > f.get("fs_size", 1 << 62) >> 20
            and all(gb_out(r.get(k) or {}) for k in ("signout", "signout_third", "signout_user")))


def gb_back_ok(r):
    s = r["signout"].get("shrink") or {}
    return (r.get("created") is True and gb_out(r["signout"]) and gb_in(r["again"]) and s.get("moved", 0) > 0 and s.get("to", 1 << 62) + (1 << 30) <= s.get("cut", 0)
            and r["signout"].get("image_allocated", 1 << 62) <= s["to"] + (256 << 20) and s.get("seconds", 1e9) < 15
            and r["signout"].get("words") == ["active", "closing", "inactive"] and r["signout"].get("status") == "closing")


def gb_during_ok(r):
    return (sum(1 for x in r.values() if x.get("running")) >= 2 and all(gb_in(x["again"]) for x in r.values())
            and gb_in(r["signin"]["result"] or {}) and gb_out(r["signin"]["signout"]) and r["restart"]["result"] is True and r["killed"]["result"] is True)


def gb_after_ok(r):
    return gb_in(r.get("signin") or {}) and (r.get("loop") or {}).get("direct_io") is True and r.get("trash") is True and (r.get("scrub") or {}).get("code") == 0 and r.get("kernel") == []


def qmp(path, command, arguments):
    """One command to a machine's QMP socket."""
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(30)
        s.connect(path)
        f = s.makefile("rw")
        f.readline()
        for cmd in ({"execute": "qmp_capabilities"}, {"execute": command, "arguments": arguments}):
            f.write(json.dumps(cmd) + "\n")
            f.flush()
            while True:
                r = json.loads(f.readline())
                if "return" in r or "error" in r:
                    break
            if "error" in r:
                raise RuntimeError(f"QMP {cmd['execute']}: {r['error']}")


def disk_writes_held(path, rate):
    """The machine's disk held to `rate` bytes of writes a second; 0 frees it."""
    qmp(path, "block_set_io_throttle", {"device": "main", "bps": 0, "bps_rd": 0, "bps_wr": rate,
                                        "iops": 0, "iops_rd": 0, "iops_wr": 0})


TOLD_SIZE, TOLD_RATE = 128 << 20, 10 << 20


def gb_told_ok(r):
    # Held to the rate, the whole size takes this long to arrive; less a fifth
    # for what the throttle lets through at once.
    return (r.get("direct_io") is True and r.get("block") == 4096 and r.get("on_disk_when_told", 0) >= r.get("size", 1 << 62)
            and r.get("told_seconds", 0) >= 0.8 * TOLD_SIZE / TOLD_RATE)


def gb_wipe_ok(r):
    s = r.get("shrink") or {}
    return r.get("open") is True and len(r.get("accounts", [])) > 1 and r.get("ok") is True \
        and bool(s.get("skipped")) and "cut" not in s and "moved" not in s and r.get("second mount") == [True, False]


def part_gb():
    """GB1 to GB9: what a sign-out gives back of an emptied folder (T617,
    D404; spec 31 section 5b). A machine of its own, its disk made 20 GiB so
    that a folder of 4 GiB can be emptied beside the reserve."""
    b = Box("GB")
    sh("qemu-img", "resize", "-q", b.disk, GB_DISK)
    b.state["seed"] = A.seed
    qsock = os.path.join(tempfile.mkdtemp(prefix="gb-"), "qmp.sock")  # short: a socket path has a length limit
    atexit.register(shutil.rmtree, os.path.dirname(qsock), True)
    b.drive_opts, b.extra_args = ",id=main", ["-qmp", f"unix:{qsock},server=on,wait=off"]
    b.boot()
    r = b.ag("gb-alone", "g1", timeout=900)["result"]
    record("GB1", "With one account, a sign-out only cuts the folder's empty end",
           "a folder filled with 4 GiB and emptied to 512 MiB at its end: signed out with no chunk moved, under 3 s for the cut; the same person signs in right after, every file whole",
           gb_alone_ok(r), json.dumps(r, indent=1))
    disk_writes_held(qsock, TOLD_RATE)
    try:
        r = b.ag("gb-told", "g1", str(TOLD_SIZE), timeout=600)["result"]
    except BaseException:
        try:
            disk_writes_held(qsock, 0)
        except Exception as e:  # noqa: BLE001
            # What stopped the reading is the error to see.
            print(f"GB8: the disk's writes were not given free again: {e!r}", flush=True)
        raise
    # After a good answer a failure here ends the part: the disk would stay
    # slow for what follows.
    disk_writes_held(qsock, 0)
    record("GB8", "A write told as done is on the disk",
           "the disk held to 10 MiB of writes a second, 128 MiB written into a folder, each part handed to the disk and waited for, nothing flushed: "
           "all of it has reached the disk when the program is told so, and no sooner than the disk can take it; the folder's loop device has direct I/O and 4096-byte blocks",
           gb_told_ok(r), json.dumps(r, indent=1))
    # g2 is given a file in its Trash (task T783). From GB3 on, g2 is the one
    # signed out.
    r = b.ag("gb-back", "g1", "g2", timeout=1800)["result"]
    record("GB2", "With another account, a sign-out gives back what an emptied folder holds",
           "the same folder once a second account exists: at least 1 GiB more is given back than by the cut, in under 15 s; the account reads active, closing, inactive meanwhile, "
           "and nothing else; the same person signs in right after, every file whole; once for each of two folders, "
           "the second with its file in the Trash whole",
           gb_back_ok(r) and gb_back_ok(r["second"]) and r["second"]["trash"] is True, json.dumps(r, indent=1))
    r = b.ag("gb-during", "g2", "g1", timeout=1800)["result"]
    record("GB3", "Another person signs in, or the service is restarted or killed, while a sign-out gives back",
           "one of each, two at least while a resize runs: the other person's sign-in works and the sign-out ends well; after each, the first person signs in, every file whole",
           gb_during_ok(r), json.dumps(r, indent=1))
    cuts, landed = [], 0
    while landed < 3 and len(cuts) < 6:
        c = {}
        b.ag("gb-ready", "g2", timeout=900)
        offset = os.path.getsize(b.journal) if os.path.exists(b.journal) else 0
        b.read_times()
        b.ag("gb-cut", "g2", background=True)
        c["seen"] = watch_console(b, offset, "GB CUT running=", 300)
        b.power_cut(under=("signout", "g2"))
        with open(b.journal, "rb") as f:
            f.seek(offset)
            c["running"] = b"GB CUT running=1" in f.read()
        landed += c["running"]
        b.boot()
        c["after"] = b.ag("gb-after", "g2", timeout=900)["result"]
        cuts.append(c)
    record("GB4", "The power is cut while a sign-out gives back: the folder opens and every file is whole",
           "three cuts while a resize runs: at the next start the sign-in works, every file has its checksum, the folder's space is set aside, a scrub of its file system "
           "finds nothing, and the kernel reports no error",
           landed >= 3 and all(gb_after_ok(c["after"]) for c in cuts), json.dumps(cuts, indent=1))
    offs = []
    while not (offs and offs[-1]["running"]) and len(offs) < 3:
        o = {}
        b.ag("gb-ready", "g2", timeout=900)
        offset = os.path.getsize(b.journal) if os.path.exists(b.journal) else 0
        b.read_times()
        b.ag("gb-off", "g2", background=True)
        o["seen"] = watch_console(b, offset, "GB OFF running=", 300)
        t0 = time.time()
        while b.v.alive() and time.time() - t0 < 180:
            time.sleep(0.5)
        o["off"], o["seconds"] = not b.v.alive(), round(time.time() - t0, 1)
        # A machine that did not switch itself off is cut, and fails below.
        b.power_cut(under=("signout", "g2"))
        with open(b.journal, "rb") as f:
            f.seek(offset)
            o["running"] = b"GB OFF running=1" in f.read()
        b.boot()
        o["after"] = b.ag("gb-after", "g2", timeout=900)["result"]
        offs.append(o)
    record("GB6", "The machine is switched off while a sign-out gives back: the folder opens and every file is whole",
           "`systemctl poweroff` while a resize runs: the machine is off within 180 s; at the next start the sign-in works, every file has its checksum, "
           "the file in the Trash is whole, a scrub of the file system finds nothing, and the kernel reports no error",
           offs[-1]["running"] and all(o["off"] and gb_after_ok(o["after"]) for o in offs), json.dumps(offs, indent=1))
    r = b.ag("gb-wipe", "g2", timeout=300)["result"]
    record("GB7", "A wipe of a signed-in person gives nothing back first",
           "with another account on the machine: the wipe succeeds, and its sign-out cuts and moves nothing of the folder that is removed next; "
           "the folder's second mount, with its Trash, is gone with it",
           gb_wipe_ok(r), json.dumps(r, indent=1))
    r = b.ag("gb-waits", "g1", "g3", "g4", timeout=900)["result"]
    record("GB9", "A sign-in, a sign-out and a creation do not wait for a resize that nobody waits for",
           "the space manager's shrink of a signed-in person's folder made not to end, the partition under its reserve: another person signs in and out, "
           "an account is created and signs in for the first time, each during such a shrink, each held to the ordinary limit of its request",
           gb_waits_ok(r),
           json.dumps(r, indent=1))
    space_checks(b)
    b.crashscan("0")
    crashes = b.crash_hits + b.console_crashes()
    evs = [e for e in b.events() if e["kind"] not in INFO_EVENTS]
    b.poweroff()
    record("GB5", "No crash and no failed check during part GB", "no crash line, no event",
           not crashes and not evs, "\n".join(crashes[:20]) + "\n" + json.dumps(evs)[:4000])


SPC = {
    "SPC2": ("An ordinary account's answer on where the space is holds nothing of another", "read whole: the version, view, serial, time, the "
             "capacity and the six parts, which add up to it; no name or user ID of another account"),
    "SPC3": ("An administrator's role given and taken shows at once", "with the role: a line for each other account, adding up to "
             "the others' figure; without it: none; each as soon as the change is answered, with a higher serial"),
    "SPC4": ("Only its account reads a file, and nobody but root writes it", "root's, its account's group, 0440, in root's folder 0755; "
             "another account cannot read it; its own cannot write, add, remove, replace or open it up"),
    "SPC5": ("A folder in the middle of a step is said, never counted as whole", "while another's sign-out is held: the others and "
             "the unused space in part, busy; whole again after"),
    "SPC6": ("A stopped service leaves no figures behind", "stopped: no file; started or killed: written anew, above every old serial"),
    "SPC8": ("No file is left to the next one", "gone at sign-out and at wipe, before they are answered; a new account reads only its own"),
    "SPC9": ("The figures are the disk's own", "two accounts, one signed out, after writes in each: capacity, used, free, others and "
             "system against root's stat and statvfs, and the parts add up"),
    "signed-in": ("The accounts of the space checks sign in", "-"),
}


def space_checks(b):
    """SPC2 to SPC6, SPC8 and SPC9 (task T803), on part GB's machine."""
    try:
        got = b.ag("spc", timeout=1800)["result"]
    except Exception:  # noqa: BLE001
        got = {tid: ("error", traceback.format_exc()) for tid in SPC}
    for tid in SPC:
        record("SPC-in" if tid == "signed-in" else tid, *SPC[tid], *got.get(tid, (False, "not run")))


AC = {
    "AC1": ("Each person is told of their own account, an administrator of everybody's", "with three signed in: an ordinary account's "
            "file has its one row and no trace of another, an administrator's all three, each exactly one of its own; root's, the "
            "account's group, 0440, in root's folder; no other account reads it and its own cannot write, remove, open up or add one; at "
            "a sign-out its file is gone and the administrator's says so before the answer"),
    "AC2": ("A person's program changes their own account alone", "display name, language and keyboard, then the computer's again: the "
            "caller's file and the administrator's say so at the reply, the third person's is not written and the others' records are "
            "as they were; the same press again is refused as changed, a value that cannot be is named, a call that names an account "
            "is none, and 8192 bytes are read and no more; the service's log has the changes and no other call; the privacy answers change "
            "one at a time, are told to nobody else and among the events, and location on takes the city away"),
    "AC3": ("A right given or taken, and a record that cannot be read, show at once", "the right given: everybody in the file before the "
            "answer; taken: its own row alone, the other revisions as they were; an administrator's call is refused to anybody else "
            "and read for an administrator; a record that cannot be read: its account's file gone, the administrator's "
            "list not complete, an ordinary account's file not written; whole again after, and its own program answered at once"),
    "AC4": ("Only a person's own programs may ask, outside a sandbox", "an app in a sandbox as Flatpak makes one, given the socket, root, a "
            "service of the system and a unit of the system that runs as the person are refused; the person's own program is answered"),
    "AC5": ("The file comes before the reply, whatever happens between the two", "the service killed between them, between the record and "
            "the file, and before the record: no reply, and the next service's file has the change; another request in the way: busy after 10 s with nothing "
            "done; a new file that cannot be written: not known, with no old file left, and written before the next reply once it can be; no file while the "
            "service is stopped"),
    "AC6": ("One person's flood keeps nobody out", "four silent connections and new ones without end, then changes without a pause: the fifth "
            "is closed without a word, another person's changes are each answered in under 3 s, and the flood's own person is signed out"),
    "AC7": ("A person sets their own password", "three wrong ones are free and the right one is then too early, with the seconds; the screens' "
            "count is not touched, and a recovery key that is not theirs is wrong; set: the file says so at the reply, the new one signs in and the old "
            "one does not; the service killed on each side of the step that decides: no reply, one of the two holds, as the file says, and the "
            "wrong tries are forgotten with the old one"),
    "AC8": ("A person removes their own account", "the last administrator is refused; told as it begins, the sign-in screen asked for before the "
            "folder closes; the caller gone: nothing removed; beside a new password "
            "that is being set: changed, once it is, and no try; the service killed before the removal is written down: the account is whole, and "
            "after: the next service removes it, its counts and its note; from start to end, one of two administrators: nothing of it left, nobody else "
            "signed out, and the one who stays may not be removed"),
    "AC9": ("An administrator removes another person's account", "refused with no try: their own, an old press, somebody signed in whom the "
            "page has as signed out, and anybody who is no administrator; somebody who signed in while the password was checked is not removed, nor "
            "a name that was made again; the service killed after the sign-out: the account is whole, and once it is written down: the next service "
            "removes it; somebody who is signed out; their programs are told of the end first; the program that asked gone after it had begun: done whole; "
            "from start to end: the file says so at the reply, nothing of the account left and nobody else signed out"),
    "AC10": ("An administrator gives and takes the right", "the last one keeps it; given: both files say so at the reply, and what is so already "
             "changes nothing; one of two takes their own; the service killed while it is given: the next one gives it; two administrators at each "
             "other: one is done, the other is refused as none, at once if it asks when that is written down; one removed while they take the "
             "other's right: removed, and the right stays; the idle guard goes by it at once, in a session that began before, "
             "and tells a program that watches all along"),
    "AC11": ("An administrator sets the app data switch", "off for everybody at first; their own on, another's on and off, and somebody's who is "
             "signed out: the files of both say so at the reply, the third person's is not written, and what is so already changes nothing; off "
             "holds with an old revision, and the old press for on is then refused as changed; the service killed while it is set: the next one "
             "has set it, and the others are as they were"),
    "AC12": ("Anybody else switches it off for themselves alone", "refused with nothing changed: an administrator's off, another's on "
             "or off, an account that there is not, and their own off from a sandbox; their own on, as it is, stays; their own off is done, and "
             "not on again with no desktop to ask at; a second administrator sets another's, "
             "and none from the moment that the right is taken, when their own stays as it is"),
    "AC13": ("The switch is in the account's record alone", "the folder's copy of the record and the header's do not have it; written into the "
             "folder's by hand, it counts for nothing when the account is taken back in, and the display name beside it does; set by an "
             "administrator before the next sign-in, it stays; beside a removal under way it is set in under 2 s and an old press is "
             "changed within 1 s, and only an account that there is not waits for its end; one that is gone is changed"),
    "AC14": ("A person makes a new recovery key", "an old press and the old key are refused, with no try; a key is shown and nothing on the disk is "
             "another than before; a second one meanwhile is busy; the page closed, the account changed or the service killed before Confirm: the old "
             "one alone opens; confirmed: the file says so at the reply, the new one alone opens and signs in; the service killed on each side of the "
             "step that decides: no reply, and one of the two alone opens; no key is in a log"),
    "AC15": ("An administrator adds an account", "refused with no try: anybody else, a name that somebody has or that cannot be; a full disk: space, "
             "and nothing left; while the key waits there is no account, and the name is taken for another administrator; the page closed, the right "
             "taken or the service killed before Confirm: nothing left; confirmed: the file says so at the reply; the service killed on each side of "
             "the record: no account, or a whole one; the new person is told what an administrator knows until each is replaced, which the same password again does not do, and then nothing of "
             "it opens; its own row alone says that the personal setup is due, until its own call ends that; no key and no first password is in a log"),
    "AC16": ("An administrator gives somebody a new password", "refused with no try: anybody else, their own account, somebody without a third key, an "
             "old press, a value that cannot be, their own recovery key for the password; a wrong password is one; done: the file says so at the reply, "
             "the new one opens the folder and the old one does not, every file is whole, the counts of wrong tries are set back, and the person is told "
             "who did it; the service killed on each side of the step that decides: one of the two alone opens, and it is told only where it was done; a "
             "password by the recovery key and a sign-in with it are told; no password is in a log"),
    "AC17": ("A person switches advanced protection on and off", "not while an administrator knows their password, nor for an administrator; the page "
             "closed: nothing has changed; confirmed: their password and the new key alone open the folder, and an administrator is refused; off by the "
             "password alone, and then an administrator can again; the service killed on each side of the step that decides, for both; each whole, once"),
    "AC18": ("Who can give a new password as administrators and folders come and go", "one is made an administrator and the other steps down: the new one "
             "can; one made by root waits for another's password, and one who was added needs keys of their own; a folder taken back in and a lost pair: "
             "nobody can, no slot is left over, and the person can allow it again"),
    "AC19": ("An administrator switches dev mode on and off for themself", "refused with no try: on without a password, off with one, an old press, "
             "anybody who is no administrator; a sandbox too; a wrong password is one; done: their own file says so at the reply and another "
             "administrator's never does; on already nothing changes; a restart of the service, which signs everybody out, leaves it; off needs no "
             "password and any revision does; the recovery key does as the password; the service killed before the change is written down and after: "
             "off, and on"),
    "AC20": ("Dev mode goes with the right of an administrator", "taken by another administrator, by the person and by root's request, each with dev "
             "mode on: the record and their file say off with it, and off when the right is given again; a file written while the right is being "
             "taken says off; the service killed then: both are gone at the next start; a folder taken back in: off, and the folder's copy does not "
             "have it"),
}


def part_ac():
    """AC1 to AC20 (tasks T1813, T1607, T2341, T2352): what a person's own programs read and ask of the
    accounts, on a machine without accounts."""
    b = Box("AC")
    b.boot()
    try:
        got = b.ag("calls", timeout=900)["result"]
    except Exception:  # noqa: BLE001
        got = {tid: ("error", traceback.format_exc()) for tid in AC}
    for tid in AC:
        record(tid, *AC[tid], *got.get(tid, (False, "not run")))
    b.crashscan("0")
    b.poweroff()


def part_ct():
    """CT1 to CT8: rootless Podman as signed-in accounts, with their
    subordinate IDs (task T215). The guest has no outside network (QEMU's
    restrict=on): the image is made in the guest from its own programs.
    os/tests/containers-guest.py does the checks; the machine starts again
    between its two phases."""
    t0 = time.time()
    b = Box("CT")
    b.netdev = ",restrict=on"
    # A graphics card for CT11: virtio's, which has a render node.
    b.extra_args = ["-device", "virtio-gpu-pci"]
    pw = {u: f"{u}-ct-{random.getrandbits(48):012x}" for u in ("ct1", "ct2", "ct3")}
    phase = "CT-before"
    try:
        b.boot()
        b.run("mkdir -p /run/ct && chmod 755 /run/ct", check=True)
        b.push(CG, "/run/ct/cg.py")
        rc, out = b.run(f"python3 -I /run/ct/cg.py before ct1 '{pw['ct1']}' ct2 '{pw['ct2']}' ct3 '{pw['ct3']}' "
                        f"2>/run/ct/cg.err", timeout=1800)
        res, carry = sv_take(out, CT_BEFORE, phase)
        for tid, passed, evidence in res:
            record(tid, *CT_TITLES[tid], passed, evidence)
        _, out = b.run(f"python3 -I /run/ct/cg.py spc7 ct1 '{pw['ct1']}' 2>>/run/ct/cg.err", timeout=900)
        sp = last_json(out)
        inside = sp["container"]
        record("SPC7c", "A container does not see the files of where the space is", "rootless Podman runs and finds no "
               "/run/rouge, while the account's file is there outside (task T803)",
               sp["file"] in sp["host"].split() and inside[0] == 0 and "ran" in inside[1] and "SEEN" not in inside[1], json.dumps(sp))
        phase = "CT-after"
        b.poweroff()
        b.boot()
        b.run("mkdir -p /run/ct && chmod 755 /run/ct", check=True)
        b.push(CG, "/run/ct/cg.py")
        b.push(None, "/run/ct/carry.json", json.dumps(carry).encode())
        rc, out = b.run(f"python3 -I /run/ct/cg.py after ct1 '{pw['ct1']}' ct3 /run/ct/carry.json "
                        f"2>/run/ct/cg.err", timeout=900)
        res, _ = sv_take(out, CT_AFTER, phase)
        for tid, passed, evidence in res:
            record(tid, *CT_TITLES[tid], passed, evidence)
    except Exception:  # noqa: BLE001
        err = ""
        if b.v:
            _, err = b.run("tail -c 3000 /run/ct/cg.err", timeout=60)
        record(phase, f"Containers, {phase[3:]} (harness error)", "-", "error", traceback.format_exc() + "\n" + err)
        b.poweroff()
        return
    record("CT-time", "Part CT's cost", "recorded", True, f"{time.time() - t0:.0f} s, two boots included")
    b.poweroff()


TRG = os.path.join(HERE, "trash-guest.py")
TR_TITLES = {
    "TR1": ("A new account has its Trash", "~/user is `files` with the standard folders, the person's, 0700; the volume "
            "with its Trash at /home/.volume/<uid>; a file goes there in one rename; closed at sign-out"),
    "TR2": ("A folder of the second layout opens with its Trash", "~/user is `files`; the whole volume is at "
            "/home/.volume/<uid>, root's, 0750, which another person cannot enter and a unit with ProtectHome= does not see; one rename without replacing moves a "
            "file to the Trash and back; kept through a killed service and a repair; closed at sign-out with a program in "
            "the Trash, at an orderly restart and by a wipe"),
    "TR3": ("A folder of the second layout that is not whole", "a missing Trash is made again, with a line in the journal; a "
            "mark this version does not know, and a missing `files`, refuse in words and leave nothing open"),
    "F21": ("A sandboxed app sees no Trash", "with ~/user and every grant the ceiling gives, nothing of the Trash is in its "
            "view, and a folder it holds open while the folder is moved to the Trash leads nowhere"),
    "TR4": ("An account from before the Trash is moved at a sign-in", "once; names, contents, dates, modes, attributes, "
            "hard links, subvolumes and sparse files compare equal; a move that fails signs in the old way, with a line in "
            "the journal, and is tried again"),
}


def part_tr():
    """TR1 to TR5 and F21 (task T783): the two layouts of the `user` volume,
    in one machine; os/tests/trash-guest.py does the checks."""
    b = Box("TR")
    b.netdev = ",restrict=on"

    def start():
        # /run is in memory: the files are put there at each boot.
        b.boot()
        b.run("mkdir -p /run/tr && chmod 755 /run/tr", check=True)
        b.push(TRG, "/run/tr/trash-guest.py")
        b.push(FG, "/run/tr/fg.py")
        b.push(FG_REPO, "/run/tr/flatpak-repo.sh")
        b.run("chmod 644 /run/tr/*", check=True)

    start()
    rc, out = b.run("python3 /run/tr/trash-guest.py 2>/run/tr/err", timeout=1500)
    try:
        r = last_json(out)
    except ValueError:
        _, err = b.run("tail -c 3000 /run/tr/err", timeout=60)
        record("TR1", "Trash tests (harness error)", "-", "error", out[-3000:] + "\n" + err)
        b.poweroff()
        return
    for tid, (title, criterion) in TR_TITLES.items():
        t = r.get(tid) or {"checks": {}, "seen": "no result"}
        bad = [k for k, v in t["checks"].items() if not v]
        record(tid, title, criterion, bool(t["checks"]) and not bad,
               f"failed: {bad}\n" + json.dumps(t, indent=1)[:5000])
    # The power cut after each step of the move, a boot each.
    failed, seen = [], {}
    for step in range(1, 6):
        try:
            _, out = b.run(f"python3 /run/tr/trash-guest.py cut {step} 2>/run/tr/err", timeout=900)
            assert last_json(out)["paused"], "the sign-in did not stop there: " + out[-2000:]
            b.power_cut()
            start()
            _, out = b.run(f"python3 /run/tr/trash-guest.py after {step} 2>/run/tr/err", timeout=900)
            t = last_json(out)
            failed += [f"step {step}: {k}" for k, v in t["checks"].items() if not v]
            seen[step] = t["seen"].get("differences")
        except Exception:  # noqa: BLE001 - this row's own
            _, err = b.run("tail -c 2000 /run/tr/err", timeout=60)
            failed.append(f"step {step}: {traceback.format_exc()[-1500:]} {err}")
            break
    record("TR5", "A power cut at each step of the move", "at the next sign-in the account is moved, once, everything "
           "compares equal and no copy is left", not failed, f"failed: {failed}\n" + json.dumps(seen, indent=1)[:3000])
    b.poweroff()


def part_t32():
    """The translator for 32-bit programs in an app's sandbox (task T2408;
    os/tests/translate-32-sandbox-guest.py). With TRANSLATE_32_TRIAL, a tar of
    programs made by os/translate-32/tests/sandbox.sh, a trial as well, whose
    facts are recorded and not judged."""
    title = "A 32-bit program in an app's sandbox runs only while the translator is switched on"
    crit = ("In a signed-in person's Flatpak app, under the sandbox's filter: a 32-bit program is ended (exit 159) with the "
            "translator off; after `systemctl start rouge-translate-32` it writes its line and ends as written; after "
            "stop it is ended again and nothing is registered")
    if A.arch != "x86_64":
        record("TS1", title, crit, "recorded", "the translator is x86_64 only")
        return
    trial = os.environ.get("TRANSLATE_32_TRIAL")
    b = Box("T32")
    b.netdev = ",restrict=on"
    if trial:
        # Whole blocks: a disk's end is otherwise cut off.
        disk = os.path.join(A.work, "trial.raw")
        shutil.copyfile(trial, disk)
        os.truncate(disk, (os.path.getsize(disk) + 1048575) // 1048576 * 1048576)
        # A screen and a way to take its picture, for the trial's window; a socket path has a length limit.
        qsock = os.path.join(tempfile.mkdtemp(prefix="t32-"), "qmp.sock")
        atexit.register(shutil.rmtree, os.path.dirname(qsock), True)
        b.extra_args = ["-drive", f"file={disk},format=raw,if=none,id=t32,readonly=on",
                        "-device", "virtio-blk-pci,drive=t32,serial=t32", "-vga", "none",
                        "-device", "virtio-vga,xres=1280,yres=800", "-qmp", f"unix:{qsock},server=on,wait=off"]
    b.boot()
    for name, dst in (("flatpak-guest.py", "fg.py"), ("flatpak-repo.sh", "flatpak-repo.sh"),
                      ("translate-32-guest.py", "g40.py"), ("translate-32-sandbox-guest.py", "t32.py")):
        b.push(os.path.join(os.path.dirname(FG), name), f"/run/ag/{dst}")
    b.ag("setup", "u1")
    b.ag("prep", "u1", "in")
    _, out = b.run("python3 -I -B /run/ag/t32.py u1 2>/run/ag/t32.err", timeout=900)
    try:
        r = last_json(out)
    except ValueError:
        r = {"harness_error": out[-2000:]}
    want = {"filter": "2\nexit 0", "off": "exit 159", "on": "ran32\nexit 7", "off-after": "exit 159"}
    got = {k: r.get(k, "").replace("\r", "") for k in want}
    switched = [r.get(k, {}).get("registered") for k in ("start", "stop")]
    record("TS1", title, crit, got == want and switched == [True, False], json.dumps(r, indent=1))
    if trial:
        _, out = b.run("python3 -I -B /run/ag/t32.py u1 /dev/disk/by-id/virtio-t32 2>/run/ag/t32.err", timeout=2400)
        try:
            r = last_json(out)
        except ValueError:
            r = {"harness_error": out[-4000:]}
        record("TS2", "The trial: the translator's test programs in the sandbox", "recorded, not judged",
               "error" if "harness_error" in r else "recorded", json.dumps(r, indent=1))
        r = {}
        for step, args in (("shown", "window /dev/disk/by-id/virtio-t32"), ("end", "window-end")):
            _, out = b.run(f"python3 -I -B /run/ag/t32.py u1 {args} 2>/run/ag/t32.err", timeout=900)
            try:
                r[step] = last_json(out)
            except ValueError:
                r[step] = {"harness_error": out[-4000:]}
            if step == "shown":
                picture = os.path.join(os.path.abspath(A.out), "t32-window.png")
                qmp(qsock, "screendump", {"filename": picture, "format": "png"})
        record("TS3", "The trial: a 32-bit program with a window in the sandbox", "recorded, not judged",
               "error" if any("harness_error" in v for v in r.values()) else "recorded", json.dumps(r, indent=1))
    b.poweroff()


# --- the parts --------------------------------------------------------------
# The one table of the parts (task T1498). A part is one row: its function,
# the job of the short test that runs it, the job of the full test (run by
# hand), and what the verdict wants from it, a line in stress-results.txt for
# each name in `stress`, or else a result for each test ID in `ids`.
# accounts.yml asks this file for its matrix (`jobs`), each job's arguments
# (`args`) and the verdict's wanted list (`wanted`); `check` fails a part
# without a row (lint). A job runs its parts in the table's order.

class Part:
    def __init__(self, name, run, short=None, full=None, stress=(), ids=()):
        self.name, self.run, self.short, self.full = name, run, short, full
        self.stress, self.ids = tuple(stress), tuple(ids)


def numbered(prefix, last, leave_out=()):
    return tuple(f"{prefix}{i}" for i in range(1, last + 1) if i not in leave_out)


def stressed(name, run, short=None, full=None, lines=None):
    return Part(name, run, short, full, stress=lines or (name,))


# The short test's jobs run side by side, each at most about 15 minutes with
# its preparation (T1491), by the parts' times in base runs of 2026-12-24
# (seconds, in each row's note). P-power and FP are longer alone; each is a
# job of its own.
TABLE = [
    # The ordinary path (500 s) and speaker protection (45 s).
    Part("O", part_o, "O", "O", ids=numbered("O", 36, (24,))),
    Part("AD", part_ad, "O", "O", ids=numbered("AD", 3)),
    # A 32-bit program in an app's sandbox (T2408; a start, one account, five runs).
    Part("T32", part_t32, "O", "O", ids=("TS1",)),
    # The Flatpak tests (640 s).
    Part("FP", part_fp, "short-1", "O", ids=numbered("F", 20, (4,)) + ("F22", "F23", "F24", "F25", "F26", "F27", "F28", "F29", "F30", "F31", "F32", "F33", "F34", "F35", "F36", "F37", "F38", "F39", "SPC7")),
    # Part P's power cuts (790 s).
    stressed("P-power", functools.partial(part_p, "power"), "short-2"),
    # Part P's kills (310 s), Part A (190 s), and the question at an app's first
    # start (not measured on a runner yet).
    stressed("P-kill", functools.partial(part_p, "kill"), "short-3"),
    Part("RP", part_rp, "short-3", "O2", ids=numbered("RP", 9)),
    stressed("A", part_a, "short-3"),
    # 400 s and 160 s, plus dictation service (T2621).
    stressed("B-power", functools.partial(part_b, "power"), "short-4"),
    stressed("B-frontend", functools.partial(part_b, "frontend"), "short-4"),
    Part("DT", part_dt, "short-4", "O2", ids=numbered("DT", 3)),
    # 350 to 500 s.
    stressed("CDE", part_cde, "short-5", lines=("C", "D", "E")),
    # What a person's own programs ask of the accounts (110 s).
    Part("AC", part_ac, "short-5", "O2", ids=numbered("AC", 20)),
    # The requests at the moments when they are most likely to be slow, with
    # the lock screen's checks (370 s), and containers (150 s).
    Part("HC", part_hc, "short-6", "O", ids=numbered("HC", 7) + numbered("LK", 6) + numbered("WT", 3)),
    # The first account (30 to 40 s of requests on a build machine, and a start; not measured on a runner yet).
    Part("FA", part_fa, "short-9", "O", ids=numbered("FA", 4)),
    Part("CT", part_ct, "short-6", "O", ids=numbered("CT", 11) + ("SPC7c",)),
    # What a sign-out gives back (420 s), and F4, the Flatpak test with the
    # network: a real Flathub install (80 s).
    Part("GB", part_gb, "short-7", "O2", ids=numbered("GB", 9) + numbered("SPC", 9, (1, 7))),
    Part("F4", part_f4, "short-7", "O", ids=("F4",)),
    # Only the system's programs outside a sandbox (T276), one start; not
    # measured on a runner yet.
    Part("SP", part_sp, "short-7", "O2", ids=numbered("SP", 6)),
    # The two layouts of a folder (370 s), and the services, by the skeleton
    # rouge-example (190 s).
    Part("TR", part_tr, "short-8", "O2", ids=numbered("TR", 5) + ("F21",)),
    Part("SV", part_sv, "short-8", "O2", ids=numbered("SV", 14) + ("SV17", "SV18")),
    # Part F (350 s), the account service restarted during requests (150 s),
    # and what each person said an app may do.
    stressed("F", part_f, "short-9"),
    stressed("B-restart", functools.partial(part_b, "restart"), "short-9", "B-restart"),
    Part("AN", part_an, "short-9", "O2", ids=numbered("AN", 9)),
    # The full test runs Part C in a job apart from D and E.
    stressed("CDE-C", functools.partial(part_cde, only=("C",)), full="CDE-C", lines=("C",)),
    stressed("CDE-DE", functools.partial(part_cde, only=("D", "E")), full="CDE-DE", lines=("D", "E")),
]
# The full test's jobs of the parts that are split.
SPLIT_RUNS = {"A": part_a, "B-power": functools.partial(part_b, "power"),
              "B-frontend": functools.partial(part_b, "frontend"), "F": part_f,
              "P-power": functools.partial(part_p, "power"), "P-kill": functools.partial(part_p, "kill")}
for _name, _j in [(name, j) for name in SPLIT_RUNS for j in range(len(FULL_SHARES[name]))]:
    TABLE.append(stressed(f"{_name}-{_j + 1}", functools.partial(SPLIT_RUNS[_name], job=_j), full=f"{_name}-{_j + 1}"))
PARTS = {p.name: p for p in TABLE}
FULL_ORDER = ("O", "O2", "A-1", "A-2", "B-power-1", "B-power-2", "B-power-3", "B-restart",
              "B-frontend-1", "B-frontend-2", "CDE-C", "CDE-DE", "F-1", "F-2",
              "P-power-1", "P-power-2", "P-power-3", "P-power-4", "P-power-5", "P-power-6",
              "P-kill-1", "P-kill-2", "P-kill-3", "P-kill-4")


def job_names(mode, asked=""):
    """The jobs of a run: the matrix of accounts.yml. `asked` is the input
    `parts` of a run by hand, a JSON list, which only the full test reads."""
    if mode == "full":
        return json.loads(asked) if asked else list(FULL_ORDER)
    return sorted({p.short for p in TABLE if p.short}, key=lambda j: (j != "O", j))


def job_parts(mode, job):
    """The parts a job runs: those whose row names it, or, for a part asked
    for by hand, that part alone."""
    in_full = [p for p in TABLE if p.full == job]
    in_short = [p for p in TABLE if p.short == job]
    rows = in_full if mode == "full" and in_full else in_short or in_full
    return rows or [PARTS[job]]


def job_args(mode, job):
    rows = job_parts(mode, job)
    args = ["--parts", ",".join(p.name for p in rows)]
    # The short counts, for a job of the short test that has a stress part.
    if any(p.short == job and p.stress for p in rows):
        args.append("--short")
    return args


def wanted(mode, asked=""):
    """What the verdict wants a result for: ("stress", name) a line of
    stress-results.txt, ("id", ID) a test's result."""
    rows = [p for job in job_names(mode, asked) for p in job_parts(mode, job)]
    return ([("stress", n) for p in rows for n in p.stress]
            + [("id", i) for p in rows for i in p.ids])


def table_faults():
    faults = []
    if len(PARTS) != len(TABLE):
        faults.append("a part has two rows")
    used = {getattr(p.run, "func", p.run) for p in TABLE}
    faults += [f"{n} has no row in the table" for n, f in sorted(globals().items())
               if re.fullmatch(r"part_[a-z0-9]+", n) and f not in used]
    for p in TABLE:
        if not callable(p.run):
            faults.append(f"the row {p.name} has no part")
        if not (p.short or p.full):
            faults.append(f"the part {p.name} is in no job")
        if bool(p.stress) == bool(p.ids):
            faults.append(f"the part {p.name} needs either a stress line or test IDs")
    faults += [f"the jobs of {name} run {sum(shares)} together, not the full count {FULL[SHARED_COUNT[name]]}"
               for name, shares in FULL_SHARES.items() if sum(shares) != FULL[SHARED_COUNT[name]]]
    ids = [i for p in TABLE for i in p.ids]
    faults += [f"the test ID {i} is in two rows" for i in sorted({i for i in ids if ids.count(i) > 1})]
    faults += [f"the full test's job {j} has no part" for j in FULL_ORDER if not any(p.full == j for p in TABLE)]
    faults += [f"the full job {j} is not in FULL_ORDER" for j in sorted({p.full for p in TABLE if p.full} - set(FULL_ORDER))]
    return faults


def ask(argv):
    """The table's answers, for accounts.yml and the lint."""
    ap = argparse.ArgumentParser()
    ap.add_argument("question", choices=["check", "jobs", "args", "wanted"])
    ap.add_argument("--mode", default="short", choices=["short", "full"])
    ap.add_argument("--job")
    ap.add_argument("--parts", default="")
    a = ap.parse_args(argv)
    if a.question == "check":
        faults = table_faults()
        print("\n".join(faults) or f"{len(TABLE)} parts, each with its row")
        return 1 if faults else 0
    if a.question == "jobs":
        print(json.dumps(job_names(a.mode, a.parts)))
    elif a.question == "args":
        print(" ".join(job_args(a.mode, a.job)))
    else:
        for kind, name in wanted(a.mode, a.parts):
            print(kind, name)
    return 0


def main():
    if sys.argv[1:2] and sys.argv[1] in ("check", "jobs", "args", "wanted"):
        sys.exit(ask(sys.argv[1:]))
    ap = argparse.ArgumentParser()
    ap.add_argument("--disk", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--parts", default="O")
    ap.add_argument("--short", action="store_true")
    ap.add_argument("--keys", help="test keys: boot with Secure Boot, their certificates enrolled (x86_64)")
    ap.add_argument("--arch", default="x86_64")
    ap.add_argument("--accel", default="kvm")
    ap.add_argument("--code")
    ap.add_argument("--vars-template")
    ap.add_argument("--memory", type=int, default=4096)
    ap.add_argument("--size", default="1G", help="each user's folder")
    ap.add_argument("--seed", default=None)
    ap.add_argument("--boot-timeout", type=int, default=300)
    ap.add_argument("--work")
    share("A", ap.parse_args())
    person_times.install(vmtest)
    share("COUNTS", SHORT if A.short else FULL)
    os.makedirs(A.out, exist_ok=True)
    A.work = A.work or os.path.join("/var/tmp", f"rouge-accounts-{os.getpid()}")
    os.makedirs(A.work, exist_ok=True)
    A.seed = A.seed or str(random.getrandbits(32))
    random.seed(A.seed)
    if A.arch == "x86_64" and not A.code:
        A.secure = bool(A.keys)
        A.code, template = vmtest.firmware_x86(A.secure)
        A.vars_source = vmtest.enrolled_vars(A.keys, os.path.join(A.work, "vars-enrolled.fd")) if A.secure else template
    else:
        A.secure = False
        A.vars_source = A.vars_template
    print(f"accounts tests: parts {A.parts}, {'short' if A.short else 'full'} counts {COUNTS}, seed {A.seed}", flush=True)
    for part in A.parts.split(","):
        t0 = time.time()
        request_times.host_begin()
        # On the file system of the machines' disks, which lie in A.work.
        disk = request_times.Disk(A.work).start()
        try:
            PARTS[part].run()
        except Exception:
            unstressed = part in PARTS and not PARTS[part].stress
            record(part if unstressed else f"S-{part}", f"{part} (harness error)", "-", "error", traceback.format_exc())
            stress_line(part, "error", {"note": "harness error, see results.md"}) if not unstressed else None
        host = request_times.host_end()
        if part != "AD":  # it makes no request to the account service
            record_times(part, host, disk)
        disk.stop()
        record(f"PT-{part}", f"No start, restart or shut-down was slow or hung in part {part}",
               person_times.CRITERION, *person_times.report(A.out, host, disk))
        print(f"-- {part} took {time.time() - t0:.0f} s", flush=True)
        # Leftover machines of a part that failed half-way.
        subprocess.run(["pkill", "-f", f"{A.work}/"], check=False)
    shutil.rmtree(A.work, ignore_errors=True)
    # UNJUDGED: a test whose outside cause (F4: the network or Flathub)
    # failed; reported, not failing the run.
    bad = [r for r in RESULTS if r["result"] not in ("pass", "recorded", "unjudged")]
    print(f"{len(RESULTS)} results, {len(bad)} not passed")
    if bad:
        sys.exit(1)


if __name__ == "__main__":
    main()
