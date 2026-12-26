"""One window of a toolkit for the first-frame trial (T620): stripes and lines of
text, all there when the window is asked for. A line on stdin opens a second one.

    first_frame_app.py gtk4|gtk3|qt-widgets|qt-quick
"""
import sys

KIT = sys.argv[1]
LINES = [f"Line {i}: the quick brown fox jumps over the lazy dog" for i in range(24)]
TITLE = "first-frame"


def gtk(version):
    import gi

    gi.require_version("Gtk", version)
    from gi.repository import GLib, Gtk

    def stripes(area, cr, *size):
        w, h = size[:2] if len(size) >= 2 else (area.get_allocated_width(), area.get_allocated_height())
        for y in range(0, h, 20):
            cr.set_source_rgb(*((0.2, 0.4, 0.7) if y // 20 % 2 else (0.9, 0.6, 0.2)))
            cr.rectangle(0, y, w, 20)
            cr.fill()

    def window(app):
        win = Gtk.ApplicationWindow(application=app, title=TITLE)
        win.set_default_size(600, 500)
        row = Gtk.Box(spacing=8)
        area = Gtk.DrawingArea(hexpand=True, vexpand=True)
        text = Gtk.Label(label="\n".join(LINES))
        if version == "4.0":
            area.set_draw_func(stripes)
            row.append(area)
            row.append(text)
            win.set_child(row)
            win.present()
        else:
            area.connect("draw", stripes)
            row.add(area)
            row.add(text)
            win.add(row)
            win.show_all()

    def line(*_):
        if not sys.stdin.readline():
            return False
        window(app)
        return True

    app = Gtk.Application(application_id="org.rouge.FirstFrame." + KIT.capitalize())
    app.connect("activate", window)
    GLib.io_add_watch(sys.stdin, GLib.IO_IN, line)
    sys.exit(app.run([]))


def qt_widgets():
    from PyQt6.QtCore import QSocketNotifier
    from PyQt6.QtGui import QColor, QPainter
    from PyQt6.QtWidgets import QApplication, QHBoxLayout, QLabel, QWidget

    class Stripes(QWidget):
        def paintEvent(self, _):
            p = QPainter(self)
            for y in range(0, self.height(), 20):
                p.fillRect(0, y, self.width(), 20, QColor("#3366b2" if y // 20 % 2 else "#e69933"))

    app, kept = QApplication(sys.argv), []

    def window():
        win = QWidget()
        win.setWindowTitle(TITLE)
        win.resize(600, 500)
        row = QHBoxLayout(win)
        row.addWidget(Stripes(), 1)
        row.addWidget(QLabel("\n".join(LINES)))
        win.show()
        kept.append(win)

    window()
    more = QSocketNotifier(0, QSocketNotifier.Type.Read)
    more.activated.connect(lambda *_: window() if sys.stdin.readline() else more.setEnabled(False))
    sys.exit(app.exec())


def qt_quick():
    from PyQt6.QtCore import QSocketNotifier, QUrl
    from PyQt6.QtGui import QGuiApplication
    from PyQt6.QtQml import QQmlApplicationEngine

    qml = b"""
import QtQuick
Window {
    width: 600; height: 500; visible: true; title: "first-frame"
    Row {
        anchors.fill: parent
        Column { Repeater { model: 25; Rectangle { width: 300; height: 20; color: index % 2 ? "#3366b2" : "#e69933" } } }
        Column { Repeater { model: 24; Text { text: "Line " + index + ": the quick brown fox jumps" } } }
    }
}
"""
    app = QGuiApplication(sys.argv)
    engine = QQmlApplicationEngine()

    def window():
        engine.loadData(qml, QUrl("first-frame.qml"))

    window()
    more = QSocketNotifier(0, QSocketNotifier.Type.Read)
    more.activated.connect(lambda *_: window() if sys.stdin.readline() else more.setEnabled(False))
    sys.exit(app.exec())


{"gtk4": lambda: gtk("4.0"), "gtk3": lambda: gtk("3.0"), "qt-widgets": qt_widgets, "qt-quick": qt_quick}[KIT]()
