#!/usr/bin/env python3
"""A trial of T3000, not a test and not to land: start one installed disk again
and again, as updates part K does (power cuts and restarts, the test account
signing in), and say at each start whether the users' mounts were made, with
the journal of the failed start when one was not.

    sudo python3 -I os/tests/t3000-repeat.py DISK KEYS OUT --minutes N --seed N [--prove N]

PROVE: the first N starts of each machine are given a drop-in that makes the
@homes mount fail, so that the loop is seen to report a failure."""
import argparse
import base64
import os
import random
import shutil
import subprocess
import sys
import threading
import time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.realpath(__file__)), "..", "tools"))
import vmtest  # noqa: E402

p = argparse.ArgumentParser()
p.add_argument("disk")
p.add_argument("keys")
p.add_argument("out")
p.add_argument("--minutes", type=float, default=30)
p.add_argument("--machines", type=int, default=2)
p.add_argument("--seed", type=int, default=1)
p.add_argument("--prove", type=int, default=2)
p.add_argument("--stop-after", type=int, default=4, help="real failures after which to stop")
A = p.parse_args()
os.makedirs(A.out, exist_ok=True)
END = time.time() + A.minutes * 60
LOCK = threading.Lock()
COUNT = {"starts": 0, "failed": 0, "proved": 0, "after_cut": 0, "after_restart": 0, "no_login": 0}

UNITS = "var-lib-rouge-homes.mount var-lib-rouge-machine.mount home.mount rouge-accounts.service"
QUERY = (f"systemctl show -p Id -p ActiveState -p Result {UNITS} | tr '\\n' ' '; echo; "
         "echo FAILED: $(systemctl list-units --state=failed --plain --no-legend | cut -d' ' -f1)")
# What a failed start is asked.
MORE = ("journalctl -b -o short-monotonic --no-pager -u var-lib-rouge-homes.mount -u var-lib-rouge-machine.mount "
        "-u home.mount | tail -n 40; echo ----; "
        "journalctl -b -o short-monotonic --no-pager | grep -iE 'mount|homes|btrfs|rouge-data|rouge-test-gpu|failed' "
        "| grep -v ' audit' | head -n 150; echo ----; "
        "systemctl show -p Result -p ExecMainStatus -p ExecMainCode -p ControlGroup -p StateChangeTimestampMonotonic "
        "var-lib-rouge-homes.mount; grep -E ' /var(/lib/rouge[^ ]*)? | /home ' /proc/self/mountinfo")


def b64(s):
    return base64.b64encode(s.encode()).decode()


def say(s):
    with LOCK:
        print(s, flush=True)


def qcow(name):
    path = os.path.join(A.out, f"{name}.qcow2")
    subprocess.run(["qemu-img", "create", "-q", "-f", "qcow2", "-F", "raw", "-b", os.path.abspath(A.disk), path], check=True)
    return path


def machine(k):
    rnd = random.Random(A.seed * 100 + k)
    name = f"m{k}"
    work = os.path.join(A.out, name)
    os.makedirs(work, exist_ok=True)
    keyfile = os.path.join(work, "id")
    subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "trial", "-f", keyfile], check=True)
    pub = open(keyfile + ".pub").read()
    disk = qcow(name)
    vars_file = os.path.join(work, "vars.fd")
    vmtest.enrolled_vars(A.keys, vars_file)
    code, _ = vmtest.firmware_x86(True)
    base = ["-smbios", "type=11,value=io.systemd.credential.binary:ssh.authorized_keys.root=" + b64(pub)]
    broken = ["-smbios", "type=11,value=io.systemd.credential.binary:systemd.unit-dropin.var-lib-rouge-homes.mount="
              + b64("[Mount]\nOptions=subvol=@t3000-missing,nodev,nosuid,noexec\n")]
    log = os.path.join(A.out, f"serial-{name}.log")
    vm, n, how, real = None, 0, "first", 0
    while time.time() < END:
        n += 1
        proving = n <= A.prove
        if vm is None:
            open(log, "wb").close()
            vm = vmtest.VM(disk, log, vars_file=vars_file, code=code, secure_boot=True,
                           tpm_dir=os.path.join(work, "tpm"), memory=4096,
                           extra_args=base + (broken if proving else []))
            vm.start()
            since = 0
        t0 = time.time()
        try:
            if since:
                pat, _ = vm.wait([vmtest.LOGIN], 300, since=since)
                if pat is None:
                    raise vmtest.Timeout("no login after the restart")
                # login() looks from the start of the console.
                with vm.lock:
                    vm.buf = vm.buf[since:]
            vm.login(300)
            _, out = vm.run(QUERY, timeout=120)
        except Exception as e:  # noqa: BLE001
            with LOCK:
                COUNT["no_login"] += 1
            say(f"{name} start {n} ({how}): NO ANSWER: {e!r}; console: {' '.join(vm.text()[-1500:].split())}")
            shutil.copyfile(log, os.path.join(A.out, f"serial-{name}-noanswer-{n}.log"))
            vm.stop()
            vm, since = None, 0
            vmtest.tidy_vars(vars_file)
            if COUNT["no_login"] >= 5:
                break
            continue
        lines = [l.strip() for l in out.splitlines() if l.strip()]
        flat = " ".join(lines)
        bad = flat.count("Result=success") < 3 or "var-lib-rouge" in flat.split("FAILED:", 1)[-1] \
            or "home.mount" in flat.split("FAILED:", 1)[-1] or flat.count("ActiveState=active") < 3
        with LOCK:
            COUNT["starts"] += 1
            COUNT["after_cut" if how == "cut" else "after_restart"] += 1
            if bad:
                COUNT["proved" if proving else "failed"] += 1
        say(f"{name} start {n} ({how}{', broken on purpose' if proving else ''}) {time.time() - t0:.0f}s "
            f"{'MOUNT-FAILED' if bad else 'ok'} total={COUNT['starts']} failed={COUNT['failed']}"
            + (f"\n{flat}" if bad or n == 1 else ""))
        if bad:
            _, more = vm.run(MORE, timeout=180)
            say(f"===== {name} start {n}: the journal =====\n{more[-30000:]}\n===== end =====")
            open(os.path.join(A.out, f"fail-{name}-{n}.txt"), "w").write(flat + "\n" + more)
            shutil.copyfile(log, os.path.join(A.out, f"serial-{name}-fail-{n}.log"))
            if not proving:
                real += 1
                if real >= A.stop_after:
                    break
        # The end of this start: writes going on, then a power cut, or a restart.
        vm.run("for d in /var/lib/rouge/machine /var/lib/rouge/homes; do "
               "( dd if=/dev/urandom of=$d/t3000.tmp bs=64k count=64 2>/dev/null; sync $d; "
               "mv $d/t3000.tmp $d/t3000 ) & done", timeout=60)
        cut = n == A.prove or rnd.random() < 0.65
        if cut:
            time.sleep(rnd.uniform(0, 6))
            vm.power_cut()
            vm, since, how = None, 0, "cut"
        elif proving:
            vm.poweroff()
            vm, since, how = None, 0, "restart"
        else:
            since, how = vm.mark(), "restart"
            vm.send("\nsystemctl reboot\n")
        if vm is None:
            vmtest.tidy_vars(vars_file)
        elif n % 25 == 0:
            vm.stop()
            vmtest.tidy_vars(vars_file)
            vm, since = None, 0
    if vm:
        vm.stop()


threads = [threading.Thread(target=machine, args=(k,)) for k in range(A.machines)]
for t in threads:
    t.start()
for t in threads:
    t.join()
say(f"TOTAL {COUNT}")
