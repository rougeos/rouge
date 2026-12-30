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
  P (power)    with --cuts A,B,C (task T270): A power cuts 1 to 5 s after
               `bootc switch` returned, B cuts 2 to 5 s after `bootc
               rollback`, C resets from inside 0.3 to 1.5 s after bootc's
               finalize began at an update restart; after each, the machine
               must start (OVMF's own screen means it found nothing to start),
               on the image expected, with `bootc status` working and nothing
               left torn on the EFI partition; after the last A cut, the next
               `bootc switch` must work. Needs the tag ours in the layout.
  I (install)  with --install: rouge-install (task T214) from A, run as an
               installer, onto blank NVMe disks, typed at its console: its
               refusals (whole-disk hashes unchanged), an install from the
               registry and one offline; each installed disk then started
               alone, one with Secure Boot on (image by the layout's digest,
               name, key, dev signed in, then an update and back), one with
               Secure Boot off (the installer's composefs digest); both of
               24 GiB, the smallest the command accepts. Needs the tags ours,
               two and follow (= two) in the layout.
  IS           with --stick (task T1561): I9, the installer's stick started
                 under Secure Boot (os/tests/stick-guest.py runs on it), what
                 it installs, and its two ways of failing closed.
  IC           with --install-cuts (task T1559): I4 the power cut at places the
               program names (through a wrapper of the installer's own
               program), I5 the smallest disk and swap, I6 no working security
               chip, I7 disks that held other systems, I8 the offline install
               started with Secure Boot on. Needs the tag follow (= a).
  IG           with --install-beside (task T1876): I15 into given partitions of
               a disk with 4096-byte sectors, beside another system, whose
               bytes stay the same through a power cut, the installation, its
               start, an update and a going back. Needs the tag follow (= two).
               With --stick-second also I16 to I18, a stick with a second
               system (tasks T1759, T2016): installed from it, and one flipped
               bit found before a disk is erased.
  IW           with --install-windows (task T1619): I19 beside a stand-in for
               Windows whose start-up partition stays its own, the boot images
               on a boot partition: a power cut, the start, an update, a version
               that does not start, a going back. Then I21 (both_systems.py):
               another maker's certificate beside our keys, Secure Boot on, the
               other system on the same disk and on a second one. Needs the tags
               two and follow, and clang, lld, mtools and fdisk on the host.
  R (room)     with --room T1,T2,T3 (task T262), on A's disk with the test
               account dev signed in: R1 `bootc switch` to T1 alone is
               refused for space, `rouge-update --to T1` stages it and it runs
               after a restart, and dev's folder shrinks while the room is held
               and grows again after; R2 dev's files leave too little and
               `rouge-update --to T2` stops with the plain message, nothing
               fetched or staged; R3 a power cut while the room is being taken
               back (dev's data at the top of the folder), then the files
               intact and `rouge-update --to T3` stages.
  B (back)     with --back WORKS,LEFT,LATER (task T265, D185), on one
               machine from A, following the layout's tag `follow`: the paths
               a person can take after going back, with the record read after
               every restart: B1 updates to WORKS then LEFT, `rouge-update
               back`, restart; B2 by hand the tag gives LEFT: nothing staged,
               said plainly; B3 --auto: one line; B4 --again: instant, LEFT
               runs; B5 back again, then LATER under the tag as an index of two
               architectures: taken, LEFT set aside until LATER runs, then the
               record closed, WORKS kept and LEFT dropped; B6 the updater's own
               rollback, noticed by the next --auto, which skips LATER.
  K (keys)     with --signers (task T1937, D440): a signing key withdrawn
               through dbx once both versions are of the new generation, what
               it then refuses, falling and going back, and power cuts at each
               write.
  TS (signatures) with --signature GOOD (task T1546), on three machines:
              what is not signed by a key the images accept for their
              repository is staged neither by rouge-update (exit 4, one
              sentence, nothing set aside) nor by a typed bootc switch; GOOD
              is taken afterwards; another repository needs no signature;
              a version signed with the second key is taken, by name and by
              an index of two architectures.

Run as root on an x86_64 Linux host with KVM, QEMU, OVMF, swtpm, ssh and
the virt-firmware package (as os/tests/integrity.py).

    os/tests/updates.py --disk A.raw --keys KEYDIR --layout REGISTRY_LAYOUT \
        --out OUTDIR [--measure TAG[,TAG...]] [--fail TAG[,TAG...]] \
        [--sequence NAME=TAG[?][,TAG[?]...]]... [--install] [--cuts A,B,C [--seed S]]
        [--room T1,T2,T3] [--back WORKS,LEFT,LATER]
    os/tests/updates.py check | matrix | script --part P | args --part P | wanted
        [--fail true|false] [--measure true|false] [--parts JSON]
        (the table of the parts, for updates.yml)
"""
import argparse
import base64
import errno
import hashlib
import json
import mmap
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import threading
import time
import uuid

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
sys.path.insert(0, os.path.join(HERE, "..", "files", "update"))
import vmtest  # noqa: E402
import person_times  # noqa: E402
import rouge_version  # noqa: E402
import both_systems  # noqa: E402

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


def overlay(name, disk=None):
    path = os.path.join(A.work, f"{name}.qcow2")
    if os.path.exists(path):
        os.unlink(path)
    sh("qemu-img", "create", "-q", "-f", "qcow2", "-F", "raw", "-b", os.path.abspath(disk or A.disk), path)
    return path


class Machine:
    """One VM on one disk, with firmware variables and a TPM that outlive
    QEMU, so that it can lose power and start again like a real machine."""

    def __init__(self, tid, disk, extra_args=(), drive_opts="", memory=6144):
        self.tid, self.disk, self.memory = tid, disk, memory
        self.extra_args, self.drive_opts = list(extra_args), drive_opts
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
                            tpm_dir=self.tpm, memory=self.memory,
                            netdev_opts=f",hostfwd=tcp:127.0.0.1:{SSH_PORT}-:22", extra_args=self.extra_args,
                            drive_opts=self.drive_opts)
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


def label_of(tag):
    """The version label of TAG's config in the registry layout (D194, task
    T325), None when it has none."""
    _, man = layout_blobs(tag)
    cfg = json.load(open(os.path.join(A.layout, "blobs", "sha256", man["config"]["digest"].split(":")[1])))
    return ((cfg.get("config") or {}).get("Labels") or {}).get(rouge_version.LABEL)


def has_tag(tag):
    index = json.load(open(os.path.join(A.layout, "index.json")))
    return any(m.get("annotations", {}).get("org.opencontainers.image.ref.name") == tag for m in index["manifests"])


def versions_shown(v):
    """The version bootc's status shows for the image that runs and the one
    staged (task T325): (booted, staged), each None when it shows none."""
    _, out = v.run("bootc status --json | python3 -c 'import json,sys; s=json.load(sys.stdin)[\"status\"]; "
                   "print(\"VERSIONS\", *[((s.get(k) or {}).get(\"image\") or {}).get(\"version\") for k in (\"booted\", \"staged\")])'")
    m = re.findall(r"VERSIONS (\S+) (\S+)", out)
    return tuple(None if x == "None" else x for x in m[-1]) if m else ("(not read)", "(not read)")


# What a person reads of the running version: the boot entries, os-release and
# the updater's first line (task T568).
NAMED_CMD = ("ls /boot >/dev/null; for f in /boot/loader/entries/*.conf; do echo \"ENTRY $(basename \"$f\")\"; "
             "cat \"$f\"; done; echo RELEASE; cat /usr/lib/os-release; echo STATUS; "
             "rouge-update status 2>&1 | grep '^Runs:'; echo NAMED-END")


def one_version(out, digest, want):
    """What is wrong in NAMED_CMD's output when the version that runs (composefs
    digest DIGEST) is WANT: the boot entry that starts it names WANT in its
    title, version and file name, `rouge-update status` shows it, and
    os-release names no version at all. An empty list when all holds."""
    out = out.replace("\r", "")
    entries, _, rest = out.partition("\nRELEASE\n")
    release, _, status = rest.partition("\nSTATUS\n")
    wrong = []
    mine = [(n, t) for n, t in re.findall(r"^ENTRY (\S+)\n(.*?)(?=^ENTRY |\Z)", entries + "\n", re.M | re.S)
            if digest and digest in t]
    if len(mine) != 1:
        wrong.append(f"{len(mine)} boot entries start what runs")
    for name, text in mine:
        title = re.search(r"^title (.*?)\s*$", text, re.M)
        ver = re.search(r"^version (\S+)", text, re.M)
        if not (title and title[1].endswith(f") {want}")):
            wrong.append(f"the entry's title is {title[1] if title else 'missing'}")
        if not (ver and ver[1] == want):
            wrong.append(f"the entry's version is {ver[1] if ver else 'missing'}")
        if f"-{want}-" not in name:
            wrong.append(f"the entry's file name is {name}")
    if re.search(r"^VERSION(_ID)?=", release, re.M):
        wrong.append("os-release has a version")
    if not re.search(r'^PRETTY_NAME="Rouge \([^"]*\)"$', release, re.M):
        wrong.append("os-release's PRETTY_NAME is not the name and variant alone")
    if not re.search(rf"^Runs: +{re.escape(want)} \(", status, re.M):
        wrong.append("rouge-update status does not show it as running")
    return wrong


def named(v, want, ev):
    """one_version on the running machine; its evidence into EV."""
    digest = booted_digest(v)
    _, out = v.run(NAMED_CMD)
    wrong = one_version(out.split("NAMED-END")[0], digest, want)
    ev.append(f"--- the version a person reads ({want}): {'; '.join(wrong) or 'one and the same'}\n{out}")
    return not wrong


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
        p, _ = v.wait([vmtest.LOGIN], 400, since=mk)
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


def diff_ids(tag):
    """{layer digest: (its media type, its DiffID)} of the layout's TAG."""
    _, man = layout_blobs(tag)
    cfg = json.load(open(os.path.join(A.layout, "blobs", "sha256", man["config"]["digest"].split(":")[1])))
    return {l["digest"]: (l["mediaType"], d) for l, d in zip(man["layers"], cfg["rootfs"]["diff_ids"], strict=True)}


def only_changed(tag, held, offset):
    """(passed, evidence) of a switch to TAG, whose layers are zstd, on a
    machine that fetched HELD's gzip layers from the registry (task T1571):
    of TAG's layers only some whose content HELD does not have were fetched
    since OFFSET of the registry's log."""
    new, old = diff_ids(tag), diff_ids(held)
    have = {d for _, d in old.values()}
    changed = {k for k, (_, d) in new.items() if d not in have}
    fetched = {r["digest"] for r in registry_since(offset)
               if r["kind"] == "blob" and r["method"] == "GET" and r["digest"] in new}
    ok = all(t.endswith("+gzip") for t, _ in old.values()) and all(t.endswith("+zstd") for t, _ in new.values()) \
        and 0 < len(changed) < len(new) and bool(fetched) and fetched <= changed
    return ok, (f"{held} (gzip) -> {tag} (zstd): {len(new)} layers, {len(changed)} with other content, "
                f"{len(fetched)} fetched, {len(fetched - changed)} of those held already: {'ok' if ok else 'FAIL'}")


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
            offset = os.path.getsize(A.reglog) if os.path.exists(A.reglog) else 0
            rc, sw = v.run(f"bootc switch {REGISTRY}/rouge-test:{tag} 2>&1 | tail -15; echo rc=${{PIPESTATUS[0]}}", timeout=3600)
            took = "rc=0" in sw
            line, rows = state_deploy(v, names)
            ev.append(f"--- switch to {tag}: {'staged' if took else 'REFUSED'}; {free_line(free)}\n{sw}\n{line}")
            if tag.endswith("-zstd"):
                # The sequence's first image came from the registry as gzip.
                passed, said = only_changed(tag, steps.split(",")[0], offset)
                ok &= passed
                ev.append(said)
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
            p, _ = v.wait([vmtest.LOGIN], 400, since=mk)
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
           "state/deploy recorded after each switch and restart; a switch to a tag ending in -zstd, after the gzip "
           "image of the first step, fetches only layers whose content that image does not have (T1571)", "pass" if ok else "fail", "\n".join(ev), **extra)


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


# What each image that does not boot says on its console: the F tests judge
# the way back only when it was really tried.
# The initrd's systemd writes no status line (T2452): an initrd that fails says
# the line of our hook.
FAILS_WITH = {"hang": "update test: this image hangs on purpose",
              "noroot": "This computer could not finish starting"}


def console_text(path):
    """A serial log's text without the colour codes."""
    with open(path, "rb") as f:
        return re.sub(r"\x1b\[[0-9;:]*m", "", f.read().decode("utf-8", "replace"))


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
        tried = FAILS_WITH[tag] in without_kernel(console_text(m.log))
        ev.append(f"the new image's own line on the console ({FAILS_WITH[tag]!r}): {'there' if tried else 'NOT THERE'}")
        ok = (tried and r.returncode == 1 and "UPDATE FAILED" in r.stdout and b == a and m.typed == 0)
        m.vm.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        stop.set()
        m.stop()
    shutil.rmtree(keydir, ignore_errors=True)
    record(tid, f"lab/update.sh to an image that does not boot ({tag})",
           "The new image was started (its own line is on the console), the script reports the failure "
           "(exit 1, UPDATE FAILED) and the machine runs A again, "
           "with no person involved and nothing typed on its console while it runs A (the key given through SMBIOS, task T216)",
           "pass" if ok else "fail", "\n".join(ev), **extra)


# -- room for an update (task T262) --------------------------------------------

def dev_machine(tid):
    """A fresh copy of A on which the test account dev signs in: its key given
    through SMBIOS, as for F (the dev image signs dev in once it has a key)."""
    keydir = tempfile.mkdtemp(prefix="room-key-", dir=A.work)
    key = os.path.join(keydir, "id_ed25519")
    sh("ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "rouge-updates-test", "-f", key)
    pub = open(key + ".pub").read().strip()
    smbios = ["-smbios", "type=11,value=io.systemd.credential.binary:ssh.authorized_keys.root="
              + base64.b64encode((pub + "\n").encode()).decode()]
    return Machine(tid, overlay(tid), extra_args=smbios)


def space(v, wait=60):
    """The account service's numbers (rouge-accounts space), or {}. Asked
    again while a folder is busy (it has no numbers then), for `wait` seconds,
    then an error."""
    end = time.time() + wait
    while True:
        sp = space_once(v)
        busy = [n for n, f in (sp.get("open") or {}).items() if f.get("busy")]
        if not busy:
            return sp
        if time.time() > end:
            raise RuntimeError(f"the folder of {busy} is still busy after {wait} s")
        time.sleep(1)


def space_once(v):
    _, out = v.run("rouge-accounts space")
    for line in reversed(out.splitlines()):
        # On the console, the shell's prompt can stand before the answer.
        at = line.find('{"')
        if at >= 0:
            try:
                return json.loads(line[at:])
            except ValueError:
                return {}
    return {}


def dev_of(sp):
    return (sp.get("open") or {}).get("dev") or {}


def staged_image(v):
    """The manifest digest of the staged deployment, "" when none."""
    _, out = v.run("bootc status --json | python3 -c 'import json,sys; s=json.load(sys.stdin)[\"status\"][\"staged\"]; "
                   "print(\"STAGED\", s[\"image\"][\"imageDigest\"] if s else \"none\")'")
    m = re.findall(r"STAGED (\S+)", out)
    return "" if not m or m[-1] == "none" else m[-1]


def headroom(psize):
    """What a take-back for an update leaves each folder (the account
    service's space::headroom): min(5 %, 2 GiB) of the partition, at least
    256 MiB."""
    return max(256 << 20, min(psize // 20, 2 << 30)) & ~((1 << 20) - 1)


def needed(tag):
    """What rouge-update asks for: the sum of the layers of TAG's manifest,
    as the registry serves it, plus its 256 MiB."""
    _, man = layout_blobs(tag)
    return sum(l["size"] for l in man["layers"]) + (256 << 20)


def signed_in(v, ev):
    from integrity import DEV_USER_CHECK, dev_user_ok
    _, du = v.run(DEV_USER_CHECK, timeout=300)
    ok = dev_user_ok(du)
    ev.append(f"dev signed in: {ok}")
    return ok


def t_room(r1, r2, r3):
    """R1 to R4 (task T262), on A's 16 GiB disk with dev signed in."""
    t_room_update(r1)
    t_room_full(r2)
    t_room_cut(r3)
    t_room_signin()


# Holds room from inside the guest, as rouge-update does: first asks for more
# than exists to read what the folders can give, then for all of it less
# 192 MiB, and keeps the connection open until killed.
HOLDER = r"""
import json, socket, sys, time
def ask(b):
    s = socket.socket(socket.AF_UNIX); s.connect("/run/rouge/accounts/socket")
    s.sendall((json.dumps({"op": "room", "bytes": b}) + "\n").encode())
    return s, json.loads(s.makefile("rb").readline())
s, a = ask(15_000_000_000); s.close()
n = a.get("numbers") or {}
s, a = ask(n["partition_free"] + n["folders_can_give"] - (192 << 20))
print(json.dumps(a), flush=True)
time.sleep(600)
"""


def t_room_signin():
    """R4 (F3): a sign-in while an update holds room gets what it needs: a
    second account whose folder is full signs in, and can delete a file."""
    tid = "R4"
    m = dev_machine(tid)
    ev, ok, extra = [], True, {}
    v = m.start()
    try:
        v.login(300)
        ok &= signed_in(v, ev)
        pw = "r4-pass-t262"
        _, out = v.run(f"NEWPASSWORD={pw} rouge-accounts create r4 | sed -E 's/\"recovery_key\":\"[^\"]*\"/\"recovery_key\":\"(not shown)\"/' | head -c 200; echo; "
                       f"PASSWORD={pw} rouge-accounts signin r4 | head -c 200; echo", timeout=300)
        ev.append(f"--- a second account, r4:\n{out}")
        # r4's folder filled to the last few MiB, then signed out.
        _, fill = v.run("sleep 8; setpriv --reuid=r4 --regid=r4 --init-groups bash -c 'for i in 1 2 3 4 5 6; do "
                        "F=$(df -B1 --output=avail /home/r4/user | tail -1); [ $F -lt 16000000 ] && break; "
                        "fallocate -l $((F - 8*1024*1024)) /home/r4/user/fill$i || head -c $((F/2)) /dev/zero > /home/r4/user/fill$i; "
                        "sync -f /home/r4/user; sleep 1; done; head -c 50M /dev/zero > /home/r4/user/last 2>/dev/null; "
                        "sync -f /home/r4/user; df -B1 /home/r4/user | tail -1'; rouge-accounts signout r4 | head -c 120; echo; sleep 8",
                        timeout=900)
        ev.append(f"--- r4's folder filled, then signed out:\n{fill}")
        sp0 = space(v)
        extra["root_free_bytes_before"] = root_free(v)
        ev.append(f"before the hold: partition free {sp0.get('partition_free')}, reserve {sp0.get('reserve')}, "
                  f"dev's folder {dev_of(sp0).get('fs_size')} with {dev_of(sp0).get('free')} free")
        v.run(f"echo {base64.b64encode(HOLDER.encode()).decode()} | base64 -d > /run/r4-holder.py; "
              "( python3 -I /run/r4-holder.py > /run/r4-hold.out 2>&1 & echo $! > /run/r4-holder ); sleep 6")
        _, hold = v.run("cat /run/r4-hold.out")
        sp1 = space(v)
        held = sp1.get("held_for_update") or 0
        ev.append(f"--- the hold:\n{hold.strip()[:600]}\nheld {held}, partition free {sp1.get('partition_free')}")
        t0 = time.time()
        _, si = v.run(f"PASSWORD={pw} rouge-accounts signin r4; echo RC=$?", timeout=300)
        secs = time.time() - t0
        sp2 = space(v)
        r4 = (sp2.get("open") or {}).get("r4") or {}
        _, rm = v.run("setpriv --reuid=r4 --regid=r4 --init-groups rm -v /home/r4/user/last; echo RM=$?")
        ev.append(f"--- r4 signs in during the hold ({secs:.1f} s):\n{si.strip()[:900]}\n"
                  f"r4's folder {r4.get('fs_size')} with {r4.get('free')} free (level {r4.get('level')}); "
                  f"held {sp2.get('held_for_update')}\n--- r4 deletes a file:\n{rm.strip()}")
        v.run("kill $(cat /run/r4-holder); sleep 3")
        sp3 = space(v)
        ev.append(f"after the hold: held {sp3.get('held_for_update')}")
        signed = '"ok":true' in si.replace(" ", "") and "RC=0" in si
        extra.update(held=held, r4_free=r4.get("free"), signin_seconds=round(secs, 1))
        ok &= (held > 0 and signed and isinstance(r4.get("free"), int) and r4["free"] >= (32 << 20)
               and "RM=0" in rm and sp3.get("held_for_update") == 0)
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, "A sign-in while an update holds room",
           "dev signed in; a second account r4 whose folder is full (a few MiB free) and signed out; a room request held "
           "open from the guest for all the open folders can give; r4 signs in during the hold (no NoDiskSpace), with at "
           "least 32 MiB free, deletes a file; then the hold is released (F3)", "pass" if ok else "fail",
           "\n".join(ev), **extra)


def t_room_update(tag):
    """R1: bootc alone is refused (the form seen failing on main's image);
    rouge-update makes the room, stages, and the folder's space comes back."""
    tid = "R1"
    m = dev_machine(tid)
    ev, ok, extra = [], True, {}
    want = layout_blobs(tag)[0]
    v = m.start()
    try:
        v.login(300)
        ok &= signed_in(v, ev)
        v.run(INSECURE)
        # The version of what runs (task T325): the label of A's image.
        shown0 = versions_shown(v)
        want_a, want_t = label_of("a"), label_of(tag)
        ev.append(f"bootc status: runs version {shown0[0]}, staged {shown0[1]} (A's label: {want_a})")
        versions_ok = shown0 == (want_a, None)
        versions_ok &= named(v, want_a, ev)
        # A later version with A's files (a2: A's layers under another
        # config, another version): bootc refuses to stage it, so
        # rouge-update says there is nothing to update, asks no room and
        # stages nothing (task T325).
        same_ok = None
        if has_tag("a2"):
            _, same = v.run(f"S=$(date +%s); rouge-update --to {REGISTRY}/rouge-test:a2 2>&1 | tail -4; echo RC=${{PIPESTATUS[0]}}; "
                            "echo ROOMS=$(journalctl -u rouge-accounts --since @$S --no-pager -o cat | grep -c 'held free')",
                            timeout=600)
            same_ok = "RC=0" in same and "nothing to update" in same and "ROOMS=0" in same and not staged_image(v)
            ev.append(f"--- rouge-update --to a2 (A's files, version {label_of('a2')}):\n{same}\nstaged {staged_image(v) or 'nothing'}")
        extra.update(same_files_nothing_to_update=same_ok)
        free = root_free(v)
        extra["root_free_bytes_before"] = free
        sp0 = space(v)
        ev.append(f"{free_line(free)}\nbefore: partition free {sp0.get('partition_free')}, reserve {sp0.get('reserve')}, "
                  f"dev's folder {dev_of(sp0).get('fs_size')} with {dev_of(sp0).get('free')} free")
        _, sw = v.run(f"bootc switch {REGISTRY}/rouge-test:{tag} 2>&1 | tail -3; echo rc=${{PIPESTATUS[0]}}", timeout=1800)
        refused = "Insufficient free space" in sw and "rc=0" not in sw and not staged_image(v)
        ev.append(f"--- bootc switch alone (the updater's own command, which asks nobody for room):\n{sw}")
        extra["bootc_alone_refused"] = refused
        # The folder's numbers every second while rouge-update runs, and after.
        v.run("rm -f /run/r1-space.jsonl; ( while :; do rouge-accounts space >> /run/r1-space.jsonl; sleep 1; done ) "
              ">/dev/null 2>&1 & echo $! > /run/r1-sampler")
        t0 = time.time()
        _, up = v.run(f"rouge-update --to {REGISTRY}/rouge-test:{tag} 2>&1 | tail -12; echo RC=${{PIPESTATUS[0]}}", timeout=3600)
        secs = time.time() - t0
        time.sleep(15)
        v.run("kill $(cat /run/r1-sampler)")
        _, raw = v.run("cat /run/r1-space.jsonl", timeout=120)
        samples = []
        for line in raw.splitlines():
            try:
                samples.append(json.loads(line))
            except ValueError:
                pass
        helds = [x for x in samples if x.get("held_for_update") and isinstance(dev_of(x).get("fs_size"), int)]
        during = [dev_of(x)["fs_size"] for x in helds]
        # F2: once the room is made, the folder is not shrunk again while the
        # update writes, unless the partition is below its reserve.
        chased = [(dev_of(x)["fs_size"], x.get("partition_free")) for x in helds[1:]
                  if dev_of(x)["fs_size"] < during[0] and (x.get("partition_free") or 0) >= (x.get("reserve") or 0)]
        # Asked anew: a sample may have found the folder busy.
        last = space(v)
        staged = staged_image(v)
        ev.append(f"--- rouge-update --to {tag} ({secs:.0f} s):\n{up}")
        ev.append(f"dev's folder while the room was held: {during} ({len(during)} samples of {len(samples)}); "
                  f"shrunk again while the partition was above its reserve: {chased or 'never'}; 15 s after the command ended: "
                  f"held {last.get('held_for_update')}, folder {dev_of(last).get('fs_size')} with {dev_of(last).get('free')} free")
        back = bool(during) and last.get("held_for_update") == 0 and isinstance(dev_of(last).get("fs_size"), int) \
            and dev_of(last)["fs_size"] > min(during)
        extra.update(seconds=round(secs), folder_before=dev_of(sp0).get("fs_size"), folder_held_min=min(during) if during else None,
                     folder_after=dev_of(last).get("fs_size"), staged=staged)
        took = "RC=0" in up and staged == want
        ev.append(f"staged {staged or 'nothing'} (the layout's digest for {tag}: {want})")
        shown1 = versions_shown(v)
        _, st = v.run("rouge-update status 2>&1 | head -3")
        ev.append(f"bootc status: runs version {shown1[0]}, staged {shown1[1]} ({tag}'s label: {want_t})\n"
                  f"--- rouge-update status:\n{st}")
        versions_ok &= shown1 == (want_a, want_t) and f"Staged:               {rouge_version.shown(want_t)} (" in st
        booted = None
        if took:
            mk = v.mark()
            v.send("\nsystemctl reboot\n")
            p, _ = v.wait([vmtest.LOGIN], 400, since=mk)
            if p:
                v.login(60)
                booted = image_digest(v)
                shown2 = versions_shown(v)
                versions_ok &= shown2 == (want_t, None) and named(v, want_t, ev)
                ev.append(f"bootc status after the restart: runs version {shown2[0]}, staged {shown2[1]}")
            ev.append(f"after the restart: runs {booted}")
        # F1: nothing new (it runs what it follows): no room asked, nothing taken.
        nothing = False
        if booted == want:
            v.run(INSECURE)
            before = dev_of(space(v)).get("fs_size")
            mk = v.mark()
            _, again = v.run("S=$(date +%s); rouge-update 2>&1 | tail -3; echo RC=${PIPESTATUS[0]}; "
                             "echo ROOMS=$(journalctl -u rouge-accounts --since @$S --no-pager -o cat | grep -c 'held free')",
                             timeout=600)
            after = dev_of(space(v)).get("fs_size")
            nothing = ("RC=0" in again and "already runs this version" in again and "ROOMS=0" in again
                       and before is not None and before == after)
            ev.append(f"--- rouge-update again, with nothing new (F1):\n{again}\ndev's folder {before} before, {after} after")
        extra.update(nothing_new_asks_nothing=nothing, shrunk_while_writing=bool(chased), versions_shown=versions_ok,
                     version_a=want_a, version_target=want_t)
        ok &= refused and took and back and booted == want and nothing and not chased and versions_ok and same_ok is not False
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, f"An update with a person signed in, on a 16 GiB disk ({tag})",
           "dev signed in; `bootc switch` alone is refused for space (as on main's image before T262); `rouge-update --to` "
           "then stages the image (the layout's digest), which runs after a restart; while the room was held dev's folder "
           "was smaller and was not shrunk again while the partition stayed above its reserve (F2), and 15 s after the "
           "command ended nothing is held and the folder has grown again; then, with nothing new, `rouge-update` exits 0 "
           "saying so, asks no room and leaves the folder's size as it was (F1). Versions (T325): bootc's status shows "
           "each image's version label for what runs and what is staged, and `rouge-update status` shows it; the boot "
           "entry of what runs names the same version in its title, version and file name, before and after the update, "
           "and os-release names none (T568); a later "
           "version with the files of the one that runs (a2, when the layout has it) is not staged: exit 0, nothing to "
           "update, no room asked",
           "pass" if ok else "fail", "\n".join(ev), **extra)


def t_room_full(tag):
    """R2: the folders really are full: the plain refusal, nothing fetched or staged."""
    tid = "R2"
    m = dev_machine(tid)
    ev, ok, extra = [], True, {}
    v = m.start()
    try:
        v.login(300)
        ok &= signed_in(v, ev)
        v.run(INSECURE)
        sp = space(v)
        psize, pfree, dfree = sp.get("partition_size", 0), sp.get("partition_free", 0), dev_of(sp)["free"]
        need = needed(tag)
        # Files that leave the folder 256 MiB less free than the room needs.
        keep = need - pfree + headroom(psize) - (256 << 20)
        fill = dfree - max(keep, 64 << 20)
        _, fo = v.run(f"setpriv --reuid=dev --regid=dev --init-groups fallocate -l {fill} /home/dev/user/r2-files && "
                      "sync -f /home/dev/user && echo FILLED", timeout=600)
        time.sleep(8)
        free = root_free(v)
        extra["root_free_bytes_before"] = free
        sp1 = space(v)
        _, rx0 = v.run(rx_bytes_cmd())
        _, up = v.run(f"rouge-update --to {REGISTRY}/rouge-test:{tag} 2>&1 | tail -8; echo RC=${{PIPESTATUS[0]}}", timeout=1800)
        _, rx1 = v.run(rx_bytes_cmd())
        time.sleep(3)
        sp2 = space(v)
        staged = staged_image(v)
        got = int(re.findall(r"\d+", rx1)[-1]) - int(re.findall(r"\d+", rx0)[-1])
        ev.append(f"need {need}; dev's files fill {fill} more ({'ok' if 'FILLED' in fo else fo})\n{free_line(free)}\n"
                  f"before: partition free {sp1.get('partition_free')}, dev's folder {dev_of(sp1).get('fs_size')} "
                  f"with {dev_of(sp1).get('free')} free")
        ev.append(f"--- rouge-update --to {tag}:\n{up}")
        ev.append(f"after: staged {staged or 'nothing'}; held {sp2.get('held_for_update')}; dev's folder "
                  f"{dev_of(sp2).get('fs_size')}; received on the network card {got} bytes")
        size_kept = abs(dev_of(sp2).get("fs_size", 0) - dev_of(sp1).get("fs_size", -1)) <= (128 << 20)
        ok &= ("RC=3" in up and "not enough free space" in up and "bootc" not in up.split("RC=")[0].lower()
               and not staged and sp2.get("held_for_update") == 0 and size_kept and got < (16 << 20))
        extra.update(need=need, received=got, staged=staged)
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, f"No room: the folder's files leave too little ({tag})",
           "dev's folder filled so that it cannot give the room needed while keeping its headroom; `rouge-update` exits 3 "
           "with the plain message (naming no updater command), nothing is staged or held, the folder keeps its size and "
           "nothing but the image's description is fetched (under 16 MiB received)", "pass" if ok else "fail",
           "\n".join(ev), **extra)


def scrubbed(answers):
    """(clean, why) from what one or two scrubs said, each with the kernel's
    lines on it. Clean is `no errors found`, or, once, superblocks alone that
    are one commit away from the one the scrub expected, and then, after a
    commit, a clean scrub (task T1199). Two harmless cases look like that:
    a power cut between the writes of the two copies leaves one of them a
    commit behind until the next; and a commit writes them a moment before it
    notes its own number as the last (fs/btrfs/transaction.c,
    btrfs_commit_transaction), so a scrub that starts between the two finds
    them a commit ahead."""
    if "no errors found" in answers[0]:
        return True, "clean"
    said = re.search(r"Error summary:(.*)", answers[0])
    kinds = [k.split("=")[0] for k in said.group(1).split()] if said else []
    if kinds != ["super"]:
        return False, f"the scrub found {', '.join(kinds) or 'no answer'}"
    lines = [l for l in answers[0].splitlines() if "scrub: super block" in l]
    near = [re.search(r"has bad generation (\d+) expect (\d+)", l) for l in lines]
    if not lines or not all(m and abs(int(m.group(1)) - int(m.group(2))) == 1 for m in near):
        return False, "a superblock is wrong"
    if len(answers) < 2:
        return False, "a superblock is one commit away: scrub again"
    if "no errors found" in answers[1]:
        return True, "clean after a commit (a superblock was one commit away at the first)"
    return False, "the second scrub found something"


def scrub(v, path):
    """Scrub PATH's file system: (clean, why, all that was said)."""
    answers = []
    while True:
        again = f"btrfs filesystem sync {path}; " if answers else ""
        _, out = v.run(f"dmesg -C; {again}btrfs scrub start -B {path} 2>&1; dmesg | grep -i btrfs | tail -8", timeout=600)
        answers.append(out)
        clean, why = scrubbed(answers)
        if len(answers) == 2 or not why.endswith("scrub again"):
            return clean, why, "\n--- again:\n".join(answers)


def t_room_cut(tag):
    """R3: a power cut while the room is being taken back from dev's folder,
    which has its data in its highest chunks so the take-back moves it."""
    tid = "R3"
    m = dev_machine(tid)
    ev, ok, extra = [], True, {}
    want = layout_blobs(tag)[0]
    v = m.start()
    try:
        v.login(300)
        ok &= signed_in(v, ev)
        v.run(INSECURE)
        sp = space(v)
        dfree = dev_of(sp)["free"]
        # 1 GiB of data at the top of the folder: a file allocated over all
        # but 1.2 GiB of its free space takes the lower chunks, the data is
        # written above it, then the first file is deleted. The take-back
        # must then move the data (measured on the Mac: one shrink moving
        # data takes 1 to 3 s; without data at the top it takes milliseconds
        # and no cut can land in it).
        n = dfree - (1200 << 20)
        _, fo = v.run("setpriv --reuid=dev --regid=dev --init-groups bash -c 'mkdir -p /home/dev/user/r3 && "
                      f"fallocate -l {n} /home/dev/user/r3/below && head -c 1G /dev/urandom > /home/dev/user/r3/data && "
                      "sync -f /home/dev/user && rm /home/dev/user/r3/below && sync -f /home/dev/user' && "
                      "sha256sum /home/dev/user/r3/data > /var/lib/rouge/machine/r3.sha && sync && echo PREPARED",
                      timeout=1800)
        time.sleep(8)
        free = root_free(v)
        extra["root_free_bytes_before"] = free
        sp1 = space(v)
        ev.append(f"1 GiB written above {n} bytes allocated then freed ({'ok' if 'PREPARED' in fo else fo})\n{free_line(free)}\n"
                  f"before: partition free {sp1.get('partition_free')}, dev's folder {dev_of(sp1).get('fs_size')} "
                  f"with {dev_of(sp1).get('free')} free")
        mk = v.mark()
        v.send(f"\n( for i in $(seq 1 3000); do pgrep -f '^rouge-accounts resize ' >/dev/null && {{ echo T262-SHRINKING; break; }}; "
               f"sleep 0.02; done ) & rouge-update --to {REGISTRY}/rouge-test:{tag} > /run/r3.out 2>&1 &\n")
        p, _ = v.wait(r"T262-SHRINKING", 120, since=mk)
        if p is None:
            ev.append("the take-back's resize was not seen within 120 s: no cut made")
            ok = False
        else:
            time.sleep(0.3)
            m.vm.power_cut()
            ev.append("power cut 0.3 s after the take-back's resize was seen")
            time.sleep(3)
            v = m.start()
            v.login(300)
            ok &= signed_in(v, ev)
            v.run(INSECURE)
            clean, why, said = scrub(v, "/home/dev/user")
            _, chk = v.run("sha256sum -c /var/lib/rouge/machine/r3.sha; "
                           "btrfs device stats /home/dev/user | awk '$2 != 0' ; journalctl -b -u rouge-accounts --no-pager "
                           "| grep -E 'shrunk|grown|signed in' | tail -4", timeout=600)
            sp2 = space(v)
            staged = staged_image(v)
            ev.append(f"after the restart:\n{chk}\nscrub: {why}\n{said}\nstaged {staged or 'nothing'}; dev's folder {dev_of(sp2).get('fs_size')}, "
                      f"rule_gap {dev_of(sp2).get('rule_gap')}, held {sp2.get('held_for_update')}")
            intact = chk.count(": OK") == 1 and clean and "_errs" not in chk
            ok &= intact and dev_of(sp2).get("rule_gap") == 0 and sp2.get("held_for_update") == 0
            _, up = v.run(f"rouge-update --to {REGISTRY}/rouge-test:{tag} 2>&1 | tail -6; echo RC=${{PIPESTATUS[0]}}", timeout=3600)
            staged = staged_image(v)
            ev.append(f"--- rouge-update again:\n{up}\nstaged {staged or 'nothing'} (the layout's digest: {want})")
            ok &= "RC=0" in up and staged == want
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, f"A power cut while room is taken back for an update ({tag})",
           "dev's folder holds 1 GiB at its top; the power is cut while rouge-update's take-back is resizing it; after the "
           "restart dev is signed in, the data reads back identical, scrub and the device counters are clean, the rule "
           "holds (rule_gap 0), nothing is held; rouge-update then stages the image", "pass" if ok else "fail",
           "\n".join(ev), **extra)


# -- after going back (task T265, D185) ----------------------------------------

