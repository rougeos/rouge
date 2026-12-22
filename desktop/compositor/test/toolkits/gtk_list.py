"""A GTK 4 window for the toolkit check (T479): a scrolled area 40,000 points
tall, started at 10,000, that prints its scroll position at every change as
`pos <monotonic seconds> <points>`."""
import sys
import time

import gi

gi.require_version("Gtk", "4.0")
from gi.repository import GLib, Gtk  # noqa: E402


def activate(app):
    win = Gtk.ApplicationWindow(application=app, title="toolkit-gtk4")
    win.set_default_size(600, 500)
    scrolled = Gtk.ScrolledWindow()
    area = Gtk.DrawingArea()
    area.set_content_width(560)
    area.set_content_height(40000)
    scrolled.set_child(area)
    win.set_child(scrolled)
    adj = scrolled.get_vadjustment()
    adj.connect("value-changed", lambda a: print(f"pos {time.monotonic():.6f} {a.get_value():.3f}", flush=True))

    def start():
        adj.set_value(10000)
        print(f"ready {Gtk.get_major_version()}.{Gtk.get_minor_version()}.{Gtk.get_micro_version()}", flush=True)
        return False

    GLib.timeout_add(500, start)
    win.present()


app = Gtk.Application(application_id="org.rouge.ToolkitCheck.Gtk")
app.connect("activate", activate)
sys.exit(app.run([]))
