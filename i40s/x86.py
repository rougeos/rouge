"""x86_64 backend, on a hosted runner: `x86.py WORK OUT SCENARIO`."""
import os
import runpy
import secrets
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
# The network is open: the environment's image and the editors are downloaded.
v = lib.vm(lib.overlay("t"), "t", memory=9216, extra_args=[
    "-vga", "none", "-device", "virtio-vga,xres=1280,yres=1000",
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
    v.login(240)
    guest("mkdir -p /run/g7 && chmod 755 /run/g7")
    for src, dst in ((f"{HERE}/guest.py", "probe.py"), ("os/tests/first-question-guest.py", "g38.py"), ("os/tests/guest_lib.py", "guest_lib.py"),
                     (f"{HERE}/repo.py", "repo.py"), (f"{HERE}/flatpak-repo.sh", "flatpak-repo.sh"), (f"{HERE}/software-guest.py", "software-guest.py"),
                     (f"{HERE}/pages.py", "pages.py"), (f"{HERE}/sleepcall.py", "sleepcall.py")):
        lib.push_file(v, src, f"/run/g7/{dst}")
    guest("chmod 644 /run/g7/*.py")
    # Made for this machine alone, never printed.
    password = "p" + secrets.token_hex(6)
    # Nothing this prints may hold it.
    class Hidden:
        def __init__(self, to):
            self.to = to

        def write(self, text):
            return self.to.write(text.replace(password, "<hidden>"))

        def flush(self):
            self.to.flush()

    sys.stdout, sys.stderr = Hidden(sys.stdout), Hidden(sys.stderr)
    try:
        guest(f"(umask 077; printf %s {password} > /run/g7/pw)")
    except Exception:  # noqa: BLE001
        raise RuntimeError("the guest did not take the password file") from None
    D = Desk(guest, q, str(out))
    D.size = (1280, 1000)
    D.password = password
    D.role = os.environ.get("I40_ROLE", "--admin")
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
sys.exit(code)