def retag(src, dst):
    """Point the layout's tag `dst` at the image of tag `src`, as a
    publisher moves the name a machine follows; index.json is replaced whole
    (the registry reads it at every request)."""
    path = os.path.join(A.layout, "index.json")
    index = json.load(open(path))
    name = "org.opencontainers.image.ref.name"
    d = [m for m in index["manifests"] if m.get("annotations", {}).get(name) == src][0]
    index["manifests"] = [m for m in index["manifests"] if m.get("annotations", {}).get(name) != dst]
    index["manifests"].append(dict(d, annotations=dict(d.get("annotations", {}), **{name: dst})))
    with open(path + ".new", "w") as f:
        json.dump(index, f)
        f.flush()
        os.fsync(f.fileno())
    os.replace(path + ".new", path)
    return d["digest"]


def drop_tag(tag):
    """The layout's tag `tag` taken away, as a tag that was never published."""
    path = os.path.join(A.layout, "index.json")
    index = json.load(open(path))
    index["manifests"] = [m for m in index["manifests"]
                          if m.get("annotations", {}).get("org.opencontainers.image.ref.name") != tag]
    with open(path + ".new", "w") as f:
        json.dump(index, f)
    os.replace(path + ".new", path)


def publish_index(src, dst):
    """Publish tag `src`'s manifest under `dst` as the published images are:
    an OCI index naming it for two architectures (both entries name the one
    manifest; nothing fetches the other). Returns the index's digest."""
    import hashlib
    path = os.path.join(A.layout, "index.json")
    name = "org.opencontainers.image.ref.name"
    d = [m for m in json.load(open(path))["manifests"] if m.get("annotations", {}).get(name) == src][0]
    entry = {k: d[k] for k in ("mediaType", "digest", "size")}
    body = json.dumps({"schemaVersion": 2, "mediaType": "application/vnd.oci.image.index.v1+json",
                       "manifests": [dict(entry, platform={"architecture": a, "os": "linux"}) for a in ("amd64", "arm64")]}).encode()
    digest = "sha256:" + hashlib.sha256(body).hexdigest()
    with open(os.path.join(A.layout, "blobs", "sha256", digest[7:]), "wb") as f:
        f.write(body)
    tagged = retag(src, dst)
    index = json.load(open(path))
    for m in index["manifests"]:
        if m.get("annotations", {}).get(name) == dst and m["digest"] == tagged:
            m.update(mediaType="application/vnd.oci.image.index.v1+json", digest=digest, size=len(body))
    with open(path + ".new", "w") as f:
        json.dump(index, f)
    os.replace(path + ".new", path)
    return digest


def update_status(v):
    """`rouge-update status --json`, as an object ({} when it cannot be read)."""
    _, out = v.run("rouge-update status --json 2>/dev/null")
    try:
        return json.loads(out[out.index("{"): out.rindex("}") + 1])
    except ValueError:
        return {}


def aside_of(st):
    return (st.get("set_aside") or {}).get("digest")


def kept_of(st):
    return (st.get("kept") or {}).get("digest")


def restart(v, ev, what, settled=False):
    mk = v.mark()
    v.send("\nsystemctl reboot\n")
    p, _ = v.wait([vmtest.LOGIN], 400, since=mk)
    if p is None:
        ev.append(f"--- {what}: no login after the restart")
        return False
    v.login(60)
    v.run(INSECURE)
    # For an --auto that follows: it installs nothing on a first start, where
    # a command typed by hand waits (those are typed at once, on purpose).
    if settled and not uncounted(v)[0]:
        ev.append(f"--- {what}: the start was not marked good")
        return False
    return True


def typed_at(v):
    """Seconds since the kernel started, as a command is typed."""
    return float(v.run("cut -d' ' -f1 /proc/uptime")[1].split()[0])


def waited(v, typed):
    """How long a command typed then had to wait for this start's check."""
    _, out = v.run("systemctl show -P ActiveEnterTimestampMonotonic systemd-bless-boot.service")
    at = int(out.split()[0]) / 1e6
    return (f"typed {typed:.1f} s into the start; not a counted start" if not at else
            f"typed {typed:.1f} s into the start; checked at {at:.1f} s: it waited {max(0, at - typed):.1f} s")


def history_of(st):
    return [(h.get("digest", "")[:19], h.get("closed_by")) for h in st.get("history") or []]


def t_back(works, left, later, order_tags=()):
    """B1 to B6 (task T265): every path a person can take after going back,
    on one machine, with the record read after each restart. The machine
    follows the layout's tag `follow`, which the test moves as a publisher
    would: to `works` (first, so that every version on the disk follows the
    tag: after a going back, the machine follows what the version gone back
    to followed, and A was installed under a name of its own), to `left` (the
    version the person goes back from), then to `later` (a version that is
    neither running, staged nor set aside: A's image, which the disk no
    longer holds by then). B7 (stage B), with `order_tags` (X, OLDER,
    NEWER: tags whose images carry versions, OLDER's older than X's and
    NEWER's later), goes on on the same machine after B6: versions put in
    order. B4 also reads `status` between --again and the restart: the
    version one goes forward to is not called the one kept to go back to."""
    from integrity import Verdicts
    parts = {"B1": ["first", "update", "back", "restart", "record", "where"],
             "B2": ["nothing staged", "said", "no room"],
             "B3": ["nothing staged", "one line"],
             "B4": ["instant", "status", "runs", "record"],
             "B5": ["back", "later taken", "still set aside", "record closed", "kept", "dropped"],
             "B6": ["restart", "noticed", "skipped", "kept"]}
    if order_tags:
        parts["B7"] = ["versioned", "older: auto", "older: by hand", "later taken", "later runs", "named: kept",
                       "named: older"]
    V = Verdicts(parts)
    tid = "B"
    m = Machine(tid, overlay(tid))
    w, x, y = layout_blobs(works)[0], layout_blobs(left)[0], layout_blobs(later)[0]
    follow = f"{REGISTRY}/rouge-test:follow"
    extra = {}
    v = m.start()
    try:
        v.login(300)
        v.run(INSECURE)
        V.note("B1", "first", True, f"A runs {image_digest(v)}; {works} is {w}, {left} is {x}, {later} is {y}")
        # B1: follow -> works, then -> left; back from left; restart.
        retag(works, "follow")
        rc, out = v.run(f"(rouge-update --to {follow} 2>&1 | tail -3; exit ${{PIPESTATUS[0]}})", timeout=3600)
        V.note("B1", "first", rc == 0 and staged_image(v) == w, f"follow -> {works}; rouge-update --to {follow}: status {rc}\n{out}")
        V.note("B1", "first", restart(v, V.ev["B1"], works) and image_digest(v) == w, f"after the restart: runs {image_digest(v)}")
        retag(left, "follow")
        typed = typed_at(v)
        rc, out = v.run("rouge-update > /run/b1.out 2>&1; rc=$?; grep 'waiting until' /run/b1.out; tail -3 /run/b1.out; "
                        "(exit $rc)", timeout=3600)
        V.note("B1", "update", rc == 0 and staged_image(v) == x,
               f"follow -> {left}; rouge-update: status {rc}; {waited(v, typed)}\n{out}")
        V.note("B1", "update", restart(v, V.ev["B1"], left) and image_digest(v) == x, f"after the restart: runs {image_digest(v)}")
        rc, out = v.run("rouge-update back 2>&1")
        st0 = update_status(v)
        V.note("B1", "back", rc == 0 and "at the next restart" in out and "set aside" in out and "bootc" not in out
               and "Next boot" not in out and st0.get("next_start") == "kept" and aside_of(st0) == x
               and st0.get("next_change") == "back",
               f"rouge-update back: status {rc}\n{out}\nstatus: next start {st0.get('next_start')}, next change "
               f"{st0.get('next_change')}, set aside {aside_of(st0)}")
        V.note("B1", "restart", restart(v, V.ev["B1"], "back") and image_digest(v) == w, f"after the restart: runs {image_digest(v)}")
        st = update_status(v)
        a, a0 = st.get("set_aside") or {}, st0.get("set_aside") or {}
        V.note("B1", "record", aside_of(st) == x and a.get("how") == "back" and kept_of(st) == x and a.get("went_back_to") == w
               and a.get("since") and a.get("since") == a0.get("since") and a.get("on_disk") is True
               and st.get("can_install_again") is True and st.get("record") == "ok" and st.get("follows") == follow,
               f"status after the restart: set aside {aside_of(st)} (how {a.get('how')}, since {a.get('since')}; before the restart "
               f"since {a0.get('since')}), went back to {a.get('went_back_to')}, kept {kept_of(st)}, on the disk {a.get('on_disk')}, "
               f"can install again {st.get('can_install_again')}, record {st.get('record')}, follows {st.get('follows')}")
        _, where = v.run("findmnt -no FSTYPE,FSROOT /var/lib/rouge/machine; findmnt -no FSTYPE /var; findmnt -no FSTYPE /etc; "
                         "stat -c '%a %U %n' /var/lib/rouge/machine/update /var/lib/rouge/machine/update/record.json")
        V.note("B1", "where", re.search(r"btrfs\s+/@machine", where) is not None and "700 root" in where and "600 root" in where,
               f"where the record lives (and /var, /etc):\n{where}")
        # B2: by hand, the name gives the version set aside.
        rc, out = v.run("S=$(date +%s); rouge-update > /run/b2.out 2>&1; echo RC=$?; "
                        "echo ROOMS=$(journalctl -u rouge-accounts --since @$S --no-pager -o cat | grep -c 'held free'); cat /run/b2.out",
                        timeout=600)
        V.note("B2", "nothing staged", "RC=0" in out and not staged_image(v), f"rouge-update:\n{out}\nstaged {staged_image(v) or 'nothing'}")
        said = out.split("ROOMS=", 1)[-1]
        V.note("B2", "said", "went back from this version" in said and "rouge-update --again" in said and "bootc" not in said
               and "?" not in said, "says what happened, how to install it anyway, asks nothing, names no updater command")
        V.note("B2", "no room", "ROOMS=0" in out, "no room asked")
        # B3: --auto: one line, nothing staged.
        _, out = v.run("rouge-update --auto > /run/b3.out 2>&1; echo RC=$?; wc -l < /run/b3.out; cat /run/b3.out")
        lines = re.findall(r"^RC=(\d+)\n\s*(\d+)\n", out, re.M)
        V.note("B3", "nothing staged", "RC=0" in out and not staged_image(v), f"rouge-update --auto:\n{out}")
        V.note("B3", "one line", lines == [("0", "1")] and "set aside" in out, f"exit status and lines: {lines}")
        # B4: --again: instant, nothing downloaded; the version runs after a restart.
        _, rx0 = v.run(rx_bytes_cmd())
        t0 = time.time()
        rc, out = v.run("rouge-update --again 2>&1", timeout=600)
        secs = time.time() - t0
        _, rx1 = v.run(rx_bytes_cmd())
        got = int(re.findall(r"\d+", rx1)[-1]) - int(re.findall(r"\d+", rx0)[-1])
        extra["again_seconds"], extra["again_received"] = round(secs, 1), got
        V.note("B4", "instant", rc == 0 and secs < 60 and got < (1 << 20) and "nothing was downloaded" in out and "Next boot" not in out,
               f"rouge-update --again: status {rc}, {secs:.1f} s, {got} bytes received\n{out}")
        # Seen on the lab PC (stage A): status then called LEFT, which one
        # goes forward to, "the version kept to go back to".
        _, text = v.run("rouge-update status 2>&1")
        st = update_status(v)
        kept_line = (re.findall(r"^Kept to go back to:.*$", text, re.M) or [""])[-1]
        at_line = (re.findall(r"^At the next restart:.*$", text, re.M) or [""])[-1]
        V.note("B4", "status", x[:19] not in kept_line and w[:19] in kept_line and x[:19] in at_line
               and "installed again" in at_line and st.get("next_change") == "again"
               and ((st.get("after_restart") or {}).get("running") or {}).get("digest") == x
               and ((st.get("after_restart") or {}).get("kept") or {}).get("digest") == w,
               f"rouge-update status before the restart:\n{text}\nnext change {st.get('next_change')}, after the restart "
               f"{st.get('after_restart')}")
        V.note("B4", "runs", restart(v, V.ev["B4"], "again") and image_digest(v) == x, f"after the restart: runs {image_digest(v)}")
        st = update_status(v)
        V.note("B4", "record", st.get("set_aside") is None and history_of(st)[-1:] == [(x[:19], "again")] and kept_of(st) == w,
               f"status: set aside {aside_of(st)}, history {history_of(st)}, kept {kept_of(st)}")
        # B5: back again; then a later version under the tag: taken, record closed.
        rc, out = v.run("rouge-update back 2>&1")
        ok = rc == 0 and restart(v, V.ev["B5"], "back", settled=True)
        V.note("B5", "back", ok and image_digest(v) == w and aside_of(update_status(v)) == x,
               f"rouge-update back: status {rc}\n{out}\nafter the restart: runs {image_digest(v)}")
        idx = publish_index(later, "follow")
        # Through the unit the timer starts, under the unit's own limits, and
        # not from this shell (task T1228).
        _, out = v.run("S=$(date +%s); systemctl start rouge-update.service; "
                       "echo RESULT=$(systemctl show -P Result rouge-update.service) RC=$?; "
                       "journalctl -u rouge-update.service --since @$S --no-pager -o cat | tail -8", timeout=3600)
        st = update_status(v)
        V.note("B5", "later taken", "RESULT=success" in out and staged_image(v) == y, f"follow -> {later}, published as an index of two "
               f"architectures ({idx}); rouge-update.service: staged {staged_image(v) or 'nothing'} (the updater "
               f"reports the platform's manifest {y}, not the index)\n{out}")
        V.note("B5", "still set aside", aside_of(st) == x and kept_of(st) == x and st.get("can_go_back") is False,
               f"until {later} runs, {left} is still the version kept: set aside {aside_of(st)}, kept {kept_of(st)}, "
               f"can go back {st.get('can_go_back')}")
        # A version set aside is closed by a later one once that one has been
        # good, not while it is on its first start.
        ok = restart(v, V.ev["B5"], later, settled=True)
        st = update_status(v)
        V.note("B5", "record closed", st.get("set_aside") is None and history_of(st)[-1:] == [(x[:19], "later")],
               f"after the restart: set aside {aside_of(st)}, history {history_of(st)}")
        _, deps = v.run("bootc status --json | python3 -c 'import json,sys; s=json.load(sys.stdin)[\"status\"]; "
                        "print(\"DEPS\", *[(s.get(k) or {}).get(\"image\", {}).get(\"imageDigest\") for k in (\"booted\", \"staged\", \"rollback\")], "
                        "*[d[\"image\"][\"imageDigest\"] for d in s.get(\"otherDeployments\") or []])'; " + STATE_CMD)
        V.note("B5", "kept", ok and image_digest(v) == y and kept_of(st) == w,
               f"after the restart: runs {image_digest(v)}, kept {kept_of(st)} (the version that worked: {w})")
        V.note("B5", "dropped", "DEPS" in deps and x not in deps.split("STATE")[0],
               f"the updater's deployments, and its state folders (the one left is collected at the next update):\n{deps.strip()}")
        # B6: the updater's own rollback, noticed at the next run.
        v.run("bootc rollback 2>&1 | tail -1")
        V.note("B6", "restart", restart(v, V.ev["B6"], "the updater's own rollback", settled=True) and image_digest(v) == w,
               f"bootc rollback, restart: runs {image_digest(v)}")
        rc, out = v.run("rouge-update --auto 2>&1", timeout=600)
        st = update_status(v)
        a = st.get("set_aside") or {}
        V.note("B6", "noticed", aside_of(st) == y and a.get("how") == "noticed" and a.get("went_back_to") == w,
               f"status: set aside {aside_of(st)}, how {a.get('how')}, went back to {a.get('went_back_to')}")
        V.note("B6", "skipped", rc == 0 and not staged_image(v) and "set aside" in out, f"rouge-update --auto: status {rc}\n{out}")
        ok = restart(v, V.ev["B6"], "one more restart")
        st = update_status(v)
        V.note("B6", "kept", ok and aside_of(st) == y and (st.get("set_aside") or {}).get("how") == "noticed",
               f"after one more restart: set aside {aside_of(st)}")
        if order_tags:
            try:
                t_order(v, V, order_tags, w, y)
            except Exception as e:  # noqa: BLE001
                V.note("B7", "harness", False, f"harness error: {e!r}")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        V.note("B1", "harness", False, f"harness error: {e!r}")
    finally:
        m.stop()
    titles = {
        "B1": ("An update, then back, then a restart",
               f"follow -> {works}, `rouge-update --to` it, restart; follow -> {left}, `rouge-update`, restart; `rouge-update back` "
               f"says a restart applies it, sets {left} aside and shows nothing of the updater's own; after the restart {works} runs "
               f"and `status --json` says {left} is set aside (how: back, since the same time as before the restart, gone back to "
               f"{works}), on the disk and can be installed again; the record is on @machine, its folder 0700 and file 0600, root's"),
        "B2": ("By hand, the name gives the version set aside",
               "`rouge-update` exits 0, stages nothing and asks no room; it says when this computer went back from it and how to "
               "install it anyway, asks nothing and names no updater command"),
        "B3": ("--auto, the name gives the version set aside", "exit 0, exactly one line, nothing staged"),
        "B4": ("--again, the version set aside still on the disk",
               f"exit 0 in under a minute with under 1 MiB received; before the restart `status` names {left} in the line "
               f"of the next restart (installed again) and not as the version kept to go back to, which is {works}, after "
               f"the restart (`status --json`: next change again); {left} runs after the restart; the record closed "
               f"(installed again) and {works} kept"),
        "B5": ("Back again, then a later version published",
               f"`back` and a restart: {works} runs, {left} set aside; follow -> {later} (A's image, no longer on the disk): "
               f"published as an index of two architectures, `rouge-update.service` started stages it (the updater reports the platform's "
               f"manifest), {left} stays set aside and kept until the restart (`back` not offered); after the restart {later} runs, "
               f"the record is closed (a later version), {works} (the version that worked) is kept, and {left} is not among the "
               f"updater's deployments"),
        "B6": ("The updater's own rollback, noticed",
               f"`bootc rollback` and a restart: {works} runs; the next `rouge-update --auto` sets {later} aside (how: noticed, gone "
               f"back to {works}), skips it and stages nothing; the record holds after one more restart"),
    }
    if order_tags:
        xt, ot, nt, mt = order_tags
        titles["B7"] = ("Versions in order: an older version is never taken, a later one is",
                        f"follow -> {xt} (a version; {works}, which runs, has none): `rouge-update --auto` stages it, it runs "
                        f"after a restart with its number shown, and {later}, set aside and unversioned, is closed (a later "
                        f"version runs); follow -> {ot} (older than {xt}, not on the disk): `--auto` exits 0 with one line saying "
                        f"it is older, stages nothing; by hand exits 0, says it is older than the version this computer runs, "
                        f"with both numbers, asks nothing, names no updater command, asks no room, stages nothing; follow -> "
                        f"{nt} (later): `--auto` stages it, `status --json` says an update waits and that after the restart "
                        f"{nt} runs and {xt} is kept; after the restart {nt} runs with its number, {xt} kept. Then by "
                        f"hand under their own tags (not ordered by number, the coordinator's ruling): `--to` {xt}, the "
                        f"version kept, stages nothing and says `back` starts it; `--to` {mt} (older than {nt}, not on the "
                        f"disk) is staged, with one sentence saying it is older, both numbers, and that it is taken because "
                        f"it was named")
    for t, (title, crit) in titles.items():
        record(t, title, crit, "pass" if V.passed(t) else "fail", "\n".join(V.ev[t]), **(extra if t == "B4" else {}))


def t_order(v, V, tags, works, set_aside):
    """B7 (task T265, stage B), on t_back's machine after B6 (WORKS runs,
    unversioned; SET_ASIDE is set aside and kept): the name the machine
    follows moves to X (a version), then to OLDER (older than X, not on the
    disk), then to NEWER (later than X). Then, by hand, `--to` names under
    their own tag (versions are ordered only within the name followed, the
    coordinator's ruling): X, now the version kept, is answered by digest
    (back starts it), and NAMED (older than NEWER, not on the disk) is staged
    with one sentence saying it is older."""
    xt, ot, nt, mt = tags
    (xd, od, nd, md), (xv, ov, nv, mv) = [layout_blobs(t)[0] for t in tags], [label_of(t) for t in tags]
    ev = V.ev["B7"]
    V.note("B7", "versioned", rouge_version.compare(ov, xv) < 0 < rouge_version.compare(nv, xv),
           f"{xt} is {xd} ({xv}), {ot} is {od} ({ov}), {nt} is {nd} ({nv})")
    retag(xt, "follow")
    rc, out = v.run("(rouge-update --auto 2>&1 | tail -3; exit ${PIPESTATUS[0]})", timeout=3600)
    staged = staged_image(v)
    ok = rc == 0 and staged == xd and restart(v, ev, xt, settled=True)
    st = update_status(v)
    V.note("B7", "versioned", ok and image_digest(v) == xd and versions_shown(v)[0] == xv and kept_of(st) == works
           and st.get("set_aside") is None and history_of(st)[-1:] == [(set_aside[:19], "later")],
           f"follow -> {xt}; rouge-update --auto: status {rc}, staged {staged or 'nothing'}\n{out}\nafter the restart: runs "
           f"{image_digest(v)}, shown as {versions_shown(v)[0]}, kept {kept_of(st)}, set aside {aside_of(st)}, history "
           f"{history_of(st)}")
    retag(ot, "follow")
    # This first run after X runs also writes the closing of SET_ASIDE to the
    # record, with its own line (status only showed it): that line is not
    # counted, the decision is one line.
    _, out = v.run("rouge-update --auto > /run/b7a.out 2>&1; echo RC=$?; grep -vc 'is no longer set aside' /run/b7a.out; "
                   "cat /run/b7a.out", timeout=600)
    lines = re.findall(r"^RC=(\d+)\n\s*(\d+)\n", out, re.M)
    V.note("B7", "older: auto", lines == [("0", "1")] and "older" in out and not staged_image(v),
           f"follow -> {ot}; rouge-update --auto (exit status, and lines but the record's closing {lines}):\n{out}\n"
           f"staged {staged_image(v) or 'nothing'}")
    rc, out = v.run("S=$(date +%s); rouge-update > /run/b7h.out 2>&1; echo RC=$?; "
                    "echo ROOMS=$(journalctl -u rouge-accounts --since @$S --no-pager -o cat | grep -c 'held free'); cat /run/b7h.out",
                    timeout=600)
    said = out.split("ROOMS=", 1)[-1]
    V.note("B7", "older: by hand", "RC=0" in out and "ROOMS=0" in out and not staged_image(v)
           and "older than the version this computer runs" in said and ov in said and xv in said
           and "bootc" not in said and "?" not in said,
           f"rouge-update:\n{out}\nstaged {staged_image(v) or 'nothing'}")
    retag(nt, "follow")
    rc, out = v.run("(rouge-update --auto 2>&1 | tail -3; exit ${PIPESTATUS[0]})", timeout=3600)
    st = update_status(v)
    after = st.get("after_restart") or {}
    V.note("B7", "later taken", rc == 0 and staged_image(v) == nd and st.get("next_change") == "update"
           and (after.get("running") or {}).get("digest") == nd and (after.get("kept") or {}).get("digest") == xd,
           f"follow -> {nt}; rouge-update --auto: status {rc}, staged {staged_image(v) or 'nothing'}\n{out}\n"
           f"status: next change {st.get('next_change')}, after the restart {after}")
    ok = restart(v, ev, nt)
    st = update_status(v)
    V.note("B7", "later runs", ok and image_digest(v) == nd and versions_shown(v)[0] == nv and kept_of(st) == xd,
           f"after the restart: runs {image_digest(v)}, shown as {versions_shown(v)[0]}, kept {kept_of(st)}")
    typed = typed_at(v)
    rc, out = v.run(f"rouge-update --to {REGISTRY}/rouge-test:{xt} 2>&1", timeout=600)
    V.note("B7", "named: kept", rc == 0 and "rouge-update back" in out and "older" not in out and not staged_image(v),
           f"rouge-update --to {REGISTRY}/rouge-test:{xt} ({xv}, the version kept): status {rc}, staged "
           f"{staged_image(v) or 'nothing'}; {waited(v, typed)}\n{out}")
    rc, out = v.run(f"(rouge-update --to {REGISTRY}/rouge-test:{mt} 2>&1 | tail -6; exit ${{PIPESTATUS[0]}})", timeout=3600)
    said = [x for x in out.splitlines() if "taken because it was named" in x]
    V.note("B7", "named: older", rc == 0 and staged_image(v) == md and len(said) == 1 and mv in said[0] and nv in said[0]
           and "?" not in said[0],
           f"rouge-update --to {REGISTRY}/rouge-test:{mt} ({mv}, older than {nv}, not on the disk): status {rc}, staged "
           f"{staged_image(v) or 'nothing'}\n{out}")


# -- a version that may not be skipped (task T1489) ----------------------------

def then_times(v):
    """This start, in seconds of its monotonic clock: when it was marked good
    (0: never), and when rouge-update-then.service wrote its first line and
    that it had staged (None: no such line)."""
    _, out = v.run("systemctl show -P ActiveEnterTimestampMonotonic systemd-bless-boot.service")
    times = [int(out.split()[0]) / 1e6]
    for said in (": rouge-update: ", ": Staged "):
        _, out = v.run(f"journalctl -b -u rouge-update-then.service -o short-monotonic --no-pager | grep -m1 '{said}'")
        at = re.search(r"\[\s*(\d+\.\d+)\]", out)
        times.append(float(at[1]) if at else None)
    return times


def t_between(between, newest, later):
    """ST1 to ST3: the machine was installed following the tag `follow`, and
    runs A, which has no version and so is older than every version. The tags
    BETWEEN, NEWEST and LATER are versioned; NEWEST's and LATER's images list
    BETWEEN's version as one not to be skipped, which the updater then looks
    for under its number."""
    from integrity import Verdicts
    V = Verdicts({"ST1": ["follows", "said", "nothing staged", "unsigned refused"],
                  "ST2": ["between staged", "two restarts", "runs", "newest staged by itself", "after the good mark",
                          "runs newest"],
                  "ST3": ["straight", "not looked for"]})
    tid = "ST"
    m = Machine(tid, overlay(tid))
    version = label_of(between)
    b, n, l = (layout_blobs(t)[0] for t in (between, newest, later))
    v = m.start()
    try:
        v.login(300)
        v.run(INSECURE)
        retag(newest, "follow")
        drop_tag(version)
        V.note("ST1", "follows", followed(v).endswith("/rouge-test:follow"), f"follows {followed(v)}")
        rc, out = v.run("rouge-update 2>&1", timeout=600)
        said = f"This update needs version {version} first, and {version} cannot be found. Nothing was changed."
        V.note("ST1", "said", rc == 1 and said in out, f"rouge-update, no tag {version}: status {rc}\n{out}")
        V.note("ST1", "nothing staged", not staged_image(v), f"staged {staged_image(v) or 'nothing'}")
        # Published under its number, but not signed (task T1546): it is
        # asked for a signature like any other version.
        retag(between + "-unsigned", version)
        rc, out = v.run("(rouge-update > /run/st1.out 2>&1; r=$?; tail -6 /run/st1.out; exit $r)", timeout=3600)
        st = update_status(v)
        V.note("ST1", "unsigned refused", rc == 4 and NOT_OURS in out and not staged_image(v)
               and st.get("set_aside") is None, f"tag {version} on an unsigned image: rouge-update: status {rc}, staged "
               f"{staged_image(v) or 'nothing'}, set aside {st.get('set_aside')}\n{out}")
        retag(between, version)
        rc, out = v.run("(rouge-update > /run/st2.out 2>&1; r=$?; grep restarts /run/st2.out; tail -4 /run/st2.out; exit $r)",
                        timeout=3600)
        V.note("ST2", "between staged", rc == 0 and staged_image(v) == b, f"tag {version} published; rouge-update: status {rc}, "
               f"staged {staged_image(v) or 'nothing'} ({version} is {b}, the newest {n})\n{out}")
        st = update_status(v)
        V.note("ST2", "two restarts", "takes 2 restarts" in out and (st.get("then") or {}).get("digest") == n,
               f"status: then {st.get('then')}")
        ok = restart(v, V.ev["ST2"], version)
        V.note("ST2", "runs", ok and image_digest(v) == b, f"after the restart: runs {image_digest(v)}")
        # rouge-update-then.service, with nobody typing anything: its first try
        # can come before this start's registry setting above, and it tries
        # again.
        end = time.time() + 900
        # Until it has ended too: what it staged is counted after bootc is done.
        while time.time() < end:
            _, active = v.run("echo ACTIVE=$(systemctl is-active rouge-update-then.service)")
            if staged_image(v) == n and "ACTIVE=inactive" in active:
                break
            time.sleep(15)
        _, log = v.run("journalctl -b -u rouge-update-then.service --no-pager -o cat | tail -15")
        st = update_status(v)
        V.note("ST2", "newest staged by itself", staged_image(v) == n and st.get("then") is None,
               f"rouge-update-then.service: staged {staged_image(v) or 'nothing'}, then {st.get('then')}\n{log}")
        # The start BETWEEN is on was counted: what the service says it does
        # comes after the start was marked good, by this start's own clock.
        good_at, began, staged = then_times(v)
        V.note("ST2", "after the good mark", None not in (began, staged) and 0 < good_at < began <= staged,
               f"seconds since the kernel started: marked good at {good_at or 'never'}; rouge-update-then.service's "
               f"first line at {began}, staged at {staged}")
        ok = restart(v, V.ev["ST2"], "the newest")
        st = update_status(v)
        V.note("ST2", "runs newest", ok and image_digest(v) == n and kept_of(st) == b and st.get("then") is None,
               f"after the restart: runs {image_digest(v)}, kept {kept_of(st)}, then {st.get('then')}")
        good, names = uncounted(v)
        drop_tag(version)
        retag(later, "follow")
        offset = os.path.getsize(A.reglog)
        rc, out = v.run("(rouge-update --auto 2>&1 | tail -6; exit ${PIPESTATUS[0]})", timeout=3600)
        V.note("ST3", "straight", good and rc == 0 and staged_image(v) == l, f"the newest is good ({names}); follow -> "
               f"{later}, no tag {version}: rouge-update --auto: status {rc}, staged {staged_image(v) or 'nothing'}\n{out}")
        asked = [r["path"] for r in registry_since(offset) if r["path"].endswith("/manifests/" + version)]
        V.note("ST3", "not looked for", not asked, f"requests for {version}: {asked}")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        V.note("ST1", "harness", False, f"harness error: {e!r}")
    finally:
        m.stop()
    for t, title, crit in (
            ("ST1", "A version that may not be skipped and is not published",
             f"`rouge-update` exits 1 with the one sentence that {version} is needed and cannot be found, and stages "
             f"nothing; with {version} published unsigned it exits 4, and stages nothing"),
            ("ST2", "An update over a version that may not be skipped",
             f"`rouge-update` stages {between} ({version}) and says two restarts, `status --json` names the newest as still "
             f"to come; after the restart rouge-update-then.service stages the newest by itself, once that start has been "
             f"marked good; after one more restart it runs, {between} is kept and nothing is left to come"),
            ("ST3", "A computer that is new enough goes straight",
             f"with a later version listing the same {version}, and no tag for it: staged directly, and {version} is "
             f"never asked for")):
        record(t, title, crit, "pass" if V.passed(t) else "fail", "\n".join(V.ev[t]))


# -- a withdrawn signing key (task T1937, D440) --------------------------------

# What the programs on the EFI partition are signed with, by the image's own
# reader; "-" where there is none.
SIGNERS = ("e=$(bootctl --print-esp-path); for f in $e/EFI/systemd/systemd-boot*.efi $e/EFI/BOOT/BOOT*.EFI $e/EFI/ROUGE/BOOT*.EFI "
           "$e/EFI/Linux/*.efi $e/EFI/Linux/bootc/*.efi; do echo \"SIGNER ${f#$e/} "
           "$(python3 -I /usr/lib/rouge/update/rouge_signer.py signer $f 2>/dev/null || echo -)\"; done")
LISTED = ("python3 -I -c 'import sys; sys.path.insert(0, \"/usr/lib/rouge/update\"); import rouge_signer as r; "
          "print(\"LISTED\", *[h.hex() for h in r.revoked(\"/sys/firmware/efi/efivars\")])'")
WITHDRAWAL = "cat /var/lib/rouge/machine/update/withdrawal.json 2>/dev/null; echo"
# What a cut is made of: rouge-update's own step, stopped at the AT-th of its
# writes (before and after each), so that the power can be cut there.
CUT_KEYS = """import importlib.machinery, importlib.util, sys, time
sys.path.insert(0, "/usr/lib/rouge/update")
import rouge_signer
loader = importlib.machinery.SourceFileLoader("u", "/usr/bin/rouge-update")
u = importlib.util.module_from_spec(importlib.util.spec_from_loader("u", loader))
loader.exec_module(u)
at, seen = int(sys.argv[1]), [0]
def here():
    seen[0] += 1
    if seen[0] == at:
        print("CUT-" + "HERE", flush=True)
        time.sleep(600)
def around(real):
    def f(*a):
        here()
        r = real(*a)
        here()
        return r
    return f
rouge_signer.replace = around(rouge_signer.replace)
u.make_writable = around(u.make_writable)
rouge_signer.note = around(rouge_signer.note)
# Inside a replacement too: after the new file is written, and after it has
# the name (and the same round what is noted beside the record).
rouge_signer.os.rename = around(rouge_signer.os.rename)
u.run_keys()
print("RAN-" + "THROUGH", seen[0], flush=True)
"""


def signer_of(tag):
    _, man = layout_blobs(tag)
    cfg = json.load(open(os.path.join(A.layout, "blobs", "sha256", man["config"]["digest"].split(":")[1])))
    return cfg["config"]["Labels"]["org.rouge.boot.signer"]


def signers_on(v):
    _, out = v.run(SIGNERS)
    return dict(re.findall(r"SIGNER (\S+) (\S+)", out))


def listed(v):
    _, out = v.run(LISTED)
    m = re.search(r"^LISTED(.*)$", out, re.M)
    return None if m is None else m[1].split()


def withdrawal(v, state, timeout=900):
    """The unit's last word, waited for until it is `state`."""
    return wait_for(v, WITHDRAWAL, rf'"state": "{state}"', timeout)


