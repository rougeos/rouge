"""accounts_lib.py: what the accounts test's parts share: the results, and the test machine (Box). Part
of accounts.py, which lists its files."""
import json
import os
import re
import shutil
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
sys.path.insert(0, HERE)
import vmtest  # noqa: E402
from integrity_lib import smbios_cred  # noqa: E402
import request_times  # noqa: E402


# The accounts as images for people have them: the TEST image has changes between
# people switched on (T1940), which changes what a check's connection is told.
AS_FOR_PEOPLE = smbios_cred("systemd.unit-dropin.rouge-accounts.service~90-people", "[Service]\nEnvironment=ROUGE_BETWEEN_PEOPLE=off\n")

A = None
RESULTS = []
STRESS = []
TIMES = []
GUEST = os.path.join(HERE, "accounts-guest.py")
GUEST_LIB = os.path.join(HERE, "guest_lib.py")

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


# Starts of one machine between two tidyings of its firmware's variable store.
# The firmware rewrites it itself on the 40th.
TIDY_EVERY = 30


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
        self.starts = 0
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
                         extra_args=[*self.extra_args, *AS_FOR_PEOPLE])

    def boot(self, tpm=None, prepare=True):
        # Before the test firmware does it in a start of its own, which is
        # past the limit on a start (vmtest.tidy_vars).
        if self.starts and self.starts % TIDY_EVERY == 0:
            vmtest.tidy_vars(self.vars)
        self.starts += 1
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
        # A guest script that imports guest_lib.py finds it in its own folder.
        if b"\nimport guest_lib" in raw:
            lib = os.path.join(os.path.dirname(dst), "guest_lib.py")
            self.push(GUEST_LIB, lib)
            self.run(f"chmod 644 {lib}", check=True)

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


FG = os.path.join(HERE, "flatpak-guest.py")
FG_REPO = os.path.join(HERE, "flatpak-repo.sh")
