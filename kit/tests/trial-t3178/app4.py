"""T3178 trial: GTK 4 and libadwaita windows of one shape each. The window's title is the shape's name."""
import sys, gi
gi.require_version("Gtk", "4.0"); gi.require_version("Adw", "1")
from gi.repository import Adw, Gtk, GLib

SHAPE = sys.argv[1]
keep = []


def text(words):
    label = Gtk.Label(label=words, margin_top=24, margin_bottom=24, margin_start=24, margin_end=24, vexpand=True, hexpand=True, wrap=True)
    return label


def paged(title, content, bar=None):
    view = Adw.ToolbarView()
    view.add_top_bar(bar or Adw.HeaderBar())
    view.set_content(content)
    return view


def adw(app, title=SHAPE, **more):
    w = Adw.ApplicationWindow(application=app, title=title, **{"default_width": 560, "default_height": 360, **more})
    keep.append(w)
    return w


def on(app):
    if SHAPE in ("plain", "fullscreen", "two", "fixed", "adwdialog", "about", "gtkdialog"):
        w = adw(app, "plain" if SHAPE in ("adwdialog", "about", "gtkdialog") else SHAPE, **({"resizable": False} if SHAPE == "fixed" else {}))
        w.set_content(paged(SHAPE, text("A header bar and a page")))
        w.present()
        if SHAPE == "fullscreen":
            GLib.timeout_add(1500, lambda: w.fullscreen())
        if SHAPE == "two":
            o = adw(app, "two-front", default_width=420, default_height=240)
            o.set_content(paged("two-front", text("The front window")))
            o.present()
        if SHAPE == "adwdialog":
            d = Adw.Dialog(title="A dialog inside the window", content_width=360, content_height=200)
            d.set_child(paged("d", text("Close alone, drawn inside the window")))
            GLib.timeout_add(700, lambda: d.present(w))
        if SHAPE == "about":
            d = Adw.AboutDialog(application_name="Trial", version="1.0", developer_name="Trial")
            GLib.timeout_add(700, lambda: d.present(w))
        if SHAPE == "gtkdialog":
            def dialog():
                d = Gtk.Dialog(title="gtkdialog", transient_for=w, modal=True, use_header_bar=1, default_width=360, default_height=180)
                d.get_content_area().append(text("A dialog of its own: Close alone"))
                keep.append(d); d.present()
            GLib.timeout_add(700, dialog)
    elif SHAPE == "split":
        w = adw(app, default_width=720, default_height=400)
        rows = Gtk.ListBox(css_classes=["navigation-sidebar"])
        for n in ("Home", "Recent", "Starred", "Trash"):
            rows.append(Gtk.Label(label=n, xalign=0))
        s = Adw.NavigationSplitView()
        s.set_sidebar(Adw.NavigationPage(title="Sidebar", child=paged("s", rows)))
        s.set_content(Adw.NavigationPage(title="Content", child=paged("c", text("Content beside a sidebar"))))
        w.set_content(s); w.present()
    elif SHAPE == "tall":
        w = adw(app)
        bar = Adw.HeaderBar()
        two = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, margin_top=4, margin_bottom=4, spacing=4)
        two.append(Gtk.Label(label="A taller header bar"))
        two.append(Gtk.SearchEntry())
        bar.set_title_widget(two)
        w.set_content(paged("t", text("The bar holds two rows"), bar)); w.present()
    elif SHAPE == "nobuttons":
        w = adw(app)
        bar = Adw.HeaderBar(show_start_title_buttons=False, show_end_title_buttons=False)
        bar.pack_start(Gtk.Button(label="Cancel")); bar.pack_end(Gtk.Button(label="Done", css_classes=["suggested-action"]))
        w.set_content(paged("n", text("A bar that asks for no window buttons"), bar)); w.present()
    elif SHAPE == "nobar":
        w = adw(app)
        w.set_content(text("A libadwaita window with no header bar. This text starts at the very top. " * 8))
        w.get_content().set_valign(Gtk.Align.START); w.get_content().set_margin_top(0); w.get_content().set_vexpand(False)
        w.present()
    elif SHAPE in ("gtkbar", "undecorated", "ownframe"):
        w = Gtk.ApplicationWindow(application=app, title=SHAPE, default_width=560, default_height=360)
        keep.append(w)
        if SHAPE == "gtkbar":
            w.set_titlebar(Gtk.HeaderBar())
        if SHAPE == "undecorated":
            w.set_decorated(False)
        b = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
        b.append(Gtk.Button(label="A control at the top left", halign=Gtk.Align.START))
        b.append(text({"gtkbar": "Plain GTK 4 header bar", "undecorated": "No bar and no frame", "ownframe": "No bar of its own: our frame"}[SHAPE]))
        w.set_child(b); w.present()


app = (Adw.Application if SHAPE not in ("gtkbar", "undecorated", "ownframe") else Gtk.Application)(application_id="org.example.Trial", flags=0)
app.connect("activate", on)
app.run([])