def t_signers():
    """K1 to K5: the machine runs A, signed by generation 1. two, three and
    panic are generation 2 and carry the notice that withdraws generation 1;
    old is a later release of generation 1, and liar is old under a label that
    names generation 2."""
    from integrity import Verdicts
    V = Verdicts({"K1": ["falls back", "waits", "status", "loader", "not listed", "not its own"],
                  "K2": ["given", "listed", "kept", "second", "status"],
                  "K3": ["refused by the updater", "refused by the firmware", "starts again", "unstaged"],
                  "K4": ["falls back", "back"],
                  "K5": ["cuts before the notice", "cuts around the notice", "given after the cuts"]})
    first, second = signer_of("a"), signer_of("two")
    loaders = ("EFI/systemd/systemd-bootx64.efi", "EFI/BOOT/BOOTX64.EFI")
    marks = "cat /home/dev/user/k-mark /var/lib/rouge/machine/k-mark 2>&1 | tr '\\n' ' '"
    ev = V.ev["K1"]
    m = dev_machine("K")
    v = m.start()
    try:
        v.login(300)
        v.run(INSECURE)
        # The person's folder is open once dev is signed in.
        signed_in(v, ev)
        v.run("setpriv --reuid=dev --regid=dev --init-groups bash -c 'echo person > /home/dev/user/k-mark' && "
              "echo area > /var/lib/rouge/machine/k-mark")
        a = image_digest(v)
        # An update of the new generation that does not start: A runs on.
        ok = follow_to(v, "panic", ev)
        mk = v.mark()
        # Not a restart a person waits for: three failing starts are in it.
        person_times.cut(v, "the version that starts panics")
        v.send("\nsystemctl reboot\n")
        V.note("K1", "falls back", ok and went_back(v, a, mk, 900) and image_digest(v) == a,
               f"an update to panic (generation 2) from A: runs {image_digest(v)}, A is {a}")
        first_version(v, ev)
        ok, out = withdrawal(v, "waits")
        V.note("K1", "waits", ok and "kept to go back" in out, f"with A kept: {out}")
        said = update_status(v).get("withdrawal") or {}
        V.note("K1", "status", said.get("state") == "waits" and "kept to go back" in str(said.get("why")),
               f"status --json: {said}")
        who = signers_on(v)
        V.note("K1", "loader", all(who.get(p) == second for p in loaders), f"signers on the partition: {who}")
        V.note("K1", "not listed", listed(v) == [], f"dbx lists {listed(v)}")
        # The kept version's start file replaced by the running one's: of the
        # newer key, and not its own.
        _, out = v.run("e=$(bootctl --print-esp-path); read r k < <(bootc status --json | python3 -c 'import json,sys; "
                       "s=json.load(sys.stdin)[\"status\"]; print(*[s[x][\"composefs\"][\"verity\"] for x in "
                       "(\"booted\", \"rollback\")])'); f=$e/EFI/Linux/bootc/bootc_composefs-$k.efi; "
                       "cp $e/EFI/Linux/bootc/bootc_composefs-$r.efi $f; sync $f; a=$(sha256sum <$f); "
                       "rouge-update keys; [ \"$a\" = \"$(sha256sum <$f)\" ] && echo UNTOUCHED")
        _, noted_ = v.run(WITHDRAWAL)
        V.note("K1", "not its own", "UNTOUCHED" in out and "is not its own" in noted_ and listed(v) == [],
               f"the kept version's file replaced: {out}\n{noted_}")

        ev = V.ev["K2"]
        ok = follow_to(v, "three", ev) and reboot_until_login(v)[0]
        good, names = uncounted(v)
        # Two notices: one a start, the older first.
        ok2, out = wait_for(v, WITHDRAWAL, "one notice was given", 900)
        V.note("K2", "given", ok and good and ok2, f"after three is good ({names}): {out}")
        V.note("K2", "listed", listed(v) == [first], f"dbx lists {listed(v)}; A's generation is {first}")
        ok = restart(v, ev, "after the notice", settled=True) and signed_in(v, ev)
        _, out = v.run(marks)
        V.note("K2", "kept", ok and "person" in out and "area" in out,
               f"after a restart: a person's folder and the machine area hold: {out}")
        ok2, out = withdrawal(v, "given")
        both = listed(v) or []
        V.note("K2", "second", ok2 and len(both) == 2 and first in both, f"the second notice: {out}; dbx lists {both}")
        _, st = v.run("rouge-update status")
        V.note("K2", "status", "Older signing key" not in st, f"status:\n{st}")

        ev = V.ev["K3"]
        three = image_digest(v)
        retag("old", "follow")
        rc, out = v.run(f"(rouge-update --to {REGISTRY}/rouge-test:follow 2>&1 | tail -4; exit ${{PIPESTATUS[0]}})",
                        timeout=3600)
        V.note("K3", "refused by the updater", rc == 1 and "no longer accepts" in out and not staged_image(v),
               f"rouge-update to a later release of generation 1: status {rc}, staged {staged_image(v) or 'nothing'}\n{out}")
        # Past the updater: the updater's own command writes its start file,
        # which is then asked of the loader once.
        # By hand it asks nobody for room, as the updater does (R1): dev signs
        # out, which gives back what the folder held.
        # Under another name than the one followed: bootc does nothing for that.
        rc, out = v.run(f"(rouge-accounts signout dev && bootc switch {REGISTRY}/rouge-test:old) >/run/k.log 2>&1; r=$?; "
                        "tail -3 /run/k.log; (exit $r)", timeout=3600)
        if rc != 0:
            V.note("K3", "refused by the firmware", False,
                   f"the firmware was not asked: dev's sign-out and bootc switch by hand ended with status {rc}\n{out}")
        else:
            v.run("e=$(bootctl --print-esp-path); k=$(bootc status --json | python3 -c 'import json,sys; "
                  "print(json.load(sys.stdin)[\"status\"][\"staged\"][\"composefs\"][\"verity\"])'); "
                  "cp $e/EFI/Linux/bootc/bootc_composefs-$k.efi $e/EFI/Linux/rouge-old-test.efi; "
                  "rm -f /run/composefs/staged-deployment; "
                  "rm -rf $e/loader/entries.staged; sync $e/EFI/Linux/rouge-old-test.efi; "
                  "bootctl set-oneshot rouge-old-test.efi")
            who = signers_on(v)
            mk = v.mark()
            # This restart ends at the firmware's refusal, and a power cut.
            person_times.cut(v, "the firmware is asked to refuse a start file")
            v.send("\nsystemctl reboot\n")
            p, _ = v.wait([r"Access [Dd]enied|Security Violation", vmtest.LOGIN], 300, since=mk)
            said = " ".join(v.text(mk)[-400:].split())
            V.note("K3", "refused by the firmware",
                   who.get("EFI/Linux/rouge-old-test.efi") == first and p is not None and p != vmtest.LOGIN,
                   f"by hand: {who.get('EFI/Linux/rouge-old-test.efi')} of generation 1 asked once: {said}")
            m.power_cycle()
            v, note = started(m, m.vm)
            V.note("K3", "starts again", v is not None and image_digest(v) == three, f"after the power cycle: {note}")
            v.run(INSECURE)
            v.run("rm -f $(bootctl --print-esp-path)/EFI/Linux/rouge-old-test.efi")
        # A label that says the newer generation over a start file of the
        # older: caught once it is written, and unstaged. K4's update then
        # shows that the next one goes through.
        retag("liar", "follow")
        rc, out = v.run(f"(rouge-update --to {REGISTRY}/rouge-test:follow 2>&1 | tail -4; exit ${{PIPESTATUS[0]}})",
                        timeout=3600)
        V.note("K3", "unstaged", rc == 1 and "no longer accepts" in out and not staged_image(v),
               f"rouge-update to a release whose label lies: status {rc}, staged {staged_image(v) or 'nothing'}\n{out}")

        ev = V.ev["K4"]
        ok = follow_to(v, "panic", ev)
        mk = v.mark()
        person_times.cut(v, "the version that starts panics")
        v.send("\nsystemctl reboot\n")
        V.note("K4", "falls back", ok and went_back(v, three, mk, 900) and image_digest(v) == three,
               f"an update that does not start, after the notice: runs {image_digest(v)}")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        V.note("K1", "harness", False, f"harness error: {e!r}")
    finally:
        m.stop()

    # K4's `back`, and the power cuts: a machine whose own unit is off, so
    # that the test makes each write itself.
    off = base64.b64encode(b"[Unit]\nConditionPathExists=/nonexistent\n").decode()
    m = dev_machine("K5")
    m.extra_args += ["-smbios", "type=11,value=io.systemd.credential.binary:systemd.unit-dropin."
                     "rouge-update-keys.service=" + off]
    ev = V.ev["K5"]

    def cuts(v, last, what, again=""):
        """Run the step, cut at each write in turn until it runs through;
        `again` puts back before each what the run before wrote."""
        for at in range(1, last + 1):
            v.run(again or ":")
            v.run("echo " + base64.b64encode(CUT_KEYS.encode()).decode() + " | base64 -d > /run/cut-keys.py")
            mk = v.mark()
            v.send(f"\npython3 -I /run/cut-keys.py {at}\n")
            p, _ = v.wait(["CUT-HERE", r"RAN-THROUGH \d+"], 1000, since=mk)
            if p != "CUT-HERE":
                ev.append(f"{what}: ran through at write {at}")
                return at > 1 and p is not None, v
            m.power_cycle()
            v, note = started(m, m.vm)
            ev.append(f"{what}: cut at {at}: {note or 'starts'}")
            if v is None:
                return False, None
        return False, v

    v = m.start()
    try:
        v.login(300)
        v.run(INSECURE)
        old_loader = ("e=$(bootctl --print-esp-path); k=/var/lib/rouge/machine/k-loader; ")
        v.run(old_loader + "cp $e/EFI/BOOT/BOOT*.EFI $k")
        two = first_version(v, ev)
        good, v = cuts(v, 16, "with A kept", again=old_loader + "for f in $e/EFI/systemd/systemd-boot*.efi "
                       "$e/EFI/BOOT/BOOT*.EFI; do cp $k $f; done; sync $e/EFI/BOOT/BOOT*.EFI")
        V.note("K5", "cuts before the notice", good and v and all(signers_on(v).get(p) == second for p in loaders)
               and listed(v) == [], f"loader signers {signers_on(v) if v else None}, dbx {listed(v) if v else None}")
        v.run(INSECURE)
        ok = follow_to(v, "three", ev) and reboot_until_login(v)[0] and uncounted(v)[0]
        three = image_digest(v)
        good, v = cuts(v, 12, "with two kept")
        V.note("K5", "cuts around the notice", ok and good and v is not None, f"three runs: {ok}")
        v.run("rouge-update keys", timeout=900)
        both = listed(v) or []
        V.note("K5", "given after the cuts", len(both) == 2 and first in both and three != two, f"dbx lists {both}")
        v.run(INSECURE)
        rc, out = v.run("rouge-update back 2>&1", timeout=600)
        ok = rc == 0 and restart(v, ev, "back")
        V.note("K4", "back", ok and image_digest(v) == two, f"rouge-update back after the notice: status {rc}, runs "
               f"{image_digest(v)}\n{out}")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        V.note("K5", "harness", False, f"harness error: {e!r}")
    finally:
        m.stop()
    for t, title, crit in (
            ("K1", "The notice waits while an older version is kept",
             "An update of the new generation that does not start falls back; after one that does, the boot loader in "
             "both places is of the new generation, dbx lists nothing and `status` says why; with the kept version's "
             "start file replaced by another's, it waits and touches nothing"),
            ("K2", "The notice is handed to the firmware once both versions are new",
             "dbx then lists the older generation; after a restart a person's folder and the machine area hold, and the "
             "second notice is given"),
            ("K3", "An older release does not come back",
             "The updater does not stage a later release of the older generation; its start file, asked of the loader "
             "by hand, is refused by the firmware; the machine starts again; one whose label names the newer "
             "generation is unstaged once written"),
            ("K4", "Going back and falling back work after the notice",
             "An update that does not start falls back; `rouge-update back` starts the version before"),
            ("K5", "A power cut at any write",
             "Cut before and after each write of the loader, inside it, and around the append: the computer starts each "
             "time, and "
             "the step ends with the notice given")):
        record(t, title, crit, "pass" if V.passed(t) else "fail", "\n".join(V.ev[t]))


# -- power cuts on bootc's writes to the EFI partition (task T270) -------------

# The firmware gave up on every boot entry: OVMF's own setup screen.
STRANDED = r"BootManagerMenuApp|EFI Firmware Setup|Shell>|UEFI Interactive Shell|starting Boot[0-9A-F]+ \"UiApp\""
# What the partition's check at start found (systemd-fsck runs fsck.fat
# before /boot is mounted): a freed cluster still named, or a file's
# clusters with no name. Either means a write had not reached the disk.
FSCK_CMD = ("journalctl -b -o cat --no-pager -t systemd-fsck | grep -E 'Reclaimed|free cluster|Truncat|share' | head -4; "
            "echo FSCK-END")
# The machine is reset from inside, DELAY seconds after bootc's finalize
# began at shutdown: the finalize unit's stop command is replaced, for this
# start only (in /run), by one that runs the finalize in the background,
# says on the kernel's console whether it is still running, then resets at
# once (sysrq b: no sync, no unmount, the page cache lost, as a power cut).
# The serial console is too slow to time such a cut from the host.
CUT_DROPIN = ("printf '%s\\n' '/usr/bin/bootc composefs-finalize-staged &' 'p=$!' 'sleep {delay:.2f}' "
              "'if kill -0 $p 2>/dev/null; then w=during; else w=after; fi' "
              "'echo \"<0>rouge-cut: $w the finalize\" > /dev/kmsg' 'echo b > /proc/sysrq-trigger' > /run/rouge-cut.sh "
              "&& mkdir -p /run/systemd/system/bootc-finalize-staged.service.d "
              "&& printf '[Service]\\nExecStop=\\nExecStop=/bin/sh /run/rouge-cut.sh\\n' "
              "> /run/systemd/system/bootc-finalize-staged.service.d/50-cut.conf "
              "&& sysctl -q kernel.sysrq=1 && systemctl daemon-reload")


def bootc_ok(v):
    """(True when `bootc status` works, its error's last lines)."""
    _, out = v.run("bootc status >/dev/null 2>/run/bootc.err; echo rc=$?; tail -2 /run/bootc.err")
    return "rc=0" in out, " ".join(out.split())


def started(m, v=None, since=0, timeout=400):
    """After a cut: wait for a login, or for the firmware's own screen. With
    V, on the running VM (a reset from inside); else QEMU is started again
    on the same disk, variables and TPM. Returns (the VM or None, note)."""
    if v is None:
        v = m.start()
    p, _ = v.wait([vmtest.LOGIN, STRANDED], timeout, since=since)
    if p is None or p == STRANDED:
        tail = " ".join(v.text()[-300:].split())
        return None, ("STRANDED: the firmware found nothing to start: " if p else "no login: ") + tail[-160:]
    if since:
        # login() looks from the start of the console.
        p, _ = v.wait([vmtest.LOGIN], 60, since=since)
    v.login(60)
    return v, ""


def fsck_found(v):
    _, out = v.run(FSCK_CMD)
    return " ".join(out.split("FSCK-END")[0].split())


# The staged entries a cut after staging left: each .conf with its size.
STAGED_CMD = ("ls /boot >/dev/null; for f in /boot/loader/entries.staged/*.conf; do test -e \"$f\" && "
              "echo \"staged $(basename \"$f\") $(stat -c %s \"$f\")\"; done; echo STAGED-END")


def staged_left(v):
    """[(name, size)] of the .conf files in loader/entries.staged: what a
    cut after `bootc switch` left (nothing removes them at start)."""
    _, out = v.run(STAGED_CMD)
    return [(n, int(z)) for n, z in re.findall(r"^staged (\S+) (\d+)\s*$", out.split("STAGED-END")[0], re.M)]


# rouge-update's one sentence for an image the signature policy refuses
# (NOT_OURS_TEXT, task T1546).
NOT_OURS = ("This update could not be shown to come from us, so it was not installed. "
            "Nothing on this computer changed.")
# The refused tags (the job makes them: os/tests/signing.py) and the image
# library's words for each, which bootc passes on and rouge-update knows the
# case by.
REFUSALS = (
    ("sig-unsigned", "not signed", ("A signature was required, but no signature exists",)),
    ("sig-other", "signed with a key whose certificate another root issued",
     ("veryfing leaf certificate failed",)),
    ("sig-bare", "signed with a key and no certificate", ("missing dev.sigstore.cosign/certificate annotation",)),
    ("sig-newer", "the signed version relabelled as newer, its signature put beside it", ("Signature for digest ",)),
    ("sig-elsewhere", "signed with an accepted key as another repository's", ('Signature for identity "',)),
    ("sig-bad", "a signature that cannot be read", ("base64 decoding: illegal base64 data",)),
)


def t_signature(good, two="sig-two"):
    """TS1 to TS4: the images accept the keys of two roots (tasks T1546 and
    T2294), for their own repository. Every tag of REFUSALS has the files of GOOD (which is signed
    with key one and differs from what runs) under another manifest, so only
    the signature keeps it from being staged. TWO is signed with key two, and
    sig-index is an index of two architectures over it."""
    from integrity import Verdicts
    V = Verdicts({"TS1": [t for t, _, _ in REFUSALS], "TS2": [t for t, _, _ in REFUSALS],
                  "TS3": ["taken", "nothing set aside", "only our repository"],
                  "TS4": ["rouge-update", "bootc, by an index", "nothing set aside"]})
    m = Machine("TS", overlay("TS"))
    v = m.start()
    try:
        v.login(300)
        v.run(INSECURE)
        for tag, what, words in REFUSALS:
            ref = f"{REGISTRY}/rouge-test:{tag}"
            _, out = v.run("C=$(journalctl -n 0 --show-cursor | sed -n 's/^-- cursor: //p'); "
                           f"rouge-update --to {ref} > /run/ts.out 2> /run/ts.err; echo RC=$?; cat /run/ts.out; "
                           "echo ==ERRORS==; cat /run/ts.err; echo ==JOURNAL==; "
                           'journalctl --sync; journalctl -t rouge-update --after-cursor="$C" --no-pager -o cat',
                           timeout=1800)
            said, _, journal = out.partition("==JOURNAL==")
            said, _, errors = said.partition("==ERRORS==")
            st = update_status(v)
            staged = staged_image(v)
            V.note("TS1", tag, "RC=4" in [x.strip() for x in said.splitlines()] and errors.strip() == NOT_OURS
                   and "error:" not in said and any(w in journal for w in words) and not staged
                   and st.get("record") == "ok" and st.get("set_aside") is None,
                   f"{what}: rouge-update --to {tag}:\n{said}\nerror output:\n{errors}\njournal:\n{journal}\n"
                   f"staged {staged or 'nothing'}, set aside {st.get('set_aside')}, record {st.get('record')}")
            _, sw = v.run(f"bootc switch {ref} > /run/sw.out 2>&1; echo rc=$?; cat /run/sw.out", timeout=1800)
            staged = staged_image(v)
            V.note("TS2", tag, "rc=1" in [x.strip() for x in sw.splitlines()] and any(w in sw for w in words)
                   and not staged, f"{what}: bootc switch {tag}:\n{sw}\nstaged {staged or 'nothing'}")
        want = layout_blobs(good)[0]
        rc, out = v.run(f"(rouge-update --to {REGISTRY}/rouge-test:{good} 2>&1 | tail -6; exit ${{PIPESTATUS[0]}})",
                        timeout=3600)
        V.note("TS3", "taken", rc == 0 and staged_image(v) == want,
               f"after the refusals, rouge-update --to {good} (key one): status {rc}, staged "
               f"{staged_image(v) or 'nothing'}, wanted {want}\n{out}")
        st = update_status(v)
        V.note("TS3", "nothing set aside", st.get("record") == "ok" and st.get("set_aside") is None
               and not st.get("history"), f"set aside {st.get('set_aside')}, history {st.get('history')}")
        # The same unsigned image from the registry's two repositories.
        _, out = v.run(f"for r in rouge-other rouge-test; do skopeo copy -q docker://{REGISTRY}/$r:tiny "
                       "dir:/run/tiny-$r > /run/tiny.out 2>&1; echo $r rc=$?; cat /run/tiny.out; done", timeout=600)
        lines = [x.strip() for x in out.splitlines()]
        V.note("TS3", "only our repository", "rouge-other rc=0" in lines and "rouge-test rc=1" in lines
               and "A signature was required" in out, f"an unsigned image from two repositories:\n{out}")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        V.note("TS1", "harness", False, f"harness error: {e!r}")
    finally:
        m.stop()
    # Key two, by the updater and by a typed bootc switch to the tag of an
    # index: a machine each.
    for name, check, tag, command in (("TS2", "rouge-update", two, "rouge-update --to"),
                                      ("TS3", "bootc, by an index", "sig-index", "bootc switch")):
        m = Machine(name, overlay(name))
        v = m.start()
        try:
            v.login(300)
            v.run(INSECURE)
            want = layout_blobs(two)[0]
            _, sw = v.run(f"{command} {REGISTRY}/rouge-test:{tag} > /run/sw.out 2>&1; echo rc=$?; "
                          "tail -6 /run/sw.out", timeout=3600)
            V.note("TS4", check, "rc=0" in [x.strip() for x in sw.splitlines()] and staged_image(v) == want,
                   f"{command} {tag} (key two): staged {staged_image(v) or 'nothing'}, wanted {want}\n{sw}")
            st = update_status(v)
            V.note("TS4", "nothing set aside", st.get("set_aside") is None, f"set aside {st.get('set_aside')}")
            v.poweroff()
        except Exception as e:  # noqa: BLE001
            V.note("TS4", "harness", False, f"harness error: {e!r}")
        finally:
            m.stop()
    for t, title, crit in (
            ("TS1", "rouge-update stages nothing that is not signed by an accepted key",
             f"for each case `rouge-update --to` exits 4 and its error output is only '{NOT_OURS}' (bootc's text is "
             "in the journal with the image library's words), stages nothing and sets nothing aside"),
            ("TS2", "A typed bootc switch is refused the same way",
             "for each case `bootc switch` exits 1 with the image library's words and stages nothing"),
            ("TS3", "A signed version is taken as usual after the refusals",
             "`rouge-update --to` stages the version signed with key one; nothing is set aside and no history; "
             "an unsigned image is taken from another repository of the same registry, not from ours"),
            ("TS4", "The second key is accepted", "`rouge-update --to` the version signed with key two, and "
             "`bootc switch` to the index over it, stage it")):
        record(t, title, crit, "pass" if V.passed(t) else "fail", "\n".join(V.ev[t]))


def t_raised(old="two"):
    """TS5 (task T2576): an update brings a policy that asks for generation 2
    (tag gen2, signed with key two); from then on what key one signed, which
    names generation 1 alone, is refused. OLD and tiny-one are signed with key
    one; the computer takes tiny-one before the update."""
    from integrity import Verdicts
    V = Verdicts({"TS5": ["taken before", "updated", "asks generation 2", "refused after", "rouge-update", "bootc"]})
    words = 'Required email "gen-2@rouge-dev.invalid" not found'
    take = (f"skopeo copy -q docker://{REGISTRY}/rouge-test:tiny-one dir:/run/tiny-one > /run/t5.out 2>&1; "
            "echo rc=$?; cat /run/t5.out; rm -rf /run/tiny-one")
    m = Machine("TS5", overlay("TS5"))
    v = m.start()
    try:
        v.login(300)
        v.run(INSECURE)
        _, out = v.run(take, timeout=600)
        V.note("TS5", "taken before", "rc=0" in [x.strip() for x in out.splitlines()],
               f"before the update, an image signed with key one:\n{out}")
        want = layout_blobs("gen2")[0]
        rc, out = v.run(f"(rouge-update --to {REGISTRY}/rouge-test:gen2 2>&1 | tail -6; exit ${{PIPESTATUS[0]}})",
                        timeout=3600)
        came = rc == 0 and staged_image(v) == want and reboot_until_login(v)[0]
        good, names = uncounted(v) if came else (False, [])
        V.note("TS5", "updated", came and good and image_digest(v) == want,
               f"rouge-update to gen2: status {rc}, entries {names}\n{out}")
        _, out = v.run("cat /etc/containers/policy.json")
        V.note("TS5", "asks generation 2", "gen-2@rouge-dev.invalid" in out and "gen-1@" not in out, out)
        _, out = v.run(take, timeout=600)
        V.note("TS5", "refused after", "rc=1" in [x.strip() for x in out.splitlines()] and words in out,
               f"after the update, the same image:\n{out}")
        _, out = v.run("C=$(journalctl -n 0 --show-cursor | sed -n 's/^-- cursor: //p'); "
                       f"rouge-update --to {REGISTRY}/rouge-test:{old} > /run/t5.out 2> /run/t5.err; echo RC=$?; "
                       "cat /run/t5.err; echo ==JOURNAL==; journalctl --sync; "
                       'journalctl -t rouge-update --after-cursor="$C" --no-pager -o cat', timeout=1800)
        said, _, journal = out.partition("==JOURNAL==")
        staged = staged_image(v)
        V.note("TS5", "rouge-update", "RC=4" in [x.strip() for x in said.splitlines()] and NOT_OURS in said
               and words in journal and not staged,
               f"rouge-update --to {old} (key one):\n{said}\njournal:\n{journal}\nstaged {staged or 'nothing'}")
        _, out = v.run(f"bootc switch {REGISTRY}/rouge-test:{old} > /run/t5.out 2>&1; echo rc=$?; cat /run/t5.out",
                       timeout=1800)
        staged = staged_image(v)
        V.note("TS5", "bootc", "rc=1" in [x.strip() for x in out.splitlines()] and words in out and not staged,
               f"bootc switch {old}:\n{out}\nstaged {staged or 'nothing'}")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        V.note("TS5", "taken before", False, f"harness error: {e!r}")
    finally:
        m.stop()
    record("TS5", "After an update that raises the generation, the older key is refused",
           "a computer asking for generation 1 takes an image signed with key one, updates to a version signed with "
           "key two whose policy asks for generation 2, and then refuses images signed with key one, by skopeo, "
           "rouge-update and bootc switch, and stages nothing", "pass" if V.passed("TS5") else "fail",
           "\n".join(V.ev["TS5"]))


def t_cut_a(n, rnd):
    """Power cuts 1 to 5 s after `bootc switch` returned, /boot mounted;
    then the next update, which removes what the cut left."""
    tid = "P-a"
    m = Machine(tid, overlay(tid))
    ev, ok = [], True
    v = m.start()
    try:
        v.login(300)
        a = booted_digest(v)
        for i in range(1, n + 2):
            v.run(INSECURE)
            v.run("ls /boot >/dev/null")
            rc, sw = v.run(f"bootc switch {REGISTRY}/rouge-test:ours 2>&1 | tail -3; echo rc=${{PIPESTATUS[0]}}", timeout=1800)
            if "rc=0" not in sw:
                ev.append(f"{'cut ' + str(i) if i <= n else 'the next update'}: switch failed"
                          f"{' (after the cut before it)' if i > 1 else ''}: {' '.join(sw.split())[-200:]}")
                ok = False
                break
            if i > n:
                # The next update after the last cut: it removed the staged
                # entries that cut left and staged its own, whole.
                left = staged_left(v)
                good = bool(left) and all(z > 0 for _, z in left)
                ok &= good
                ev.append(f"the next update after the last cut: switch ok; staged entries now "
                          f"{', '.join(f'{nm} ({z} bytes)' for nm, z in left) or 'NONE'}: {'ok' if good else 'FAIL'}")
                break
            delay = rnd.uniform(1.0, 5.0)
            time.sleep(delay)
            m.vm.power_cut()
            v, note = started(m)
            if v is None:
                ev.append(f"cut {i}, {delay:.2f} s after the switch: {note}")
                ok = False
                break
            now = booted_digest(v)
            works, err = bootc_ok(v)
            fsck = fsck_found(v)
            left = staged_left(v)
            whole = bool(left) and all(z > 0 for _, z in left)
            # The update was not applied (its finalize never ran): the
            # machine runs A, with the staged entries left on the partition.
            good = works and not fsck and whole and now == a
            ok &= good
            ev.append(f"cut {i}, {delay:.2f} s after the switch: {'ok' if good else 'FAIL'}; runs "
                      f"{'A (the update not applied)' if now == a else now[:12]}; bootc status "
                      f"{'works' if works else 'FAILS: ' + err}; partition check at start: {fsck or 'nothing found'}; "
                      f"staged entries left: {', '.join(f'{nm} ({z} bytes)' for nm, z in left) or 'none'}")
            if not works:
                # What a person would type (os/docs/install.md, section 7).
                v.run("rm -rf /boot/loader/entries.staged; sync")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, f"Power cut 1 to 5 s after `bootc switch` ({n} cuts), then the next update",
           "Each time the machine starts, on the image it ran (the update is not applied), `bootc status` works, "
           "the partition's check at start finds no file left without its name (the staged UKI) or freed cluster, "
           "and the staged entries left behind are whole; the next `bootc switch` succeeds and stages whole "
           "entries in their place. bootc as built (run 50719866113, x86_64): 10 of 10 cuts left the staged UKI "
           "nameless (fsck reclaimed it) and bootc failing; patched: 0 of 10",
           "pass" if ok else "fail", "\n".join(ev))


def t_cut_b(n, rnd):
    """Power cuts 2 to 5 s after `bootc rollback` returned, /boot mounted."""
    tid = "P-b"
    m = Machine(tid, overlay(tid))
    ev, ok = [], True
    v = m.start()
    try:
        v.login(300)
        a = booted_digest(v)
        v.run(INSECURE)
        rc, sw = v.run(f"bootc switch {REGISTRY}/rouge-test:ours 2>&1 | tail -3; echo rc=${{PIPESTATUS[0]}}", timeout=1800)
        mk = v.mark()
        v.send("\nsystemctl reboot\n")
        v, note = started(m, v, since=mk)
        if v is None:
            raise RuntimeError(f"the update before the cuts did not start: {note}")
        b = booted_digest(v)
        names = {a: "A", b: "ours"}
        ev.append(f"A {a[:12]}, ours {b[:12]}; runs ours with A to go back to")
        for i in range(1, n + 1):
            before = booted_digest(v)
            v.run("ls /boot >/dev/null")
            _, out = v.run("bootc rollback 2>&1 | tail -2; echo rc=${PIPESTATUS[0]}")
            if "rc=0" not in out:
                ev.append(f"cut {i}: rollback failed: {' '.join(out.split())[-200:]}")
                ok = False
                break
            delay = rnd.uniform(2.0, 5.0)
            time.sleep(delay)
            m.vm.power_cut()
            v, note = started(m)
            if v is None:
                ev.append(f"cut {i}, {delay:.2f} s after the rollback: {note}")
                ok = False
                break
            now = booted_digest(v)
            works, err = bootc_ok(v)
            good = works and now != before and now in names
            ok &= good
            ev.append(f"cut {i}, {delay:.2f} s after the rollback: {'ok' if good else 'FAIL'}; runs "
                      f"{names.get(now, now[:12])} (was {names.get(before, before[:12])}); bootc status "
                      f"{'works' if works else 'FAILS: ' + err}; partition check at start: {fsck_found(v) or 'nothing found'}")
            if not good:
                break
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, f"Power cut 2 to 5 s after `bootc rollback` ({n} cuts)",
           "Each time the machine starts, on the image the rollback chose, and `bootc status` works. bootc as built: "
           "8 of 8 cuts left a machine that does not start (OVMF's setup screen; run 50719866113), and 8 of 8 at "
           "5, 15, 30 and 45 s (run 50730660452); patched: 10 of 10 started",
           "pass" if ok else "fail", "\n".join(ev))


def t_cut_c(n, rnd):
    """Resets from inside 0.3 to 1.5 s after bootc's finalize began at an
    update restart; each on a fresh copy of A (B is staged only from A)."""
    tid = "P-c"
    ev, ok = [], True
    for i in range(1, n + 1):
        m = Machine(f"{tid}{i}", overlay(f"{tid}{i}"))
        v = m.start()
        try:
            v.login(300)
            a = booted_digest(v)
            v.run(INSECURE)
            rc, sw = v.run(f"bootc switch {REGISTRY}/rouge-test:ours 2>&1 | tail -3; echo rc=${{PIPESTATUS[0]}}",
                           timeout=1800)
            if "rc=0" not in sw:
                raise RuntimeError(f"switch failed: {' '.join(sw.split())[-200:]}")
            staged = verity_in(v.run("bootc status --json | python3 -c 'import json,sys; s=json.load(sys.stdin)"
                                     "[\"status\"][\"staged\"]; print(s[\"composefs\"][\"verity\"] if s else \"\")'")[1])
            delay = rnd.uniform(0.3, 1.5)
            v.run(CUT_DROPIN.format(delay=delay), check=True)
            mk = v.mark()
            v.send("\nsystemctl reboot\n")
            person_times.cut(v, "P-c: a reset during the finalize")
            p, mt = v.wait(r"rouge-cut: (during|after) the finalize", 300, since=mk)
            where = f"{mt.group(1)} the finalize" if p else "no cut seen on the console"
            v2, note = started(m, v, since=mk)
            if v2 is None:
                ev.append(f"cut {i}, {delay:.2f} s after the finalize began ({where}): {note}")
                ok = False
                continue
            now = booted_digest(v2)
            works, err = bootc_ok(v2)
            # Cut after the finalize: the new image must run; during it,
            # either may (the exchange may not have happened yet).
            good = works and (now == staged if where.startswith("after") else now in (a, staged)) and p is not None
            ok &= good
            ev.append(f"cut {i}, {delay:.2f} s after the finalize began ({where}): {'ok' if good else 'FAIL'}; runs "
                      f"{'ours' if now == staged else 'A' if now == a else now[:12]}; bootc status "
                      f"{'works' if works else 'FAILS: ' + err}; partition check at start: {fsck_found(v2) or 'nothing found'}")
            v2.poweroff()
        except Exception as e:  # noqa: BLE001
            ok = False
            ev.append(f"cut {i}: harness error: {e!r}")
        finally:
            m.stop()
            os.unlink(m.disk)
    record(tid, f"Reset 0.3 to 1.5 s after bootc's finalize began at an update restart ({n} cuts)",
           "Each time the machine starts (on the new image when the cut came after the finalize) and `bootc status` "
           "works. bootc as built: 10 of 10 cuts after the finalize left a machine that does not start (run "
           "50730660452, x86_64; 9 of 9 on aarch64); patched: 10 of 10 started",
           "pass" if ok else "fail", "\n".join(ev))


def t_cut_d(n, rnd):
    """Resets from inside within a second of `rouge-update` renaming the
    staged entry to count it (the command's last second), then a start with a
    staged entry that cannot be read."""
    tid = "P-d"
    m = Machine(tid, overlay(tid))
    ev, ok = [], True
    removed = "journalctl -b -o cat --no-pager -u rouge-boot-fallback.service | grep -c 'what was staged is removed'"
    v = m.start()
    try:
        v.login(300)
        a = booted_digest(v)
        v.run("sysctl -q kernel.sysrq=1", check=True)
        for i in range(1, n + 1):
            v.run(INSECURE)
            v.run("ls /boot >/dev/null; rm -rf /boot/loader/entries.staged; sync")
            delay = rnd.uniform(0.0, 1.0)
            mk = v.mark()
            v.send(f"\n(rouge-update --to {REGISTRY}/rouge-test:ours >/dev/null 2>&1 &); "
                   f"until ls /boot/loader/entries.staged/*+3.conf >/dev/null 2>&1; do sleep 0.02; done; "
                   f"sleep {delay:.2f}; echo b > /proc/sysrq-trigger\n")
            person_times.cut(v, "P-d: a reset as the staged entry is counted")
            v2, note = started(m, v, since=mk, timeout=1800)
            if v2 is None:
                ev.append(f"cut {i}, {delay:.2f} s after the rename: {note}")
                ok = False
                break
            v.run("sysctl -q kernel.sysrq=1", check=True)
            works, err = bootc_ok(v)
            left = staged_left(v)
            whole = bool(left) and all(z > 0 for _, z in left)
            _, out = v.run(removed)
            good = works and whole and booted_digest(v) == a and out.split()[-1] == "0"
            ok &= good
            ev.append(f"cut {i}, {delay:.2f} s after the rename: {'ok' if good else 'FAIL'}; bootc status "
                      f"{'works' if works else 'FAILS: ' + err}; staged entries left: "
                      f"{', '.join(f'{nm} ({z} bytes)' for nm, z in left) or 'none'}; removed at start: {out.split()[-1]}")
        if ok:
            v.run("for f in /boot/loader/entries.staged/*.conf; do : > \"$f\"; break; done; sync", check=True)
            ok = restart(v, ev, "with an empty staged entry")
            works, err = bootc_ok(v)
            left = staged_left(v)
            good = ok and works and not left
            ok &= good
            ev.append(f"a start with an empty staged entry: {'ok' if good else 'FAIL'}; bootc status "
                      f"{'works' if works else 'FAILS: ' + err}; staged entries left: {left or 'none'}")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, f"Power cut as `rouge-update` counts what it staged ({n} cuts), then a staged entry that cannot be read",
           "Each time the machine starts on the image it ran, `bootc status` works and the staged entries are whole, "
           "with nothing for the start to remove; a start with an empty staged entry removes it, and `bootc status` "
           "works", "pass" if ok else "fail", "\n".join(ev))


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


def typed(v, cmd, answer, timeout=1800, lose=None):
    """Run cmd on the console, wait for rouge-install's question, type the
    answer (None: end of input) and return (rc, output); rc None when the
    question never came or the command did not end. lose: the words that give
    up a partition with unknown contents, which is asked before that."""
    v.marker += 1
    tag = f"__END{v.marker}__"
    m = v.mark()
    v.send(f"{cmd}; printf '\\n%s %s\\n' '{tag}' \"$?\"\n")
    if lose and (v.wait([f"Type the words '{lose}'", rf"{tag} \d+"], 300, since=m)[0] or "").startswith("Type"):
        v.send(lose + "\n")
    p, _ = v.wait([r"Type the (?:disk|root partition)'s name", rf"{tag} \d+"], 300, since=m)
    asked = bool(p and p.startswith("Type"))
    if asked:
        v.send("\x04" if answer is None else answer + "\n")
    p, match = v.wait(rf"{tag} (\d+)", timeout, since=m)
    with v.lock:
        out = v.buf[m:].decode("utf-8", "replace").replace("\r", "")
    out = out[: out.find(tag)] if tag in out else out
    if not asked:
        return None, "(the question never came)\n" + out
    return (int(match.group(1)) if p else None), out


def install_marker(v):
    """The image's test marker line (ours, two), or None when there is none
    or it cannot be read: never taken to mean the installer's image."""
    _, out = v.run("grep -h '^# install-test' /usr/lib/bootc/install/00-rouge.toml || echo 'NO-MARKER'")
    m = re.findall(r"^# install-test (\w+)\s*$", out, re.M)
    return m[-1] if m else None


def image_digest(v):
    """The manifest digest bootc records for the booted image."""
    _, out = v.run("bootc status --json | python3 -c 'import json,sys; print(\"IMGDIGEST\", json.load(sys.stdin)[\"status\"][\"booted\"][\"image\"][\"imageDigest\"])'")
    m = re.findall(r"IMGDIGEST (sha256:[0-9a-f]{64})", out)
    return m[-1] if m else None


def followed(v):
    _, out = v.run("bootc status --json | python3 -c 'import json,sys; print(\"FOLLOWS\", json.load(sys.stdin)[\"spec\"][\"image\"][\"image\"])'")
    m = re.search(r"FOLLOWS (\S+)", out)
    return m.group(1) if m else ""


# Run a command on a pty, answer its question, then close the pty's master
# SECONDS after the answer (what a dropped SSH connection does to it), and
# wait for the command: lost.py ANSWER SECONDS CMD...
LOST_PY = """import os, select, sys, time
ans, secs = sys.argv[1], float(sys.argv[2])
pid, fd = os.forkpty()
if pid == 0:
    os.execvp(sys.argv[3], sys.argv[3:])
buf, sent = b"", None
while True:
    r, _, _ = select.select([fd], [], [], 1)
    if r:
        try:
            d = os.read(fd, 4096)
        except OSError:
            break
        if not d:
            break
        sys.stdout.buffer.write(d); sys.stdout.flush(); buf += d
    if sent is None and b"to erase it" in buf:
        os.write(fd, ans.encode() + b"\\n"); sent = time.time(); print("\\nASKED", flush=True)
    if sent is not None and time.time() - sent > secs:
        os.close(fd); print("\\nMASTER-CLOSED", flush=True)
        break
_, st = os.waitpid(pid, 0)
print("LOST-RC=%d" % os.waitstatus_to_exitcode(st), flush=True)
"""


CUT_AT_PK = """#!/usr/bin/python3
# rouge-enroll, whose firmware stops for good at the platform key's write: db
# and KEK are in by then, and the test takes the power away.
import importlib.machinery, importlib.util, os, sys, time
loader = importlib.machinery.SourceFileLoader("enroll", "/run/rouge-enroll.kept")
E = importlib.util.module_from_spec(importlib.util.spec_from_loader("enroll", loader))
loader.exec_module(E)
class Cut(E.Firmware):
    def write(self, name, attributes, payload):
        if name == "PK":
            os.sync()
            with open("/dev/console", "w") as f:
                print("CUT-BEFORE-PK", file=f, flush=True)
            time.sleep(3600)
        super().write(name, attributes, payload)
sys.exit(E.main(sys.argv[1:], firmware=Cut()))
"""


