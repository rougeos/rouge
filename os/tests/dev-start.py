#!/usr/bin/env python3
"""Start the arm64 installer disk of the TEST/dev image to a login and a clean
`bootc status` (D189, task T214): base.yml's dev workflow, job dev start
(aarch64). CI's other boot tests are all x86_64.

  os/tests/dev-start.py DISK.raw OUTDIR --accel kvm|tcg --follow NAME --digest-file FILE [--version V] [--timeout S]

What it checks, each a failure when not so:
  1. the disk starts under QEMU (UEFI, edk2's aarch64 firmware, no TPM, no
     Secure Boot) to the automatic root login on the serial console within
     --timeout seconds;
  2. `bootc status` succeeds;
  3. the booted image is the name the disk follows (--follow) and its digest
     is the one pushed (the first line of --digest-file);
  4. nothing is staged and there is no rollback (a fresh install);
  5. with --version, bootc's status shows that version for the booted image
     (its label, D194, task T325).
What it reports and does not judge: systemd's state of the system after
the login (`systemctl is-system-running`) with its failed units, and the
time each step took.
"""
import argparse
import json
import os
import shutil
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
import vmtest  # noqa: E402

CODE = "/usr/share/AAVMF/AAVMF_CODE.fd"
VARS = "/usr/share/AAVMF/AAVMF_VARS.fd"


def booted_facts(status):
    """(name, digest, staged, rollback) from `bootc status --format json`."""
    st = status.get("status") or {}
    booted = st.get("booted") or {}
    img = booted.get("image") or {}
    name = ((img.get("image") or {}).get("image"))
    return name, img.get("imageDigest"), st.get("staged"), st.get("rollback")


def judge(status, follow, digest, version=None):
    """The faults of a `bootc status` document, [] when clean."""
    name, d, staged, rollback = booted_facts(status)
    faults = []
    shown = (((status.get("status") or {}).get("booted") or {}).get("image") or {}).get("version")
    if version and shown != version:
        faults.append(f"the booted image's version is {shown!r}, not {version!r}")
    if name != follow:
        faults.append(f"the booted image follows {name!r}, not {follow!r}")
    if d != digest:
        faults.append(f"the booted image is {d!r}, not the one pushed, {digest!r}")
    if staged:
        faults.append("a deployment is staged")
    if rollback:
        faults.append("there is a rollback deployment on a fresh install")
    return faults


def parse(out):
    """The JSON document at the start of a command's output, whatever follows."""
    return json.JSONDecoder().raw_decode(out[out.index("{"):])[0]


def self_test():
    D = "sha256:" + "1" * 64
    good = {"status": {"booted": {"image": {"image": {"image": "ghcr.io/rougeos/rouge-dev:latest", "transport": "registry"},
                                            "imageDigest": D}}, "staged": None, "rollback": None}}
    fails = 0
    for name, doc, want in (
            ("a clean status", good, 0),
            ("another name", json.loads(json.dumps(good).replace("rouge-dev:latest", "rouge-lab:lab")), 1),
            ("another digest", json.loads(json.dumps(good).replace("1" * 64, "2" * 64)), 1),
            ("a staged deployment", dict(good, status=dict(good["status"], staged={"image": {}})), 1),
            ("a rollback", dict(good, status=dict(good["status"], rollback={"image": {}})), 1),
            ("nothing booted", {"status": {}}, 2)):
        got = len(judge(doc, "ghcr.io/rougeos/rouge-dev:latest", D))
        fails += got != want
        print(f"{'ok  ' if got == want else 'FAIL'} {name}: {got} faults (want {want})")
    V = "1.20261222.2787"
    versioned = json.loads(json.dumps(good))
    versioned["status"]["booted"]["image"]["version"] = V
    for name, doc, want in (("the version shown", versioned, 0), ("no version shown", good, 1),
                            ("another version shown", json.loads(json.dumps(versioned).replace(V, "0.1")), 1)):
        got = len(judge(doc, "ghcr.io/rougeos/rouge-dev:latest", D, V))
        fails += got != want
        print(f"{'ok  ' if got == want else 'FAIL'} {name}: {got} faults (want {want})")
    try:
        got = parse('{"a": {"b": 1}}$ ')
    except ValueError:
        got = None
    fails += got != {"a": {"b": 1}}
    print(f"{'ok  ' if got == {'a': {'b': 1}} else 'FAIL'} the shell's prompt after the JSON: {got}")
    print(f"{fails} failed")
    return 1 if fails else 0


def main():
    if sys.argv[1:2] == ["self-test"]:
        return self_test()
    ap = argparse.ArgumentParser()
    ap.add_argument("disk")
    ap.add_argument("out")
    ap.add_argument("--accel", default="kvm")
    ap.add_argument("--follow", required=True)
    ap.add_argument("--digest-file", required=True)
    ap.add_argument("--version", default="")
    ap.add_argument("--timeout", type=int, default=900)
    a = ap.parse_args()
    digest = open(a.digest_file).read().split()[0]
    vars_file = os.path.join(a.out, "efivars.fd")
    shutil.copyfile(VARS, vars_file)
    # Emulated, QEMU's pointer authentication is the slow part of "max";
    # its own cheaper algorithm runs the same code.
    cpu = "max,pauth-impdef=on" if a.accel == "tcg" else None
    t0 = time.time()
    vm = vmtest.VM(a.disk, os.path.join(a.out, "serial.log"), arch="aarch64", vars_file=vars_file, code=CODE,
                   accel=a.accel, cpu=cpu, memory=4096)
    faults = []
    try:
        vm.start()
        try:
            secs = vm.login(timeout=a.timeout)
        except vmtest.Timeout as e:
            print(f"FAIL start: {e} within {a.timeout} s (accel {a.accel})")
            return 1
        print(f"ok   start: automatic root login after {secs:.0f} s (accel {a.accel})")
        # bootc prints its JSON with no newline at the end, so the shell's
        # prompt follows it on the same line: read one JSON value only.
        rc, out = vm.run("bootc status --format json", timeout=300)
        if rc:
            print(f"FAIL bootc status: exit {rc}: {out[-500:]}")
            return 1
        try:
            status = parse(out)
        except ValueError:
            print(f"FAIL bootc status: not JSON: {out[:300]!r}")
            return 1
        name, d, _, _ = booted_facts(status)
        print(f"booted: {name} @ {d}, version "
              f"{(((status.get('status') or {}).get('booted') or {}).get('image') or {}).get('version')}")
        faults = judge(status, a.follow, digest, a.version)
        for f in faults:
            print(f"FAIL bootc status: {f}")
        if not faults:
            print("ok   bootc status: the image followed and pushed, nothing staged, no rollback"
                  + (f", version {a.version}" if a.version else ""))
        rc, state = vm.run("systemctl is-system-running --wait", timeout=300)
        _, failed = vm.run("systemctl --failed --no-legend --plain | cut -d' ' -f1")
        print(f"system state (reported, not judged): {state.strip()}; failed units: {' '.join(failed.split()) or 'none'}")
        print(f"seconds from QEMU's start to the end of the checks: {time.time() - t0:.0f}")
    finally:
        vm.stop()
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
