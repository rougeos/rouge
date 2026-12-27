"""T1927's trial (never on main): a GTK 4 window with a button, a field, a menu and a button that opens another window."""
import sys

import gi

gi.require_version("Gtk", "4.0")
from gi.repository import Gio, Gtk  # noqa: E402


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
    field.update_property([Gtk.AccessibleProperty.LABEL], ["Name field"])
    field.connect("changed", lambda e: say("text", e.get_text()))
    menu = Gio.Menu()
    menu.append("Choose first", "win.first")
    menu.append("Choose second", "win.second")
    for name in ("first", "second"):
        action = Gio.SimpleAction.new(name, None)
        action.connect("activate", lambda _a, _p, name=name: say("menu", name))
        win.add_action(action)
    options = Gtk.MenuButton(label="Options", menu_model=menu)
    another = Gtk.Button(label="Open another")

    def opened(_):
        w = Gtk.ApplicationWindow(application=app, title="away-second")
        w.set_default_size(300, 200)
        second = Gtk.Entry()
        second.update_property([Gtk.AccessibleProperty.LABEL], ["Second field"])
        second.connect("changed", lambda e: say("second", e.get_text()))
        w.set_child(second)
        w.present()
        say("another")

    another.connect("clicked", opened)
    for w in (label, count, field, options, another):
        box.append(w)
    win.set_child(box)
    win.present()
    print("ready", f"{Gtk.get_major_version()}.{Gtk.get_minor_version()}.{Gtk.get_micro_version()}", flush=True)


app = Gtk.Application(application_id="org.rouge.Away.Gtk")
app.connect("activate", activate)
sys.exit(app.run([]))
