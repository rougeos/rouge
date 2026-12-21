#!/usr/bin/env python3
"""Update tests through a registry, under QEMU (spec 29).

The installed TEST image (A) boots under Secure Boot with the test keys; the
host serves sealed images from one OCI layout with os/tests/oci-registry.py,
which the VM reaches at 10.0.2.2 through QEMU's user network.

  M (measure)  for each TAG given with --measure: from a fresh copy of A,
               `bootc switch` to the image at TAG; record the bytes received
               on the VM's network card, the bytes the registry sent per blob,
               and the time; restart and check that the new image runs.
  F (failure)  for each TAG given with --fail: run lab/update.sh against the
               VM exactly as on the lab machine (SSH through a forwarded
               port, the key given through SMBIOS as on a dev VM, the console
               typed on through LAB_TYPE only as a fallback, which fails the
               test; the power cut
               through LAB_POWER_CYCLE, which kills QEMU and starts it again
               on the same disk, firmware variables and TPM). The image at
               TAG does not boot. Pass: the script reports the failure and
               the machine runs A again, with nobody involved.
  S (sequence) for each --sequence NAME=TAG,TAG...: from a fresh copy of A,
               `bootc switch` to each image in turn with a restart after
               each, recording what /sysroot/state/deploy holds after every
               switch and restart. Built for the update back to an image a
               machine ran before (spec 08 section 10.1).
  I (install)  with --install: rouge-install (task T214) from A, run as an
               installer, onto blank NVMe disks, typed at its console: its
               refusals (whole-disk hashes unchanged), an install from the
               registry and one offline; each disk then started alone, one
               with Secure Boot on (image, name, key, an update after dev
               has signed in, and back), one with Secure Boot off; both of
               24 GiB, the smallest the command accepts. Needs the tags ours, two and
               follow (= two) in the layout.

Run as root on an x86_64 Linux host with KVM, QEMU, OVMF, swtpm, ssh and
the virt-firmware package (as os/tests/integrity.py).

    os/tests/updates.py --disk A.raw --keys KEYDIR --layout REGISTRY_LAYOUT \
        --out OUTDIR [--measure TAG[,TAG...]] [--fail TAG[,TAG...]] \
        [--sequence NAME=TAG[?][,TAG[?]...]]... [--install]
"""
import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
import vmtest  # noqa: E402

A = None
RESULTS = []
REGISTRY = "10.0.2.2:5000"
SSH_PORT = 2222
# The registry is plain HTTP; the TEST image's /etc is in memory, so this
# lasts until the next boot.
INSECURE = ("mkdir -p /etc/containers/registries.conf.d && printf '[[registry]]\\nlocation = \"%s\"\\ninsecure = true\\n' "
            f"{REGISTRY} > /etc/containers/registries.conf.d/50-rouge-test.conf")


