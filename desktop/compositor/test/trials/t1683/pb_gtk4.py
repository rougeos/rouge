import sys, gi
gi.require_version("Gtk", "4.0")
from gi.repository import Gtk, Gdk
def on(app):
    w = Gtk.ApplicationWindow(application=app, title="pb"); w.set_default_size(600, 400); b = Gtk.Button(label="Paste"); c = Gdk.Display.get_default().get_clipboard()
    def got(c, r):
        try: t = c.read_text_finish(r)
        except Exception as e: t = f"(error: {e})"
        print("GOT", t, flush=True)
    b.connect("clicked", lambda *_: (print("CLICKED", flush=True), c.read_text_async(None, got))); w.set_child(b); w.present()
a = Gtk.Application(application_id="org.example.Pb4"); a.connect("activate", on); a.run([])
