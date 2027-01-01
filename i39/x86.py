"""x86_64 backend, on a hosted runner: `x86.py WORK OUT SCENARIO`."""
import json
import os
import runpy
import sys
import traceback
from pathlib import Path
from types import SimpleNamespace

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, "os/tests")
import integrity_lib as lib  # noqa: E402
from drive import Desk  # noqa: E402

tmp, out, scenario = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]
guest_dir = tmp / "guest"
lib.A = SimpleNamespace(work=str(guest_dir), out=str(guest_dir), disk=str(tmp / "test.raw"),
                        enrolled_vars=lib.vmtest.enrolled_vars(str(tmp / "keys"), str(tmp / "enrolled.fd")))
q = str(tmp / "qmp")
v = lib.vm(lib.overlay(scenario[:-3]), scenario[:-3], netdev_opts=",restrict=on", extra_args=[
    "-vga", "none", "-device", "virtio-vga,xres=1280,yres=800",
    "-device", "qemu-xhci", "-device", "usb-kbd", "-device", "usb-tablet",
    "-qmp", f"unix:{q},server=on,wait=off"])


def guest(cmd, timeout=240):
    rc, text = v.run(cmd, timeout=timeout)
    if rc:
        raise RuntimeError(f"guest rc={rc}: {text[-2000:]}")
    return text


code = 0
try:
    v.start()
    v.login(180)
    guest("mkdir -p /run/g7 && chmod 755 /run/g7")
    for name in ("software-guest.py", "repo.py", "flatpak-repo.sh"):
        lib.push_file(v, f"{HERE}/{name}", f"/run/g7/{name}")
    for src, dst in ((f"{HERE}/guest.py", "probe.py"), ("os/tests/first-question-guest.py", "g38.py"), ("os/tests/guest_lib.py", "guest_lib.py")):
        lib.push_file(v, src, f"/run/g7/{dst}")
    guest("chmod 644 /run/g7/*.py /run/g7/*.sh")
    D = Desk(guest, q, str(out))
    runpy.run_path(f"{HERE}/{scenario}", init_globals={"D": D, "OUT": str(out)}, run_name="scenario")
except Exception:  # noqa: BLE001
    traceback.print_exc()
    code = 1
finally:
    if v.alive():
        try:
            v.poweroff(60)
        finally:
            v.stop()
    else:
        v.stop()
    print("guest stopped:", not v.alive())
sys.exit(code)