def sh(*cmd, check=True):
    r = subprocess.run(cmd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if check and r.returncode:
        raise RuntimeError(f"{cmd} failed: {r.stdout}")
    return r.stdout


def record(tid, title, criterion, result, evidence, **extra):
    r = {"id": tid, "title": title, "criterion": criterion, "result": result, "evidence": evidence}
    r.update(extra)
    RESULTS.append(r)
    with open(os.path.join(A.out, "results.json"), "w") as f:
        json.dump(RESULTS, f, indent=1)
    # The root's free space right before each update (task T257): recorded,
    # with no threshold yet; the smallest seen leads the summary.
    free = [(b, x["id"]) for x in RESULTS for b in [x.get("root_free_bytes_before")] if isinstance(b, int)]
    with open(os.path.join(A.out, "results.md"), "w") as f:
        if free:
            b, where = min(free)
            f.write(f"Smallest free space on the root right before an update: {b} B ({b / 2**30:.2f} GiB), in {where} "
                    f"(df on /sysroot, {len(free)} cases)\n\n")
        f.write("| Test | Result | What |\n| --- | --- | --- |\n")
        for x in RESULTS:
            f.write(f"| {x['id']} | **{x['result']}** | {x['title']} |\n")
        for x in RESULTS:
            f.write(f"\n### {x['id']}: {x['title']} ({x['result']})\n\n{x['criterion']}\n\n```\n{x['evidence']}\n```\n")
    print(f"[{tid}] {r['result']}: {title}", flush=True)


def overlay(name):
    path = os.path.join(A.work, f"{name}.qcow2")
    if os.path.exists(path):
        os.unlink(path)
    sh("qemu-img", "create", "-q", "-f", "qcow2", "-F", "raw", "-b", os.path.abspath(A.disk), path)
    return path


class Machine:
    """One VM on one disk, with firmware variables and a TPM that outlive
    QEMU, so that it can lose power and start again like a real machine."""

    def __init__(self, tid, disk, extra_args=()):
        self.tid, self.disk = tid, disk
        self.extra_args = list(extra_args)
        # Lines typed on its console through LAB_TYPE since its last power
        # cycle, and before it (typing at a machine hung on a broken image
        # is the script's fallback doing its job; after the cycle the dev
        # image must answer with its own key).
        self.typed = 0
        self.typed_before_cycle = 0
        self.log = os.path.join(A.out, f"serial-{tid}.log")
        if os.path.exists(self.log):
            os.unlink(self.log)
        self.vars = os.path.join(A.work, f"vars-{tid}.fd")
        shutil.copyfile(A.enrolled_vars, self.vars)
        self.tpm = os.path.join(A.work, f"tpm-{tid}")
        shutil.rmtree(self.tpm, ignore_errors=True)
        self.vm = None
        self.starts = 0

    def start(self):
        code, _ = vmtest.firmware_x86(True)
        self.vm = vmtest.VM(self.disk, self.log, vars_file=self.vars, code=code, secure_boot=True,
                            tpm_dir=self.tpm, memory=6144,
                            netdev_opts=f",hostfwd=tcp:127.0.0.1:{SSH_PORT}-:22", extra_args=self.extra_args)
        self.vm.start()
        self.starts += 1
        return self.vm

    def power_cycle(self):
        self.vm.power_cut()
        time.sleep(3)
        self.start()

    def stop(self):
        if self.vm:
            self.vm.stop()


def rx_bytes_cmd():
    return "d=$(ip -4 route show default | awk '{print $5; exit}'); cat /sys/class/net/$d/statistics/rx_bytes"


def registry_since(offset):
    with open(A.reglog) as f:
        f.seek(offset)
        return [json.loads(l) for l in f if l.strip()]


def layout_blobs(tag):
    """The image at TAG in the registry layout: manifest, config, layers."""
    index = json.load(open(os.path.join(A.layout, "index.json")))
    d = [m for m in index["manifests"] if m.get("annotations", {}).get("org.opencontainers.image.ref.name") == tag][0]
    man = json.load(open(os.path.join(A.layout, "blobs", "sha256", d["digest"].split(":")[1])))
    return d["digest"], man


def verity_in(out):
    """The composefs digest printed by a console command: the last run of 64
    to 128 hex digits in its output. The serial console can put a prompt
    ("$ ") or other text on the same line, so the line is not taken whole."""
    found = re.findall(r"(?<![0-9a-f])[0-9a-f]{64,128}(?![0-9a-f])", out or "")
    return found[-1] if found else ""


def booted_digest(v):
    _, out = v.run("bootc status --json | python3 -c 'import json,sys; print(json.load(sys.stdin)[\"status\"][\"booted\"][\"composefs\"][\"verity\"])'")
    return verity_in(out)


def root_free(v):
    """The free space of the root file system in bytes, as `df` reports it for
    /sysroot from the VM's console, right before an update: bootc refuses a
    switch it has no room for (task T257: refused with 2.0 GB available
    against 2.0 GB required on a 16G disk). None when it cannot be read."""
    _, out = v.run("df -B1 --output=avail /sysroot | tail -1")
    found = re.findall(r"^\s*(\d+)\s*$", out or "", re.M)
    return int(found[-1]) if found else None


def free_line(b):
    return f"free on the root before the update: {b} B ({b / 2**30:.2f} GiB)" if b is not None else \
        "free on the root before the update: not read"


def t_measure(tag):
    tid = f"M-{tag}"
    m = Machine(tid, overlay(tid))
    ev, ok, extra = [], True, {}
    v = m.start()
    try:
        v.login(300)
        a = booted_digest(v)
        ev.append(f"A: {a}")
        v.run(INSECURE)
        free = root_free(v)
        ev.append(free_line(free))
        off = os.path.getsize(A.reglog) if os.path.exists(A.reglog) else 0
        _, rx0 = v.run(rx_bytes_cmd())
        t0 = time.time()
        rc, sw = v.run(f"bootc switch {REGISTRY}/rouge-test:{tag} 2>&1 | tail -25; echo rc=${{PIPESTATUS[0]}}", timeout=3600)
        secs = time.time() - t0
        _, rx1 = v.run(rx_bytes_cmd())
        reqs = registry_since(off)
        rx = int(rx1.strip().splitlines()[-1]) - int(rx0.strip().splitlines()[-1])
        sent = sum(r["bytes"] for r in reqs)
        _, man = layout_blobs(tag)
        layer_sizes = {l["digest"]: l["size"] for l in man["layers"]}
        fetched = {r["digest"]: r["bytes"] for r in reqs if r["kind"] == "blob" and r["method"] == "GET"}
        rows = []
        for i, l in enumerate(man["layers"]):
            got = fetched.get(l["digest"], 0)
            rows.append(f"layer {i} {l['digest'][7:19]} {l['size']:>12} B compressed  fetched {got:>12} B")
        total = sum(layer_sizes.values())
        extra = {"tag": tag, "rx_bytes": rx, "registry_bytes": sent, "seconds": round(secs),
                 "root_free_bytes_before": free, "image_compressed_bytes": total, "layers": len(man["layers"]),
                 "layers_fetched": sum(1 for d in layer_sizes if fetched.get(d)),
                 "layer_table": [{"digest": l["digest"], "size": l["size"], "fetched": fetched.get(l["digest"], 0)}
                                 for l in man["layers"]]}
        ev += [f"switch output:\n{sw}", f"switch: {secs:.0f} s; VM received {rx} B ({rx / 2**20:.1f} MiB); "
               f"registry sent {sent} B ({sent / 2**20:.1f} MiB); whole image {total} B ({total / 2**20:.1f} MiB) "
               f"in {len(man['layers'])} layers"] + rows
        ok &= "rc=0" in sw
        _, st = v.run("bootc status --json | python3 -c 'import json,sys; s=json.load(sys.stdin)[\"status\"][\"staged\"]; print(s[\"composefs\"][\"verity\"] if s else \"\")'")
        staged = verity_in(st)
        mk = v.mark()
        v.send("\nsystemctl reboot\n")
        p, _ = v.wait([r"\(automatic login\)"], 400, since=mk)
        if p is None:
            ok = False
            ev.append("no login after the restart")
        else:
            v.login(60)
            b = booted_digest(v)
            ev.append(f"staged {staged}\nbooted after restart {b}")
            ok &= bool(staged) and b == staged and b != a
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, f"Update A -> {tag} through the registry: bytes and time",
           "bootc switch succeeds, the new image runs after a restart; bytes recorded", "pass" if ok else "fail",
           "\n".join(ev), **extra)


