import sys, gi
gi.require_version("Gtk", "3.0")
from gi.repository import Gtk, Gdk
def on(app):
    w = Gtk.ApplicationWindow(application=app, title="pb"); w.set_default_size(600, 400); b = Gtk.Button(label="Paste"); c = Gtk.Clipboard.get(Gdk.SELECTION_CLIPBOARD)
    b.connect("clicked", lambda *_: (print("CLICKED", flush=True), print("GOT", c.wait_for_text(), flush=True))); w.add(b); w.show_all()
a = Gtk.Application(application_id="org.example.Pb3"); a.connect("activate", on); a.run([])
