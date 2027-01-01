"""Preview's installed check on image 37 (T103): the steps, the same on both machines."""
import json
import os
import re
import time

import drive

FOLDER = "/run/t103"
USER = "p103"
PREVIEW = "/app/lib/app"
FILES = "/usr/lib/rouge/apps/files/"


class Check:
    def __init__(self, box, out):
        self.box, self.out = box, out
        os.makedirs(out, exist_ok=True)
        self.log = open(os.path.join(out, "steps.log"), "a")

    def note(self, words):
        print(words, flush=True)
        self.log.write(words + "\n")
        self.log.flush()

    def guest(self, *words, timeout=900):
        quoted = " ".join("'" + w.replace("'", "'\\''") + "'" for w in words)
        rc, out = self.box.sh(f"python3 -I {FOLDER}/guest.py {quoted} 2>&1", timeout=timeout)
        return out.replace("\r", "").strip()

    def person(self, command):
        return self.guest("run", USER, command)

    def root(self, command, timeout=300):
        return self.box.sh(command, timeout=timeout)[1].replace("\r", "").strip()

    def tree(self, part, label):
        said = self.guest("tree", USER, part)
        self.note(f"--- tree {label}\n{said}")
        return said

    def shot(self, name):
        drive.shot(self.box.qmp, os.path.join(self.out, f"{name}.png"))
        self.note(f"--- shot {name}")

    def key(self, *codes):
        drive.key(self.box.qmp, *codes)
        time.sleep(0.4)

    def click(self, x, y, times=1):
        drive.click(self.box.qmp, x, y, times)
        time.sleep(0.5)

    def setup(self, pushed):
        self.box.push(pushed, FOLDER)
        self.note("--- setup\n" + self.guest("setup", USER, FOLDER, timeout=1500))
        time.sleep(3)
        self.root(f"pkill -u {USER} -f '/usr/lib/rouge/apps/(demo|tasks)( |$)'")


def first(check):
    """A first look: Files on the documents' folder, and what is on the screen."""
    check.shot("01-desktop")
    check.root(f"grep -E 'image/(jpeg|png)|application/pdf' /usr/share/applications/mimeinfo.cache "
               f"/usr/share/rouge/flatpak/core/exports/share/applications/mimeinfo.cache")
    check.note(check.person("gio open \"$HOME/user/t103\""))
    time.sleep(12)
    check.shot("02-files")
    check.tree(FILES, "Files")


def run(check, steps):
    for step in steps.split(","):
        check.note(f"=== {step}")
        globals()[step](check)
