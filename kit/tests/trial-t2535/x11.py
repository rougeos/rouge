"""An X11 window that asks for no frame from the window manager, as Steam's does."""
import struct
from Xlib import X, display
d = display.Display()
s = d.screen()
w = s.root.create_window(100, 100, 700, 450, 0, s.root_depth, background_pixel=0x1b2838, event_mask=X.ExposureMask)
hints = d.intern_atom("_MOTIF_WM_HINTS")
w.change_property(hints, hints, 32, [2, 0, 0, 0, 0])
w.set_wm_name("X11, no frame asked")
w.set_wm_class("x11-none", "x11-none")
w.map()
d.flush()
while True:
    d.next_event()
