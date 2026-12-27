"""T1927's trial (never on main): the same window in Qt 6 Widgets."""
import sys

from PyQt6.QtCore import QT_VERSION_STR
from PyQt6.QtWidgets import QApplication, QLabel, QLineEdit, QMenu, QPushButton, QVBoxLayout, QWidget


def say(*a):
    print("did", *a, flush=True)


app = QApplication(sys.argv)
app.setDesktopFileName("org.rouge.Away.Qt")
n = [0]
others = []
win = QWidget()
win.setWindowTitle("away-app")
win.resize(500, 300)
box = QVBoxLayout(win)
label = QLabel("Count is 0")
count = QPushButton("Count")


def counted():
    n[0] += 1
    label.setText(f"Count is {n[0]}")
    say("count", n[0])


count.clicked.connect(counted)
field = QLineEdit()
field.setAccessibleName("Name field")
field.textChanged.connect(lambda t: say("text", t))
options = QPushButton("Options")
menu = QMenu(options)
for name in ("first", "second"):
    menu.addAction(f"Choose {name}").triggered.connect(lambda _=False, name=name: say("menu", name))
options.setMenu(menu)
another = QPushButton("Open another")


def opened():
    w = QWidget()
    w.setWindowTitle("away-second")
    w.resize(300, 200)
    second = QLineEdit()
    second.setAccessibleName("Second field")
    second.textChanged.connect(lambda t: say("second", t))
    QVBoxLayout(w).addWidget(second)
    second.setFocus()
    others.append(w)
    w.show()
    say("another")


another.clicked.connect(opened)
for w in (label, count, field, options, another):
    box.addWidget(w)
win.show()
print("ready", QT_VERSION_STR, flush=True)
sys.exit(app.exec())
