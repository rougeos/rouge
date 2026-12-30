#!/usr/bin/env python3
"""The host's side of the Wine trial: the accounts test's machine and signed-in person, with this trial in
place of its part T32. drive.py wine|tools|default DISK_WITH_FILES PICTURES [accounts.py's arguments]; WINDOWS in the environment names the windows"""
import atexit
import importlib.util
import os
import shutil
import sys
import tempfile
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
TESTS = os.path.join(HERE, "..", "..", "..", "tests")
sys.path.insert(0, TESTS)
import accounts as acc  # noqa: E402

trial, files, pictures = sys.argv[1], sys.argv[2], os.path.abspath(sys.argv[3])


def part():
    qsock = os.path.join(tempfile.mkdtemp(prefix="t32-"), "qmp.sock")
    atexit.register(shutil.rmtree, os.path.dirname(qsock), True)
    b = acc.Box("T32")
    # The network of the machine: Flathub.
    b.netdev = ""
    b.extra_args = ["-drive", f"file={files},format=raw,if=none,id=real,readonly=on", "-device", "virtio-blk-pci,drive=real,serial=real",
                    "-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-qmp", f"unix:{qsock},server=on,wait=off"]
    b.boot()
    for name, dst in (("flatpak-guest.py", "fg.py"), ("translate-32-sandbox-guest.py", "t32.py"),
                      ("translate-32-guest.py", "g40.py")):
        b.push(os.path.join(TESTS, name), f"/run/ag/{dst}")
    b.push(os.path.join(HERE, "guest.py"), "/run/ag/guest.py")
    b.ag("setup", "u1")
    b.ag("prep", "u1", "in")

    def step(*args, timeout=900):
        start = time.time()
        print(f"\n===== {' '.join(args)}", flush=True)
        try:
            _, out = b.run(f"python3 -I -B /run/ag/guest.py u1 {' '.join(args)} 2>&1", timeout=timeout)
            print(out, flush=True)
        except Exception:  # noqa: BLE001 - the next step may still run
            traceback.print_exc()
        print(f"===== {' '.join(args)}: {time.time() - start:.0f} s", flush=True)

    def shot(name):
        acc.qmp(qsock, "screendump", {"filename": os.path.join(pictures, f"{name}.png"), "format": "png"})

    step("prepare")
    if trial == "default":
        step("install", "DEFAULT_REFS", timeout=1500)
        step("off")
        step("default")
        step("end")
        b.poweroff()
        return
    if trial == "tools":
        step("tools", timeout=2800)
        step("end")
        b.poweroff()
        return
    step("install", "REFS", timeout=1500)
    step("off")
    step("console", timeout=3200)
    step("setup7")
    for n, what in enumerate(os.environ.get("WINDOWS", "notepad winecfg npp 7zfm").split()):
        step("window", what)
        shot(f"{what}-{n}")
        time.sleep(30)
        shot(f"{what}-{n}-later")
        step("window-end", what)
    step("install", "DEFAULT_REFS", timeout=1500)
    step("default")
    step("end")
    b.poweroff()


acc.PARTS["T32"].run = part
sys.argv = [os.path.join(TESTS, "accounts.py"), *sys.argv[4:], "--parts", "T32"]
acc.main()
