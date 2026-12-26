"""A Qt 6 window with one line edit (trial, T1796), printing as entry.py does."""
import sys

from PyQt6.QtCore import QEvent, QObject, Qt
from PyQt6.QtGui import QGuiApplication
from PyQt6.QtWidgets import QApplication, QLineEdit

NAME = sys.argv[1]
QGuiApplication.setDesktopFileName(NAME)
app = QApplication(sys.argv)


class Keys(QObject):
    def eventFilter(self, obj, event):
        if event.type() == QEvent.Type.KeyPress:
            m = event.modifiers()
            names = (("Control", Qt.KeyboardModifier.ControlModifier), ("Super", Qt.KeyboardModifier.MetaModifier),
                     ("Shift", Qt.KeyboardModifier.ShiftModifier), ("Alt", Qt.KeyboardModifier.AltModifier))
            print(f"key {event.key():#x} held {'+'.join(n for n, f in names if m & f) or 'none'}", flush=True)
        return False


edit = QLineEdit()
edit.setWindowTitle(NAME)
edit.resize(400, 120)
keys = Keys()
edit.installEventFilter(keys)
edit.textChanged.connect(lambda t: print(f"text {t!r}", flush=True))
edit.show()
print("ready", flush=True)
sys.exit(app.exec())
