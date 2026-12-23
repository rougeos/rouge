"""A window whose one button opens a modal dialog of it, for dialogs.py (T664):
`dialog_app.py gtk4 | gtk3 | qt`. It prints `clicked` at each press of the
button and, with GTK 4, `handle <h>`: its window's handle (xdg-foreign), as its
own code gives it to the file portal. Escape closes the dialog."""
import sys

KIND = sys.argv[1]


def clicked(show):
    print("clicked", flush=True)
    show()


def gtk4():
    import gi
    gi.require_version("Gtk", "4.0")
    gi.require_version("GdkWayland", "4.0")
    from gi.repository import Gdk, GdkWayland, Gtk  # noqa: F401

    def activate(app):
        win = Gtk.ApplicationWindow(application=app, title="dialog-main")
        win.set_default_size(600, 500)
        button = Gtk.Button(label="Open")
        win.set_child(button)

        def show():
            d = Gtk.Window(transient_for=win, modal=True, title="dialog-modal")
            d.set_default_size(300, 150)
            d.set_child(Gtk.Entry())
            keys = Gtk.EventControllerKey(propagation_phase=Gtk.PropagationPhase.CAPTURE)
            keys.connect("key-pressed", lambda _c, key, *_: key == Gdk.KEY_Escape and (d.close(), True)[1])
            d.add_controller(keys)
            d.present()
        button.connect("clicked", lambda _: clicked(show))
        win.present()
        win.get_surface().export_handle(lambda _s, handle, *_: print("handle", handle, flush=True))

    app = Gtk.Application(application_id="org.rouge.ToolkitCheck.Dialog")
    app.connect("activate", activate)
    app.run([])


def gtk3():
    import gi
    gi.require_version("Gtk", "3.0")
    from gi.repository import Gtk
    win = Gtk.Window(title="dialog-main")
    win.set_default_size(600, 500)
    button = Gtk.Button(label="Open")
    win.add(button)

    def show():
        d = Gtk.Dialog(transient_for=win, modal=True, title="dialog-modal")
        d.set_default_size(300, 150)
        d.get_content_area().add(Gtk.Entry())
        d.connect("response", lambda *_: d.destroy())
        d.show_all()
    button.connect("clicked", lambda _: clicked(show))
    win.connect("destroy", Gtk.main_quit)
    win.show_all()
    Gtk.main()


def qt():
    from PyQt6.QtWidgets import QApplication, QDialog, QLineEdit, QMainWindow, QPushButton, QVBoxLayout
    app = QApplication(sys.argv)
    app.setDesktopFileName("org.rouge.ToolkitCheck.Dialog")
    win = QMainWindow()
    win.setWindowTitle("dialog-main")
    win.resize(600, 500)
    button = QPushButton("Open")
    button.setMinimumSize(600, 500)
    win.setCentralWidget(button)

    def show():
        d = QDialog(win)
        d.setWindowTitle("dialog-modal")
        d.resize(300, 150)
        QVBoxLayout(d).addWidget(QLineEdit())
        d.open()
    button.clicked.connect(lambda: clicked(show))
    win.show()
    app.exec()


{"gtk4": gtk4, "gtk3": gtk3, "qt": qt}[KIND]()
