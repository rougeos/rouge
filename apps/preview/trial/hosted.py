"""Boots the disk of hosted.sh and runs flow.py's steps on it."""
import sys
from pathlib import Path
from types import SimpleNamespace

sys.path[:0] = [str(Path(__file__).resolve().parent), "os/tests"]
import box
import flow
import integrity_lib as lib

tmp, out, steps = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
guest = tmp / "guest"
lib.A = SimpleNamespace(work=str(guest), out=str(guest), disk=str(tmp / "test.raw"),
                        enrolled_vars=lib.vmtest.enrolled_vars(str(tmp / "keys"), str(tmp / "enrolled.fd")))
qmp = str(tmp / "qmp")
v = lib.vm(lib.overlay("preview"), "preview", netdev_opts=",restrict=on", extra_args=[
    "-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-device", "qemu-xhci", "-device", "usb-kbd",
    "-device", "usb-tablet", "-qmp", f"unix:{qmp},server=on,wait=off"])
try:
    v.start()
    v.login(300)
    check = flow.Check(box.Hosted(v, qmp, lib), out)
    check.setup(str(tmp / "push"))
    flow.run(check, steps)
    v.poweroff(60)
finally:
    v.stop()