# Each folder under /sysroot/state/deploy, with the role bootc gives the
# deployment of that digest, or "UNREFERENCED" when no deployment has it.
STATE_CMD = ("python3 -c 'import json,os,subprocess; "
             "s=json.loads(subprocess.run([\"bootc\",\"status\",\"--json\"],capture_output=True).stdout)[\"status\"]; "
             "r={s[k][\"composefs\"][\"verity\"]: k for k in (\"booted\",\"staged\",\"rollback\") if s.get(k)}; "
             "[print(\"STATE\", n, r.get(n, \"UNREFERENCED\")) for n in sorted(os.listdir(\"/sysroot/state/deploy\"))]'")


def state_deploy(v, names):
    """The folders under state/deploy, one line each: short digest, the
    image it came from (as far as the test knows), and its role."""
    _, out = v.run(STATE_CMD)
    rows = [l.split()[1:] for l in out.splitlines() if l.startswith("STATE ")]
    return "state/deploy: " + "; ".join(f"{d[:12]} ({names.get(d, '?')}, {role})" for d, role in rows), rows


def t_sequence(spec):
    """From a fresh copy of A, `bootc switch` to each image in turn, restarting
    after each, and record what state/deploy holds at every step. A step
    written TAG? is observed only: whether bootc takes it or refuses it is
    recorded, and the sequence goes on from whatever then runs."""
    name, steps = spec.split("=", 1)
    tid = f"S-{name}"
    m = Machine(tid, overlay(tid))
    ev, ok, extra = [], True, {"steps": []}
    v = m.start()
    try:
        v.login(300)
        a = booted_digest(v)
        names = {a: "a"}
        line, _ = state_deploy(v, names)
        ev.append(f"A: {a}\n{line}")
        for step in [s for s in steps.split(",") if s]:
            observe = step.endswith("?")
            tag = step.rstrip("?")
            before = booted_digest(v)
            v.run(INSECURE)
            free = root_free(v)
            if free is not None:
                low = extra.get("root_free_bytes_before")
                extra["root_free_bytes_before"] = free if low is None else min(low, free)
            rc, sw = v.run(f"bootc switch {REGISTRY}/rouge-test:{tag} 2>&1 | tail -15; echo rc=${{PIPESTATUS[0]}}", timeout=3600)
            took = "rc=0" in sw
            line, rows = state_deploy(v, names)
            ev.append(f"--- switch to {tag}: {'staged' if took else 'REFUSED'}; {free_line(free)}\n{sw}\n{line}")
            rec = {"tag": tag, "observe_only": observe, "switch_ok": took, "switch_output": sw,
                   "root_free_bytes_before": free, "state_after_switch": rows}
            if not took:
                extra["steps"].append(rec)
                if not observe:
                    ok = False
                    break
                continue
            _, st = v.run("bootc status --json | python3 -c 'import json,sys; s=json.load(sys.stdin)[\"status\"][\"staged\"]; print(s[\"composefs\"][\"verity\"] if s else \"\")'")
            staged = verity_in(st)
            names.setdefault(staged, tag)
            mk = v.mark()
            v.send("\nsystemctl reboot\n")
            p, _ = v.wait([r"\(automatic login\)"], 400, since=mk)
            if p is None:
                ev.append("no login after the restart")
                ok = False
                extra["steps"].append(rec)
                break
            v.login(60)
            b = booted_digest(v)
            line, rows = state_deploy(v, names)
            ev.append(f"restart: booted {b[:12]} ({names.get(b, '?')}), was {before[:12]}\n{line}")
            rec.update(staged=staged, booted=b, state_after_restart=rows)
            extra["steps"].append(rec)
            if b != staged:
                ok = False
                break
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, f"Updates in sequence from A: {steps.replace(',', ', ')}",
           "Each switch stages and the image it staged runs after a restart (steps marked ? are only observed); "
           "state/deploy recorded after each switch and restart", "pass" if ok else "fail", "\n".join(ev), **extra)


