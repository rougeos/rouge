#!/usr/bin/env python3
"""A hardware variant's boot bundle on the EFI partition (task T261), tested
in VMs booted from installed TEST images made by this script (`images`): pa,
pb and pc, the TEST image with the program, its units, a manifest declaring
a stand-in bundle that names it (A, B, C) and, for this test only, a
stand-in for the selector. pa is installed; all three are served from a
registry on the host (os/tests/oci-registry.py), which the VM reaches at
10.0.2.2.

The stand-in selector is a unit that runs before ours and writes what the
real one would say in /chosen (the contract in the program's header), with
the rule it follows: from the highest number down, the first bundle that has
no marker while the error count is 1 or more, and whose content fits its
name. The error count is a file on the partition that the test writes; it is
back at 0 after one start, as after a fallback's good start.

  E (bundle)  an update tried and confirmed (written before bootc's last
              step; confirmed once boot-complete.target is reached);
              `rouge-update back` and `--again`; no room on the partition (the
              update is held back); a power cut between our write and bootc's
              step; an update whose bundle does not start, written once more,
              then given up; an older version installed again.
  C (cuts)    `esp-pieces put` replaces stand-in bundles over and over;
              QEMU is killed at a random moment; at the next start there is
              a whole confirmed bundle, no untried file without its marker,
              and the partition's check at start (systemd-fsck, fsck.fat -a)
              changed no file but a bundle still marked. --cuts N cuts (CI runs 5; the long loop is
              run by hand with a larger N).

Run as root, with QEMU and swtpm (as os/tests/updates.py). x86_64 under KVM
with Secure Boot and our test keys (--keys), or aarch64 on a Mac under HVF
without Secure Boot (--arch aarch64 --accel hvf --code EDK2_CODE --vars VARS).

    os/tests/esp-pieces.py images SRC_LAYOUT DST_DIR
    os/tests/esp-pieces.py --disk PA.raw --layout REGISTRY_LAYOUT --out OUTDIR
        [--keys KEYDIR] [--only EC] [--cuts N] [--seed S]
        [--arch aarch64 --accel hvf --code F --vars F]
"""
import argparse
import hashlib
import json
import os
import random
import re
import shutil
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
import vmtest  # noqa: E402

A = None
RESULTS = []
TOOL = "/usr/libexec/rouge/esp-pieces"
VARIANT = "esptest"
FOLDER = "rouge-test"
# The cut loop's folder: not the images' own, so that nothing but the loop
# writes it.
CUT_FOLDER = "rouge-cut"
BUNDLE_SIZE = 14 << 20
UNITS = ("rouge-esp-pieces.service", "rouge-esp-pieces-confirm.service")
GATED = "/usr/lib/systemd/system/bootc-finalize-staged.service.d"
# What rouge/esp-pieces.bst installs, from os/files: all of it but the links in
# multi-user.target.wants, in whose place the images have a drop-in of that
# target. test_esp_pieces.py holds this list to variant-check's.
INSTALLED = {
    TOOL: ("755", "bootc/rouge-esp-pieces"),
    "/usr/lib/rouge/area.d/rouge-esp-pieces.conf": ("644", "esp-pieces/area.conf"),
    f"{GATED}/50-rouge-esp-pieces.conf": ("644", "esp-pieces/finalize-gate.conf"),
    **{f"/usr/lib/systemd/system/{u}": ("644", f"esp-pieces/{u}") for u in UNITS},
}

