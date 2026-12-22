"""A Qt 6 Widgets window for the toolkit check (T479): a scroll area 40,000
points tall, started at 10,000, that prints its scroll position at every
change as `pos <monotonic seconds> <points>`.

TOOLKIT_WHEEL_LINES sets the application's lines a wheel step scrolls
(QApplication.setWheelScrollLines; Qt's default 3). TOOLKIT_QT_LIST=1 shows a
list of 2,000 rows (QListWidget, its default scroll mode) instead, its position
in points (the scroll bar's value times a row's height when it scrolls by row)."""
import os
import sys
import time

from PyQt6.QtCore import QT_VERSION_STR, QTimer
from PyQt6.QtWidgets import QAbstractItemView, QApplication, QListWidget, QScrollArea, QWidget

app = QApplication(sys.argv)
app.setDesktopFileName("org.rouge.ToolkitCheck.QtWidgets")
if os.environ.get("TOOLKIT_WHEEL_LINES"):
    app.setWheelScrollLines(int(os.environ["TOOLKIT_WHEEL_LINES"]))
unit = 1.0
if os.environ.get("TOOLKIT_QT_LIST") == "1":
    area = QListWidget()
    area.addItems([f"Row {i}" for i in range(2000)])
    bar = area.verticalScrollBar()
else:
    area = QScrollArea()
    inner = QWidget()
    inner.setFixedSize(560, 40000)
    area.setWidget(inner)
    bar = area.verticalScrollBar()
area.setWindowTitle("toolkit-qt-widgets")
area.resize(600, 500)
bar.valueChanged.connect(lambda v: print(f"pos {time.monotonic():.6f} {v * unit}", flush=True))


def start():
    global unit
    if isinstance(area, QListWidget):
        per_item = area.verticalScrollMode() == QAbstractItemView.ScrollMode.ScrollPerItem
        unit = float(area.sizeHintForRow(0)) if per_item else 1.0
        bar.setValue(bar.maximum() // 2)
        print(f"ready {QT_VERSION_STR} list per-item={per_item} row={area.sizeHintForRow(0)} lines={app.wheelScrollLines()}", flush=True)
        return
    bar.setValue(10000)
    print(f"ready {QT_VERSION_STR} lines={app.wheelScrollLines()}", flush=True)


QTimer.singleShot(500, start)
area.show()
sys.exit(app.exec())
