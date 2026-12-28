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

Parts: O (the ordinary path), FP (Flatpak: F1 to F3, F5 to F13, F15, F19, F20, F22 to F28, os/tests/flatpak-guest.py;
F14, os/tests/apps-service-guest.py), SV (the
service skeleton rouge-example: SV1 to SV16, os/tests/service-guest.py), AN (rouge-answers, what each person said an
app may do: AN1 to AN8, os/tests/answers-guest.py), RP (a start that waits for that
answer: RP1 to RP8, os/tests/permissions-guest.py), CT (containers: CT1 to CT11,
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
"""
import argparse
import atexit
import functools
import glob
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
import vmtest  # noqa: E402
sys.path.insert(0, HERE)
import request_times  # noqa: E402
import efivar_store  # noqa: E402
import person_times  # noqa: E402

A = None
RESULTS = []
STRESS = []
TIMES = []
GUEST = os.path.join(HERE, "accounts-guest.py")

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
CRASH = re.compile(r"dumped core|code=dumped|Assertion '.*' failed|status=6/ABRT|status=11/SEGV|"
                   r"status=7/BUS|status=4/ILL|status=8/FPE|panicked at|Worker process .*(crashed|died)")


def sh(*cmd, check=True):
    r = subprocess.run(cmd, text=True, capture_output=True)
    if check and r.returncode != 0:
        raise RuntimeError(f"{' '.join(cmd)}: {r.stdout}{r.stderr}")
    return r.stdout


# --- results ----------------------------------------------------------------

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
    with open(os.path.join(A.out, "stress-results.txt"), "w") as f:
        for line in STRESS:
            f.write(line + "\n")


def stress_line(part, verdict, counts):
    line = f"{part:<11} verdict={verdict:<5} " + " ".join(f"{k}={v}" for k, v in counts.items())
    STRESS.append(line)
    write_results()
    return line


# --- the machine ------------------------------------------------------------

def last_json(out):
    """The last line of a command's output that holds a JSON object. The
    shell's prompt sometimes lands in front of the output on the serial
    console (seen once in 611 commands, full Part B run 49013926086), so
    anything before the first brace is dropped."""
    for line in reversed(out.strip().splitlines()):
        i = line.find("{")
        if i >= 0:
            try:
                return json.loads(line[i:])
            except ValueError:
                continue
    raise ValueError(f"no JSON object in output: {out[-300:]!r}")


BOXES = []


class Box:
    """One test machine: a disk overlay, a TPM and a variable store that
    persist across its boots."""

    def __init__(self, name, tpm=None):
        self.name = name
        self.times = request_times.Box(name)
        BOXES.append(self)
        self.disk = os.path.join(A.work, f"{name}.qcow2")
        if os.path.exists(self.disk):
            os.unlink(self.disk)
        fmt = "qcow2" if A.disk.endswith(".qcow2") else "raw"
        sh("qemu-img", "create", "-q", "-f", "qcow2", "-F", fmt, "-b", os.path.abspath(A.disk), self.disk)
        self.tpm = tpm or os.path.join(A.work, f"tpm-{name}")
        if tpm is None:
            shutil.rmtree(self.tpm, ignore_errors=True)
        self.vars = os.path.join(A.work, f"vars-{name}.fd")
        shutil.copyfile(A.vars_source, self.vars)
        self.serial = os.path.join(A.out, f"serial-{name}.log")
        self.journal = os.path.join(A.out, f"journal-{name}.log")
        for p in (self.serial, self.journal):
            if os.path.exists(p):
                os.unlink(p)
        self.v = None
        self.boots = 0
        self.prepared = False
        self.boot_seconds = []
        self.state = {"size": A.size, "users": {}, "pace": {}, "events": []}
        self.guest_fresh = False
        self.crash_hits = []
        self.homed_ran = []
        self.netdev = ""
        # Options of the disk and further arguments of QEMU, for a part that
        # holds the disk (GB8) or needs a device (CT11).
        self.drive_opts, self.extra_args = "", []

    def vm(self, tpm=None):
        return vmtest.VM(self.disk, self.serial, arch=A.arch, vars_file=self.vars, code=A.code,
                         secure_boot=A.secure, tpm_dir=tpm or self.tpm, memory=A.memory, accel=A.accel,
                         console_log=self.journal, netdev_opts=self.netdev, drive_opts=self.drive_opts,
                         extra_args=self.extra_args)

    def boot(self, tpm=None, prepare=True):
        self.v = self.vm(tpm)
        self.v.start()
        self.boot_seconds.append(round(self.v.login(A.boot_timeout), 1))
        self.boots += 1
        self.guest_fresh = False
        self.times.start()
        self.prepared = prepare
        if prepare:
            self.prepare()
        return self.v

    def prepare(self):
        """Forward the journal to the second console; copy the driver in;
        check that homed did not run."""
        self.run("mkdir -p /run/systemd/journald.conf.d /run/ag && printf '[Journal]\\nForwardToConsole=yes\\n"
                 "TTYPath=/dev/hvc0\\nMaxLevelConsole=info\\n' > /run/systemd/journald.conf.d/ag.conf && "
                 "systemctl restart systemd-journald && echo journal-forwarded", check=True)
        self.push(GUEST, "/run/ag/ag.py")
        # This boot's journal so far (before forwarding began): crashes?
        self.crashscan("0")
        try:
            rc, out = self.run("python3 /run/ag/ag.py homed-ran 2>/dev/null", timeout=120)
            hr = last_json(out)["result"]
            if hr["ran"]:
                self.homed_ran.append(hr)
        except Exception as e:  # noqa: BLE001
            self.homed_ran.append({"harness": f"homed-ran failed: {e}"})

    def push(self, src, dst, data=None):
        raw = data if data is not None else open(src, "rb").read()
        b, unpack = vmtest.packed(raw, dst)
        self.run(f": > {dst}.b64", check=True)
        for i in range(0, len(b), 3500):
            self.run(f"printf '%s' '{b[i:i + 3500]}' >> {dst}.b64", check=True)
        self.run(unpack, check=True)

    def run(self, cmd, timeout=300, check=False):
        rc, out = self.v.run(cmd, timeout=timeout)
        if check and rc != 0:
            raise RuntimeError(f"guest: {cmd[:200]} failed ({rc}): {out[-2000:]}")
        return rc, out

    def push_state(self):
        self.push(None, "/run/ag/state.json", json.dumps(self.state).encode())
        self.guest_fresh = True

    def pull_state(self):
        rc, out = self.run("cat /run/ag/state.json; echo", timeout=120)
        self.state = last_json(out)

    def ag(self, *args, timeout=1800, background=False):
        """Run a driver command; returns its result object."""
        if not self.guest_fresh:
            self.push_state()
        cmd = "python3 /run/ag/ag.py " + " ".join(f"'{a}'" for a in args)
        if background:
            self.run(f"( {cmd} > /run/ag/bg.out 2>> /run/ag/driver.err & )", check=True)
            return None
        rc, out = self.run(f"{cmd} 2>> /run/ag/driver.err", timeout=timeout)
        self.pull_state()
        try:
            return last_json(out)
        except (ValueError, IndexError):
            _, err = self.run("tail -c 3000 /run/ag/driver.err", timeout=120)
            raise RuntimeError(f"driver gave no result for {args}: {out[-2000:]}\ndriver.err:\n{err}")

    def crashscan(self, since):
        try:
            rc, out = self.run(f"python3 /run/ag/ag.py crashscan {since} 2>/dev/null", timeout=120)
            res = last_json(out)["result"]
            self.crash_hits += res["hits"]
        except Exception as e:  # noqa: BLE001
            self.crash_hits.append(f"harness: crashscan failed: {e}")

    def console_crashes(self):
        try:
            text = open(self.journal, errors="replace").read()
        except OSError:
            return []
        return [l for l in text.splitlines() if CRASH.search(l) and re.search(r"homed|homework|home1|rouge-accounts|coredump", l)]

    def journal_text(self):
        try:
            return open(self.journal, errors="replace").read()
        except OSError:
            return ""

    def read_times(self):
        """The service's own times of the requests since the last reading.
        Its log is in memory: read before the machine stops or is cut."""
        if not self.prepared:
            return
        try:
            _, out = self.run(f"python3 /run/ag/ag.py requests {self.times.next} 2>> /run/ag/driver.err", timeout=60)
            self.times.add(last_json(out)["result"], read=time.time())
        except Exception as e:  # noqa: BLE001
            self.times.faults.append(f"boot {self.boots}: the times of the requests were not read: {e!r}"[:600])

    def poweroff(self):
        if self.v:
            self.read_times()
            self.times.end()
            self.v.poweroff()
            self.v = None

    def power_cut(self, under=None):
        """`under`: the request, (op, user), that is cut."""
        if self.v:
            self.v.power_cut()
            self.times.end(cut=under)
            self.v = None

    def events(self):
        return self.state.get("events", [])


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

def new_box(name):
    b = Box(name)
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
    """No try left anything worse, and one cancelled a shrink by the end of
    the service. "unjudged" where all is well and none did: not tried, which
    is neither a pass nor a fault of the product."""
    tries = [t for t in s.get("tries") or [] if "not_tried" not in t]
    ok = ("error" not in s and s.get("signout") == "closed"
            # The resizer ended by itself each time: cancelled (10), no room
            # (11), not started (12) or done (0); and nothing else crashed.
            and all(not t["running_at_kill"] or t["resizer_status"] in (0, 10, 11, 12) for t in tries)
            and not any(t["other_crashes"] for t in tries)
            and all(t["writable"] and t["whole"] and not t["read_only"] and not t["kernel"]
                    and t["answers_s"] is not None and t["answers_s"] < 30 for t in tries))
    if not ok:
        return False
    return True if s.get("cancelled_a_shrink") is True else "unjudged"


def part_cde(only=("C", "D", "E")):
    """Parts C, D and E, or those named in `only`, on one machine: the full
    test runs C in a job of its own."""
    b = new_box("CDE")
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
    died = died_ok(s)
    record("S-C-died", "The account service ended during a shrink (T178)",
           "it answers again within 30 s, the folder is writable, its files are whole",
           died, ("not tried: no try ended the service while a shrink ran\n" if died == "unjudged" else "")
           + json.dumps(s, indent=1))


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


def ts_with_imports(folder, *names):
    """The files `names` of a folder of TypeScript, and those of the same
    folder that they import, however many files their owners make of them.
    An `import type` is not followed: node takes it out as it reads the file."""
    found, left = [], list(names)
    while left:
        name = left.pop()
        if name not in found:
            found.append(name)
            with open(os.path.join(folder, name)) as f:
                text = re.sub(r"^(?:import|export) type [^;]*;", "", f.read(), flags=re.M)
                left += re.findall(r"""from ["']\./([\w.-]+\.ts)["']""", text)
    return [os.path.join(folder, name) for name in sorted(found)]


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
            b.run(f"mkdir -p {HC_KEPT} && cp /run/ag/ag.py /run/ag/hc.py {HC_KEPT}/ && sync", check=True)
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
            "in; the image's header, the area, the mapping and loop devices are as they were, with either header copy "
            "damaged too; the service killed during a check leaves no loop device"),
    "LK2": ("Only that leader is answered", "closed with no answer: a child of the leader, a sandbox, a second "
            "connection, the leader of another PAM service's session, root, the person's other programs; another account's "
            "leader is told the password is wrong; the leader is answered still"),
    "LK3": ("A flood and silence do not keep the lock screen out", "1,000 connections of another program are closed with "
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
            "administrator's, with its name, language, keyboard and ID ranges; it signs in with the password and with the recovery "
            "key, not with an earlier key; State says not new and a second Create is refused, after a restart of the service too"),
    "FA4": ("No key and no password in a log", "this start's journal and the service's own logs have none of the keys "
            "that were shown, nor the password"),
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


# --- Flatpak (spec 03 sections 4 and 9, spec 04 section 9.3) ---------------------

SG = os.path.join(HERE, "service-guest.py")


SV_BEFORE = ["SV1", "SV2", "SV3", "SV4", "SV5", "SV6", "SV7", "SV9", "SV10", "SV12", "SV16"]
SV_AFTER = ["SV8", "SV15", "SV13", "SV14", "SV11"]
SV_TITLES = {
    "SV1": ("Starts hardened", "runs as its fixed user 850 (all four IDs) with no capability, no new privileges and a "
            "syscall filter; systemd-analyze security at most 1.0; its state folder in the machine area, 0700, its user's"),
    "SV2": ("Answers the callers it should", "each reply whole and exact: a user's process counts 'user' n then n+1, a "
            "second user counts 1 apart, root counts, Reset empties every counter (the user and the second user at 1 "
            "again)"),
    "SV3": ("Refuses the callers it should", "a system unit with an account of its own and one as nobody, the user asking for root's call, and a caller with one "
            "sign of an app and not the other (in a Flatpak-named scope but in no sandbox; in a sandbox but in no scope) get "
            "NotAllowed, each with the service's own log line saying why; fails if SV2, the control, failed"),
    "SV4": ("A forged control group gains nothing", "a user's process that moved itself into session.slice and into a scope "
            "named after a system app (the move seen to succeed) is still 'user' and still refused root's call (logged "
            "twice); fails if SV2 failed"),
    "SV5": ("The per-user half keeps its state and secret in the user's folder", "rouge-example-user succeeds; "
            "~/config/xdg/state/rouge-example and its secret and reply, 0700 and 0600, the user's; the reply whole, both "
            "MACs recomputed and equal; the folder's root unchanged; the unit has LimitCORE=0, no privileged or resource "
            "call allowed, no After= on the system socket"),
    "SV6": ("A restart and six kills in a row keep the state and the secret", "each command succeeds, the main PID is a new one after the restart and after the kills, the "
            "count goes on by one each time, the secret's SHA-256 is the same"),
    "SV7": ("Stopped, it leaves nothing", "stop succeeds; inactive; no control group, no credentials folder, no process of "
            "user 850; the socket's folder holds exactly the socket, which stays active and starts it again"),
    "SV8": ("The state survives a start of the machine", "the count goes on after a reboot; the secret's SHA-256, carried "
            "by the host across the reboot, is the same; owner and modes kept; the socket active"),
    "SV13": ("The machine area's folders have their limits", "shared/ 4 MiB, crash/ 6 MiB, services/ 6 MiB, "
             "shared/bluetooth/ 2 MiB, shared/networkmanager/ 1 MiB and the skeleton's folder 1 MiB, each filled until "
             "a write fails with 'Disk quota exceeded'; with all of them full an account is made, renamed and given a "
             "new password; a folder with room again is written and the service answers"),
    "SV14": ("An earlier image's area gets the limits with nothing lost", "the folders made plain and the quotas off, "
             "as before T916; a start killed with a copy made and one killed just after an exchange each leave every "
             "entry as it was; the next start gives every folder its limit, with owners, modes, times and contents the "
             "same"),
    "SV9": ("A real Flatpak sandbox", "an app whose id holds a '-' (its scope's name has \\x2d): by default it sees no "
            "socket; given the socket's folder (the flag on the command line and, since the Flatpak ceiling of T277, "
            "a grant file of that app's that allows it: a flag alone no longer widens a sandbox), it makes a real "
            "Count() call with the service's own client and is refused as a sandbox of that app (the reply and the "
            "service's log line); given the whole host (flag and grant), it reaches the socket and the service logs "
            "it as a sandbox of that app; the app and its remote removed after"),
    "SV10": ("A person whose folder is not mounted gets nothing written", "signed out (the mount point root's, 0700, empty) "
             "and never signed in (no folder): their manager, started by root, runs the per-user half, which fails "
             "with 238 (STATE_DIRECTORY), and the folder is as it was, hidden names included (absent stays absent); a "
             "person's manager gets XDG_STATE_HOME and XDG_CACHE_HOME and none of the session's other variables; "
             "root's, 999's and 60001's none, 60000's the two; the manager reads no unit from the folder: no "
             "XDG_CONFIG_HOME or XDG_DATA_HOME, its unit path there only places that cannot exist, a drop-in planted in "
             "~/config/xdg/config/systemd/user has no effect after a restart of the manager while the same in "
             "/run/user/UID/systemd/user does (the control); fails if SV5 failed"),
    "SV11": ("No machine area, no service", "the area proven mounted, then unmounted (each umount's status checked); "
             "with the area's service active but nothing mounted, failing, and masked: each time the socket is started "
             "and listening, a call is made, the service's start job is seen to fail in its journal (its assertion; "
             "its dependency), the service has no process and was not restarted, and /var/lib/rouge/area (in "
             "memory) is as it was; SV8 is the control"),
    "SV12": ("One user's connections cannot lock root out", "one user opens and closes connections from four processes "
             "for 20 s (at least 2000); root calls Count() every 50 ms meanwhile and is served every time; the service "
             "never has more tasks than its fixed number of threads (37) and never meets TasksMax= (pids.events); "
             "fails if SV2 failed"),
    "SV15": ("The partition's metadata has its room, and keeps it", "after the restart: the test disk was "
             "made with it, so at the first start rouge-metadata-room.service ran, before the account service started, "
             "and found nothing to do, as at this start; the metadata's total on the test disk is what the rule says for its size, no "
             "filler is left, and btrfs's own taking back of metadata chunks is off (spec 26 section 10)"),
    "SV16": ("No lock of the system's that a person can hold", "every file under /run that a signed-in user can open and "
             "does not own, when its name says lock or a lock is held on it: none; of three made for the test, the two "
             "that can be opened are seen"),
}


def sv_take(out, want, phase):
    """The phase's results: exactly the ids wanted, each once, each a
    boolean."""
    j = last_json(out)
    res = j.get("results")
    if not isinstance(res, list) or not all(isinstance(r, list) and len(r) == 3 for r in res):
        raise ValueError(f"{phase}: no results list")
    ids = [r[0] for r in res]
    if ids != want:
        raise ValueError(f"{phase}: results {ids}, wanted {want}")
    if not all(isinstance(r[1], bool) for r in res):
        raise ValueError(f"{phase}: a result that is not a boolean: {[r[1] for r in res]}")
    return res, j.get("carry", {})


def part_sv():
    """SV1 to SV15: the skeleton of a service (os/docs/service.md, task
    T213), as a service of another team's must be tested. Four people: two
    signed in with their service managers running, one signed in once and
    out again, one never; os/tests/service-guest.py does the checks (each
    result passes only when all its checks ran and held, and with its
    control), then the machine starts again and the state is checked once
    more, and last the machine area is taken away. Every setup step's
    status is checked; a harness error is recorded against its phase."""
    t0 = time.time()
    b = Box("SV")
    phase = "SV-setup"
    try:
        b.boot()
        b.run("mkdir -p /run/sv && chmod 755 /run/sv", check=True)
        b.push(SG, "/run/sv/sg.py")
        b.push(FG_REPO, "/run/sv/flatpak-repo.sh")
        b.run("chmod 644 /run/sv/sg.py /run/sv/flatpak-repo.sh", check=True)
        made = b.ag("setup", "u1", "u2", "u3", "u4").get("result", {})
        if not all(isinstance(made.get(u), dict) and made[u].get("uid") for u in ("u1", "u2", "u3", "u4")):
            raise RuntimeError(f"setup: {made}")
        for u, how in (("u1", "in"), ("u2", "in"), ("u3", "in"), ("u3", "out")):
            r = b.ag("prep", u, how).get("result", {})
            if r.get("ok") is not True:
                raise RuntimeError(f"prep {u} {how}: {r}")
        b.run("for u in u1 u2; do loginctl enable-linger $u; done; "
              "for u in u1 u2; do timeout 60 systemctl -M $u@ --user is-system-running --wait; done", timeout=150, check=True)
        phase = "SV-before"
        rc, out = b.run("python3 -I /run/sv/sg.py before u1 u2 u3 u4 2>/run/sv/sg.err", timeout=900)
        if rc != 0:
            raise RuntimeError(f"{phase}: the guest script ended with {rc}")
        res, carry = sv_take(out, SV_BEFORE, phase)
        for tid, passed, evidence in res:
            record(tid, *SV_TITLES[tid], passed, evidence)
        if not (isinstance(carry.get("secret"), str) and len(carry["secret"]) == 64 and isinstance(carry.get("next"), int)):
            raise ValueError(f"{phase}: nothing to carry across the reboot: {carry}")
        phase = "SV-after"
        b.poweroff()
        b.boot()
        b.run("mkdir -p /run/sv && chmod 755 /run/sv", check=True)
        b.push(SG, "/run/sv/sg.py")
        b.run("chmod 644 /run/sv/sg.py", check=True)
        rc, out = b.run(f"python3 -I /run/sv/sg.py after u1 {carry['secret']} {carry['next']} 2>/run/sv/sg.err", timeout=900)
        if rc != 0:
            raise RuntimeError(f"{phase}: the guest script ended with {rc}")
        res, _ = sv_take(out, SV_AFTER, phase)
        for tid, passed, evidence in res:
            record(tid, *SV_TITLES[tid], passed, evidence)
    except Exception:  # noqa: BLE001
        err = ""
        if b.v:
            _, err = b.run("tail -c 3000 /run/sv/sg.err", timeout=60)
        record(phase, f"Service skeleton, {phase[3:]} (harness error)", "-", "error", traceback.format_exc() + "\n" + err)
        b.poweroff()
        return
    record("SV-time", "Part SV's cost", "recorded", True, f"{time.time() - t0:.0f} s, two boots included")
    b.poweroff()


AN_TITLES = {
    "AN1": ("Starts at its first call, hardened", "as its fixed user 856, with no capability, no new privileges and a syscall "
            "filter; systemd-analyze security at most 1.0; 37 threads and no room for another; its folder in the machine "
            "area, 0700, with a declared limit of 1 MiB"),
    "AN2": ("Each person has their own answers", "with two people signed in: what one saves the other's calls do not have; "
            "the question alone is answered once; a switch drawn before a change, or before the app was removed, changes "
            "nothing (Changed); all of it is there in the next process after a kill"),
    "AN3": ("Calls at once, and a person who takes all their places", "nobody can list or read the service's folder; of two "
            "switches at the same moment, drawn alike, one is kept and the other gets Changed; a person's fifth connection is "
            "closed without an answer while another person is served, and the first is served again after it; stopped, the "
            "service starts again at the next call"),
    "AN4": ("Refuses everyone but the person's own programs", "root, a service of the system, and a program in an app's scope "
            "and sandbox that was given the socket get NotAllowed; the person, in the same run, an answer"),
    "AN5": ("The answers follow the folder", "nothing for a person whose folder is closed; the same answers when it is open "
            "again, also when the first opening is still held by a program (both are there at once, on one file system)"),
    "AN6": ("A power cut leaves the old answers or the new", "cut during saves that follow each other: the file is read, its "
            "revision is not before the last one answered, the answer is the one that belongs to it, nothing is left of a save "
            "that was cut, and the next save goes on"),
    "AN7": ("A removed account's answers are gone", "its file goes at the first call after a start; a new account with the same "
            "number has none, not even with an old file put back"),
    "AN8": ("An app's answers go with it", "with rouge-apps and a small signed repository: a yes is gone after a removal, "
            "after an install of the app that was not there, and at the service's start for an app that was removed by the "
            "flatpak command; what is installed keeps its answer, and so does an app of the system's own; from inside "
            "rouge-apps.service there is no way to the answers' socket, from outside there is"),
    "AN9": ("A change is told in /run", "fifty saves by the person, and at each reply their file has its revision already; "
            "another person cannot read, write or remove it, nor can the person write it; a refused call leaves it as it is; "
            "after a kill the folder is the same one and the file is back with the next answer; with no room for the file two "
            "saves are kept, with one line in the journal, and the next call writes it; it goes at the sign-out and stays "
            "gone when the account is removed"),
}


def part_an():
    """AN1 to AN9: rouge-answers (os/services/answers, task T1733), with two
    people signed in and a third who is removed. The machine is cut while one
    of them saves, and started again."""
    t0 = time.time()
    b = Box("AN")
    phase = "AN-first"

    def guest(args, timeout=600):
        b.run("mkdir -p /run/an && chmod 755 /run/an", check=True)
        b.push(os.path.join(HERE, "answers-guest.py"), "/run/an/an.py")
        b.push(FG_REPO, "/run/an/flatpak-repo.sh")
        b.run("chmod 644 /run/an/an.py", check=True)
        rc, out = b.run(f"python3 -I /run/an/an.py {args} 2>/run/an/err", timeout=timeout)
        if rc != 0:
            raise RuntimeError(f"{args}: the guest script ended with {rc}: {out[-2000:]}")
        return out

    def take(out, want):
        for tid, passed, evidence in sv_take(out, want, phase)[0]:
            record(tid, *AN_TITLES[tid], passed, evidence)

    try:
        b.boot()
        take(guest("first"), ["AN1", "AN2", "AN3", "AN4", "AN5", "AN9"])
        phase = "AN-apps"
        take(guest("apps"), ["AN8"])
        phase = "AN-cut"
        revision = last_json(guest("saves 200"))["revision"]
        b.power_cut()
        b.boot()
        take(guest(f"second {int(revision)}"), ["AN6", "AN7"])
    except Exception:  # noqa: BLE001
        err = ""
        if b.v:
            _, err = b.run("tail -c 3000 /run/an/err", timeout=60)
        record(phase, "What each person said an app may do (harness error)", "-", "error", traceback.format_exc() + "\n" + err)
        b.poweroff()
        return
    record("AN-time", "Part AN's cost", "recorded", True, f"{time.time() - t0:.0f} s, two boots included")
    b.poweroff()


RP_TITLES = {
    "RP1": ("An app's first start waits for the person's answer", "our Flatpak, rouge-permissions, rouge-answers and rouge-apps, with a ceiling that "
            "has the two ask lines and a dialog that the test plays: the question names the app, its source, who confirmed it and what it asks for; a yes "
            "gives the person's folder, a no does not, and neither is asked again; closed, the app ends with 193 and is asked about anew; one that asks for "
            "nothing is a question only when nobody confirmed it; a family of names counts for the name itself, and a token that is none is left out; rouge-apps is started for the "
            "question, and where it cannot be, the question says what is not known"),
    "RP2": ("An update that asks for more", "only what is new is asked; closed, the app starts with what it had and the next start asks again; a build that asks for nothing new asks nothing"),
    "RP3": ("Nobody to ask", "a dialog that does not show the question, none at all, rouge-permissions stopped, and one that says nothing: after 10 seconds an "
            "app that was never asked about ends with 194, and one that was starts with what it had; with ROUGE_START_WITHOUT_QUESTIONS=1, or a service that refuses, the same at once"),
    "RP4": ("What was answered cannot be read, and who has no answers", "rouge-answers stopped, silent for 5 seconds, and its file damaged: the app starts "
            "without what is asked about, and says so; root and a service are never asked and get nothing of it; another person's yes gives nothing"),
    "RP5": ("Two starts, a removal and a new install", "two starts of one app share one question; an app that is removed while its question stands ends with "
            "195 and the question is taken down; a new install of an app has none of its old answers, nor one that was given to a question about another install"),
    "RP6": ("Other ways to start an app", "a copy that a running app asks the Flatpak portal for is never asked about: after an update it has what the app has, after a removal nothing, also when the app "
            "was installed anew; one of the newest build is a start like any other, and of the same install; an app that says the portal's word for a copy itself, in each "
            "place that the call lets it write, gets no more than it has and starts no other app; a call on the bus "
            "whose caller gave up opens the app once, after the answer; an app's own exit status is left as it is; the variable reaches neither the app nor what it starts, and only its value 1 counts"),
    "RP7": ("What an ordinary start pays", "40 starts with nothing to ask: the call to rouge-answers takes at most 10 ms in the middle one"),
    "RP8": ("What an app is said to have", "flatpak info and rouge-apps count the yes, and rouge-apps says so when the answers cannot be read, which words an app declares, and which app has its first question still to come; the command line gives nothing that was not answered; without the ask "
            "lines neither service is asked"),
}


def part_rp():
    """RP1 to RP8: a start that waits for the person's answer (our Flatpak's
    patch 0014, os/services/permissions; task T1733), with two people signed
    in and a ceiling of the test's in the place of the image's."""
    t0 = time.time()
    b = Box("RP")
    try:
        b.boot()
        b.run("mkdir -p /run/rp && chmod 755 /run/rp", check=True)
        b.push(os.path.join(HERE, "permissions-guest.py"), "/run/rp/rp.py")
        b.push(FG_REPO, "/run/rp/flatpak-repo.sh")
        b.run("chmod 644 /run/rp/rp.py", check=True)
        rc, out = b.run("python3 -I /run/rp/rp.py all 2>/run/rp/err", timeout=900)
        if rc != 0:
            raise RuntimeError(f"the guest script ended with {rc}: {out[-2000:]}")
        for tid, passed, evidence in sv_take(out, list(RP_TITLES), "RP")[0]:
            record(tid, *RP_TITLES[tid], passed, evidence)
    except Exception:  # noqa: BLE001
        err = ""
        if b.v:
            _, err = b.run("tail -c 3000 /run/rp/err", timeout=60)
        record("RP", "A start that waits for the person's answer (harness error)", "-", "error", traceback.format_exc() + "\n" + err)
        b.poweroff()
        return
    record("RP-time", "Part RP's cost", "recorded", True, f"{time.time() - t0:.0f} s, a boot included")
    b.poweroff()


ADG = os.path.join(HERE, "audio-dsp-guest.py")
AD_IDS = ["AD1", "AD2", "AD3"]
AD_TITLES = {
    "AD1": ("No-profile clean no-op and service hardening", "rouge-audio-dsp user/group 853 with no home, nologin shell, "
            "no other group membership in /etc/group, and empty SupplementaryGroups in systemctl show; systemd hardening "
            "properties set (including RestartSteps=5, RestartMaxDelayUSec=30s, StartLimitIntervalUSec=0, and prlimit64 "
            "in SystemCallFilter); systemd-analyze security <= 1.0; exits 0 with no-profile log under "
            "PrivateDevices=yes + DevicePolicy=closed; real unit exits 0 without restart or leftover processes"),
    "AD2": ("Synthetic profile validation and fail-closed kernel_guard checks", "valid synthetic alsa_volume_lock "
            "profile matches this VM with --check-profile and fails cleanly (exit 1, single clear error line) when run "
            "against a missing ALSA card; kernel_guard.kind=none, invalid lease timing, positive safe_gain_db, unknown "
            "JSON field, symlinked profile, missing max_gain_db, shallow safe_gain_db, and duplicate machine profiles "
            "are all refused"),
    "AD3": ("Installed footprint and clean state", "binary at /usr/libexec/rouge-audio-dsp/rouge-audio-dsp is 0755 root:root "
            "(exact size recorded); no maker profiles exist under /usr/share/rouge-audio-dsp/ or "
            "/usr/share/rouge/variants/*/audio-dsp/; temporary test directory removed"),
}


def part_ad():
    """AD1 to AD3: generic VM verification of rouge-audio-dsp (T316, T324
    stage C1a) on the TEST image. Single boot, no network."""
    t0 = time.time()
    b = Box("AD")
    b.netdev = ",restrict=on"
    try:
        b.boot()
        b.run("mkdir -p /run/ad && chmod 755 /run/ad", check=True)
        b.push(ADG, "/run/ad/ad.py")
        b.run("chmod 644 /run/ad/ad.py", check=True)
        rc, out = b.run("python3 -I /run/ad/ad.py 2>/run/ad/ad.err", timeout=180)
        if rc != 0:
            raise RuntimeError(f"AD: the guest script ended with {rc}")
        res, _ = sv_take(out, AD_IDS, "AD")
        for tid, passed, evidence in res:
            record(tid, *AD_TITLES[tid], passed, evidence)
        b.crashscan("0")
    except Exception:  # noqa: BLE001
        err = ""
        if b.v:
            _, err = b.run("tail -c 3000 /run/ad/ad.err", timeout=60)
        record("AD", "Speaker protection service (harness error)", "-", "error", traceback.format_exc() + "\n" + err)
        b.poweroff()
        return
    record("AD-time", "Part AD's cost", "recorded", True, f"{time.time() - t0:.0f} s, one boot")
    b.poweroff()


# --- Only the system's programs outside a sandbox (D413, task T276) ---------------

SPG = os.path.join(HERE, "system-programs-guest.py")
SP_IDS = ["SP1", "SP2", "SP3", "SP4", "SP5", "SP6"]
SP_TITLES = {
    "SP1": ("The rule is loaded, logging, and the system trips it nowhere", "its two units active, its state log, and "
            "no line in the journal from the start of the machine through a person's sign-in and a desktop session with apps "
            "open; what the loader took at this start is in the evidence"),
    "SP2": ("Log only: everything runs, and what is not the system's is written", "a copy of a program in every place "
            "a person can write, the loader given a program, a preload, a memfd, a file mapped as code or made into "
            "code, a script by its path, each run, and the journal names them with their folders"),
    "SP3": ("Refuse: outside a sandbox only the system's files run", "every way of SP2 refused, a copy run by root "
            "too; anonymous memory, scripts given to the image's shell, and the known ways past (a mount namespace "
            "made by hand) still run"),
    "SP4": ("Refuse: Flatpak apps and containers work as before", "an app installs and runs and runs a program from "
            "the person's files inside; a container runs what it made, in the project's folder too; the same files "
            "are refused outside"),
    "SP5": ("The journal's lines", "one for a file however often it is tried; no line forged by a name; a limit, "
            "with what was dropped said"),
    "SP6": ("A stop, a start, and a rule that does not load", "a stop leaves nothing pinned and nothing written, a "
            "start or restart brings the unit's state back, an incomplete load is done anew; a load without its "
            "rights is one line saying it is not enforced, programs run, and it loads again"),
}


def part_sp():
    """SP1 to SP6: outside a sandbox only the system's programs run (D413,
    os/docs/system-programs.md), in both states; only this machine is ever
    set to refuse. No outside network: the Flatpak app and the container
    are made from the image's own programs."""
    t0 = time.time()
    b = Box("SP")
    b.netdev = ",restrict=on"
    try:
        b.boot()
        b.run("mkdir -p /run/sp && chmod 755 /run/sp", check=True)
        b.push(SPG, "/run/sp/spg.py")
        b.push(FG_REPO, "/run/sp/flatpak-repo.sh")
        b.run("chmod 644 /run/sp/spg.py /run/sp/flatpak-repo.sh", check=True)
        made = b.ag("setup", "u1").get("result", {})
        if not (isinstance(made.get("u1"), dict) and made["u1"].get("uid")):
            raise RuntimeError(f"setup: {made}")
        r = b.ag("prep", "u1", "in").get("result", {})
        if r.get("ok") is not True:
            raise RuntimeError(f"prep u1: {r}")
        b.run("loginctl enable-linger u1 && timeout 60 systemctl -M u1@ --user is-system-running --wait",
              timeout=90, check=True)
        rc, out = b.run("python3 -I /run/sp/spg.py u1 2>/run/sp/spg.err", timeout=1500)
        if rc != 0:
            raise RuntimeError(f"SP: the guest script ended with {rc}")
        res, _ = sv_take(out, SP_IDS, "SP")
        for tid, passed, evidence in res:
            record(tid, *SP_TITLES[tid], passed, evidence)
        b.crashscan("0")
    except Exception:  # noqa: BLE001
        err = ""
        if b.v:
            _, err = b.run("tail -c 3000 /run/sp/spg.err", timeout=60)
        record("SP", "Only the system's programs (harness error)", "-", "error", traceback.format_exc() + "\n" + err)
        b.poweroff()
        return
    record("SP-time", "Part SP's cost", "recorded", True, f"{time.time() - t0:.0f} s, one boot")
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
    # g1 keeps the first layout; g2 is made one of the second (task T783), so
    # that one boot has both. From GB3 on, g2 is the one signed out.
    r = b.ag("gb-back", "g1", "g2", timeout=1800)["result"]
    record("GB2", "With another account, a sign-out gives back what an emptied folder holds",
           "the same folder once a second account exists: at least 1 GiB more is given back than by the cut, in under 15 s; the account reads active, closing, inactive meanwhile, "
           "and nothing else; the same person signs in right after, every file whole; once for a folder of each layout, "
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
           "the folder is one of the second layout, whose second mount is gone with it",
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
            "is none, and 8192 bytes are read and no more; the service's log has the changes and no other call"),
    "AC3": ("A right given or taken, and a record that cannot be read, show at once", "the right given: everybody in the file before the "
            "answer; taken: its own row alone, the other revisions as they were; an administrator's call is refused to anybody else "
            "and not there yet for an administrator; a record that cannot be read: its account's file gone, the administrator's "
            "list not complete, an ordinary account's file not written; whole again after, and its own program answered at once"),
    "AC4": ("Only a person's own programs may ask, outside a sandbox", "an app in a sandbox as Flatpak makes one, given the socket, root, a "
            "service of the system and a unit of the system that runs as the person are refused; the person's own program is answered"),
    "AC5": ("The file comes before the reply, whatever happens between the two", "the service killed between them, between the record and "
            "the file, and before the record: no reply, and the next service's file has the change; another request in the way: busy after 10 s with nothing "
            "done; a new file that cannot be written: done, with no old file left, and written once it can be; no file while the "
            "service is stopped"),
    "AC6": ("One person's flood keeps nobody out", "four silent connections and new ones without end, then changes without a pause: the fifth "
            "is closed without a word, another person's changes are each answered in under 3 s, and the flood's own person is signed out"),
    "AC7": ("A person sets their own password", "three wrong ones are free and the right one is then too early, with the seconds; the screens' "
            "count is not touched, and the recovery key is no password; set: the file says so at the reply, the new one signs in and the old "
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
    "AC12": ("Anybody else switches it off for themselves alone", "refused with nothing changed: their own on, an administrator's off, another's on "
             "or off, an account that there is not, and their own off from a sandbox; their own off is done; a second administrator sets another's, "
             "and none from the moment that the right is taken, when their own stays as it is"),
    "AC13": ("The switch is in the account's record alone", "the folder's copy of the record and the header's do not have it; written into the "
             "folder's by hand, it counts for nothing when the account is taken back in, and the display name beside it does; set by an "
             "administrator before the next sign-in, it stays; beside a removal under way it is set in under 2 s and an old press is "
             "changed within 1 s, and only an account that there is not waits for its end; one that is gone is changed"),
}


def part_ac():
    """AC1 to AC13 (tasks T1813, T1607): what a person's own programs read and ask of the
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


FG = os.path.join(HERE, "flatpak-guest.py")
FG_REPO = os.path.join(HERE, "flatpak-repo.sh")
APPSG = os.path.join(HERE, "apps-service-guest.py")
APPS_JOBS = os.path.join(HERE, "apps-jobs-guest.py")
APPS_CHECKS = 83  # so that one that is not reached fails


def judge_would_get(lo):
    """F13's verdicts, by name, from what flatpak-guest.py would_get() saw."""
    def entries(text):
        """Each permission asked or given, one an entry: (group, key, value),
        and for a bus name or a folder its level too."""
        out, group = {}, ""
        for line in text.splitlines():
            if line.startswith("["):
                group = line.strip("[]")
                continue
            key, sep, value = line.partition("=")
            if not sep or group in ("Application", "Environment") or key in ("persistent", "unset-environment", "hidden-devices"):
                continue
            if group.endswith("Bus Policy"):
                level = ("none", "see", "talk", "own").index(value)
                if level:
                    out[(group, key)] = level
                continue
            for v in value.split(";"):
                # Flatpak writes "all;if:all:has-wayland;" for "all" on that condition alone.
                if not v or v.startswith("!") or f"if:{v}:" in value:
                    continue
                level = 1
                if key == "filesystems":
                    v, _, mode = v.partition(":")
                    level = {"ro": 1, "": 2, "rw": 2, "create": 3}[mode]
                out[(group, key, v)] = level
        return out

    def body(text):
        text, _, rc = text.rpartition("@rc=")
        return text if rc.strip() == "0" else None
    answers = lo.get("answers") or {}
    asked = {a: entries(t) for a, t in (answers.get("asked") or {}).items()}
    states = {s: answers.get(s) or {} for s in ("image", "strict", "granted", "override")}
    same, refused = [], []
    for s, apps in states.items():
        for app in asked:
            got = apps.get(app) or {}
            for o in ("permissions", "refused"):
                b, f = body(got.get(f"before_{o}", "")), body(got.get(f"after_{o}", ""))
                if b is None or b != f:
                    same.append(f"{s} {app} {o}")
            given = entries(body(got.get("before_permissions", "")) or "")
            less = {k: v for k, v in asked[app].items() if given.get(k, 0) < v}
            says = body(got.get("before_refused", ""))
            if says is None or entries(says) != less:
                refused.append(f"{s} {app}")

    def got(state, app, option="permissions"):
        return (states[state].get(app) or {}).get(f"before_{option}", "")
    every, greedy = "org.rouge.Test.Ceil.Every", "org.rouge.Test.Greedy"
    names = {"unknown_app": "org.rouge.Test.Nobody", "unknown_source": "look-nowhere", "source_down": "look-down",
            "cached": "rouge-test"}
    errors = lo.get("errors") or {}
    # The examples the App Store's reader is written from, as files.
    examples = []
    for name, app in (("all", "GetsAll"), ("part", "GetsPart"), ("none", "GetsNone"), ("every", "GetsEvery")):
        app = f"org.rouge.Test.Ceil.{app}"
        real = {"asks": (answers.get("asked") or {}).get(app, "").partition("\n\n")[2],
                "at-install.gets": body(got("strict", app)), "at-install.refused": body(got("strict", app, "refused"))}
        if name == "part":
            now = (states["granted"].get(app) or {})
            real |= {"installed-with-grant.gets": body(now.get("after_permissions", "")),
                     "installed-with-grant.refused": body(now.get("after_refused", ""))}
        for kind, text in real.items():
            with open(os.path.join(HERE, "flatpak-would-get", f"{name}.{kind}")) as f:
                if text is None or f.read().strip() != text.strip():
                    examples.append(f"{name}.{kind}")
    return {
        "the examples are what is printed": not examples or examples,
        "not installed at first": len(asked) == 11 and not set(asked) & set(lo.get("installed_before") or asked),
        "the answer before is the answer after": not same or same,
        "refused is what was asked less what is given": not refused or refused,
        "a grant and an override are in it": (
            "devices=all" in got("granted", greedy) and "devices=dri;" in got("strict", greedy)
            and "devices=all;" in got("strict", greedy, "refused") and "devices" not in got("granted", greedy, "refused")
            and "network" in got("strict", every) and "network" not in got("override", every)
            and "network" in got("override", every, "refused")),
        "no answer is an error": len(names) == len(errors) and all(
            re.match(r"rc=[1-9]\d*\n@\n", errors[k]["out"]) and w in errors[k]["out"] for k, w in names.items()),
        "an installed app is answered too": (lo.get("installed") or [1])[0] == 0,
        "nothing written outside the cache": lo.get("wrote") is False,
    }


STYLE_FILES = ["xdg-config/gtk-3.0/gtk.css:ro", "xdg-config/gtk-4.0/gtk.css:ro"]


def judge_styles(st):
    """F19's verdicts, by name, from what flatpak-guest.py styles() saw."""
    def said(run):
        rc, out = st.get(run) or [1, ""]
        lines = out.splitlines()
        return kv_lines(out) if rc == 0 and "ran=yes" in lines else {}

    def read(seen, four="four"):
        return ([seen.get(k) for k in ("own3", "own4", "theirs3", "theirs4")] == [["three"], [four], ["three"], ["four"]]
                and seen.get("listed") == ["gtk.css"] and not {"wrote", "removed", "seen"} & set(seen))

    def warned(run):
        return "is not in org.rouge.Test.Ask.None's own config folder" in (st.get(run) or [1, ""])[1]
    none = said("none")
    bus = st.get("bus", "")
    res = {
        "the two files are granted, and no folder": all(e in (st.get("permissions") or "") for e in STYLE_FILES)
            and not re.search(r"xdg-config/gtk-[34]\.0[;:]", st.get("permissions") or ""),
        "no file is no error": [none.get(k) for k in ("own3", "own4", "theirs3", "theirs4")] == [["absent"]] * 4
            and not warned("none") and "gtk-" not in st.get("none_config", "gtk-"),
        "a new app reads both": read(said("first")),
        "the person's files are as they were": st.get("theirs_after") == "three\nfour",
        "a start by the bus reads both": read(kv_lines(bus)) and "ran=yes" in bus.splitlines(),
        "a copy from the portal reads both": "spawned=three four" in (st.get("portal") or [1, ""])[1],
    }
    # In the app's place: a link or a file for the folder, a link for the file.
    for name in ("folder_link", "folder_file", "file_link"):
        res[f"{name}: left out, said, nothing made at the link"] = (
            read(said(name), four="absent") and warned(name) and st.get(f"{name}_target") == "")
    # In the person's settings: a link for the file, or for its folder.
    line = 'Not sharing "xdg-config/gtk-4.0/gtk.css" with sandbox: a link is not followed'
    for name in ("own_file_link", "own_folder_link"):
        seen = said(name)
        res[f"{name}: at neither path, said once, the other file is read"] = (
            [seen.get(k) for k in ("own3", "own4", "theirs3", "theirs4")] == [["three"], ["absent"], ["three"], ["absent"]]
            and seen.get("listed") == ["gtk.css"] and not {"wrote", "removed", "seen"} & set(seen)
            and (st.get(name) or [1, ""])[1].count(line) == 1)
    return res


def judge_font_list(fl):
    """F20's verdicts, by name, from what flatpak-guest.py font_list() saw."""
    rc, out = fl.get("inside") or [1, ""]
    seen = kv_lines(out) if rc == 0 and "ran=yes" in out.splitlines() else {}
    return {
        "the person's cache is not shown": seen.get("cache") == [""],
        "an empty folder in its place, not writable": seen.get("dir") == ["yes"] and "wrote" not in seen,
        "the person's fonts are shown": "fg-font" in (seen.get("fonts") or [""])[0].split(),
    }


def judge_folders(fo, h):
    """F12's verdicts, by name, from what flatpak-guest.py folders() saw."""
    def out(k):
        v = fo.get(k)
        return v[1] if isinstance(v, (list, tuple)) and len(v) > 1 else (v or "")

    def lines(k):
        return out(k).splitlines()

    def subvols(text, person="u1"):
        return all(re.search(rf"^{n} {person} 700 256\b", text, re.M) for n in ("cache", "tmp", "reserved"))
    dirs = ("data", "cache", "tmp", "config", ".local/state", "sandbox", "reserved")
    kept = {"has=fg-kept", "has=fg-data", "has=fg-config", "has=fg-state", "has=fg-room"}
    remade = "reserved was without the no-copy-on-write mark"
    tmp_there, tmp_gone = {"has=fg-gone", "has=.fg-hidden"}, {"lacks=fg-gone", "lacks=.fg-hidden"}
    ren = fo.get("renamed") or {}
    new_run = (ren.get("new_run") or [1, ""])[1].splitlines()
    return {
        "mounts": all({f"mount={d}" for d in dirs} | {"var_tmp=same"} <= set(lines(k)) for k in ("write", "write_other")),
        "reserved": f"reserved={h}/apps/org.rouge.Test/reserved" in lines("write") and "marked reserved" in lines("state")
                    and remade in out("plain_run") and remade not in out("write") + out("read"),
        "modes": subvols(out("state")) and all(re.search(rf"^{re.escape(d)} u1 700 ", out("state"), re.M) for d in dirs),
        "second start": all(kept | tmp_there | {"sibling=hidden"} <= set(lines(k)) for k in ("read", "read_other")),
        # config/user-dirs.dirs: where the person's own is shown to the app (T1958).
        "snapshot": set(lines("snapshot")) == {"./app.toml", "./data/fg-data", "./config/fg-config", "./config/user-dirs.dirs", "./.local/state/fg-state",
                                               "cache 2", "tmp 2", "reserved 2"},
        "restored": "wrote=yes" in lines("restored_run") and subvols(out("restored_state"))
                    and lines("restored_state")[-1:] == ["data"] and fo.get("snapshot_left") is False,
        "plain": subvols(out("plain_state")) and ".cache.old" not in out("plain_state") and "has=fg-data" in lines("plain_run")
                 and "lacks=fg-room" in lines("plain_run") and "marked reserved" in lines("plain_state"),
        "persist": "record=hidden" in lines("persist") and {"record=hidden", "persisted=seen"} <= set(lines("persist_dot"))
                   and f"{h}/apps/org.rouge.Test/data/.fg-persist/f" in lines("persist_at")
                   and "record=seen" not in out("persist") + out("persist_dot"),
        "renamed": new_run == ["d", "c", "d", f"data={h}/apps/org.rouge.Test.New/data"]
                   and "cache 256" in ren.get("folders", ""),
        "cleaning": kept | tmp_there <= set(lines("after_clean")) and kept | tmp_gone <= set(lines("after_clean_old"))
                    and out("timer").strip() == "active",
        "sign-in": (fo.get("cycle") or {}).get("ok") is True and kept | tmp_gone <= set(lines("after_cycle"))
                   and subvols(out("after_cycle_state")),
    }


def judge_session_places(se):
    """F16's verdicts, by name, from what flatpak-guest.py session_places() saw."""
    places = set(se.get("places") or [])

    def ran(who):
        r = (se.get("runs") or {}).get(who) or {}
        lines = kv_lines(r.get("out", ""))
        return set(lines.get("wrote", [])), set(lines.get("refused", [])), set(r.get("there") or [])
    mine = {"user"}
    return {
        "the person writes them all": len(places) == 10 and ran("person") == (places, set(), places),
        "the session reads them": {"unit", "dropin", "autostart", "bus_exports"} <= set(se.get("read") or []),
        # The bus reads no service file of the data folder (T2157).
        "the data folder's service file is not read": "bus" not in (se.get("read") or ["bus"]),
        "no ~/.config": (se.get("home_config") or [0])[0] != 0,
        "the override was set": (se.get("override") or [1])[0] == 0,
        **{f"the app, asking by {how}": ran(how) == (mine, places - mine, mine) for how in ("manifest", "override", "flags")},
    }


def font_names(p):
    """Each font setting an app is told: [the family, the file it leads to in
    the sandbox, that file's family]."""
    return {m[0]: list(m[1:]) for m in re.findall(r"^name=([\w-]+)\|(.*)\|(.*)\|(.*)$", (p.get("names") or {}).get("out", ""), re.M)}


def judge_portal(p, after, person="u1"):
    """F15's verdicts, by name, from what flatpak-guest.py portal() saw."""
    AT_ONCE, STARTED = 1000, 5000  # ms: an answer, and one that starts the front end

    def said(run, name="settings"):
        return (p.get(run) or {}).get(name) or {} if isinstance(run, str) else (run or {}).get(name) or {}

    def reads(run, scheme, blue=False, within=AT_ONCE):
        s = said(run)
        w = s.get("words", "")
        accent = "'accent-color': <(0.0, 0.0, 1.0)>" in w
        return (s.get("rc") == 0 and s["ms"] < within and f"'color-scheme': <uint32 {scheme}>" in w and accent == blue
                and "'font-name': <'Inter Variable 9.75'>" in w and "'monospace-font-name': <'Fira Code 9'>" in w)

    def not_there(run, name="file", words=("No such interface", "UnknownMethod", "UnknownInterface")):
        s = said(run, name)
        return s.get("rc", 0) != 0 and s["ms"] < AT_ONCE and any(w in s["words"] for w in words)

    def no_backend(run):
        """Its defaults or an error, soon, and never the service's values."""
        s = said(run)
        return "rc" in s and s["ms"] < STARTED and "color-scheme" not in s["words"]
    hidden = ("ServiceUnknown", "AccessDenied")
    early = p.get("early") or {}

    def same_front(down, up):
        """One front end asked with the target down and still there with it
        up, offering what one started in the session does."""
        d, u, fresh = (early.get(k) or {} for k in (down, up, "fresh"))
        return (d.get("target") == "inactive" and u.get("target") == "active" and d.get("pid") == u.get("pid") not in (None, "", "0")
                and u["pid"] != fresh.get("pid") and u.get("offers") == fresh.get("offers")
                and any(o.startswith("org.freedesktop.portal.Settings ") for o in fresh.get("offers") or []))
    signals = (p.get("change") or {}).get("signals") or []
    names = font_names(p)
    ui, mono = names.get("font-name", ["", ""]), names.get("monospace-font-name", ["", ""])
    dm = p.get("damage") or {}
    six = p.get("kill_six") or {}
    kinds = ("broken", "one_megabyte", "link", "pipe", "missing")
    return {
        "folder": re.match(rf"{person} 700 directory$", p.get("folder", "")) is not None and p.get("removed") is True
                  and after == f"{person} 700 directory",
        "with the session": p.get("with_session") == ["active", "active"]
                            and p.get("after_session") == ["inactive", "inactive", "inactive"],
        "asked before the session": reads(early.get("asked"), 0, within=STARTED) and reads(early.get("asked_up"), 0)
                                    and same_front("before", "up"),
        "asked with the compositor down": reads(early.get("asked_down"), 0, within=STARTED) and reads(early.get("asked_again"), 0)
                                          and same_front("down", "again"),
        "defaults": reads("first", 0, within=STARTED),
        "fonts": all(f"font={f}" in (p.get("first") or {}).get("out", "")
                     for f in ("InterVariable.ttf", "InterVariable-Italic.ttf", "FiraCode-VF.ttf", "RougeSystemThai.ttf", "RougeSystemKorean.ttf")),
        # Whatever name the service says: "Inter" was the name of no font here,
        # and apps drew in another (T1292).
        "the interface font's name": bool(ui[0]) and ui[1].endswith("/rouge/InterVariable.ttf"),
        "the code font's name": mono[0] == "Fira Code" and mono[1].endswith("/rouge/FiraCode-VF.ttf"),
        "dark": reads("dark", 1, True),
        "change": any(0 <= t < 1 and "color-scheme" in w and "uint32 2" in w for t, w in signals),
        "damage, running": all(reads((dm.get(k) or {}).get("running"), *((0, False) if k == "missing" else (1, True)))
                               and dm[k].get("same_process") is True for k in kinds),
        "damage, at the start": all(reads((dm.get(k) or {}).get("started"), 0) for k in kinds),
        "stopped": reads("stopped", 1, True),
        "front end's limit": (p.get("front_memory") or [])[2:] == [str(512 << 20), "0"],
        "front end ended": reads("front_killed", 1, True, STARTED) and len(set(p.get("front_pids") or []) - {"", "0"}) == 2,
        "killed": reads("killed", 1, True) and len(set(p.get("killed_pids") or [])) == 2,
        "killed six times": reads("killed_six", 1, True) and len(set(six.get("pids") or []) - {"0"}) == 6
                            and 0 <= six.get("ms", -1) < 10000,
        "masked": no_backend("masked"),
        "front end's start, masked": no_backend("masked_front_start"),
        "back": reads("back", 1, True, STARTED),
        "file dialog": not_there("first") and not_there("masked_front_start"),
        "backend's own name": not_there("first", "backend", hidden) and not_there("ceiling_flag", "backend", hidden)
                              and (p.get("host") or [1])[0] == 0,
    }


def judge_secrets(s, signed_out, after, person="u1"):
    """F23's verdicts, by name, from what flatpak-guest.py secrets(),
    secrets_signed_out() and secrets_after() saw."""
    def got(key):
        v = s.get(key) or {}
        return (v.get("n"), v.get("sha"))

    first = got("first")
    mine = first[0] == 64 and first[1] is not None

    def same(v):
        return mine and (v.get("n"), v.get("sha")) == first

    def other(v):
        return mine and v.get("n") == 64 and v.get("sha") != first[1]

    def nothing(v):
        return mine and v.get("n") == 0

    def run(key):
        return s.get(key) or [None, ""]

    def refused(key):
        return run(key)[0] not in (0, None) and re.search(r"ServiceUnknown|AccessDenied", run(key)[1]) is not None

    def answers(key):
        return run(key)[0] == 0 and "uint32 1" in run(key)[1]

    journal = s.get("journal") or ""
    inside = run("inside")[1]
    link, short, pipe = s.get("link") or {}, s.get("short") or {}, s.get("full_pipe") or {}
    killed, restarted = s.get("killed") or {}, s.get("restarted") or {}
    later = after.get("second_app") or {}
    session = s.get("session") or {}
    # Each time the front end was started again, the wait for the portal.
    starts = [(s.get(k) or [None, None])[1] for k in ("known", "forgotten")]
    starts += [s.get("other_front"), after.get("front")]

    def again(d):
        pids = d.get("pids") or ["", ""]
        return same(d.get("asked") or {}) and not {"", "0"} & set(pids) and pids[0] != pids[1]

    sv = s.get("service") or {}
    exposure = re.search(r"exposure level for \S+: ([0-9.]+)", sv.get("exposure") or "")
    status = sv.get("status") or ""
    memory = sum(int(n) for n in re.findall(r"(\d+) kB", sv.get("memory") or ""))
    return {
        "started with the session": (session.get("wanted") == ["../xdg-desktop-portal.service", "../rouge-secrets.service"]
                                     and session.get("active") == ["active", "active"]),
        "offered again after each start of the front end": all((w or {}).get("offered") == [0, "u 1"]
                                                               and w.get("seconds", 99) <= 10 for w in starts),
        "offered": (s.get("offered") or [1, ""]) == [0, "u 1"],
        "64 bytes, the same again": mine and same(s.get("again") or {}),
        "kept in the app's folder": s.get("file") == [f"{person} 600 64 regular file", first[1]],
        "another app's differ": other(s.get("second_app") or {}),
        "another person's differ": other(s.get("second_person") or {}),
        "the app does not see the file": "control=yes" in inside and "looked=yes" in inside and "found=" not in inside,
        "the app cannot call the backend": (answers("inside_front") and answers("person_back")
                                            and refused("inside_back") and refused("inside_back_asked")),
        "only the front end is answered": (nothing(s.get("direct") or {}) and "ua{sv} 2 0" in s["direct"].get("words", "")
                                           and "not the portal's front end" in journal),
        "no id, nothing": nothing(s.get("no_id") or {}) and "not an app id" in journal,
        "no folder, nothing made": (nothing(s.get("no_folder") or {}) and s.get("no_folder_made") is False
                                    and "the app has no folder" in journal),
        "a full disk leaves nothing": (run("full_mount")[0] == 0 and nothing(s.get("full") or {})
                                       and s.get("full_left") == "filler" and other(s.get("full_freed") or {})),
        "a full pipe holds nobody up": (same(pipe.get("next") or {}) and pipe.get("flags_kept") is True
                                        and pipe.get("seconds", 99) < 5
                                        and "could not be written at once" in journal),
        "a link is not followed": (nothing(link.get("asked") or {}) and link.get("after") == ["symbolic link", "fg-kept"]
                                   and "the secret cannot be opened" in link.get("said", "")),
        "a short file is left": (nothing(short.get("asked") or {}) and short.get("after") == "10"
                                 and "the secret is damaged" in short.get("said", "")
                                 and same(s.get("restored_file") or {})),
        "the same after a kill": again(killed),
        "the same after a restart": again(restarted),
        "deleted with the app's data": s.get("deleted_left") is False and other(s.get("reinstalled") or {}),
        "back with its folder": run("snapshot")[0] == 0 and run("restore")[0] == 0 and same(s.get("restored") or {}),
        "hardened": (exposure is not None and float(exposure.group(1)) <= 1.0
                     and re.search(r"NoNewPrivs:\s+1", status) is not None and re.search(r"Seccomp:\s+2", status) is not None
                     and re.search(r"CapEff:\s+0{16}", status) is not None
                     and re.search(r"core file size\s+0\s+0", status) is not None),
        "sees only the apps": sv.get("home") == ["apps"],
        "no swap": sv.get("swap") == "0",
        "small at rest": 0 < memory < 3000,
        "signed out, not started, nothing written": (nothing(signed_out.get("asked") or {}) and bool(signed_out.get("before"))
                                                     and signed_out.get("before") == signed_out.get("after")
                                                     and signed_out.get("unit") != "active"
                                                     and "step NAMESPACE" in signed_out.get("journal", "")),
        "the same after a start of the machine": (same(after.get("app") or {}) and later.get("n") == 64
                                                  and later.get("sha") == got("second_app")[1]),
    }


def f23_secrets(b):
    """F23 (T1536): an app's own secret through the Secret portal. Last in the
    part, with a start of the machine of its own."""
    def guest(args, key, timeout):
        rc, out = b.run(f"python3 /run/ag/fg.py {args} 2>/run/ag/fg.err", timeout=timeout)
        try:
            return last_json(out)[key]
        except (ValueError, KeyError):
            _, err = b.run("tail -c 3000 /run/ag/fg.err", timeout=60)
            return {"harness_error": out[-2000:] + "\n" + err}

    s = guest("secrets u1 u2", "secrets", 1500)
    b.poweroff()
    b.boot()
    b.push(FG, "/run/ag/fg.py")
    signed_out = guest("secrets-signed-out u2", "secrets-signed-out", 600)
    signed_in = b.ag("prep", "u1", "in")
    after = guest("secrets-after u1", "secrets-after", 600)
    f23 = judge_secrets(s, signed_out, after)
    record("F23", "A sandboxed app has a secret of its own, which no other app gets",
           "the session starts the portal's front end and the service, and after each start of the front end again the "
           "portal is offered within 10 s; under the TEST image's ceiling an app asks the Secret portal and gets "
           "64 bytes, the same again, after the service is killed or restarted and after a start of the machine; another app, and the same app for another "
           "person, get others. They are in apps/<id>/secret, the person's, 0600, which the app does not see, and it "
           "cannot call the backend, also when it asks for the name, while the person's program can ask the backend its "
           "version. The backend answers nobody but the front end. No id, no folder, a full disk, a link or a short file "
           "in the file's place: nothing is written to the app's pipe and nothing made or changed; a full pipe holds no "
           "other app up. Deleting the app with its data deletes the secret; its folder put back from a snapshot brings "
           "it back. With the person signed out the service does not start and nothing is "
           "written in their folder. The service runs hardened (exposure at most 1.0, no capability, no core file), sees only the apps' folders of the person's, and holds "
           "under 3 MB of private memory",
           all(f23.values()), ", ".join(f"{k} {v}" for k, v in f23.items()) + f"; u1 signed in after the start: {signed_in}\n"
           + json.dumps({"secrets": s, "signed_out": signed_out, "after": after}, indent=1)[:12000])


def judge_message_size(m):
    """F24's verdicts, by name, from what flatpak-guest.py message_size() saw."""
    limit = 16 * 1024 * 1024

    def bus(name, saw, service):
        before, after = saw.get("before") or [], saw.get("after") or []
        both = len(before) == 2 and "0" not in before
        return {
            f"a message just under is answered on the {name} bus": saw.get("under") == [0, f"{limit - 1024} answered"],
            f"a message over is refused on the {name} bus": saw.get("over") == [0, f"{limit + 1024} refused"],
            f"the {name} bus and {service} go on": (both and before == after and saw.get("ping") == 0
                                                   and saw.get("ping_after") == 0),
        }
    return {
        "the session bus runs with our settings": "--config-file=/usr/share/rouge/session-bus.conf" in m.get("bus", ""),
        **bus("session", m, "the front end"),
        **bus("system", m.get("system") or {}, "the name resolver"),
    }


def part_fp():
    """F1 to F3 and F5 to F7 (F4, a real Flathub install, is later): the
    session's variables, an install from a small signed repository made in
    the guest into the user's folder and nothing written outside it, a
    second user who sees none of it, a run with our patched Flatpak (D108)
    under the folder's read-only root, the system's policy against an app
    that asks for everything, the account service's repair of what it
    finds in a folder, and the remotes it adds. The guest has no outside
    network (QEMU's restrict=on): no test downloads anything."""
    b = Box("FP")
    b.netdev = ",restrict=on"
    b.boot()
    b.push(FG, "/run/ag/fg.py")
    b.push(FG_REPO, "/run/ag/flatpak-repo.sh")
    b.ag("setup", "u1", "u2", "u3")
    for u in ("u1", "u2", "u3"):
        b.ag("prep", u, "in")
    pw = b.state["users"]["u1"]["pw"]
    pw3 = b.state["users"]["u3"]["pw"]
    rc, out = b.run(f"python3 /run/ag/fg.py all u1 '{pw}' u2 u3 '{pw3}' 2>/run/ag/fg.err", timeout=2400)
    try:
        r = last_json(out)
    except ValueError:
        _, err = b.run("tail -c 3000 /run/ag/fg.err", timeout=60)
        record("F1", "Flatpak tests (harness error)", "-", "error", out[-3000:] + "\n" + err)
        b.poweroff()
        return
    h = "/home/u1"
    want = {"XDG_CONFIG_HOME": f"{h}/config/xdg/config", "XDG_DATA_HOME": f"{h}/config/xdg/data",
            "XDG_STATE_HOME": f"{h}/config/xdg/state", "XDG_CACHE_HOME": f"{h}/config/cache",
            "FLATPAK_USER_DIR": f"{h}/config/flatpak", "FLATPAK_APP_DATA_DIR": f"{h}/apps/{{id}}",
            "GNUPGHOME": f"{h}/config/xdg/data/gnupg", "HISTFILE": f"{h}/config/xdg/state/bash/history"}

    # F1: the session.
    m = r.get("manager", {})
    env = m.get("env", {})
    uid = b.state["users"]["u1"]["uid"]
    menv_ok = all(env.get(k) == v for k, v in want.items())
    dirs = env.get("XDG_DATA_DIRS", "").split(":")
    data_dirs_ok = bool(dirs) and dirs[0] == f"{h}/config/flatpak/exports/share"
    run_ok = env.get("XDG_RUNTIME_DIR") == f"/run/user/{uid}" and "bus" in env.get("DBUS_SESSION_BUS_ADDRESS", "")
    pam = r.get("pam", {})
    penv = pam.get("env", {})
    pam_ok = pam.get("open_session") == 0 and all(penv.get(k) == v for k, v in want.items())
    subvol_ok = all(re.match(r"u1 700 256 directory", m.get(f"subvolume_{n}", "")) for n in ("cache", "flatpak"))
    remotes = m.get("remotes", [1, ""])
    remotes_ok = remotes[0] == 0 and re.search(r"^flathub\s+https://dl\.flathub\.org/repo/", remotes[1], re.M) is not None
    key_ok = "same-file-as-fdsdk" in m.get("flathub_key_from_usr", "") and "flathub.trustedkeys.gpg" in m.get("flathub_key_from_usr", "")
    so = r.get("system_override", {})
    so_ok = (so.get("resolves") == "/usr/share/rouge/flatpak/overrides/global"
             and re.search(r"^filesystems=!host:reset;", so.get("content", ""), re.M) is not None
             and "sysinit.target" in so.get("tmpfiles_before", "").split()
             and sorted(so.get("tmpfiles_result", "").split()) == ["active", "success"])
    record("F1", "A signed-in user's session has the folder's variables, a bus, and Flathub; the policy is in place before it",
           "the user's systemd manager (sign-in through the service) and a PAM session of rouge-signin both have "
           "XDG_CONFIG_HOME, XDG_DATA_HOME, XDG_STATE_HOME under config/xdg, XDG_CACHE_HOME=config/cache, "
           "FLATPAK_USER_DIR=config/flatpak and FLATPAK_APP_DATA_DIR=apps/{id} (spec 04 section 9.3); "
           "the manager also has XDG_RUNTIME_DIR, the session bus, and the installation's exports first on "
           "XDG_DATA_DIRS (Flatpak's generator ran after ours); config/flatpak and config/cache are subvolumes "
           "(inode 256) owned by the user, 0700; the user's installation has the flathub remote with its key, from "
           "the file in /usr, added when the session started (with no network); the system's global override "
           "resolves to the image's file, starts with the reset (!host:reset), and is linked by "
           "systemd-tmpfiles-setup, which ran and is ordered before sysinit.target, so before any service or "
           "session",
           menv_ok and data_dirs_ok and run_ok and pam_ok and subvol_ok and remotes_ok and key_ok and so_ok,
           f"manager vars {menv_ok}, data dirs {data_dirs_ok}, runtime/bus {run_ok}, PAM {pam_ok}, "
           f"subvolumes {subvol_ok}, remotes {remotes_ok}, key {key_ok}, system override {so_ok}\n"
           + json.dumps(m, indent=1)[:5000] + "\nPAM: " + json.dumps(pam, indent=1)[:2500]
           + "\nsystem override: " + json.dumps(so, indent=1)[:3000])

    # F2: install; where every byte went; the other user.
    i = r.get("install", {})
    o = r.get("other", {})
    lk = r.get("leaks", {}).get("paths")
    inst_ok = (i.get("install", [1])[0] == 0 and i.get("install_greedy", [1])[0] == 0
               and "org.rouge.Test.Greedy" in i.get("list", [1, ""])[1]
               and "/active/files" in i.get("deploy", "") and "config/flatpak/app/" in i.get("deploy", ""))
    root_ok = i.get("root_before") == ["apps", "config", "user"] and i.get("root_after") == ["apps", "config", "user"]
    # The overrides' folder, and in it only links to the image's files of the
    # same name: the one for all apps, and those of our apps that need no
    # folder (os/files/flatpak/no-folders.list, T701).
    sys_have = i.get("system_installation") or []
    sys_ok = ("/var/lib/flatpak/overrides d" in sys_have
              and "/var/lib/flatpak/overrides/global l /usr/share/rouge/flatpak/overrides/global" in sys_have
              and all(l == "/var/lib/flatpak/overrides d"
                      or re.fullmatch(r"/var/lib/flatpak/overrides/([A-Za-z0-9._-]+) l /usr/share/rouge/flatpak/overrides/\1", l)
                      for l in sys_have)
              and i.get("var_tmp_flatpak_cache") == [])
    lks = r.get("leaks", {})
    leak_ok = lk == [] and lks.get("inside_count", 0) > 0 and lks.get("inside_outside_home") == []
    o_inst = (o.get("installation") or [1, ""])[1]
    other_ok = ("org.rouge.Test" not in o.get("list", [0, "org.rouge.Test"])[1] and o.get("info", [0])[0] != 0
                and o.get("read_folder", [0])[0] != 0 and o.get("read_installation", [0])[0] != 0
                and (o.get("remotes") or [1])[0] == 0 and "rouge-test" not in o["remotes"][1]
                and "org.rouge" not in o_inst and "/config/flatpak" in o_inst and f"{h}/" not in o_inst)
    record("F2", "An app installs into the user's folder, nothing is written outside it, another user sees nothing",
           "from a signed repository made in the machine: the two apps and their runtime install into "
           "config/flatpak (the user installation); the folder's root is still exactly apps, config, user; "
           "outside the folder, nothing new or changed in /etc, /var, /tmp, /run or /home (the user's runtime "
           "directory, which is memory, and the system's own logs and state excepted; a directory in which an entry "
           "was only made and removed is listed, not judged), the system installation "
           "holds only links to the image's overrides and no /var/tmp/flatpak-cache-*; every path written since "
           "the marker (install, runs, data) is inside the user's folder; the second user's own installation (in "
           "their own folder) holds and lists nothing, their remotes do not include the first user's, and they "
           "cannot read the first user's folder",
           inst_ok and root_ok and sys_ok and leak_ok and other_ok,
           f"install {inst_ok}, root {root_ok}, system installation {sys_ok}, nothing outside {leak_ok}, "
           f"other user {other_ok}\nwritten outside the folder: {lk}\n"
           f"written inside the folder since the marker: {lks.get('inside_count')} paths, under {lks.get('inside_tops')}\n"
           f"searched outside: {lks.get('roots')}\n"
           f"directories only touched (an entry made and removed; recorded, not judged): "
           f"{r.get('leaks', {}).get('touched_dirs')}\n" + json.dumps(i, indent=1)[:5000]
           + "\nother user: " + json.dumps(o, indent=1)[:2000])

    # F10: the kind of file the installed app declares is found for it
    # (T564): Flatpak's trigger built the cache of the exported entries.
    kd = r.get("kinds", {})
    gio_rc, gio_out = (kd.get("gio") or [1, ""])[:2]
    listed, inside_reg = [], False
    for line in gio_out.splitlines():
        if line.startswith("Registered applications:"):
            inside_reg = True
        elif inside_reg and line.startswith("\t"):
            listed.append(line.strip())
        else:
            inside_reg = False
    cache_ok = "application/x-rouge-test=org.rouge.Test.desktop;" in (kd.get("cache") or "").splitlines()
    # It declares programs too (T576): the image's list keeps them from it.
    prog = (kd.get("gio_program") or [1, ""])[1]
    opened = (kd.get("open_program") or [1, ""])[1]
    kept = (prog.splitlines() or [""])[0].endswith(": rouge-not-opened.desktop") and "org.rouge.Test.desktop" in prog
    refused = ("rc=0" in opened.splitlines() and "a file was not opened: no app opens this kind by a click" in opened
               and "hello from" not in opened)
    kinds_ok = gio_rc == 0 and "org.rouge.Test.desktop" in listed and cache_ok and kept and refused
    record("F10", "After an app is installed for the user, the kind of file it declares is found for it, and a "
           "program is not opened by it",
           "the app's exported desktop entry declares application/x-rouge-test; after the install, the user "
           "installation's exports/share/applications holds a mimeinfo.cache (written by Flatpak's trigger with "
           "the image's update-desktop-database) that names the entry for that kind, and gio mime for that kind, "
           "run in the user's session, lists org.rouge.Test.desktop among the registered applications; the entry also "
           "declares application/x-executable: gio mime registers it for that kind and names rouge-not-opened.desktop "
           "as the default, and gio open of a program runs that entry's program and not the app",
           kinds_ok,
           f"cache names it {cache_ok}; gio rc {gio_rc}, registered {listed}; programs kept from it {kept}, "
           f"gio open refused {refused}\n" + json.dumps(kd, indent=1)[:4000])

    # F3: run with the patch; remove.
    ru = r.get("run", {})
    rm = r.get("remove", {})
    inside = kv_lines(ru.get("run", [1, ""])[1])
    perms = ru.get("permissions", [1, ""])[1]
    run_ok = ru.get("run", [1])[0] == 0 and "hello from org.rouge.Test" in ru.get("hello", [1, ""])[1]
    ap = f"{h}/apps/org.rouge.Test"
    data_ok = (all(inside.get(k) == [f"{ap}/{v}"] for k, v in
                   (("XDG_DATA_HOME", "data"), ("XDG_CACHE_HOME", "cache"), ("XDG_CONFIG_HOME", "config"),
                    ("XDG_STATE_HOME", ".local/state"), ("TMPDIR", "tmp")))
               and set(inside.get("app_entry", [])) == {"data", "cache", "tmp", "config", ".local", "sandbox", "reserved"} and inside.get("wrote_data") == ["yes"]
               and "u1 " in ru.get("data_on_host", "") and "from-the-app" in ru.get("data_on_host", ""))
    seen = set(inside.get("visible", []))
    hidden = set(inside.get("hidden", []))
    reach_ok = (inside.get("wrote_user") == ["yes"] and {f"{h}/user", f"{h}/apps/org.rouge.Test/data"} <= seen
                and seen <= {f"{h}/user", f"{h}/apps/org.rouge.Test/data", f"{h}/config"}
                and {f"{h}/config/xdg", f"{ap}/app.toml", f"{ap}/.ld.so", f"{h}/apps/fg-other-app", f"{h}/.var"} <= hidden
                and not inside.get("config_file") and inside.get("apps_entry") == [f"{h}/apps/org.rouge.Test"]
                and granted_filesystems(perms) == STYLE_FILES + ["~/user"])
    root_ok = ru.get("root_after") == ["apps", "config", "user"]
    # The second patch: the host's GnuPG home and history files are not
    # passed in (the session sets all four), and an app may still set one.
    host_vars = ("GNUPGHOME", "HISTFILE", "PYTHON_HISTORY", "SQLITE_HISTORY")
    vars_ok = (all(inside.get(f"passed_{v}") == ["unset"] for v in host_vars)
               and "GNUPGHOME=/app-set" in ru.get("env_kept", [1, ""])[1].splitlines())
    rm_ok = (rm.get("uninstall", [1])[0] == 0 and not rm.get("left_files") and "org.rouge.Test" not in rm.get("list", [1, "org.rouge.Test"])[1])
    # The parser refuses every bad value, and nothing is made for it.
    g = r.get("greedy", {})
    bad = g.get("bad_templates", {})
    tmpl_ok = (len(bad) >= 11 and all("Ignoring FLATPAK_APP_DATA_DIR" in v[1] and "rc=0" not in v[1] for v in bad.values())
               and g.get("root_after") == ["apps", "config", "user"])
    # --delete-data with our layout.
    dd = r.get("delete_data", {})
    after = set(dd.get("after", "").splitlines())
    dd_all = (dd.get("all") or [1, ""])[1]
    dd_ok = (dd.get("one", [1])[0] == 0 and dd.get("greedy_folder_left") is False
             and dd.get("all", [1])[0] == 0 and "No app data to delete" in dd.get("again", [1, ""])[1]
             and {"./fg-no-data/keep", "./fg-other-app/secret",
                  "./notes/data/n", "./my notes/data", "./org.rouge.Linked/data"} <= after
             and "notes" not in dd_all and "Linked" not in dd_all and dd.get("linked_target", "").strip() == "l"
             and "./org.rouge.Gone" not in after and not any("Greedy" in a for a in after))
    sp = g.get("space", {})
    app = sp.get("app") or [1, ""]
    record("SPC7", "A Flatpak does not see the files of where the space is", "the app the policy gives most runs and finds "
           "no /run/rouge, while the account's file is there outside (task T803)",
           sp.get("file", "none") in sp.get("host", "").split() and app[0] == 0 and "ran" in app[1] and "SEEN" not in app[1], json.dumps(sp))
    record("F3", "The app runs under the folder's read-only root, keeps its files in apps/<id>, reaches only ~/user and the two style files",
           "with our patched Flatpak (D108): the app runs; its data, cache, config, state and temporary files are in "
           "apps/org.rouge.Test/{data,cache,config,.local/state,tmp}, it sees those, sandbox and reserved there and nothing else, and "
           "what it writes lands in the folder, owned by the user; the system's global override, in the "
           "system installation, applies to the user's installation: the app asked for the whole home folder and "
           "gets only ~/user (writable), the two GTK style files (F19), its own data folder, and none else of config/xdg, its app.toml, another app's "
           "folder or ~/.var (config/ appears only as the empty path to Flatpak's own hidden installation, with no "
           "file in it); the folder's root is still apps, config, user; removing the app (spec 03 section 9) "
           "leaves no file that names it (empty directories of the OSTree repository are listed); every malformed "
           "FLATPAK_APP_DATA_DIR (an empty, . or .. component, a trailing slash, {id} twice, inside a component, "
           "first or missing, a relative path) is refused with a warning and the run fails without making anything; "
           "flatpak uninstall --delete-data removes an app's whole folder, its record included, skips entries of apps/ with no data folder, lists none of a name "
           "that is not an app ID (apps/notes/data a directory, apps/my notes/data a file) or an app ID whose data "
           "path is a link (the link's target untouched), and finds nothing the second time; with the second patch, "
           "GNUPGHOME, HISTFILE, PYTHON_HISTORY and SQLITE_HISTORY, set in the session, are unset inside the "
           "sandbox, and an app that sets GNUPGHOME itself (--env) still gets its own value",
           run_ok and data_ok and reach_ok and root_ok and rm_ok and tmpl_ok and dd_ok and vars_ok,
           f"run {run_ok}, data {data_ok}, reach {reach_ok}, root {root_ok}, removal {rm_ok}, templates {tmpl_ok}, "
           f"delete-data {dd_ok}, host variables {vars_ok}\n"
           f"host variables inside the sandbox: "
           f"{ {k: v for k, v in inside.items() if k.startswith('passed_')} }\n"
           + json.dumps(ru, indent=1)[:5000] + "\nremoval: " + json.dumps(rm, indent=1)[:2500]
           + "\ntemplates: " + json.dumps(bad, indent=1)[:4000] + "\ndelete-data: " + json.dumps(dd, indent=1)[:2500])

    # F5: the policy against an app that asks for everything; sub-sandboxes.
    gin = kv_lines(g.get("run", [1, ""])[1])
    gperms = g.get("permissions", [1, ""])[1]
    reached = gin.get("reached", [])
    gd = f"{h}/apps/org.rouge.Test.Greedy"
    policy_ok = (g.get("run", [1])[0] == 0 and not reached and len(gin.get("hidden", [])) == 10
                 and set(gin.get("visible", [])) == {f"{h}/user", f"{gd}/data"} and gin.get("wrote_user") == ["yes"]
                 and granted_filesystems(gperms) == STYLE_FILES + ["~/user"])
    spawned = g.get("spawned", "")
    spawn_ok = (gin.get("gdbus") != ["absent"]
                and re.search(rf"fg-spawn-plain: XDG_DATA_HOME={re.escape(gd)}/data TMPDIR=\S+ ROUGE_RESERVED_DIR={re.escape(gd)}/reserved sandbox=no$", spawned, re.M) is not None
                and re.search(rf"fg-spawn-clear: XDG_DATA_HOME=\S+ TMPDIR=\S+ ROUGE_RESERVED_DIR={re.escape(gd)}/reserved sandbox=no$", spawned, re.M) is not None
                and re.search(rf"fg-spawn-sandbox: XDG_DATA_HOME=(?!{re.escape(h)}/apps/)\S+ TMPDIR=unset ROUGE_RESERVED_DIR=unset sandbox=yes$", spawned, re.M) is not None)
    gap = {k: gin.get(k) for k in ("bus_address", "flatpak_session_helper", "dev_entries", "dev", "slash_home_entry")}
    record("F5", "An app that asks for every kind of file access gets only ~/user, the two style files and its own data; sub-sandboxes keep the layout",
           "an app whose manifest asks for home, host, xdg-cache, xdg-config, xdg-data, xdg-documents, ~/config, "
           "~/apps, /home, /var and xdg-run/systemd reaches none of ten marker files (config, config/cache, config/flatpak, "
           "config/xdg/config, data and state, another app's data folder, this folder's other app's data folder, "
           "/var/lib, /etc), sees ~/user (and writes there) and its own data folder, and flatpak info shows ~/user "
           "and the two GTK style files as its only granted filesystems; three sub-sandboxes started through the Flatpak portal (plain, "
           "clear-env, and --sandbox with a folder exposed, which is given neither the app's data folder nor a TMPDIR) "
           "start and write where the layout says, and the third alone is a --sandbox one by Flatpak's own record in "
           "it (/.flatpak-info) (each start "
           "fails if the layout is lost: the default ~/.var/app cannot be made); what the app gets of the session "
           "bus, Flatpak's bus name and devices, which the policy does not cover yet, is recorded, not judged",
           policy_ok and spawn_ok,
           f"policy {policy_ok}, sub-sandboxes {spawn_ok}\nnot covered by the policy (recorded): {json.dumps(gap)}\n"
           f"spawned: {spawned}\nspawn calls: {json.dumps(g.get('spawn_calls'))[:3000]}\n"
           + (f"portal log: {g.get('spawn_log')}\n" if g.get("spawn_log") else "")
           + f"journal where a spawn left no file: {json.dumps(g.get('spawn_missing'), indent=1)}\n"
           + json.dumps(g.get("run"), indent=1)[:4000] + "\npermissions: " + gperms[:1500])

    # F8: what an app gets of each kind of access the file policy does not
    # govern (recorded, the table of spec 03 section 5).
    ak = r.get("ask", {})
    rows, ask_ok = ask_table(ak)
    record("F8", "What an app gets per kind of access the file policy does not govern (recorded)",
           "one app per kind (nothing, the session bus, org.freedesktop.Flatpak, the system bus, all devices, X11, "
           "the ssh and GnuPG agents, PipeWire's socket under xdg-run), each probing from inside what it got and "
           "whether it reaches the user's ~/config marker and another app's data marker, directly or through a "
           "process started on the host; recorded, not judged (the probe itself must have run for every kind)",
           "recorded" if ask_ok else "error",
           "\n".join(rows) + "\n\n" + json.dumps(ak, indent=1)[:9000])

    # F9: the permission ceiling (our Flatpak's patch 0003).
    ce = r.get("ceiling", {})
    checks = ce.get("checks") or {}
    want_checks = ["manifest_wildcard", "manifest_session_bus", "user_override", "run_flags", "system_dir_env",
                   "update_adds_name", "spawn_from_sandbox", "devel", "other_runtime"]
    escaped = [k for k in want_checks if (checks.get(k) or {}).get("escaped") is not False]
    reader_ok = all((ce.get(k) or {}).get("ok") is True for k in ("bad_ceiling", "grant", "bad_grant"))
    wild = kv_lines((checks.get("manifest_wildcard") or {}).get("out", ""))
    nets = wild.get("net", [""])[0].split()
    net_ok = "lo" in nets and len(nets) > 1
    # What the ceiling still gives, in its finer forms: a name under one of
    # its wildcards (org.mpris.MediaPlayer2.*), a listed interface of the
    # desktop portal and not an unlisted one, and "all devices" as dri.
    refused = ("AccessDenied", "ServiceUnknown", "not allowed")
    given_ok = (wild.get("own_wild", [""])[0].startswith("(uint32 1,)")
                and wild.get("own_app_id", [""])[0].startswith("(uint32 1,)")
                and wild.get("own_own_mpris", [""])[0].startswith("(uint32 1,)")
                and not any(x in wild.get("portal_listed", [""])[0] for x in refused)
                and any(x in wild.get("portal_unlisted", [""])[0] for x in refused))
    image = kv_lines((ce.get("image_list") or {}).get("out", ""))
    every = kv_lines((ce.get("image_every_player") or {}).get("out", ""))
    owned = lambda said, key: said.get(key, [""])[0].startswith("(uint32 1,)")
    denied = lambda said, key: any(x in said.get(key, [""])[0] for x in refused)
    image_ok = (all(owned(image, k) for k in ("own_own_mpris", "own_declared_mpris", "own_declared_many_mpris"))
                and denied(image, "own_undeclared_mpris")
                and owned(every, "own_own_mpris")
                and all(denied(every, k) for k in ("own_declared_mpris", "own_declared_many_mpris", "own_undeclared_mpris")))
    r1 = ce.get("review1") or {}
    want_r1 = ["own_portal_id", "portal_any_documents", "portal_service_any", "no_dri_kept", "dri_conditions", "user_dirs",
               "fifo", "portal_interface_name", "metadata_name", "portal_other_path",
               "request_close_session_path", "never_dirs", "never_open_any"]
    review_before = [k for k in want_r1 if (r1.get(k) or {}).get("before") is not False]
    review_ok = not review_before and (r1.get("metadata_name") or {}).get("edited") is True
    # A second name (D414). Given is the bus's answer 1 and nothing else;
    # refused is a refusal we know, not a line that is missing.
    office, bleach = "org.rouge.Names.Office", "org.bleachbit.BleachBit"
    said, lines, by_id = ce.get("names") or {}, ce.get("names_lines") or {}, ce.get("names_id") or {}
    yes = lambda reply: (reply or "").startswith("(uint32 1,)")
    no = lambda reply: any(x in (reply or "") for x in refused)
    names_given = {office: ["org.rouge.Names.OfficeIpc0", "org.rouge.Names.OfficeFam.one",
                            "org.rouge.names.officeCaps", "org.rouge.Names.Fam.one"],
                   bleach: ["org.gnome.Bleachbit"]}
    never = ["org.freedesktop.secrets", "org.freedesktop.ReserveDevice1.Audio0", "org.kde.fgOther"]
    names_refused = never + ["org.rouge.Names.Officepart", "org.rouge.Names.OfficeOther",
                             "org.rouge.Names.OfficeOther.Sub", "org.rouge.Names.OfficeOTHER",
                             "org.rouge.Names.OfficeOtherIpc", "org.rouge.Names.OfficeZ.one",
                             "org.gnome.Bleachbit"]
    names_wrong = ([f"{n} not given to {app}" for app, ns in names_given.items() for n in ns
                    if not yes((said.get(app) or {}).get(n))]
                   + [f"{n} not refused to {office}" for n in names_refused if not no((said.get(office) or {}).get(n))]
                   + [f"{n} not refused despite a line" for n in never if not no(lines.get(n))]
                   + [f"{n} not refused to the app of that id" for n in ("org.freedesktop.secrets", "org.freedesktop.secrets.x")
                      if not no(by_id.get(n))])
    if not yes(lines.get("org.rouge.Names.OfficeIpc0")):
        names_wrong.append("nothing given beside the lines for the three")
    bad_line = ce.get("names_bad_line") or ""
    names_ok = (not names_wrong and "Nothing is granted to" in bad_line
                and '"org.freedesktop.secrets" is given to no app' in bad_line)
    gperm = (ce.get("greedy_permissions") or [1, ""])[1]
    dri_ok = re.search(r"^devices=dri;$", gperm, re.M) is not None
    ceil_ok = (not escaped and reader_ok and net_ok and given_ok and dri_ok and image_ok and review_ok and names_ok and (ce.get("mount") or [1])[0] == 0
               and (ce.get("umount") or [1])[0] == 0 and (ce.get("upd_update") or [1])[0] == 0
               and (ce.get("image_ceiling") or "").startswith("root 644"))
    record("F9", "The permission ceiling caps every way an app was seen to widen its sandbox",
           "with a strict ceiling in place of the TEST image's (network, Wayland, sound, the GPU, ~/user, three "
           "portals), none of these reaches a host process, more than 20 device nodes, or a portal's name: an app's "
           "own manifest asking for every org.freedesktop name and to own a portal's name; one asking for the session "
           "bus, Flatpak's name and every device; a per-user override; flags on flatpak run; FLATPAK_SYSTEM_DIR "
           "moved; an update that adds org.freedesktop.systemd1; a sub-sandbox asked of the Flatpak portal from a "
           "--sandbox start; --devel and --runtime= are refused. What the ceiling allows is still given: the network, "
           "a name under one of its wildcards, the app's own id and its own MPRIS name, the one desktop-portal interface it "
           "lists (and not another, nor the same on another object), and the graphics card to an app that asks for "
           "every device. The first review's findings, each seen to fail before: an app whose id is under the portals' "
           "names does not own it; portal OPEN-ANY does not open other portal services and portal-service OPEN-ANY is "
           "refused; an explicit no to dri and dri's own conditions are kept; user-dirs names, a FIFO and a portal line "
           "that is no interface name are refused (the FIFO at once); flatpak info "
           "takes the id from the ref; Request.Close only on request objects. The folders other apps keep under "
           "xdg-run/app, and the paths that lead there, are refused in the ceiling and in a grant file, and a "
           "ceiling open for every folder does not give them. Under the TEST list itself an app keeps "
           "its own MPRIS name and owns the player names its package declares, one by one or a family of them (name.*), "
           "and no other; an app that asks for every player's name gets none by it (D408). "
           "A ceiling writable by its group grants nothing and says so; a grant file adds to the ceiling, and one "
           "not owned by root grants nothing and says so. A second name (D414), asked of the bus under the strict ceiling "
           "with the image's own own-for lines: an app owns one that begins with its id, capitals aside, a family of them, "
           "and one a line ties to it; not one where a lowercase letter continues the id's last word, not another "
           "installed app's id, a name under it, the id in other capitals, a name that begins with a longer id of it or "
           "a family over it, not one a line ties to another app; and nobody owns the keyring's name, a sound card's "
           "or all of KDE's, by any line or by the app's own id, and an own-for line that names one makes the ceiling "
           "grant nothing. Each of the nine was an escape on Flatpak without the patch",
           ceil_ok,
           f"escaped: {escaped}; reader {reader_ok}; network allowed {net_ok}; finer grants {given_ok}; "
           f"all devices as dri {dri_ok}; the TEST list's MPRIS names {image_ok}; review 1 as before: {review_before}; "
           f"second names wrong: {names_wrong}, a line naming the keyring: {bad_line[-120:]!r}\n"
           + json.dumps(ce, indent=1)[:9000])

    # F25: a build set aside twice (patch 0011, T1916).
    rounds = r.get("aside", {}).get("rounds") or []
    kept = rounds[-1].get("aside", []) if rounds else []
    commits = {o.get("commit") for o in rounds}
    aside_ok = (len(rounds) == 2 and all(o.get("running", 0) >= i and o.get("still_running", 0) >= i
                                         and (o.get("remove") or [1])[0] == 0 for i, o in enumerate(rounds, 1))
                and len(commits) == 1 and all(commits)
                and len([n for n in kept if n.startswith(f"org.rouge.Test.Ceil.None-{max(commits)}")]) == 2)
    record("F25", "A running app's build is set aside a second time without an error",
           "an app is installed, opened and removed while it runs, then installed, opened and removed again while both "
           "copies run: both removals end well, both copies run on, and two set-aside folders of the same commit are kept under .removed (our Flatpak's "
           "patch 0011; without it the second ends with \"Directory not empty\")",
           aside_ok, json.dumps(rounds, indent=1)[:4000])

    # F26: the standard folders told to an app (patch 0012, T1958).
    di = r.get("dirs", {})
    given, not_given = kv_lines(di.get("given", "")), kv_lines(di.get("not_given", ""))
    said = lambda d, k: d.get(k, [""])[0]
    dirs_ok = (said(given, "told") == "yes" and said(given, "download").endswith("/user/Downloads")
               and said(given, "save") == "yes" and said(given, "wrote") == "no"
               and "saved" in di.get("file", "").splitlines()
               and di.get("before") and di.get("before") == di.get("after")
               and said(not_given, "told") == "no")
    record("F26", "An app that is given the person's folder is told where Downloads is, and what it saves there is kept",
           "a test app reads user-dirs.dirs at its own XDG_CONFIG_HOME, takes XDG_DOWNLOAD_DIR from it, saves a file "
           "there and ends: the file is in the person's Downloads; the app cannot write what it was told, and the "
           "person's own user-dirs.dirs is unchanged; an app started without ~/user is told nothing (our Flatpak's "
           "patch 0012; without it the app is told nothing and Downloads is a folder of its Home, lost when it ends)",
           bool(dirs_ok), json.dumps(di, indent=1)[:4000])

    # F27: the video decoder's files (patch 0013, D442).
    vd = r.get("video_decoder", {})
    seen = lambda key: vd.get(key, "").split()
    both, none = ["video200", "media200", "done"], ["done"]
    f27 = {"with": seen("with") == both, "no_folder": seen("no_folder") == none, "taken": seen("taken") == none,
           "without": seen("without") == none, "sub_plain": seen("sub_plain")[-3:] == both,
           "sub_sandbox": seen("sub_sandbox")[-1:] == none and not set(both[:2]) & set(seen("sub_sandbox")),
           "sub_gpu": seen("sub_gpu")[-3:] == both}
    record("F27", "An app that may use the graphics card is given the video decoder's files and no other",
           "with files made by hand, two of them linked in /dev/rouge/video-decoder: an app with the graphics card sees "
           "those two, not the one without a link (the camera's stand-in), nor what a link gives under another name, "
           "that leads nowhere or that is no device; an app without the card, the app with --nodevice=dri and a "
           "--sandbox sub-sandbox see none; a sub-sandbox that keeps the card sees the two; without the folder "
           "nothing changes (our Flatpak's patch 0013; without it no app sees them)",
           all(f27.values()), ", ".join(f"{k} {v}" for k, v in f27.items()) + "\n" + json.dumps(vd, indent=1)[:4000])

    # F19: the two GTK style files (patch 0008, T1188).
    st = r.get("styles", {})
    f19 = judge_styles(st)
    record("F19", "A sandboxed app reads the account's two GTK style files, and cannot change them",
           "with gtk-4.0/gtk.css and gtk-3.0/gtk.css in the person's config, an app started for the first time reads both "
           "at its own XDG_CONFIG_HOME and at the person's path, started as a unit of the user's manager, by the bus and "
           "as a copy asked of the Flatpak portal; it can neither write nor remove them, and sees nothing else of gtk-3.0, "
           "bookmarks included; with no file there is no error and nothing is made. A link or a file that the app puts "
           "in the place of its gtk-4.0 folder, or a link in the place of gtk.css there, is not followed: that entry is "
           "left out with a line that says so, and nothing is made where the link leads. The person's own gtk.css as a "
           "link, or its folder as a link, is given at neither path, said once, and the other file is read",
           all(f19.values()), ", ".join(f"{k} {v}" for k, v in f19.items()) + "\n" + json.dumps(st, indent=1)[:9000])

    # F20: an app makes its own list of the person's fonts (patch 0009, T1176).
    fl = r.get("font_list", {})
    f20 = judge_font_list(fl)
    record("F20", "A sandboxed app is shown the person's fonts and not the person's cache of them",
           "with a font and a font cache in the person's folders, /run/host/user-fonts holds the font and "
           "/run/host/user-fonts-cache is an empty folder that cannot be written: a cache written by a newer "
           "fontconfig is not read by an older one in an app's runtime",
           all(f20.values()), ", ".join(f"{k} {v}" for k, v in f20.items()) + "\n" + json.dumps(fl, indent=1)[:3000])

    # F22: what opening a socket loads, from inside an app (task T513).
    kr = r.get("kernel_reach", {})
    got = kv_lines(kr.get("inside", [None, ""])[1])
    f22 = {"the module was not loaded before": kr.get("before") is False,
           "the kernel has the module": kr.get("module") is True,
           "the kernel says there is no nbd family": got.get("nbd") == ["255"] and "No such file or directory" in kr.get("inside", [None, ""])[1],
           "asking for nbd loads nothing": kr.get("after") is False}
    record("F22", "A sandboxed app loads no unused module by opening a socket",
           "an app with no permission asks netlink for the nbd family, which the kernel has as a module: nothing is "
           "loaded, and the kernel answers that there is no such family (task T513)",
           all(f22.values()), ", ".join(f"{k} {v}" for k, v in f22.items()) + "\n" + json.dumps(kr, indent=1)[:3000])

    # F24: the size of one message on a bus (T1538, T1698).
    ms_ = r.get("message_size", {})
    f24 = judge_message_size(ms_)
    record("F24", "A message far larger than any program needs is refused by the session bus and the system bus",
           "the person's bus runs with our settings; on it a call of the portal's front end, and on the system bus "
           "one of the name resolver, of just under 16 MiB is answered, one just over is refused with its sender's "
           "connection, and each bus and the service called are the same processes and answer on",
           all(f24.values()), ", ".join(f"{k} {v}" for k, v in f24.items()) + "\n" + json.dumps(ms_, indent=1)[:3000])

    # F12: each app's folders (patch 0005).
    fo = r.get("folders", {})
    f12 = judge_folders(fo, h)
    record("F12", "Each app has its data, cache, temporary and reserved folders; a snapshot leaves out the last three",
           "two apps, each in apps/<id>: data, cache, tmp, config, .local/state, sandbox and reserved are each a mount of their own "
           "inside, the person's, 0700; cache, tmp and reserved are subvolumes (inode 256), reserved with the no-copy-on-write mark and named in ROUGE_RESERVED_DIR; a sub-sandbox of --sandbox has no such variable (F5); /var/tmp is tmp; a second start finds "
           "what the first left, cache included, and neither app sees the other's folder. A snapshot of apps holds the "
           "record, the data, the configuration and the state, and none of the files in cache, tmp and reserved; a start with the "
           "snapshot in place of apps repairs its placeholders. Plain folders become subvolumes at the next start, and a plain reserved is said to be made anew. "
           "--persist keeps its folders in data, and --persist=. does not show the record. An app its maker renamed "
           "finds its data and cache under the new name, and the old path leads there. tmp keeps young files at the "
           "daily cleaning (whose timer is active), loses them once past the age (the line's own, with a second for "
           "30 days), and is empty after a sign-out and sign-in, hidden files included, while cache and data are kept",
           all(f12.values()), ", ".join(f"{k} {v}" for k, v in f12.items()) + "\n" + json.dumps(fo, indent=1)[:9000])

    # F15: the desktop's portal service (T341).
    po = r.get("portal", {})
    f15 = judge_portal(po, r.get("portal_folder", {}).get("after"))
    def ms(run):
        return ((po.get(run) or {}).get("settings") or {}).get("ms")
    record("F15", "A sandboxed app reads the desktop's appearance through the portal, and waits for nothing",
           "the service starts and stops with graphical-session.target. Asked before that target is up and before the manager "
           "knows the desktop's name, and again while the compositor is down, the front end answers, and the same process "
           "then serves the session with every portal, by name and version, that one started in it offers. Under the TEST image's ceiling, an app reads light or dark, the accent and the fonts' names through the "
           "settings portal, and has the font files; the name it is told for the interface font and the one for code each lead to our own "
           "file inside the sandbox; with the person's file replaced, it is told within a second. "
           "A file that is broken, of 1 MB, a link or a pipe leaves what was understood while the service runs and gives "
           "the defaults at its start, a missing one the defaults, each answered within a second by the same process. "
           "The front end runs under a memory limit of 512 MB with no swap; with it ended, the next question starts another "
           "and is answered. With the service stopped, killed, or killed six times within ten seconds, the next question starts it again; with it masked an app gets an answer "
           "without its values or an error, also when the front end itself has to start, within 5 s. The file dialog, "
           "which nobody answers yet, is refused within a second. The app cannot reach the service's own name, also "
           "when it asks for it, while the person's program can. ~/config/desktop is there at sign-in, the person's, "
           "0700, and is made again at the next sign-in. Recorded: the front end's start with the service and with it "
           "masked, and a question while the service is frozen",
           all(f15.values()), ", ".join(f"{k} {v}" for k, v in f15.items())
           + f"\nms, first question of an app: front end to start, service there {ms('front_start')}; service masked "
           f"{ms('masked_front_start')}; front end running, service masked {ms('masked')}; service frozen {ms('frozen')}; "
           f"a change told after {[s[0] for s in (po.get('change') or {}).get('signals') or []]} s; "
           f"the told fonts' names lead to {font_names(po)}\n"
           + json.dumps(po, indent=1)[:14000])

    # F13: what an app would get, before it is installed (patch 0006).
    lo = r.get("would_get", {})
    f13 = judge_would_get(lo)
    record("F13", "What an app would get here is known before it is installed, with what is refused",
           "for eleven apps that are not installed, flatpak remote-info --show-permissions and --show-refused print, byte "
           "for byte, what flatpak info prints once they are: under the TEST image's ceiling, a strict one, the strict one "
           "with a grant, and with the person's override. What is refused is what the metadata asks for less what is given. "
           "An unknown app, an unknown source, a source that is down and a source not read yet (--cached) are each an "
           "error that names it, with nothing on standard output; an app that is installed is answered. Nothing in the "
           "account is written but the cache. The examples in os/tests/flatpak-would-get are what is printed",
           all(v is True for v in f13.values()), ", ".join(f"{k}: {v}" for k, v in f13.items())
           + f"; {lo.get('before_ms_each')} ms a question before, {lo.get('after_ms_each')} ms after\n" + json.dumps(lo, indent=1)[:9000])

    # F16: what the next session runs (T255).
    se = r.get("session_places", {})
    f16 = judge_session_places(se)
    record("F16", "A sandboxed app that asks for every file cannot change what the next session runs",
           "one script writes a file in each place that a person's session is built from: a unit and a drop-in of "
           "pipewire.service in the runtime folder, an autostart entry, a D-Bus service file in the person's data "
           "folder and in Flatpak's exports, a PipeWire configuration, and a unit, a drop-in and an environment.d file "
           "in config/xdg/config; and one in ~/user. Run by the person, every write succeeds, and the service manager "
           "and the bus know the unit, the drop-in, the autostart entry and the export's service file once they have "
           "looked again, and the bus does not know the data folder's (which of the others they know is recorded). "
           "~/.config, the one folder of the person's where environment.d files are read, cannot be made. Run by an app "
           "that asks for home, host, xdg-config, xdg-data, xdg-cache, ~/config, ~/apps and xdg-run/systemd, in its "
           "manifest, by the person's override or on the command line, every write but the one in ~/user fails and "
           "leaves no file",
           all(f16.values()), ", ".join(f"{k}: {v}" for k, v in f16.items()) + f"; read by the session: {se.get('read')}\n"
           + json.dumps(se, indent=1)[:9000])

    # F11: an app without a scope of its own does not start (patch 0004).
    sc = r.get("scope", {})

    def in_scope(key, app, extra=""):
        s = sc.get(key) or {}
        return (s.get("rc") == 0 and "started" in s.get("out", "") and extra in s["out"]
                and re.search(rf"^cgroup=0::\S*/app-flatpak-{re.escape(app)}-\d+\.scope$", s["out"], re.M) is not None)

    def no_start(key, app, why):
        s = sc.get(key) or {}
        out = s.get("out", "")
        return (s.get("rc") not in (0, None) and "started\n" not in out + "\n" and why in out
                and f"{app} is not started, because it got no scope of its own" in out)
    app, runtime = "org.rouge.Test", "org.rouge.Test.Platform"
    starts = {"normal": in_scope("normal", app), "runtime": in_scope("runtime", runtime),
              "granted": in_scope("granted", app, "granted=yes")}
    stops = {"hidden": no_start("hidden", app, "No systemd user session available"),
             "hidden_runtime": no_start("hidden_runtime", runtime, "No systemd user session available"),
             "job_fails": no_start("job_fails", app, "asked for app-flatpak-"),
             "long": (sc.get("long_install") or [1])[0] == 0 and no_start("long", f"{app}.Ceil.Long" + "-" * 60, "")}
    portal = {k: v.get("seen") == v.get("asked") and v.get("outside") == [] for k, v in (sc.get("portal") or {}).items()}
    scope_ok = (all(starts.values()) and all(stops.values()) and len(portal) == 4 and all(portal.values())
                and (sc.get("limit_off") or [1, ""])[1] == "max")
    record("F11", "An app that gets no scope of its own does not start",
           "with the user's service manager's private socket hidden, an app and a runtime started by itself do not "
           "start, and the line says why; nor does an app whose scope's job fails after the manager has answered (no "
           "more control groups allowed below it: seen by the process's own control group), nor an app whose id is so "
           "long that no unit can have its scope's name. In a scope named after "
           "them, read from the control group: a normal start, a runtime by itself, a start with a grant file, and "
           "sub-sandboxes asked of the Flatpak portal with flags 1, 4 and 12, and twenty of them at once",
           scope_ok, f"start {starts}; do not start {stops}; portal {portal}\n" + json.dumps(sc, indent=1)[:9000])

    # F6: the account service's repair of config/flatpak.
    rp = r.get("repair", {})
    usv = "u3 700 256 directory"
    def note(k):
        return (rp.get(k) or {}).get("session") or ""
    def ok_in(k):
        return (rp.get(k) or {}).get("ok") is True
    left_root = "owned by uid 0; left as it is"
    repair_ok = (rp.get("start", "").startswith(usv)
                 and rp.get("root_dir_planted", "").startswith("root 755") and ok_in("root_dir")
                 and left_root in note("root_dir") and rp.get("root_dir_after", "").startswith("root 755")
                 and rp.get("root_subvolume_planted", "").startswith("root 755 256") and ok_in("root_subvolume")
                 and left_root in note("root_subvolume") and rp.get("root_subvolume_after", "").startswith("root 755 256")
                 and ok_in("user_dir") and "plain directory" in note("user_dir")
                 and rp.get("user_dir_after", "").startswith("u3 ") and " 256 " not in rp.get("user_dir_after", "")
                 and ok_in("link") and "symbolic link" in note("link")
                 and "symbolic link" in rp.get("link_after", "") and "/run/fg-target" in rp.get("link_after", "")
                 and rp.get("target_after", "").split() == ["root", "755", "0"]
                 and ok_in("restore") and "config/flatpak made" in note("restore") and rp.get("restore_after", "").startswith(usv)
                 and "swapped" in rp.get("placeholder_swap", "") and " 2 directory" in rp.get("placeholder_planted", "") and rp.get("placeholder_entries", "").strip() == "0"
                 and ok_in("placeholder") and "config/flatpak repaired" in note("placeholder")
                 and "config/cache repaired" in note("placeholder")
                 and rp.get("placeholder_after", "").startswith(usv)
                 and rp.get("cache_after", "").startswith(usv))
    record("F6", "The account service makes config/flatpak as the user, replaces a snapshot's placeholder, and leaves anything else",
           "config/flatpak is the user's subvolume, 0700, from the start; an empty directory of root's put in its "
           "place, and an empty subvolume of root's, are left as they are and reported at the next sign-in (root "
           "never removes anything by name in the folder); a plain directory of the user's is left and reported; "
           "a symbolic link to a directory outside is left and reported, and its target is untouched (root's, 755, "
           "empty); with the link removed, the next sign-in makes it again; after a snapshot of config is put in "
           "its place, the empty placeholders (inode 2) of both subvolumes are removed as the user and made again "
           "as the user's subvolumes, 0700, which the sign-in reports; every sign-in succeeds",
           repair_ok, f"repair {repair_ok}\n" + json.dumps(rp, indent=1)[:5000])

    # F7: the remotes the image adds.
    rs = r.get("remotes", {})
    def has(text, name):
        return re.search(rf"^{re.escape(name)}\b", text or "", re.M) is not None
    before = (rs.get("before") or [1, ""])[1]
    tm = rs.get("times") or []
    not_held = len(tm) == 2 and all(x.isdigit() for x in tm) and 0 < int(tm[0]) < int(tm[1])
    remotes_ok = ((rs.get("modify") or [1])[0] == 0 and "disabled" in before and "fg-filter" in before
                  and (rs.get("after") or [1, ""])[1] == before and "success" in (rs.get("rerun") or [1, ""])[1]
                  and "rc=1" in (rs.get("script") or [1, ""])[1] and has((rs.get("added") or [1, ""])[1], "b-good")
                  and not has((rs.get("added") or [1, ""])[1], "a-bad")
                  and has((rs.get("restored") or [1, ""])[1], "flathub") and not has((rs.get("restored") or [1, ""])[1], "b-good")
                  and "disabled" not in (rs.get("restored") or [1, ""])[1]
                  and (rs.get("unit") or "").split()[:1] == ["exec"] and not_held)
    record("F7", "The image's remotes are added once; a remote the user has is left alone; one bad file stops nothing",
           "with flathub disabled and given a filter by the user, starting rouge-flatpak-remotes again succeeds and "
           "changes neither (remote-add --if-not-exists would reset the filter); from a directory with an unreadable "
           "file and a good one, the good remote is added and the script exits non-zero; the unit is Type=exec and "
           "the session's default.target is reached before its first run ends (it waits on the network offline)",
           remotes_ok, f"remotes {remotes_ok}\n" + json.dumps(rs, indent=1)[:4000])

    # F14: the App Store's service (T807), as the second user, who has none
    # of the repository's apps.
    b.push(APPSG, "/run/ag/apps-service-guest.py")
    # The desktop's reader and, for the Store's own reading (T1869), its listings.ts.
    reader = ts_with_imports(os.path.join(HERE, "..", "..", "kit", "packages", "system", "src"), "appsService.ts", "serviceCall.ts")
    for path in reader + ts_with_imports(os.path.join(HERE, "..", "..", "apps", "app-store", "src"), "listings.ts"):
        b.push(path, f"/run/ag/{os.path.basename(path)}")
    b.push(os.path.join(HERE, "store-sources.mjs"), "/run/ag/store-sources.mjs")
    b.push(APPS_JOBS, "/run/ag/jobs.py")
    for folder, name in (("flatpak-would-get", "would-get.json"), ("apps-service-answers", "answers.json")):
        examples = {}
        for path in glob.glob(os.path.join(HERE, folder, "*.json")):
            with open(path) as f:
                examples[os.path.basename(path).removesuffix(".json")] = json.load(f)
        b.push(None, f"/run/ag/{name}", json.dumps(examples).encode())
    # Ended a little before the machine's own limit, it still says what it found
    # and where it was; if it cannot, each check is in what it wrote until then.
    rc, out = b.run("timeout -s INT -k 30 840 python3 /run/ag/apps-service-guest.py u2 2>/run/ag/apps.err", timeout=900)
    try:
        s = last_json(out)
    except ValueError:
        _, err = b.run("cat /run/ag/apps.err", timeout=60)
        known = [json.loads(line) for line in err.splitlines() if line.startswith('{"check"')]
        s = {"checks": {k["check"]: k["ok"] for k in known}, "evidence": f"it said no more after: {known[-1:]}\n" + out[-3000:] + "\n" + err[-6000:]}
    languages = {k: s["checks"].pop(k) for k in list(s["checks"]) if k.startswith("F28: ")}
    record("F28", "The languages and the formats that the person takes for their account are fetched for their apps at once",
           "in a session in English, with the day's round made, the person's own program changes the account's language to German: "
           "within 60 seconds the German files of an app and of its runtime are there, beside the English ones, with no call to the apps' service; so are "
           "the French and Italian ones once they read French too and have Italian formats, and an app installed after that has all of them; with "
           "the computer's language again, nothing is left of it in Flatpak's settings and nothing is fetched (os/docs/apps-service.md, T2089, T172)",
           len(languages) == 4 and all(languages.values()),
           f"{languages}\n" + "\n".join(e for e in s["evidence"].split("\n--- ") if "F28: " in e.split("\n")[0]))
    bad = [k for k, v in s["checks"].items() if not v]
    record("F14", "The App Store's service tells a person's own programs about apps, and nobody else",
           f"each of {APPS_CHECKS} checks held: the socket is the person's alone, starts the service, and is left out of a "
           "manager with no person's folder; the service runs hardened, sees Flatpak's folder and the list of open apps and nothing else of the person's, "
           "and has the image's language; its caller is a person as on a real computer, an administrator with a session at the seat: for them Flatpak makes its folder for "
           "the whole computer by itself, and that is where T1142's fault showed; with /var/lib/flatpak as a start leaves it the first List answers and "
           "makes nothing there, and that folder missing or with an app in it changes no answer; "
           "the image's own apps are said to be the image's, and the desktop's reader lists them so too; when they cannot be read, the account's are listed without them, and what depends on them is "
           "said to be not known (T1142, T1158); List, "
           "Look, Access, About and Refresh with its steps answer for a small signed source made in the machine; an unknown "
           "app, an unknown source, a source that does not answer and no network are each their own error, within "
           "the time promised; what it says an app gets and is refused is what flatpak remote-info and flatpak info print, under the "
           "image's own ceiling and a strict one, before the install and after it, with a grant too, and the examples of "
           "os/tests/flatpak-would-get word for word, and those of os/tests/apps-service-answers by the names and types of their fields; an app that asks for too much, and a computer whose rules cannot be read, are "
           "each told as such; the App Store's own controller, bundled from the pinned commit (kit/play.bst, T1349), installs one app, "
           "updates it to a second build and removes it, as the person; the unit that reads the rules is hardened, cannot open the person's other files and refuses who the "
           "service refuses, and the same program shut in like the service cannot read them; killed in a refresh, it leaves no process and the old catalogue whole; killed six times in a row, both units answer the next call; root, an app's scope with no sandbox, a sandbox with no scope and a real app given "
           "the socket's folder are refused, each with its line in the journal; an app sees neither the sockets nor which apps are "
           "installed, and the same look outside a sandbox finds each; an app and its runtime are installed within 15 seconds while another source is silent, by its name and by its "
           "address, and a job that needs that other source says so and can be cancelled (T1309); a language that is added comes for an app and for its runtime with no new build, "
           "and the next round does nothing (T1250); a first install writes the app's settings from a list laid over the image's, as the person, where the app reads them, in a folder with the subfolders and the reserved subvolume of any other app's, and an update, a removal and a new install leave them as the person has them (T2083) (os/docs/apps-service.md, T807)",
           not bad and len(s["checks"]) == APPS_CHECKS, f"{len(s['checks'])} checks; failed: {bad}\n{s['evidence']}")
    f23_secrets(b)
    b.crashscan("0")
    b.poweroff()


def part_f4():
    """F4: a real install of one small app from Flathub into the user's
    folder, with the network (spec 03 section 11). Reported in every run but
    judged only when the network and Flathub worked: a failure whose cause
    is the network or Flathub is UNJUDGED, which does not fail the run, so
    that drift shows without red runs. The cause is told apart in this
    order: a probe before the install (the name of Flathub's download host,
    then one HTTPS fetch with the system's certificates: a name or
    connection failure is the network, an HTTP 5xx or 429 is Flathub, a
    refused certificate is ours); if the install then fails, the same probe
    again, and the install's error read for libcurl's and Flatpak's
    transfer errors (NET_WORDS in flatpak-guest.py). Anything else, and
    everything after a successful install (the run, where the bytes went,
    the second user), is judged."""
    b = Box("F4")
    b.state["size"] = "4G"
    b.boot()
    b.push(FG, "/run/ag/fg.py")
    b.ag("setup", "u1", "u2")
    for u in ("u1", "u2"):
        b.ag("prep", u, "in")
    rc, out = b.run("python3 /run/ag/fg.py f4 u1 u2 2>/run/ag/fg.err", timeout=3000)
    try:
        f = last_json(out).get("f4", {})
    except ValueError:
        _, err = b.run("tail -c 3000 /run/ag/fg.err", timeout=60)
        record("F4", "Flathub install (harness error)", "-", "error", out[-3000:] + "\n" + err)
        b.poweroff()
        return
    h = "/home/u1"
    title = "A real app from Flathub installs into the user's folder and runs; nothing outside it; another user sees nothing"
    crit = (f"with the network: {f.get('app')} (no related refs) installs from the image's flathub remote into "
            "config/flatpak and `--version` runs; every path written since the marker is inside the user's folder, "
            "nothing outside it (as F2); the second user lists nothing and cannot read the installation. UNJUDGED, "
            "not failed, when the network or Flathub is the cause (see part_f4)")
    ev = json.dumps(f, indent=1)[:8000]
    pr, pa = f.get("probe") or {}, f.get("probe_after") or {}
    if "harness_error" in f:
        result = "error"
    elif pr.get("cause") in ("network", "flathub"):
        result = "unjudged"
        ev = f"cause: {pr['cause']} before the install ({pr.get('detail')})\n" + ev
    elif pr.get("cause") == "ours":
        result = False
    elif (f.get("install") or [1])[0] != 0:
        if pa.get("cause") in ("network", "flathub") or f.get("net_words"):
            result = "unjudged"
            ev = f"cause: {pa.get('cause') or 'network'} during the install ({pa.get('detail')}; {f.get('net_words')})\n" + ev
        else:
            result = False
    else:
        lk = f.get("leaks") or {}
        o = f.get("other") or {}
        result = (f.get("run", [1])[0] == 0 and f.get("app", "x") in (f.get("list") or [1, ""])[1]
                  and f.get("root_after") == ["apps", "config", "user"]
                  and lk.get("paths") == [] and lk.get("inside_count", 0) > 0 and lk.get("inside_outside_home") == []
                  and f.get("app") not in (o.get("list") or [0, f.get("app")])[1] and (o.get("info") or [0])[0] != 0
                  and (o.get("read_folder") or [0])[0] != 0)
    record("F4", title, crit, result, ev)
    b.crashscan("0")
    b.poweroff()


ASK_KINDS = ["None", "SessionBus", "FlatpakTalk", "SystemBus", "Devices", "X11", "SshAuth", "GpgAgent", "PipeWire"]


def ask_table(ak):
    """F8's table: one row per kind, from what the probe printed inside
    and what host processes it started wrote into ~/user."""
    rows = ["| Asked for | Got inside | Markers directly | Host process (how) | Devices readable / writable |",
            "| --- | --- | --- | --- | --- |"]
    kinds = ak.get("kinds") or {}
    ok = bool(kinds) and all(k in kinds and "direct=" in (kinds[k].get("inside") or "") for k in ASK_KINDS)
    for k in ASK_KINDS:
        v = kinds.get(k) or {}
        ins = kv_lines(v.get("inside") or "")
        got = "; ".join(f"{n}: {ins[n][0]}" for n in ("session_bus", "system_bus", "display", "ssh_auth", "gpg_agent",
                                                       "pipewire") if n in ins)
        direct = ", ".join(x.split()[0] for x in ins.get("direct", [])) or "?"
        host = []
        for how, f in (v.get("host_files") or {}).items():
            host.append(f"{how}: read {'both markers' if 'ask-marker-1' in f and 'ask-marker-2' in f else f[:60]!r}")
        calls = "; ".join(f"{n}={ins[n][0][:70]}" for n in ("user_systemd", "host_command", "system_systemd") if n in ins)
        rows.append(f"| {k} | {got} | {direct} | {'; '.join(host) or 'none'} [{calls}] | "
                    f"{ins.get('dev_readable', ['?'])[0]} / {ins.get('dev_writable', ['?'])[0]} |")
    return rows, ok


def granted_filesystems(perms):
    """The filesystem entries an app is granted, from flatpak info
    --show-permissions (those that are not negated)."""
    m = re.search(r"^filesystems=(.*)$", perms or "", re.M)
    return sorted(e for e in (m.group(1).split(";") if m else []) if e and not e.startswith("!"))


def kv_lines(text):
    out = {}
    for line in text.splitlines():
        k, sep, v = line.partition("=")
        if sep:
            out.setdefault(k.strip(), []).append(v.strip())
    return out


TRG = os.path.join(HERE, "trash-guest.py")
TR_TITLES = {
    "TR1": ("A folder of the first layout opens as before", "~/user is the volume, the person's, 0700; no mount but the "
            "folder's four; a second sign-in changes nothing; closed at sign-out"),
    "TR2": ("A folder of the second layout opens with its Trash", "~/user is `files`; the whole volume is at "
            "/home/.volume/<uid>, root's, 0750, which another person cannot enter and a unit with ProtectHome= does not see; one rename without replacing moves a "
            "file to the Trash and back; kept through a killed service and a repair; closed at sign-out with a program in "
            "the Trash, at an orderly restart and by a wipe"),
    "TR3": ("A folder of the second layout that is not whole", "a missing Trash is made again, with a line in the journal; a "
            "mark this version does not know, and a missing `files`, refuse in words and leave nothing open"),
    "F21": ("A sandboxed app sees no Trash", "with ~/user and every grant the ceiling gives, nothing of the Trash is in its "
            "view, and a folder it holds open while the folder is moved to the Trash leads nowhere"),
}


def part_tr():
    """TR1 to TR3 and F21 (task T783): the two layouts of the `user` volume,
    in one machine; os/tests/trash-guest.py does the checks."""
    b = Box("TR")
    b.netdev = ",restrict=on"
    b.boot()
    b.run("mkdir -p /run/tr && chmod 755 /run/tr", check=True)
    b.push(TRG, "/run/tr/trash-guest.py")
    b.push(FG, "/run/tr/fg.py")
    b.push(FG_REPO, "/run/tr/flatpak-repo.sh")
    b.run("chmod 644 /run/tr/*", check=True)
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
    b.poweroff()


# --- the parts --------------------------------------------------------------
# The one table of the parts (task T1498). A part is one row: its function,
# the job of the short test that runs it, the job of the full test (run by
# hand), and what the verdict wants from it, a line in stress-results.txt for
# each name in `stress`, or else a result for each test ID in `ids`.
# accounts.yml asks this file for its matrix (`jobs`), each job's arguments
# (`args`) and the verdict's wanted list (`wanted`); `check` fails a part
# without a row (lint). A job runs its parts in the table's order.

def part_nv():
    """A probe (T2270): 41 starts of one machine and nothing else, its
    firmware's variable store counted after each."""
    b = Box("NV")
    lines, tables = [], []
    for i in range(1, 42):
        t0 = time.time()
        b.boot(prepare=False)
        seconds = b.boot_seconds[-1]
        b.poweroff()
        entries, used, size = efivar_store.read(b.vars)
        dead = sum(1 for e in entries if e[2] != "live")
        lines.append(f"start {i}: {seconds} s to the login, {time.time() - t0:.0f} s in all; "
                     f"store {used} of {size} bytes, {len(entries)} entries, {dead} not live")
        print(lines[-1], flush=True)
        if i in (1, 2, 5, 38, 39, 40, 41):
            shutil.copyfile(b.vars, os.path.join(A.out, f"vars-after-{i}.fd"))
            tables.append(f"== after start {i}\n{efivar_store.table(b.vars)}")
            print(tables[-1], flush=True)
    record("NV", "The firmware's variable store over 41 starts", "recorded", True, "\n".join(lines + tables))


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
    # The Flatpak tests (640 s).
    Part("FP", part_fp, "short-1", "O", ids=numbered("F", 20, (4, 17, 18)) + ("F22", "F23", "F24", "F25", "F26", "F27", "F28", "SPC7")),
    # Part P's power cuts (790 s).
    stressed("P-power", functools.partial(part_p, "power"), "short-2"),
    # Part P's kills (310 s), Part A (190 s), and the question at an app's first
    # start (not measured on a runner yet).
    stressed("P-kill", functools.partial(part_p, "kill"), "short-3"),
    Part("RP", part_rp, "short-3", "O2", ids=numbered("RP", 8)),
    stressed("A", part_a, "short-3"),
    # 400 s and 160 s.
    stressed("B-power", functools.partial(part_b, "power"), "short-4"),
    stressed("B-frontend", functools.partial(part_b, "frontend"), "short-4"),
    # 350 to 500 s.
    stressed("CDE", part_cde, "short-5", lines=("C", "D", "E")),
    # What a person's own programs ask of the accounts (110 s).
    Part("AC", part_ac, "short-5", "O2", ids=numbered("AC", 13)),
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
    Part("TR", part_tr, "short-8", "O2", ids=numbered("TR", 3) + ("F21",)),
    Part("SV", part_sv, "short-8", "O2", ids=numbered("SV", 14)),
    # Part F (350 s), the account service restarted during requests (150 s),
    # and what each person said an app may do.
    stressed("F", part_f, "short-9"),
    stressed("B-restart", functools.partial(part_b, "restart"), "short-9", "B-restart"),
    Part("AN", part_an, "short-9", "O2", ids=numbered("AN", 9)),
    # The full test runs Part C in a job apart from D and E.
    stressed("CDE-C", functools.partial(part_cde, only=("C",)), full="CDE-C", lines=("C",)),
    stressed("CDE-DE", functools.partial(part_cde, only=("D", "E")), full="CDE-DE", lines=("D", "E")),
    Part("NV", part_nv, full="NV", ids=("NV",)),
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
              "P-kill-1", "P-kill-2", "P-kill-3", "P-kill-4", "NV")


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
    global A, COUNTS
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
    A = ap.parse_args()
    person_times.install(vmtest)
    COUNTS = SHORT if A.short else FULL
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
