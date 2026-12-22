"""A Qt 6 Quick window for the toolkit check (T479): a Flickable 40,000 points
tall, started at 10,000, that prints its scroll position at every change as
`pos <monotonic seconds> <points>`."""
import sys
import time

from PyQt6.QtCore import QT_VERSION_STR, QObject, QUrl, pyqtSlot
from PyQt6.QtGui import QGuiApplication
from PyQt6.QtQml import QQmlApplicationEngine

QML = b"""
import QtQuick
Window {
    width: 600; height: 500; visible: true; title: "toolkit-qt-quick"
    Flickable {
        id: list
        anchors.fill: parent
        contentWidth: 600; contentHeight: 40000
        onContentYChanged: log.pos(contentY)
        Timer { interval: 500; running: true; onTriggered: { list.contentY = 10000; log.ready() } }
    }
}
"""


class Log(QObject):
    @pyqtSlot(float)
    def pos(self, y):
        print(f"pos {time.monotonic():.6f} {y:.3f}", flush=True)

    @pyqtSlot()
    def ready(self):
        print(f"ready {QT_VERSION_STR}", flush=True)


app = QGuiApplication(sys.argv)
app.setDesktopFileName("org.rouge.ToolkitCheck.QtQuick")
log = Log()
engine = QQmlApplicationEngine()
engine.rootContext().setContextProperty("log", log)
engine.loadData(QML, QUrl("toolkit.qml"))
if not engine.rootObjects():
    sys.exit(1)
sys.exit(app.exec())