CUT_BEFORE_CALL = """#!/usr/bin/python3
# rouge-enroll, which stops for good where the installation asks it to write:
# the system is installed, no list is written yet, and the test takes the power
# away. It only looks as it does.
import os, sys, time
if sys.argv[1] != "write":
    os.execv("/usr/bin/python3", ["python3", "/run/rouge-enroll.kept", *sys.argv[1:]])
os.sync()
with open("/dev/console", "w") as f:
    print("CUT-BEFORE-CALL", file=f, flush=True)
time.sleep(3600)
"""


def t_enroll_install():
    """I20 (task T2361): rouge-install --protect from the TEST image A, onto a
    blank disk; then the installed disk alone, with the firmware variables the
    installation left. A carries the job's own public certificates in
    /usr/lib/rouge/firmware-keys (the workflow adds them)."""
    ev, ok = [], []

    def note(good, what):
        ok.append(bool(good))
        ev.append(f"[{'ok' if good else 'FAIL'}] {what}")
        print(f"[I20] {ev[-1]}", flush=True)

    follow = f"{REGISTRY}/rouge-test:follow"
    empty = vmtest.firmware_x86(True)[1]
    # Keys of somebody else, under which this system still starts: their PK and
    # KEK, and in db their certificate beside ours.
    stranger = os.path.join(A.work, "stranger")
    subprocess.run(["openssl", "req", "-new", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "2", "-batch",
                    "-subj", "/CN=THROWAWAY TEST somebody else/", "-keyout", stranger + ".key", "-out",
                    stranger + ".crt"], check=True, capture_output=True)
    theirs = os.path.join(A.work, "vars-theirs.fd")
    guid = open(os.path.join(A.keys, "guid")).read().strip()
    subprocess.run(["virt-fw-vars", "--input", empty, "--output", theirs,
                    "--set-pk", guid, stranger + ".crt", "--add-kek", guid, stranger + ".crt",
                    "--add-db", guid, stranger + ".crt", "--add-db", guid, os.path.join(A.keys, "offline-1.crt"),
                    "--sb"], check=True)

    def installer(tid, variables, extra=()):
        """A started with these variables beside a blank disk: (machine, the
        disk's file, the VM, the disk's name in it)."""
        disk = os.path.join(A.work, f"{tid}.raw")
        with open(disk, "wb") as f:
            f.truncate(24 << 30)
        m = Machine(tid, overlay(tid), extra_args=["-drive", f"file={disk},format=raw,if=none,id=t",
                                                   "-device", "nvme,serial=rouge-k,drive=t", *extra])
        shutil.copyfile(variables, m.vars)
        v = m.start()
        v.login(300)
        _, out = v.run("for d in /sys/block/nvme*; do echo DISK ${d##*/}; done")
        return m, disk, v, re.findall(r"^DISK (nvme\w+)", out.replace("\r", ""), re.M)[0]

    def install(v, name):
        rc, out = typed(v, f"rouge-install --follow {follow} --from-self --protect /dev/{name}", name)
        said = re.search(r"start-up protection: (\{.*\})", out)
        return rc, out, json.loads(said.group(1)) if said else {}

    def cut_at(v, name, program, mark_said):
        """The installation on v with program in rouge-enroll's place, run until
        program says mark_said on the console: whether it did."""
        data = base64.b64encode(program.encode()).decode()
        v.run("cp /usr/bin/rouge-enroll /run/rouge-enroll.kept", check=True)
        v.run(f"echo {data} | base64 -d > /var/tmp/cut && chmod 755 /var/tmp/cut && "
              "mount --bind /var/tmp/cut /usr/bin/rouge-enroll", check=True)
        mark = v.mark()
        v.send(f"rouge-install --follow {follow} --from-self --protect /dev/{name}\n")
        v.wait([r"Type the disk's name"], 300, since=mark)
        v.send(name + "\n")
        return v.wait([mark_said], 1800, since=mark)[0] is not None

    def alone(tid, disk, variables):
        """The installed disk as the only one, with those variables. The disk
        is asked first: the variables come from a machine that had it at
        another place, so the network would be, for four minutes."""
        m = Machine(tid, disk, extra_args=["-global", "virtio-blk-pci.bootindex=0"])
        shutil.copyfile(variables, m.vars)
        return m

    def secure_boot(v):
        return v.run("bootctl status 2>/dev/null | sed -n 's/^ *Secure Boot: //p'")[1].strip()

    m = None
    try:
        # Setup mode: protected.
        m, disk, v, name = installer("I20-setup", empty)
        rc, out, said = install(v, name)
        note(rc == 0 and said.get("why") is None and "PK" in said.get("wrote", []) and said.get("setup_mode") is False,
             f"onto a blank disk, firmware in setup mode: status {rc}, {out.strip()[-700:]}")
        _, size = v.run("journalctl -b -t rouge-install -o cat --no-pager | grep -E 'top layer|start-up protection'")
        ev.append(size.strip()[-600:])
        v.poweroff()
        m.stop()
        after = m.vars
        m = alone("I20-own", disk, after)
        v = m.start()
        v.login(300)
        sb = secure_boot(v)
        rc, out = v.run("rouge-enroll check")
        note(sb.startswith("enabled") and rc == 0 and '"state": "protected"' in out,
             f"the installed system starts: Secure Boot {sb}; check: {out[:400]}")
        # A loader that somebody else signed.
        bare = os.path.join(A.work, "loader.efi")
        _, out = v.run("echo B64; base64 /usr/lib/systemd/boot/efi/systemd-bootx64.efi; echo END")
        with open(bare, "wb") as f:
            f.write(base64.b64decode(re.search(r"^B64\n(.*?)^END$", out.replace("\r", ""), re.M | re.S).group(1)))
        subprocess.run(["sbsign", "--key", stranger + ".key", "--cert", stranger + ".crt", "--output",
                        bare + ".signed", bare], check=True, capture_output=True)
        with open(bare + ".signed", "rb") as f:
            data, unpack = vmtest.packed(f.read(), "/var/tmp/theirs.efi")
        v.run(": > /var/tmp/theirs.efi.b64", check=True)
        for i in range(0, len(data), 3000):
            v.run(f"printf '%s' '{data[i:i + 3000]}' >> /var/tmp/theirs.efi.b64", check=True)
        v.run(unpack, check=True)
        v.run("cp /var/tmp/theirs.efi /boot/EFI/BOOT/BOOTX64.EFI && "
              "cp /var/tmp/theirs.efi /boot/EFI/systemd/systemd-bootx64.efi && sync", check=True)
        v.poweroff()
        m.stop()
        v = m.start()
        p, _ = v.wait([r"BdsDxe: failed to (?:load|start) Boot[0-9A-F]{4} [^\r\n]*(?:Access Denied|Security Violation)"],
                      240)
        later, _ = v.wait([vmtest.LOGIN], 60)
        note(p is not None and later is None, "with a loader that somebody else signed it does not start: "
             + "; ".join(x.strip() for x in v.text().splitlines() if "Boot" in x)[-500:])
        m.stop()

        # Again, onto a blank disk, on firmware that holds our keys by now.
        # The installer's disk is asked first, as alone() does.
        m, disk, v, name = installer("I20-again", after, ("-global", "virtio-blk-pci.bootindex=0"))
        _, before = v.run("rouge-enroll look")
        rc, out, said = install(v, name)
        _, now = v.run("rouge-enroll look")
        note(rc == 0 and said.get("state") == "protected" and said.get("why") is None and said.get("wrote") == []
             and before == now,
             f"a second installation, our keys in place: status {rc}, {said}, and the firmware as before: {before == now}")
        v.poweroff()
        m.stop()

        # The power goes when the system is installed and before any list is
        # written.
        m, disk, v, name = installer("I20-early", empty)
        note(cut_at(v, name, CUT_BEFORE_CALL, r"CUT-BEFORE-CALL"), "the installation reached the call that writes")
        person_times.cut(v, "I20: the power goes before the keys are written")
        v.power_cut()
        after_early = m.vars
        m = alone("I20-after-early", disk, after_early)
        v = m.start()
        v.login(300)
        rc, out = v.run("rouge-enroll look")
        note(rc == 0 and '"state": "setup"' in out and '"lists": {}' in out,
             f"after that cut the installed system starts, in setup mode, with nothing written: {out[:400]}")
        v.poweroff()
        m.stop()

        # Somebody else's keys: nothing written.
        m, disk, v, name = installer("I20-theirs", theirs)
        _, before = v.run("rouge-enroll look")
        rc, out, said = install(v, name)
        _, now = v.run("rouge-enroll look")
        note(rc == 0 and said.get("why") == "not_ours" and said.get("wrote") == [] and before == now
             and '"state": "foreign_on"' in now,
             f"with somebody else's keys: status {rc}, {said}, and the firmware as before: {before == now}")
        v.poweroff()
        m.stop()

        # The power goes between two of the writes.
        m, disk, v, name = installer("I20-cut", empty)
        note(cut_at(v, name, CUT_AT_PK, r"CUT-BEFORE-PK"), "the installation reached the platform key's write")
        person_times.cut(v, "I20: the power goes between the writes of the keys")
        v.power_cut()
        after = m.vars
        m = alone("I20-after-cut", disk, after)
        v = m.start()
        v.login(300)
        rc, out = v.run("rouge-enroll look")
        note(rc == 0 and '"state": "setup"' in out and out.count('"kind": "ours"') == 3,
             f"after the cut the installed system starts, in setup mode, with db and KEK written: {out[:600]}")
        v.run("cp -r /boot/EFI/Linux /var/tmp/esp-ours", check=True)
        rc, out = v.run("rouge-enroll write --esp /boot --like /usr/lib/systemd/boot/efi/systemd-bootx64.efi.signed "
                        "$(find /var/tmp/esp-ours -iname '*.efi')", timeout=300)
        note(rc == 0 and '"wrote": ["PK"]' in out, f"the next run: {out[:400]}")
        v.poweroff()
        m.stop()
        v = m.start()
        v.login(300)
        sb = secure_boot(v)
        note(sb.startswith("enabled"), f"and the start after it: Secure Boot {sb}")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        note(False, f"harness error: {e!r}")
    finally:
        if m:
            m.stop()
    record("I20", "rouge-install --protect writes our start-up keys, and the installed system starts under them",
           "On virtual firmware in setup mode the installation writes the keys, the installed system starts with "
           "Secure Boot on and a loader somebody else signed does not; a second installation writes nothing, nor does one "
           "with somebody else's keys; after a power cut before the writes, or between two of them, the installed system "
           "starts, and the next run ends well",
           "pass" if ok and all(ok) else "fail", "\n".join(ev))


def t_enroll():
    """I10 (task T2361): rouge-enroll on firmware in setup mode, run from the
    TEST image A. There is no stick here: A's own files on its start-up
    partition stand for the stick's (--like)."""
    ev, ok = [], []

    def note(good, what):
        ok.append(bool(good))
        ev.append(f"[{'ok' if good else 'FAIL'}] {what}")
        print(f"[I10] {ev[-1]}", flush=True)

    def put(v, raw, dst):
        data, unpack = vmtest.packed(raw, dst)
        v.run(f": > {dst}.b64", check=True)
        for i in range(0, len(data), 3000):
            v.run(f"printf '%s' '{data[i:i + 3000]}' >> {dst}.b64", check=True)
        v.run(unpack, check=True)

    # rouge-enroll as a module, with a firmware at whose platform key the
    # power goes: db and KEK are written by then.
    cut_at_pk = """import importlib.machinery, importlib.util, sys
loader = importlib.machinery.SourceFileLoader("enroll", "/usr/bin/rouge-enroll")
E = importlib.util.module_from_spec(importlib.util.spec_from_loader("enroll", loader))
loader.exec_module(E)
class Cut(E.Firmware):
    def write(self, name, attributes, payload):
        if name == "PK":
            print("CUT-BEFORE-PK", flush=True)
            sys.exit(7)
        super().write(name, attributes, payload)
sys.exit(E.main(sys.argv[1:], firmware=Cut()))
"""
    m = Machine("I10", overlay("I10"))
    # No key at all, as after "delete the keys" in a firmware's settings.
    shutil.copyfile(vmtest.firmware_x86(True)[1], m.vars)
    keys = "/var/tmp/enroll-keys"
    notices = "/var/tmp/enroll-notices"
    enroll = "rouge-enroll {} --keys " + keys + " --notices " + notices
    # One withdrawal notice, of a key nothing is signed with.
    retired = os.path.join(A.work, "retired")
    subprocess.run(["openssl", "req", "-new", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "2", "-batch",
                    "-subj", "/CN=THROWAWAY TEST retired key/", "-keyout", retired + ".key", "-out",
                    retired + ".crt"], check=True, capture_output=True)
    subprocess.run([os.path.join(HERE, "..", "tools", "revoke-signer"), retired + ".crt",
                    os.path.join(A.keys, "KEK.key"), os.path.join(A.keys, "KEK.crt"), retired + ".auth"], check=True)
    os.remove(retired + ".key")
    def give(v):
        """What rouge-enroll is run with. /var is new at every start (D102),
        so each start that runs it is given it again."""
        v.run(f"mkdir -p {keys} {notices} /var/tmp/esp-ours && cp -r /boot/EFI/Linux /var/tmp/esp-ours/", check=True)
        with open(retired + ".auth", "rb") as f:
            put(v, f.read(), f"{notices}/20000101-retired.auth")
        for name in ("offline-1.crt", "offline-2.crt", "KEK.crt"):
            with open(os.path.join(A.keys, name), "rb") as f:
                put(v, f.read(), f"{keys}/{name}")
        put(v, cut_at_pk.encode(), "/var/tmp/cut-at-pk.py")

    try:
        v = m.start()
        v.login()
        give(v)
        rc, out = v.run(enroll.format("look"))
        note(rc == 0 and '"state": "setup"' in out, f"look: {out[:600]}")
        loader = "/boot/EFI/BOOT/BOOTX64.EFI"
        bare = "/usr/lib/systemd/boot/efi/systemd-bootx64.efi"
        write = (enroll.format("write") + " --esp /boot --like /usr/lib/systemd/boot/efi/systemd-bootx64.efi.signed "
                 "$(find /var/tmp/esp-ours -iname '*.efi')")
        v.run(f"cp {loader} /var/tmp/loader.kept && cp {bare} {loader} && sync", check=True)
        rc, out = v.run(write)
        note(rc == 1 and '"why": "not_ours"' in out and '"wrote": []' in out,
             f"a loader that is not ours on the partition: nothing written: {out[:600]}")
        v.run(f"cp /var/tmp/loader.kept {loader} && sync", check=True)
        # The power goes between the writes: nothing is enforced yet, the
        # computer starts, and an ordinary run does everything again.
        cut = write.replace("rouge-enroll write", "python3 -I /var/tmp/cut-at-pk.py write")
        rc, out = v.run(cut, timeout=300)
        note(rc == 7 and "CUT-BEFORE-PK" in out, f"cut before the platform key: status {rc}: {out[-300:]}")
        v.run("sync", check=True)
        person_times.cut(v, "I10: the power goes between the writes of the keys")
        m.power_cycle()
        v = m.vm
        v.login()
        give(v)
        rc, out = v.run(enroll.format("look"))
        note(rc == 0 and '"state": "setup"' in out and out.count('"kind": "ours"') == 3
             and '"certificate_hashes": 1' in out,
             f"after the cut: it starts, still in setup mode, db, KEK and dbx written: {out[:900]}")
        # The platform key's private half must reach no file: list what is
        # written while the keys are.
        v.run("sync; touch /var/tmp/mark; sleep 1", check=True)
        rc, out = v.run(write, timeout=300)
        note(rc == 0 and '"wrote": ["PK"]' in out and '"setup_mode": false' in out,
             f"write: what was already as wanted is left, the platform key is written: {out[:600]}")
        # ops.log is the account service's own record, written as it pleases;
        # the start screen's marks are empty files; the audit record passes
        # where no private key is in it.
        rc, out = v.run("find /var /run /tmp /etc /boot /dev/shm -xdev -type f -newer /var/tmp/mark "
                        "! -path '*/journal/*' ! -path /run/rouge/accounts/ops.log "
                        "! \\( -path '/run/rouge-*' -empty \\) ! -path /var/log/audit/audit.log 2>/dev/null; "
                        "grep -l 'PRIVATE KEY' /var/log/audit/audit.log 2>/dev/null; true")
        note(not out.strip(), f"no file but the system's records was written meanwhile: {out.strip()[:600] or 'none'}")
        v.poweroff()
        m.stop()
        v = m.start()
        v.login()
        give(v)
        rc, out = v.run(enroll.format("check"))
        note(rc == 0 and '"state": "protected"' in out, f"the next start, ours, with Secure Boot on: {out[:600]}")
        for path in (loader, "/boot/EFI/systemd/systemd-bootx64.efi"):
            v.run(f"cp {bare} {path}", check=True)
        v.run("sync")
        v.poweroff()
        m.stop()
        v = m.start()
        # The firmware's own words for a signature it does not take; a file
        # that is not there reads "Not Found".
        p, _ = v.wait([r"BdsDxe: failed to (?:load|start) Boot[0-9A-F]{4} [^\r\n]*(?:Access Denied|Security Violation)"],
                      240)
        refused = p is not None
        p, _ = v.wait([vmtest.LOGIN], 60)
        note(refused and p is None, "with an unsigned boot loader the computer does not start: "
             + "; ".join(x.strip() for x in v.text().splitlines() if "Boot" in x)[-600:])
    except Exception as e:  # noqa: BLE001
        note(False, f"harness error: {e!r}")
    finally:
        m.stop()
    record("I10", "rouge-enroll puts our keys into firmware in setup mode",
           "Keys are written only where every program to be started is ours; the next start has Secure Boot on and "
           "starts; an unsigned loader is then refused; the platform key's private half reaches no file.",
           "pass" if ok and all(ok) else "fail", "\n".join(ev))


def t_install():
    """I1 to I3 (task T214): rouge-install from the TEST image run as an
    installer (disk A) onto blank NVMe disks, typed at its console; then each
    installed disk alone, as a new machine (new firmware variables and TPM).
    Three images told apart by one line: A (the installer), ours (installed
    from the registry) and two (what the installed machine follows); each
    installed image is also judged by a digest read independently (the
    registry layout's manifest, the installer's composefs digest)."""
    from integrity import Verdicts, DEV_USER_CHECK, dev_user_ok
    follow = f"{REGISTRY}/rouge-test:follow"
    V = Verdicts({
        "I1": ["refusals", "untouched", "registry install", "offline install", "nothing left"],
        "I2": ["image", "follows", "secure boot", "fills disk", "area", "key file", "ssh", "dev signed in", "upgrade",
               "rollback", "screen"],
        "I3": ["image", "follows", "secure boot", "fills disk", "area"]})
    # The digests the installed machines must show, read on this host from
    # the layout the registry serves, not from anything the VMs say.
    want_ours, want_two = layout_blobs("ours")[0], layout_blobs("follow")[0]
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
    fingerprint = sh("ssh-keygen", "-l", "-f", key + ".pub").split()[1]
    qsock = os.path.join(A.work, "i1-qmp.sock")
    drives = []
    for n, path in (("t1", t1), ("t2", t2), ("t3", t3)):
        drives += ["-drive", f"file={path},format=raw,if=none,id={n}", "-device", f"nvme,serial=rouge-{n},drive={n}"]
    m = Machine("I1", overlay("I1"), extra_args=drives + ["-qmp", f"unix:{qsock},server=on,wait=off"])
    installer_digest = None
    # What the installer holds before and after: its full mount table and its
    # loop devices (a command that fails is a failure, not "nothing").
    STATE = ("findmnt -rn -o TARGET,SOURCE,FSTYPE,OPTIONS > /run/i-state.m && losetup -ln -O NAME,BACK-FILE > /run/i-state.l "
             "&& { sort /run/i-state.m; echo LOOPS; sort /run/i-state.l; echo STATE-READ; }")

    triggered = set()

    def state(v):
        """The installer's mount table and loop devices, as lines; None when
        they cannot be read. A mount on an autofs point of the installer's
        own (systemd's automount of its ESP on /boot, which any reader of
        /boot triggers and which goes away when idle) is set aside, in
        `triggered`, not compared."""
        _, out = v.run(STATE)
        if "STATE-READ" not in out:
            return None
        lines = out[: out.rfind("STATE-READ")].strip().splitlines()
        if "LOOPS" not in lines:
            return None
        mounts = lines[: lines.index("LOOPS")]
        auto = {l.split()[0] for l in mounts if len(l.split()) > 2 and l.split()[2] == "autofs"}
        kept = []
        for l in mounts:
            f = l.split()
            if len(f) > 2 and f[0] in auto and f[2] != "autofs":
                triggered.add(l)
            else:
                kept.append(l)
        return kept + lines[lines.index("LOOPS"):]

    try:
        v = m.start()
        v.login(300)
        installer_digest = booted_digest(v) or None
        _, out = v.run("for d in /sys/block/nvme*; do printf '%s %s\\n' \"$(cat $d/device/serial 2>/dev/null || cat $d/serial)\" ${d##*/}; done")
        # NVMe serials are padded with spaces to 20 characters.
        names = dict(re.findall(r"rouge-(t\d)\s+(nvme\w+)", out))
        d1, d2, d3 = names.get("t1"), names.get("t2"), names.get("t3")
        V.note("I1", "refusals", d1 and d2 and d3, f"targets: t1 {d1} (24 GiB), t2 {d2} (24 GiB), t3 {d3} (24 GiB less 1 MiB)")
        V.note("I1", "refusals", bool(installer_digest), f"the installer's composefs digest: {installer_digest}")
        v.run(INSECURE)
        v.run(f"printf '%s\\n' '{pub}' > /run/k.pub; printf -- '-----BEGIN OPENSSH PRIVATE KEY-----\\nx\\n' > /run/private")
        # In-use states on t1, made before the disks are hashed: three
        # partitions, a btrfs on 1 and a vfat on 2 (mounted read-only below,
        # which writes nothing).
        rc, out = v.run(f"printf 'label: gpt\\nsize=2G\\nsize=2G\\nsize=2G\\n' | sfdisk -q /dev/{d1} && udevadm settle && "
                        f"mkfs.btrfs -q -f /dev/{d1}p1 && mkfs.vfat -n T214 /dev/{d1}p2 >/dev/null && sync && echo SETUP-DONE")
        V.note("I1", "refusals", "SETUP-DONE" in out, f"t1 given three partitions, a btrfs and a vfat: {'done' if 'SETUP-DONE' in out else out.strip()[-300:]}")
        before = {p: file_hash(p) for p in (t1, t2, t3)}
        state0 = state(v)
        F = f"--follow {follow}"
        # (what, set-up, the command, tear-down, status, the reason). The
        # set-up is checked on its own; a case passes only when rouge-install
        # itself ran and refused with its own message.
        nsmount = "unshare -m --propagation private sh -c 'mount -o ro /dev/{p} /run/m && echo MOUNTED > /run/case-ns && sleep 45' & " \
                  "for i in $(seq 20); do [ -s /run/case-ns ] && break; sleep 0.5; done; [ -s /run/case-ns ]"
        # A policy that asks a signature of this registry's repository: ours
        # has none there, so the installer's own skopeo must refuse it (T1783).
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files", "image-policy",
                               "TEST-dev-roots.pem"), "rb") as f:
            asks = {"type": "sigstoreSigned", "pki": {"caRootsData": base64.b64encode(f.read()).decode(),
                                                      "subjectEmail": "gen-1@rouge-dev.invalid"},
                    "signedIdentity": {"type": "matchRepository"}}
        asked = base64.b64encode(json.dumps({"default": [{"type": "insecureAcceptAnything"}], "transports": {
            "docker": {f"{REGISTRY}/rouge-test": [asks]}}}).encode()).decode()
        P = "/etc/containers/policy.json"
        cases = [
            ("an image the policy refuses", f"{{ cp {P} /run/policy.was 2>/dev/null; rm -f {P}; }}; "
             f"echo {asked} | base64 -d > {P}", f"rouge-install {F} --from {REGISTRY}/rouge-test:ours /dev/{d2}",
             f"rm -f {P}; [ ! -e /run/policy.was ] || mv /run/policy.was {P}", 1, "is not accepted by this system's image policy"),
            ("the disk it runs from", "true", f"rouge-install {F} --from-self /dev/vda", "true", 1, "the disk this system runs from"),
            ("a node made for the disk it runs from",
             "python3 -c \"import os; os.mknod('/run/alias', 0o60600, os.stat('/dev/vda').st_rdev)\"",
             f"rouge-install {F} --from-self /run/alias", "rm -f /run/alias", 1, "the disk this system runs from"),
            ("a partition", "true", f"rouge-install {F} --from-self /dev/vda2", "true", 1, "is a partition"),
            ("24 GiB less 1 MiB", "true", f"rouge-install {F} --from-self /dev/{d3}", "true", 1, "24 GiB"),
            ("no terminal", "true", f"rouge-install {F} --from-self /dev/{d2}", "true", 1, "not on a terminal"),
            ("the old test flag", "true", f"rouge-install {F} --unattended-erase {d2} /dev/{d2}", "true", 2, "unknown option"),
            ("a local name to follow", "true", f"rouge-install --follow localhost/rouge-test:a --from-self /dev/{d2}", "true", 2,
             "not a registry"),
            ("an image that does not exist", "true", f"rouge-install {F} --from {REGISTRY}/rouge-test:missing /dev/{d2}", "true", 1,
             "cannot be read"),
            ("a private key", "true", f"rouge-install {F} --from-self --ssh-key /run/private /dev/{d2}", "true", 1, "private key"),
            ("a key file that is a pipe", "mkfifo /run/fifo", f"rouge-install {F} --from-self --ssh-key /run/fifo /dev/{d2}",
             "rm -f /run/fifo", 1, "not a regular file"),
            ("mounted", f"mkdir -p /run/m && mount -o ro /dev/{d1}p1 /run/m", f"rouge-install {F} --from-self /dev/{d1}",
             "umount /run/m", 1, "mounted"),
            ("a btrfs mounted in another mount namespace only", "mkdir -p /run/m && rm -f /run/case-ns && " + nsmount.format(p=f"{d1}p1"),
             f"rouge-install {F} --from-self /dev/{d1}", "pkill -f 'sleep 45'; wait", 1, "btrfs"),
            # T7: nothing but the exclusive open sees a vfat mounted elsewhere.
            ("a vfat mounted in another mount namespace only", "mkdir -p /run/m && rm -f /run/case-ns && " + nsmount.format(p=f"{d1}p2"),
             f"rouge-install {F} --from-self /dev/{d1}", "pkill -f 'sleep 45'; wait", 1, "exclusively"),
            ("a loop device over a partition", f"losetup -r -f --show /dev/{d1}p3 > /run/case-dev && [ -s /run/case-dev ]",
             f"rouge-install {F} --from-self /dev/{d1}", "losetup -d $(cat /run/case-dev)", 1, "backs a loop device"),
            ("that loop device as the target", f"losetup -r -f --show /dev/{d1}p3 > /run/case-dev && [ -s /run/case-dev ]",
             f"rouge-install {F} --from-self $(cat /run/case-dev)", "losetup -d $(cat /run/case-dev)", 1, "is a loop device"),
            ("device mapper over a partition", f"echo '0 2048 linear /dev/{d1}p2 0' | dmsetup create -r rouge-t214",
             f"rouge-install {F} --from-self /dev/{d1}", "dmsetup remove rouge-t214", 1, "device mapper"),
            ("that device-mapper device as the target", f"echo '0 2048 linear /dev/{d1}p2 0' | dmsetup create -r rouge-t214",
             f"rouge-install {F} --from-self /dev/mapper/rouge-t214", "dmsetup remove rouge-t214", 1, "device-mapper device"),
        ]
        for what, setup, cmd, teardown, want_rc, want in cases:
            _, so = v.run(f"( {setup} ) && echo SETUP-OK", timeout=120)
            if "SETUP-OK" not in so:
                V.note("I1", "refusals", False, f"refused, {what}: its set-up failed: {so.strip()[-300:]}")
                v.run(teardown, timeout=60)
                continue
            _, out = v.run(f"( {cmd} ) </dev/null 2>&1 | tail -3; echo RC=${{PIPESTATUS[0]}}", timeout=300)
            v.run(teardown, timeout=60)
            got = re.findall(r"RC=(\d+)", out)
            own = re.findall(r"^rouge-install: (.*)$", out, re.M)
            ok = bool(got) and int(got[-1]) == want_rc and any(want in line for line in own) and "Traceback" not in out
            V.note("I1", "refusals", ok, f"refused, {what} (want status {want_rc} and rouge-install's own '{want}'): {out.strip()}")
        for what, answer in (("a wrong name typed", d1), ("end of input at the question", None)):
            rc, out = typed(v, f"rouge-install {F} --from-self /dev/{d2}", answer, timeout=120)
            V.note("I1", "refusals", rc == 1 and "not confirmed" in out, f"refused, {what}: status {rc}\n{out.strip()[-300:]}")
        v.run("sync")
        after = {p: file_hash(p) for p in (t1, t2, t3)}
        for p in (t1, t2, t3):
            V.note("I1", "untouched", before[p] == after[p], f"{os.path.basename(p)} whole-disk sha256 unchanged by the refusals: {before[p] == after[p]}")
        t0 = time.time()
        rc, out = typed(v, f"rouge-install {F} --from {REGISTRY}/rouge-test:ours --ssh-key /run/k.pub /dev/{d1}", d1)
        V.note("I1", "registry install", rc == 0 and "Installed on" in out and f"digest {want_ours}" in out,
               f"--- install from the registry (image ours, {want_ours} in the layout) onto {d1}, typed: status {rc}, "
               f"{time.time() - t0:.0f} s\n{out.strip()[-1500:]}")
        # The disk before its first start (T1540): the screen of a computer
        # that cannot start is there, and the words of an unfinished
        # installation are not.
        _, disk = v.run(f"mkdir -p /run/s && mount -o ro /dev/{d1}p1 /run/s && "
                        "sha256sum </run/s/EFI/Linux/rouge-cannot-start.efi; "
                        "sha256sum </usr/lib/rouge/stop/cannot-start.efi.signed; ls /run/s/EFI/rouge; echo LOOKED; "
                        "umount /run/s")
        sums = re.findall(r"^([0-9a-f]{64})\s+-", disk.replace("\r", ""), re.M)
        V.note("I2", "screen", len(sums) == 2 and sums[0] == sums[1] and "LOOKED" in disk
               and "cannot-start.words" not in disk, f"the installed disk before its first start:\n{disk.strip()}")
        qmp(qsock, "set_link", name="n0", up=False)
        rc_net, out_net = v.run(f"timeout 10 bash -c 'exec 3<>/dev/tcp/10.0.2.2/5000' && echo REACHED || echo UNREACHABLE")
        offline = re.search(r"^UNREACHABLE$", out_net, re.M) is not None
        # This install also loses its terminal, as when an SSH connection
        # drops: it runs on a pty whose master is closed 25 s after the
        # answer (after the first write). It must go on to the end, hold the
        # SIGHUP (exit 129 after the install) and leave its result in the
        # journal; I3 then starts the disk.
        v.run("echo " + base64.b64encode(LOST_PY.encode()).decode() + " | base64 -d > /run/lost.py")
        t0 = time.time()
        _, out = v.run(f"python3 /run/lost.py {d2} 25 rouge-install {F} --from-self /dev/{d2} > /run/lost.log 2>&1; "
                       "tail -c 2500 /run/lost.log; echo; echo LEFT $(pgrep -fc 'rouge-install --follow'); "
                       f"journalctl -b -t rouge-install --no-pager -o cat | grep -F 'Installed on /dev/{d2} '", timeout=1800)
        qmp(qsock, "set_link", name="n0", up=True)
        lost_rc = re.findall(r"^LOST-RC=(-?\d+)", out, re.M)
        V.note("I1", "offline install", offline and "ASKED" in out and "MASTER-CLOSED" in out and lost_rc == ["129"]
               and re.search(r"^LEFT 0$", out, re.M) is not None
               and re.search(rf"^Installed on /dev/{d2} .*Composefs digest {installer_digest}", out, re.M) is not None
               and bool(installer_digest),
               f"--- network card cut at the VM (registry unreachable: {offline}); install of the installer's own image onto {d2} "
               f"(24 GiB) on a pty closed 25 s after the answer: exit {lost_rc} (129: SIGHUP held to the end), "
               f"{time.time() - t0:.0f} s; the journal's line, then what the terminal showed before it went:\n{out.strip()[-2500:]}")
        state1 = state(v)
        # Folders: the lock of the one installation (/run/rouge-install.lock) stays.
        _, left = v.run("ls -d /run/rouge-install.*/ 2>/dev/null | wc -l")
        same = state0 is not None and state1 is not None and state0 == state1
        diff = "could not be read" if state0 is None or state1 is None else \
            sorted(set(state1) ^ set(state0)) or "none"
        V.note("I1", "nothing left", same and left.split()[-1:] == ["0"],
               f"mount table and loop devices before and after the two installs, differences: {diff}; "
               f"work folders left: {left.split()[-1:]}; set aside as automounts of the installer's own: "
               f"{sorted(triggered) or 'none'}")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        V.note("I1", "harness", False, f"harness error: {e!r}")
    finally:
        m.stop()
    record("I1", "rouge-install refuses what it must, then installs typed at its console, from the registry and offline",
           "Each refusal comes from rouge-install itself, after a set-up checked on its own, with its own status and "
           "reason, and every target's whole-disk hash is unchanged after them all; then an install from the registry "
           "(image ours, its digest shown) and one of the installer's own image with the VM's network card cut both ask "
           "the question and report success; the installer's whole mount table and loop devices are as before",
           "pass" if V.passed("I1") else "fail", "\n".join(V.ev["I1"]))

    def started(tid, disk, secure):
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
            return v, mm
        except Exception:
            v.stop()
            raise

    extra = {}
    try:
        v, mm = started("I2", t1, True)
        try:
            img, dig, ver = install_marker(v), image_digest(v), booted_digest(v)
            V.note("I2", "image", img == "ours" and dig == want_ours,
                   f"runs image {img} (want ours), manifest digest {dig} (the layout's ours: {want_ours}); composefs {ver}")
            # The ESP is mounted on /boot (or found and mounted read-only).
            _, cred = v.run("e=$(findmnt -n -o TARGET -S /dev/vda1 | head -1); [ -n \"$e\" ] || { mkdir -p /run/e && mount -o ro /dev/vda1 /run/e && e=/run/e; }; "
                            "echo KEYS-BEGIN; cat \"$e/loader/credentials/rouge.dev.authorized_keys.cred\" && echo KEYS-END")
            got = re.search(r"^KEYS-BEGIN\n(.*?)^KEYS-END$", cred.replace("\r", ""), re.M | re.S)
            lines = got.group(1).splitlines() if got else None
            V.note("I2", "key file", lines == [pub],
                   f"the ESP's key file holds {len(lines) if lines is not None else 'unreadable'} line(s); exactly the key given "
                   f"({fingerprint}): {lines == [pub]}")
            r = subprocess.run(["ssh", "-F", "/dev/null", "-i", key, "-p", str(SSH_PORT), "-o", "IdentitiesOnly=yes",
                                "-o", "IdentityAgent=none", "-o", "PasswordAuthentication=no",
                                "-o", "KbdInteractiveAuthentication=no", "-o", "StrictHostKeyChecking=no",
                                "-o", "UserKnownHostsFile=/dev/null", "-o", "BatchMode=yes", "-o", "ConnectTimeout=20",
                                "root@127.0.0.1", "true"], capture_output=True, text=True, timeout=60)
            V.note("I2", "ssh", r.returncode == 0,
                   f"SSH as root with only the key given to rouge-install ({fingerprint}), no agent: exit {r.returncode} "
                   f"{r.stderr.strip()[-200:]}")
            # dev is signed in and its folder open before the update: the
            # space an update finds is the space a person's machine has.
            _, du = v.run(DEV_USER_CHECK, timeout=300)
            V.note("I2", "dev signed in", dev_user_ok(du), f"before the update:\n{du.strip()[-600:]}")
            v.run(INSECURE)
            screen = ("e=$(bootctl --print-esp-path); sha256sum <$e/EFI/Linux/rouge-cannot-start.efi; "
                      "sha256sum </usr/lib/rouge/stop/cannot-start.efi.signed; ls $e/EFI/rouge 2>/dev/null")
            _, at_first = v.run(screen)
            sums = re.findall(r"^([0-9a-f]{64})\s+-", at_first.replace("\r", ""), re.M)
            V.note("I2", "screen", len(sums) == 2 and sums[0] == sums[1] and "cannot-start.words" not in at_first,
                   f"at the first start:\n{at_first.strip()}")
            free = root_free(v)
            extra["root_free_bytes_before"] = free
            V.note("I2", "upgrade", free is not None, free_line(free))
            _, up = v.run("rouge-update 2>&1 | tail -6; echo RC=${PIPESTATUS[0]}", timeout=3600)
            _, st = v.run("bootc status --json | python3 -c 'import json,sys; s=json.load(sys.stdin)[\"status\"][\"staged\"]; print(s[\"composefs\"][\"verity\"] if s else \"\")'")
            staged = verity_in(st)
            mk = v.mark()
            v.send("\nsystemctl reboot\n")
            img2 = dig2 = ver2 = None
            if v.wait([vmtest.LOGIN], 400, since=mk)[0] is not None:
                v.login(60)
                img2, dig2, ver2 = install_marker(v), image_digest(v), booted_digest(v)
            V.note("I2", "upgrade", "RC=0" in up and bool(staged) and ver2 == staged and staged != ver and img2 == "two"
                   and dig2 == want_two,
                   f"rouge-update:\n{up}\nstaged {staged}; after the restart: image {img2}, manifest digest {dig2} "
                   f"(the layout's follow: {want_two}), composefs {ver2} (installed {ver})")
            _, rb = v.run("bootc rollback 2>&1 | tail -3; echo RC=${PIPESTATUS[0]}")
            mk = v.mark()
            v.send("\nsystemctl reboot\n")
            img3 = dig3 = ver3 = None
            if v.wait([vmtest.LOGIN], 400, since=mk)[0] is not None:
                v.login(60)
                img3, dig3, ver3 = install_marker(v), image_digest(v), booted_digest(v)
                _, after = v.run("sha256sum <$(bootctl --print-esp-path)/EFI/Linux/rouge-cannot-start.efi")
                V.note("I2", "screen", bool(sums) and sums[0] in after,
                       f"after the update and the rollback: {after.strip()}")
                v.poweroff()
            V.note("I2", "rollback", "RC=0" in rb and bool(ver) and ver3 == ver and img3 == "ours" and dig3 == want_ours,
                   f"bootc rollback:\n{rb}\nafter the restart: image {img3}, manifest digest {dig3}, composefs {ver3}")
        finally:
            v.stop()
    except Exception as e:  # noqa: BLE001
        V.note("I2", "harness", False, f"harness error: {e!r}")
    record("I2", "The 24 GiB disk installed from the registry, as a new machine with Secure Boot on: its image, its name, "
           "its key, dev signed in, an update and back",
           "It runs image ours, with the manifest digest the registry's layout gives for ours; follows the name given; "
           "Secure Boot is on; the root partition fills the disk; the machine area opens; the ESP's key file holds "
           "exactly the key given and SSH as root with only that key succeeds; dev is signed in with its folder open "
           "and the root's free space is recorded; then `rouge-update` stages two (the layout's digest for follow) and "
           "it runs after a restart; `bootc rollback` brings ours back",
           "pass" if V.passed("I2") else "fail", "\n".join(V.ev["I2"]), **extra)
    try:
        v, mm = started("I3", t2, False)
        ver = booted_digest(v) or None
        img = install_marker(v)
        V.note("I3", "image", bool(installer_digest) and ver == installer_digest and img is None,
               f"composefs digest {ver}, the installer's {installer_digest} (read on the installer before the "
               f"install); marker line: {img or 'none, as the installer image has none'}")
        v.poweroff()
        v.stop()
    except Exception as e:  # noqa: BLE001
        V.note("I3", "harness", False, f"harness error: {e!r}")
    record("I3", "The 24 GiB disk installed offline, as a new machine with Secure Boot off",
           "It runs the installer's own image: the composefs digest read on the installer before the install (a missing "
           "digest fails); follows the name given; Secure Boot is off; the root partition fills the disk; the machine "
           "area opens",
           "pass" if V.passed("I3") else "fail", "\n".join(V.ev["I3"]))
    for path in (t1, t2, t3):
        os.unlink(path)


