"""T3178 trial: GTK 3 windows of one shape each."""
import sys, gi
gi.require_version("Gtk", "3.0")
from gi.repository import Gtk, GLib

SHAPE = sys.argv[1]
keep = []


def window(title, width=560, height=360, bar=True):
    w = Gtk.Window(title=title, default_width=width, default_height=height)
    if bar:
        h = Gtk.HeaderBar(title=title, show_close_button=True)
        w.set_titlebar(h)
    keep.append(w)
    w.connect("destroy", Gtk.main_quit)
    return w


w = window("ownframe3" if SHAPE == "ownframe3" else "plain3" if SHAPE == "gtkdialog3" else SHAPE, bar=SHAPE != "ownframe3")
w.add(Gtk.Label(label="GTK 3: " + SHAPE))
w.show_all()
if SHAPE == "fullscreen3":
    GLib.timeout_add(1500, lambda: w.fullscreen())
if SHAPE == "gtkdialog3":
    def dialog():
        d = Gtk.Dialog(title="gtkdialog3", transient_for=w, modal=True, use_header_bar=1, default_width=360, default_height=180)
        d.get_content_area().add(Gtk.Label(label="A GTK 3 dialog: Close alone", margin=24))
        keep.append(d); d.show_all()
    GLib.timeout_add(700, dialog)
Gtk.main()
