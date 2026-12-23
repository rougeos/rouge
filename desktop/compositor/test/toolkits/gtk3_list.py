"""A GTK 3 window for the toolkit check (T479): a scrolled area 40,000 points
tall, started at 10,000, that prints its scroll position at every change as
`pos <monotonic seconds> <points>`. The GTK 4 window's twin (gtk_list.py)."""
import os
import sys
import time

import gi

gi.require_version("Gtk", "3.0")
from gi.repository import GLib, Gtk  # noqa: E402

win = Gtk.Window(title="toolkit-gtk3")
win.set_default_size(600, int(os.environ.get("TOOLKIT_HEIGHT", "500")))
scrolled = Gtk.ScrolledWindow()
area = Gtk.DrawingArea()
area.set_size_request(560, 40000)
scrolled.add(area)
win.add(scrolled)
adj = scrolled.get_vadjustment()
adj.connect("value-changed", lambda a: print(f"pos {time.monotonic():.6f} {a.get_value():.3f}", flush=True))
win.connect("destroy", Gtk.main_quit)


def start():
    adj.set_value(10000)
    print(f"ready {Gtk.get_major_version()}.{Gtk.get_minor_version()}.{Gtk.get_micro_version()}", flush=True)
    return False


GLib.timeout_add(500, start)
win.show_all()
sys.exit(Gtk.main())
