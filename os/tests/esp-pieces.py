#!/usr/bin/env python3
"""A hardware variant's boot pieces on the EFI partition (task T261), tested
in a VM booted from an installed TEST image:

  C (cuts)  the write protocol of /usr/libexec/rouge/esp-pieces under power
            cuts: the tool replaces a stand-in piece over and over (pieces A
            and B in turn); QEMU is killed at a random moment; at the next
            start the piece on the partition must be A or B whole, and the
            partition's check at start (systemd-fsck, fsck.fat -a) must not
            have truncated anything. --cuts N cuts (CI runs a few; the long
            loop is run by hand with a larger N).

Run as root, with QEMU and swtpm (as os/tests/updates.py). x86_64 under KVM
with Secure Boot and our test keys (--keys), or aarch64 on a Mac under HVF
without Secure Boot (--arch aarch64 --accel hvf --code EDK2_CODE --vars VARS).

    os/tests/esp-pieces.py --disk A.raw --out OUTDIR [--keys KEYDIR]
        [--arch aarch64 --accel hvf --code F --vars F] [--cuts N] [--seed S]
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
PIECE = "rouge-test/piece.bin"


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


def stand_in(name, size):
    """The stand-in piece of image NAME: its name, repeated, SIZE bytes."""
    line = f"stand-in boot piece of image {name}\n".encode()
    return (line * (size // len(line) + 1))[:size]


class Machine:
    """One VM on one disk overlay, with a variable store and a TPM that
    outlive QEMU, so that it can lose power and start again."""

    def __init__(self, tid):
        self.tid = tid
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
        if A.tool_file:
            upload_tool(self.vm)
        return self.vm

    def cut(self):
        self.vm.power_cut()

    def stop(self):
        if self.vm:
            self.vm.stop()


def upload_tool(v):
    """--tool-file: the tool under test put in the guest's /run, for a run
    against an image that does not carry it yet (by hand on a Mac)."""
    import base64
    data = base64.b64encode(open(A.tool_file, "rb").read()).decode()
    v.run("rm -f /run/esp-pieces.b64", check=True)
    for i in range(0, len(data), 900):
        v.run(f"echo {data[i:i + 900]} >> /run/esp-pieces.b64", check=True)
    v.run(f"base64 -d /run/esp-pieces.b64 > {TOOL} && chmod 755 {TOOL}", check=True)


def make_pieces(v):
    """Pieces A and B in the guest's memory (/run), as files the tool reads."""
    for n in "AB":
        v.run(f"python3 -c 'import sys; l=b\"stand-in boot piece of image {n}\\n\"; "
              f"sys.stdout.buffer.write((l*({A.piece_size}//len(l)+1))[:{A.piece_size}])' > /run/piece-{n}", check=True)


def t_cuts():
    """C: the write protocol under power cuts."""
    tid = "C-cuts"
    rnd = random.Random(A.seed)
    want = {hashlib.sha256(stand_in(n, A.piece_size)).hexdigest(): n for n in "AB"}
    m = Machine(tid)
    ev, ok, rows = [f"seed {A.seed}; piece {A.piece_size} bytes; A {min(want, key=want.get)[:12]}, "
                    f"B {max(want, key=want.get)[:12]}"], True, []
    try:
        v = m.start()
        make_pieces(v)
        rc, out = v.run(f"{TOOL} put /run/piece-A {PIECE} 2>&1; ls -fla /boot/{os.path.dirname(PIECE)}")
        ev.append(f"first write (rc {rc}):\n{out}")
        ok &= rc == 0
        for i in range(A.cuts):
            delay = rnd.uniform(1.5, 8.0)
            # The loop prints a line every 10 replacements, on the console.
            v.send(f"\n(i=0; while :; do i=$((i+1)); p=A; [ $((i % 2)) = 0 ] && p=B; "
                   f"{TOOL} put /run/piece-$p {PIECE} >/dev/null 2>/run/put.err || {{ echo LOOPFAIL; cat /run/put.err; break; }}; "
                   f"[ $((i % 10)) = 0 ] && echo LOOP $i; done) &\n")
            mk = v.mark()
            time.sleep(delay)
            with v.lock:
                seen = v.buf[mk:].decode("utf-8", "replace")
            loops = re.findall(r"LOOP (\d+)", seen)
            failed = "LOOPFAIL" in seen
            m.cut()
            v = m.start()
            make_pieces(v)
            _, fsck = v.run("journalctl -b -o cat -t systemd-fsck --no-pager | grep -v '^fsck.fat'")
            _, got = v.run(f"sha256sum /boot/{PIECE} | cut -c1-64; ls -fla /boot/{os.path.dirname(PIECE)}")
            h = got.splitlines()[0].strip() if got else ""
            bad_fsck = re.search(r"Truncat|share clusters|Contains a free cluster", fsck)
            good = h in want and not bad_fsck and not failed
            ok &= good
            row = {"cut": i + 1, "after_s": round(delay, 2), "replacements_before": int(loops[-1]) if loops else 0,
                   "piece": want.get(h, f"NEITHER ({h[:12]})"), "fsck_truncated": bool(bad_fsck), "loop_failed": failed}
            rows.append(row)
            ev.append(f"cut {i + 1} after {delay:.2f} s ({row['replacements_before']}+ replacements): piece "
                      f"{row['piece']}{'' if good else '  <-- FAIL'}\n  fsck at start: {fsck.strip() or '(nothing)'}\n  {got}"
                      + (f"\n  the loop failed before the cut:\n{seen}" if failed else ""))
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, f"The write protocol under {A.cuts} power cuts",
           "After each cut the piece on the EFI partition is A or B whole, and the check of the partition at "
           "start truncated nothing", "pass" if ok else "fail", "\n".join(ev), cuts=rows)


def main():
    global A
    ap = argparse.ArgumentParser()
    ap.add_argument("--disk", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--keys")
    ap.add_argument("--arch", default="x86_64")
    ap.add_argument("--accel", default="kvm")
    ap.add_argument("--code")
    ap.add_argument("--vars")
    ap.add_argument("--cuts", type=int, default=5)
    ap.add_argument("--seed", type=int, default=int(time.time()))
    ap.add_argument("--piece-size", type=int, default=14 << 20)
    ap.add_argument("--work-dir", default="/var/tmp")
    ap.add_argument("--tool-file", help="put this file in the guest as the tool (an image without it)")
    A = ap.parse_args()
    if A.tool_file:
        global TOOL
        TOOL = "/run/esp-pieces"
    os.makedirs(A.out, exist_ok=True)
    os.makedirs(A.work_dir, exist_ok=True)
    A.work = tempfile.mkdtemp(prefix="rouge-esp-", dir=A.work_dir)
    A.secure_boot = bool(A.keys)
    if A.secure_boot:
        A.code, _ = vmtest.firmware_x86(True)
        A.vars_template = vmtest.enrolled_vars(A.keys, os.path.join(A.work, "vars-enrolled.fd"))
    else:
        if not (A.code and A.vars):
            ap.error("--code and --vars without --keys")
        A.vars_template = A.vars
    try:
        if A.cuts:
            t_cuts()
    finally:
        shutil.rmtree(A.work, ignore_errors=True)
    bad = [r for r in RESULTS if r["result"] != "pass"]
    print(f"{len(RESULTS)} results, {len(bad)} failed")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
