#!/usr/bin/env python3
"""The word that says which program holds the computer's cables, on an image
(T2345; specs/42-networks.md, section 6, C14 and C15).

    network-word-guest.py PART
        As root, with network-cables.py beside this file. The machine has two
        cards of its own and two more for a stand-in router, each pair on a
        hub of the virtual machine's (integrity_network.py): none reaches the
        host's network. PART is one of those below; the host restarts the
        machine or cuts its power between them. The last line is JSON:
        {"checks": {what: bool}}.

After each step both managers are asked which of the two cards they hold, and
all the while during a change: a card never has two, and is not left with none
for longer than GAP. Nothing here asks a manager to connect a card once the
networks are there: the program's own work is what is looked at.
"""
import importlib.util
import json
import os
import subprocess
import sys
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("network_cables", os.path.join(HERE, "network-cables.py"))
nets = importlib.util.module_from_spec(spec)
spec.loader.exec_module(nets)
sh, until, now = nets.sh, nets.until, nets.now

PROGRAM = "rouge-network-word"
FOLDER = "/var/lib/rouge/area/shared/network-word"
WORD = f"{FOLDER}/word"
CABLE = "/run/rouge/network-cable"
STATE = "/run/rouge/network/state.json"
SOCKETS = ("rouge-cable-write-ask.socket", "rouge-online-router.socket")
NM, NETWORKD = "NetworkManager", "networkd"
CHECKS = {}
# The longest that a change may leave a card with neither manager, in seconds.
GAP = 15
TRIAL = "/run/rouge-network-word.trial"
TAKEN = "/run/rouge-network-word.taken"
UNITS = "/run/systemd/system"


def check(what, ok, more=""):
    CHECKS[what] = bool(ok)
    print(f"  {'ok ' if ok else 'NO '} {what}" + (f": {more}" if more != "" else ""), flush=True)


def cards():
    """The computer's two cards, by their numbers: {name: network}."""
    found = {}
    for name in os.listdir("/sys/class/net"):
        with open(f"/sys/class/net/{name}/address") as f:
            card = f.read().strip()
        if card.startswith("52:54:00:c0:00:0"):
            found[name] = int(card[-1])
    return found


CARDS = cards()


def active(unit):
    return sh("systemctl", "is-active", unit, check=False) == "active"


def holders():
    """Which managers hold each of the two cards, as each says itself."""
    held = {card: set() for card in CARDS}
    if active("NetworkManager.service"):
        for line in sh("nmcli", "-t", "-f", "DEVICE,STATE", "device", check=False).splitlines():
            card, _, state = line.partition(":")
            if card in held and state != "unmanaged":
                held[card].add(NM)
    if active("systemd-networkd.service"):
        for line in sh("networkctl", "--no-legend", "--no-pager", "list", check=False).splitlines():
            fields = line.split()
            if len(fields) > 2 and fields[1] in held and fields[-1] != "unmanaged":
                held[fields[1]].add(NETWORKD)
    return held


def held_by(manager):
    return len(CARDS) == 2 and all(x == {manager} for x in holders().values())


def state(card):
    """NetworkManager's word for the card. `connected (externally)` would be
    what somebody else set up, and NetworkManager not asking for itself."""
    return sh("nmcli", "-g", "GENERAL.STATE", "device", "show", card, check=False).partition("(")[2].rstrip(")")


def stand_in():
    """The two networks, each on the other end of one card's hub."""
    for name in os.listdir("/sys/class/net"):
        with open(f"/sys/class/net/{name}/address") as f:
            card = f.read().strip()
        if card.startswith("52:54:00:c0:00:1"):
            n = int(card[-1])
            nets.network(n)
            sh("ip", "link", "set", name, "down")
            sh("ip", "link", "set", name, "netns", f"rouge-test-net{n}", "name", f"port{n}")
            nets.inside(n, "ip", "link", "set", f"port{n}", "master", "br0", "up")
    if active("NetworkManager.service"):
        # NetworkManager gives a cable up after some tries with no server, and
        # there was none while this machine started.
        for card in CARDS:
            sh("nmcli", "--wait", "0", "device", "connect", card, check=False)


