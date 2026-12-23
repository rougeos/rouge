#!/usr/bin/env python3
"""Trial only (T653): an app's footprint on macOS with a large font registered beside our own, by the
way its file is read: `vec` (as main does), `one` (into one allocation), `mapped`."""
import ctypes, os, statistics, subprocess, sys, tempfile, time

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
BUNDLE = os.path.join(KIT, "packages", "components", "test", "app", "dist", "tableOpen.mjs")
OURS = os.path.join(KIT, "fonts", "files", "InterVariable.ttf")
FONTS = {"Arial Unicode": "/System/Library/Fonts/Supplemental/Arial Unicode.ttf", "Gothic Neo": "/System/Library/Fonts/AppleSDGothicNeo.ttc"}
libc = ctypes.CDLL(None)


def footprint(pid):
    """ri_phys_footprint and ri_lifetime_max_phys_footprint of rusage_info_v4, in MB."""
    buf = (ctypes.c_uint64 * 64)()
    if libc.proc_pid_rusage(pid, 4, ctypes.byref(buf)):
        raise RuntimeError("proc_pid_rusage failed")
    # ri_uuid takes the first two words; ri_phys_footprint is the eighth field after it.
    return buf[2 + 7] / 1e6


def one(way, fonts, look=False):
    with tempfile.TemporaryDirectory() as d:
        err = os.path.join(d, "err")
        env = dict(os.environ, KIT_TRIAL_FONT_WAY=way, KIT_FONT_INTERFACE=":".join(fonts), KIT_TRACE="1", RUNE_CPU_FIRST="off")
        p = subprocess.Popen(["node", CLI, "start", "--bundle", BUNDLE, "--size", "460x420"], cwd=KIT, env=env,
                             stdout=subprocess.DEVNULL, stderr=open(err, "w"))
        try:
            end = time.time() + 30
            while '"first-frame"' not in open(err).read():
                if p.poll() is not None or time.time() > end:
                    raise RuntimeError(open(err).read()[-1500:])
                time.sleep(0.05)
            time.sleep(4)
            mb = footprint(p.pid)
            if look:
                out = subprocess.run(["sudo", "-n", "vmmap", "-summary", str(p.pid)], capture_output=True, text=True).stdout
                for line in out.splitlines():
                    if line.startswith(("Physical footprint", "MALLOC_LARGE", "MALLOC_", "mapped file", "REGION", "VM_ALLOCATE")):
                        print("   ", way, line[:150], flush=True)
            return mb
        finally:
            p.kill()
            p.wait()


rows = {}
for turn in range(4):
    for way in ("vec", "one"):
        for name, path in {"none": None, **FONTS}.items():
            if path and not os.path.exists(path):
                continue
            rows.setdefault((way, name), []).append(one(way, [OURS] + ([path] if path else []), turn == 0 and name == "Arial Unicode"))
for (way, name), got in rows.items():
    size = os.path.getsize(FONTS[name]) / 1e6 if name in FONTS else 0
    more = statistics.median(got) - statistics.median(rows[(way, "none")])
    print(f"{way:7} {name:13} {[round(v, 1) for v in got]} MB; " + (f"{more:.1f} MB more for {size:.1f}: {more / size:.2f} times" if size else ""), flush=True)
