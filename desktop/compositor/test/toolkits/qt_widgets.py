"""A Qt 6 Widgets window for the toolkit check (T479): a scroll area 40,000
points tall, started at 10,000, that prints its scroll position at every
change as `pos <monotonic seconds> <points>`."""
import sys
import time

from PyQt6.QtCore import QT_VERSION_STR, QTimer
from PyQt6.QtWidgets import QApplication, QScrollArea, QWidget

app = QApplication(sys.argv)
app.setDesktopFileName("org.rouge.ToolkitCheck.QtWidgets")
area = QScrollArea()
inner = QWidget()
inner.setFixedSize(560, 40000)
area.setWidget(inner)
area.setWindowTitle("toolkit-qt-widgets")
area.resize(600, 500)
bar = area.verticalScrollBar()
bar.valueChanged.connect(lambda v: print(f"pos {time.monotonic():.6f} {v}", flush=True))


def start():
    bar.setValue(10000)
    print(f"ready {QT_VERSION_STR}", flush=True)


QTimer.singleShot(500, start)
area.show()
sys.exit(app.exec())
