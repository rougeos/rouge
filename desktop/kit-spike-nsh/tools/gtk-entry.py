#!/usr/bin/env python3
"""A plain GTK 4 entry, to tell the input harness's behaviour from NSH's: prints its text on change."""
import gi

gi.require_version("Gtk", "4.0")
from gi.repository import Gtk


def act(app):
    w = Gtk.ApplicationWindow(application=app, title="gtk-entry")
    e = Gtk.Entry()
    e.connect("changed", lambda e: print("text:", repr(e.get_text()), flush=True))
    w.set_child(e)
    w.present()


app = Gtk.Application(application_id="dev.example.gtkentry")
app.connect("activate", act)
app.run()
