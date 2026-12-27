# A GTK 3 window of drop-down lists: words, pictures, two lines, an app's own tight style, and lists held at a low height.
import json, sys
import gi
gi.require_version("Gtk", "3.0")
from gi.repository import Gdk, GdkPixbuf, GLib, Gtk, Pango

w = Gtk.Window(title="lists"); w.set_default_size(760, 900)
g = Gtk.Grid(row_spacing=8, column_spacing=12, margin=12, column_homogeneous=True); w.add(g); lists, buttons = {}, {}
two = "Speakers\n<small>Built-in Audio</small>"

def icon(size): return Gtk.IconTheme.get_default().load_icon("folder", size, Gtk.IconLookupFlags.FORCE_SIZE)

def a_list(text, size=0):
    model = Gtk.ListStore(GdkPixbuf.Pixbuf, str); c = Gtk.ComboBox(model=model)
    for t in (text, text.replace("Speakers", "Headphones"), text): model.append([icon(size) if size else None, t])
    if size: r = Gtk.CellRendererPixbuf(); c.pack_start(r, False); c.add_attribute(r, "pixbuf", 0)
    r = Gtk.CellRendererText(xpad=4 if size else 0); c.pack_start(r, True); c.add_attribute(r, "markup", 1); c.set_active(0); return c

def a_button(text, size=0):
    b = Gtk.Button(); x = Gtk.Box(spacing=4); b.add(x)
    if size: x.add(Gtk.Image.new_from_pixbuf(icon(size)))
    l = Gtk.Label(xalign=0); l.set_markup(text); x.add(l); return b

row = 0
def put(name, make, *a, style=None):
    global row
    lists[name], buttons[name] = make(*a), a_button(*(a or ("beside it",)))
    for i, x in enumerate((lists[name], buttons[name])):
        x.set_valign(Gtk.Align.CENTER); g.attach(x, i, row, 1, 1)
        if style: x.get_style_context().add_class(style)
    row += 1

put("words", a_list, "Speakers gypsy")
for s in (16, 24, 32): put(f"picture {s}", a_list, "Speakers gypsy", s)
put("two lines", a_list, two); put("two lines, picture 32", a_list, two, 32)
put("folder button", lambda: Gtk.FileChooserButton(title="a", action=Gtk.FileChooserAction.SELECT_FOLDER))
put("app button", lambda: Gtk.AppChooserButton(content_type="text/plain"))
# What an app with a tight look of its own says, in its own place in the order of styles.
p = Gtk.CssProvider(); p.load_from_data(b".tight button, button.tight { padding: 1px 4px; min-height: 0; } .bare button, button.bare { padding: 0 2px; min-height: 0; }")
Gtk.StyleContext.add_provider_for_screen(Gdk.Screen.get_default(), p, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)
for style in ("tight", "bare"):
    put(f"{style}, words", a_list, "Speakers gypsy", style=style); put(f"{style}, picture 24", a_list, "Speakers gypsy", 24, style=style); put(f"{style}, two lines", a_list, two, style=style)

class Low(Gtk.Fixed):
    def do_size_allocate(self, a):
        Gtk.Fixed.do_size_allocate(self, a)
        for i, c in enumerate(self.get_children()):
            r = Gdk.Rectangle(); r.x, r.y, r.width, r.height = a.x + i * 245, a.y, 235, 25; c.size_allocate(r)
low = Low(); low.set_size_request(-1, 30); g.attach(low, 0, row, 2, 1)
for name, c in (("held, words", a_list("Speakers gypsy")), ("held, picture 16", a_list("Speakers gypsy", 16)), ("held, picture 24", a_list("Speakers gypsy", 24))): low.put(c, 0, 0); lists[name] = c

def tell():
    a = g.get_allocation(); told = {}
    for n, c in lists.items():
        r = c.get_allocation(); m = c.get_popup_accessible() if isinstance(c, Gtk.ComboBox) else None; m = m.get_widget() if m and hasattr(m, "get_widget") else None
        told[n] = dict(at=[r.x + r.width // 2, r.y + r.height // 2], high=r.height, button=buttons[n].get_allocated_height() if n in buttons else None,
                       opened=[i.get_preferred_height().natural_height for i in m.get_children()] if m else None)
    print("cases " + json.dumps({"grid": [a.x, a.y, a.width, a.height], "margin": 12, "lists": told}), flush=True)
GLib.timeout_add(1500, tell); w.show_all(); Gtk.main()
