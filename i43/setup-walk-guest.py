#!/usr/bin/env python3
"""The first start's setup as a screen reader meets it, and what it has made of
the computer, for the test that walks it with the machine's keyboard (G52,
os/tests/integrity_session.py; task T2944). Run as root in the guest.

    setup-walk-guest.py survey                 how many of each known thing are there
    setup-walk-guest.py ready SECONDS          the setup's program is on the accessibility bus
    setup-walk-guest.py heading KEY SECONDS    the panel with this heading has come
    setup-walk-guest.py wait KEY WHAT SECONDS  WHAT: there, gone, enabled, disabled, checked, unchecked, selected
    setup-walk-guest.py once KEY               told exactly once
    setup-walk-guest.py focused KEY            the keyboard is at it
    setup-walk-guest.py where                  what has the keyboard, on a panel with nothing typed yet
    setup-walk-guest.py place KEY              its middle, as two fractions of the surface
    setup-walk-guest.py watch                  count, until the machine ends, how often the mismatch is announced
    setup-walk-guest.py announced              that count
    setup-walk-guest.py judge offline|cable    the computer and the account, from outside the panels
    setup-walk-guest.py after                  after a restart: the sign-in screen and no setup

The account and recovery panels hold what nobody may see in a log or a picture.
So nothing here prints a name read from the tree, a value or a tree: only
`yes`, `no`, counts, role numbers and `check NAME: True|False`. What is looked
for is named by a key of NAMES.
"""
import concurrent.futures
import glob
import json
import os
import pwd
import re
import subprocess
import sys
import time

PROGRAM = "/usr/lib/rouge/apps/onboarding"
END = "every check was made"
UNIT = "rouge-setup-first.service"
ME = os.path.abspath(__file__)
ANNOUNCED = "/run/g52/out/announced"

# What the test types. Not secret, and still never printed: the judge says only
# whether the computer has them. The password is the host's alone.
FULL, LOGIN, HOSTNAME = "ada trial", "ada", "rouge-trial7"

# apps/onboarding's own English words.
NAMES = {
    "welcome": "Welcome to Rouge", "start": "Get Started", "language-page": "Language and keyboard",
    "continue": "Continue", "wifi-page": "Wi-Fi", "offline": "Continue Offline",
    "zone-page": "Choose a time zone", "zone-list": "Time zone", "utc": "Selected time zone · UTC",
    "privacy-page": "Privacy", "location": "Location services", "usage": "Share usage data", "errors": "Send error reports",
    "account-page": "Your first account", "full": "Full name", "account": "Account name", "password": "Password",
    "confirm": "Confirm password", "computer": "Computer name", "mismatch": "The passwords don’t match.",
    "recovery-page": "Save your recovery key", "kept": "I’ve saved my recovery key",
    "search": "Search cities", "back": "Back",
}
# AT-SPI's numbers: the roles of a heading and of what is pressed (check box,
# button, toggle button: a switch); states.
HEADING = 83
CONTROLS = (7, 43, 62)
CHECKED, ENABLED, FOCUSED, SELECTED, SENSITIVE, PRESSED = 4, 8, 12, 23, 24, 20
ACCESSIBLE = "org.a11y.atspi.Accessible"


def as_the_setup():
    """Goes on as the setup's user, whose buses these are."""
    if os.geteuid():
        return
    me = pwd.getpwnam("rouge-setup")
    run = f"/run/user/{me.pw_uid}"
    os.execvp("setpriv", ["setpriv", f"--reuid={me.pw_uid}", f"--regid={me.pw_gid}", "--clear-groups", "--",
                          "env", "-i", "PATH=/usr/bin", f"XDG_RUNTIME_DIR={run}", f"DBUS_SESSION_BUS_ADDRESS=unix:path={run}/bus",
                          sys.executable, "-I", ME, *sys.argv[1:]])


def call(address, dest, path, interface, member, *args):
    """A call on a bus; its answer's values, or None where there was none."""
    p = subprocess.run(["busctl", f"--address={address}", "--json=short", "--timeout=5", "call", dest, path, interface,
                        member, *args], capture_output=True, text=True, timeout=20)
    try:
        return json.loads(p.stdout)["data"] if p.returncode == 0 else None
    except ValueError:
        return None