# The test's selector, in the images (see this file's header).
SELECTOR = f'''#!/usr/bin/python3 -I
import hashlib, os, re
folder, errors_file, out = "/boot/{FOLDER}", "/boot/rouge-test-errors", "/run/rouge-test-chosen"
os.makedirs(out, exist_ok=True)
errors = 0
if os.path.exists(errors_file):
    errors = int(open(errors_file).read())
    os.unlink(errors_file)
    os.sync()
names = os.listdir(folder) if os.path.isdir(folder) else []
found = sorted(((int(m[1]), m[2], n) for n in names
                if (m := re.fullmatch(r"boot-([1-9][0-9]*)-([0-9a-f]{{16}})\\.bin", n))), reverse=True)
skipped = []
for seq, h, name in found:
    good = hashlib.sha256(open(f"{{folder}}/{{name}}", "rb").read()).hexdigest()[:16] == h
    if not good:
        continue
    if errors >= 1 and f"pending-{{seq}}" in names:
        skipped.append(seq)
        continue
    cells = lambda v: b"".join(x.to_bytes(4, "big") for x in v)
    open(f"{{out}}/rouge,stage2-seq", "wb").write(cells([seq]))
    open(f"{{out}}/rouge,stage2-skipped", "wb").write(cells(skipped))
    print(f"test selector: started {{seq}}, skipped {{skipped}}, errors {{errors}}")
    break
else:
    print("test selector: no bundle")
'''

SELECTOR_UNIT = f"""[Unit]
Description=Test: the boot bundle's selector (task T261)
After=local-fs.target boot.mount
Before={' '.join(UNITS)}

[Service]
Type=oneshot
RemainAfterExit=yes
ExecStart=/usr/libexec/rouge-test-selector
StandardOutput=journal+console
"""


def record(tid, title, criterion, result, evidence, **extra):
    r = {"id": tid, "title": title, "criterion": criterion, "result": result, "evidence": evidence}
    r.update(extra)
    RESULTS.append(r)
    with open(os.path.join(A.out, "results.json"), "w") as f:
        json.dump(RESULTS, f, indent=1)
    with open(os.path.join(A.out, "results.md"), "w") as f:
        f.write("| Test | Result | What |\n| --- | --- | --- |\n")
        for x in RESULTS:
            f.write(f"| {x['id']} | **{x['result']}** | {x['title']} |\n")
        for x in RESULTS:
            f.write(f"\n### {x['id']}: {x['title']} ({x['result']})\n\n{x['criterion']}\n\n```\n{x['evidence']}\n```\n")
    print(f"[{tid}] {result}: {title}", flush=True)


