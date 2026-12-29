# In a sandbox: what Qt says it was told, and one file dialog, to see who is asked for it.
import glob, json, sys
sys.path[:0] = glob.glob("/app/lib/python3*/site-packages") + glob.glob("/app/lib64/python3*/site-packages")
from PyQt6.QtCore import QT_VERSION_STR, QTimer
from PyQt6.QtGui import QFontDatabase, QFontInfo, QIcon, QPalette
from PyQt6.QtWidgets import QApplication, QFileDialog, QStyle, QWidget
app = QApplication([])
window = QWidget(); window.resize(300, 200); window.show()
def say():
    palette, font, fixed = app.palette(), app.font(), QFontDatabase.systemFont(QFontDatabase.SystemFont.FixedFont)
    out = {"qt": QT_VERSION_STR, "style": app.style().objectName(), "font": [font.family(), font.pointSizeF(), QFontInfo(font).family()], "fixed": [fixed.family(), fixed.pointSizeF()],
           "scheme": app.styleHints().colorScheme().name, "icons": QIcon.themeName(), "buttons' order": app.style().styleHint(QStyle.StyleHint.SH_DialogButtonLayout)}
    for role in ("Window", "Base", "Text", "Button", "Highlight", "HighlightedText", "Accent", "Link", "Mid", "Dark"):
        out[role] = palette.color(getattr(QPalette.ColorRole, role)).name()
    dialog = QFileDialog(window); dialog.open()
    def end():
        out["dialogs drawn by itself"] = sum(1 for w in app.topLevelWidgets() if w.isVisible() and w is not window)
        print("TOLD " + json.dumps(out), flush=True)
        app.exit(0)
    QTimer.singleShot(2500, end)
QTimer.singleShot(1500, say)
app.exec()
