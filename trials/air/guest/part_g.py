"""G. The two halves of a sleep (T2274): `before` leaves Terminal running a command, Files and Notes
open, and writes what is there; `after`, once the computer woke, compares. Neither makes it sleep.
After a wake the screen is locked: `after` then reads only, and gives no input."""
import json
import time

import environments as envs
import measure
import part_b
import part_c
from front import Stop
from report import check, fact, skip
from session import STATE, App, Desk, until
from uinput import Devices

APPS = ["com.rougeos.Terminal", "com.rougeos.Files", "com.rougeos.Notes"]
AT = STATE / "sleep.json"


class Reads:
    def __init__(self, person):
        self.person = person


def beat(person):
    got = person.read("Projects/air-beat")
    return int(got) if got and got.isdigit() else None


def seen(desk, app):
    return sorted((w["width"], w["height"], w.get("title")) for w in desk.windows(app))


def before(box):
    desk, person = box.desk, box.person
    ids = envs.records(person)
    if not ids:
        said = envs.developer_mode(person, True)
        ids = until(lambda: envs.listed(person) and envs.records(person), 30, 2)
    if not ids:
        person.run("mkdir", "-p", f"{person.user}/Projects")
        rc, said = person.in_manager(envs.RE, "create", "--name", "air", "--folder", f"{person.user}/Projects", timeout=120)
        ids = envs.records(person)
    if not check("G.before: an environment to run a command in", ids, "" if ids else said[-300:]):
        return
    term = part_b.Terminal(desk)
    if not part_b.shell_opens(box, term, ids[0]):
        return
    term.line("while :; do date +%s >air-beat.new; mv air-beat.new air-beat; sleep 1; done")
    check("G.before: a command runs in Terminal", until(lambda: beat(person), 15))
    files, notes = App(desk, APPS[1], "files"), App(desk, APPS[2], "notes")
    check("G.before: Files and Notes are open", files.start() is not None and notes.start() is not None)
    notes.press("notes-toolbar-new")
    desk.type("air sleep note")
    time.sleep(3)
    got = {"beat": beat(person), "at": time.time(), "windows": {a: seen(desk, a) for a in APPS},
           "processes": {a: measure.processes(App(desk, a, "")) for a in APPS}}
    AT.write_text(json.dumps(got))
    desk.shot("G-before")
    fact("G.before: left open, sleep may follow", got["windows"])


def after(box):
    person = box.person
    try:
        was = json.loads(AT.read_text())
    except OSError:
        check("G.after: `before` ran", False)
        return
    now = beat(person)
    time.sleep(3)
    check("G.after: the command in Terminal still runs", now and beat(person) and beat(person) > now and beat(person) > was["beat"],
          {"seconds since before": round(time.time() - was["at"])})
    for a in APPS:
        pids = measure.processes(App(Reads(person), a, ""))
        check(f"G.after: {a.rsplit('.', 1)[1]} runs as before", set(was["processes"][a]) & set(pids), {"before": len(was["processes"][a]), "now": len(pids)})
    try:
        desk = Desk(person, Devices)
    except Stop as e:
        skip("G.after: windows, typing", f"no input: {e}")
        return
    box.desk = desk
    try:
        for a in APPS:
            check(f"G.after: {a.rsplit('.', 1)[1]}'s windows are as before", [list(x) for x in seen(desk, a)] == was["windows"][a],
                  {"before": was["windows"][a], "now": seen(desk, a)})
        desk.shot("G-after")
        term = part_b.Terminal(desk)
        press = term.place(f"terminal-screen-{(term.screens() or [''])[0]}")
        if press:
            desk.click(*press)
            desk.key("ctrl+c")
            got = term.said_by_shell("echo awake")
            check("G.after: Terminal takes typing", got == "awake", got)
    finally:
        desk.input.close()
