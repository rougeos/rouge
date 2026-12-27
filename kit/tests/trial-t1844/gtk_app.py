# A plain GTK 3 window that scrolls, as the wx ones say where they are: ten times a second, in its own points.
import gi
gi.require_version("Gtk", "3.0")
from gi.repository import GLib, Gtk
w = Gtk.Window(title="gtk"); w.set_default_size(500, 420); s = Gtk.ScrolledWindow(); a = Gtk.DrawingArea(); a.set_size_request(400, 60000); s.add(a); w.add(s)
adj = s.get_vadjustment(); GLib.timeout_add(500, lambda: adj.set_value(20000)); GLib.timeout_add(100, lambda: print("at", adj.get_value(), flush=True) or True)
print("gtk", flush=True); w.show_all(); Gtk.main()