class Tree:
    """The setup's program on the accessibility bus."""

    def __init__(self):
        got = call(os.environ["DBUS_SESSION_BUS_ADDRESS"], "org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus", "GetAddress")
        self.address = got[0] if got else None
        self.app = self.find() if self.address else None

    def find(self):
        apps = call(self.address, "org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root", ACCESSIBLE, "GetChildren")
        for dest, path in (apps or [[]])[0]:
            pid = call(self.address, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus",
                       "GetConnectionUnixProcessID", "s", dest)
            try:
                with open(f"/proc/{pid[0]}/cmdline") as f:
                    if PROGRAM in f.read():
                        return dest, path
            except (OSError, TypeError):
                continue
        return None

    def node(self, path):
        dest = self.app[0]
        role = call(self.address, dest, path, ACCESSIBLE, "GetRole")
        state = call(self.address, dest, path, ACCESSIBLE, "GetState")
        name = call(self.address, dest, path, "org.freedesktop.DBus.Properties", "Get", "ss", ACCESSIBLE, "Name")
        children = call(self.address, dest, path, ACCESSIBLE, "GetChildren")
        words = state[0] if state else [0, 0]
        return {"path": path, "role": role[0] if role else 0, "name": name[0]["data"] if name else "",
                "states": {n for n in range(64) if words[n // 32] >> n % 32 & 1},
                "children": [p for _, p in (children or [[]])[0]]}

    def nodes(self):
        """Every node, each with its parent."""
        if not self.app:
            return []
        found, level = [], [(self.app[1], None)]
        with concurrent.futures.ThreadPoolExecutor(10) as pool:
            while level and len(found) < 2000:
                below = []
                for (_, parent), node in zip(level, pool.map(lambda x: self.node(x[0]), level)):
                    node["parent"] = parent
                    found.append(node)
                    below += [(child, node) for child in node["children"]]
                level = below
        return found

    def place(self, node):
        got = call(self.address, self.app[0], node["path"], "org.a11y.atspi.Component", "GetExtents", "u", "1")
        return got[0] if got else None


def upward(node):
    while node:
        yield node
        node = node["parent"]


def named(nodes, key):
    """The nodes that are called this: of one inside another of the same name, the outer."""
    name = NAMES[key]
    return [n for n in nodes if n["name"] == name and not any(p["name"] == name for p in upward(n["parent"]))]


def headings(nodes, key):
    """The headings that say this, by their own name or a text inside."""
    return [n for n in nodes if n["role"] == HEADING
            and any(x["name"] == NAMES[key] and n in upward(x) for x in nodes)]


def the_one(nodes, key):
    """What is pressed of that name where there is one, else what has it: a
    row's label has the name of its switch."""
    found = [n for n in nodes if n["name"] == NAMES[key]]
    return next((n for n in found if n["role"] in CONTROLS), found[0] if found else None)


def holds(nodes, key, what):
    node = the_one(nodes, key)
    if what == "gone":
        return bool(nodes) and node is None
    if node is None:
        return False
    states = node["states"]
    return {"there": True, "enabled": bool({ENABLED, SENSITIVE} & states), "disabled": not {ENABLED, SENSITIVE} & states,
            "checked": bool({CHECKED, PRESSED} & states), "unchecked": not {CHECKED, PRESSED} & states,
            "selected": any(SELECTED in n["states"] for n in upward(node))}[what]


def until(ask, seconds):
    end = time.monotonic() + seconds
    while True:
        got = ask()
        if got or time.monotonic() > end:
            return got
        time.sleep(0.2)


def look(argv):
    """The commands that read the tree."""
    command = argv[0]
    tree = Tree()

    def nodes():
        nonlocal tree
        if not tree.app:
            tree = Tree()
        return tree.nodes()

    if command == "ready":
        return "yes" if until(nodes, float(argv[1])) else "no"
    if command == "heading":
        key = argv[1]
        if until(lambda: headings(nodes(), key), float(argv[2])):
            return "yes"
        return "no, roles of what is so called: " + json.dumps(sorted({n["role"] for n in named(tree.nodes(), key)}))
    if command == "wait":
        key, what = argv[1], argv[2]
        return "yes" if until(lambda: holds(nodes(), key, what), float(argv[3])) else "no"
    if command == "once":
        return str(len(named(nodes(), argv[1])))
    if command == "focused":
        at = [n for n in nodes() if FOCUSED in n["states"]]
        return "yes" if any(p["name"] == NAMES[argv[1]] for n in at for p in upward(n)) else "no"
    if command == "where":  # Before anything is typed: what has the keyboard, by role and name.
        return json.dumps([f"{n['role']} {n['name']!r}" for n in nodes() if FOCUSED in n["states"]] or "nothing")
    if command == "survey":
        all_of = nodes()
        return json.dumps({"nodes": len(all_of), **{k: len(named(all_of, k)) for k in NAMES if named(all_of, k)}})
    if command == "place":
        all_of = nodes()
        node = headings(all_of, argv[1])
        surface = next((n for n in all_of if n["parent"] and n["parent"]["parent"] is None), None)
        if not node or not surface:
            return "no"
        at, whole = tree.place(node[0]), tree.place(surface)
        if not at or not whole or not whole[2] or not whole[3]:
            return "no"
        return f"{(at[0] + at[2] / 2) / whole[2]:.4f} {(at[1] + at[3] / 2) / whole[3]:.4f}"
    raise SystemExit(f"unknown command: {command}")


def watch_run():
    """Counts the announcements of the mismatch. Other events carry what was
    typed: they are read and dropped, and only the count is written."""
    tree = Tree()
    monitor = subprocess.Popen(["gdbus", "monitor", "--address", tree.address, "--dest", tree.app[0]],
                               stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    count = 0
    with open(ANNOUNCED, "w") as f:
        f.write("0")
    for line in monitor.stdout:
        if ".Announcement (" in line and NAMES["mismatch"] in line:
            count += 1
            with open(ANNOUNCED, "w") as f:
                f.write(str(count))


def sh(*argv):
    p = subprocess.run(argv, capture_output=True, text=True, timeout=120)
    return p.returncode, p.stdout.strip()


def check(name, ok):
    print(f"check {name}: {bool(ok)}", flush=True)


def results(rc, out):
    """For the host: what `judge` or `after` said, or that it did not come to its end: it ends with
    END and 0, so one that stopped after some true checks is no pass."""
    out = out.replace("\r", "")
    got = {name: ok == "True" for name, ok in re.findall(r"^check (.+?): (True|False)$", out, re.M)}
    return {**got, "ran to its end": rc == 0 and bool(got) and out.rstrip().endswith(END)}


def account_row():
    """The one signed-in account's row of itself, or None."""
    files = glob.glob("/run/rouge/accounts-list/*.json")
    if len(files) != 1:
        return None
    with open(files[0]) as f:
        rows = json.load(f)["accounts"]
    return rows[0] if len(rows) == 1 else None


def judge(case):
    session = f"rouge-session@{LOGIN}.service"

    def over():
        return sh("systemctl", "is-active", session)[1] == "active" and sh("systemctl", "is-active", UNIT)[1] != "active"

    check("the account is signed in and the setup is over", until(over, 180))
    seat = sh("loginctl", "show-seat", "seat0", "-p", "ActiveSession", "--value")[1]
    check("its session is the one in front", seat and sh("loginctl", "show-session", seat, "-p", "Name", "--value")[1] == LOGIN)
    check("the computer is not new", '"not-new"' in sh("rouge-accounts", "computer-state")[1])
    row = until(account_row, 60) or {}
    check("one account, an administrator, with the names that were typed",
          row.get("name") == LOGIN and row.get("administrator") is True and row.get("display_name") == FULL)
    check("the account has the chosen language", row.get("language") == "en_US.UTF-8")
    check("privacy is location on, usage off, error reports on, and no place",
          row.get("privacy") == {"location": True, "usage": False, "errors": True})
    print(f"fact personal setup is due: {row.get('personal_setup') == 'due'}", flush=True)

    def kept():
        try:
            with open("/run/rouge-computer/answered.json") as f:
                got = json.load(f)
        except (OSError, ValueError):
            return None
        return got if set(got["answered"]) >= {"language", "keyboard", "timeZone", "name"} else None

    got = (until(kept, 30) or {}).get("kept", {})
    check("the computer keeps the chosen language", got.get("language") == "en_US.UTF-8")
    check("and keyboard", got.get("keyboard") == {"layout": "us", "variant": ""})
    check("and the zone that was chosen, Etc/UTC", got.get("timeZone") == "Etc/UTC")
    name = sh("hostnamectl", "hostname", "--static")[1]
    wanted = name == HOSTNAME if case == "cable" else bool(re.fullmatch(r"rouge-[0-9a-f]{4}", name))
    check("and the computer's name, as typed or as offered", wanted and got.get("name") == name)
    key = "([bcdefghijklnrtuv]{8}-){7}[bcdefghijklnrtuv]{8}"
    journal = sh("journalctl", "-b", "-o", "cat", "--no-pager")[1]
    check("no recovery key is in the journal", not re.search(key, journal))
    uid = pwd.getpwnam("rouge-setup").pw_uid
    check("and no core of the setup's user", not glob.glob(f"/var/lib/systemd/coredump/*.{uid}.*"))


def after():
    check("the next start shows the sign-in screen",
          until(lambda: sh("systemctl", "is-active", "rouge-greeter.service")[1] == "active", 120))
    check("and no setup", sh("systemctl", "is-active", UNIT)[1] != "active" and sh("pgrep", "-u", "rouge-setup")[0] != 0)
    check("the computer is still not new", '"not-new"' in sh("rouge-accounts", "computer-state")[1])


def main(argv):
    command = argv[0]
    if command == "judge":
        judge(argv[1])
        print(END, flush=True)
    elif command == "after":
        after()
        print(END, flush=True)
    else:
        as_the_setup()
        if command == "watch":
            subprocess.Popen([sys.executable, "-I", ME, "watch-run"], start_new_session=True, stdin=subprocess.DEVNULL,
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            print("yes" if until(lambda: os.path.exists(ANNOUNCED), 20) else "no")
        elif command == "watch-run":
            watch_run()
        elif command == "announced":
            with open(ANNOUNCED) as f:
                print(f.read())
        else:
            print(look(argv))


if __name__ == "__main__":
    main(sys.argv[1:])
