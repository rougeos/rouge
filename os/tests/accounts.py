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

Parts: O (the ordinary path), FP (Flatpak: F1 to F3 and F5 to F7, os/tests/flatpak-guest.py),
W (rouge-who: W1 to W20, os/tests/who-guest.py, spec 32), A, B-power, B-restart, B-frontend, CDE, F,
P-power (P-power-1, -2, -3 in the full run: one job each), P-kill (P-kill-1
and -2 in the full run, half the count each).
B-restart is what B-homed was with homed: the account service restarted
during a request, as homed was (spec 26 section 12).
--short runs the per-build version of spec 04 section 14.1: 50 rounds and
20 interruptions (7, 7 and 6 of the three kinds), and Parts C to F and P
scaled down in the same proportion; the results say which counts were run.

Inside the guest, os/tests/accounts-guest.py does the work through the
account service's client. Results: OUTDIR/results.json and results.md
(one record per test or part), OUTDIR/stress-results.txt (one line per part
with its counts and verdict), serial logs and the guest's journal as
forwarded to its second console (journal-<part>.log). Exits non-zero if any
result is not a pass.
"""
import argparse
import base64
import json
import os
import random
import re
import shutil
import subprocess
import sys
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
import vmtest  # noqa: E402

A = None
RESULTS = []
STRESS = []
GUEST = os.path.join(HERE, "accounts-guest.py")

# Full counts, spec 04 section 14.1. --short: the per-build version.
# Part P (spec 26 section 12): password changes interrupted, half at each
# step boundary of spec 26 section 6.1 in turn, half at random moments.
# Full: 100 power cuts in each of three jobs, 350 kills of the service.
FULL = {"A": 1000, "B": 100, "C": 1, "C_meta": 25, "D": 200, "E": 100, "F": 100, "F_power": 10, "P_power": 100, "P_kill": 350}
SHORT = {"A": 50, "B": 7, "C": 1, "C_meta": 3, "D": 14, "E": 7, "F": 7, "F_power": 2, "P_power": 14, "P_kill": 14}
B_SHORT_SPLIT = {"power": 7, "restart": 7, "frontend": 6}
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


class Box:
    """One test machine: a disk overlay, a TPM and a variable store that
    persist across its boots."""

    def __init__(self, name, tpm=None):
        self.name = name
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
        self.boot_seconds = []
        self.state = {"size": A.size, "users": {}, "pace": {}, "events": []}
        self.guest_fresh = False
        self.crash_hits = []
        self.homed_ran = []
        self.netdev = ""

    def vm(self, tpm=None):
        return vmtest.VM(self.disk, self.serial, arch=A.arch, vars_file=self.vars, code=A.code,
                         secure_boot=A.secure, tpm_dir=tpm or self.tpm, memory=A.memory, accel=A.accel,
                         console_log=self.journal, netdev_opts=self.netdev)

    def boot(self, tpm=None, prepare=True):
        self.v = self.vm(tpm)
        self.v.start()
        self.boot_seconds.append(round(self.v.login(A.boot_timeout), 1))
        self.boots += 1
        self.guest_fresh = False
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
        b = base64.b64encode(raw).decode()
        self.run(f": > {dst}.b64", check=True)
        for i in range(0, len(b), 3500):
            self.run(f"printf '%s' '{b[i:i + 3500]}' >> {dst}.b64", check=True)
        self.run(f"base64 -d {dst}.b64 > {dst} && rm {dst}.b64", check=True)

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

    def poweroff(self):
        if self.v:
            self.v.poweroff()
            self.v = None

    def power_cut(self):
        if self.v:
            self.v.power_cut()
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
LARGE_BOUNDS = {"space": 3.0, "signin": 10.0, "signout": 10.0, "rebalance": 3.0, "leak_mib": 64, "closed_mib": 2048}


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
        if (r.get("space_after_signin") or {}).get("machine_level") != "ok" or r.get("rebalances"):
            return False
        if not (num(so, "seconds") < LARGE_BOUNDS["signout"] and num(so, "rebalance_seconds") < LARGE_BOUNDS["rebalance"]):
            return False
        # What the closed folder holds: what it used, plus a margin (spec 26
        # section 10, "What a closed folder holds"); not an eighth of the disk.
        if not (isinstance(r.get("used_before_signout"), int) and isinstance(r.get("image_allocated"), int)
                and r["image_allocated"] <= r["used_before_signout"] + (LARGE_BOUNDS["closed_mib"] << 20)):
            return False
    beyond = [r["partition_used"] - r["image_allocated"] for r in rounds]
    return beyond[1] - beyond[0] < LARGE_BOUNDS["leak_mib"] << 20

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
          and "LUKS2" in out and "600 root" in out and "io.rouge.Accounts" in out
          and re.search(r"^area: accounts shared *$", out, re.M) is not None)
    size_ok = re.search(r"^134217728 ", out, re.M) is not None
    record("O1", "The machine area: created at first boot, opened through the TPM, holds shared/ and accounts/",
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
                    "cryptsetup luksDump $d/u1.home | grep -E '^Version|^Label|^Subsystem|^  [0-9]+: (luks2|rouge-account)|PBKDF|Cipher:|Memory|Threads' ; "
                    "rouge-accounts list")
    users_ok = re.search(r"^u1:[^:]*:\d+:\d+:[^:]*:/home/u1:", out, re.M) and \
        re.search(r"^u2:[^:]*:\d+:\d+:[^:]*:/home/u2:", out, re.M)
    groups = [l for l in out.splitlines() if re.fullmatch(r"[\w ]+", l.strip() or "-")]
    wheel_ok = any("wheel" in l.split() and l.split()[0] == "u1" for l in groups) and not any(
        "wheel" in l.split() and l.split()[0] == "u2" for l in groups)
    sh_line = next((l for l in out.splitlines() if l.startswith("u1:") and l.count(":") >= 8), None)
    shadow_ok = "u1: no shadow entry" in out or (sh_line is not None and sh_line.split(":")[1][:1] in ("!", "*"))
    record("O2", "Create two users through the service; the system knows them through userdb",
           "each folder is a LUKS2 image with btrfs inside; its root holds exactly apps, config and user "
           "(spec 04 section 1.1, D25); getent and id know both users from the service (userdb), u1 in wheel "
           "(administrator) and u2 not; no usable password hash in the shadow database (locked or absent)",
           ok and bool(users_ok) and wheel_ok and shadow_ok,
           json.dumps(res, indent=1) + f"\nusers {bool(users_ok)} wheel {wheel_ok} shadow {shadow_ok}\n" + out)

    b.ag("prep", "u1", "in")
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
    ok = p.get("ok") and '"ok":true' in a_on and '"ok":true' in a_off and "last administrator" in a_last
    record("O4", "Change a password (without the recovery key); mark an account administrator and back",
           "passwd succeeds with the current password only; admin on and off succeed; demoting the last "
           "administrator is refused (D131)",
           ok, json.dumps(p)[:800] + "\n" + a_on + "\n" + a_off + "\n" + a_last)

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
    b.ag("prep", "u1", "out")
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
    ok = (sp.get("rule_gap") == 0 and du.get("allocated_signed_in", 0) >= sp.get("fs_size", 1 << 62)
          and du.get("grew_mib", 1 << 30) <= 16 and du.get("given_back_mib", 0) >= 200
          and shrink.get("to", 1 << 62) < shrink.get("from", 0))
    record("O12", "Disk use (D155): a folder's file system is set aside while open and given back at sign-out",
           "signed in, every byte of the folder's file system is allocated in its image (rule_gap 0); writing "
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
    ok = ((sf.get("a_signout") or {}).get("ok") is False and sf.get("a_open") is True and a_sp.get("rule_gap") == 0
          and (sf.get("b_signout") or {}).get("ok") is False and sf.get("b_open") is True and sf.get("b_space_before") is None
          and b_in.get("ok") is True and b_in.get("already") is True and b_in.get("adopted_bytes") == 0
          and b_sp.get("rule_gap") == 0
          and (sf.get("final_signout") or {}).get("ok") is True and sf.get("final_open") is False)
    record("O28", "A failed sign-out does not leave the folder open with holes and unwatched (D155, review 2)",
           "when the close fails after the shrink, the folder stays open, watched, with every block of its "
           "file system allocated (rule_gap 0); when the re-adoption fails too, the folder has no holes to "
           "allocate (no trim since review 5), so the next sign-in finds it open with nothing left to "
           "allocate (adopted_bytes 0) and watches it (rule_gap 0); the sign-out after that succeeds",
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
           f"the machine not below its reserve right after it; no rebalance in the next 12 s (nothing changed); "
           f"the sign-out under {LARGE_BOUNDS['signout']} s, the rebalance after it under {LARGE_BOUNDS['rebalance']} s; "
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


def part_a():
    n = COUNTS["A"]
    b = new_box("A")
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
    finish(b, "A", counts, extra_fail=res["rounds"] != n, note=note)


def part_c_ended(cr):
    """Part C's D155 cases reached their ends (spec 31 section 5): every
    large write into a full partition stopped at write() with ENOSPC, with
    fsync and syncfs succeeding; every sign-out said `closed`; every file
    accepted was there at the next sign-in; the second user got back what
    the first gave; the metadata rounds all ran; no kernel error. (Each
    failure is also an event of its own; this catches a case that did not
    run at all.)"""
    p, two, snap, meta = (cr.get(k) or {} for k in ("partition", "two", "snapshot", "meta"))
    clean = lambda w: isinstance(w, dict) and w.get("stopped_by") == "ENOSPC" and w.get("fsync") == 0 and w.get("syncfs") == 0
    return (clean(p.get("write")) and p.get("kept") is True and (p.get("signout") or {}).get("outcome") == "closed"
            and clean((two.get("write") or {}).get("c1")) and clean((two.get("write") or {}).get("c2"))
            and all(two.get(k) is True for k in ("kept_c1_c-two", "kept_c2_c-two", "kept_c2_c-two-more", "kept_c2_c-two-last"))
            and clean(snap.get("write")) and snap.get("kept") is True and snap.get("kept_in_snapshot") is True
            and meta.get("rounds") == COUNTS["C_meta"] and meta.get("failed_rounds") == 0
            and not any(x.get("kernel") for x in (p, two, snap)))


def part_cde():
    b = new_box("CDE")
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
    b.poweroff()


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


def part_b(kind):
    n = B_SHORT_SPLIT[kind] if A.short else COUNTS["B"]
    b = new_box(f"B-{kind}")
    cal = b.ag("calibrate", timeout=900)["result"]
    dur = {k: sorted(v)[len(v) // 2] for k, v in cal.items()}
    users = sorted(b.state["users"])
    pcal = {}
    landed = {"passwd": 0, "signin": 0, "update": 0, "signout": 0}
    tried = dict(landed)
    inflight = {"completed": 0, "failed": 0}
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
            offset = os.path.getsize(b.journal) if os.path.exists(b.journal) else 0
            b.ag(*args, "power", f"{after:.4f}", background=True)
            seen = watch_console(b, offset, f"OP CUT {opid} ", dur.get(op, 1.0) + 120)
            b.power_cut()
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
                else:
                    inflight["failed"] += 1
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
            print(f"-- B-{kind}: {attempts} attempts, landed {landed}, /home free {sp.get('free', 0) >> 20} MiB", flush=True)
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
    need_passwd = -(-n // 3)
    note = f"calibrated durations (s): {json.dumps(cal)}\npower-cut timing: {json.dumps(pcal)}\ntried: {json.dumps(tried)}"
    note += "\n/home free (MiB) at start and every 10 attempts: " + ", ".join(
        f"{a}:{sp.get('free', 0) >> 20}" for a, sp in spaces)
    note += "\nspace at the end: " + json.dumps(spaces[-1][1])[:3000]
    if kind == "restart":
        failed = [e for e in b.state["events"] if e.get("kind") == "restart-request-failed"]
        note += f"\nin-flight requests during a restart: {inflight['completed']} completed, {inflight['failed']} failed"
        note += "".join(f"\n  failed: {json.dumps(e)[:400]}" for e in failed)
    finish(b, f"B-{kind}", counts, extra_fail=total < n or landed["passwd"] < need_passwd or rk_opens != rk_total, note=note)


def part_f():
    n, n_power = COUNTS["F"], COUNTS["F_power"]
    b = new_box("F")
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
            print(f"-- F: {i + 1}/{n} restarts", flush=True)
            write_results()
    b.crashscan("0")
    b.poweroff()
    counts = {"restarts": f"{i + 1}/{n}", "present": done["present"], "emptied": done["emptied"],
              "power_cut": done["power_cut"], "taken_back_in": f"{adopted_ok}/{done['emptied']}",
              "admin_unknown_until_signin": f"{provisional}/{done['emptied']}",
              "boot_s_max": max(b.boot_seconds), "seconds": round(time.time() - t0)}
    finish(b, "F", counts, extra_fail=adopted_ok != done["emptied"])


def part_p(kind, name):
    """Part P (spec 26 section 12): password changes interrupted by a power
    cut (kind power) or by killing the service (kind kill). Half of them at
    each step boundary of spec 26 section 6.1 in turn, by the service's test
    hook; half at random moments into the request. After each, both
    passwords are tried on the closed folder: one must open it (fail
    condition 1), never both, and at a step boundary the one the spec says
    (fail condition X); the recovery key must still open it; then the usual
    check of every user (files, lock, sign-out)."""
    n = COUNTS["P_power" if kind == "power" else "P_kill"]
    if kind == "kill" and name != "P-kill":
        # The full count of kills is split over two jobs (P-kill-1, -2), so
        # each fits in a hosted runner's six hours; together they are the
        # full count.
        n = -(-n // 2)
    b = new_box(name)
    cal = b.ag("calibrate", timeout=900)["result"]
    dur = sorted(cal["passwd"])[len(cal["passwd"]) // 2]
    users = sorted(b.state["users"])
    plan = []
    for i in range(n):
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
            offset = os.path.getsize(b.journal) if os.path.exists(b.journal) else 0
            b.ag("op", opid, "passwd", user, newpw, interrupt, after, background=True)
            seen = watch_console(b, offset, f"OP CUT {opid} ", dur + 180)
            b.power_cut()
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


# --- Flatpak (spec 03 sections 4 and 9, spec 04 section 9.3) ---------------------

FG = os.path.join(HERE, "flatpak-guest.py")
FG_REPO = os.path.join(HERE, "flatpak-repo.sh")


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
            "FLATPAK_USER_DIR": f"{h}/config/flatpak", "FLATPAK_APP_DATA_DIR": f"{h}/apps/{{id}}/data",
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
           "FLATPAK_USER_DIR=config/flatpak and FLATPAK_APP_DATA_DIR=apps/{id}/data (spec 04 section 9.3); "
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
    sys_ok = (i.get("system_installation") == ["/var/lib/flatpak/overrides d", "/var/lib/flatpak/overrides/global l "
                                                "/usr/share/rouge/flatpak/overrides/global"]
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
           "holds only the link to the image's override and no /var/tmp/flatpak-cache-*; every path written since "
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

    # F3: run with the patch; remove.
    ru = r.get("run", {})
    rm = r.get("remove", {})
    inside = kv_lines(ru.get("run", [1, ""])[1])
    perms = ru.get("permissions", [1, ""])[1]
    run_ok = ru.get("run", [1])[0] == 0 and "hello from org.rouge.Test" in ru.get("hello", [1, ""])[1]
    data_ok = (inside.get("XDG_DATA_HOME") == [f"{h}/apps/org.rouge.Test/data/data"] and inside.get("wrote_data") == ["yes"]
               and "u1 " in ru.get("data_on_host", "") and "from-the-app" in ru.get("data_on_host", ""))
    seen = set(inside.get("visible", []))
    hidden = set(inside.get("hidden", []))
    reach_ok = (inside.get("wrote_user") == ["yes"] and {f"{h}/user", f"{h}/apps/org.rouge.Test/data"} <= seen
                and seen <= {f"{h}/user", f"{h}/apps/org.rouge.Test/data", f"{h}/config"}
                and {f"{h}/config/xdg", f"{h}/apps/org.rouge.Test/app.toml", f"{h}/apps/fg-other-app", f"{h}/.var"} <= hidden
                and not inside.get("config_file") and inside.get("apps_entry") == [f"{h}/apps/org.rouge.Test"]
                and granted_filesystems(perms) == ["~/user"])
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
             and {"./org.rouge.Gone", "./org.rouge.Gone/app.toml", "./fg-no-data/keep", "./fg-other-app/secret",
                  "./notes/data/n", "./my notes/data", "./org.rouge.Linked/data"} <= after
             and "notes" not in dd_all and "Linked" not in dd_all and dd.get("linked_target", "").strip() == "l"
             and "./org.rouge.Gone/data" not in after and not any("Greedy" in a for a in after))
    record("F3", "The app runs under the folder's read-only root, keeps its data in apps/<id>/data, reaches only ~/user",
           "with our patched Flatpak (D108): the app runs; its XDG_DATA_HOME is apps/org.rouge.Test/data/data and "
           "what it writes there lands in the folder, owned by the user; the system's global override, in the "
           "system installation, applies to the user's installation: the app asked for the whole home folder and "
           "gets only ~/user (writable), its own data folder, and none of config/xdg, its app.toml, another app's "
           "folder or ~/.var (config/ appears only as the empty path to Flatpak's own hidden installation, with no "
           "file in it); the folder's root is still apps, config, user; removing the app (spec 03 section 9) "
           "leaves no file that names it (empty directories of the OSTree repository are listed); every malformed "
           "FLATPAK_APP_DATA_DIR (an empty, . or .. component, a trailing slash, {id} twice, inside a component, "
           "first or missing, a relative path) is refused with a warning and the run fails without making anything; "
           "flatpak uninstall --delete-data removes an app's data folder and the app's folder it leaves empty, keeps "
           "a folder that holds the app's record, skips entries of apps/ with no data folder, lists none of a name "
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
    gd = f"{h}/apps/org.rouge.Test.Greedy/data"
    policy_ok = (g.get("run", [1])[0] == 0 and not reached and len(gin.get("hidden", [])) == 10
                 and set(gin.get("visible", [])) == {f"{h}/user", f"{gd}/data"} and gin.get("wrote_user") == ["yes"]
                 and granted_filesystems(gperms) == ["~/user"])
    spawned = g.get("spawned", "")
    spawn_ok = (gin.get("gdbus") != ["absent"]
                and f"fg-spawn-plain: XDG_DATA_HOME={gd}/data" in spawned
                and re.search(r"fg-spawn-clear: XDG_DATA_HOME=\S", spawned) is not None
                and "fg-spawn-sandbox: XDG_DATA_HOME=" in spawned)
    gap = {k: gin.get(k) for k in ("bus_address", "flatpak_session_helper", "dev_entries", "dev", "slash_home_entry")}
    record("F5", "An app that asks for every kind of file access gets only ~/user and its own data; sub-sandboxes keep the layout",
           "an app whose manifest asks for home, host, xdg-cache, xdg-config, xdg-data, xdg-documents, ~/config, "
           "~/apps, /home and /var reaches none of ten marker files (config, config/cache, config/flatpak, "
           "config/xdg/config, data and state, another app's data folder, this folder's other app's data folder, "
           "/var/lib, /etc), sees ~/user (and writes there) and its own data folder, and flatpak info shows ~/user "
           "as its only granted filesystem; three sub-sandboxes started through the Flatpak portal (plain, "
           "clear-env, and --sandbox with a folder exposed) start and write where the layout says (each start "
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
    b.crashscan("0")
    b.poweroff()


# --- rouge-who (spec 32 sections 1 and 6, task T113) ------------------------------

WG = os.path.join(HERE, "who-guest.py")


def part_w():
    """W1 to W20: rouge-who names a Flatpak test app, a part of the desktop,
    a system service and another user's program; names the app holding a
    file, a folder, a port, a flock and an OFD lock, and a mount; refuses a
    caller that is not the system or the desktop; tells a user only
    "another person" about another user's programs; names the holder of a
    sleep inhibitor; and its cost is measured. Two users signed in, the app
    from a signed repository made in the guest (no outside network)."""
    b = Box("W")
    b.netdev = ",restrict=on"
    b.boot()
    b.push(WG, "/run/ag/wg.py")
    b.push(FG_REPO, "/run/ag/flatpak-repo.sh")
    b.ag("setup", "u1", "u2")
    for u in ("u1", "u2"):
        b.ag("prep", u, "in")
    rc, out = b.run("python3 /run/ag/wg.py all u1 u2 2>/run/ag/wg.err", timeout=2400)
    try:
        r = last_json(out)
    except ValueError:
        _, err = b.run("tail -c 3000 /run/ag/wg.err", timeout=60)
        record("W1", "rouge-who tests (harness error)", "-", "error", out[-3000:] + "\n" + err)
        b.poweroff()
        return
    dump = lambda k: json.dumps(r.get(k), indent=1)[:6000]  # noqa: E731
    APPID = "org.rouge.Test.Who"

    def subj(x):
        return ((x or {}).get("reply") or {}).get("subject") or {}

    def hold(x):
        rep = (x or {}).get("reply") or {}
        return rep.get("holders", (rep.get("parameters") or {}).get("holders"))

    def has(x, kind, how, ident=None, pids=None):
        hs = hold(x) or []
        for h in hs:
            s = h.get("subject", {})
            if s.get("kind") == kind and h.get("how") == how and (ident is None or s.get("id") == ident):
                if pids is None or (bool(h.get("pids")) == pids):
                    return True
        return False

    app = r.get("app", {})
    app_pid = app.get("app_pid")
    ident = r.get("identify", {})
    root, desk, odesk = ident.get("root", {}), ident.get("desktop", {}), ident.get("other_desktop", {})
    a = subj(root.get("app"))
    app_ok = (a.get("kind") == "app" and a.get("id") == APPID and a.get("name") == "Who Test App"
              and a.get("icon") == APPID and f"PID {app_pid}" in a.get("detail", ""))
    s = subj(root.get("standin"))
    standin_ok = s.get("kind") == "desktop" and s.get("id") == "who-standin.service"
    ac = subj(root.get("accounts"))
    sys_ok = ac.get("kind") == "system" and ac.get("id") == "rouge-accounts.service" and ac.get("name") == "The account service"
    o = subj(root.get("other"))
    other_root_ok = o.get("kind") == "desktop" or o.get("kind") == "app"  # u2's run unit: the system sees it whole
    od = subj(desk.get("other"))
    other_desk_ok = od.get("kind") == "other-user" and od.get("id") is None and od.get("detail") == ""
    da = subj(desk.get("app"))
    desk_app_ok = da.get("kind") == "app" and da.get("id") == APPID and "PID" in da.get("detail", "")
    dacc = subj(desk.get("accounts"))
    desk_sys_ok = dacc.get("kind") == "system" and dacc.get("detail") == "rouge-accounts.service"
    misc_ok = (subj(root.get("init")).get("kind") == "kernel" and subj(root.get("kthreadd")).get("kind") == "kernel"
               and subj(root.get("gone")).get("kind") == "gone")
    cg = [p.get("cgroup", "") for p in app.get("scope_pids", [])]
    scope_ok = bool(cg) and all(f"/app.slice/app-flatpak-{APPID}-" in c for c in cg)
    info_ok = f"name={APPID}" in app.get("flatpak_info", "")
    record("W1", "Identify names a Flatpak app, a part of the desktop, a system service, another user's program",
           "the test app's process (in app.slice/app-flatpak-<id>-<n>.scope, with <id> in its .flatpak-info) is "
           "kind app, its id, the Name= and Icon= of the desktop file Flatpak exported into the user's "
           "installation, and its PID in the detail; a service in the user's session.slice is kind desktop with its "
           "unit; the account service is kind system, named from the image's table; init is kind kernel, PID 2 a "
           "kernel thread, a PID that does not exist gone; asked by the user's desktop, another user's program is "
           "only 'another person' (no id, no detail) and a system service only its unit (no executable, no PID); "
           "the app is named in full to its own user",
           app_ok and standin_ok and sys_ok and other_root_ok and other_desk_ok and desk_app_ok and desk_sys_ok and misc_ok
           and scope_ok and info_ok,
           f"app {app_ok}, desktop part {standin_ok}, system {sys_ok}, other (system asks) {other_root_ok}, other "
           f"(desktop asks) {other_desk_ok}, app (desktop asks) {desk_app_ok}, system (desktop asks) {desk_sys_ok}, "
           f"kernel/gone {misc_ok}, scope name {scope_ok}, .flatpak-info {info_ok}\n"
           f"app: {dump('app')}\nidentify: {dump('identify')}\ninstall: {dump('install')}")

    h = r.get("holders", {})
    file_ok = (has(h.get("file_root"), "app", "open", APPID, True) and has(h.get("file_desktop"), "app", "open", APPID, True)
               and has(h.get("folder_root"), "app", "open", APPID) and has(h.get("folder_root"), "app", "working folder", APPID))
    def rerr(x):
        return ((x or {}).get("reply") or {}).get("error", "")
    link_ok = rerr(h.get("link_refused")) == "io.rouge.Who.BadTarget" and has(h.get("raw_path_root"), "app", "open", APPID, True)
    raw_ok = rerr(h.get("desktop_raw_path")) == "io.rouge.Who.NotAllowed"
    record("W2", "Holders names the app holding a file open, and holding things in a folder",
           "the app (from inside its sandbox) holds ~/user/who/held.txt open: Holders of the file names the app, "
           "'open', with its PID, asked by root with a path and by the user's desktop through the client (which "
           "passes a descriptor it opened); Holders of the folder names the app's open file and its working folder "
           "beneath it; root naming the path itself (a raw Varlink call) gets the same answer, and a path through a symbolic link is refused (no link is followed); a raw path "
           "named by the desktop is refused (only a system service may name one)",
           file_ok and link_ok and raw_ok, f"file/folder {file_ok}, link refused {link_ok}, desktop raw path refused {raw_ok}\n"
           + json.dumps({k: h.get(k) for k in ("file_root", "file_desktop", "folder_root", "raw_path_root", "link_refused", "desktop_raw_path")}, indent=1)[:6000])

    port_ok = (has(h.get("port_root"), "app", "listening", APPID, True) and has(h.get("port_desktop"), "app", "listening", APPID, True)
               and has(h.get("port_other_desktop"), "other-user", "listening", None, False)
               and hold(h.get("nothing")) == [])
    other_hidden = APPID not in json.dumps(h.get("port_other_desktop"))
    record("W3", "Holders names the app listening on a port; another user is told only 'another person'",
           "the app listens on 127.0.0.1:47123 from inside its sandbox (shared network): Holders of the port names "
           "it, 'listening', with its PID, for root and for its user's desktop; the second user's desktop gets one "
           "holder of kind other-user with no PIDs and no trace of the app's id; a free port has no holder",
           port_ok and other_hidden, f"port {port_ok}, nothing of the app shown to the other user {other_hidden}\n"
           + json.dumps({k: h.get(k) for k in ("port_root", "port_desktop", "port_other_desktop", "nothing")}, indent=1)[:5000])

    lock_ok = has(h.get("flock_root"), "app", "lock (exclusive)", APPID) and has(h.get("ofd_root"), "app", "lock (shared)", APPID)
    ofd_minus1 = any(" OFDLCK " in l and " -1 " in l for l in app.get("proc_locks", "").splitlines())
    record("W4", "Holders names the app holding a flock and an OFD lock",
           "the app holds an exclusive flock on lock.txt and an OFD read lock on ofd.txt: Holders of each lock "
           "names the app, 'lock (exclusive)' and 'lock (shared)'; /proc/locks shows the OFD lock with PID -1 "
           "(so the holder is found by the descriptor walk, as spec 32 assumed)",
           lock_ok and ofd_minus1, f"locks {lock_ok}, OFD lock with PID -1 in /proc/locks {ofd_minus1}\n"
           + json.dumps({k: h.get(k) for k in ("flock_root", "ofd_root")}, indent=1)[:4000] + "\n/proc/locks:\n" + app.get("proc_locks", "")[:1500])

    mount_ok = (has(h.get("mount_root"), "app", "working folder", APPID) and has(h.get("mount_desktop"), "app", "working folder", APPID)
                and has(h.get("mount_root"), "system", "mounted", "who-private-ns.service")
                and not has(h.get("mount_root"), "app", "mounted", APPID))
    record("W5", "Holders names the app holding a mount, and a namespace that keeps its own copy of it",
           "a tmpfs mounted at ~/user/who/mnt before the app started; the app works in it: Holders of the mount "
           "point names the app as 'working folder', for root and for the user's desktop; a system unit in a mount "
           "namespace with a private copy of the mount (unshare --propagation private) is named as 'mounted' "
           "(matched by the parsed source and type in its mountinfo, nothing opened in it); the app's sandbox, "
           "whose copy is a slave of the host's and would go with an unmount here, is not counted as 'mounted'",
           mount_ok, f"mount {mount_ok}\n" + json.dumps({k: h.get(k) for k in ("mount_root", "mount_desktop")}, indent=1)[:4000]
           + f"\nmount: {app.get('mount')}\nthe mount in the sandbox, then on the host:\n{h.get('sandbox_mounts')}")

    rf = r.get("refused", {})
    def refused_with(x, word=None):
        out = (x or [1, ""])[1]
        return (x or [0])[0] != 0 and "NotAllowed" in out and (word is None or word in out)
    ready = rf.get("inside_sandbox") or ""
    sandbox_ok = "socket_visible=False" in ready
    ref_ok = (refused_with(rf.get("forged_flatpak_scope"), "sandboxed") and refused_with(rf.get("host_app_not_listed"))
              and refused_with(rf.get("app_slice_service")) and refused_with(rf.get("environment"), "C4"))
    record("W6", "Callers other than the system and the desktop are refused; the socket is not in a sandbox",
           "inside the app's sandbox /run/rouge/who.socket does not exist, though the app's manifest asks for "
           "/run/rouge; a host process in a scope named like a Flatpak app's is refused as sandboxed; a host app "
           "that is not one of the system's own apps, and a user service outside session.slice, are refused; a "
           "process in an environment's slice is refused with the reason naming question C4",
           sandbox_ok and ref_ok, f"sandbox {sandbox_ok}, refusals {ref_ok}\n" + json.dumps(rf, indent=1)[:5000])

    od2 = subj(odesk.get("app"))
    record("W7", "A user asking about another user's process learns only 'another person on this computer'",
           "the second user's desktop asks Identify of the first user's app: kind other-user, no id, no icon, no "
           "detail, and nothing of the app in the reply",
           od2.get("kind") == "other-user" and od2.get("id") is None and od2.get("icon") is None and od2.get("detail") == ""
           and APPID not in json.dumps(odesk) and str(app_pid) not in json.dumps(odesk.get("app", {}).get("reply")),
           json.dumps(odesk, indent=1)[:2000])

    inh = r.get("inhibitor", {})
    record("W8", "Holders names the holder of a sleep inhibitor by its process, not the name it gave itself",
           "systemd-inhibit --what=sleep run as a system unit: Holders of the inhibitor 'sleep' names the unit "
           "(kind system, id who-inhibit.service), 'inhibits sleep'",
           has(inh.get("sleep"), "system", "inhibits sleep", "who-inhibit.service"), dump("inhibitor"))

    c = r.get("cost", {})
    sm = c.get("service_ms", {})
    record("W9", "The cost of one Holders call",
           "measured, judged only against a loose bound: 60 Holders calls (a file, a port, a lock, a mount, 15 "
           "each), every one answered without error and naming the app; the service's own time for each, from "
           "its log (answers without an error only), under 1 s at the worst",
           c.get("good") == 60 and sm.get("n", 0) >= 50 and sm.get("max") is not None and sm["max"] < 1000,
           dump("cost") + "\nunit: " + dump("unit"))

    def ids(x, how=None):
        return {(h.get("subject", {}).get("id"), h.get("how")) for h in (hold(x) or []) if how is None or h.get("how") == how}

    def holds_id(x, ident, how=None):
        return any(i == ident and (how is None or w == how) for i, w in ids(x))

    def ok(x):
        return (x or {}).get("rc") == 0 and hold(x) is not None

    dk = r.get("disks", {})
    q = dk.get("q", {})
    M = "who-mapper.service"
    snap_ok = (ok(q.get("live_file")) and not holds_id(q.get("live_file"), M)
               and holds_id(q.get("snapshot_file"), M, "mapped") and holds_id(q.get("nested_folder"), M, "mapped"))
    record("W10", "A mapped file in a btrfs snapshot is not the live file; a mapping beneath a nested mount counts",
           "a btrfs subvolume and its snapshot hold the same file (same inode, same device in maps); a system unit "
           "maps the snapshot's copy and closes its descriptor: Holders of the live file does not name it, Holders "
           "of the snapshot's copy names it 'mapped'; it also maps a file on a tmpfs mounted beneath a plain folder "
           "and closes it: Holders of that folder names it 'mapped'",
           snap_ok, f"snapshots and nested mounts {snap_ok}\n" + json.dumps({k: dk.get(k) for k in ("setup", "stat", "lsblk")}, indent=1)[:3000]
           + "\n" + json.dumps({k: q.get(k) for k in ("live_file", "snapshot_file", "nested_folder")}, indent=1)[:4000])

    disk_keys = ("whole_disk_node", "partition_node", "layer_node", "btrfs_partition_number", "whole_disk_number")
    disk_ok = all(holds_id(q.get(k), M) for k in disk_keys)
    disk_ok = (disk_ok and all(holds_id(q.get(k), M, "open") and holds_id(q.get(k), M, "working folder") for k in ("partition_node", "layer_node"))
               and holds_id(q.get("btrfs_partition_number"), M, "mapped") and holds_id(q.get("whole_disk_node"), M, "open")
               and holds_id(q.get("whole_disk_node"), M, "mapped"))
    record("W11", "A disk or a partition names the programs that hold the file systems mounted from it, through a device-mapper layer",
           "a loop disk with a btrfs partition, and a FAT file system on a device-mapper device (plain dm-crypt) "
           "built on the second partition, both mounted: the unit that holds a file open and works on the FAT file "
           "system, and maps a file in the btrfs partition, is named 'open' and 'working folder' for the "
           "device-mapper device and for the partition beneath it (found through sysfs's holders), 'mapped' for the "
           "btrfs partition by its number, and for the whole disk by its node ('open' and 'mapped') and by its number",
           disk_ok, f"disk {disk_ok}\n" + json.dumps({k: q.get(k) for k in disk_keys}, indent=1)[:7000])

    fa = r.get("families", {})
    P = "who-ports.service"
    fam = {k: holds_id(fa.get(k), P) for k in ("v4_on_v4", "v6_on_v4", "v4_on_v6only", "v6_on_v6only", "v4_on_dual", "v6_on_dual")}
    fam_ok = (fam == {"v4_on_v4": True, "v6_on_v4": False, "v4_on_v6only": False, "v6_on_v6only": True, "v4_on_dual": True, "v6_on_dual": True}
              and all(ok(fa.get(k)) for k in fam))
    record("W12", "Ports by address family: an IPv6-only listener does not answer for IPv4",
           "listeners on 127.0.0.1, on [::] with IPV6_V6ONLY and on [::] dual-stack: asked about 127.0.0.1 and ::1, "
           "the IPv4 one is named only for 127.0.0.1, the IPv6-only one only for ::1, the dual-stack one for both",
           fam_ok, f"{fam}\n" + json.dumps(fa, indent=1)[:5000])

    ns = r.get("namespaces", {})
    sp = ns.get("spoof") or {}
    spoof_ok = sp.get("rc") == 0 and (sp.get("reply") or {}).get("holders") == []
    secret_seen = holds_id(ns.get("secret_root"), "who-secret.service", "working folder")
    fakens_ok = ok(ns.get("fakens_folder")) and not holds_id(ns.get("fakens_folder"), "who-fakens.service")
    record("W13", "A mount namespace of one's own names no host path, either way",
           "the second user's program works in ~/user/secret (root is told so); the first user's desktop, in a user "
           "and mount namespace of its own with a tmpfs over the second user's folder, passes a descriptor for the "
           "same path: it gets no holder (the descriptor's mount is not the host's, so it is answered by identity "
           "only); a program of the first user that mounts a tmpfs over a host folder in its own namespace and works "
           "there is not named as holding the host folder",
           spoof_ok and secret_seen and fakens_ok, f"spoof answered by identity {spoof_ok}, the secret holder seen by root "
           f"{secret_seen}, a private mount over a host folder not counted {fakens_ok}\n"
           + json.dumps({k: ns.get(k) for k in ("secret_root", "spoof", "fakens_folder")}, indent=1)[:5000])

    def refused(x, word=None):
        rc, out = (x or [0, ""])[0], (x or [0, ""])[1]
        return rc != 0 and "NotAllowed" in out and (word is None or word in out)
    ch = ns.get("chroot", {})
    roots_ok = all(refused(ch.get(k), "root of its own") for k in ("fifo", "link", "device"))
    machine_ok = refused(ns.get("machine_slice"), "virtual machine")
    nonroot_path_ok = "io.rouge.Who.NotAllowed" in (ns.get("nonroot_unit_path") or [0, ""])[1]
    nonroot_fd_ok = (ns.get("nonroot_unit_fd") or [1])[0] == 0
    dev_ok = (ns.get("desktop_device_number") or {}).get("rc") != 0 and "NotAllowed" in json.dumps(ns.get("desktop_device_number"))
    record("W14", "Callers: a root of one's own, machine.slice, a system unit that is not root",
           "a desktop process in a chroot whose root holds a .flatpak-info that is a FIFO, a link or a device node "
           "is refused (its root is not the host's; nothing at it is opened); root in machine.slice is refused; a "
           "system unit running as nobody may not name a path (NotAllowed) but may pass a descriptor; a desktop may "
           "not name a device by number",
           roots_ok and machine_ok and nonroot_path_ok and nonroot_fd_ok and dev_ok,
           f"roots {roots_ok}, machine.slice {machine_ok}, non-root path {nonroot_path_ok}, non-root descriptor "
           f"{nonroot_fd_ok}, device number {dev_ok}\n" + json.dumps({k: ns.get(k) for k in ("chroot", "machine_slice", "nonroot_unit_path", "nonroot_unit_fd", "desktop_device_number")}, indent=1)[:5000])

    bd = r.get("bounds", {})
    flood_ok = (bd.get("desktop_during_flood") or {}).get("rc") == 0 and ok(bd.get("desktop_holders_during_flood"))
    cl = bd.get("client", {})
    client_ok = all((cl.get(k) or [0, ""])[0] != 0 and "could not tell" in (cl.get(k) or [0, ""])[1] for k in ("no_list", "bad_holder", "bad_subject"))
    try:
        peak = int(bd.get("service_memory") or "")
    except ValueError:
        peak = None
    many_ok = (bool(bd.get("many_ready")) and holds_id(bd.get("many_file"), "who-many.service", "open")
               and (bd.get("many_file_ms") or 99999) < 5000 and ok(bd.get("many_other"))
               and holds_id(bd.get("many_other"), "who-many.service", "unexamined") and (bd.get("many_other_ms") or 99999) < 5000
               and peak is not None and peak < 192 << 20)
    record("W15", "Bounds: refused connections, unreadable replies, a process with very many descriptors",
           "a refused caller of the first user holds eight connections open: that user's desktop is answered all "
           "the same; a reply without a list of holders, with a holder that cannot be read, or without a subject "
           "makes who-holds exit non-zero saying it could not tell (the client's side; the service's own "
           "collectors are the crate's unit tests, run in every build); a process with 150,000 descriptors and 30,000 "
           "mappings is named 'open' for the file it holds, and for another file it is named 'unexamined' (over its "
           "budget of 200,000 steps), each answer within 5 s; "
           "the service's memory peak stays under its MemoryHigh (192 MiB)",
           flood_ok and client_ok and many_ok, f"flood {flood_ok}, client {client_ok}, many {many_ok}\n"
           + json.dumps({k: bd.get(k) for k in ("desktop_during_flood", "client", "many_ready", "many_file_ms", "many_other_ms", "service_memory")}, indent=1)[:4000])

    u = r.get("unit", {})
    nsl = (u.get("ns") or "").split()
    mi = {l.split()[0] for l in (u.get("test_mount_ids_init") or "").splitlines() if l.split()}
    ms = {l.split()[0] for l in (u.get("test_mount_ids_service") or "").splitlines() if l.split()}
    own_ns = len(nsl) == 2 and nsl[0] != nsl[1]
    ids_differ = bool(mi) and bool(ms) and not (mi & ms)
    as_user = (u.get("user") or "").startswith("rouge-who")
    # CAP_DAC_READ_SEARCH (2) and CAP_SYS_PTRACE (19), and nothing else, in
    # every set but the inheritable one.
    caps = dict(l.split(":", 1) for l in (u.get("user") or "").splitlines() if l.startswith("Cap"))
    caps_ok = all(int(caps.get(k, "0").strip() or "0", 16) == (1 << 2) | (1 << 19) for k in ("CapEff", "CapPrm", "CapBnd", "CapAmb"))
    pr = dict(l.split("=", 1) for l in (u.get("protect") or "").splitlines() if "=" in l)
    filt = pr.get("SystemCallFilter", "")
    protect_ok = (pr.get("ProtectSystem") == "strict" and pr.get("ProtectHome") == "read-only" and pr.get("DevicePolicy") == "closed"
                  and filt.startswith("~") and all(c in filt.split() or "~" + c in filt.split() for c in ("ptrace", "process_vm_readv", "kcmp", "open_by_handle_at"))
                  and pr.get("MemoryHigh") == str(192 << 20))
    record("W16", "The service: a user of its own, a mount namespace of its own, and lookups in the host's",
           "rouge-who runs as rouge-who with CAP_SYS_PTRACE and CAP_DAC_READ_SEARCH only (effective, permitted, "
           "bounding and ambient sets), ProtectSystem=strict, ProtectHome=read-only, DevicePolicy=closed, "
           "MemoryHigh=192M and a system-call filter that denies ptrace, process_vm_readv, kcmp and "
           "open_by_handle_at; its mount namespace is not PID 1's, and the test mount has another ID in it, so the "
           "mount lookups (PID 1's mountinfo, the callers' descriptors) are right by design: W5 and W13 are the proof",
           own_ns and ids_differ and as_user and caps_ok and protect_ok,
           f"own namespace {own_ns}, mount IDs differ {ids_differ}, user {as_user}, capabilities {caps_ok}, settings {protect_ok}\n"
           + json.dumps(u, indent=1)[:6000])

    bm = r.get("bindmounts", {})
    sb = bm.get("self_bind") or {}
    self_ok = sb.get("rc") == 0 and (sb.get("reply") or {}).get("holders") == []
    hb = bm.get("host_bind")
    bind_ok = ok(hb) and holds_id(hb, "who-bind-in.service", "working folder") and not holds_id(hb, "who-bind-out.service")
    record("W17", "A mount root is the whole file system only when it mounts the file system's root",
           "the first user's desktop, in a user and mount namespace of its own, bind-mounts a folder of its own on "
           "itself and passes it: no holder (its mount is not the host's, so it is answered by identity, and the "
           "test app holding a file elsewhere on the same file system is not named); root asks about a host bind "
           "mount of /var/tmp/wgb/sub: the unit working beneath it is named, the unit working in /var/tmp/wgb/other "
           "(the same file system) is not",
           self_ok and bind_ok, f"own bind mount {self_ok}, host bind mount {bind_ok}\n" + json.dumps(bm, indent=1)[:5000])

    ll = r.get("longlines", {})
    def longest(k):
        try:
            return int(ll.get(k) or 0)
        except ValueError:
            return 0
    made = (ll.get("deep-map_ready") and ll.get("deep-fd_ready") and ll.get("deep-cwd_ready") and ll.get("deep-mount_ready")
            and longest("deep-map_longest_line") > 16448 and longest("deep-mount_longest_line") > 16448
            and "long" in (ll.get("deep-fd_readlink") or "") and "long" in (ll.get("deep-cwd_readlink") or ""))
    DF = ll.get("deep_folder_root")
    def only(unit, how):
        return [w for i, w in ids(DF) if i == unit] == [how]
    long_ok = (ok(DF) and only("who-deep-map.service", "mapped") and only("who-deep-fd.service", "unexamined")
               and only("who-deep-cwd.service", "working folder")
               and ok(ll.get("nest_mount_root")) and holds_id(ll.get("nest_mount_root"), M, "mapped")
               and ok(ll.get("mount_desktop")) and has(ll.get("mount_desktop"), "app", "working folder", APPID)
               and ok(ll.get("folder_desktop")) and has(ll.get("folder_desktop"), "app", "open", APPID))
    record("W18", "One user's very long paths fail no one's answer",
           "the second user has a file whose path holds 4,500 newlines: one process maps it (a line of maps longer "
           "than 16 KiB), one keeps it open, one works in its folder (both deeper than readlink can say), and in a "
           "mount namespace of its own a fourth mounts a tmpfs at a mount point 5,000 spaces deep (a line of "
           "mountinfo longer than 16 KiB): root's answer for the top of that folder names each of the three, each in "
           "its one way: 'mapped' (by the beginning of the path), 'unexamined' (an open file whose path cannot be "
           "given may be beneath: said, never left out), 'working folder' (up through its parents); root's answer "
           "for a mount point, which reads every other namespace's mountinfo, "
           "and the first user's desktop's answers for its mount and folder, are given as before",
           bool(made) and long_ok, f"made {bool(made)}, answers {long_ok}\n" + json.dumps(ll, indent=1)[:7000])

    fu = r.get("fuse", {})
    def quick(x):
        return isinstance((x or {}).get("ms"), int) and x["ms"] < 15000 and (x or {}).get("rc") != "timeout"
    FI = "who-fuse-in.service"
    mp, pf, bn = fu.get("mount_point"), fu.get("parent_folder"), fu.get("beneath_by_root")
    fuse_ok = (fu.get("mounted") and quick(mp) and ok(mp) and holds_id(mp, FI, "working folder")
               and quick(pf) and ok(pf) and holds_id(pf, FI, "working folder")
               and quick(bn) and ((bn or {}).get("reply") or {}).get("error") == "io.rouge.Who.Failed"
               and "not local" in json.dumps((bn or {}).get("reply"))
               and quick(fu.get("port_meanwhile")) and ok(fu.get("port_meanwhile")))
    record("W19", "A FUSE file system whose server stops answering costs no answer",
           "root mounts a FUSE file system (its server written in the test) with a folder 'sub'; a unit works in "
           "'sub', another works there from a mount namespace of its own; the server is stopped (SIGSTOP), as a "
           "network share's server that is gone: Holders of the mount point names the first unit (by identity and "
           "device, nothing asked of the file system), Holders of the folder holding the mount point names it "
           "too, a path beneath the mount point named by root is refused at once as not local, and a port is "
           "answered meanwhile: each within 15 s, none blocked. Unprivileged FUSE in the image is recorded",
           bool(fuse_ok), f"fuse {bool(fuse_ok)}\n" + json.dumps(fu, indent=1)[:6000])
    b.crashscan("0")
    b.poweroff()

    bg = r.get("budgets", {})
    rf, df, ra = bg.get("root_folder"), bg.get("desktop_folder"), bg.get("root_ancestor")
    heavy = [f"who-b-heavy{i}.service" for i in range(3)]
    def fast(x):
        return isinstance((x or {}).get("ms"), int) and x["ms"] < 5000
    made_b = all((bg.get("ready") or {}).get(u) for u in ("who-b-dups", "who-b-mirror", "who-b-heavy0", "who-b-heavy1", "who-b-heavy2"))
    budget_ok = (made_b and ok(rf) and fast(rf) and holds_id(rf, "who-b-root.service", "working folder")
                 and all(holds_id(rf, h, "unexamined") for h in heavy)
                 and not holds_id(rf, "who-b-dups.service") and not holds_id(rf, "who-b-mirror.service")
                 and ok(df) and fast(df)
                 and any(h.get("how") == "working folder" for h in (hold(df) or []))
                 and has(df, "other-user", "unexamined", pids=False)
                 and ok(ra) and fast(ra) and holds_id(ra, "who-b-dups.service", "open")
                 and not holds_id(ra, "who-b-mirror.service") and all(holds_id(ra, h, "open") for h in heavy))
    record("W20", "One user's processes cost their own budget, never the call",
           "the second user keeps a folder too deep to name open 3,000 times, maps 3,000 files in a namespace of "
           "its own at paths that mirror the host's, and runs three processes with 120,000 descriptors each; root "
           "and the first user's desktop, at the same time, ask about folders of their own: each gets its holder "
           "within 5 s, with the three heavy processes named 'unexamined' (over the budget of each process, and of "
           "each user's processes together; to the desktop as 'another person', with no PID), and neither the deep "
           "folder nor the mirrored mappings among them; root's answer for the second user's folder names the deep "
           "folder's process and the heavy ones 'open' (each tree walked up once, each found once) and not the "
           "mirrored mappings (another device: nothing is looked up)",
           budget_ok, f"made {made_b}, answers {budget_ok}\n" + json.dumps(bg, indent=1)[:7000])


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


PARTS = {"O": part_o, "FP": part_fp, "F4": part_f4, "W": part_w, "A": part_a, "B-power": lambda: part_b("power"), "B-restart": lambda: part_b("restart"),
         "B-frontend": lambda: part_b("frontend"), "CDE": part_cde, "F": part_f,
         "P-power": lambda: part_p("power", "P-power"), "P-kill": lambda: part_p("kill", "P-kill")}
for _j in (1, 2, 3):
    PARTS[f"P-power-{_j}"] = (lambda j: lambda: part_p("power", f"P-power-{j}"))(_j)
for _j in (1, 2):
    PARTS[f"P-kill-{_j}"] = (lambda j: lambda: part_p("kill", f"P-kill-{j}"))(_j)


def main():
    global A, COUNTS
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
        try:
            PARTS[part]()
        except Exception:
            record(f"S-{part}" if part not in ("O", "FP", "F4", "W") else part, f"{part} (harness error)", "-", "error", traceback.format_exc())
            stress_line(part, "error", {"note": "harness error, see results.md"}) if part not in ("O", "FP", "F4", "W") else None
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