def page(card):
    """Which network answers through CARD, by the name."""
    return sh("curl", "-s", "--max-time", "2", "--interface", card, "http://page.example/", check=False)


def on_the_network(manager, seconds=60):
    """Both cards are MANAGER's alone, and each reaches its own network."""
    t = now()
    got = until("", lambda: held_by(manager) and (manager != NM or all(state(c) == "connected" for c in CARDS))
                and all(page(c) == f"network {n}" for c, n in CARDS.items()), seconds, 0.3)
    return got, f"{now() - t:.1f} s, held by " + ", ".join(f"{c}: {sorted(x)}" for c, x in holders().items())


class Watch:
    """Asks both managers again and again, and keeps each moment at which a
    card had two, and the longest time for which one had none."""

    def __enter__(self):
        self.two, self.looks, self.over, self.gap, self.since = [], 0, threading.Event(), 0.0, {}
        self.thread = threading.Thread(target=self.run, daemon=True)
        self.thread.start()
        return self

    def run(self):
        while not self.over.is_set():
            held = holders()
            self.looks += 1
            if any(len(x) > 1 for x in held.values()):
                self.two.append(held)
            for card, x in held.items():
                if x:
                    self.since.pop(card, None)
                else:
                    self.gap = max(self.gap, now() - self.since.setdefault(card, now()))
            time.sleep(0.05)

    def __exit__(self, *_):
        self.over.set()
        self.thread.join(30)

    def right(self):
        return not self.two and self.gap <= GAP and self.looks > 1

    def said(self):
        return self.two[:2] or f"{self.looks} looks, {self.gap:.1f} s with none"


def word(*args):
    r = subprocess.run([PROGRAM, *args], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=150)
    print(f"$ {PROGRAM} {' '.join(args)}: {r.returncode}\n{r.stdout.strip()}", flush=True)
    return r.returncode


def the_word():
    try:
        with open(WORD, "rb") as f:
            return f.read(64)
    except OSError:
        return None


def change(what, manager, *args):
    """The command, with both managers watched all along, and the network."""
    with Watch() as w:
        rc = word(*args)
        got, said = on_the_network(manager)
    check(f"{what}: exactly one manager holds each card", rc == 0 and w.right(), w.said())
    check(f"{what}: on the network with {manager}", got, said)


def state_says(cable):
    def said():
        try:
            with open(STATE) as f:
                return json.load(f).get("cable") == cable
        except (OSError, ValueError):
            return False
    return until("", said, 20, 0.2)


# ---- While the computer runs ----

