"""A virtual pointer that stays connected for the whole test (wlrctl makes a new device per
command, and GTK drops a click that arrives on a pointer it has just been told about).
Generate the bindings once: python3 -m pywayland.scanner -i wlr-virtual-pointer-unstable-v1.xml -o ~/day-spike/vgen (drive.sh does it)
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.environ.get("VPOINTER_GEN", os.path.expanduser("~/day-spike/vgen")))
from pywayland.client import Display  # noqa: E402
from vproto.wayland import WlSeat  # noqa: E402
from vproto.wlr_virtual_pointer_unstable_v1 import ZwlrVirtualPointerManagerV1  # noqa: E402

BTN_LEFT = 0x110


class VPointer:
    def __init__(self, width, height):
        self.w, self.h = width, height
        self.d = Display()
        self.d.connect()
        reg = self.d.get_registry()
        self.g = {}

        def glob(registry, name, iface, version):
            self.g[iface] = (name, version)
        reg.dispatcher["global"] = glob
        self.d.roundtrip()
        seat = reg.bind(self.g["wl_seat"][0], WlSeat, 1)
        mgr = reg.bind(self.g["zwlr_virtual_pointer_manager_v1"][0], ZwlrVirtualPointerManagerV1, 1)
        self.p = mgr.create_virtual_pointer(seat)
        self.d.roundtrip()
        time.sleep(0.3)  # let clients bind the new pointer capability

    def _t(self):
        return int(time.monotonic() * 1000) & 0xFFFFFFFF

    def move(self, x, y):
        self.p.motion_absolute(self._t(), int(x), int(y), self.w, self.h)
        self.p.frame()
        self.d.flush()
        time.sleep(0.05)

    def click(self, x, y):
        self.move(x, y)
        self.p.button(self._t(), BTN_LEFT, 1)
        self.p.frame()
        self.d.flush()
        time.sleep(0.03)
        self.p.button(self._t(), BTN_LEFT, 0)
        self.p.frame()
        self.d.flush()
        self.d.roundtrip()
        time.sleep(0.2)

    def scroll(self, x, y, dy, steps=1):
        self.move(x, y)
        for _ in range(steps):
            self.p.axis_source(0)  # wheel
            self.p.axis_discrete(self._t(), 0, dy * 15.0, 1 if dy > 0 else -1)
            self.p.frame()
            self.d.flush()
            time.sleep(0.02)
        self.d.roundtrip()