# rouge-install with chosen places to stop at, so that the power is cut where
# the program is, not after a time: stop.py STOP[,STOP] rouge-install's
# arguments. At each named place it says so and waits for a line. The program
# is the installer image's own, unchanged; only the function it runs other
# programs with is wrapped, here.
STOP_PY = """import importlib.machinery, importlib.util, os, sys, threading, time
loader = importlib.machinery.SourceFileLoader("ri", "/usr/bin/rouge-install")
ri = importlib.util.module_from_spec(importlib.util.spec_from_loader("ri", loader))
loader.exec_module(ri)
stops, real, renamed, synced = sys.argv[1].split(","), ri.sh, [], []
def held():
    # What is held in memory, in MiB: all memory-backed file systems and
    # shared memory, and process 1's /var/tmp, where bootc would take it from.
    v = os.statvfs("/proc/1/root/var/tmp")
    shmem = [int(l.split()[1]) >> 10 for l in open("/proc/meminfo") if l.startswith("Shmem:")][0]
    return (v.f_blocks - v.f_bfree) * v.f_frsize >> 20, shmem
peak = []
def sample():
    while True:
        peak.append(held())
        time.sleep(0.3)
def place(name, a, k):
    last = name == "sfdisk" and 'name="root"' in (k.get("inp") or "")
    if name == "sfdisk" and "--wipe" in a and not last: return "table"
    if name == "mkfs.vfat": return "marked"
    if name == "unshare" and "install" in a: return "install"
    if name == "sync" and a[0] == "--file-system":
        # The first of our places is off the disk, the second is not yet.
        synced.append(1)
        return "clearing" if len(synced) == 2 else None
    if name in ("blkdiscard", "mkfs.btrfs"): return "wiped"
    # Given partitions: the root does not yet name its start-up partition; it
    # does, and the screen of a computer that cannot start is there.
    if name == "btrfs" and a[:2] == ("filesystem", "sync"): return "naming"
    if name == "btrfs" and "create" in a: return "named"
    if name == "rouge-metadata-room": return "checked"
    if last:
        renamed.append(1)
        return "rename"
    if name == "udevadm" and renamed: return "done"
def stop(here):
    if here in stops:
        stops.remove(here)
        print("\\nSTOPPED-AT " + here.upper(), flush=True)
        sys.stdin.readline()
def sh(name, *a, **k):
    here = place(name, a, k)
    if here == "install":
        peak[:] = [held()]
        threading.Thread(target=sample, daemon=True).start()
    if here == "checked" and peak:
        grew = [max(p[i] for p in peak) - peak[0][i] for i in (0, 1)]
        print(f"\\nHELD var_tmp={grew[0]} shmem={grew[1]} samples={len(peak)}", flush=True)
    stop(here)
    return real(name, *a, **k)
ri.sh = sh
# Beside another system: our loader is on its start-up partition, and our
# system has no name yet.
add = ri.Install.add_loader
def add_loader(self, *a):
    add(self, *a)
    stop("loader")
ri.Install.add_loader = add_loader
sys.exit(ri.main(sys.argv[2:]))
"""
UNFINISHED_LINE = "An installation on this disk did not finish"
# The most, in MiB, that memory-backed file systems may grow while bootc
# installs.
HELD_MAX = 400


def gpt_names(path):
    """The partition names of a raw disk image, read on the host: what a disk
    holds if the power goes now."""
    r = subprocess.run(["sfdisk", "--json", path], capture_output=True, text=True)
    if r.returncode:
        return []
    return [p.get("name", "") for p in json.loads(r.stdout)["partitiontable"].get("partitions", [])]


def peek(path, offset, length=1 << 20):
    with open(path, "rb") as f:
        f.seek(offset)
        return f.read(length)