def part_one():
    check("a new computer has no word, NetworkManager holds its cables and networkd does not run",
          the_word() is None and not os.path.exists(CABLE) and not active("systemd-networkd.service") and held_by(NM),
          (the_word(), holders()))
    said = sh("systemctl", "show", "-P", "TimersMonotonic", "rouge-network-word-back.timer")
    check("the time to confirm is ten minutes", "OnActiveUSec=10min" in said, said)
    stand_in()
    check("on the network with NetworkManager", *on_the_network(NM))

    # C15: what follows the word, each within 5 s of the command.
    t = now()
    with Watch() as w:
        rc = word("cable")
        listening = until("", lambda: all(active(s) for s in SOCKETS) and now() - t, 30, 0.1)
        watched = until("", lambda: all(any(f"Name={c}\n" in place for place in places()) for c in CARDS) and now() - t, 30, 0.1)
        got, held = on_the_network(NETWORKD)
    check("C15: the word `cable` comes: within 5 s both sockets listen", rc == 0 and listening and listening < 5, listening)
    check("C15: and within 5 s the cables are watched, each given its place", watched and watched < 5, watched)
    check("to cable: exactly one manager holds each card", w.right(), w.said())
    check("to cable: on the network with networkd", got, held)
    check("the network's state file says the cable is joined", state_says("joined"), sh("cat", STATE, check=False))
    t = now()
    with Watch() as w:
        rc = word("present")
        closed = until("", lambda: not any(active(s) for s in SOCKETS) and not places() and now() - t, 30, 0.1)
        got, held = on_the_network(NM)
    check("C15: the word goes: within 5 s the sockets are closed and the watch has ended", rc == 0 and closed and closed < 5, closed)
    check("to present: exactly one manager holds each card", w.right(), w.said())
    check("to present: on the network with NetworkManager", got, held)
    check("to present: none of networkd's rules, routes or addresses is left in any table", not leftovers(), leftovers())
    check("the state file says the cable is joined, as NetworkManager has it", state_says("joined"))

    # A word that is not one.
    for what, make in (("damaged", lambda: put(b"c\xffable\n")), ("empty", lambda: put(b"")), ("too long", lambda: put(b"cable\n" * 2000)),
                       ("a link", link), ("`own`, which is not built", lambda: put(b"own\n"))):
        word("cable")
        until("", lambda: held_by(NETWORKD), 30, 0.2)
        make()
        with Watch() as w:
            sh("systemctl", "restart", "rouge-network-word.service")
            got, held = on_the_network(NM)
        check(f"a word that is {what} counts as present, with a line in the journal",
              got and w.right() and not os.path.exists(CABLE) and journal_says({"`own`, which is not built": "not built yet", "a link": "cannot be read"}.get(what, "damaged")), held)
        if os.path.islink(WORD):
            os.unlink(WORD)

    r = subprocess.run([PROGRAM, "cable"], user=65534, group=65534, extra_groups=[], capture_output=True, text=True, timeout=60)
    check("an ordinary program cannot set the word", r.returncode != 0 and held_by(NM), (r.stdout + r.stderr).strip()[-200:])

    st = sh("systemctl", "start", "systemd-networkd.service", "systemd-networkd.socket", check=False)
    check("without the word, networkd and its socket do not start", not active("systemd-networkd.service") and not active("systemd-networkd.socket"), st)

    short_trial()
    trial("on trial")
    with Watch() as w:
        back = until("", lambda: the_word() == b"present\n" and held_by(NM), 80, 0.5)
        got, held = on_the_network(NM)
    check("not confirmed: it goes back by itself", back and got and w.right() and not os.path.exists(CABLE), (held, w.said()))
    check("not confirmed: nothing is owed afterwards", not owed() and not leftovers(), (owed(), leftovers()))
    trial("on trial, to be confirmed")
    rc = word("confirm")
    time.sleep(50)
    check("confirmed: it stays after the time", rc == 0 and the_word() == b"cable\n" and held_by(NETWORKD), (the_word(), holders()))
    check("there is nothing left to confirm", word("confirm") != 0)
    change("back from a confirmed word", NM, "present")


# ---- Faults at each step of the way ----

def put_file(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text)


class Broken:
    """A drop-in of the test's, for as long as this lasts."""

    def __init__(self, text, *units):
        self.paths, self.text = [f"{UNITS}/{u}.d/95-fault.conf" for u in units], text

    def __enter__(self):
        for path in self.paths:
            put_file(path, self.text)
        sh("systemctl", "daemon-reload")

    def __exit__(self, *_):
        for path in self.paths:
            os.unlink(path)
        sh("systemctl", "daemon-reload")


def short_trial():
    put_file(f"{UNITS}/rouge-network-word-back.timer.d/90-test.conf", "[Timer]\nOnActiveSec=\nOnActiveSec=40s\n")
    sh("systemctl", "daemon-reload")


def trial(what):
    """A change with a time limit, whose end this test moves closer."""
    change(what, NETWORKD, "cable", "--until-confirmed")
    put_file(TRIAL, str(time.clock_gettime(time.CLOCK_MONOTONIC) + 5))


def owed():
    return [x for x in (TRIAL, TAKEN, CABLE) if os.path.exists(x)]


