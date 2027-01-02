#!/usr/bin/env python3
"""The Trash in the dock (T2884) as it ships, in the desktop's one program under our compositor, with a
stand-in for Files: this program says how the Trash is over the dock's socket, and another owns Files's name
on the session bus and writes down what it is asked.

Which unit a process is in is said to the desktop by the check (KIT_TEST_PEER_GROUPS), as there is no
service manager here.

- the dock shows no Trash until Files has said how it is;
- it is last in the row, and each state is said after its name: empty, how many items, a thousand or more,
  not known; its menu offers to empty it only where something is known to be in it;
- one in another unit, or in a sandbox, is closed with no answer, and what it says is not shown;
- one that floods, or says what is no message, is closed; the dock goes on;
- with Files gone the last picture stays and what is in it is not known; Files back, it is said again;
- a press asks Files to open it, and the menu to empty it, each with the press's token; by the keys too;
- one that hides takes the press as it comes;
- what was last known is drawn after a restart, with no number.

The desktop is the one of dock.py. Without the compositor's binary all of it is UNJUDGED, except where the
workflow requires one. Linux:

    python3 ../desktop/apps/shell-dock/test/trash.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, socket, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import dock  # noqa: E402, F401 (it sets the paths to the rest)
from dock import COMPOSITOR, FILES, KEPT, KIT, RIGHT, SCREEN, Dock  # noqa: E402
from kitapp import find  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import ask, wait_for  # noqa: E402
from pixels import pixel  # noqa: E402

STAND_IN = os.path.join(KIT, "packages", "apps", "test", "standIn.py")
UNIT = "/user.slice/user-{0}.slice/user@{0}.service/app.slice/{1}"
FILES_UNIT = UNIT.format(os.getuid(), f"app-{FILES}.service")
TRASH = "trash"
ENTER, END = 28, 107


class Trash(Dock):
    """The dock with the Trash's two stand-ins. `peers` is the file that says which unit this program is in."""

    def __init__(self, **more):
        handle, self.peers = tempfile.mkstemp(prefix="kit-peers-")
        os.close(handle)
        self.said_to = None
        self.asked = None
        super().__init__(downloads=lambda desktop: None, env={"KIT_TEST_PEER_GROUPS": self.peers}, **more)
        self.unit(FILES_UNIT)
        # Files as the image has it: reached on the bus, with a unit.
        entry = self.at("image", "share", "applications", f"{FILES}.desktop")
        with open(entry) as f:
            text = f.read()
        with open(entry + ".new", "w") as f:
            f.write(text + "DBusActivatable=true\n")
        os.rename(entry + ".new", entry)
        open(self.at("units", f"app-{FILES}.service"), "w").close()

    def unit(self, group):
        """What connects from this program from now on is in that group."""
        with open(self.peers, "w") as f:
            f.write(f"{os.getpid()} {group}\n")

    def connect(self):
        """A connection that asks to say how the Trash is, and the answer, or nothing where it is closed."""
        to = socket.socket(socket.AF_UNIX)
        to.settimeout(5)
        to.connect(self.at("com.rougeos.Dock"))
        to.sendall(json.dumps({"method": "com.rougeos.Dock.ReportTrash", "parameters": {}, "upgrade": True}).encode() + b"\0")
        try:
            return to, to.recv(4096)
        except ConnectionError:
            return to, b""

    def report(self, state, count=None):
        message = json.dumps({"state": state, **({} if count is None else {"count": count})}).encode() + b"\0"
        if self.said_to is None:
            self.said_to = self.connect()[0]
        self.said_to.sendall(message)

    def gone(self):
        self.said_to.close()
        self.said_to = None

    def is_closed(self, to):
        try:
            return to.recv(4096) == b""
        except ConnectionError:
            return True
        except TimeoutError:
            return False

    def item(self):
        return find(wait_for(self.tree, 5, 0.02) or {}, f"dock-{TRASH}")

    def says(self, description, timeout=5):
        wait_for(lambda: (self.item() or {}).get("description") == description, timeout, 0.02)
        return (self.item() or {}).get("description") == description

    def offered(self):
        """The rows of its menu, each with whether it can be picked; the menu is closed again."""
        self.press(TRASH, RIGHT)
        menu = f"dock-{TRASH}-place-menu"
        wait_for(lambda: self.node(menu), 5, 0.02)
        rows = [(find(self.node(menu) or {}, f"{menu}-{value}") or {}) for value in ("open", "empty")]
        found = [(row.get("label"), "disabled" not in (row.get("states") or [])) for row in rows if row]
        self.away(TRASH)
        return found

    def files(self):
        """Files's name on the session bus, with what it is asked written down."""
        self.asked = self.at("asked.jsonl")
        self.files_p = subprocess.Popen([sys.executable, STAND_IN, "taking", FILES, self.asked], stdout=subprocess.PIPE, text=True)
        assert self.files_p.stdout.readline().strip() == "ready"

    def was_asked(self, count=1):
        def lines():
            if not os.path.exists(self.asked):
                return []
            with open(self.asked) as f:
                return [json.loads(line) for line in f]
        wait_for(lambda: len(lines()) >= count, 5, 0.02)
        time.sleep(0.2)
        return lines()

    def picture_of_it(self):
        """Its picture once it rests: the row grows to take it and one drawing gives way to the other over a
        moment. The pointer is taken away, so that neither it nor the name over the tile is in it."""
        self.over(SCREEN[0] / 2, SCREEN[1] / 2)

        def points():
            x, y = (round(v) for v in self.place(TRASH))
            rows = self.picture()
            return [pixel(rows, x + dx, y + dy) for dy in range(-20, 21, 4) for dx in range(-16, 17, 4)]

        def rests():
            was = points()
            time.sleep(0.3)
            return was if points() == was else None

        return wait_for(rests, 6, 0.01) or points()

    def differing(self, before):
        """How many of the points of its picture are not as they were."""
        return sum(a != b for a, b in zip(self.picture_of_it(), before))

    def save(self, name):
        if files := os.environ.get("KIT_JOB_FILES"):
            with open(os.path.join(files, f"dock-trash-{name}.png"), "wb") as f:
                f.write(ask(self.ctl, {"cmd": "picture"})["png"])

    def stop(self, name):
        if self.said_to:
            self.gone()
        if self.asked:
            self.files_p.kill()
            self.files_p.wait()
        os.remove(self.peers)
        super().stop(name)


