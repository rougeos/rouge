"""The music of a person who goes behind another person's desktop is paused (T2489, src/pauseMusicBehind.ts),
in the desktop's one program under our compositor, with stand-in players on a private bus
(desktop/system/fake-player). `test_lock` sends the compositor behind and brings it back.

- `music.goes-on-behind-the-lock`: locked, and nobody else in front, no player is told anything;
- `music.each-that-plays-is-paused-once`: two that play are, whichever the bar shows; one that was paused
  already is told nothing;
- `music.one-that-does-not-answer-holds-up-nobody`: with a third that plays and stands still, those two are
  paused before its time to answer (2 s) is over;
- `music.nothing-starts-again`: back in front no player is told anything, and behind once more none either.

    python3 ../desktop/apps/shell/test/music.py     # after building ../desktop/apps/shell

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, signal, subprocess, sys, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "shell-menubar", "test"))
from appIcons import COMPOSITOR, FAKES, KIT, Bar, ask_ok, check, failures, wait_for  # noqa: E402

FAKE = os.path.join(FAKES or "", "kit-system-fake-player")


class Player:
    def __init__(self, address, name, status):
        self.p = subprocess.Popen([FAKE, name], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address))
        self.calls = []
        self.name = name
        assert self.p.stdout.readline().strip() == "fake-player: ready", f"the stand-in {name} did not start"
        self.tell({"status": status, "title": f"Song of {name}"})

    def tell(self, change):
        """Changes it; what it was called with before is in `calls` then."""
        self.p.stdin.write(json.dumps(change) + "\n")
        self.p.stdin.flush()
        while (line := self.p.stdout.readline().strip()) != "fake-player: set":
            assert line, f"the stand-in {self.name} ended"
            if line.startswith("fake-player: called "):
                self.calls.append(line.removeprefix("fake-player: called "))

    def told(self):
        """All that it was called with since it was asked last."""
        self.tell({})
        calls, self.calls = self.calls, []
        return calls

    def has_been_told(self):
        self.tell({})
        return bool(self.calls)

    def signal(self, number):
        os.kill(self.p.pid, number)

    def end(self):
        self.p.kill()
        self.p.wait()


def music():
    b, players = Bar(), []
    try:
        lock = lambda event: ask_ok(b.d.ctl, {"cmd": "test_lock", "event": event})
        wait_for(lambda: (b.d.node("menu-bar-clock") or {}).get("label") == "Controls and Notifications", 40, 0.05)
        bar = lambda: (b.d.node("bar-now-playing-item") or {}).get("label", "")
        # One after the other is seen to start: of two that begin before they are followed, the bar takes the one that answers last.
        for name, status in (("paused", "Paused"), ("first", "Playing"), ("still", "Playing"), ("second", "Playing")):
            players.append(Player(b.address, name, status))
            shown = status != "Playing" or wait_for(lambda: f"Song of {name}" in bar(), 10, 0.05)
            assert shown, f"the bar does not show {name}, the last to start: {bar()!r}"
        paused, first, still, second = players
        for p in players:
            p.told()

        ask_ok(b.d.ctl, {"cmd": "lock"})
        time.sleep(1.5)
        told = {p.name: p.told() for p in players}
        check("music.goes-on-behind-the-lock", not any(told.values()), {"told": told})
        ask_ok(b.d.ctl, {"cmd": "unlock"})

        still.signal(signal.SIGSTOP)
        began = time.monotonic()
        lock("away")
        both = wait_for(lambda: first.has_been_told() and second.has_been_told(), 6, 0.02)
        took = time.monotonic() - began
        check("music.one-that-does-not-answer-holds-up-nobody", bool(both) and took < 1.5, {"seconds": round(took, 2)})
        time.sleep(2.5)
        still.signal(signal.SIGCONT)
        time.sleep(0.5)
        told = {p.name: p.told() for p in players}
        check("music.each-that-plays-is-paused-once", told == {"paused": [], "first": ["Pause"], "still": ["Pause"], "second": ["Pause"]}, {"told": told})

        lock("front")
        time.sleep(1.5)
        back = {p.name: p.told() for p in players}
        lock("away")
        time.sleep(1.5)
        again = {p.name: p.told() for p in players}
        check("music.nothing-starts-again", not any((*back.values(), *again.values())), {"in_front_again": back, "behind_once_more": again})
        lock("front")
    finally:
        for p in players:
            p.end()
        b.stop()


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        required = os.path.exists(os.path.join(KIT, "target", "compositor", "required"))
        print(f"{'FAIL' if required else 'UNJUDGED'} music: no compositor at {COMPOSITOR}", flush=True)
        return int(required)
    if FAKES is None or not os.access(FAKE, os.X_OK):
        check("music.stand-ins", False, "no kit-system-fake-player beside the other stand-ins, in target/addon or ../desktop/system/target/release")
        return len(failures)
    music()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