def leftovers():
    """What networkd put there, in any routing table and both families: its
    rules, its cards' tables and its metrics."""
    found = []
    for family in ("-4", "-6"):
        for line in sh("ip", family, "rule", "show").splitlines():
            if line.partition(":")[0] in [str(t + n) for t in (19000, 20000) for n in range(1, 9)]:
                found.append(f"rule {family} {line}")
        for line in sh("ip", family, "route", "show", "table", "all").splitlines():
            fields = line.split()
            after = lambda key: fields[fields.index(key) + 1] if key in fields[:-1] else ""
            if after("dev") in CARDS and (after("table") in [str(10000 + n) for n in range(1, 9)] or after("metric") in ("200", "201", "202")):
                found.append(f"route {family} {line}")
    return found


def comes_back(what, seconds=100):
    """By itself: NetworkManager, the network, and nothing owed."""
    done = until("", lambda: held_by(NM) and not owed(), seconds, 0.5)
    got, held = on_the_network(NM)
    check(f"{what}: it comes back by itself, with nothing left owing", done and got and not leftovers(), (held, owed(), leftovers()))


def part_faults():
    stand_in()
    check("on the network with NetworkManager", *on_the_network(NM))
    short_trial()
    word_unit, back, seen = "rouge-network-word.service", "rouge-network-word-back.service", "rouge-network-word-check.service"

    change("before a reload that fails", NETWORKD, "cable")
    with Broken("[Service]\nBindReadOnlyPaths=/usr/bin/false:/usr/bin/nmcli\n", word_unit):
        rc = word("present")
        time.sleep(12)
        check("a reload that fails: the command says so, and the way back is still owed", rc != 0 and os.path.exists(TAKEN), (rc, owed()))
    comes_back("a reload that fails, then works")

    with Broken("[Service]\nExecStart=\nExecStart=/usr/bin/false\nRestart=no\n", "systemd-networkd.service"):
        word("cable")
        comes_back("networkd that does not start")
        check("networkd that does not start: the word is present", the_word() == b"present\n", the_word())

    trial("on trial, before the area closes")
    os.makedirs("/run/rouge-test-empty", exist_ok=True)
    with Broken("[Service]\nBindReadOnlyPaths=/run/rouge-test-empty:/var/lib/rouge/area\n", back):
        comes_back("the machine area closed when the time is over")

    sh("systemctl", "mask", "--runtime", "rouge-network-word-back.timer")
    rc = word("cable", "--until-confirmed")
    time.sleep(3)
    check("a clock that cannot start: refused, and nothing changes", rc != 0 and held_by(NM) and not owed(), (rc, holders(), owed()))
    sh("systemctl", "unmask", "--runtime", "rouge-network-word-back.timer")
    sh("systemctl", "daemon-reload")

    trial("on trial, the first of two")
    # The first one's way back waits, held at the lock while the second begins.
    held = subprocess.Popen(["flock", "/run/rouge-network-word.lock", "sleep", "45"])
    until("", lambda: sh("systemctl", "show", "-P", "ActiveState", back) == "activating", 60, 0.5)
    rc = word("cable", "--until-confirmed")
    held.wait()
    time.sleep(5)
    check("a second trial begun while the first ends stays", rc == 0 and the_word() == b"cable until confirmed\n" and held_by(NETWORKD),
          (rc, the_word(), holders()))
    check("and can be confirmed", word("confirm") == 0 and the_word() == b"cable\n")

    # Killed on the way back, at several moments.
    for delay in (0.05, 0.2, 0.5, 1.0):
        word("cable")
        until("", lambda: held_by(NETWORKD), 30, 0.2)
        sh("systemd-run", "--quiet", "--collect", "--no-block", PROGRAM, "present")
        time.sleep(delay)
        sh("systemctl", "kill", "-s", "KILL", word_unit, check=False)
        until("", lambda: the_word() == b"present\n", 30, 0.2)
        comes_back(f"killed {delay} s after `present`")

    # networkd killed, and NetworkManager started anew: what is left on the cards.
    word("cable")
    until("", lambda: held_by(NETWORKD), 30, 0.2)
    with Broken("[Service]\nRestart=no\n", "systemd-networkd.service"):
        sh("systemctl", "stop", "systemd-networkd.socket", "systemd-networkd-varlink.socket", check=False)
        sh("systemctl", "kill", "-s", "KILL", "systemd-networkd.service")
        sh("systemctl", "stop", "NetworkManager.service")
        rc = word("present")
    check("networkd killed and NetworkManager stopped: the command succeeds", rc == 0, rc)
    comes_back("networkd killed and NetworkManager stopped")
    check("NetworkManager has each card by a connection of its own", all(state(c) == "connected" for c in CARDS), [state(c) for c in CARDS])
    print(sh("journalctl", "-b", "--no-pager", "-o", "cat", "-u", seen, check=False)[-600:])


