"""A Qt 6 receiver (PySide6), run inside a Flatpak runtime by run.py: says what is dropped on it. `eager`: it
reads as the drag comes over."""
import sys

from PySide6.QtWidgets import QApplication, QWidget

mode, kind = sys.argv[1], sys.argv[2]
MIME = {"files": "text/uri-list", "text": "text/plain", "picture": "image/png"}[kind]


class Window(QWidget):
    def __init__(self):
        super().__init__()
        self.setAcceptDrops(mode != "none")
        self.read = None
        self.resize(500, 450)

    def dragEnterEvent(self, event):
        if mode == "eager":
            self.read = len(event.mimeData().data(MIME))
        event.acceptProposedAction()

    def dropEvent(self, event):
        size = self.read if mode == "eager" else len(event.mimeData().data(MIME))
        event.acceptProposedAction()
        print(f"GOT {size}", flush=True)


app = QApplication([])
window = Window()
window.show()
print("READY", flush=True)
app.exec()
