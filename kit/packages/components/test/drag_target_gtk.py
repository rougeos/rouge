"""A GTK 4 window that takes files and text dragged onto it, and prints what it got
(test/drag_out.py; T1627)."""
import sys

import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Gdk", "4.0")
from gi.repository import Gdk, GObject, Gtk  # noqa: E402


def dropped(_target, value, _x, _y):
    if isinstance(value, str):
        print(f"text {value}", flush=True)
    else:
        for file in value.get_files():
            print(f"file {file.get_path()}", flush=True)
    return True


def activate(app):
    window = Gtk.ApplicationWindow(application=app, title="drag-target-gtk4")
    window.set_default_size(900, 600)
    box = Gtk.Box()
    target = Gtk.DropTarget.new(GObject.TYPE_INVALID, Gdk.DragAction.COPY)
    target.set_gtypes([Gdk.FileList, str])
    target.connect("drop", dropped)
    box.add_controller(target)
    window.set_child(box)
    window.present()


app = Gtk.Application(application_id="org.rouge.DragTarget")
app.connect("activate", activate)
sys.exit(app.run([]))