def places():
    found = []
    for n in range(1, 9):
        try:
            with open(f"/run/systemd/network/50-rouge-cable-{n}.network.d/10-rouge.conf") as f:
                found.append(f.read())
        except OSError:
            pass
    return found


def put(data):
    with open(WORD, "wb") as f:
        f.write(data)


def link():
    with open(f"{FOLDER}/other", "wb") as f:
        f.write(b"cable\n")
    os.unlink(WORD)
    os.symlink(f"{FOLDER}/other", WORD)


def journal_says(words):
    return words in sh("journalctl", "-b", "--no-pager", "-o", "cat", "-n", "8", "-u", "rouge-network-word.service", check=False)


# ---- Around a restart and a power cut ----

def part_keep():
    change("before a restart", NETWORKD, "cable")


def held_at_start(manager, expected):
    """Before a network is there: who holds the cards says the word alone."""
    until("", lambda: sh("systemctl", "is-system-running", check=False) in ("running", "degraded"), 120, 1)
    check(f"at this start the word is {expected!r} and {manager} holds both cards", the_word() == expected and held_by(manager),
          (the_word(), holders(), sh("journalctl", "-b", "--no-pager", "-o", "cat", "-u", "rouge-network-word.service", check=False)[-300:]))


def part_after_keep():
    held_at_start(NETWORKD, b"cable\n")
    stand_in()
    got, held = on_the_network(NETWORKD)
    check("after a restart: on the network with networkd", got, held)
    check("after a restart: the state file says the cable is joined", state_says("joined"), sh("cat", STATE, check=False))
    change("back by the word", NM, "present")


def part_trial():
    stand_in()
    change("on trial before a power cut", NETWORKD, "cable", "--until-confirmed")
    sh("sync")


def part_after_trial():
    held_at_start(NM, b"present\n")
    stand_in()
    got, held = on_the_network(NM)
    check("after a power cut with no network at the start: back, on the network with NetworkManager", got, held)


def part_cut():
    """The host cuts the power while this change is made."""
    sh("systemd-run", "--quiet", "--collect", "--no-block", PROGRAM, *sys.argv[2:])


def part_after_cut():
    until("", lambda: sh("systemctl", "is-system-running", check=False) in ("running", "degraded"), 120, 1)
    now_is = the_word()
    manager = NETWORKD if now_is == b"cable\n" and "--until-confirmed" not in sys.argv else NM
    check(f"after a cut in the middle of `{' '.join(sys.argv[2:])}`: the word is whole and one manager holds each card, as it says",
          now_is in (None, b"present\n", b"cable\n") and held_by(manager), (now_is, holders()))
    stand_in()
    got, held = on_the_network(manager)
    check(f"after that cut: on the network with {manager}", got, held)
    word("present")


PARTS = {"one": part_one, "faults": part_faults, "keep": part_keep, "after-keep": part_after_keep, "trial": part_trial, "after-trial": part_after_trial,
         "cut": part_cut, "after-cut": part_after_cut}

if __name__ == "__main__":
    if len(sys.argv) < 2 or sys.argv[1] not in PARTS:
        raise SystemExit(__doc__)
    print(f"== {' '.join(sys.argv[1:])}", flush=True)
    try:
        PARTS[sys.argv[1]]()
    except Exception as e:    # noqa: BLE001: what was found before it is told too
        import traceback
        traceback.print_exc(file=sys.stdout)
        check(f"{sys.argv[1]} came to its end", False, e)
    print(sh("journalctl", "-b", "--no-pager", "-o", "short-monotonic", "-u", "rouge-network-word*", "-n", "30", check=False))
    print(json.dumps({"checks": CHECKS}))
