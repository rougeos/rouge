"""A text area that says its text at each change (a trial, never lands, T1796)."""
import json
import sys

import gi

ver = sys.argv[1]
gi.require_version("Gtk", ver + ".0")
from gi.repository import GLib, Gtk  # noqa: E402


def say(buf):
    print("text " + json.dumps(buf.get_text(buf.get_start_iter(), buf.get_end_iter(), True)), flush=True)


def activate(app):
    win = Gtk.ApplicationWindow(application=app, title="trial-field")
    win.set_default_size(600, 500)
    view = Gtk.TextView()
    view.get_buffer().connect("changed", say)
    if ver == "4":
        win.set_child(view)
        win.present()
    else:
        win.add(view)
        win.show_all()
    view.grab_focus()


app = Gtk.Application(application_id="org.rouge.Trial.Gtk" + ver)
app.connect("activate", activate)
sys.exit(app.run([]))