def as_it_ships():
    d = Trash()
    try:
        if not d.is_there():
            check("dock-trash.the-dock-is-there", False, {"log": d.text()[-2000:]})
            return None
        wait_for(lambda: d.row() == KEPT, 10)
        wait_for(lambda: os.path.exists(d.at("com.rougeos.Dock")), 10)
        check("dock-trash.none-until-files-has-said", d.item() is None, {"item": d.item()})

        # Who is not Files, in its unit: closed with no answer.
        others = {"another unit": UNIT.format(os.getuid(), "app-org.example.Files.service"), "a sandbox": UNIT.format(os.getuid(), f"app-flatpak-{FILES}-1.scope")}
        for name, group in others.items():
            d.unit(group)
            to, answered = d.connect()
            try:
                to.sendall(b'{"state":"full","count":3}\0')
            except OSError:
                pass
            closed = answered == b"" and d.is_closed(to)
            time.sleep(0.5)
            check(f"dock-trash.closed-to-{name.replace(' ', '-')}", closed and d.item() is None, {"answered": answered, "item": d.item()})
            to.close()
        d.unit(FILES_UNIT)

        d.report("empty")
        came = d.says("Empty")
        item = d.item() or {}
        last = max(d.node(f"dock-{id}")["bounds"][0] for id in ("launcher", *KEPT, "folder-downloads"))
        check("dock-trash.comes-empty-and-last", came and item.get("label") == "Trash" and item["bounds"][0] > last, {"item": item, "the_last_before_it_starts_at": last})
        offered = d.offered()
        check("dock-trash.nothing-to-empty", offered == [("Open", True), ("Empty Trash…", False)], {"offered": offered})
        empty = d.picture_of_it()
        d.save("empty")

        d.report("full", 3)
        three = d.says("3 items")
        offered = d.offered()
        full = d.picture_of_it()
        d.save("full")
        check("dock-trash.full-is-drawn-and-said", three and full != empty, {"said": (d.item() or {}).get("description"), "drawn_as_empty": full == empty})
        check("dock-trash.full-can-be-emptied", offered == [("Open", True), ("Empty Trash…", True)], {"offered": offered})
        d.report("full", 1000)
        check("dock-trash.a-thousand-or-more", d.says("1,000 items or more"), {"said": (d.item() or {}).get("description")})

        d.report("unavailable")
        unknown = d.says("Contents not known")
        offered = d.offered()
        d.save("unknown")
        differing = d.differing(full)
        check("dock-trash.not-known-keeps-the-picture", unknown and not differing, {"said": (d.item() or {}).get("description"), "points_differing": differing})
        check("dock-trash.not-known-only-opens", offered == [("Open", True)], {"offered": offered})
        d.report("empty")
        d.says("Empty")

        # Files gone and back.
        d.report("full", 2)
        d.says("2 items")
        d.gone()
        gone = d.says("Contents not known")
        d.save("gone")
        differing = d.differing(full)
        check("dock-trash.files-gone", gone and not differing, {"said": (d.item() or {}).get("description"), "points_differing": differing})
        d.report("full", 5)
        check("dock-trash.files-back", d.says("5 items"), {"said": (d.item() or {}).get("description")})

        # Too much, too long, and what is none.
        wrong = {"a flood": b'{"state":"empty"}\0' * 200, "one too long": b'{"state":"empty","more":"' + b"x" * 300 + b'"}\0', "no message": b"empty\0"}
        for name, sent in wrong.items():
            d.said_to = None
            d.report("full", 5)
            to = d.said_to
            d.says("5 items")
            try:
                to.sendall(sent)
            except OSError:
                pass
            closed = d.is_closed(to)
            d.said_to = None
            to.close()
            check(f"dock-trash.closes-on-{name.replace(' ', '-')}", closed and d.says("Contents not known"), {"closed": closed, "said": (d.item() or {}).get("description")})

        # What Files is asked.
        d.files()
        d.report("full", 4)
        d.says("4 items")
        d.press(TRASH)
        asked = d.was_asked(1)
        check("dock-trash.a-press-opens-it", [a.get("action") for a in asked] == ["open-trash"] and bool(asked[0]["token"]), {"asked": asked})
        d.press(TRASH, RIGHT)
        wait_for(lambda: d.node(f"dock-{TRASH}-place-menu"), 5, 0.02)
        d.app.act(f"dock-{TRASH}-place-menu-empty", surface="dock")
        asked = d.was_asked(2)
        check("dock-trash.the-menu-asks-to-empty-it", [a.get("action") for a in asked] == ["open-trash", "empty-trash"] and bool(asked[-1]["token"]), {"asked": asked})
        check("dock-trash.nothing-is-emptied-by-the-dock", d.says("4 items"), {"said": (d.item() or {}).get("description")})
        d.brought()
        on = d.goes(END, TRASH)
        d.key(ENTER)
        asked = d.was_asked(3)
        check("dock-trash.by-the-keys", on and [a.get("action") for a in asked][2:] == ["open-trash"], {"on": on, "asked": asked})

        d.report("full", 4)
        return d.kept_file()
    finally:
        d.stop("dock-trash")


