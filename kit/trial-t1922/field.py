"""A trial, never lands (T1922). A window with one text field; what is in it goes to a file at each change.
field.py gtk3|gtk4|qt6 FILE"""
import sys
kind, out = sys.argv[1:]


def put(text):
    with open(out + ".new", "w") as f:
        f.write(text)
    import os
    os.replace(out + ".new", out)


if kind == "qt6":
    from PyQt6.QtWidgets import QApplication, QPlainTextEdit
    app = QApplication([])
    field = QPlainTextEdit()
    field.textChanged.connect(lambda: put(field.toPlainText()))
    field.resize(600, 300)
    field.show()
    field.setFocus()
    put("")
    app.exec()
else:
    import gi
    gi.require_version("Gtk", "4.0" if kind == "gtk4" else "3.0")
    from gi.repository import Gtk, GLib
    if kind == "gtk3":
        Gtk.init([])
    else:
        Gtk.init()
    window, field = Gtk.Window(), Gtk.TextView()
    buffer = field.get_buffer()
    buffer.connect("changed", lambda b: put(b.get_text(b.get_start_iter(), b.get_end_iter(), True)))
    window.set_default_size(600, 300)
    if kind == "gtk4":
        window.set_child(field)
        window.present()
    else:
        window.add(field)
        window.show_all()
    field.grab_focus()
    put("")
    GLib.MainLoop().run()