def stand_in(name, size=BUNDLE_SIZE):
    """The stand-in bundle of image NAME: its name, repeated, SIZE bytes."""
    line = f"stand-in boot bundle of image {name}\n".encode()
    return (line * (size // len(line) + 1))[:size]


def h16(name):
    return hashlib.sha256(stand_in(name)).hexdigest()[:16]


def make_images(src, dst):
    """pa, pb and pc under DST: SRC with what rouge/esp-pieces.bst installs
    (from this checkout), a manifest and its bundle, and the test's selector."""
    work = os.path.join(dst, "files")
    os.makedirs(work, exist_ok=True)

    def file(name, content):
        p = os.path.join(work, name)
        with open(p, "wb") as f:
            f.write(content if isinstance(content, bytes) else content.encode())
        return p

    selector = file("selector", SELECTOR)
    selector_unit = file("selector.service", SELECTOR_UNIT)
    wants = file("wants.conf", f"[Unit]\nWants=rouge-test-selector.service {' '.join(UNITS)}\n")
    # The console too, for this test only: what is said during a shutdown is
    # read there (the image's /var is in memory).
    env = file("env.conf", "[Service]\nEnvironment=ROUGE_ESP_PIECES_CHOSEN=/run/rouge-test-chosen\n"
               "StandardOutput=journal+console\nStandardError=journal+console\n")
    base = f"/usr/lib/rouge/variants/{VARIANT}"
    units = "/usr/lib/systemd/system"
    files = os.path.join(HERE, "..", "files")
    for name in "ABC":
        data = stand_in(name)
        manifest = file(f"manifest-{name}.toml",
                        f'format = 1\n\n[[piece]]\nclass = "bundle"\nfolder = "{FOLDER}"\nfile = "bundle.bin"\n'
                        f'size = {len(data)}\nsha256 = "{hashlib.sha256(data).hexdigest()}"\n')
        args = [sys.executable, os.path.join(HERE, "make-variant.py"), src, os.path.join(dst, "p" + name.lower()),
                "--mkdir", "/usr/lib/rouge/variants", "755", "--mkdir", base, "755", "--mkdir", base + "/esp", "755",
                "--add", base + "/esp/manifest.toml", "644", manifest,
                "--add", base + "/esp/bundle.bin", "644", file(f"bundle-{name}", data),
                "--mkdir", GATED, "755", "--add", f"{GATED}/60-test.conf", "644", env,
                "--add", "/usr/libexec/rouge-test-selector", "755", selector,
                "--add", units + "/rouge-test-selector.service", "644", selector_unit,
                "--mkdir", units + "/multi-user.target.d", "755",
                "--add", units + "/multi-user.target.d/50-rouge-test.conf", "644", wants]
        for path, (mode, source) in INSTALLED.items():
            args += ["--add", path, mode, os.path.join(files, source)]
        for u in UNITS:
            args += ["--mkdir", f"{units}/{u}.d", "755", "--add", f"{units}/{u}.d/50-test.conf", "644", env]
        subprocess.run(args, check=True)
    shutil.rmtree(work)


class Machine:
    """One VM on one disk overlay, with a variable store and a TPM that
    outlive QEMU, so that it can lose power and start again."""

    def __init__(self, tid):
        self.disk = os.path.join(A.work, f"{tid}.qcow2")
        fmt = "qcow2" if A.disk.endswith(".qcow2") else "raw"
        subprocess.run(["qemu-img", "create", "-q", "-f", "qcow2", "-F", fmt, "-b", os.path.abspath(A.disk), self.disk],
                       check=True)
        self.log = os.path.join(A.out, f"serial-{tid}.log")
        self.vars = os.path.join(A.work, f"vars-{tid}.fd")
        shutil.copyfile(A.vars_template, self.vars)
        self.tpm = os.path.join(A.work, f"tpm-{tid}")
        self.vm = None

    def start(self):
        self.vm = vmtest.VM(self.disk, self.log, arch=A.arch, accel=A.accel, vars_file=self.vars, code=A.code,
                            secure_boot=A.secure_boot, tpm_dir=self.tpm, memory=4096)
        self.vm.start()
        self.vm.login(400)
        settle(self.vm)
        return self.vm

    def cut(self):
        self.vm.power_cut()

    def stop(self):
        if self.vm:
            self.vm.stop()


def settle(v):
    """The start over, our confirming unit ended."""
    v.run("systemctl is-system-running --wait >/dev/null 2>&1; true", timeout=300)


def restart(m, v, wait_for=None, timeout=600):
    """Restart the VM; the console text of the shutdown and the next start
    (or, with WAIT_FOR, up to that pattern, without a login)."""
    mk = v.mark()
    v.send("\nsystemctl reboot\n")
    if wait_for:
        p, _ = v.wait(wait_for, timeout, since=mk)
        return v.text()[mk:], p is not None
    # login() looks from the start of the console: wait for this start's
    # login first, or it answers at once from the last one.
    p, _ = v.wait([r"\(automatic login\)", r"login: root"], timeout, since=mk)
    if p is None:
        raise vmtest.Timeout("no login after the restart")
    v.login(60)
    settle(v)
    return v.text()[mk:], True


def state(v):
    """(the image running, {number: (image whose bundle it is, pending)}) from
    the partition; a file that is not a whole stand-in shows as "torn"."""
    _, run = v.run(f"head -c 64 /usr/lib/rouge/variants/{VARIANT}/esp/bundle.bin; echo")
    image = re.search(r"of image ([ABC])", run)
    _, out = v.run(f"ls /boot >/dev/null; cd /boot/{FOLDER} 2>/dev/null && for f in *; do "
                   "echo \"$f $(sha256sum \"$f\" | cut -c1-16)\"; done; cd /")
    names = dict(re.findall(r"^(\S+) ([0-9a-f]{16})$", out, re.M))
    known = {h16(n): n for n in "ABC"}
    got = {}
    for name, h in names.items():
        if found := re.fullmatch(r"boot-(\d+)-([0-9a-f]{16})\.bin", name):
            seq = int(found[1])
            got[seq] = (known.get(h, "torn") if h == found[2] else "torn", f"pending-{seq}" in names)
    for name in names:
        if name.startswith("pending-") and int(name[8:]) not in got:
            got[int(name[8:])] = ("no file", True)
    return image[1] if image else None, got


def ours_log(v):
    _, out = v.run(f"journalctl -b -o cat --no-pager -u {' -u '.join(UNITS)} -u rouge-test-selector.service | tail -30")
    return out


def lines(text):
    return "\n".join(l for l in text.splitlines() if "esp-pieces" in l or "inalize" in l)


def switch(v, tag):
    registry = f"10.0.2.2:{A.port}"
    v.run("mkdir -p /etc/containers/registries.conf.d && printf '[[registry]]\\nlocation = \"%s\"\\n"
          f"insecure = true\\n' {registry} > /etc/containers/registries.conf.d/50-rouge-test.conf")
    rc, out = v.run(f"bootc switch {registry}/rouge-test:{tag} 2>&1 | tail -4; echo rc=${{PIPESTATUS[0]}}",
                    timeout=1800)
    return "rc=0" in out, out


def t_bundle():
    """E: the bundle through an update, a rollback, a skipped try, no room
    and a power cut, on one machine."""
    m = Machine("E-bundle")
    ev, ok = [], True

    def step(name, cond, detail):
        nonlocal ok
        ok &= bool(cond)
        ev.append(f"--- {name}: {'ok' if cond else 'FAIL'}\n{detail}")
        print(f"  {name}: {'ok' if cond else 'FAIL'}", flush=True)

    def errors(v):
        v.run("echo 1 > /boot/rouge-test-errors && sync")

    try:
        v = m.start()
        # The installer's part (not built): the first bundle.
        v.run(f"{TOOL} put /usr/lib/rouge/variants/{VARIANT}/esp/bundle.bin {FOLDER}", check=True)
        _, verify = v.run(f"systemd-analyze verify {' '.join(UNITS)} multi-user.target boot-complete.target 2>&1")
        text, _ = restart(m, v)
        st = state(v)
        _, cycles = v.run("journalctl -b --no-pager | grep -ci 'ordering cycle'")
        _, order = v.run("systemctl show -p ActiveEnterTimestampMonotonic --value boot-complete.target "
                         "multi-user.target; systemctl show -p ExecMainStartTimestampMonotonic --value "
                         "rouge-esp-pieces-confirm.service")
        times = [int(x) for x in re.findall(r"^\d+$", order, re.M)]
        _, result = v.run("systemctl show -p Result --value rouge-esp-pieces-confirm.service")
        # The check of the partition (systemd-fsck@, pulled in with /boot).
        _, checked = v.run("systemctl show -p ExecMainExitTimestampMonotonic --value "
                           "$(systemctl list-units --all --plain --no-legend 'systemd-fsck@*' | cut -d' ' -f1)")
        checked = [int(x) for x in re.findall(r"^\d+$", checked, re.M)]
        step("E1 A installed: its bundle is number 1, confirmed; the confirming unit ran after "
             "boot-complete.target and multi-user.target; no ordering cycle",
             st == ("A", {1: ("A", False)}) and cycles.strip() == "0" and "cycle" not in verify
             and len(times) == 3 and 0 < max(times[:2]) <= times[2] and result.strip() == "success"
             and checked and 0 < max(checked) <= times[2],
             f"partition checked at {checked}; result {result}; state {st}\nsystemd-analyze verify: {verify or '(nothing)'}\ncycles: {cycles}; times {times}\n"
             f"{ours_log(v)}")

        # /boot goes when idle (two minutes, boot.automount): that must not
        # stop our unit, whose stop is the write.
        count = "journalctl -b -o cat --no-pager -u rouge-esp-pieces.service | grep -c 'esp-pieces:'"
        _, was = v.run(count)
        _, out = v.run("ls /boot >/dev/null; systemctl stop boot.mount; echo rc=$?; sleep 2; "
                       "systemctl is-active boot.mount; systemctl is-active rouge-esp-pieces.service")
        _, now = v.run(count)
        step("E1b boot.mount stopped, as when idle: our unit stays active and writes nothing",
             "rc=0" in out and out.split()[-2:] == ["inactive", "active"] and was == now and state(v) == st,
             f"{out}\nlines of the program before {was}, after {now}")

        took, out = switch(v, "pb")
        before = state(v)
        v.run("mkdir -p /run/systemd/journald.conf.d && printf '[Journal]\\nForwardToConsole=yes\\n"
              "MaxLevelConsole=info\\n' > /run/systemd/journald.conf.d/50-test.conf && "
              "systemctl restart systemd-journald")
        text, _ = restart(m, v)
        st = state(v)
        shut = lines(text).splitlines()
        wrote = next((i for i, l in enumerate(shut) if "wrote boot bundle 2" in l), None)
        finalize = next((i for i, l in enumerate(shut) if re.search(r"Stopping.*[Ff]inalize", l)), None)
        step("E2 update to B: nothing written at staging; at shutdown B's bundle before bootc's finalize; "
             "started and confirmed, A's stays",
             took and before == ("A", {1: ("A", False)}) and st == ("B", {1: ("A", False), 2: ("B", False)})
             and wrote is not None and finalize is not None and wrote < finalize,
             f"switch: {out}\nstaged: {before}\nafter the restart {st}\nconsole:\n{lines(text)}\n{ours_log(v)}")

        def started():
            return v.run("od -An -tu1 /run/rouge-test-chosen/rouge,stage2-seq")[1].split()[-1:]

        def rouge_update(arg):
            # The stand-in's /chosen for the tool rouge-update calls, as the units
            # have it: without it the tool sees no selector here.
            rc, out = v.run(f"ROUGE_ESP_PIECES_CHOSEN=/run/rouge-test-chosen rouge-update {arg} 2>&1", timeout=900)
            return rc == 0, out

        went, out = rouge_update("back")
        text, _ = restart(m, v)
        st, chose = state(v), started()
        step("E3 `rouge-update back` to A: it started on B's bundle, which is then deleted",
             went and st == ("A", {1: ("A", False)}) and chose == ["2"],
             f"{out}\nstate {st}; started {chose}\n{ours_log(v)}")

        went, out = rouge_update("--again")
        ready = state(v)
        text, _ = restart(m, v)
        st, chose = state(v), started()
        step("E4 `rouge-update --again`: B's bundle made ready before the switch, and B starts on it",
             went and ready == ("A", {1: ("A", False), 3: ("B", True)}) and st == ("B", {1: ("A", False), 3: ("B", False)})
             and chose == ["3"], f"{out}\nbefore the restart {ready}\nafter it {st}; started {chose}\n{ours_log(v)}")

        # No room for a new bundle: C's, with the partition filled.
        took, out = switch(v, "pc")
        v.run("ls /boot >/dev/null; dd if=/dev/zero of=/boot/rouge-test-filler bs=1M count=$(( "
              "$(df --output=avail -B1M /boot | tail -1) - 1 )) status=none && sync", timeout=900, check=True)
        _, free = v.run("df -h /boot")
        text, _ = restart(m, v)
        st = state(v)
        _, status = v.run("rouge-update status 2>&1")
        step("E5 no room for C's bundle: nothing changed, the update is held back, status says why",
             took and st == ("B", {1: ("A", False), 3: ("B", False)}) and "held back" in lines(text)
             and "not enough room" in status,
             f"switch: {out}\n{free}\nafter the restart {st}\n{status}\nconsole:\n{lines(text)}")
        v.run("rm /boot/rouge-test-filler; sync")

        # A power cut between our write and bootc's finalize.
        took, out = switch(v, "pc")
        v.run("mkdir -p /run/systemd/system/rouge-esp-pieces.service.d && printf '[Service]\\nExecStopPost="
              "/bin/sh -c \"echo ESP-PIECES-PAUSE-$((40+2)) > /dev/console; sleep 600\"\\nTimeoutStopSec=15min\\n' "
              "> /run/systemd/system/rouge-esp-pieces.service.d/70-pause.conf && systemctl daemon-reload", check=True)
        text, paused = restart(m, v, wait_for=r"ESP-PIECES-PAUSE-42")
        m.cut()
        v = m.start()
        st = state(v)
        log = ours_log(v)
        step("E6 a cut after our write, before finalize: B runs, started on C's bundle, which is then deleted",
             took and paused and st == ("B", {3: ("B", False)}) and "started 4," in log,
             f"switch: {out}\nshutdown console:\n{lines(text)}\nafter the cut {st}\n{log}")

        took, out = switch(v, "pc")
        restart(m, v)
        st = state(v)
        step("E7 the update to C again, with room: C runs on its bundle, confirmed",
             took and st == ("C", {3: ("B", False), 5: ("C", False)}),
             f"switch: {out}\nafter the restart {st}\n{ours_log(v)}")

        # A bundle that does not start, on a real update (C to A): the
        # selector skips it at its first start and at the second.
        took, out = switch(v, "pa")
        v.run("mkdir -p /run/systemd/system/rouge-esp-pieces.service.d && printf '[Service]\\nExecStopPost="
              "/bin/sh -c \"echo 1 > /boot/rouge-test-errors; sync\"\\n' "
              "> /run/systemd/system/rouge-esp-pieces.service.d/60-errors.conf && systemctl daemon-reload", check=True)
        restart(m, v)
        first = state(v)
        errors(v)
        restart(m, v)
        st = state(v)
        _, status = v.run("rouge-update status 2>&1")
        step("E8 an update whose bundle does not start: written once more, then given up, and status says so",
             took and first == ("A", {5: ("C", False), 7: ("A", True)}) and st == ("A", {5: ("C", False)})
             and "did not start twice" in status,
             f"switch: {out}\nafter the first try {first}\nafter the second {st}\n{status}\n{ours_log(v)}")

        # The next update, then an older version again: C's image is no longer
        # on the disk and its bundle still is, under a lower number than the
        # one that started.
        took, out = switch(v, "pb")
        restart(m, v)
        st = state(v)
        step("E9 the update after it: B runs on its bundle, confirmed",
             took and st == ("B", {5: ("C", False), 8: ("B", False)}), f"switch: {out}\nafter the restart {st}\n{ours_log(v)}")

        took, out = switch(v, "pc")
        text, _ = restart(m, v)
        st = state(v)
        log = ours_log(v)
        step("E10 C installed again over B: nothing is deleted at shutdown; C starts on B's bundle, then it is deleted",
             took and "nothing is deleted until" in lines(text) and "started 8," in log
             and st == ("C", {5: ("C", False)}), f"switch: {out}\nshutdown console:\n{lines(text)}\nafter the restart {st}\n{log}")

        # To A: B is the version kept to go back to, which bootc refuses.
        v.run("systemctl stop rouge-esp-pieces.service", check=True)
        took, out = switch(v, "pa")
        text, _ = restart(m, v)
        st = state(v)
        step("E11 our unit stopped by hand, then an update: bootc's last step does not run",
             took and "is held back" in lines(text) and st == ("C", {5: ("C", False)}),
             f"switch: {out}\nshutdown console:\n{lines(text)}\nafter the restart {st}\n{ours_log(v)}")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record("E-bundle", "A new boot bundle follows an update: tried, confirmed or given up",
           "E1 to E11 each as titled", "pass" if ok else "fail", "\n".join(ev))


def make_stand_ins(v):
    """Bundles A and B in the guest's memory (/run), as files the tool reads."""
    for n in "AB":
        v.run(f"python3 -c 'import sys; l=b\"stand-in boot bundle of image {n}\\n\"; "
              f"sys.stdout.buffer.write((l*({BUNDLE_SIZE}//len(l)+1))[:{BUNDLE_SIZE}])' > /run/bundle-{n}", check=True)


def fsck_harmed(fsck, marked):
    """Whether the check at start changed anything but a bundle that was being
    written (one with its marker): without the sync flag a cut can leave such
    a file's size on the disk before its clusters, and it is refused by its
    name anyway."""
    if "share clusters" in fsck:
        return True
    for path, what in re.findall(r"(?m)^(/\S+)\n((?:  .*(?:\n|$))+)", fsck):
        if re.search(r"Truncat|free cluster", what):
            m = re.fullmatch(rf"/{CUT_FOLDER}/boot-(\d+)-[0-9a-f]{{16}}\.bin", path)
            if not m or int(m[1]) not in marked:
                return True
    return False


def t_cuts():
    """C: the write under power cuts."""
    tid = "C-cuts"
    rnd = random.Random(A.seed)
    known = {h16(n): n for n in "AB"}
    m = Machine(tid)
    ev, ok, rows = [f"seed {A.seed}; bundle {BUNDLE_SIZE} bytes"], True, []
    put = lambda p: f"{TOOL} put /run/bundle-{p} {CUT_FOLDER}"
    look = (f"cd /boot/{CUT_FOLDER} && for f in *; do echo \"$f $(sha256sum \"$f\" | cut -c1-16)\"; done; cd /")
    try:
        v = m.start()
        make_stand_ins(v)
        _, out = v.run(f"{put('A')} 2>&1", check=True)
        ev.append(f"first write:\n{out}")
        # The numbers this test knows to be confirmed: `put` said so.
        confirmed_said = {int(n) for n in re.findall(r"confirmed boot bundle (\d+)", out)}
        if not confirmed_said:
            raise vmtest.Timeout(f"the first write named no bundle: {out}")
        for i in range(A.cuts):
            delay = rnd.uniform(1.5, 8.0)
            # The loop prints a line as each write begins; a cut counts only
            # after the first.
            v.send(f"\n(i=0; while :; do i=$((i+1)); p=A; [ $((i % 2)) = 0 ] && p=B; echo BEG\"\"IN $i; "
                   f"{TOOL} put /run/bundle-$p {CUT_FOLDER} 2>/run/put.err || "
                   f"{{ echo LOOP\"\"FAIL; cat /run/put.err; break; }}; done) &\n")
            mk = v.mark()
            p, _ = v.wait(r"BEGIN \d+", 60, since=mk)
            time.sleep(delay)
            seen = v.text()[mk:]
            loops = re.findall(r"BEGIN (\d+)", seen)
            failed = "LOOPFAIL" in seen
            m.cut()
            v_seen = v.text()[mk:]
            v = m.start()
            make_stand_ins(v)
            # Reading /boot mounts it, which checks it first.
            _, got = v.run(f"ls /boot >/dev/null; {look}")
            _, fsck = v.run("journalctl -b -o cat -t systemd-fsck --no-pager | grep -v '^fsck.fat'")
            checked = re.search(r"\d+ files, \d+/\d+ clusters", fsck)
            names = dict(re.findall(r"^(\S+) ([0-9a-f]{16})$", got, re.M))
            files = {int(x[1]): (x[2] == h and h in known) for n, h in names.items()
                     if (x := re.fullmatch(r"boot-(\d+)-([0-9a-f]{16})\.bin", n))}
            marked = {int(n[8:]) for n in names if n.startswith("pending-")}
            confirmed = [n for n, good in files.items() if good and n not in marked]
            confirmed_said |= {int(n) for n in re.findall(r"confirmed boot bundle (\d+)", v_seen)}
            # Whole and unmarked, never said confirmed, and older than one
            # that was: it lost its marker. A newer one is the write the cut
            # caught between its confirming and its line.
            bare = [n for n in confirmed if n not in confirmed_said and n < max(confirmed_said)]
            held = [n for n in confirmed if n in confirmed_said or n > max(confirmed_said)]
            confirmed_said |= set(held)
            untried_bare = [n for n, good in files.items() if not good and n not in marked]
            bad_fsck = fsck_harmed(fsck, marked)
            good = bool(held and loops and checked) and not bare and not untried_bare and not bad_fsck and not failed
            ok &= good
            shortened = re.findall(r"(?m)^(/\S+)\n(?:  .*\n)*?  .*Truncat", fsck + "\n")
            rows.append({"shortened": shortened, "cut": i + 1, "after_s": round(delay, 2), "writes_begun": int(loops[-1]) if loops else 0,
                         "confirmed": confirmed, "lost_marker": bare, "fsck_harmed": bad_fsck, "loop_failed": failed})
            print(f"  cut {i + 1}: {'ok' if good else 'FAIL'}; shortened {shortened or 'nothing'}", flush=True)
            ev.append(f"cut {i + 1} after {delay:.2f} s ({rows[-1]['writes_begun']} writes begun)"
                      f"{'' if good else '  <-- FAIL'}\n  fsck at start: {fsck.strip() or '(nothing)'}\n{got}"
                      + (f"\n  the loop failed before the cut:\n{seen}" if failed else ""))
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, f"Writing a bundle under {A.cuts} power cuts",
           "After each cut the partition holds a whole confirmed bundle, no torn file stands without a marker, "
           "and its check at start changed no bundle but one still marked", "pass" if ok else "fail", "\n".join(ev), cuts=rows)


def main():
    global A
    if sys.argv[1:2] == ["images"]:
        make_images(sys.argv[2], sys.argv[3])
        return
    ap = argparse.ArgumentParser()
    ap.add_argument("--disk", required=True)
    ap.add_argument("--layout", required=True, help="the registry's OCI layout, with pa, pb and pc")
    ap.add_argument("--out", required=True)
    ap.add_argument("--keys")
    ap.add_argument("--arch", default="x86_64")
    ap.add_argument("--accel", default="kvm")
    ap.add_argument("--code")
    ap.add_argument("--vars")
    ap.add_argument("--cuts", type=int, default=5)
    ap.add_argument("--only", default="EC")
    ap.add_argument("--seed", type=int, default=int(time.time()))
    ap.add_argument("--work-dir", default="/var/tmp")
    ap.add_argument("--port", type=int, default=5000, help="the registry's (a Mac has 5000 taken)")
    A = ap.parse_args()
    os.makedirs(A.out, exist_ok=True)
    A.work = tempfile.mkdtemp(prefix="rouge-esp-", dir=A.work_dir)
    A.secure_boot = bool(A.keys)
    if A.secure_boot:
        A.code, _ = vmtest.firmware_x86(True)
        A.vars_template = vmtest.enrolled_vars(A.keys, os.path.join(A.work, "vars-enrolled.fd"))
    else:
        if not (A.code and A.vars):
            ap.error("--code and --vars without --keys")
        A.vars_template = A.vars
    reg = subprocess.Popen([sys.executable, os.path.join(HERE, "oci-registry.py"), "--layout", A.layout,
                            "--port", str(A.port), "--log", os.path.join(A.out, "registry-log.jsonl")])
    try:
        time.sleep(1)
        if "E" in A.only:
            t_bundle()
        if "C" in A.only and A.cuts:
            t_cuts()
    finally:
        reg.terminate()
        shutil.rmtree(A.work, ignore_errors=True)
    if not RESULTS:
        sys.exit(f"no test chosen (--only {A.only!r}, --cuts {A.cuts})")
    bad = [r for r in RESULTS if r["result"] != "pass"]
    print(f"{len(RESULTS)} results, {len(bad)} failed")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