def content_hash(path, but=()):
    """A hash of a raw disk image's bytes that reads only what is not a hole
    or zeros, so that a 24 GiB disk takes a second: equal for equal contents,
    however the file is laid out. but: parts to leave out, (start, end) in
    MiB."""
    import hashlib
    h, step = hashlib.sha256(str(os.path.getsize(path)).encode()), 1 << 20
    zeros, done = b"\0" * step, -1
    with open(path, "rb") as f:
        at, size = 0, os.path.getsize(path)
        while at < size:
            try:
                start = os.lseek(f.fileno(), at, os.SEEK_DATA)
            except OSError as e:
                if e.errno != errno.ENXIO:  # ENXIO: a hole to the end
                    raise
                break
            end = os.lseek(f.fileno(), start, os.SEEK_HOLE)
            for n in range(max(start // step, done + 1), (end + step - 1) // step):
                if any(a <= n < b for a, b in but):
                    continue
                f.seek(n * step)
                b = f.read(step)
                if b != zeros[:len(b)]:
                    h.update(f"{n}:".encode() + b)
                done = n
            at = end
    return h.hexdigest()


def cut_disks_start(V, copies, finished):
    """I4: the disk of each cut is started, alone and under Secure Boot.
    finished: the disk whose installation ended, which must start, so that the
    others' silence says something. It is started first and by itself, so that
    its start is timed like any other; then copies ({where it was cut: a copy
    of the disk as the cut left it}), all at once: none of them reaches a
    sign-in, and none has a start to time."""
    def machine(n, path):
        nv = os.path.join(A.work, f"vars-IC-start{n}.fd")
        shutil.copyfile(A.enrolled_vars, nv)
        return vmtest.VM(overlay(f"IC-start{n}", path), os.path.join(A.out, f"serial-IC-start{n}.log"),
                         vars_file=nv, code=vmtest.firmware_x86(True)[0], secure_boot=True, memory=2048,
                         tpm_dir=os.path.join(A.work, f"tpm-IC-start{n}"))

    def end(v):
        return v.text().replace("\r", "")[-500:]

    took, last = None, ""
    v = machine(0, finished)
    try:
        v.start()
        took = v.login(600)
        v.poweroff()
    except vmtest.Timeout:
        last = end(v)
    finally:
        v.stop()
    V.note("I4", "the finished disk starts", took is not None,
           f"a sign-in after {took:.1f} s" if took is not None else last)

    vms = {what: machine(n, path) for n, (what, path) in enumerate(copies.items(), 1)}
    seen, ends = {}, {}
    try:
        for v in vms.values():
            v.start()
        # Watched for three times what the finished disk took, and for no
        # less than two minutes (the initramfs gives up on a root after 90 s).
        began, watch = time.time(), max(120, 3 * (took or 0))
        while time.time() - began < watch:
            for what, v in vms.items():
                text = v.text()
                if what not in seen and ("login:" in text or "automatic login" in text):
                    seen[what] = time.time() - began
            time.sleep(2)
        ends = {what: end(v) for what, v in vms.items()}
    finally:
        for v in vms.values():
            if v.alive():
                v.power_cut()
            v.stop()
    V.note("I4", "no unfinished disk starts", len(copies) == 3 and took is not None and not seen,
           f"watched for {watch:.0f} s; started: {sorted(seen)}; cut at: {sorted(copies)}; the last of each console:\n"
           + "\n".join(f"-- {w}: {t[-300:]}" for w, t in ends.items()))


def t_install_cut():
    """I4 to I8 (task T1559): an installation cut at each place, disks that
    held other systems, a computer without a working security chip, and an
    offline installation started with Secure Boot on."""
    from integrity import Verdicts
    follow = f"{REGISTRY}/rouge-test:follow"
    V = Verdicts({
        "I4": ["before the first write", "marked", "told and again", "cut while installing", "not held in memory",
               "cut before the last write", "cut after the last write", "the finished disk starts",
               "no unfinished disk starts"],
        "I5": ["too small", "swap"],
        "I6": ["no chip", "no chip, asked for", "chip set up by another"],
        "I7": ["windows-like", "linux-like", "the other disk"],
        "I8": ["starts", "secure boot", "asks a signature", "nothing to fetch"]})
    GIB = 1 << 30
    sizes = {"c": 24 * GIB, "small": 24 * GIB - (1 << 20), "sw": 26 * GIB, "w": 24 * GIB, "l": 24 * GIB,
             "other": 64 << 20}
    disks = {n: os.path.join(A.work, f"ic-{n}.raw") for n in sizes}
    # Known bytes where only a discard or the installed system would change
    # them: well inside what becomes the new root partition.
    planted = os.urandom(1 << 20)
    for n, path in disks.items():
        with open(path, "wb") as f:
            f.truncate(sizes[n])
            f.write(os.urandom(1 << 20))
            f.seek(sizes[n] - (1 << 20))
            f.write(os.urandom(1 << 20))
            if n in ("w", "l"):
                f.seek(12 * GIB)
                f.write(planted)
    drives = []
    for n, path in disks.items():
        drives += ["-drive", f"file={path},format=raw,if=none,id={n},discard=unmap", "-device",
                   f"nvme,serial=ic-{n},drive={n}"]
    # The installer's disk is what the firmware starts: a target cut late in
    # an installation can be started too.
    m = Machine("IC", overlay("IC"), extra_args=drives + ["-global", "virtio-blk-pci.bootindex=0"])
    state = {"digest": None, "dev": {}}
    F = f"--follow {follow} --from-self"
    hashes = {n: content_hash(disks[n]) for n in ("c", "small", "other")}

    def up(again=False):
        """The installer, started (or started again after a cut), with stop.py."""
        v = m.start()
        v.login(300)
        v.run("echo " + base64.b64encode(STOP_PY.encode()).decode() + " | base64 -d > /run/stop.py")
        _, out = v.run("for d in /sys/block/nvme*; do printf '%s %s\\n' \"$(cat $d/device/serial)\" ${d##*/}; done")
        state["dev"] = dict(re.findall(r"ic-(\w+)\s+(nvme\w+)", out))
        return v

    def go(v, stops, disk, more=""):
        """Run it onto disk and answer; returns a function that goes on to
        the next place (or, with None, to the end) and gives the output."""
        dev = state["dev"][disk]
        start = v.mark()
        v.send(f"python3 /run/stop.py {stops} {F} {more} /dev/{dev}; printf '\\n%s %s\\n' ENDED \"$?\"\n")
        p, _ = v.wait([r"Type the disk's name", r"ENDED \d+"], 300, since=start)
        if not p or not p.startswith("Type"):
            raise RuntimeError(f"no question: {v.text()[-1500:]}")
        v.send(dev + "\n")

        def on(place, first=False):
            mark = start if first else v.mark()
            if not first:
                v.send("\n")
            want = rf"STOPPED-AT {place.upper()}" if place else r"ENDED \d+"
            v.wait([want, r"ENDED \d+"] if place else [want], 1800, since=mark)
            with v.lock:
                text = v.buf[start:].decode("utf-8", "replace").replace("\r", "")
            if place and f"STOPPED-AT {place.upper()}" not in text:
                raise RuntimeError(f"did not get to '{place}': {text[-1500:]}")
            return text
        return on

    def drop(v):
        """End the stopped program, and wait for the shell before typing: the
        terminal throws away what was typed while it quits."""
        mark = v.mark()
        v.send("\x1c")
        if v.wait(r"ENDED \d+", 120, since=mark)[0] is None:
            raise RuntimeError(f"the stopped program did not end: {v.text()[-800:]}")
        v.run("true")

    # The disk as each cut left it, to be started at the end.
    copies = {}

    def cut(v, keep=None):
        v.power_cut()
        if keep:
            copies[keep] = os.path.join(A.work, f"ic-cut-{len(copies)}.raw")
            sh("cp", "--sparse=always", disks["c"], copies[keep])
            # The copy is written out first: a machine that starts while it is
            # still being written measures the runner, not the image.
            os.sync()
        time.sleep(3)
        return up()

    try:
        v = up()
        state["digest"] = booted_digest(v)

        # I6: another system left the chip with a password on its owner.
        rc, out = v.run("tpm2_changeauth -c owner otherpw && echo SET", timeout=60)
        set_up = "SET" in out
        _, out = v.run(f"rouge-install {F} /dev/{state['dev']['c']} </dev/null 2>&1; echo RC=$?", timeout=300)
        same = content_hash(disks["c"]) == hashes["c"]
        V.note("I6", "chip set up by another", set_up and "RC=1" in out and "clear it in the firmware" in out
               and "nothing written" in out and same,
               f"owner password set: {set_up}; the disk's hash unchanged: {same}\n{out.strip()[-600:]}")
        v.run("tpm2_changeauth -c owner -p otherpw")

        # I5: one MiB under 24 GiB, and swap that leaves too little.
        _, out = v.run(f"rouge-install {F} /dev/{state['dev']['small']} </dev/null 2>&1; echo RC=$?", timeout=300)
        _, out2 = v.run(f"rouge-install {F} --swap 2 /dev/{state['dev']['c']} </dev/null 2>&1; echo RC=$?", timeout=300)
        same = content_hash(disks["small"]) == hashes["small"] and content_hash(disks["c"]) == hashes["c"]
        V.note("I5", "too small", "RC=1" in out and "too small" in out and "RC=1" in out2 and "2 GiB of swap" in out2 and same,
               f"24 GiB less 1 MiB, and 24 GiB with 2 GiB of swap asked: refused, hashes unchanged: {same}\n"
               f"{out.strip()[-400:]}\n{out2.strip()[-400:]}")
        on = go(v, "marked", "sw", "--swap 2")
        on("marked", first=True)
        table = subprocess.run(["sfdisk", "--json", disks["sw"]], capture_output=True, text=True).stdout
        parts = json.loads(table)["partitiontable"]["partitions"]
        V.note("I5", "swap", [p["name"] for p in parts] == ["EFI-SYSTEM", "rouge-incomplete", "swap"]
               and parts[2]["size"] * 512 == 2 * GIB and parts[2]["type"] != "0657FD6D-A4AB-43C4-84E5-0933C84B4F4F"
               and parts[1]["start"] + parts[1]["size"] == parts[2]["start"],
               f"26 GiB with --swap 2: {[(p['name'], p['size'], p['type']) for p in parts]}")
        drop(v)

        # I7: what other systems leave. The discard and the new table are
        # done when it stops; the rest of an installation does not depend on
        # what was there.
        windows = ("printf 'label: gpt\\nsize=100MiB,type=C12A7328-F81F-11D2-BA4B-00A0C93EC93B\\n"
                   "size=16MiB,type=E3C9E316-0B5C-4DB8-817D-F92DF00215AE\\n"
                   "size=4GiB,type=EBD0A0A2-B9E5-4433-87C0-68B6B72699C7\\n"
                   "size=2GiB,type=EBD0A0A2-B9E5-4433-87C0-68B6B72699C7\\n' | sfdisk -q /dev/{d} && udevadm settle && "
                   "mkfs.vfat -n SYSTEM /dev/{d}p1 >/dev/null && "
                   "printf 'NTFS    ' | dd of=/dev/{d}p3 bs=1 seek=3 conv=notrunc status=none && "
                   "printf -- '-FVE-FS-' | dd of=/dev/{d}p4 bs=1 seek=3 conv=notrunc status=none && sync && echo MADE")
        # The third partition is left with signatures that contradict each
        # other (an ext4 and a swap magic), as a cut can leave them.
        linux = ("printf 'label: gpt\\nsize=4GiB\\nsize=2GiB\\nsize=2GiB\\n' | sfdisk -q /dev/{d} && udevadm settle && "
                 "mkfs.ext4 -q -F /dev/{d}p1 && mkfs.vfat /dev/{d}p2 >/dev/null && mkfs.ext4 -q -F /dev/{d}p3 && "
                 "dd if=/dev/{d}p2 of=/dev/{d}p3 bs=512 count=1 conv=notrunc status=none && "
                 "mkswap -f /dev/{d}p2 >/dev/null && sync && "
                 "echo \"NAMED=[$(blkid -p -o value -s TYPE /dev/{d}p3)]\" && echo MADE")
        for n, what, setup in (("w", "windows-like", windows), ("l", "linux-like", linux)):
            _, made = v.run(setup.format(d=state["dev"][n]), timeout=300)
            before = peek(disks[n], 12 * GIB) == planted
            on = go(v, "marked", n)
            text = on("marked", first=True)
            zeroed = peek(disks[n], 12 * GIB) == b"\0" * (1 << 20)
            names = gpt_names(disks[n])
            # blkid names nothing on the third partition: the two contradict.
            ambiguous = what != "linux-like" or "NAMED=[]" in made
            V.note("I7", what, "MADE" in made and ambiguous and before and zeroed
                   and names == ["EFI-SYSTEM", "rouge-incomplete"],
                   f"set up: {made.strip()[-500:]}\nplanted bytes there before: {before}; zeros after the discard: "
                   f"{zeroed}; partitions now: {names}\n{text[-900:]}")
            drop(v)

        # I4. Cut after the answer and before the first write.
        on = go(v, "table", "c")
        on("table", first=True)
        v = cut(v)
        same = content_hash(disks["c"]) == hashes["c"]
        V.note("I4", "before the first write", same,
               f"answered, power cut before the first write: the disk's hash unchanged: {same}")
        # Cut once the new table is there.
        on = go(v, "marked", "c")
        on("marked", first=True)
        v = cut(v, "after the new table")
        names = gpt_names(disks["c"])
        V.note("I4", "marked", names == ["EFI-SYSTEM", "rouge-incomplete"], f"cut after the new table: {names}")
        # The next run says so; cut while bootc writes the system.
        on = go(v, "install", "c")
        text = on("install", first=True)
        V.note("I4", "told and again", UNFINISHED_LINE in text, f"the run after a cut:\n{text[-900:]}")
        v.send("\n")
        time.sleep(8)
        v = cut(v, "in bootc install")
        names = gpt_names(disks["c"])
        V.note("I4", "cut while installing", names == ["EFI-SYSTEM", "rouge-incomplete"],
               f"cut 8 s into `bootc install`: {names}")
        # A whole run: the name at the checked system, then cut before the
        # rename, the last write.
        on = go(v, "checked,rename", "c")
        text = on("checked", first=True)
        at_check = gpt_names(disks["c"])
        # An installation must not need the memory of the computer: bootc
        # once took /var/tmp from process 1 and put every layer there.
        held = re.search(r"HELD var_tmp=(\d+) shmem=(\d+) samples=(\d+)", text)
        V.note("I4", "not held in memory", bool(held) and int(held[1]) < HELD_MAX and int(held[2]) < HELD_MAX
               and int(held[3]) > 20, f"grown during bootc install (MiB): {held[0] if held else 'not read'}; "
               f"bound {HELD_MAX}")
        text = on("rename")
        v = cut(v, "before the last write")
        names = gpt_names(disks["c"])
        V.note("I4", "cut before the last write", UNFINISHED_LINE in text
               and at_check == names == ["EFI-SYSTEM", "rouge-incomplete"],
               f"the run after a cut in bootc said so: {UNFINISHED_LINE in text}; after the check {at_check}; "
               f"cut before the last write {names}")
        # And cut right after it: done.
        on = go(v, "done", "c")
        text = on("done", first=True)
        m.vm.power_cut()
        time.sleep(3)
        names = gpt_names(disks["c"])
        V.note("I4", "cut after the last write", UNFINISHED_LINE in text and names == ["EFI-SYSTEM", "root"],
               f"a whole run onto the disk that was cut before the last write (it said so: {UNFINISHED_LINE in text}), "
               f"cut after the last write: {names}")
        m.stop()
        cut_disks_start(V, copies, disks["c"])
        other = content_hash(disks["other"]) == hashes["other"]
        V.note("I7", "the other disk", other, f"the second disk's hash unchanged through all of it: {other}")
    except Exception as e:  # noqa: BLE001
        V.note("I4", "harness", False, f"harness error: {e!r}")
    finally:
        m.stop()

    # I6: a computer with no chip at all.
    nv = os.path.join(A.work, "vars-IC-nochip.fd")
    shutil.copyfile(A.enrolled_vars, nv)
    blank = os.path.join(A.work, "ic-nochip.raw")
    with open(blank, "wb") as f:
        f.truncate(24 * GIB)
    h0 = content_hash(blank)
    v = vmtest.VM(overlay("IC-nochip"), os.path.join(A.out, "serial-IC-nochip.log"), vars_file=nv,
                  code=vmtest.firmware_x86(True)[0], secure_boot=True, memory=6144,
                  extra_args=["-drive", f"file={blank},format=raw,if=none,id=b", "-device", "nvme,serial=ic-b,drive=b"])
    try:
        v.start()
        v.login(300)
        _, out = v.run(f"rouge-install {F} /dev/nvme0n1 </dev/null 2>&1; echo RC=$?", timeout=300)
        same = content_hash(blank) == h0
        V.note("I6", "no chip", "RC=1" in out and "no security chip" in out and "nothing written" in out and same,
               f"no TPM: {out.strip()[-600:]}; hash unchanged: {same}")
        rc, out = typed(v, f"rouge-install {F} --without-chip /dev/nvme0n1", "no", timeout=300)
        V.note("I6", "no chip, asked for", rc == 1 and "not confirmed" in out and "kept on the disk" in out
               and content_hash(blank) == h0, f"--without-chip reaches the question: status {rc}\n{out.strip()[-600:]}")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        V.note("I6", "harness", False, f"harness error: {e!r}")
    finally:
        v.stop()

    # I8: the disk installed offline, as a new machine with Secure Boot on.
    mm = Machine("I8", disks["c"])
    try:
        v = mm.start()
        v.login(300)
        ver, fol = booted_digest(v), followed(v)
        V.note("I8", "starts", ver == state["digest"] and bool(ver) and fol == follow,
               f"composefs digest {ver} (the installer's {state['digest']}); follows {fol}")
        _, sb = v.run("bootctl status 2>/dev/null | sed -n 's/^ *Secure Boot: //p'")
        V.note("I8", "secure boot", sb.strip().startswith("enabled"), f"Secure Boot: {sb.strip()}")
        # The installed disk asks a signature of what a real installation
        # follows (the name in installer/follow, not this test's registry).
        _, asks = v.run("python3 -c 'import json; "
                        "r=open(\"/usr/lib/rouge/installer/follow\").read().split()[-1].rsplit(\":\",1)[0]; "
                        "d=json.load(open(\"/etc/containers/policy.json\"))[\"transports\"][\"docker\"]; "
                        "print(\"ASKS\", r, [e[\"type\"] for e in d.get(r,[])])'")
        V.note("I8", "asks a signature", "ASKS ghcr.io/rougeos/rouge-dev ['sigstoreSigned']" in asks,
               f"the installed disk's policy.json: {asks.strip()[-200:]}")
        v.run(INSECURE)
        # The registry's log is made at its first request.
        off = os.path.getsize(A.reglog) if os.path.exists(A.reglog) else 0
        _, out = v.run("rouge-update 2>&1; echo RC=$?", timeout=900)
        reqs = registry_since(off) if os.path.exists(A.reglog) else []
        asked = [r["path"] for r in reqs if "/manifests/" in r["path"]]
        blobs = [r["path"] for r in reqs if "/blobs/" in r["path"]]
        layers = {l["digest"] for l in layout_blobs("follow")[1]["layers"]}
        fetched = [p for p in blobs if p.rsplit("/", 1)[-1] in layers]
        _, st = v.run("bootc status --json | python3 -c 'import json,sys; print(\"STAGED\", "
                      "bool(json.load(sys.stdin)[\"status\"][\"staged\"]))'")
        V.note("I8", "nothing to fetch", "RC=0" in out and "nothing to update" in out and not fetched
               and asked and "STAGED False" in st, f"rouge-update:\n{out.strip()[-600:]}\nlayers asked for: {fetched}; blobs: {blobs}; {st.strip()}")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        V.note("I8", "harness", False, f"harness error: {e!r}")
    finally:
        mm.stop()

    for tid, title, crit in (
            ("I4", "An installation cut at each place is whole or says it did not finish, and runs again",
             "Power cut after the answer and before the first write: the disk's hash unchanged. Cut after the new "
             "table, during `bootc install`, after the check and before the last write: the root partition is named "
             "rouge-incomplete and the next run says an installation did not finish, then installs. Cut after the "
             "last write: it is named root. Of the disk of each cut, started: none of the unfinished ones reaches a "
             "sign-in, the finished one does"),
            ("I5", "The smallest disk, a too small one, and swap",
             "24 GiB less 1 MiB, and 24 GiB with 2 GiB of swap, are refused with no byte changed; with --swap on a "
             "26 GiB disk the swap is the third and last partition, of our own type (the 24 GiB disk is I4's)"),
            ("I6", "A computer without a working security chip is refused before anything is written",
             "No TPM: refused, the disk unchanged, and --without-chip reaches the question. A TPM whose owner "
             "hierarchy another system gave a password: refused, the disk unchanged"),
            ("I7", "Disks that held other systems get the new table, and only the one chosen is written",
             "Windows-like (with a BitLocker-like volume) and Linux-like contents, one partition with signatures "
             "that contradict each other: after the confirmation the new table is there and planted bytes read as "
             "zeros (this VM's disk honours a discard); a second disk's hash never changes"),
            ("I8", "An installation without a network starts with Secure Boot on and has nothing to fetch",
             "The disk installed from the installer's own image (I4) starts as a new machine with Secure Boot on; "
             "rouge-update says there is nothing to update, asks for no layer and stages nothing; its policy.json asks a "
             "signature of the repository a real installation follows")):
        record(tid, title, crit, "pass" if V.passed(tid) else "fail", "\n".join(V.ev[tid]))
    for path in disks.values():
        os.unlink(path)
    os.unlink(blank)


def t_install_beside():
    """I15 (task T1876): rouge-install into given partitions of an NVMe disk
    with 4096-byte sectors that holds another system, cut in five places on
    the way; what is there besides never changes, through the installed
    system's start, an update and a going back too. And a whole disk with such
    sectors."""
    from integrity import Verdicts
    MIB = 1 << 20
    follow = f"{REGISTRY}/rouge-test:follow"
    V = Verdicts({"I15": ["set up", "the question", "cut while installing", "cut before the root names it", "cut after that",
                          "cut after the wipe", "installs after the cuts", "unknown contents", "cut while clearing", "installs again", "an installed system", "starts", "update", "back",
                          "the rest as it was", "a whole disk"]})
    note = lambda key, good, line: V.note("I15", key, good, line)  # noqa: E731
    # The partitions, in MiB: another system's around the two given (1 and 5)
    # and the one kept for swap (6). The root is the smallest that is taken.
    # One of the other system's has the type of /home, which a start must
    # leave alone.
    ids = {n: f"{n * 8}-aaaa-4bbb-8ccc-0123456789ab" for n in "156"}
    root_type, swap_type = "4F68BCE3-E8CD-4DB1-96E7-FBCAF984B709", "BC2FDF53-86F8-4C70-8013-660B36E36A98"
    plan = [(1, 1024, "C12A7328-F81F-11D2-BA4B-00A0C93EC93B", "1"), (1025, 16, "E3C9E316-0B5C-4DB8-817D-F92DF00215AE", ""),
            (1041, 512, "EBD0A0A2-B9E5-4433-87C0-68B6B72699C7", ""), (1553, 256, "933AC7E1-2EB4-4F13-B844-0E14E2AEF915", ""),
            (1809, 23 << 10, root_type, "5"), (25361, 1024, swap_type, "6")]
    end = sum(plan[-1][:2])
    given = [(a, a + n) for a, n, _, i in plan if i in ("1", "5")]
    table = "label: gpt\n" + "".join(f"start={a * 256}, size={n * 256}, type={t}" + (f", uuid={ids[i]}" if i else "") + "\n"
                                     for a, n, t, i in plan)
    beside, whole = os.path.join(A.work, "ig-beside.raw"), os.path.join(A.work, "ig-whole.raw")
    with open(beside, "wb") as f:
        # Random bytes in the other system's partitions, in the one kept for
        # swap (at its start too), and where there is no partition.
        for at, size in ((1025, 16), (1041, 64), (1500, 1), (25361, 1), (25900, 1), (end + 2, 1)):
            f.seek(at * MIB)
            f.write(os.urandom(size * MIB))
        f.truncate((end + 16) * MIB)
    with open(whole, "wb") as f:
        f.truncate(24 << 30)

    def nvme(name, path, drive=True):
        return (["-drive", f"file={path},format=raw,if=none,id={name},discard=unmap"] if drive else []) + [
            "-device", f"nvme,serial=ig-{name},drive={name},logical_block_size=4096,physical_block_size=4096"]

    rest = lambda: content_hash(beside, but=given)  # noqa: E731
    F = f"--follow {follow} --from-self"
    INTO = f"{F} --into-esp {ids['1']} --into-root {ids['5']} --into-swap {ids['6']}"
    m = Machine("IG", overlay("IG"), extra_args=nvme("b", beside) + nvme("w", whole)
                + ["-global", "virtio-blk-pci.bootindex=0"])
    THEIRS = "vendorfw/firmware.cpio m1n1/boot.bin EFI/Other/kept.txt"
    dev, state = {}, {}

    def up():
        v = m.start()
        v.login(300)
        v.run("echo " + base64.b64encode(STOP_PY.encode()).decode() + " | base64 -d > /run/stop.py; mkdir -p /run/look")
        _, out = v.run("for d in /sys/block/nvme*; do printf '%s %s\\n' \"$(cat $d/device/serial)\" ${d##*/}; done")
        # The kernel can give the two disks each other's names at another start.
        dev.clear()
        dev.update(re.findall(r"ig-(\w+)\s+(nvme\w+)", out))
        dev["root"] = f"{dev['b']}p5"
        return v

    def look(v, part, cmd, options="ro"):
        """cmd run in what partition PART of the disk holds."""
        return v.run(f"mount -o {options} /dev/{dev['b']}p{part} /run/look && (cd /run/look && {cmd}); umount /run/look",
                     timeout=300)[1].strip()

    try:
        v = up()
        state["digest"] = booted_digest(v)
        _, out = v.run(f"printf '{table}' | sfdisk -q /dev/{dev['b']} && udevadm settle && mkfs.vfat -F 32 /dev/{dev['b']}p1 >/dev/null && "
                       f"mkfs.ext4 -q /dev/{dev['b']}p4 && cat /sys/block/{dev['b']}/queue/logical_block_size && echo MADE".replace("\n", "\\n"),
                       timeout=300)
        files = look(v, 1, "mkdir -p vendorfw m1n1 EFI/Other && head -c 9000000 /dev/urandom > vendorfw/firmware.cpio && "
                     f"head -c 3000000 /dev/urandom > m1n1/boot.bin && echo kept > EFI/Other/kept.txt && sha256sum {THEIRS}", "rw")
        v.run("sync")
        before, all_of_it = rest(), content_hash(beside)
        note("set up", "4096" in out and "MADE" in out and files.count("\n") == 2, f"{out.strip()[-300:]}\n{files}")

        rc, out = typed(v, f"rouge-install {INTO} /dev/{dev['b']}", dev["b"], timeout=300)
        same = content_hash(beside) == all_of_it
        note("the question", rc == 1 and "not confirmed" in out and "its files stay" in out and "STAYS as it is" in out
             and f"/dev/{dev['root']}, 23.0 GiB" in out and same,
             f"answered with the disk's name, not the partition's: status {rc}, the disk's hash unchanged: {same}\n{out.strip()[-2200:]}")

        def cut(v, place, after=None, lose=None):
            """The installation run up to PLACE (STOP_PY), let go on for AFTER
            seconds if given, and the power cut -> (the machine started again,
            what the command printed). LOSE: the words that give up a partition
            with unknown contents, where that is asked."""
            mark = v.mark()
            v.send(f"python3 /run/stop.py {place} {INTO} /dev/{dev['b']}; printf '\\n%s %s\\n' ENDED \"$?\"\n")
            # An end before its place is told at once, never waited out.
            for want, answer, limit in (*([(f"Type the words '{lose}'", lose + "\n", 300)] if lose else []),
                                        (r"Type the root partition's name", dev["root"] + "\n", 300),
                                        (f"STOPPED-AT {place.upper()}", "\n" if after else "", 1800)):
                if v.wait([want, r"ENDED \d+"], limit, since=mark)[0] != want:
                    raise RuntimeError(f"did not get to '{want}': {v.text()[-1500:]}")
                v.send(answer)
            time.sleep(after or 0)
            text = v.buf[mark:].decode("utf-8", "replace").replace("\r", "")
            v.power_cut()
            time.sleep(3)
            return up(), text

        def left(v):
            """Whether the cut changed nothing that is not given, nor a file
            that stays on the start-up partition."""
            now, same = look(v, 1, f"sha256sum {THEIRS}"), rest() == before
            return now == files and same, (f"every byte outside the two given partitions as before: {same}; the start-up "
                                           f"partition's other files too: {now == files}")

        def ours(v):
            """What of ours stands on the start-up partition."""
            return look(v, 1, "find loader EFI/BOOT EFI/systemd EFI/Linux EFI/rouge -type f 2>/dev/null").split()

        def installs(v, key, *words):
            """The next run, whose root holds what nothing says is ours: it asks."""
            listed = start_list(v)
            rc, out = typed(v, f"rouge-install {INTO} /dev/{dev['b']}", dev["root"], lose=LOSE)
            tops = look(v, 5, "ls -A; btrfs filesystem label .").split()
            good, told = left(v)
            # The screen of a computer that cannot start is there, and no word
            # that this installation did not finish.
            stop = look(v, 1, f"sha256sum <{SCREEN}; sha256sum </usr/lib/rouge/stop/cannot-start.efi.signed").split()[::2]
            there = ours(v)
            entered, list_said, _ = ours_added(listed, start_list(v), ids["1"], "/EFI/systemd/systemd-bootx64.efi")
            good &= len(stop) == 2 and stop[0] == stop[1] and not {WORDS, f"{SCREEN}.new"} & set(there) and entered
            told += f"; ours there: {there}; the firmware's list: {list_said}"
            note(key, rc == 0 and all(w in out for w in words) and f"Type the words '{LOSE}'" in out and "did not finish" not in out
                 and f"Installed on /dev/{dev['root']}" in out and good
                 and {"@homes", "@machine", "@os"} <= set(tops) and not {"@os-unfinished", ".start-up-partition"} & set(tops)
                 and tops[-1] == "root",
                 f"status {rc}; on the root: {tops}; {told}\n{out.strip()[-2500:]}")

        SCREEN, WORDS, LOSE = "EFI/Linux/rouge-cannot-start.efi", "EFI/rouge/cannot-start.words", "lose 23.0 GiB at 1.8 GiB"
        LEFT = "which an earlier installation left and which are replaced:"
        v, _ = cut(v, "install", 8)
        good, told = left(v)
        there = ours(v)
        note("cut while installing", good and {SCREEN, WORDS} <= set(there), f"cut 8 s into `bootc install`: {told}; ours: {there}")
        # What is of ours on the start-up partition when the power goes: nothing
        # until the root names that partition, and then nothing that the
        # firmware starts.
        v, out = cut(v, "naming")
        good, told = left(v)
        there = ours(v)
        note("cut before the root names it", good and not there and LEFT in out and all(f"\n              {x}\n" in out for x in (SCREEN, WORDS)),
             f"cut before the root names its start-up partition: {told}; ours: {there}\n{out.strip()[-1500:]}")
        v, out = cut(v, "named")
        good, told = left(v)
        there, named = ours(v), look(v, 5, "cat .start-up-partition", "ro,subvolid=5")
        note("cut after that", good and sorted(there) == sorted((SCREEN, WORDS)) and named.upper() == ids["1"].upper()
             and "in these partitions did not finish" in out and LEFT not in out,
             f"cut once the root names it ({named}): {told}; ours: {there}\n{out.strip()[-1500:]}")
        v, out = cut(v, "wiped")
        good, told = left(v)
        note("cut after the wipe", good and "in these partitions did not finish" in out and LEFT in out and SCREEN in out,
             f"the next run cut between the wipe of the root's mark and its new file system: {told}\n{out.strip()[-1500:]}")
        # The root holds what that run left, with no mark: a person is asked.
        installs(v, "installs after the cuts", "it is not empty, and whatever it holds is erased")

        # The root without its mark, and nothing says whose its contents are: only
        # a person's own answer gives them up. What is ours on the start-up
        # partition is then known by its boot image.
        v.run(f"wipefs --all --quiet /dev/{dev['root']} && sync")
        h = content_hash(beside)
        rc, out = v.run(f"rouge-install {INTO} /dev/{dev['b']} </dev/null 2>&1", timeout=300)
        same = content_hash(beside) == h
        note("unknown contents", rc not in (0, None) and f"{dev['root']} is not empty, and what is in it was not recognised" in out and same,
             f"without a person: status {rc}, the disk's hash unchanged: {same}\n{out.strip()[-600:]}")
        v, out = cut(v, "clearing", lose=LOSE)
        good, told = left(v)
        half = look(v, 1, "ls -d loader EFI/Linux/bootc/*.efi 2>&1")
        note("cut while clearing", good and "a system that starts from them no longer does" in out and "stop here:\n" in out and "\n              loader/" in out
             and "bootc_composefs" in half and "cannot access" in half,
             f"cut while an earlier system's files are cleared from the start-up partition: {told}\n{half}\n{out.strip()[-1500:]}")
        installs(v, "installs again", "stop here:\n")

        # The state between the two last writes, made by hand: the system has
        # its name and the label is still the old one. It is whole, whichever
        # subvolume the file system mounts by itself.
        look(v, 5, "btrfs filesystem label . rouge-incomplete && btrfs subvolume set-default @homes", "rw,subvolid=5")
        v.run("sync")
        h = content_hash(beside)
        _, out = v.run(f"blkid -p -o value -s LABEL /dev/{dev['root']}; mount -o ro /dev/{dev['root']} /run/look && ls -d /run/look/@os; umount /run/look; "
                       f"rouge-install {INTO} /dev/{dev['b']} </dev/null 2>&1; echo RC=$?", timeout=300)
        same = content_hash(beside) == h
        note("an installed system", "rouge-incomplete" in out and "cannot access" in out and "holds an installed system" in out
             and "RC=1" in out and same, "the old label beside an @os, and another subvolume mounted by itself: refused, the "
             f"disk's hash unchanged: {same}\n{out.strip()[-800:]}")

        rc, out = typed(v, f"rouge-install {F} /dev/{dev['w']}", dev["w"])
        _, t = v.run(f"sfdisk --json /dev/{dev['w']}")
        _, fs = v.run(f"fsck.vfat -n /dev/{dev['w']}p1 && mount -o ro /dev/{dev['w']}p2 /run/look && ls /run/look && umount /run/look; "
                      f"blkid -p -o value -s TYPE /dev/{dev['w']}p1; blkid -p -o value -s TYPE /dev/{dev['w']}p2; echo RC=$?", timeout=300)
        try:
            t = json.loads(t)["partitiontable"]
            parts = [(p["name"], p["start"], p["type"]) for p in t["partitions"]]
            last = t["partitions"][-1]
            fills = 0 <= t["lastlba"] - (last["start"] + last["size"] - 1) < 512
        except (ValueError, KeyError, IndexError):
            parts, fills = t, False
        note("a whole disk", rc == 0 and "(serial ig-w)" in out and fills and t["sectorsize"] == 4096 and [p[0] for p in parts] == ["EFI-SYSTEM", "root"]
             and parts[0][1] == 256 and parts[1][2] == root_type and "@os" in fs and "vfat" in fs and "btrfs" in fs,
             f"status {rc}; the table: {parts}; the root fills the disk: {fills}\n{fs.strip()[-500:]}\n{out.strip()[-600:]}")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        note("harness", False, f"harness error: {e!r}")
    finally:
        m.stop()

    # The disk alone, as a new machine, still with the old label.
    mm = Machine("I15", beside, extra_args=nvme("b", beside, drive=False), drive_opts=",if=none,id=b,discard=unmap")
    try:
        v = mm.start()
        v.login(300)
        ver, fol = booted_digest(v), followed(v)
        _, used = v.run("echo USED $(findmnt -rno SOURCE | grep -o 'nvme0n1p[0-9]*' | sort -u); echo SWAPS $(grep -c nvme /proc/swaps); "
                        "findmnt -no FSTYPE /home; systemctl is-active rouge-machine-area; bootctl status 2>/dev/null | grep 'Secure Boot:'")
        note("starts", ver == state.get("digest") and bool(ver) and fol == follow and "SWAPS 0" in used and "tmpfs" in used
             and set(re.findall(r"nvme0n1p\d+", used)) <= {"nvme0n1p1", "nvme0n1p5"} and "nvme0n1p5" in used
             and re.search(r"^active", used, re.M) and "enabled" in used,
             f"composefs digest {ver} (the installer's {state.get('digest')}); follows {fol}\n{used.strip()}")
        v.run(INSECURE)
        _, out = v.run("rouge-update 2>&1 | tail -6; echo RC=${PIPESTATUS[0]}", timeout=3600)
        came = restart(v, V.ev["I15"], "the update")
        img, ver2 = install_marker(v), booted_digest(v)
        note("update", "RC=0" in out and came and img == "two" and ver2 not in ("", ver), f"rouge-update:\n{out.strip()}\n"
             f"after the restart: image {img}, composefs {ver2}")
        _, out = v.run("rouge-update back 2>&1; echo RC=$?", timeout=300)
        came = restart(v, V.ev["I15"], "going back")
        ver3 = booted_digest(v)
        note("back", "RC=0" in out and came and ver3 == ver, f"rouge-update back:\n{out.strip()}\nafter the restart: composefs {ver3}")
        _, now = v.run(f"ls /boot >/dev/null; cd /boot && sha256sum {THEIRS}; cd /")
        v.poweroff()
        same = rest() == before
        note("the rest as it was", same and now.strip() == files, "after the start, the update and the going back: every byte outside "
             f"the two given partitions as before: {same}; the start-up partition's other files too: {now.strip() == files}")
    except Exception as e:  # noqa: BLE001
        note("harness", False, f"harness error: {e!r}")
    finally:
        mm.stop()
    record("I15", "Into given partitions of a disk with 4096-byte sectors, beside another system",
           "An NVMe disk with 4096-byte sectors holds another system's partitions (random bytes, a file system of the type "
           "of /home) around a start-up partition with files, an empty root of 23 GiB and one for swap. The disk's name "
           "typed instead of the partition's changes nothing. Cut 8 s into `bootc install`; before the root names its "
           "start-up partition (nothing of ours is there then) and after it (the screen of a computer that cannot start, "
           "and nothing that the firmware starts); right after the root's mark is wiped; and installed by the next run, which asks "
           "about what the root holds; then, with the root made anew by hand, cut while the first "
           "system's files are cleared from the start-up partition, and installed again: every time every byte outside the two given partitions is as before, and so are the files on the "
           "start-up one; after a whole installation our entry is in the firmware's list once and first, and the other entries "
           "and their order are as they were; and a finished system holds no word that its installation "
           "did not finish. With the old label beside the system's final name (the state between the two last writes, made "
           "by hand) and another default subvolume it is refused as an installed system, and starts, Secure Boot on; no "
           "other partition is mounted or swapped to; it updates "
           "and goes back, and the rest of the disk is still as before. A whole blank disk with such sectors gets its "
           "table and both file systems",
           "pass" if V.passed("I15") else "fail", "\n".join(V.ev["I15"]))
    for path in (beside, whole):
        os.unlink(path)


# The firmware's list of a running machine, variable by variable.
LIST_VARS = ("cd /sys/firmware/efi/efivars && for f in BootOrder-* Boot[0-9A-F][0-9A-F][0-9A-F][0-9A-F]-*; do "
             "echo VAR ${f%%-*} $(od -An -v -tx1 -j4 $f | tr -d ' \\n'); done; cd /")


def start_list(v):
    """{Boot#### or BootOrder: its contents}."""
    out = v.run(LIST_VARS)[1].replace("\r", "")
    return {name: bytes.fromhex(data) for name, data in re.findall(r"^VAR (Boot[0-9A-F]{4}|BootOrder) ([0-9a-f]*)$", out, re.M)}


def ours_added(before, after, partition, path):
    """What the installer did to the firmware's list: (as it is to be, in
    words, our entry's variable). Ours, for `path` on the partition with the id
    `partition`, is first; no other entry is changed, removed or new; the
    order of the others is as it was."""
    def numbers(data):
        return [data[i:i + 2] for i in range(0, len(data), 2)]
    order, was = numbers(after.get("BootOrder", b"")), numbers(before.get("BootOrder", b""))
    name = f"Boot{int.from_bytes(order[0], 'little'):04X}" if order else None
    entry = after.get(name, b"")
    ours = (entry[6:].startswith("Rouge\0".encode("utf-16-le")) and uuid.UUID(partition).bytes_le in entry
            and (path.replace("/", "\\") + "\0").encode("utf-16-le") in entry)
    kept = all(after.get(n) == d for n, d in before.items() if n not in ("BootOrder", name))
    alone = set(after) - set(before) <= {name}
    ordered = bool(order) and order == order[:1] + [n for n in was if n != order[0]]
    return (ours and kept and alone and ordered,
            f"first is {name}, ours: {ours}; the others as they were: {kept and alone}; their order: {ordered} "
            f"({len(was)} before, {len(order)} now)", entry)


def start_entry(m, name, disk, number, path, then=()):
    """The firmware's list of what it starts, of a machine that is off: the
    program at path on partition NUMBER of the raw disk image, as an installer
    writes it (by the partition's id), and after it those of `then`, each a
    (name, path) or (name, path, another disk) on that partition. A name that is
    bytes is a whole entry, as the installer wrote it."""
    def option(name, path, disk=disk):
        if isinstance(name, bytes):
            return name
        with open(disk, "rb") as f:
            f.seek(1024 + 128 * (number - 1))
            row = f.read(128)
        first, last = (int.from_bytes(row[a:a + 8], "little") for a in (32, 40))
        where = (b"\x04\x01" + struct.pack("<HIQQ", 42, number, first, last - first + 1) + row[16:32] + b"\x02\x02")
        words = (path.replace("/", "\\") + "\0").encode("utf-16-le")
        where += b"\x04\x04" + struct.pack("<H", 4 + len(words)) + words + b"\x7f\xff\x04\x00"
        return struct.pack("<IH", 1, len(where)) + (name + "\0").encode("utf-16-le") + where
    entries = {0x77 + i: option(*x) for i, x in enumerate([(name, path), *then])}
    spec = os.path.join(A.work, "entry.json")
    with open(spec, "w") as f:
        json.dump({"version": 2, "variables": [
            {"name": n, "guid": "8be4df61-93ca-11d2-aa0d-00e098032b8c", "attr": 7, "data": d.hex()}
            for n, d in (*((f"Boot{n:04X}", x) for n, x in entries.items()),
                         ("BootOrder", b"".join(struct.pack("<H", n) for n in entries)))]}, f)
    sh("virt-fw-vars", "--inplace", m.vars, "--set-json", spec)


def t_install_windows():
    """I19 (task T1619): rouge-install beside a stand-in for Windows, whose
    start-up partition of 100 MB stays its own: the boot images go to a boot
    partition, and of ours only the boot loader comes there. Cut on the way,
    installed, started, updated, taken back, with a version that does not start
    and with a withdrawn key; the other system's files never change."""
    from integrity import Verdicts
    MIB = 1 << 20
    follow = f"{REGISTRY}/rouge-test:follow"
    V = Verdicts({"I19": ["set up", "the question", "the other system starts after a cut", "cut before the name", "somebody else's file",
                          "installs after the cut", "starts", "an ordinary start", "the other system starts", "an older loader",
                          "another build of the loader", "a mark on both start-up partitions", "update", "a version that does not start", "back", "a withdrawn key",
                          "Windows by default: going back", "Windows by default: an update", "Windows by default: a restart",
                          "Windows on two disks", "the rest as it was"]})
    note = lambda key, good, line: V.note("I19", key, good, line)  # noqa: E731
    ids = {n: f"{n * 8}-aaaa-4bbb-8ccc-0123456789ab" for n in "145"}
    # As Windows lays a disk out, in MiB, with room made behind its own
    # partition: a boot partition and the smallest root that is taken.
    plan = [(1, 100, "C12A7328-F81F-11D2-BA4B-00A0C93EC93B", "1"), (101, 16, "E3C9E316-0B5C-4DB8-817D-F92DF00215AE", ""),
            (117, 512, "EBD0A0A2-B9E5-4433-87C0-68B6B72699C7", ""), (629, 1024, "BC13C2FF-59E6-4262-A352-B275FD6F7172", "4"),
            (1653, 23 << 10, "4F68BCE3-E8CD-4DB1-96E7-FBCAF984B709", "5"), (25205, 600, "DE94BBA4-06D1-4D40-A16A-BFD50179D6AC", "")]
    end = sum(plan[-1][:2])
    given = [(a, a + n) for a, n, _, i in plan if i]
    table = "label: gpt\\n" + "".join(f"start={a * 2048}, size={n * 2048}, type={t}" + (f", uuid={ids[i]}" if i else "") + "\\n"
                                       for a, n, t, i in plan)
    disk = os.path.join(A.work, "iw.raw")
    with open(disk, "wb") as f:
        for at, size in ((101, 16), (117, 64), (600, 1), (25205, 8), (end + 2, 1)):
            f.seek(at * MIB)
            f.write(os.urandom(size * MIB))
        f.truncate((end + 16) * MIB)

    def nvme(drive=True):
        return (["-drive", f"file={disk},format=raw,if=none,id=b,discard=unmap"] if drive else []) + [
            "-device", "nvme,serial=iw-b,drive=b"]

    rest = lambda: content_hash(disk, but=given)  # noqa: E731
    # Windows' two copies of its start-up program are, here, a program that the
    # firmware takes under Secure Boot and that says on the console that it
    # runs: the screen of a computer that cannot start. The one at the fallback
    # place is another build of it: PE's own checksum differs, which no
    # signature covers.
    SCREEN, OTHER_SAYS = "/usr/lib/rouge/stop/cannot-start.efi.signed", "This computer could not start"
    CHANGE = ("import sys\nd, word = open(sys.argv[1], 'rb').read(), b'LoaderInfo: systemd-boot '\n"
              "if sys.argv[2] == 'older':\n    d = d.replace(word + b'2', word + b'1')\n"
              "else:\n    d = bytearray(d)\n    d[int.from_bytes(d[60:64], 'little') + 88] ^= 1\nopen(sys.argv[1], 'wb').write(d)\n")
    CHANGER = f"echo {base64.b64encode(CHANGE.encode()).decode()} | base64 -d >/run/change.py"
    FALLBACK = f"mkdir -p EFI/Boot && cp {SCREEN} EFI/Boot/bootx64.efi && python3 /run/change.py EFI/Boot/bootx64.efi build"
    MAKE = (f"mkdir -p EFI/Microsoft/Boot/en-US EFI/Microsoft/Recovery EFI/HP && cp {SCREEN} EFI/Microsoft/Boot/bootmgfw.efi && "
            f"{FALLBACK} && head -c 40000 /dev/urandom >EFI/Microsoft/Boot/BCD && "
            "head -c 90000 /dev/urandom >EFI/Microsoft/Boot/en-US/bootmgfw.efi.mui && head -c 30000 /dev/urandom >EFI/Microsoft/Recovery/BCD && "
            "head -c 20000000 /dev/urandom >EFI/HP/update.bin")
    # What is ours there: a folder and a file. Every path in lower case: FAT
    # tells no difference.
    FOLDER, THERE = "efi/rouge", "efi/rouge/bootx64.efi"
    LIST = ("(find . -type f -exec sha256sum {} +; find . -mindepth 1 -type d -printf 'dir  %p\\n') | tr A-Z a-z | sort -k2")
    OURS, NEW = "/efi/EFI/ROUGE/BOOTX64.EFI", "/usr/lib/systemd/boot/efi/systemd-bootx64.efi.signed"
    STICK = '{"version":1,"timeZone":"Europe/Berlin"}'
    INTO = f"--follow {follow} --from-self --into-esp {ids['1']} --into-boot {ids['4']} --into-root {ids['5']}"

    def files_of(text):
        return {p[2:]: h for h, p in re.findall(r"^([0-9a-f]{64}|dir)  (\./.*)$", text, re.M)}

    def esp_bits():
        """The other system's start-up partition, every byte of it."""
        return content_hash(disk, but=[(0, 1), (101, end + 16)])

    def loader_seen():
        """Whether any of our loader is on that partition yet, by the disk."""
        with open(disk, "rb") as f:
            f.seek(MIB)
            return b"#### LoaderInfo: systemd-boot " in f.read(100 * MIB)

    m = Machine("IW", overlay("IW"), extra_args=nvme() + ["-global", "virtio-blk-pci.bootindex=0"])
    dev, state = {}, {}

    def up():
        v = m.start()
        v.login(300)
        v.run("echo " + base64.b64encode(STOP_PY.encode()).decode() + f" | base64 -d > /run/stop.py; {CHANGER}; mkdir -p /run/look")
        dev["b"] = v.run("for d in /sys/block/nvme*; do echo ${d##*/}; done")[1].split()[-1]
        dev["root"] = f"{dev['b']}p5"
        return v

    def look(v, part, cmd, options="ro"):
        return v.run(f"mount -o {options} /dev/{dev['b']}p{part} /run/look && (cd /run/look && {cmd}); umount /run/look",
                     timeout=300)[1].strip()

    def left(now):
        """Whether all of the other system is as before, by what is on its
        start-up partition now -> (that, what is there besides, words)."""
        same, extra = rest() == state["rest"], sorted(set(now) - set(state["files"]))
        kept = {p: h for p, h in now.items() if p in state["files"]} == state["files"]
        return kept and same, extra, (
            f"every byte outside the three given partitions as before: {same}; the other system's files: {kept}; besides them: {extra}")

    # The disk alone, as a computer of its own.
    mm = Machine("I19", disk, extra_args=nvme(False), drive_opts=",if=none,id=b,discard=unmap")
    clean = mm.extra_args

    def other_starts(path=None):
        """Whether the firmware starts the other system on the disk alone: by
        an entry for the program at path, or knowing of no entry at all. The
        firmware's memory is as it was after it."""
        kept = f"{mm.vars}.kept"
        shutil.copyfile(mm.vars, kept)
        shutil.copyfile(A.enrolled_vars, mm.vars)
        if path:
            start_entry(mm, "Other", disk, 1, path)
        # Without graphics that program writes its words on the console.
        mm.extra_args = clean + ["-vga", "none"]
        try:
            v = mm.start()
            p, _ = v.wait([OTHER_SAYS, vmtest.LOGIN], 180)
            text = v.text()
        finally:
            mm.stop()
            mm.extra_args = clean
            shutil.move(kept, mm.vars)
        # The firmware breaks its lines where the console ends.
        text = "".join(re.sub(r"\x1b\[[0-9;=]*[A-Za-z]", "", text).split())
        first = re.search(r"BdsDxe:starting(Boot[0-9A-F]{4}).*?(?=BdsDxe:|$)", text)
        by_entry = bool(first and first[1] == "Boot0077" and path and path.replace("/", "\\") in first[0])
        return p == OTHER_SAYS and by_entry == bool(path), f"the firmware starts {first and first[0][:200]}; it says: {p}"

    try:
        v = up()
        state["digest"] = booted_digest(v)
        _, out = v.run(f"printf '{table}' | sfdisk -q /dev/{dev['b']} && udevadm settle && mkfs.vfat -F 32 -n SYSTEM /dev/{dev['b']}p1 >/dev/null && "
                       # Windows writes a label to the root folder alone, not to the first sector and its copy.
                       f"for at in 71 3143; do printf 'NO NAME    ' | dd of=/dev/{dev['b']}p1 bs=1 seek=$at conv=notrunc status=none; done && "
                       f"fsck.vfat -n /dev/{dev['b']}p1; echo MADE",
                       timeout=300)
        state["files"] = files_of(look(v, 1, f"{MAKE} && {LIST}", "rw"))
        v.run("sync")
        state["rest"], whole = rest(), content_hash(disk)
        two_ = {state["files"].get(p) for p in ("efi/boot/bootx64.efi", "efi/microsoft/boot/bootmgfw.efi")}
        note("set up", "MADE" in out and "There is no label in boot sector, but there is volume label 'SYSTEM'" in out and len(state["files"]) == 13 and len(two_) == 2 and None not in two_ and not loader_seen(),
             f"{out.strip()[-300:]}\n{sorted(state['files'])}")

        rc, out = typed(v, f"rouge-install {INTO} /dev/{dev['b']}", dev["b"], timeout=300)
        same = content_hash(disk) == whole
        note("the question", rc == 1 and "not confirmed" in out and "the start-up partition of the other system, which stays its own" in out
             and "This is for tests" in out and same,
             f"answered with the disk's name, not the partition's: status {rc}, the disk's hash unchanged: {same}\n{out.strip()[-2200:]}")

        # The power goes once our loader is on the other system's start-up
        # partition: something of ours is there without a system behind it.
        mark = v.mark()
        v.send(f"python3 /run/stop.py install,loader {INTO} /dev/{dev['b']}; printf '\\n%s %s\\n' ENDED \"$?\"\n")
        early = []
        for want, answer, limit in ((r"Type the root partition's name", dev["root"] + "\n", 300), ("STOPPED-AT INSTALL", "\n", 1800),
                                    ("STOPPED-AT LOADER", "", 1800)):
            if v.wait([want, r"ENDED \d+"], limit, since=mark)[0] != want:
                raise RuntimeError(f"did not get to '{want}': {v.text()[-1500:]}")
            early.append(loader_seen())
            v.send(answer)
        v.power_cut()
        time.sleep(3)
        good, told = other_starts("/EFI/Microsoft/Boot/bootmgfw.efi")
        note("the other system starts after a cut", good, f"by its own entry, before anything is recovered: {told}")
        v = up()
        good, extra, told = left(files_of(look(v, 1, LIST)))
        names = look(v, 5, "cat .start-up-partition", "ro,subvolid=5").lower().split("\n")
        note("cut before the name", good and extra == [FOLDER, THERE] and early == [False, False, True]
             and [n.strip() for n in names] == [ids["4"]],
             f"seen there before `bootc install`, and at the cut: {early[1:]}; {told}; the root names {names}")

        # Somebody else's files where a loader like ours reads, and in our own
        # folder: the unfinished installation in the root changes nothing about
        # that.
        look(v, 1, "mkdir loader && echo x >loader/other.conf && echo x >EFI/ROUGE/notes.txt", "rw")
        whole = content_hash(disk)
        rc, out = v.run(f"rouge-install {INTO} /dev/{dev['b']} </dev/null 2>&1", timeout=300)
        same = content_hash(disk) == whole
        note("somebody else's file", rc not in (0, None) and "not known for this system's (EFI/ROUGE/notes.txt, loader/other.conf)" in out and same,
             f"status {rc}, the disk's hash unchanged: {same}\n{out.strip()[-600:]}")
        # And from here on the other system has no fallback file.
        look(v, 1, "rm loader/other.conf EFI/ROUGE/notes.txt && rmdir loader && rm -r EFI/Boot", "rw")
        state["away"] = {p: state["files"].pop(p) for p in ("efi/boot", "efi/boot/bootx64.efi")}

        listed = start_list(v)
        rc, out = typed(v, f"rouge-install {INTO} /dev/{dev['b']}", dev["root"])
        now = files_of(look(v, 1, LIST))
        good, extra, told = left(now)
        whose = now.get(THERE) == v.run(f"sha256sum <{NEW}")[1].split()[0]
        same, list_said, _ = ours_added(listed, start_list(v), ids["1"], "/EFI/ROUGE/BOOTX64.EFI")
        boot = look(v, 4, "find . -type f")
        tops = look(v, 5, "ls -A", "ro,subvolid=5").split()
        note("installs after the cut", rc == 0 and f"Installed on /dev/{dev['root']}" in out and "in these partitions did not finish" in out
             and good and extra == [FOLDER, THERE] and whose and same
             and "./EFI/Linux/bootc/" in boot and "./loader/entries/bootc_" in boot and "cannot-start.words" not in boot
             and not {".start-up-partition", "@os-unfinished"} & set(tops) and "@os" in tops,
             f"beside a system without a fallback file: status {rc}; {told}; the loader is the image's: {whose}; the firmware's list: "
             f"{list_said}; on the root: {tops}; on the boot partition:\n{boot}\n{out.strip()[-2500:]}")
        # What the installer's stick leaves for the first start's setup.
        look(v, 4, f"mkdir -p loader/rouge && echo '{STICK}' >loader/rouge/setup.json", "rw")
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        note("harness", False, f"harness error: {e!r}")
    finally:
        m.stop()

    def credential(name, text):
        return ["-smbios", f"type=11,value=io.systemd.credential.binary:{name}={base64.b64encode(text.encode()).decode()}"]
    try:
        # From right after the installation on.
        bits = esp_bits()
        start_entry(mm, "Rouge", disk, 1, "/EFI/ROUGE/BOOTX64.EFI", [("Windows Boot Manager", "/EFI/Microsoft/Boot/bootmgfw.efi")])
        v = mm.start()
        v.login(300)
        ver, fol = booted_digest(v), followed(v)
        BOOTED = ("ls /boot /efi >/dev/null; echo BOOT=$(findmnt -nro SOURCE,FSTYPE -t vfat /boot) EFI=$(findmnt -nro SOURCE,FSTYPE -t vfat /efi); "
                  "echo OPTIONS=$(findmnt -nro OPTIONS -t vfat /efi); echo PATHS=$(bootctl --print-boot-path):$(bootctl --print-esp-path); "
                  "echo SCREEN=$(cat /boot/EFI/Linux/rouge-cannot-start.efi | cmp - " + SCREEN + " && echo same); "
                  "systemctl is-failed systemd-boot-update.service efi.mount boot.mount; "
                  "grep -qx 'ExecStart=bootctl --variables=no --graceful update' /usr/lib/systemd/system/systemd-boot-update.service && echo SYSTEMD=same; "
                  "echo SEED=$(systemctl show -P ConditionResult systemd-boot-random-seed.service); bootctl status 2>/dev/null | grep 'Secure Boot:'")

        def mounts(v):
            """Whether the boot partition is at /boot and the other system's
            start-up partition read-only at /efi, with no seed written. Also
            that systemd's own command is still the one that shared-efi stands
            in for."""
            _, out = v.run(BOOTED)
            options = set(re.search(r"OPTIONS=(\S*)", out)[1].split(","))
            return ("BOOT=/dev/nvme0n1p4 vfat EFI=/dev/nvme0n1p1 vfat" in out
                    and {"ro", "nosuid", "nodev", "noexec", "noatime", "nosymfollow"} <= options
                    and "PATHS=/boot:/efi" in out and "SCREEN=same" in out and "SEED=no" in out and "SYSTEMD=same" in out
                    and "enabled" in out and not re.search(r"^failed", out, re.M)), out.strip()

        def theirs(v):
            """left(), of the running system."""
            return left(files_of(v.run(f"ls /efi >/dev/null; cd /efi && {LIST}; cd /")[1]))
        good, told = mounts(v)
        # The first start's setup reads our boot partition, not the loader's.
        _, asks = v.run("systemctl restart rouge-setup-suggestions.service; echo FETCH=$(systemctl show -P Result rouge-setup-suggestions.service) "
                        "$(cat /run/rouge/setup/suggestions.json); journalctl -b -p err -o cat --no-pager | tail -5")
        v.run(INSECURE)
        ok, names = uncounted(v)
        kept, extra, files = theirs(v)
        note("starts", ver == state.get("digest") and bool(ver) and fol == follow and good and ok and kept and extra == [FOLDER, THERE]
             and f"FETCH=success {STICK}" in asks,
             f"composefs digest {ver} (the installer's {state.get('digest')}); follows {fol}; entries {names}\n{told}\nno fallback file came: {files}\n"
             f"{asks.strip()[-600:]}")
        t0 = time.time()
        v.poweroff()
        took = time.time() - t0
        first = esp_bits() == bits
        mm.stop()
        v = mm.start()
        v.login(300)
        v.run(INSECURE)
        v.run("ls /efi >/dev/null; sleep 30; sync")
        in_use = esp_bits() == bits
        mm.vm.power_cut()
        after_cut = esp_bits() == bits
        time.sleep(3)
        v = mm.start()
        v.login(300)
        v.run(INSECURE)
        good, told = mounts(v)
        note("an ordinary start", ok and first and in_use and after_cut and good and took < 60,
             f"entries {names}; the shut-down took {took:.0f} s; not one bit of the other system's start-up partition changes from the "
             f"installation to the end of the first start: {first}, in the next one: {in_use}, nor by a power cut in it: {after_cut}\n{told}")

        # The other system has its fallback file again.
        _, out = v.run(f"{CHANGER}; mount -o remount,rw /efi && cd /efi && {FALLBACK}; cd /; mount -o remount,ro /efi && echo BACK")
        state["files"].update(state.pop("away"))
        v.poweroff()
        mm.stop()
        good, told = other_starts()
        note("the other system starts", good and "BACK" in out, f"with a firmware that knows nothing of ours: {told}")
        v = mm.start()
        v.login(300)
        v.run(INSECURE)

        # The loader there made one of an older version: replaced. Then one of
        # the same version in other bytes, which the firmware takes as it would
        # another build signed anew.
        _, out = v.run(f"{CHANGER}; mount -o remount,rw /efi && python3 /run/change.py {OURS} older && mount -o remount,ro /efi; "
                       f"cmp -s {OURS} {NEW} || echo OLDER; systemctl restart systemd-boot-update.service; "
                       f"cmp -s {OURS} {NEW} && echo REPLACED; journalctl -b -o cat --no-pager -u systemd-boot-update | tail -12")
        good, told = mounts(v)
        kept, extra, files = theirs(v)
        note("an older loader", "OLDER" in out and "REPLACED" in out and good and kept and extra == [FOLDER, THERE],
             f"{out.strip()}\n{files}\n{told}")
        _, out = v.run(f"mount -o remount,rw /efi && python3 /run/change.py {OURS} build && mount -o remount,ro /efi; sha256sum <{OURS}")
        v.poweroff()
        mm.stop()
        # Both start-up partitions have the mark of one that was not unmounted,
        # which systemd's check takes away: ours is checked, the other system's
        # is passed over.
        with open(disk, "r+b") as f:
            for at in (1, 629):
                f.seek(at * MIB + 0x41)
                f.write(b"\1")
        bits = esp_bits()
        v = mm.start()
        v.login(300)
        v.run(INSECURE)
        good, told = mounts(v)
        v.run("sleep 30; sync")
        in_use = esp_bits() == bits
        _, checks = v.run("journalctl -b -o cat --no-pager -t systemd-fsck; systemctl list-units --all --plain --no-legend 'systemd-fsck@*'")
        note("a mark on both start-up partitions", good and in_use and checks.count("Dirty bit is set") == 1
             and re.search(r"part1 is another system's start-up partition: it is not checked", checks) and "/dev/nvme0n1p4: " in checks
             and len(re.findall(r"^systemd-fsck@\S+ +loaded +active +exited", checks, re.M)) == 2,
             f"ours is mended, and not one bit of the other system's changed: {in_use}\n{checks.strip()[-1500:]}")
        _, now = v.run(f"sha256sum <{OURS}; cmp -s {OURS} {NEW} || echo OTHER; journalctl -b -o cat --no-pager -u systemd-boot-update | tail -8")
        note("another build of the loader", bool(re.match(r"[0-9a-f]{64}", out.strip())) and out.strip()[:64] in now and "OTHER" in now
             and in_use and good, f"the same version in other bytes, before and after a start: {out.strip()}, {now.strip()}\n"
             f"not one bit of the start-up partition changed in it: {in_use}\n{told}")

        a = image_digest(v)
        ev = V.ev["I19"]
        staged = follow_to(v, "two", ev)
        came = reboot_until_login(v)[0]
        ok, names = uncounted(v)
        x, img = image_digest(v), install_marker(v)
        good, told = mounts(v)
        # Its entry lay counted on the boot partition, and our command took the counter off there.
        marked = v.run("journalctl -b -u systemd-bless-boot.service -o cat --no-pager")[1].strip()
        ok &= "rouge-update: this start is marked good" in marked
        # Where the kernel's command line names this version.
        word = v.run("tr ' ' '\\n' </proc/cmdline | grep '^composefs.digest='")[1].strip().splitlines()[-1]
        note("update", staged and came and ok and img == "two" and x != a and good, f"image {img}, {x}; entries {names}\n{marked[-300:]}\n{told}")
        v.poweroff()
        mm.stop()

        # As G5: this version stops in the initramfs at every start, which then
        # finds the counted entry on the boot partition, not beside the loader.
        mm.extra_args = clean + (credential("systemd.extra-unit.rouge-test-fail.service",
                                            f"[Unit]\nDefaultDependencies=no\nConditionKernelCommandLine={word}\n"
                                            "ConditionPathExists=/etc/initrd-release\nBefore=initrd-root-fs.target\nOnFailure=emergency.target\n"
                                            "OnFailureJobMode=replace-irreversibly\n[Service]\nType=oneshot\nExecStart=/usr/bin/false\n")
                                 + credential("systemd.unit-dropin.initrd-root-fs.target~70-rouge-test", "[Unit]\nWants=rouge-test-fail.service\n"))
        v = mm.start()
        back = went_back(v, a, 0, 900)
        ended = trial_end(v, a, x, ev, "after going back")
        good, told = mounts(v)
        note("a version that does not start", back and ended and good, f"went back by itself: {back}\n{told}")
        v.poweroff()
        mm.stop()
        mm.extra_args = clean
        v = mm.start()
        v.login(300)
        v.run(INSECURE)
        rc, out = v.run("rouge-update --again 2>&1", timeout=900)
        came = reboot_until_login(v)[0]
        ok, names = uncounted(v)
        ran = image_digest(v)
        rc2, out2 = v.run("rouge-update back 2>&1", timeout=900)
        came2 = reboot_until_login(v)[0]
        note("back", rc == 0 and came and ok and ran == x and rc2 == 0 and came2 and image_digest(v) == a,
             f"--again: status {rc}, then runs {ran}, entries {names}; back: status {rc2}, then runs {image_digest(v)}\n{out.strip()[-500:]}\n{out2.strip()[-500:]}")

        # An update whose notice withdraws the key that our loader there is
        # signed with. The notice itself waits while the version before is kept
        # (K1); the loader does not.
        changed = esp_bits() == bits
        staged = follow_to(v, "three", ev)
        came = reboot_until_login(v)[0]
        ok, names = uncounted(v)
        waits, said_ = withdrawal(v, "waits")
        who, want = signers_on(v).get("EFI/ROUGE/BOOTX64.EFI"), signer_of("three")
        image = v.run(f"cmp -s {OURS} {NEW} && echo IMAGE")[1]
        good, told = mounts(v)
        kept, extra, files = theirs(v)
        v.poweroff()
        bits = esp_bits()
        mm.stop()
        # From here on Windows' stand-in writes its words on the console.
        mm.extra_args = clean + ["-vga", "none"]
        v = mm.start()
        v.login(300)
        v.run(INSECURE)
        starts, _ = mounts(v)
        note("a withdrawn key", staged and came and ok and waits and who == want != signer_of("a") and "IMAGE" in image and good
             and kept and extra == [FOLDER, THERE] and starts,
             f"entries {names}; the notice: {said_.strip()}; our loader there is signed by {who}, the update by {want}, the version before by "
             f"{signer_of('a')}; {files}\n{told}\nand the next start: {starts}")

        # A person chose that Windows starts by itself (T2351): what waits for a
        # restart comes before it, and a restart with nothing waiting goes there.
        MARKS = ("for n in OneShot Preferred Default; do f=/sys/firmware/efi/efivars/LoaderEntry$n-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f; "
                 "[ -e $f ] && echo \"$n=$(tail -c +5 $f | tr -d '\\0')\"; done; echo MARKS")

        def marks(v):
            """What the loader is told to start, {OneShot, Preferred, Default}."""
            return dict(re.findall(r"^(OneShot|Preferred|Default)=(\S+)", v.run(MARKS)[1], re.M))
        three, chosen = image_digest(v), {"Default": "auto-windows"}
        # Chosen as Settings does it (com.rougeos.StartChoice), with 3 seconds.
        CHOICE = "varlinkctl call --json=short /run/rouge-start-choice/socket com.rougeos.StartChoice."
        _, out = v.run(f"""{CHOICE}SetDefault '{{"id":"auto-windows"}}' && {CHOICE}SetSeconds '{{"seconds":3}}' && """
                       "rouge-update back 2>&1; echo RC=$?", timeout=900)
        came = reboot_until_login(v)[0]
        was, now_ = image_digest(v), marks(v)
        note("Windows by default: going back", "RC=0" in out and came and was not in (None, three) and now_ == chosen,
             f"runs {was}, the update before {three}; the loader is told {now_}\n{out.strip()[-500:]}")
        rc, out = v.run("rouge-update --again 2>&1", timeout=900)
        came = reboot_until_login(v)[0]
        ok, names = uncounted(v)
        ran, now_ = image_digest(v), marks(v)
        _, units = v.run("systemctl show -P Result rouge-boot-start.service rouge-boot-restart.service")
        _, kept_choice = v.run(f"{CHOICE}Get '{{}}'")
        note("Windows by default: an update", rc == 0 and came and ok and ran == three and now_ == chosen and units.split() == ["success"] * 2
             and '"default":"auto-windows"' in kept_choice and '"seconds":3' in kept_choice,
             f"--again: status {rc}, then runs {ran}; entries {names}; the loader is told {now_}; the two units: {units.split()}; "
             f"the call says {kept_choice.strip()[-400:]}\n{out.strip()[-500:]}")
        kept, extra, files = theirs(v)
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        p, _ = v.wait([OTHER_SAYS, vmtest.LOGIN], 300, since=mark)
        if p == OTHER_SAYS:
            person_times.cut(v, "this restart is to end in the other system")
        text = re.sub(r"\x1b\[[0-9;=]*[A-Za-z]", " ", v.text(mark))
        shown, begun = "Boot in 3s" in text, re.findall(r"BdsDxe: starting (Boot[0-9A-F]{4})", text)
        note("Windows by default: a restart", p == OTHER_SAYS and shown and begun[:2] == ["Boot0077", "Boot0078"],
             f"the firmware starts {begun}, ours first and then the other system by its own entry; our list was shown before: {shown}; it says: {p}")
        mm.stop()

        # A second disk with the same start-up partition under another id: two
        # entries of one name, the one of the other disk first. Whichever disk
        # our loader comes from, the firmware is told to start that disk's.
        second = os.path.join(A.work, "second.raw")
        with open(disk, "rb") as f, open(second, "wb") as g:
            g.truncate(103 * MIB)
            f.seek(MIB)
            g.seek(MIB)
            g.write(f.read(100 * MIB))
        subprocess.run(["sfdisk", "-q", second], input="label: gpt\nstart=2048, size=204800, type=U\n", text=True, check=True)
        mm.extra_args = clean + ["-vga", "none", "-drive", f"if=none,id=second,format=raw,file={second}", "-device", "virtio-blk-pci,drive=second"]
        name, path, starts = "Windows Boot Manager", "/EFI/Microsoft/Boot/bootmgfw.efi", []
        for here, there in ((disk, second), (second, disk)):
            start_entry(mm, "Rouge", here, 1, "/EFI/ROUGE/BOOTX64.EFI", [(name, path, there), (name, path, here)])
            v = mm.start()
            p, _ = v.wait([OTHER_SAYS, vmtest.LOGIN], 180)
            starts.append((p == OTHER_SAYS, re.findall(r"BdsDxe: starting (Boot[0-9A-F]{4})", v.text())[:2]))
            mm.stop()
        os.unlink(second)
        note("Windows on two disks", starts == [(True, ["Boot0077", "Boot0079"])] * 2,
             f"our loader (0077) from the first disk and then from the second; 0078 is the other disk's entry, 0079 its own: {starts}")
        again = esp_bits() == bits
        note("the rest as it was", kept and extra == [FOLDER, THERE] and changed and again,
             f"after all of it: {files}; its start-up partition, every bit from that other build of the loader to going back: {changed}, "
             f"and from the withdrawn key to Windows by default: {again}")
    except Exception as e:  # noqa: BLE001
        note("harness", False, f"harness error: {e!r}")
    finally:
        mm.stop()
    record("I19", "Beside another system, whose start-up partition stays its own",
           "A disk as Windows lays it out (stand-ins for its files, no Windows) with a boot partition of 1 GiB and an empty root of 23 GiB "
           "made in its free room. Cut once our loader is on the start-up partition and the system has no name yet, every file there is as before, "
           "and the other system starts by its own entry; with somebody else's file in `loader` the next run is refused, and without it "
           "installs, here with no fallback file there, and none comes. Then every file is as before, with our loader besides, and nothing "
           "outside the given partitions changed. With an "
           "entry for our loader and Secure Boot on ours starts: the boot partition at /boot, the other start-up partition at /efi, read-only. "
           "The firmware that knows nothing of ours starts the other system by its fallback file. "
           "A loader of an older version there is replaced, and so is one whose signing key an update withdraws; one of the same version "
           "in other bytes stays, and starts. "
           "From the installation on a start, a power cut in it and a shut-down change no bit there, with that other build too, nor do an "
           "update, a version that fails three times in the initramfs and is left by itself, that version again, and going back. "
           "With the other system chosen to start by itself, going back and an update still come to ours at their restart, and a restart "
           "with nothing waiting shows our list and then has the firmware start the other system. With two disks and two entries of one "
           "name it is the one of the disk that our loader came from",
           "pass" if V.passed("I19") else "fail", "\n".join(V.ev["I19"]))
    os.unlink(disk)


# -- G: a version on trial (spec 08, task T054) --------------------------------

LOADER = "4a67b082-0a4c-41cf-b6c7-440b29bb8c4f"
ENTRIES_CMD = "ls /boot/loader/entries; echo ENTRIES-END"
# Every file of the EFI partition with its size, time and hash; the loader's
# random seed is written at every start, by systemd.
ESP_CMD = ("cd /boot && find . -type f ! -path ./loader/random-seed -exec stat -c '%n %s %y' {} + | sort && "
           "find . -type f ! -path ./loader/random-seed -exec sha256sum {} + | sort; cd /; echo ESP-END")
GONE_BACK = "did not start; this computer runs"
# The unit waits itself until the start is good, so it has ended when it is no
# longer active.
FALLBACK_ENDED = ("echo $(systemctl show -P ActiveState rouge-boot-fallback.service) "
                  "$([ $(systemctl show -P ExecMainExitTimestampMonotonic rouge-boot-fallback.service) -gt 0 ] && echo ran)")


def entry_names(v, folder="/boot/loader/entries"):
    _, out = v.run(f"ls {folder} 2>/dev/null; echo ENTRIES-END")
    return sorted(l.strip() for l in out.split("ENTRIES-END")[0].split() if l.strip().endswith(".conf"))


def counted(names):
    return [n for n in names if "+" in n]


def wait_for(v, cmd, want, timeout):
    """`cmd` run every 3 s until its output matches `want`; (True or False, the last output)."""
    end = time.time() + timeout
    out = ""
    while time.time() < end:
        _, out = v.run(cmd)
        if re.search(want, out, re.M):
            return True, out
        time.sleep(3)
    return False, out


def uncounted(v, timeout=120):
    """No counter is left in the loader's entries (the start was marked good)
    and the unit that takes it off has ended: until then nothing is staged."""
    end = time.time() + timeout
    while True:
        names = entry_names(v)
        busy = "activating" in v.run("systemctl is-active systemd-bless-boot.service")[1].split()
        if names and not counted(names) and not busy:
            return True, names
        if time.time() > end:
            return False, names
        time.sleep(3)


def follow_to(v, tag, ev, names=()):
    """The tag the machine follows moved to TAG and `rouge-update` run; True
    when it staged TAG with the new entry counted."""
    retag(tag, "follow")
    rc, out = v.run(f"(rouge-update --to {REGISTRY}/rouge-test:follow 2>&1 | tail -6; exit ${{PIPESTATUS[0]}})", timeout=3600)
    staged_entries = entry_names(v, "/boot/loader/entries.staged")
    ev.append(f"follow -> {tag}; rouge-update: status {rc}; staged entries {staged_entries}\n{out}")
    return rc == 0 and any(n.endswith("+3.conf") for n in staged_entries)


def reboot_until_login(v, timeout=600):
    """Restart, and wait for a login on whatever version then runs; returns
    (True, how many times the firmware started the loader)."""
    mk = v.mark()
    v.send("\nsystemctl reboot\n")
    p, _ = v.wait([vmtest.LOGIN], timeout, since=mk)
    if p is None:
        return False, 0
    v.login(60)
    v.run(INSECURE)
    return True, v.text(mk).count("BdsDxe: starting")


def first_version(v, ev):
    """Update A to `two` through the tag the machine then follows, and let it
    become good: the version the trials start from. Returns its digest."""
    ok = follow_to(v, "two", ev) and reboot_until_login(v)[0]
    good, names = uncounted(v)
    if not (ok and good and image_digest(v) == layout_blobs("two")[0]):
        raise RuntimeError(f"the first update did not become good: {names}")
    return image_digest(v)


def went_back(v, a, since, timeout):
    """Wait, after a restart into a version that fails, until the version
    before runs and has gone back for good: the loader tries three times."""
    p, _ = v.wait([re.escape(GONE_BACK)], timeout, since=since)
    if p is None:
        return False
    p, _ = v.wait([vmtest.LOGIN], 60, since=since)
    v.login(60)
    ok, _ = wait_for(v, FALLBACK_ENDED, r"^inactive ran$", 120)
    _, result = v.run("systemctl show -P Result rouge-boot-fallback.service")
    v.run(INSECURE)
    return ok and "success" in result.split()


def counter_of_start(v):
    """The entry the loader counted for this start, with its counter as it was
    then (None: not counted)."""
    _, out = v.run("cat /sys/firmware/efi/efivars/LoaderBootCountPath-" + LOADER +
                   " 2>/dev/null | tail -c +5 | tr -d '\\000'; echo; echo VAR-END")
    path = out.split("VAR-END")[0].strip().split()
    return path[-1].split("\\")[-1] if path else None


def trial_end(v, a, x, ev, what):
    """True when the machine runs A, both entries are without a counter, and
    status says X is set aside because it did not start."""
    now, names, st = image_digest(v), entry_names(v), update_status(v)
    aside = st.get("set_aside") or {}
    ev.append(f"{what}: runs {now} (A is {a}), entries {names}, set aside {aside.get('digest')} "
              f"(how {aside.get('how')}, reason {aside.get('reason')}), next change {st.get('next_change')}")
    return now == a and not counted(names) and aside.get("digest") == x and aside.get("reason") == "did not start" \
        and st.get("next_change") is None


# Asks the login service for all it has and bootctl for its list, then counts
# the line systemd writes for a file in EFI/Linux that it cannot read, in this
# start's journal (T2113).
QUIET = ("busctl call org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.DBus.Properties GetAll s "
         "org.freedesktop.login1.Manager >/dev/null; echo ASKED=$?; bootctl list --json=short 2>/run/bootctl-said | "
         "python3 -c 'import json,sys; e=json.load(sys.stdin); print(\"SCREENS=%d DEFAULT=%s\" % "
         "(sum(x.get(\"id\")==\"rouge-cannot-start.efi\" for x in e), "
         "\",\".join(x[\"id\"] for x in e if x.get(\"isDefault\"))))'; "
         "echo NOISE=$({ journalctl -b -o cat --no-pager; cat /run/bootctl-said; } | grep -c 'cannot-start.efi.* is not a UKI')")


def quiet(v, when, ev):
    _, out = v.run(QUIET, timeout=300)
    ev.append(f"{when}: {' '.join(out.split())}")
    return bool(re.search(r"ASKED=0\s+SCREENS=1 DEFAULT=bootc_\S*\s+NOISE=0\b", out))


def t_trial_good():
    """G1: a good update leaves no counter and an ordinary start writes
    nothing; a power cut in the first start keeps the new version; cuts
    between the renames."""
    tid = "G1"
    ev, ok = [], True
    m = Machine(tid, overlay(tid))
    v = m.start()
    try:
        v.login(300)
        v.run(INSECURE)
        a = image_digest(v)
        x = layout_blobs("two")[0]
        # The screen of a computer that cannot start (T1540), as the first
        # start left it: its time and its bytes.
        screen = ("ls /boot >/dev/null; f=/boot/EFI/Linux/rouge-cannot-start.efi; "
                  "until [ -f $f ]; do sleep 1; done; stat -c %y $f; sha256sum <$f")
        _, kept = v.run(screen, timeout=200)
        # An older screen on the partition is replaced by the next start, once:
        # the end of this test finds the file as that start wrote it.
        v.run("echo old >>/boot/EFI/Linux/rouge-cannot-start.efi; sync /boot/EFI/Linux/rouge-cannot-start.efi",
              check=True)
        # A cut with the entry counted and nothing applied: A runs, and the
        # next run stages and counts again.
        ok &= follow_to(v, "two", ev)
        m.vm.power_cut()
        v, note = started(m)
        ok &= v is not None and image_digest(v) == a
        v.run(INSECURE)
        v.run("ls /boot >/dev/null; until cmp -s /usr/lib/rouge/stop/cannot-start.efi.signed "
              "/boot/EFI/Linux/rouge-cannot-start.efi; do sleep 1; done", timeout=200, check=True)
        _, kept = v.run(screen, timeout=200)
        ev.append(f"cut after staging: runs {image_digest(v)} (A is {a}); entries {entry_names(v)}")
        # A later version staged over one that is staged and counted: its entry
        # is the counted one.
        ok &= follow_to(v, "panic", ev)
        ok &= follow_to(v, "two", ev)
        ok &= len(counted(entry_names(v, "/boot/loader/entries.staged"))) == 1
        ok &= quiet(v, "after the updates", ev)
        # One cut in the new version's first start, at the kernel's first line.
        mk = v.mark()
        v.send("\nsystemctl reboot\n")
        p, _ = v.wait([r"Linux version \d"], 300, since=mk)
        m.vm.power_cut()
        v, note = started(m)
        ok &= p is not None and v is not None
        v.run(INSECURE)
        entry = counter_of_start(v)
        good, names = uncounted(v)
        ev.append(f"one cut in the first start: the start after it was counted as {entry}; runs {image_digest(v)} "
                  f"(new is {x}); entries {names}")
        ok &= good and image_digest(v) == x
        # An ordinary start after it writes nothing to the EFI partition.
        _, before = v.run(ESP_CMD)
        ok2, kernels = reboot_until_login(v)
        time.sleep(30)
        _, after = v.run(ESP_CMD)
        same = before.split("ESP-END")[0] == after.split("ESP-END")[0]
        ev.append(f"an ordinary start: {kernels} start; the EFI partition's files are "
                  f"{'unchanged' if same else 'CHANGED:' + before + after}; entries {entry_names(v)}")
        ok &= ok2 and same and kernels == 1
        _, out = v.run("NEWPASSWORD=g1-pass-t2113 rouge-accounts create g1 >/dev/null; "
                       "PASSWORD=g1-pass-t2113 rouge-accounts signin g1 >/dev/null; echo RC=$?", timeout=300)
        ok &= "RC=0" in out
        ok &= quiet(v, "after a start and a sign-in", ev)
        # --again counts too, and a cut right after the start was marked good
        # keeps the mark.
        for cmd in ("rouge-update back", "rouge-update --again"):
            if cmd.endswith("back"):
                rc, out = v.run(f"{cmd} 2>&1", timeout=900)
                ok &= rc == 0 and reboot_until_login(v)[0] and image_digest(v) == a
                ev.append(f"{cmd}: status {rc}; after the restart runs {image_digest(v)}, entries {entry_names(v)}")
                continue
            rc, out = v.run(f"{cmd} 2>&1", timeout=900)
            names = entry_names(v)
            ev.append(f"{cmd}: status {rc}: {out}; entries {names}")
            ok &= rc == 0 and bool(counted(names))
            ok &= reboot_until_login(v)[0]
            v.run("until ! ls /boot/loader/entries | grep -q '+'; do sleep 0.2; done", timeout=200)
            m.vm.power_cut()
            v, note = started(m)
            if v is None:
                raise RuntimeError(f"no start after the cut: {note}")
            names = entry_names(v)
            ev.append(f"a cut right after it was marked good: runs {image_digest(v)}; entries {names}")
            ok &= image_digest(v) == x and not counted(names)
        # Through every update, going back and --again above, the same file,
        # not written again.
        _, out = v.run(screen, timeout=200)
        ev.append(f"the screen's file after it all: {'as at the start' if out == kept else kept + ' -> ' + out}")
        ok &= out == kept
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, "A good update leaves no counter; cuts around it keep a version that starts",
           "The staged entry is counted (+3); a cut before the restart leaves A; one cut in the new version's first "
           "start keeps the new version; once good no entry has a counter, and the next ordinary start changes no file "
           "of the EFI partition (but systemd's random seed). An older file of the screen is replaced by one start. "
           "After updates, and after a start with a sign-in, the login service and bootctl are asked: the screen "
           "is listed once and is not the default, and no line says it is not a UKI", "pass" if ok else "fail", "\n".join(ev))


def t_trial_failed(tid="G4", where="B"):
    """G4, G5: a good version that stops in emergency mode at every start (a
    unit of this test's, on that version alone), in the running system (G4) or
    in the initramfs (G5), is counted by itself and left after three starts;
    it is set aside once the other one is good."""
    initrd = where == "D"
    before = "initrd-root-fs.target" if initrd else "local-fs.target"
    side = "" if initrd else "!"
    ev, ok = [], True
    m = Machine(tid, overlay(tid))
    v = m.start()
    try:
        v.login(300)
        v.run(INSECURE)
        a = image_digest(v)
        x = layout_blobs("two")[0]
        ok &= follow_to(v, "two", ev) and reboot_until_login(v)[0]
        good, names = uncounted(v)
        _, out = v.run("tr ' ' '\\n' </proc/cmdline | grep '^composefs.digest='")
        word = out.strip().splitlines()[-1]
        ev.append(f"two is good: {good}, entries {names}; {word[:40]}")
        ok &= good and image_digest(v) == x and word.startswith("composefs.digest=")
        v.poweroff()
        m.stop()

        def credential(name, text):
            data = base64.b64encode(text.encode()).decode()
            return ["-smbios", f"type=11,value=io.systemd.credential.binary:{name}={data}"]

        m.extra_args = (
            credential("systemd.extra-unit.rouge-test-fail.service",
                       f"[Unit]\nDefaultDependencies=no\nConditionKernelCommandLine={word}\n"
                       f"ConditionPathExists={side}/etc/initrd-release\nBefore={before}\nOnFailure=emergency.target\n"
                       "OnFailureJobMode=replace-irreversibly\n"
                       "[Service]\nType=oneshot\nExecStart=/usr/bin/false\n")
            + credential(f"systemd.unit-dropin.{before}~70-rouge-test",
                         "[Unit]\nWants=rouge-test-fail.service\n"))
        v = m.start()
        ok &= went_back(v, a, 0, 900)
        starts = v.text().count("BdsDxe: starting")
        wait_for(v, "systemctl show -P ActiveState rouge-boot-clear.service", r"^inactive$", 120)
        noted = v.run("journalctl -b -o cat --no-pager -u rouge-boot-clear.service")[1]
        ev.append(f"starts until A ran: {starts}; noted: {noted}")
        ok &= starts == 4 and f"RougeStartFailed = {where} " in noted
        ok &= initrd or "rouge-test-fail.service" in noted
        ok &= trial_end(v, a, x, ev, "after going back")
        # A good computer's start runs nothing of this and writes nothing.
        _, before = v.run(ESP_CMD)
        ok2, kernels = reboot_until_login(v)
        time.sleep(30)
        _, after = v.run(ESP_CMD)
        _, ran = v.run("systemctl show -P ConditionResult rouge-boot-clear.service; "
                       "ls /sys/firmware/efi/efivars/ | grep -c '^Rouge'")
        same = before.split("ESP-END")[0] == after.split("ESP-END")[0]
        ev.append(f"an ordinary start: {kernels} start; the clearing unit's condition and our variables: {ran}; the "
                  f"EFI partition's files are {'unchanged' if same else 'CHANGED:' + before + after}")
        ok &= ok2 and same and kernels == 1 and ran.split()[-2:] == ["no", "0"]
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, f"A good version that fails {'in the initramfs' if initrd else 'in emergency mode'} is counted and "
                "left; a good start writes nothing",
           "Three starts of the version end in emergency mode and restart by themselves; then A runs; what failed was "
           "written down and is noted and removed once A is good; X is set aside as not started; the next ordinary "
           "start runs nothing of this, leaves no variable of ours and changes no file of the EFI partition",
           "pass" if ok else "fail", "\n".join(ev))


