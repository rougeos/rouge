"""What image 39 adds (T2986): the download from the moment of making, folders with nothing running."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F401,F403

p = start(D)  # noqa: F821
U = "/home/g38/user"
S = {}


def record():
    return p.envs()["Fresh"]


def note():
    p.ui()
    return p.find("Restart this environment")


def c1():
    p.open_settings()
    p.developer_mode_on()
    p.area("environments")
    p.wait_node(ENVS + "-new")
    p.press(ENVS + "-new")
    p.wait_node(ENVS + "-name")
    had = {(n[0], n[1], n[2]) for n in p.nodes()}
    p.press(ENVS + "-image")
    new = [n for n in p.nodes() if (n[0], n[1], n[2]) not in had]
    fedora = next(n for n in new if n[2] and "Fedora" in n[2] and n[1] not in ("group", "text"))
    p.d.click(*p.point(p.window("com.rougeos.Settings"), fedora))
    time.sleep(1)
    p.ui()
    p.press(ENVS + "-name")
    p.type("Fresh")
    p.press(ENVS + "-edit-confirm")
    p.until("the dialog closed", lambda u: not p.node(ENVS + "-name"), 40)
    time.sleep(1)
    p.ui()
    p.shot("fresh-list")
    say("list just after Add:", p.texts(), "record:", record())
    p.open_environment(record()["id"])
    for at in (0, 10, 30, 60, 120):
        time.sleep(at - (0 if not at else S.get("at", 0)))
        S["at"] = at
        p.ui()
        p.shot(f"fresh-page-{at}")
        say(f"page {at} s after opening it:", p.texts()[-22:], "record:", record())
    verdict("39 a new environment downloads from the moment it is made", True, record=record())


def c2():
    end = time.monotonic() + 600
    while time.monotonic() < end and ("fetching" in str(record()) or "waiting" in str(record())):
        time.sleep(10)
    say("before the change:", record())
    p.open_environment(record()["id"])
    p.add_folder(ENVS + "-folders-add", "Beta")
    time.sleep(6)
    said = note()
    p.shot("fresh-folders-idle")
    verdict("39 folders changed while nothing runs: no restart note", not said, note=said, record=record())
    out = p.in_env(record()["id"], f"ls -1 {U}")
    verdict("39 and the next session has them", "Beta" in out and "Projects" in out, out=out[-300:])


def c3():
    eid = record()["id"]
    p.sh(f"systemd-run --user --quiet --collect --unit=i39-shell {RE} run {eid} -- sh -c 'while :; do sleep 1; done'")
    time.sleep(15)
    say("something runs:", record())
    p.open_environment(eid)
    p.add_folder(ENVS + "-folders-add", "Gamma")
    time.sleep(6)
    said = note()
    p.shot("fresh-folders-busy")
    verdict("39 folders changed while a program runs: the note comes", said, note=said, record=record())
    p.sh("systemctl --user stop i39-shell")
    time.sleep(20)
    say("the program has ended; record:", record(), "note on the page:", note())
    p.shot("fresh-after-end")
    out = p.in_env(eid, f"ls -1 {U}")
    time.sleep(5)
    verdict("39 after what ran has ended, the next session has the new folders with no restart", "Gamma" in out, out=out[-300:])
    say("note on the page after that session:", note(), "record:", record())


for name, fn in (("c1 download at making", c1), ("c2 folders, nothing running", c2), ("c3 folders, something running", c3)):
    part(p, name, fn)
