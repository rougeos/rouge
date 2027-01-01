"""Killed 2 s after typing; then a window closed by Control-W and a Sign Out from the system menu,
as a person signs out (a told end, not a stop of the session's unit)."""
import time
from box import say

APP = "com.rougeos.Notes"


def kill(m):
    w = m.launch(APP, "notes")
    m.press_node(APP, "notes-toolbar-new")
    m.type("first words stay\n")
    time.sleep(8)
    m.type("kept after kill one two three four five")
    time.sleep(2)
    rc, out = m.run(f"{m.mgr} flatpak kill {APP} 2>&1; sleep 2; echo left: $({m.mgr} flatpak ps --columns=application)")
    say("STEP3 killed 2 s after the last key: rc", rc, out.strip(), "| window gone:", bool(m.gone(APP)))
    say("   db after kill", m.guest("notesdb", f"/home/{m.user}/apps/{APP}/data/notes.sqlite"))
    m.launch(APP, "notes")
    say("STEP3 reopened after kill:", repr(m.value(APP, "notes-editor")))


def menu(m):
    """The window closed, then the system menu opened; a picture of it."""
    m.key("w", "ctrl")
    say("closed by Control-W:", bool(m.gone(APP)))
    time.sleep(1)
    m.click(23, 14)
    time.sleep(2)
    m.shot("menu")


def back(m):
    m.signin()
    time.sleep(15)
    say("RESTORE after Control-W, Sign Out from the menu, and sign-in: Notes window", m.window(APP),
        "| flatpak:", m.run(f"{m.mgr} flatpak ps --columns=application 2>&1")[1].split())
    m.shot("restore-menu")
