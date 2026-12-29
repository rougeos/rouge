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
all the while during a change.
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


def page(card):
    """Which network answers through CARD, by the name."""
    return sh("curl", "-s", "--max-time", "2", "--interface", card, "http://page.example/", check=False)


def on_the_network(manager, seconds=60):
    """Both cards are MANAGER's alone, and each reaches its own network."""
    t = now()
    if manager == NM and active("NetworkManager.service"):
        # NetworkManager gives a cable up after some tries with no server, as
        # there was none while this machine started.
        for card in CARDS:
            sh("nmcli", "--wait", "0", "device", "connect", card, check=False)
    got = until("", lambda: held_by(manager) and (manager != NM or all(state(c) == "connected" for c in CARDS))
                and all(page(c) == f"network {n}" for c, n in CARDS.items()), seconds, 0.3)
    return got, f"{now() - t:.1f} s, held by " + ", ".join(f"{c}: {sorted(x)}" for c, x in holders().items())


class Watch:
    """Asks both managers again and again, and keeps each moment at which a
    card had two."""

    def __enter__(self):
        self.two, self.looks, self.over = [], 0, threading.Event()
        self.thread = threading.Thread(target=self.run, daemon=True)
        self.thread.start()
        return self

    def run(self):
        while not self.over.is_set():
            held = holders()
            self.looks += 1
            if any(len(x) > 1 for x in held.values()):
                self.two.append(held)
            time.sleep(0.05)

    def __exit__(self, *_):
        self.over.set()
        self.thread.join(30)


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
    check(f"{what}: exactly one manager holds each card at every moment", rc == 0 and not w.two and w.looks > 1, w.two[:2] or f"{w.looks} looks")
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
    check("to cable: exactly one manager holds each card at every moment", not w.two, w.two[:2] or f"{w.looks} looks")
    check("to cable: on the network with networkd", got, held)
    check("the network's state file says the cable is joined", state_says("joined"), sh("cat", STATE, check=False))
    t = now()
    with Watch() as w:
        rc = word("present")
        closed = until("", lambda: not any(active(s) for s in SOCKETS) and not places() and now() - t, 30, 0.1)
        got, held = on_the_network(NM)
    check("C15: the word goes: within 5 s the sockets are closed and the watch has ended", rc == 0 and closed and closed < 5, closed)
    check("to present: exactly one manager holds each card at every moment", not w.two, w.two[:2] or f"{w.looks} looks")
    check("to present: on the network with NetworkManager", got, held)
    left = [x for x in (sh("ip", "rule", "show"), sh("ip", "-6", "rule", "show")) if " 1900" in x or " 2000" in x]
    check("to present: none of networkd's rules and no route of its tables is left",
          not left and not sh("ip", "route", "show", "table", "10001", check=False).startswith("default"), left)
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
              got and not w.two and not os.path.exists(CABLE) and journal_says({"`own`, which is not built": "not built yet", "a link": "cannot be read"}.get(what, "damaged")), held)
        if os.path.islink(WORD):
            os.unlink(WORD)

    r = subprocess.run([PROGRAM, "cable"], user=65534, group=65534, extra_groups=[], capture_output=True, text=True, timeout=60)
    check("an ordinary program cannot set the word", r.returncode != 0 and held_by(NM), (r.stdout + r.stderr).strip()[-200:])

    # A time limit, shortened for this test alone.
    os.makedirs("/run/systemd/system/rouge-network-word-back.timer.d", exist_ok=True)
    with open("/run/systemd/system/rouge-network-word-back.timer.d/90-test.conf", "w") as f:
        f.write("[Timer]\nOnActiveSec=\nOnActiveSec=40s\n")
    sh("systemctl", "daemon-reload")
    change("on trial", NETWORKD, "cable", "--until-confirmed")
    with Watch() as w:
        back = until("", lambda: the_word() == b"present\n" and held_by(NM), 80, 0.5)
        got, held = on_the_network(NM)
    check("not confirmed: it goes back by itself", back and got and not w.two and not os.path.exists(CABLE), held)
    change("on trial, to be confirmed", NETWORKD, "cable", "--until-confirmed")
    rc = word("confirm")
    time.sleep(50)
    check("confirmed: it stays after the time", rc == 0 and the_word() == b"cable\n" and held_by(NETWORKD), (the_word(), holders()))
    check("there is nothing left to confirm", word("confirm") != 0)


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


PARTS = {"one": part_one, "keep": part_keep, "after-keep": part_after_keep, "trial": part_trial, "after-trial": part_after_trial,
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
