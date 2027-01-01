import importlib, os, sys
from types import SimpleNamespace
from pathlib import Path
here = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [here, os.path.join(here, "..", "..", "os", "tests")]
import integrity_lib as lib
from box import SerialBox, Machine, say
import re


class Scrub:
    """The log of a hosted job is public: never a password."""

    def __init__(self, to):
        self.to = to

    def write(self, text):
        return self.to.write(re.sub(r"PASSWORD='[^']*'", "PASSWORD='***'", text))

    def flush(self):
        self.to.flush()


sys.stdout, sys.stderr = Scrub(sys.stdout), Scrub(sys.stderr)

tmp, out, what = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
guest = tmp / "guest"
lib.A = SimpleNamespace(work=str(guest), out=str(guest), disk=str(tmp / "test.raw"),
                        enrolled_vars=lib.vmtest.enrolled_vars(str(tmp / "keys"), str(tmp / "enrolled.fd")))
qsock = str(tmp / "qmp.sock")
v = lib.vm(lib.overlay("i39"), "i39", netdev_opts=",restrict=on",
           extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-device", "qemu-xhci",
                       "-device", "usb-kbd", "-device", "usb-tablet", "-qmp", f"unix:{qsock},server=on,wait=off"])
try:
    v.start()
    say("login after", round(v.login(300), 1))
    m = Machine(SerialBox(v, qsock), out)
    m.setup()
    m.size = "8G" if what == "software" else "2G"
    what = "software" if what == "software_small" else what
    m.create()
    m.signin()
    importlib.import_module(what).run(m)
    say("done")
finally:
    try:
        if v.alive():
            v.poweroff(90)
    finally:
        v.stop()
        say("machine stopped:", v.proc.poll() is not None)