def after_a_restart(file):
    d = Trash(file=file)
    try:
        d.is_there()
        said = d.says("Contents not known", 15)
        full = d.picture_of_it() if said else None
        check("dock-trash.kept-over-a-restart", said and d.offered() == [("Open", True)], {"said": (d.item() or {}).get("description")})
        d.report("empty")
        check("dock-trash.and-said-anew", d.says("Empty") and d.picture_of_it() != full, {"said": (d.item() or {}).get("description")})
    finally:
        d.stop("dock-trash-again")


def hiding():
    d = Trash(rows=[("isHiding", "yes"), ("trash", "full 2")])
    try:
        wait_for(lambda: d.node("dock") is not None, 30)
        d.files()
        d.report("full", 2)
        d.says("2 items")
        d.over(SCREEN[0] / 2, SCREEN[1] - 1)
        d.sign = d.place("launcher")
        came = d.has_come()
        d.press(TRASH)
        asked = d.was_asked(1)
        check("dock-trash.one-that-hides", came and [a.get("action") for a in asked] == ["open-trash"] and bool(asked[0]["token"]), {"came": came, "asked": asked})
    finally:
        d.stop("dock-trash-hiding")


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        required = os.path.exists(os.path.join(KIT, "target", "compositor", "required"))
        print(f"{'FAIL' if required else 'UNJUDGED'} dock-trash: no compositor at {COMPOSITOR}", flush=True)
        return int(required)
    file = as_it_ships()
    if file:
        after_a_restart(file)
    hiding()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