def t_trial_no_screen():
    """G6: a good version whose sign-in screen never comes (made to fail by
    this test's drop-in, for one start) says after 25 s that it is still
    starting (T2452), and is counted and restarted after two minutes, with no
    text login; the next start shows the screen with no word, is good, and
    the counter and what was written down are gone. In a last start the first
    attempt fails and the second comes late: the word, then the screen, and
    nothing of the word on terminal 1."""
    tid = "G6"
    ev, ok = [], True
    m = Machine(tid, overlay(tid))

    def credential(name, text):
        data = base64.b64encode(text.encode()).decode()
        return ["-smbios", f"type=11,value=io.systemd.credential.binary:{name}={data}"]
    try:
        v = m.start()
        v.login(300)
        v.run(INSECURE)
        _, out = v.run("NEWPASSWORD=g6-pass-t1540 rouge-accounts create g6 >/dev/null; echo RC=$?", timeout=300)
        good, names = uncounted(v)
        ev.append(f"an account made ({out.strip()}); entries {names}")
        ok &= good and "RC=0" in out
        v.poweroff()
        m.stop()
        screen = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800"] \
            + credential("rouge.test.greeter", "1") + credential("rouge.test.cannot-start", "1")
        # -no-reboot: QEMU ends where the computer restarts, so that what the
        # loader finds next is what that start left.
        m.extra_args = screen + ["-no-reboot"] + credential(
            "systemd.unit-dropin.rouge-greeter.service~70-rouge-test",
            "[Service]\nExecStart=\nExecStart=/usr/bin/false\n")
        v = m.start()
        p, _ = v.wait([r"Linux version \d"], 300)
        began = time.time()
        v.login(300)
        v.send("\n(until [ -e /run/rouge-text-login ]; do sleep 1; done; echo TEXT-LOGIN''-SHOWN >/dev/console) &\n")
        word = "(until grep -q 'still starting' /dev/vcs1; do sleep 1; done; echo WORD''-SHOWN >/dev/console) &"
        v.send(f"\n{word}\n")
        # "said: nothing": look for a kernel line in the middle of the sentence first.
        q, _ = v.wait([r"could not finish starting"], 260)
        after = time.time() - began
        end = time.time() + 60
        while v.alive() and time.time() < end:
            time.sleep(0.5)
        restarted, text = not v.alive(), v.text()
        ev.append(f"without a screen: said {'so' if q else 'nothing'} {after:.0f} s after the kernel's first line; "
                  f"restarted: {restarted}; text login shown: {'TEXT-LOGIN-SHOWN' in text}")
        ok &= bool(p and q) and restarted and 118 <= after < 240 and "TEXT-LOGIN-SHOWN" not in text
        ev.append(f"the word of a slow start: {'shown' if 'WORD-SHOWN' in text else 'not shown'}")
        ok &= "WORD-SHOWN" in text
        m.stop()
        m.extra_args = screen
        v = m.start()
        v.login(300)
        v.run(INSECURE)
        entry = counter_of_start(v)
        wait_for(v, "systemctl show -P ActiveState rouge-boot-clear.service; ls /sys/firmware/efi/efivars/ | grep -c "
                    "'^RougeStart'", r"inactive\s+0$", 200)
        noted = v.run("journalctl -b -o cat --no-pager -u rouge-boot-clear.service")[1]
        _, state = v.run("systemctl is-active rouge-greeter.service; ls /sys/firmware/efi/efivars/ | grep -c '^RougeStart'")
        # A usual start: no word, past the 25 s too.
        _, usual = v.run("until [ $(cut -d. -f1 /proc/uptime) -ge 30 ]; do sleep 1; done; "
                         "ls /run/rouge-screen.word 2>/dev/null; grep -c 'still starting' /dev/vcs1")
        ev.append(f"a usual start's word mark and lines with the word: {usual.split()}")
        ok &= usual.split() == ["0"]
        good, names = uncounted(v)
        ev.append(f"the start after it was counted as {entry}; noted: {noted.strip()}; the greeter and our variables: "
                  f"{state.split()}; entries {names}")
        ok &= "+1-2" in entry and re.search(r"RougeStartFailed = C \S+ rouge-greeter\.service", noted) is not None
        ok &= state.split() == ["active", "0"] and good
        v.poweroff()
        m.stop()
        m.extra_args = screen + credential(
            "systemd.unit-dropin.rouge-greeter.service~70-rouge-test",
            "[Service]\nExecStartPre=\nExecStartPre=/bin/sh -c 'test -e /tmp/g6 && exec sleep 12; touch /tmp/g6; "
            "exec sleep 600'\n")
        v = m.start()
        v.login(300)
        v.send(f"\n{word}\n")
        q, _ = v.wait([r"WORD-SHOWN"], 120)
        _, late = v.run("until journalctl -b -o cat --no-pager | grep -q 'rouge-greeter.service is in front'; do "
                        "sleep 1; done; journalctl -b -o cat --no-pager | grep -o 'is in front.*'; "
                        "grep -c 'still starting' /dev/vcs1", timeout=200)
        ev.append(f"first attempt failed, second late: the word {'shown' if q else 'not shown'}; then: {late.split()}")
        ok &= bool(q) and late.split()[-1:] == ["0"]
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, "A slow start says so; one with no sign-in screen is counted and restarted; a good one clears it",
           "With the greeter made to fail: the restart comes not before 120 s and within 240 s, with no text login; a "
           "word is on terminal 1 meanwhile, none in a usual start, and none is left behind a screen that came late; the "
           "next start is counted as +1-2 (the failed one left +2-1), shows the greeter and is good; what was written "
           "down (C, the version, the greeter's unit) is noted and removed, and no entry keeps a counter",
           "pass" if ok else "fail", "\n".join(ev))


def t_trial_nothing():
    """G7: a start that fails where nothing can be written (the variables read
    only, the EFI partition not to be found; by this test's unit) turns the
    computer off, once, and does not restart it."""
    tid = "G7"
    ev, ok = [], True
    m = Machine(tid, overlay(tid))

    def credential(name, text):
        data = base64.b64encode(text.encode()).decode()
        return ["-smbios", f"type=11,value=io.systemd.credential.binary:{name}={data}"]
    try:
        # -no-reboot: QEMU ends at a restart too, told apart by what was said.
        m.extra_args = ["-no-reboot"] + credential(
            "systemd.extra-unit.rouge-test-fail.service",
            "[Unit]\nDefaultDependencies=no\nConditionPathExists=!/etc/initrd-release\nBefore=local-fs.target\n"
            "OnFailure=emergency.target\nOnFailureJobMode=replace-irreversibly\n"
            "[Service]\nType=oneshot\nExecStart=/usr/bin/mount -o remount,ro /sys/firmware/efi/efivars\n"
            "ExecStart=/usr/bin/mkdir -p /dev/disk/by-partuuid\n"
            "ExecStart=/usr/bin/mount -t tmpfs -o ro none /dev/disk/by-partuuid\n"
            "ExecStart=/usr/bin/false\n") + credential("systemd.unit-dropin.local-fs.target~70-rouge-test",
                                                       "[Unit]\nWants=rouge-test-fail.service\n")
        v = m.start()
        # "said: nothing": look for a kernel line in the middle of the sentence first.
        p, _ = v.wait([r"turns itself off in 5 minutes"], 400)
        said = time.time()
        while v.alive() and time.time() - said < 420:
            time.sleep(1)
        after, text = time.time() - said, v.text()
        kernels = len(re.findall(r"Linux version \d", text))
        ev.append(f"said it turns off: {bool(p)}; QEMU ended {after:.0f} s later: {not v.alive()}; kernels started: "
                  f"{kernels}")
        ok &= bool(p) and not v.alive() and 295 <= after and kernels == 1
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, "A failed start that cannot be counted turns the computer off and does not restart it",
           "With the variables read only and the EFI partition not to be found, the emergency path says it turns off "
           "in 5 minutes, and does, with no restart", "pass" if ok else "fail", "\n".join(ev))


def t_trial_default():
    """G9: a default that names a version which fails at every start. The loader
    starts it again after its three tries too, so the count of restarts ends it."""
    tid = "G9"
    ev, ok = [], True
    m = Machine(tid, overlay(tid))
    # As text, on the serial line: the screen of a computer that cannot start.
    screen = r"It tried several times and then stopped"
    try:
        v = m.start()
        v.login(300)
        v.run(INSECURE)
        good, names = uncounted(v)
        rc, out = v.run(f"bootctl set-default {names[0]}")
        ev.append(f"entries {names}; the default set to the first: status {rc} {out.strip()}")
        ok &= good and len(names) == 1 and rc == 0
        v.poweroff()
        m.stop()
        m.extra_args = ["-vga", "none"] + credential(
            "systemd.extra-unit.rouge-test-fail.service",
            b"[Unit]\nDefaultDependencies=no\nConditionPathExists=!/etc/initrd-release\nBefore=local-fs.target\n"
            b"OnFailure=emergency.target\nOnFailureJobMode=replace-irreversibly\n"
            b"[Service]\nType=oneshot\nExecStart=/usr/bin/false\n") + credential(
            "systemd.unit-dropin.local-fs.target~70-rouge-test", b"[Unit]\nWants=rouge-test-fail.service\n")
        v = m.start()

        def kernels():
            return len(re.findall(r"Linux version \d", v.text()))
        shown, end = None, time.time() + 900
        while shown is None and v.alive() and kernels() < 8 and time.time() < end:
            shown, _ = v.wait([screen], 10)
        at_screen = kernels()
        time.sleep(60 if shown else 0)
        failed = without_kernel(v.text()).count("could not finish starting")
        ev.append(f"the screen came: {bool(shown)}, after {at_screen} starts, {failed} of them said that they failed; a "
                  f"minute later {kernels()} starts, the machine runs: {v.alive()}")
        ok &= bool(shown) and at_screen == kernels() == failed == 6 and v.alive()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, "A default that names a version which always fails ends at the screen, not in restarts without end",
           "Three starts use the version's tries up; the loader starts it all the same, and after three more, counted "
           "in the variable, the screen of a computer that cannot start is there and stays",
           "pass" if ok else "fail", "\n".join(ev))


def t_trial_panic():
    """G2: a kernel that panics: back by itself after three starts; said why;
    not taken again; the next version is. Then the same again (--again) with
    a power cut while the computer goes back, twice."""
    tid = "G2"
    ev, ok = [], True
    m = Machine(tid, overlay(tid))
    v = m.start()
    try:
        v.login(300)
        v.run(INSECURE)
        a = first_version(v, ev)
        x = layout_blobs("panic")[0]
        ok &= follow_to(v, "panic", ev)
        mk = v.mark()
        t0 = time.time()
        # Not a restart a person waits for: three failing starts are in it.
        person_times.cut(v, "the version that starts panics")
        v.send("\nsystemctl reboot\n")
        ok &= went_back(v, a, mk, 600)
        tries = v.text(mk).count("Kernel panic - not syncing")
        ev.append(f"back after {time.time() - t0:.0f} s and {tries} panics")
        ok &= tries == 3 and trial_end(v, a, x, ev, "after going back")
        rc, out = v.run("rouge-update --auto 2>&1", timeout=600)
        ev.append(f"--auto: status {rc}: {out}")
        ok &= rc == 0 and "set aside" in out and not entry_names(v, "/boot/loader/entries.staged")
        _, out = v.run("rouge-update status")
        ev.append(out)
        ok &= "did not start" in out
        # The same version again, on purpose, and a cut while it goes back:
        # at its first word, and a moment later.
        for delay in (0.0, 0.8):
            rc, out = v.run("rouge-update --again 2>&1", timeout=900)
            names = entry_names(v)
            ev.append(f"--again: status {rc}: {out}; entries {names}")
            ok &= rc == 0 and bool(counted(names))
            mk = v.mark()
            person_times.cut(v, "the version that starts panics")
            v.send("\nsystemctl reboot\n")
            p, _ = v.wait([re.escape(GONE_BACK)], 600, since=mk)
            time.sleep(delay)
            m.vm.power_cut()
            v, note = started(m)
            if p is None or v is None:
                raise RuntimeError(f"no going back to cut, or no start after the cut: {note}")
            v.run(INSECURE)
            wait_for(v, FALLBACK_ENDED, r"^inactive ran$", 120)
            _, journal = v.run("journalctl -b -o cat -u rouge-boot-fallback.service; "
                               "systemctl show -P Result rouge-boot-fallback.service")
            # Where the cut fell, as evidence: it is not the test's to choose.
            fell = ("between the record and the rollback" if "the record was written before" in journal else
                    "before the record" if GONE_BACK in journal else "after the rollback")
            ev.append(f"cut {delay} s after the going back began: it fell {fell}")
            ok &= "success" in journal.split()
            ok &= trial_end(v, a, x, ev, f"cut {delay} s into going back")
        # A later version is taken (A's image, gone from the disk by now).
        ok &= follow_to(v, "a", ev)
        ok2, _ = reboot_until_login(v)
        good, names = uncounted(v)
        ev.append(f"the next version: runs {image_digest(v)} (a is {layout_blobs('a')[0]}); entries {names}")
        ok &= ok2 and good and image_digest(v) == layout_blobs("a")[0]
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, "A version whose kernel panics is left after three starts and not taken again by itself",
           "Three starts of the new version, then A runs; status says it is set aside and did not start; --auto does "
           "not take it; with --again and a cut while the computer goes back, A runs again with the record right and "
           "no counter; the next version is taken and becomes good", "pass" if ok else "fail", "\n".join(ev))


def t_trial_no_entry():
    """G8 (task T2433): the new version's entry is gone from the EFI partition,
    as a power cut in the middle of its rename can leave it. The version from
    before starts, bootc can still be asked, and the update comes again."""
    tid = "G8"
    ev, ok = [], False
    m = Machine(tid, overlay(tid))
    v = m.start()
    try:
        v.login(300)
        v.run(INSECURE)
        a = image_digest(v)
        x = first_version(v, ev)
        verity = booted_digest(v)
        v.run(f"rm $(grep -l {verity} /boot/loader/entries/*.conf) && sync", check=True)
        ev.append(f"the new version's entry taken away: left {entry_names(v)}")
        # The computer is off from here.
        m.vm.power_cut()
        v, note = started(m)
        if v is None:
            raise RuntimeError(f"no start without the entry: {note}")
        v.run(INSECURE)
        _, status = v.run("bootc status 2>&1 | head -40")
        back = image_digest(v)
        ev.append(f"it starts {back} (before the update {a}); entries {entry_names(v)}; bootc status:\n{status.strip()}")
        again = follow_to(v, "two", ev)
        again = again and reboot_until_login(v)[0]
        good, names = uncounted(v) if again else (False, [])
        ev.append(f"the update again: runs {image_digest(v)} (new is {x}); marked good: {good}; entries {names}")
        ok = back == a and again and good and image_digest(v) == x
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, "With the new version's start entry gone, the version before starts and the update comes again",
           "The previous version runs, bootc status answers and names it, and the next update stages, starts and is "
           "marked good", "pass" if ok else "fail", "\n".join(ev))


def t_trial_odd_entry():
    """G10 (task T2626): bootc cannot be asked while a start entry is one it
    cannot read. The updater moves aside what is not this system's, and our
    own empty entry where it is surely neither version's; a damaged one of
    ours stays and is named."""
    tid = "G10"
    ev, ok = [], False
    m = Machine(tid, overlay(tid))
    v = m.start()
    entries, aside = "/boot/loader/entries", "/boot/loader/entries.aside"
    foreign = {"other-valid.conf": "title Another system\\nversion 7\\nefi /EFI/other.efi\\n",
               "other-noversion.conf": "title Another system\\nefi /EFI/other.efi\\n", "other-empty.conf": ""}

    def put(files):
        v.run("ls /boot >/dev/null; " + "; ".join(f"printf '{t}' >{entries}/{n}" for n, t in files.items())
              + "; sync", check=True)

    def refused(what, names):
        rc = v.run("bootc status >/dev/null 2>&1")[0]
        rs, said = v.run("rouge-update status 2>&1", timeout=300)
        there = entry_names(v)
        ev.append(f"{what}: bootc status {rc}; rouge-update status {rs}, entries {there}:\n{said}")
        return rc != 0 and rs != 0 and all(n in said for n in names) and set(names) <= set(there)

    def moved(names):
        _, said = v.run("rouge-update status 2>&1", timeout=300)
        kept_aside = v.run(f"ls {aside}")[1].split()
        lines = [l for l in said.splitlines() if aside in l]
        ev.append(f"aside {kept_aside}; status says: {lines}")
        return (set(names) <= set(kept_aside) and not set(names) & set(entry_names(v))
                and len(lines) == 1 and all(n in lines[0] for n in names))

    try:
        v.login(300)
        v.run(INSECURE)
        a, verity = image_digest(v), booted_digest(v)
        put(foreign)
        ok = refused("a valid foreign entry, one without a version line, an empty one", list(foreign))
        x = first_version(v, ev)
        ok &= moved(list(foreign))

        own = {"bootc_rouge-0-9.conf": ""}
        put(own)
        put({"other-again.conf": foreign["other-valid.conf"]})
        ok &= refused("our own empty entry and a foreign one", [*own, "other-again.conf"])
        rc, said = v.run("rouge-update back 2>&1", timeout=900)
        ev.append(f"rouge-update back {rc}:\n{said}")
        ok &= rc == 0 and moved([*own, "other-again.conf"])
        ok &= reboot_until_login(v)[0] and uncounted(v)[0] and image_digest(v) == a

        kept = v.run(f"ls /boot >/dev/null; grep -L {verity} {entries}/bootc_*.conf")[1].strip().splitlines()[-1]
        v.run(f"sed -i '/^version /d' {kept} && sync", check=True)
        before = v.run(f"sha256sum {kept}")[1].strip()
        rc, said = v.run("rouge-update --again 2>&1", timeout=900)
        ev.append(f"our kept entry without its version line: rouge-update --again {rc}:\n{said}")
        ok &= rc != 0 and "is damaged" in said and before == v.run(f"sha256sum {kept}")[1].strip()
        v.run(f"echo 'version 1' >>{kept} && sync", check=True)
        rc, said = v.run("rouge-update --again 2>&1", timeout=900)
        ran = reboot_until_login(v)[0] and uncounted(v)[0]
        now = image_digest(v) if ran else None
        ev.append(f"the line added: rouge-update --again {rc}; after the restart runs {now} (first {a}, then {x}); "
                  f"entries {entry_names(v)}:\n{said}")
        ok &= rc == 0 and now == x
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, "A start entry that bootc cannot read does not stop updates or going back",
           "`status` names it and writes nothing; an update and `back` move aside what is not ours and our spare empty "
           "entry, delete none, and `status` then names them; our damaged entry stays as it is and is named; with its "
           "line added, the computer changes version again", "pass" if ok else "fail", "\n".join(ev))


