"""A GTK 4 window with one text entry (trial, T1796). Prints each key press it is given with the
modifiers it sees, and the entry's text at each change."""
import sys

import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Gdk", "4.0")
from gi.repository import Gdk, Gtk  # noqa: E402

NAME = sys.argv[1]


def held(state):
    names = (("Control", Gdk.ModifierType.CONTROL_MASK), ("Super", Gdk.ModifierType.SUPER_MASK),
             ("Shift", Gdk.ModifierType.SHIFT_MASK), ("Alt", Gdk.ModifierType.ALT_MASK))
    return "+".join(n for n, m in names if state & m) or "none"


def key(controller, keyval, code, state):
    print(f"key {Gdk.keyval_name(keyval)} held {held(state)}", flush=True)
    return False


def activate(app):
    win = Gtk.ApplicationWindow(application=app, title=NAME)
    win.set_default_size(400, 120)
    entry = Gtk.Entry()
    entry.connect("changed", lambda e: print(f"text {e.get_text()!r}", flush=True))
    keys = Gtk.EventControllerKey()
    keys.set_propagation_phase(Gtk.PropagationPhase.CAPTURE)
    keys.connect("key-pressed", key)
    win.add_controller(keys)
    win.set_child(entry)
    win.present()
    entry.grab_focus()
    print("ready", flush=True)


app = Gtk.Application(application_id=NAME)
app.connect("activate", activate)
sys.exit(app.run([]))
