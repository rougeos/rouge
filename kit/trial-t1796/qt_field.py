"""A text area that says its text at each change (a trial, never lands, T1796)."""
import json
import sys

from PyQt6.QtWidgets import QApplication, QPlainTextEdit

app = QApplication([])
view = QPlainTextEdit()
view.setWindowTitle("trial-field")
view.resize(600, 500)
view.textChanged.connect(lambda: print("text " + json.dumps(view.toPlainText()), flush=True))
view.show()
view.setFocus()
sys.exit(app.exec())