def t_trial_never():
    """G3: a version that comes up and never gets good (multi-user.target is
    never reached; the deadline cut to 60 s in this image) is left after three
    starts; `back` works on it; with a person signed in it is not restarted."""
    tid = "G3"
    ev, ok = [], True
    m = Machine(tid, overlay(tid))
    v = m.start()
    try:
        v.login(300)
        v.run(INSECURE)
        a = image_digest(v)
        x = layout_blobs("stall")[0]
        _, out = v.run("systemctl show -P TimersMonotonic rouge-boot-deadline.timer")
        _, state = v.run("systemctl is-active rouge-boot-deadline.timer")
        ev.append(f"the deadline shipped: {out}; on a start that is not counted the timer is {state.strip()}")
        ok &= "OnBootUSec=5min" in out and "inactive" in state.split()
        ok &= follow_to(v, "stall", ev)
        mk = v.mark()
        t0 = time.time()
        person_times.cut(v, "the version that starts never gets good")
        v.send("\nsystemctl reboot\n")
        ok &= went_back(v, a, mk, 900)
        restarts = v.text(mk).count("the start is not good in time")
        ev.append(f"back after {time.time() - t0:.0f} s and {restarts} restarts at the deadline")
        ok &= restarts == 3 and trial_end(v, a, x, ev, "after going back")
        # On a later try: `back` while on trial.
        rc, out = v.run("rouge-update --again 2>&1", timeout=900)
        ok &= rc == 0 and reboot_until_login(v)[0]
        _, state = v.run("systemctl is-active rouge-boot-deadline.timer")
        rc, out = v.run("rouge-update back 2>&1", timeout=900)
        ok &= "active" in state.split() and rc == 0 and reboot_until_login(v)[0]
        now, names = image_digest(v), entry_names(v)
        ev.append(f"on a counted start the timer is {state.strip()}; rouge-update back there: status {rc}; after the "
                  f"restart runs {now} (A is {a}), entries {names}")
        ok &= now == a and not counted(names)
        rc, out = v.run("rouge-update --again 2>&1", timeout=900)
        ok &= rc == 0
        ok2, _ = reboot_until_login(v)
        boot = v.run("cat /proc/sys/kernel/random/boot_id")[1].strip().splitlines()[-1]
        _, si = v.run("NEWPASSWORD=g3-pass-t054 rouge-accounts create g3 >/dev/null; "
                      "PASSWORD=g3-pass-t054 rouge-accounts signin g3 >/dev/null; echo RC=$?", timeout=300)
        time.sleep(90)
        v.login(60)
        now = v.run("cat /proc/sys/kernel/random/boot_id")[1].strip().splitlines()[-1]
        good, names = uncounted(v)
        ev.append(f"--again, then a sign-in ({si.strip()}): 90 s later {'the same start' if now == boot else 'RESTARTED'}; "
                  f"runs {image_digest(v)}; entries {names}")
        ok &= ok2 and "RC=0" in si and now == boot and good and image_digest(v) == x
        v.poweroff()
    except Exception as e:  # noqa: BLE001
        ok = False
        ev.append(f"harness error: {e!r}")
    finally:
        m.stop()
    record(tid, "A version that never gets good is left at its deadline; a sign-in keeps it",
           "The deadline shipped is 5 minutes and runs on a counted start only; three starts each ending at the "
           "deadline, then A runs and status says the version did not start; `back` works on a trial; on a later try a "
           "person signs in: the start is good, and there is no restart",
           "pass" if ok else "fail", "\n".join(ev))


def credential(name, content):
    """The arguments that give a machine a system credential."""
    return ["-smbios", f"type=11,value=io.systemd.credential.binary:{name}={base64.b64encode(content).decode()}"]


def stick_guest(tid):
    """os/tests/stick-guest.py, as the credential that a TEST stick runs."""
    with open(os.path.join(HERE, "stick-guest.py"), "rb") as f, open(os.path.join(HERE, "windows_drive.py"), "rb") as w:
        script = f.read().replace(b"from windows_drive import windows_drive\n", w.read(), 1)
    return credential("rouge.test", script.replace(b'ID = "I9"', f'ID = "{tid}"'.encode(), 1))


def stick_voice(V):
    """I9's rows on sound and voice (task T2650): the stick on a computer with 1 GiB of memory, the least that is
    installed onto, with a sound card and an empty disk. os/tests/stick-voice-guest.py runs on it."""
    with open(os.path.join(HERE, "stick-voice-guest.py"), "rb") as f:
        guest = credential("rouge.test", f.read())
    disk = os.path.join(A.work, "is-v.raw")
    with open(disk, "wb") as f:
        f.truncate(24 << 30)
    m = Machine("I9-voice", overlay("I9-voice", A.stick), memory=1024, extra_args=[
        "-drive", f"file={disk},format=raw,if=none,id=v,discard=unmap", "-device", "nvme,serial=i9-v,drive=v",
        "-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-audiodev", "none,id=i9",
        "-device", "intel-hda,id=i9", "-device", "hda-duplex,bus=i9.0,audiodev=i9", *guest])
    try:
        stick_says(V, "I9", m, 5400)
    finally:
        m.stop()


def without_kernel(text):
    """What was written on the console, without the kernel's lines: it writes
    there too, and a line of its can stand in the middle of another's."""
    return re.sub(r"\[ *\d+\.\d{6}\] .*\n", "", text.replace("\r", ""))


def stick_lines(tid, text):
    """[(check, "ok" or "FAIL", what was seen)] of a stick's script. Two of its
    lines can stand in one: a line of the kernel's that began within ours went
    with the end of ours."""
    line = rf"{tid} ([a-z][a-z0-9 :']*?) (ok|FAIL): "
    return re.findall(rf"{line}(.*?)(?={re.sub(r'[(](?![?])', '(?:', line)}|$)", text, re.M)


def stick_says(V, tid, m, seconds, first=None):
    """Start the stick M, and note what its script says until it ends and
    switches the machine off -> what the script said."""
    v = m.start()
    if first:
        first(v)
    v.wait(f"{tid} end", seconds)
    text = without_kernel(v.text())
    for key, good, what in stick_lines(tid, text):
        V.note(tid, key, good == "ok", f"{key}: {what}")
    end = time.time() + 180
    while v.alive() and time.time() < end:
        time.sleep(2)
    V.note(tid, "switched off", f"{tid} end" in text and not v.alive(),
           f"the script ended and the stick switched off: {not v.alive()}" if f"{tid} end" in text
           else f"the script did not end: {text[-2000:]}")
    return text


def t_second():
    """I16 (task T1759): a stick with a second system in its store, for the
    computers with an Nvidia card. A.stick_second is the TEST image a's stick
    with the image two as that system (os/tools/make-stick)."""
    from integrity import Verdicts
    V = Verdicts({"I16": ["the second digest", "the smallest disk", "a damaged stick is refused", "the second system is planned",
                          "the stick is read before the erase", "installed",
                          "switched off", "starts", "the second system", "secure boot"]})
    target, small = os.path.join(A.work, "ig-second.raw"), os.path.join(A.work, "ig-small.raw")
    for path, size in ((target, 62), (small, 60)):
        with open(path, "wb") as f:
            f.truncate(size * 10 ** 9 // 4096 * 4096)
    try:
        m = Machine("I16", overlay("I16", A.stick_second),
                    extra_args=["-drive", f"file={target},format=raw,if=none,id=t,discard=unmap",
                                "-device", "nvme,serial=i16-t,drive=t",
                                "-drive", f"file={small},format=raw,if=none,id=s",
                                "-device", "nvme,serial=i16-s,drive=s"] + stick_guest("I16"))
        try:
            text = stick_says(V, "I16", m, 3300)
        finally:
            m.stop()
        want = re.search(r"I16 the second digest ok: ([0-9a-f]{128})", text)
        m = Machine("I16-installed", target)
        try:
            v = m.start()
            v.login(300)
            got, marker, follows = booted_digest(v), install_marker(v), followed(v)
            _, line = v.run("cat /proc/cmdline")
            _, sb = v.run("bootctl status 2>/dev/null | sed -n 's/^ *Secure Boot: //p'")
            V.note("I16", "starts", "rouge.installer" not in line, f"command line: {line.strip()[-300:]}")
            V.note("I16", "the second system", bool(want) and got == want.group(1) and marker == "two"
                   and follows == "ghcr.io/example/second:latest",
                   f"composefs {got} (on the stick's command line: {want and want.group(1)}); image {marker}; follows {follows}")
            V.note("I16", "secure boot", sb.strip().startswith("enabled"), f"Secure Boot: {sb.strip()}")
            v.poweroff()
        finally:
            m.stop()
    except Exception as e:  # noqa: BLE001
        V.note("I16", "harness", False, f"harness error: {e!r}")
    record("I16", "The second system of a stick",
           "A stick with a second system in its store, under Secure Boot, with no network, on a computer with a made-up "
           "Nvidia card, asking for a disk of 64 GB: one of 62 GB is offered and one of 60 GB is not; with the store's names of images hidden the computer is refused and nothing else is offered "
           "in its place; then the stick is read whole, and after that the second system is installed from the store, and its disk starts with Secure Boot on, has the "
           "composefs digest that the stick's signed command line gives, and follows its own name",
           "pass" if V.passed("I16") else "fail", "\n".join(V.ev["I16"]))
    os.unlink(target)
    os.unlink(small)


def held_by(path):
    """The sha256 of all that a sparse file holds, and where."""
    got, at = hashlib.sha256(), 0
    with open(path, "rb") as f:
        size = os.fstat(f.fileno()).st_size
        while at < size:
            try:
                at = os.lseek(f.fileno(), at, os.SEEK_DATA)
            except OSError as e:
                if e.errno != errno.ENXIO:
                    raise
                break  # no more of it
            end = os.lseek(f.fileno(), at, os.SEEK_HOLE)
            got.update(f"{at}-{end} ".encode())
            f.seek(at)
            while at < end:
                piece = f.read(min(end - at, 1 << 20))
                got.update(piece)
                at += len(piece)
    return got.hexdigest()


def damaged_stick(tid):
    """An overlay of A.stick_second with one bit flipped on the disk, below the
    file system: for I17 in a file of both systems that the stick itself does
    not use, for I18 in the second system's own boot image. As a USB stick that
    gives 30 MB/s."""
    with open(os.path.join(HERE, "..", "files", "update", "rouge-update"), "rb") as f:
        text = f.read().splitlines()[1]
    with open(A.stick_second, "rb") as f, mmap.mmap(f.fileno(), 0, prot=mmap.PROT_READ) as m:
        if tid == "I18":
            word = b"rouge.installer.nvidia="
            at = m.find(word) + len(word)
            text = b"composefs.digest=v1-sha512-12:" + m[at:at + 128]
        at = m.find(text)
        if at < 0 or m.find(text, at + 1) >= 0:
            raise RuntimeError(f"{text!r} is not once on the stick")
    path = overlay(tid, A.stick_second)
    sh("qemu-io", "-f", "qcow2", "-c", f"write -P {text[0] ^ 1} {at} 1", path)
    return path, {"drive_opts": ",if=none,id=stick,throttling.bps-read=30000000"}, \
        ["-device", "qemu-xhci", "-device", "usb-storage,drive=stick,removable=on"]


def t_damaged():
    """I17 and I18 (task T2016): the stick of I16 with one damaged byte."""
    from integrity import Verdicts
    V = Verdicts({"I17": ["a quick person gets a plan", "a start waits for the stick", "the damage is told before the erase",
                          "nothing more is offered", "switched off", "the disk holds what it held"],
                  "I18": ["told where that system is needed", "not told where it is not", "with little memory", "switched off"]})
    for tid, memory in (("I17", 6144), ("I18", 1024)):
        target = os.path.join(A.work, f"{tid}.raw")
        with open(target, "wb") as f:
            f.truncate(62 * 10 ** 9 // 4096 * 4096)
            for at in (0, 1 << 30, 40 << 30):
                f.seek(at)
                f.write(os.urandom(1 << 20))
        try:
            before = held_by(target)
            disk, opts, usb = damaged_stick(tid)
            m = Machine(tid, disk, memory=memory, **opts,
                        extra_args=[*usb, "-drive", f"file={target},format=raw,if=none,id=t,discard=unmap",
                                    "-device", f"nvme,serial={tid.lower()}-t,drive=t"] + stick_guest(tid))
            try:
                said = stick_says(V, tid, m, 3300)
            finally:
                m.stop()
            V.ev[tid] += re.findall(rf"^{tid}: .*", said, re.M)
            if tid == "I17":
                after = held_by(target)
                V.note(tid, "the disk holds what it held", after == before, f"sha256 of what the disk holds: {before}, then {after}")
        except Exception as e:  # noqa: BLE001
            V.note(tid, "harness", False, f"harness error: {e!r}")
        os.unlink(target)
    record("I17", "A damaged stick, and a person who is quick",
           "The stick of I16 as a USB stick that gives 30 MB/s, with one bit flipped in a file of the standard system: a "
           "Start made at once waits, with a percentage; the damage is told and the disk holds, bit for bit, what it held; "
           "then nothing more is offered",
           "pass" if V.passed("I17") else "fail", "\n".join(V.ev["I17"]))
    record("I18", "Damage in the second system alone",
           "The same with the bit in a file that only the second system has, and 1 GiB of memory: refused on a computer that "
           "gets this system, and offered on another, whose stick is then read whole",
           "pass" if V.passed("I18") else "fail", "\n".join(V.ev["I18"]))


def t_stick():
    """I9 (task T1561): the installer's stick. A.stick is the TEST image's
    disk with the stick's boot image in place of its own (os/tools/make-stick),
    A.stick_nolist the same of an image whose list of what may run is empty.
    The stick has no shell: os/tests/stick-guest.py runs on it from a system
    credential and says what it found."""
    from integrity import Verdicts
    V = Verdicts({"I9": ["the screen's program asks and is answered", "no user service manager",
                         "the screen shows the program's picture", "cannot come: it is said on the terminal",
                         "the program comes again and joins", "the compositor comes again and joins",
                         "cannot come: a running installation is said", "cannot come: how it ended is said",
                         "only what may run", "only its sockets listen", "no network", "computer",
                         "the target is offered", "the stick is not offered", "the md set stays unassembled",
                         "lvm on one disk and on two", "a btrfs over two disks", "stopped: failed",
                         "stopped: nothing left", "then read as a finished disk", "the bus starts nothing",
                         "the stick's own partition is read", "still only what may run",
                         "a restart to the firmware can be asked for",
                         "the same modes as the command's",
                         "root is refused", "another user is refused", "a changed disk is not installed",
                         "first run", "joins again", "one at a time", "reached the copy", "killed: failed",
                         "killed: nothing left", "killed: unfinished disk", "a new plan is taken", "installed",
                         "windows' protection is on: nothing starts", "windows' protection is paused: it is said",
                         "a windows disk that comes after the plan: nothing starts",
                         "no word of windows once its disk was erased",
                         "the plan says the swap", "the installed disk starts", "swap made, empty and off",
                         "switched off", "closed: a mount fails",
                         "closed: no list",
                         *(f"voice: {k}" for k in (
                             "the screen is up",
                             "before the ask nothing of sound runs", "the same user is refused every unit and verb",
                             "another user cannot reach the voice or the sound", "the first line starts it",
                             "a line is heard from a card", "outputs only at 60 percent",
                             "the volume tool reads the level from the screen's environment", "only what may run",
                             "the folders are root's and the sockets the screen's alone", "one limit holds all four together",
                             *(f"when the {p} program dies the voice ends and comes back" for p in ("wireplumber", "pulse", "pipewire")),
                             "when the compositor dies nothing of sound stays", "from nothing with cold caches",
                             "nothing is left once nobody speaks",
                             "installed with no voice on 1 gib", "installed while the voice speaks on 1 gib",
                             "switched off with the voice gone"))]})
    sets = ("m1", "m2", "l1", "l2", "l3", "b1", "b2")
    disks = {n: os.path.join(A.work, f"is-{n}.raw") for n in ("t", "c", *sets)}
    for n, path in disks.items():
        with open(path, "wb") as f:
            # The md members too are large enough to be offered: a smaller
            # disk says "too small" and nothing of what is on it.
            # t is sold as more than 128 GB, so that it gets swap: a sparse
            # file, which takes no room for it.
            size = 130 * 10 ** 9 if n == "t" else 24 << 30
            f.truncate(size)
            if n == "t":
                for off in (0, size - (1 << 20)):
                    f.seek(off)
                    f.write(os.urandom(1 << 20))
                # Somebody's old swap, where ours will be: 8 GiB before the
                # table's copy at the end.
                swap_at = ((size // 512 - 33) // 2048 * 2048 - (8 << 21)) * 512
                f.seek(swap_at + 4086)
                f.write(b"SWAPSPACE2")

    def drives(names):
        out = []
        for n in names:
            out += ["-drive", f"file={disks[n]},format=raw,if=none,id={n},discard=unmap",
                    "-device", f"nvme,serial=i9-{n},drive={n}"]
        return out

    digest = None
    try:
        # The md set the stick must leave alone, made by an ordinary start.
        m = Machine("I9-before", overlay("I9-before"), extra_args=drives(sets))
        try:
            v = m.start()
            v.login(300)
            digest = booted_digest(v)
            _, out = v.run("ok=1; for i in m1 m2; do d=/dev/disk/by-id/nvme-QEMU_NVMe_Ctrl_i9-$i; "
                           "printf 'label: gpt\\ntype=linux\\n' | sfdisk -q $d || ok=; udevadm settle; done; "
                           "p=$(ls /dev/disk/by-id/nvme-QEMU_NVMe_Ctrl_i9-m[12]-part1) && "
                           "mdadm --create /dev/md9 --run -q --level=1 --assume-clean --raid-devices=2 $p && mdadm --stop -q /dev/md9 "
                           "&& [ -n \"$ok\" ] "
                           "&& d=/dev/disk/by-id/nvme-QEMU_NVMe_Ctrl_i9- && "
                           "vgcreate -qq one ${d}l1 && lvcreate -qq -L 1G -n a one && vgcreate -qq two ${d}l2 ${d}l3 && "
                           "lvcreate -qq -L 1G -n b two && vgchange -qq -an one two && "
                           "mkfs.btrfs -q -f -d raid1 -m raid1 ${d}b1 ${d}b2 && sync && echo MA\"\"DE")
            if "MADE" not in out:
                raise RuntimeError(f"no md set: {out[-600:]}")
            v.poweroff()
        finally:
            m.stop()

        # A screen that can be looked at (T2512).
        screen = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800"]
        m = Machine("I9", overlay("I9", A.stick), extra_args=drives(("t", "c", *sets)) + screen + stick_guest("I9"))

        def look(v):
            v.wait("I9 screen ready", 600)
            ppm = os.path.abspath(os.path.join(A.work, "is-screen.ppm"))
            v.qmp("screendump", filename=ppm)
            with open(ppm, "rb") as f:
                data = f.read()
            os.unlink(ppm)
            head = re.match(rb"P6\n(\d+) (\d+)\n255\n", data)
            w, h, px = int(head[1]), int(head[2]), data[head.end():]
            # Nine places: the pointer may lie over one of them.
            at = [px[3 * (w * (h * j // 4) + w * i // 4):][:3].hex() for j in (1, 2, 3) for i in (1, 2, 3)]
            V.note("I9", "the screen shows the program's picture", at.count("ff00ff") >= 8, f"{w}x{h}: {at}")

        try:
            stick_says(V, "I9", m, 3300, look)
        finally:
            m.stop()
        stick_voice(V)

        # What it installed, started alone with Secure Boot on.
        m = Machine("I9-installed", disks["t"])
        try:
            v = m.start()
            v.login(300)
            _, line = v.run("cat /proc/cmdline")
            _, sb = v.run("bootctl status 2>/dev/null | sed -n 's/^ *Secure Boot: //p'")
            got = booted_digest(v)
            V.note("I9", "the installed disk starts", "composefs.digest=" in line and "rouge.installer" not in line
                   and sb.strip().startswith("enabled") and digest and got == digest,
                   f"Secure Boot: {sb.strip()}; composefs {got} (the stick's: {digest}); command line: {line.strip()[-300:]}")
            _, parts = v.run("lsblk -bnPo SIZE,PARTTYPE,PARTLABEL,FSTYPE; echo --; cat /proc/swaps")
            table, _, on = parts.partition("\n--")
            ours = [l for l in table.splitlines() if 'PARTLABEL="swap"' in l]
            used = [l.split()[0] for l in on.splitlines() if l.startswith("/dev/")]
            V.note("I9", "swap made, empty and off", len(ours) == 1 and f'SIZE="{8 << 30}"' in ours[0]
                   and "bc2fdf53-86f8-4c70-8013-660b36e36a98" in ours[0] and 'FSTYPE=""' in ours[0]
                   and all(u.startswith("/dev/zram") for u in used),
                   f"partition: {ours}; swap in use: {used}")
            v.poweroff()
        finally:
            m.stop()

        # The mode fails closed: it says so and switches off, with no shell and
        # no socket.
        fstab = b"/dev/disk/by-label/nothing /mnt ext4 x-systemd.device-timeout=5s 0 0\n"
        for tid, key, disk, extra in (("I9-mount", "closed: a mount fails", A.stick, credential("fstab.extra", fstab)),
                                      ("I9-nolist", "closed: no list", A.stick_nolist, [])):
            m = Machine(tid, overlay(tid, disk), extra_args=extra)
            try:
                v = m.start()
                end = time.time() + 600
                while v.alive() and time.time() < end:
                    time.sleep(2)
                text = v.text().replace("\r", "")
                said = "This stick cannot start. The computer is switched off." in text
                seen = [w for w in ("automatic login", "login:", "sh-5") if w in text]
                if re.search(r"Listening on [^\r\n]*[Ii]nstaller", text):
                    seen.append("the installer's socket")
                V.note("I9", key, said and not v.alive() and not seen,
                       f"said it: {said}; switched off: {not v.alive()}; seen on the console: {seen}; end: {text[-800:]}")
            finally:
                m.stop()
    except Exception as e:  # noqa: BLE001
        V.note("I9", "harness", False, f"harness error: {e!r}")
    record("I9", "The installer's stick",
           "The TEST image's disk with the stick's boot image, under Secure Boot, with no network: only what may run is "
           "active and listens; an md set stays unassembled and the stick is not offered; callers other than the screens' "
           "user are refused; a changed disk is not installed; a made-up drive that Windows encrypted, on another disk "
           "with its protection on, stops the service and the command with the target unchanged, the service too when that "
           "disk came after the plan, and a paused one is told to the end; a watcher joins again, a second start is Busy, a killed "
           "service leaves an unfinished disk that a new plan installs; that disk starts with Secure Boot on as an "
           "ordinary system; with a mount that fails, and with the list of what may run empty, the stick says it cannot "
           "start and switches off. On a computer with 1 GiB: nothing of sound runs until a line is asked of the "
           "voice's socket, which starts it; the line is in the recording of the output; the screens' user may start "
           "and stop no unit; with the screen killed nothing of sound stays; and it is installed while lines are said",
           "pass" if V.passed("I9") else "fail", "\n".join(V.ev["I9"]))


# --- the parts --------------------------------------------------------------
# The one table of the parts (task T2583, as accounts.py's). A part is one
# row and one job of updates.yml, in the table's order: its name, what the
# job starts its program with, the test IDs the verdict wants from it, and
# the job's runner and time limit. updates.yml asks this file for its matrix
# (`matrix`), each job's program and arguments (`script`, `args`) and the
# verdict's wanted list (`wanted`); `check` fails a part without a row and a
# row without a part (lint). What images a part needs is the workflow's.

class Part:
    def __init__(self, name, args, ids, script="updates.py", measured_args=(), measured_ids=(),
                 only_with_fail=False, runner="ubuntu-24.04", minutes=115):
        self.name, self.args, self.ids, self.script = name, tuple(args), tuple(ids), script
        # Added, before the others, when the run measures (M tests).
        self.measured_args, self.measured_ids = tuple(measured_args), tuple(measured_ids)
        # A job, and wanted, only when the run has its F tests (`fail`).
        self.only_with_fail = only_with_fail
        # Longest part measured: 38 min (IG). The limit is three times that, rounded.
        self.runner, self.minutes = runner, minutes


def numbered(prefix, first, last):
    return tuple(f"{prefix}{i}" for i in range(first, last + 1))


TABLE = [
    # Images that do not boot.
    Part("F", ("--fail", "hang"), ("F-hang",), only_with_fail=True),
    Part("FN", ("--fail", "noroot"), ("F-noroot",), only_with_fail=True),
    # S: A, B, C, then A's files under another manifest (the case found on
    # hardware); the same with A's own manifest; and A, B, then A's files
    # again while A is still the rollback (observed only).
    Part("MS", ("--sequence", "ABCA=ours,kernel-zstd,a2", "--sequence", "ABCA-same-manifest=ours,kernel,a",
                "--sequence", "ABA=ours,a2?,a?"),
         ("S-ABCA", "S-ABCA-same-manifest", "S-ABA"),
         measured_args=("--measure", "ours,kernel"), measured_ids=("M-ours", "M-kernel")),
    # R1 to R4: room for an update with dev signed in (task T262), in a job
    # of their own (T1491).
    Part("R", ("--room", "ours,kernel,kernel"), numbered("R", 1, 4)),
    # rouge-install (task T214): A run as the installer.
    Part("I", ("--install",), numbered("I", 1, 3)),
    # The computer's start-up keys, on firmware with none (task T2361).
    Part("IK", ("--enroll",), ("I10", "I20")),
    Part("IC", ("--install-cuts",), numbered("I", 4, 8)),
    Part("IG", ("--install-beside", "--stick-second", "out/stick.raw"), numbered("I", 15, 18)),
    Part("IW", ("--install-windows",), ("I19", "I21")),
    Part("IS", ("--stick", "out/stick.raw", "--stick-nolist", "out/nolist.raw"), ("I9",)),
    # Power cuts (task T270): 2 after a switch, 3 after a rollback, 3 inside
    # the finalize, 3 as rouge-update counts what it staged.
    Part("P", ("--cuts", "2,3,3,3"), ("P-b", "P-c", "P-a", "P-d")),
    # After going back (task T265): the tag the machine follows moves to ours
    # (the version that works), two (the one gone back from), then a (a later
    # one: A's image, gone from the disk by then); B7 then moves it to v20,
    # v10 (older) and v30 (later), and names v15 by hand with --to.
    Part("B", ("--back", "ours,two,a", "--order", "v20,v10,v30,v15"), numbered("B", 1, 7)),
    # A hardware variant's boot bundle (T261), a program of its own.
    Part("E", ("--cuts", "5"), ("E-bundle", "C-cuts"), script="esp-pieces.py"),
    # A version that may not be skipped (task T1489).
    Part("ST", ("--between", "between,newest,later"), numbered("ST", 1, 3)),
    # A version on trial, and signatures (task T1546), in a part with room
    # that every run has.
    Part("G", ("--trial", "good", "--signature", "two"), ("G1", "G8", "G10") + numbered("TS", 1, 5)),
    Part("GF", ("--trial", "failed"), numbered("G", 4, 7) + ("G9",)),
    Part("GP", ("--trial", "panic"), ("G2",)),
    Part("GN", ("--trial", "never"), ("G3",)),
    Part("K", ("--signers",), numbered("K", 1, 5)),
]
PARTS = {p.name: p for p in TABLE}
# The options that say where a run finds its things, not what it runs.
COMMON_OPTIONS = ("--help", "--disk", "--keys", "--layout", "--out", "--part", "--seed")
ASKS = ("check", "matrix", "script", "args", "wanted")


def run_parts(fail, asked=""):
    """The parts of a run. `asked` is the input `parts` of a run by hand, a
    JSON list; without it every part, the F parts only when `fail`."""
    if not asked:
        return [p for p in TABLE if fail or not p.only_with_fail]
    return [PARTS[name] for name in json.loads(asked)]


def matrix(fail, asked=""):
    return {"include": [{"part": p.name, "runner": p.runner, "minutes": p.minutes}
                        for p in run_parts(fail, asked)]}


def part_args(name, measure):
    p = PARTS[name]
    return (p.measured_args if measure else ()) + p.args


def wanted(fail, measure, asked=""):
    """The test IDs a run must have one result of each for, in the table's order."""
    picked = json.loads(asked) if asked else None
    return [i for p in TABLE
            if (picked is None or p.name in picked) and (fail or not p.only_with_fail)
            for i in (p.measured_ids if measure else ()) + p.ids]


def part_of(a):
    """The part of a run given no --part (a run by hand): the first row whose
    first option is set."""
    for p in TABLE:
        option = p.args[0]
        value = getattr(a, option[2:].replace("-", "_"), None)
        if p.script == "updates.py" and value and (option != "--trial" or value == p.args[1]):
            return p.name
    return "MS"


def table_faults():
    faults = [f"the part {n} has two rows" for n in sorted({p.name for p in TABLE if PARTS[p.name] is not p})]
    ids = [i for p in TABLE for i in p.ids + p.measured_ids]
    faults += [f"the test ID {i} is in two rows" for i in sorted({i for i in ids if ids.count(i) > 1})]
    actions = [a for a in parser()._actions if a.option_strings]
    options = {o for a in actions for o in a.option_strings if o.startswith("--")}
    used = set()
    for p in TABLE:
        if not p.ids:
            faults.append(f"the part {p.name} has no test IDs")
        given = [a for a in p.measured_args + p.args if a.startswith("--")]
        path = os.path.join(HERE, p.script)
        if not os.path.isfile(path):
            faults.append(f"the row {p.name} has no part: there is no {p.script}")
            continue
        if p.script == "updates.py":
            used.update(given)
            known = options
        else:
            with open(path, encoding="utf-8") as f:
                text = f.read()
            known = {o for o in given if f'"{o}"' in text}
        if not given:
            faults.append(f"the row {p.name} has no part: it starts {p.script} with no option")
        faults += [f"the row {p.name} has no part: {p.script} has no {o}" for o in given if o not in known]
    faults += [f"a part without a row: no row starts updates.py with {o}"
               for o in sorted(options - used - set(COMMON_OPTIONS))]
    for a in actions:
        if "--trial" in a.option_strings:
            tried = {p.args[1] for p in TABLE if p.script == "updates.py" and p.args[:1] == ("--trial",)}
            faults += [f"a part without a row: no row starts updates.py with --trial {c}"
                       for c in a.choices if c and c not in tried]
            faults += [f"the row with --trial {c} has no part" for c in sorted(tried - set(a.choices))]
    with open(os.path.join(ROOT, ".github", "workflows", "updates.yml"), encoding="utf-8") as f:
        named = set(re.findall(r'"\$PART" = (\w+)', f.read()))
    faults += [f"a part without a row: updates.yml names {n}" for n in sorted(named - set(PARTS))]
    return faults


def ask(argv):
    """The table's answers, for updates.yml and the lint."""
    ap = argparse.ArgumentParser()
    ap.add_argument("question", choices=ASKS)
    ap.add_argument("--fail", default="true", choices=["true", "false"])
    ap.add_argument("--measure", default="true", choices=["true", "false"])
    ap.add_argument("--part")
    ap.add_argument("--parts", default="", help="the input `parts` of a run by hand")
    a = ap.parse_args(argv)
    fail, measure = a.fail == "true", a.measure == "true"
    if a.question == "check":
        faults = table_faults()
        print("\n".join(faults) or f"{len(TABLE)} parts, each with its row")
        return 1 if faults else 0
    if a.question == "matrix":
        print(json.dumps(matrix(fail, a.parts), separators=(",", ":")))
    elif a.question == "script":
        print(PARTS[a.part].script)
    elif a.question == "args":
        print(" ".join(part_args(a.part, measure)))
    else:
        print(" ".join(wanted(fail, measure, a.parts)))
    return 0


def parser():
    ap = argparse.ArgumentParser()
    ap.add_argument("--disk", required=True)
    ap.add_argument("--keys", required=True)
    ap.add_argument("--layout", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--measure", default="")
    ap.add_argument("--fail", default="")
    ap.add_argument("--sequence", action="append", default=[], metavar="NAME=TAG[?],TAG[?]...")
    ap.add_argument("--install", action="store_true", help="I1 to I3: rouge-install (task T214)")
    ap.add_argument("--enroll", action="store_true", help="I10: rouge-enroll on firmware in setup mode (task T2361)")
    ap.add_argument("--install-cuts", action="store_true",
                    help="I4 to I8: rouge-install cut, on other systems' disks, without a chip, offline (task T1559). "
                         "Needs the tag follow (= the installer's image a) in the layout")
    ap.add_argument("--install-beside", action="store_true",
                    help="I15: rouge-install into given partitions, 4096-byte sectors (task T1876). Needs the tag follow "
                         "(= two) in the layout")
    ap.add_argument("--install-windows", action="store_true",
                    help="I19: rouge-install beside a stand-in for Windows, with a boot partition (task T1619). Needs the "
                         "tags two and follow (= two) in the layout")
    ap.add_argument("--stick-second", default="", metavar="DISK",
                    help="I16 to I18: the stick of --disk's image with a second system in its store (task T1759)")
    ap.add_argument("--stick", default="", metavar="DISK", help="I9: the installer's stick (task T1561): --disk's image with "
                                                              "the stick's boot image; needs --stick-nolist")
    ap.add_argument("--stick-nolist", default="", metavar="DISK", help="I9: the same of an image with an empty may-run list")
    ap.add_argument("--room", default="", metavar="TAG1,TAG2,TAG3", help="R1 to R3: room for an update (task T262)")
    ap.add_argument("--back", default="", metavar="WORKS,LEFT,LATER", help="B1 to B6: after going back (task T265); three tags of the layout")
    ap.add_argument("--order", default="", metavar="X,OLDER,NEWER,NAMED",
                    help="B7: versions in order (task T265, stage B), after B6 on its machine (needs --back); four tags "
                         "whose images carry versions, OLDER's older than X's, NEWER's later, NAMED's older than NEWER's "
                         "with files not on the disk then")
    ap.add_argument("--cuts", default="", metavar="A,B,C,D",
                    help="P: power cuts after switch, rollback, in the finalize and as rouge-update counts (A to D cuts; T270). "
                         "Needs the tag ours in the layout")
    ap.add_argument("--seed", type=int, default=None, help="for the cuts' moments (default: from the clock, printed)")
    ap.add_argument("--trial", default="", choices=["", "good", "failed", "panic", "never"],
                    help="G: a version on trial (task T054). good: G1; failed: G4 to G7 and G9 (tag two); panic: G2 (tags two, "
                         "panic); never: G3 (tag stall)")
    ap.add_argument("--between", default="", metavar="BETWEEN,NEWEST,LATER",
                    help="ST1 to ST3: a version that may not be skipped (task T1489), on a disk that follows the tag "
                         "`follow`; three tags of the layout")
    ap.add_argument("--signature", default="", metavar="GOOD",
                    help="TS1 to TS5: signatures (tasks T1546, T2576). GOOD: a tag signed with key one whose files differ from "
                         "what runs; needs the tags sig-*, gen2 and tiny-one of updates.yml")
    ap.add_argument("--signers", action="store_true",
                    help="K1 to K5: a withdrawn signing key (task T1937). Needs the tags a, two, three, panic, old and liar; "
                         "a is of generation 1, two, three and panic of generation 2 with the notice, old of 1")
    ap.add_argument("--part", help="the workflow's job, which names this run's person-times result (PT-<part>)")
    return ap


def main():
    global A
    if sys.argv[1:2] and sys.argv[1] in ASKS:
        sys.exit(ask(sys.argv[1:]))
    A = parser().parse_args()
    person_times.install(vmtest)
    os.makedirs(A.out, exist_ok=True)
    A.work = tempfile.mkdtemp(prefix="rouge-up-", dir="/var/tmp")
    person_times.disk(A.work)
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
        if A.enroll:
            t_enroll()
            t_enroll_install()
        if A.install_cuts:
            t_install_cut()
        if A.install_beside:
            t_install_beside()
        if A.install_windows:
            t_install_windows()
            both_systems.t_both_systems(sys.modules[__name__])
        if A.stick_second:
            t_second()
            t_damaged()
        if A.stick:
            t_stick()
        if A.cuts:
            na, nb, nc, nd = (int(x) for x in A.cuts.split(","))
            seed = A.seed if A.seed is not None else int(time.time())
            print(f"cuts: seed {seed}", flush=True)
            import random
            rnd = random.Random(seed)
            for name, fn in (("P-b", lambda: t_cut_b(nb, rnd)), ("P-c", lambda: t_cut_c(nc, rnd)),
                             ("P-a", lambda: t_cut_a(na, rnd)), ("P-d", lambda: t_cut_d(nd, rnd))):
                t0 = time.time()
                fn()
                RESULTS[-1]["seconds"] = round(time.time() - t0)
                RESULTS[-1]["evidence"] += f"\n(seed {seed}; {RESULTS[-1]['seconds'] / 60:.1f} min)"
                print(f"[{name}] {RESULTS[-1]['seconds'] / 60:.1f} min", flush=True)
        if A.room:
            t_room(*A.room.split(","))
        if A.trial == "good":
            t_trial_good()
            t_trial_no_entry()
            t_trial_odd_entry()
        if A.trial == "failed":
            t_trial_failed()
            t_trial_failed("G5", "D")
            t_trial_no_screen()
            t_trial_nothing()
            t_trial_default()
        if A.trial == "panic":
            t_trial_panic()
        if A.trial == "never":
            t_trial_never()
        if A.signature:
            t_signature(A.signature)
            t_raised()
        if A.between:
            t_between(*A.between.split(","))
        if A.signers:
            t_signers()
        if A.back:
            t_back(*A.back.split(","), order_tags=tuple(t for t in A.order.split(",") if t))
    finally:
        reg.terminate()
        shutil.rmtree(A.work, ignore_errors=True)
    passed, evidence = person_times.report(A.out)
    # One id a job (the workflow's parts), so that the merged report keeps each.
    part = A.part or part_of(A)
    record(f"PT-{part}", f"No start, restart or shut-down was slow or hung in part {part}", person_times.CRITERION,
           "pass" if passed else "fail", evidence)
    bad = [r for r in RESULTS if r["result"] != "pass"]
    print(f"{len(RESULTS)} results, {len(bad)} failed")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
