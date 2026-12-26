# An ordinary window of GTK 3: drop-down lists and other controls with the room they ask for, and two lists given a fixed, lower height.
import gi
gi.require_version("Gtk", "3.0")
from gi.repository import Gdk, GLib, Gtk

w = Gtk.Window(title="combos"); w.set_default_size(420, 420)
b = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8, margin=12); w.add(b); controls = {}

def put(name, x):
    b.pack_start(x, False, False, 0); controls[name] = x

def combo(make=Gtk.ComboBoxText.new):
    c = make()
    for t in ("Start and End of Selection", "gypsy quay"): c.append_text(t)
    c.set_active(0); return c

put("plain", combo()); put("with an entry", combo(Gtk.ComboBoxText.new_with_entry)); put("off", combo()); controls["off"].set_sensitive(False)
put("a button", Gtk.Button(label="Button")); put("an entry", Gtk.Entry(text="Entry")); put("a file button", Gtk.FileChooserButton(title="a")); put("a spin button", Gtk.SpinButton.new_with_range(0, 9, 1))

class Low(Gtk.Fixed):
    """Places its lists as wxWidgets places a control: at a height of its own choice."""
    def do_size_allocate(self, a):
        Gtk.Fixed.do_size_allocate(self, a)
        for i, (h, c) in enumerate(lows.items()):
            r = Gdk.Rectangle(); r.x, r.y, r.width, r.height = a.x + i * 200, a.y, 190, h; c.size_allocate(r)

low, lows = Low(), {25: combo(), 27: combo()}
for h, c in lows.items(): low.put(c, 0, 0); controls[f"at {h}"] = c
put("low", low)

def tell():
    print("heights", {n: x.get_allocated_height() for n, x in controls.items()}, "asked", {n: x.get_preferred_height().natural_height for n, x in controls.items()}, flush=True)
GLib.timeout_add(1500, tell); w.show_all(); Gtk.main()
