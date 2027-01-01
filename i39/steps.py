"""Moves of a person that the image 39 checks share."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F401,F403

APP = "com.rougeos.Files"


class Steps(Several):
    def wins(self):
        """Each Files window as a person sees it: folder (its title), size and place."""
        u = self.ui()
        return [{"title": w["title"], "size": [w["width"], w["height"]], "at": [w["x"], w["y"]], "focused": w["focused"], "id": w["id"]}
                for w in sorted((w for w in u["windows"] if w["app_id"] == APP), key=lambda w: w["id"])]

    def rows(self):
        return [(r["path"], r["key"][:8]) for r in self.ui()["rows"]]

    def resize(self, dw, dh):
        """Drags the front window's lower right corner, as a person would."""
        d = self.d
        w = next(w for w in self.wins() if w["focused"])
        x, y = w["at"][0] + w["size"][0] - 1, w["at"][1] + w["size"][1] - 1
        b = lambda down: [{"type": "btn", "data": {"down": down, "button": "left"}}]
        d.events([d.pointer(x, y)], 0.4)
        d.events([b(True)], 0.3)
        for i in range(1, 9):
            d.events([d.pointer(x + dw * i / 8, y + dh * i / 8)], 0.06)
        d.events([b(False)], 0.5)
        time.sleep(2)
        now = next(w for w in self.wins() if w["focused"])
        print("resized", w["size"], "->", now["size"], flush=True)
        return now["size"]

    def tile(self):
        self.until("the Downloads tile", lambda u: self.shell_node(TILE))
        self.d.click(*self.dock_point(self.shell_node(TILE)))
        self.until("the card", lambda u: self.shell_node(TILE + "-card-files"), 15)
        time.sleep(0.8)
        self.ui()

    def press_open_folder(self):
        x, y, w, h = self.shell_node(TILE + "-card-files")[3]
        top = self.u["usable"][1] + self.u["usable"][3] - 28
        self.d.click(x + w / 2, top + y + h / 2)

    def sidebar_to(self, name):
        self.sidebar(name)
        time.sleep(1)

    def said(self):
        """The words the desktop's own pieces show that are not the bar or the dock."""
        u = self.ui()
        return [n[2] for n in u["shell"] or [] if n[2] and any(k in str(n[2]) for k in ("cannot", "couldn", "folder", "Folder"))]

    def shell_named(self, test):
        u = self.ui()
        return next((n for n in u["shell"] or [] if test(n)), None)

    def press_shell(self, n):
        x, y, w, h = n[3]
        self.d.click(x + w / 2, y + h / 2)

    def bar(self):
        u = self.ui()
        return [n[2] for n in u["shell"] or [] if (n[0] or "").startswith("menu-bar-app-menu-")] , \
               [n[2] for n in u["shell"] or [] if (n[0] or "").startswith("menu-bar-") and n[2]][:12]

    def dump_shell(self, what):
        u = self.ui()
        print(f"---- shell {what}")
        for n in u["shell"] or []:
            if n[2] or n[0]:
                print("S", n[:3], n[3])
