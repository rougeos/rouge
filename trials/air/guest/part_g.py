"""G. The two halves of a sleep (T2274): `before` leaves Terminal running a command, Files and Notes
open, and writes what is there; `after`, once the computer woke, compares. Neither makes it sleep.
A screen the wake left locked, the test account's own, is opened with its password."""
import json
import time

import environments as envs
import measure
import part_b
import part_c
import part_d
from front import Front, Stop, exchange
from front import run as command
from report import check, fact, hide, say, skip
from session import STATE, App, Desk, control_socket, password, until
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
    return sorted((w["width"], w["height"], w.get("title"), w["x"], w["y"]) for w in desk.windows(app))


def route():
    return bool(command("ip", "route", "show", "default").stdout.strip() or command("ip", "-6", "route", "show", "default").stdout.strip())


def suspends():
    try:
        with open("/sys/power/suspend_stats/success") as f:
            return int(f.read())
    except (OSError, ValueError):
        return None


def unlock(person):
    """After a wake the account's own lock may stand: its password, by the keyboard, once."""
    path = control_socket(person)
    stage = lambda: exchange(path, {"cmd": "lock_state"}, timeout=5)["lock"].get("stage")
    if stage() == "open":
        say("the screen is not locked after the wake")
        return
    say(f"the screen is locked after the wake ({stage()}): the test account's own lock is opened with its password")
    front = Front(person.name, path)
    until(lambda: stage() == "locked", 15, 0.5)
    secret = password()
    hide(secret)
    keys = Devices(front.check_own_lock)
    try:
        keys.move(0.5, 0.5)
        time.sleep(1.5)
        keys.type(secret + "\n")
        check("G.after: the account's own lock opens with its password", until(lambda: stage() == "open", 20), stage())
    finally:
        keys.close()


def files_current(box):
    """A file made after the wake shows in the window Files had open."""
    desk, person = box.desk, box.person
    files = App(desk, APPS[1], "files")
    win = desk.window(APPS[1])
    if not win:
        return
    title = win.get("title")
    folder = person.user if title == "Files" else person.user / title
    person.run("sh", "-c", 'echo awake >"$1/air-after-sleep.txt"', "sh", str(folder))
    if not check("G.after: Files lists what came after the wake", until(lambda: part_c.row(files, "air-after-sleep.txt"), 20, 1), title):
        desk.shot("G-files")
    person.run("rm", "-f", str(folder / "air-after-sleep.txt"))


def before(box):
    desk, person = box.desk, box.person
    # Part h turns Developer Mode off at its end, and the environments' files stay.
    said = envs.developer_mode(person, True)
    ids = envs.records(person)
    if not ids:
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
           "processes": {a: measure.processes(App(desk, a, "")) for a in APPS}, "route": route(), "suspends": suspends()}
    AT.write_text(json.dumps(got))
    desk.shot("G-before")
    fact("G.before: left open, sleep may follow", got["windows"])


def after(box, sleep_by=None):
    person = box.person
    try:
        was = json.loads(AT.read_text())
    except OSError:
        check("G.after: `before` ran", False)
        return
    fact("G.after: suspends counted by the kernel", {"before": was["suspends"], "now": suspends()})
    if was["route"]:
        check("G.after: the network is back", until(route, 45, 1))
    now = beat(person)
    time.sleep(3)
    check("G.after: the command in Terminal still runs", now and beat(person) and beat(person) > now and beat(person) > was["beat"],
          {"seconds since before": round(time.time() - was["at"]), "its time behind the clock, s": round(time.time() - (beat(person) or 0))})
    check("G.after: the note typed before the sleep is there", part_d.notes_hold(person, "air sleep note"))
    for a in APPS:
        pids = measure.processes(App(Reads(person), a, ""))
        check(f"G.after: {a.rsplit('.', 1)[1]} runs as before", set(was["processes"][a]) & set(pids), {"before": len(was["processes"][a]), "now": len(pids)})
    try:
        # A sleep asked of the login service locks the screen (T2204); one written straight to the
        # kernel passes it by.
        stage = exchange(control_socket(person), {"cmd": "lock_state"}, timeout=5)["lock"].get("stage")
        if sleep_by == "login":
            check("G.after: the screen is locked after the wake (T2204)", stage != "open", {"stage": stage})
        else:
            fact("G.after: the screen after the wake", stage)
        unlock(person)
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
        files_current(box)
        # Terminal comes to the front as a person brings it, from Command-Space: other windows lie over it.
        term = part_b.Terminal(desk)
        desk.key("meta+spc")
        time.sleep(1)
        desk.type("terminal")
        time.sleep(1.2)
        desk.key("ret")
        front = until(lambda: (desk.window(APPS[0]) or {}).get("focused"), 20)
        if check("G.after: Terminal comes to the front from Command-Space, no new window", front and len(desk.windows(APPS[0])) == 1,
                 {"windows": len(desk.windows(APPS[0]))}):
            desk.key("ctrl+c")
            time.sleep(1)
            got = term.said_by_shell("echo awake")
            if not check("G.after: Terminal takes typing", got == "awake", {"got": got, "focused": term.focused()}):
                desk.shot("G-terminal-typing")
        else:
            desk.shot("G-terminal-front")
    finally:
        desk.input.close()