def control(machine, ctl, stop):
    """Serve LAB_TYPE and LAB_POWER_CYCLE requests from lab/update.sh."""
    while not stop.is_set():
        for name in sorted(os.listdir(ctl)):
            p = os.path.join(ctl, name)
            if name.startswith("type."):
                line = open(p).read().rstrip("\n")
                os.unlink(p)
                machine.typed += 1
                try:
                    machine.vm.send("\n" + line + "\n")
                except OSError as e:
                    print(f"type failed: {e}", flush=True)
            elif name == "power":
                print(f"[{machine.tid}] power cut and restore at {time.strftime('%H:%M:%S')}", flush=True)
                machine.power_cycle()
                machine.typed_before_cycle += machine.typed
                machine.typed = 0
                os.unlink(p)
        time.sleep(0.5)


def t_fail(tag):
    tid = f"F-{tag}"
    ctl = tempfile.mkdtemp(prefix="lab-ctl-", dir=A.work)
    # The lab's SSH key, as the dev image takes it (task T216): a throwaway
    # pair in this test's own folder, its public half given to the VM as
    # systemd's ssh.authorized_keys.root through SMBIOS, so that update.sh
    # reaches the machine after every start with nothing typed. The typing
    # path (LAB_TYPE) stays as the fallback, and is counted.
    keydir = tempfile.mkdtemp(prefix="lab-key-", dir=A.work)
    key = os.path.join(keydir, "id_ed25519")
    sh("ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "rouge-updates-test", "-f", key)
    pub = open(key + ".pub").read().strip()
    import base64
    smbios = ["-smbios", "type=11,value=io.systemd.credential.binary:ssh.authorized_keys.root="
              + base64.b64encode((pub + "\n").encode()).decode()]
    m = Machine(tid, overlay(tid), extra_args=smbios)
    ev, ok, extra = [], True, {}
    helpers = os.path.join(A.work, "helpers")
    os.makedirs(helpers, exist_ok=True)
    with open(os.path.join(helpers, "type"), "w") as f:
        f.write(f"#!/bin/sh\nprintf '%s\\n' \"$*\" > {ctl}/type.$(date +%s%N)\n")
    with open(os.path.join(helpers, "power"), "w") as f:
        f.write(f"#!/bin/sh\ntouch {ctl}/power\nwhile [ -e {ctl}/power ]; do sleep 1; done\n")
    for h in ("type", "power"):
        os.chmod(os.path.join(helpers, h), 0o755)
    v = m.start()
    stop = threading.Event()
    th = None
    try:
        v.login(300)
        a = booted_digest(v)
        ev.append(f"A (running before the update): {a}")
        v.run(INSECURE)
        free = root_free(v)
        ev.append(free_line(free))
        extra["root_free_bytes_before"] = free
        th = threading.Thread(target=control, args=(m, ctl, stop), daemon=True)
        th.start()
        env = dict(os.environ, LAB_HOST="127.0.0.1", LAB_SSH_PORT=str(SSH_PORT),
                   LAB_TYPE=os.path.join(helpers, "type"), LAB_POWER_CYCLE=os.path.join(helpers, "power"),
                   LAB_SSH_KEY=key, LAB_KNOWN_HOSTS=os.path.join(keydir, "known_hosts"))
        t0 = time.time()
        r = subprocess.run(["bash", os.path.join(ROOT, "lab", "update.sh"), f"{REGISTRY}/rouge-test:{tag}"],
                           env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=2400)
        secs = time.time() - t0
        ev.append(f"lab/update.sh exit status {r.returncode} after {secs:.0f} s; QEMU started {m.starts} times\n{r.stdout}")
        stop.set()
        th.join(5)
        # The machine as it is now, read on its serial console.
        mk = m.vm.mark()
        m.vm.send("\n")
        m.vm.login(300)
        b = booted_digest(m.vm)
        _, st = m.vm.run("bootc status 2>&1 | head -30; bootctl list --no-pager 2>/dev/null | grep -E 'title|id:|default|selected' | head -20; "
                         "bootctl status 2>/dev/null | grep -iE 'current entry|default entry|oneshot' ; systemctl is-system-running")
        ev.append(f"after: booted {b}\n{st}")
        power_cycled = m.starts > 1
        extra = {"exit": r.returncode, "seconds": round(secs), "power_cycled": power_cycled, "booted_after": b, "a": a,
                 "root_free_bytes_before": free,
                 "typed_lines": m.typed, "typed_before_power_cycle": m.typed_before_cycle}
        ev.append(f"lines typed on the console through LAB_TYPE: {m.typed} on image A (the dev image takes the key "
                  f"itself), {m.typed_before_cycle} at the machine hung on the new image, before the power cycle")
        ok = (r.returncode == 1 and "UPDATE FAILED" in r.stdout and b == a and m.typed == 0)
        m.vm.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        stop.set()
        m.stop()
    shutil.rmtree(keydir, ignore_errors=True)
    record(tid, f"lab/update.sh to an image that does not boot ({tag})",
           "The script reports the failure (exit 1, UPDATE FAILED) and the machine runs A again, "
           "with no person involved and nothing typed on its console while it runs A (the key given through SMBIOS, task T216)",
           "pass" if ok else "fail", "\n".join(ev), **extra)


# -- rouge-install (task T214) --------------------------------------------------

def file_hash(path):
    """The sha256 of a whole raw disk image, read to its last byte (a short
    read is an error, never a match)."""
    import hashlib
    h, n, size = hashlib.sha256(), 0, os.path.getsize(path)
    with open(path, "rb") as f:
        while True:
            b = f.read(16 << 20)
            if not b:
                break
            h.update(b)
            n += len(b)
    if n != size:
        raise RuntimeError(f"read {n} of {size} bytes of {path}")
    return h.hexdigest()


def qmp(sock, execute, **arguments):
    import socket
    c = socket.socket(socket.AF_UNIX)
    c.connect(sock)
    f = c.makefile("rw")
    f.readline()
    out = None
    for cmd in ({"execute": "qmp_capabilities"}, {"execute": execute, "arguments": arguments}):
        f.write(json.dumps(cmd) + "\n")
        f.flush()
        while True:
            r = json.loads(f.readline())
            if "return" in r or "error" in r:
                out = r
                break
        if "error" in out:
            raise RuntimeError(f"QMP {cmd['execute']}: {out['error']}")
    c.close()
    return out


def typed(v, cmd, answer, timeout=1800):
    """Run cmd on the console, wait for rouge-install's question, type the
    answer (None: end of input) and return (rc, output); rc None when the
    question never came."""
    v.marker += 1
    tag = f"__END{v.marker}__"
    m = v.mark()
    v.send(f"{cmd}; printf '\\n%s %s\\n' '{tag}' \"$?\"\n")
    p, _ = v.wait([r"Type the disk's name", rf"{tag} \d+"], 300, since=m)
    if p and p.startswith("Type"):
        v.send("\x04" if answer is None else answer + "\n")
    p, match = v.wait(rf"{tag} (\d+)", timeout, since=m)
    with v.lock:
        out = v.buf[m:].decode("utf-8", "replace").replace("\r", "")
    out = out[: out.find(tag)] if tag in out else out
    return (int(match.group(1)) if p else None), out


def install_marker(v):
    _, out = v.run("grep -h '^# install-test' /usr/lib/bootc/install/00-rouge.toml || echo 'no marker'")
    m = re.findall(r"# install-test (\w+)|(no marker)", out)
    return (m[-1][0] or "A") if m else "unknown"


def followed(v):
    _, out = v.run("bootc status --json | python3 -c 'import json,sys; print(\"FOLLOWS\", json.load(sys.stdin)[\"spec\"][\"image\"][\"image\"])'")
    m = re.search(r"FOLLOWS (\S+)", out)
    return m.group(1) if m else ""


def t_install():
    """I1 to I3 (task T214): rouge-install from the TEST image run as an
    installer (disk A) onto blank NVMe disks, typed at its console; then each
    installed disk alone, as a new machine (new firmware variables and TPM).
    Three images told apart by one line: A (the installer), ours (installed
    from the registry) and two (what the installed machine follows)."""
    from integrity import Verdicts
    follow = f"{REGISTRY}/rouge-test:follow"
    V = Verdicts({
        "I1": ["refusals", "untouched", "registry install", "offline install", "nothing left"],
        "I2": ["image", "follows", "secure boot", "fills disk", "area", "key file", "ssh", "upgrade", "rollback"],
        "I3": ["image", "follows", "secure boot", "fills disk", "area"]})
    t1, t2, t3 = (os.path.join(A.work, f"i-{n}.raw") for n in ("t1", "t2", "t3"))
    # t1 and t2 are the smallest disk rouge-install accepts (24 GiB): I2
    # updates t1 after dev has signed in, so the minimum is a tested number.
    sizes = {t1: 24 << 30, t2: 24 << 30, t3: (24 << 30) - (1 << 20)}
    for path, size in sizes.items():
        with open(path, "wb") as f:
            f.truncate(size)
            # Known content at both ends, so that a write there shows.
            for off in (0, size - (1 << 20)):
                f.seek(off)
                f.write(os.urandom(1 << 20))
    keydir = tempfile.mkdtemp(prefix="i-key-", dir=A.work)
    key = os.path.join(keydir, "k")
    sh("ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "", "-f", key)
    pub = " ".join(open(key + ".pub").read().split()[:2])
    qsock = os.path.join(A.work, "i1-qmp.sock")
    drives = []
    for n, path in (("t1", t1), ("t2", t2), ("t3", t3)):
        drives += ["-drive", f"file={path},format=raw,if=none,id={n}", "-device", f"nvme,serial=rouge-{n},drive={n}"]
    m = Machine("I1", overlay("I1"), extra_args=drives + ["-qmp", f"unix:{qsock},server=on,wait=off"])
    installer_digest = None
    try:
        v = m.start()
        v.login(300)
        installer_digest = booted_digest(v)
        _, out = v.run("for d in /sys/block/nvme*; do printf '%s %s\\n' \"$(cat $d/device/serial 2>/dev/null || cat $d/serial)\" ${d##*/}; done")
        # NVMe serials are padded with spaces to 20 characters.
        names = dict(re.findall(r"rouge-(t\d)\s+(nvme\w+)", out))
        d1, d2, d3 = names.get("t1"), names.get("t2"), names.get("t3")
        V.note("I1", "refusals", d1 and d2 and d3, f"targets: t1 {d1} (24 GiB), t2 {d2} (24 GiB), t3 {d3} (24 GiB less 1 MiB)")
        v.run(INSECURE)
        v.run(f"printf '%s\\n' '{pub}' > /run/k.pub; printf -- '-----BEGIN OPENSSH PRIVATE KEY-----\\nx\\n' > /run/private")
        # In-use states on t1, made before the disks are hashed: partitions,
        # a btrfs on 1 (mounted read-only below, writes nothing).
        v.run(f"printf 'label: gpt\\nsize=2G\\nsize=2G\\nsize=2G\\n' | sfdisk -q /dev/{d1} && udevadm settle && "
              f"mkfs.btrfs -q -f /dev/{d1}p1 && sync", check=True)
        before = {p: file_hash(p) for p in (t1, t2, t3)}
        _, mounts0 = v.run("findmnt -rn -o TARGET | sort -u")
        F = f"--follow {follow}"
        cases = [
            ("the disk it runs from", f"rouge-install {F} --from-self /dev/vda", 1, "the disk this system runs from"),
            ("a node made for the disk it runs from", f"python3 -c \"import os; os.mknod('/run/alias', 0o60600, os.stat('/dev/vda').st_rdev)\" && rouge-install {F} --from-self /run/alias; r=$?; rm -f /run/alias; (exit $r)", 1, "the disk this system runs from"),
            ("a partition", f"rouge-install {F} --from-self /dev/vda2", 1, "is a partition"),
            ("24 GiB less 1 MiB", f"rouge-install {F} --from-self /dev/{d3}", 1, "T262"),
            ("no terminal", f"rouge-install {F} --from-self /dev/{d2}", 1, "not on a terminal"),
            ("the old test flag", f"rouge-install {F} --unattended-erase {d2} /dev/{d2}", 2, "unknown option"),
            ("a local name to follow", f"rouge-install --follow localhost/rouge-test:a --from-self /dev/{d2}", 2, "not a registry"),
            ("an image that does not exist", f"rouge-install {F} --from {REGISTRY}/rouge-test:missing /dev/{d2}", 1, "cannot be read"),
            ("a private key", f"rouge-install {F} --from-self --ssh-key /run/private /dev/{d2}", 1, "private key"),
            ("mounted", f"mkdir -p /run/m && mount -o ro /dev/{d1}p1 /run/m && rouge-install {F} --from-self /dev/{d1}; r=$?; umount /run/m; (exit $r)", 1, "mounted"),
            ("mounted in another mount namespace only", f"unshare -m --propagation private sh -c 'mount -o ro /dev/{d1}p1 /run/m && sleep 30' & sleep 3; rouge-install {F} --from-self /dev/{d1}; r=$?; wait; (exit $r)", 1, "btrfs"),
            ("a loop device over a partition", f"l=$(losetup -r -f --show /dev/{d1}p3) && rouge-install {F} --from-self /dev/{d1}; r=$?; losetup -d $l; (exit $r)", 1, "loop"),
            ("device mapper over a partition", f"echo '0 2048 linear /dev/{d1}p2 0' | dmsetup create -r rouge-t214 && rouge-install {F} --from-self /dev/{d1}; r=$?; dmsetup remove rouge-t214; (exit $r)", 1, "device mapper"),
        ]
        for what, cmd, want_rc, want in cases:
            rc, out = v.run(f"( {cmd} ) </dev/null 2>&1 | tail -3; echo RC=${{PIPESTATUS[0]}}", timeout=300)
            got = re.findall(r"RC=(\d+)", out)
            ok = bool(got) and int(got[-1]) == want_rc and want in out and "Traceback" not in out
            V.note("I1", "refusals", ok, f"refused, {what} (want status {want_rc}, '{want}'): {out.strip()}")
        for what, answer in (("a wrong name typed", d1), ("end of input at the question", None)):
            rc, out = typed(v, f"rouge-install {F} --from-self /dev/{d2}", answer, timeout=120)
            V.note("I1", "refusals", rc == 1 and "not confirmed" in out, f"refused, {what}: status {rc}\n{out.strip()[-300:]}")
        v.run("sync")
        after = {p: file_hash(p) for p in (t1, t2, t3)}
        for p in (t1, t2, t3):
            V.note("I1", "untouched", before[p] == after[p], f"{os.path.basename(p)} whole-disk sha256 unchanged by the refusals: {before[p] == after[p]}")
        t0 = time.time()
        rc, out = typed(v, f"rouge-install {F} --from {REGISTRY}/rouge-test:ours --ssh-key /run/k.pub /dev/{d1}", d1)
        V.note("I1", "registry install", rc == 0 and "Installed on" in out,
               f"--- install from the registry (image ours) onto {d1}, typed: status {rc}, {time.time() - t0:.0f} s\n{out.strip()[-1500:]}")
        qmp(qsock, "set_link", name="n0", up=False)
        rc_net, out_net = v.run(f"timeout 10 bash -c 'exec 3<>/dev/tcp/10.0.2.2/5000' && echo REACHED || echo UNREACHABLE")
        offline = re.search(r"^UNREACHABLE$", out_net, re.M) is not None
        t0 = time.time()
        rc, out = typed(v, f"rouge-install {F} --from-self /dev/{d2}", d2)
        qmp(qsock, "set_link", name="n0", up=True)
        V.note("I1", "offline install", offline and rc == 0 and "Installed on" in out,
               f"--- network card cut at the VM (registry unreachable: {offline}); install of the installer's own image onto {d2} "
               f"(24 GiB), typed: status {rc}, {time.time() - t0:.0f} s\n{out.strip()[-1500:]}")
        _, mounts1 = v.run("findmnt -rn -o TARGET | sort -u")
        _, left = v.run(f"ls -d /run/rouge-install.* 2>/dev/null | wc -l; findmnt -rn -o SOURCE | grep -c -E '{d1}|{d2}|{d3}' || true")
        new = sorted(set(mounts1.split()) - set(mounts0.split()))
        V.note("I1", "nothing left", not new and left.split()[:2] == ["0", "0"],
               f"mount points added on the installer: {new or 'none'}; folders left, mounts of the targets: {left.split()}")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        V.note("I1", "harness", False, f"harness error: {e!r}")
    finally:
        m.stop()
    record("I1", "rouge-install refuses what it must, then installs typed at its console, from the registry and offline",
           "Each refusal ends with its own status and reason, and every target's whole-disk hash is unchanged after them "
           "all; then an install from the registry (image ours) and one of the installer's own image with the VM's "
           "network card cut both report success, and nothing stays mounted on the installer",
           "pass" if V.passed("I1") else "fail", "\n".join(V.ev["I1"]))

    def started(tid, disk, secure, want_image, want_digest=None):
        ok_digest = None
        if secure:
            mm = Machine(tid, disk)
            v = mm.start()
        else:
            code, template = vmtest.firmware_x86(False)
            vf = vmtest.fresh_vars(template, os.path.join(A.work, f"vars-{tid}.fd"))
            tpm = os.path.join(A.work, f"tpm-{tid}")
            shutil.rmtree(tpm, ignore_errors=True)
            mm = None
            v = vmtest.VM(disk, os.path.join(A.out, f"serial-{tid}.log"), vars_file=vf, code=code, secure_boot=False,
                          tpm_dir=tpm, memory=6144)
            v.start()
        try:
            v.login(300)
            img = install_marker(v)
            dig = booted_digest(v)
            if want_digest:
                ok_digest = dig == want_digest
            V.note(tid, "image", img == want_image and dig and (ok_digest is not False),
                   f"runs image {img} (want {want_image}), digest {dig}" + (f", the installer's {want_digest}" if want_digest else ""))
            fol = followed(v)
            V.note(tid, "follows", fol == follow, f"follows {fol}")
            _, sb = v.run("bootctl status 2>/dev/null | sed -n 's/^ *Secure Boot: //p'")
            V.note(tid, "secure boot", sb.strip().startswith("enabled" if secure else "disabled"), f"Secure Boot: {sb.strip()}")
            _, sz = v.run("echo SIZES $(lsblk -bdno SIZE /dev/vda) $(lsblk -bno SIZE /dev/vda2)")
            nums = [int(x) for x in re.findall(r"SIZES (\d+) (\d+)", sz)[0]] if re.search(r"SIZES \d+ \d+", sz) else [0, 0]
            V.note(tid, "fills disk", nums[0] == sizes[disk] and nums[1] >= nums[0] - (1 << 30) - (4 << 20),
                   f"disk {nums[0]} B, root partition {nums[1]} B")
            _, area = v.run("systemctl is-active rouge-machine-area")
            V.note(tid, "area", area.strip().splitlines()[-1:] == ["active"], f"machine area: {area.strip()}")
            return v, mm, dig
        except Exception:
            v.stop()
            raise

    ev_err = None
    try:
        v, mm, d_ours = started("I2", t1, True, "ours")
        try:
            # The ESP is mounted on /boot (or found and mounted read-only).
            _, cred = v.run("e=$(findmnt -n -o TARGET -S /dev/vda1 | head -1); [ -n \"$e\" ] || { mkdir -p /run/e && mount -o ro /dev/vda1 /run/e && e=/run/e; }; "
                            "cat \"$e/loader/credentials/rouge.dev.authorized_keys.cred\"")
            V.note("I2", "key file", cred.strip().splitlines()[-1:] == [pub], f"the ESP's key file: {cred.strip()}")
            r = subprocess.run(["ssh", "-i", key, "-p", str(SSH_PORT), "-o", "StrictHostKeyChecking=no", "-o",
                                "UserKnownHostsFile=/dev/null", "-o", "BatchMode=yes", "-o", "ConnectTimeout=20",
                                "root@127.0.0.1", "echo KEY-ACCEPTED"], capture_output=True, text=True, timeout=60)
            V.note("I2", "ssh", "KEY-ACCEPTED" in r.stdout, f"SSH as root with the key given to rouge-install: {r.stdout.strip()} {r.stderr.strip()[-200:]}")
            v.run(INSECURE)
            _, up = v.run("bootc upgrade 2>&1 | tail -6; echo RC=${PIPESTATUS[0]}", timeout=3600)
            _, st = v.run("bootc status --json | python3 -c 'import json,sys; s=json.load(sys.stdin)[\"status\"][\"staged\"]; print(s[\"composefs\"][\"verity\"] if s else \"\")'")
            staged = verity_in(st)
            mk = v.mark()
            v.send("\nsystemctl reboot\n")
            img2 = dig2 = None
            if v.wait([r"\(automatic login\)"], 400, since=mk)[0] is not None:
                v.login(60)
                img2, dig2 = install_marker(v), booted_digest(v)
            V.note("I2", "upgrade", "RC=0" in up and bool(staged) and dig2 == staged and img2 == "two" and staged != d_ours,
                   f"bootc upgrade:\n{up}\nstaged {staged}; after the restart: image {img2}, digest {dig2} (installed {d_ours})")
            _, rb = v.run("bootc rollback 2>&1 | tail -3; echo RC=${PIPESTATUS[0]}")
            mk = v.mark()
            v.send("\nsystemctl reboot\n")
            img3 = dig3 = None
            if v.wait([r"\(automatic login\)"], 400, since=mk)[0] is not None:
                v.login(60)
                img3, dig3 = install_marker(v), booted_digest(v)
                v.poweroff()
            V.note("I2", "rollback", "RC=0" in rb and bool(d_ours) and dig3 == d_ours and img3 == "ours",
                   f"bootc rollback:\n{rb}\nafter the restart: image {img3}, digest {dig3}")
        finally:
            v.stop()
    except Exception as e:  # noqa: BLE001
        V.note("I2", "harness", False, f"harness error: {e!r}")
    record("I2", "The 24 GiB disk installed from the registry, as a new machine with Secure Boot on, dev signed in: its image, its name, its key, an update and back",
           "It runs image ours; follows the name given; Secure Boot is on; the root partition fills the disk; the machine "
           "area opens; the ESP holds exactly the key given and SSH as root accepts it; `bootc upgrade` stages the image "
           "at that name (two) and it runs after a restart; `bootc rollback` brings ours back, by digest",
           "pass" if V.passed("I2") else "fail", "\n".join(V.ev["I2"]))
    try:
        v, mm, _ = started("I3", t2, False, "A", installer_digest)
        v.poweroff()
        v.stop()
    except Exception as e:  # noqa: BLE001
        V.note("I3", "harness", False, f"harness error: {e!r}")
    record("I3", "The 24 GiB disk installed offline, as a new machine with Secure Boot off",
           "It runs the installer's own image (same digest, no marker); follows the name given; Secure Boot is off; "
           "the root partition fills the disk; the machine area opens",
           "pass" if V.passed("I3") else "fail", "\n".join(V.ev["I3"]))
    for path in (t1, t2, t3):
        os.unlink(path)


def main():
    global A
    ap = argparse.ArgumentParser()
    ap.add_argument("--disk", required=True)
    ap.add_argument("--keys", required=True)
    ap.add_argument("--layout", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--measure", default="")
    ap.add_argument("--fail", default="")
    ap.add_argument("--sequence", action="append", default=[], metavar="NAME=TAG[?],TAG[?]...")
    ap.add_argument("--install", action="store_true", help="I1 to I3: rouge-install (task T214)")
    A = ap.parse_args()
    os.makedirs(A.out, exist_ok=True)
    A.work = tempfile.mkdtemp(prefix="rouge-up-", dir="/var/tmp")
    A.enrolled_vars = vmtest.enrolled_vars(A.keys, os.path.join(A.work, "vars-enrolled.fd"))
    A.reglog = os.path.join(A.out, "registry-log.jsonl")
    reg = subprocess.Popen([sys.executable, os.path.join(HERE, "oci-registry.py"), "--layout", A.layout,
                            "--port", "5000", "--log", A.reglog])
    time.sleep(1)
    try:
        for tag in [t for t in A.fail.split(",") if t]:
            t_fail(tag)
        for tag in [t for t in A.measure.split(",") if t]:
            t_measure(tag)
        for spec in A.sequence:
            t_sequence(spec)
        if A.install:
            t_install()
    finally:
        reg.terminate()
        shutil.rmtree(A.work, ignore_errors=True)
    bad = [r for r in RESULTS if r["result"] != "pass"]
    print(f"{len(RESULTS)} results, {len(bad)} failed")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
