"""T1927's trial (never on main): the same window in GTK 3."""
import sys

import gi

gi.require_version("Gtk", "3.0")
from gi.repository import Gtk  # noqa: E402


def say(*a):
    print("did", *a, flush=True)


def activate(app):
    n = [0]
    win = Gtk.ApplicationWindow(application=app, title="away-app")
    win.set_default_size(500, 300)
    box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8)
    label = Gtk.Label(label="Count is 0")
    count = Gtk.Button(label="Count")

    def counted(_):
        n[0] += 1
        label.set_label(f"Count is {n[0]}")
        say("count", n[0])

    count.connect("clicked", counted)
    field = Gtk.Entry()
    field.get_accessible().set_name("Name field")
    field.connect("changed", lambda e: say("text", e.get_text()))
    menu = Gtk.Menu()
    for name in ("first", "second"):
        item = Gtk.MenuItem(label=f"Choose {name}")
        item.connect("activate", lambda _i, name=name: say("menu", name))
        menu.append(item)
    menu.show_all()
    options = Gtk.MenuButton(label="Options", popup=menu)
    another = Gtk.Button(label="Open another")

    def opened(_):
        w = Gtk.ApplicationWindow(application=app, title="away-second")
        w.set_default_size(300, 200)
        second = Gtk.Entry()
        second.get_accessible().set_name("Second field")
        second.connect("changed", lambda e: say("second", e.get_text()))
        w.add(second)
        w.show_all()
        w.present()
        say("another")

    another.connect("clicked", opened)
    for w in (label, count, field, options, another):
        box.pack_start(w, False, False, 0)
    win.add(box)
    win.show_all()
    print("ready", f"{Gtk.get_major_version()}.{Gtk.get_minor_version()}.{Gtk.get_micro_version()}", flush=True)


app = Gtk.Application(application_id="org.rouge.Away.Gtk3")
app.connect("activate", activate)
sys.exit(app.run([]))
