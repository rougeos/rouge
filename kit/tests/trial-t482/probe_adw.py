# In a sandbox: a small libadwaita app. `dark`: it forces dark, as a player of videos does. `own`: it has an accent of its own.
import json, sys
import gi
gi.require_version("Gtk", "4.0"); gi.require_version("Adw", "1")
from gi.repository import Adw, Gdk, Gio, GLib, Gtk
kind = sys.argv[1]
def start(app):
    if kind == "dark":
        app.get_style_manager().set_color_scheme(Adw.ColorScheme.FORCE_DARK)
    if kind == "own":
        css = Gtk.CssProvider(); css.load_from_string(":root { --accent-bg-color: #2ec27e; }")
        Gtk.StyleContext.add_provider_for_display(Gdk.Display.get_default(), css, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)
    window = Adw.ApplicationWindow(application=app, default_width=620, default_height=420)
    view, side = Adw.ToolbarView(), Adw.ToolbarView()
    side.add_top_bar(Adw.HeaderBar(title_widget=Adw.WindowTitle(title="Places"))); view.add_top_bar(Adw.HeaderBar(title_widget=Adw.WindowTitle(title="Page")))
    places = Gtk.ListBox(css_classes=["navigation-sidebar"])
    for name in ("Home", "Pictures", "Music"): places.append(Gtk.Label(label=name, xalign=0))
    side.set_content(places)
    box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12, margin_start=18, margin_end=18, margin_top=12)
    group = Adw.PreferencesGroup(title="A group")
    for name in ("One", "Two"): group.add(Adw.SwitchRow(title=name, active=name == "One"))
    box.append(group)
    row = Gtk.Box(spacing=8)
    for name, look in (("Suggested", ["suggested-action"]), ("Delete", ["destructive-action"]), ("Plain", [])): row.append(Gtk.Button(label=name, css_classes=look))
    box.append(row); box.append(Gtk.Entry(text="A field")); box.append(Gtk.Label(label="An accent in words", css_classes=["accent"], xalign=0))
    view.set_content(box)
    split = Adw.NavigationSplitView(sidebar=Adw.NavigationPage(child=side, title="Places"), content=Adw.NavigationPage(child=view, title="Page"))
    window.set_content(split); window.present()
app = Adw.Application(application_id="org.example.Colors", flags=Gio.ApplicationFlags.NON_UNIQUE)
app.connect("activate", start); app.run([])
