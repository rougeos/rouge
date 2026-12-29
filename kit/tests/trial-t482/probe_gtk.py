# In a sandbox: what GTK says it was told. 4.0, 3.0, or adw (libadwaita).
import json, sys
import gi
kind = sys.argv[1]
gi.require_version("Gtk", "3.0" if kind == "3.0" else "4.0")
if kind == "adw":
    gi.require_version("Adw", "1")
    from gi.repository import Adw
from gi.repository import Gio, GLib, Gtk
def start(app):
    window = Gtk.ApplicationWindow(application=app)
    label = Gtk.Label(label="Save file")
    if kind == "3.0":
        window.add(label); window.show_all()
    else:
        window.set_child(label); window.present()
    def say():
        told = Gtk.Settings.get_default()
        out = {"version": f"{Gtk.get_major_version()}.{Gtk.get_minor_version()}.{Gtk.get_micro_version()}"}
        for key in ("gtk-font-name", "gtk-decoration-layout", "gtk-theme-name", "gtk-application-prefer-dark-theme", "gtk-interface-color-scheme", "gtk-icon-theme-name"):
            if told.find_property(key):
                value = told.get_property(key)
                out[key] = value if isinstance(value, (str, bool)) else int(value)
        asks = label.get_pango_context().get_font_description()
        out["a label's font"] = asks.to_string()
        if kind == "3.0":
            color = label.get_style_context().get_color(Gtk.StateFlags.NORMAL)
        else:
            color = label.get_color()
        out["a label's color"] = color.to_string()
        if kind == "adw":
            manager = app.get_style_manager()
            out |= {"libadwaita": f"{Adw.get_major_version()}.{Adw.get_minor_version()}", "dark": manager.get_dark(), "accent": manager.get_accent_color().value_nick, "accent drawn": manager.get_accent_color_rgba().to_string()}
        print("TOLD " + json.dumps(out), flush=True)
        app.quit()
    GLib.timeout_add(1500, say)
app = (Adw if kind == "adw" else Gtk).Application(application_id="org.example.Told", flags=Gio.ApplicationFlags.NON_UNIQUE)
app.connect("activate", start)
app.run([])
