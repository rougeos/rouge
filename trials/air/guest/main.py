#!/usr/bin/env python3
"""The guest side of the batch (T3028), as root on an installed system:

    python3 -IB main.py --account qa [--only WORD,…] PART…

PART: account-open, account-close, a … g-before, g-after, clean. Exit 0: every check held. 1: some
did not. 3: the run stopped (another session in front, the screen locked, interrupted, no answer):
nothing more is to be run."""
import argparse
import importlib
import os
import re
import select
import signal
import subprocess
import sys
import threading
import time
import traceback

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import account  # noqa: E402
import report  # noqa: E402
from front import Stop  # noqa: E402
from report import check, fact, say  # noqa: E402
from session import OUT, STATE, Desk, Person, require_test_account  # noqa: E402
from uinput import Devices  # noqa: E402

# Seconds a part may take.
LIMITS = {"account-open": 300, "account-close": 120, "a": 420, "b": 900, "c": 420, "d": 420, "e": 360, "f": 480, "h": 1200,
          "g-before": 600, "g-after": 180, "clean": 240}
NO_INPUT = ("account-open", "account-close", "clean")


class Limit(Exception):
    pass


class Box:
    """One part's run: the person, and the desk where the part gives input."""

    def __init__(self, person, desk, only):
        self.person, self.desk, self.only = person, desk, only

    def step(self, name, fn):
        """One check that fails to run does not keep the next from running."""
        try:
            fn()
        except Limit:
            raise
        except Exception as e:  # noqa: BLE001
            traceback.print_exc()
            check(f"{name}: ran to its end", False, f"{type(e).__name__}: {e}")
            if self.desk:
                self.desk.shot(f"failed-{name}")
                self.desk.input.release()
                self.desk.key("esc")


class Stopper:
    """Turns everything that must end a run into one Stop in the main thread."""

    def __init__(self, heartbeat):
        self.why, self.is_closing, self.front = None, False, None
        for s in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP, signal.SIGQUIT):
            signal.signal(s, lambda n, _: self.stop(f"interrupted ({signal.Signals(n).name})"))
        signal.signal(signal.SIGUSR1, lambda *_: self.stop(self.asked))
        signal.signal(signal.SIGALRM, self.over)
        signal.signal(signal.SIGPIPE, signal.SIG_IGN)
        self.asked = "stopped"
        self.main = threading.get_ident()
        threading.Thread(target=self.watch, args=(heartbeat,), daemon=True).start()

    def over(self, *_):
        raise Limit("the part's time is over")

    def stop(self, why):
        if not self.is_closing:
            self.why = why
            raise Stop(why)

    def ask(self, why):
        if not self.is_closing:
            self.asked = why
            signal.pthread_kill(self.main, signal.SIGUSR1)

    def watch(self, heartbeat):
        """Looks at who is in front five times a second, and, over ssh, for the caller's word every
        few seconds: a connection that dropped stops the run."""
        heard = looked = time.monotonic()
        while not self.is_closing:
            if self.front:
                try:
                    self.front.check()
                    if time.monotonic() - looked > 3:
                        looked = time.monotonic()
                        self.front.others()
                except Stop as e:
                    return self.ask(str(e))
            if heartbeat:
                if select.select([0], [], [], 0)[0]:
                    if not os.read(0, 4096):
                        return self.ask("interrupted: the caller is gone")
                    heard = time.monotonic()
                elif time.monotonic() - heard > 30:
                    return self.ask("interrupted: no word from the caller for 30 s")
            time.sleep(0.2)


def hide_names():
    for ask in (["nmcli", "-t", "-g", "NAME", "connection", "show"], ["nmcli", "-t", "-g", "SSID", "device", "wifi", "list", "--rescan", "no"],
                ["bluetoothctl", "devices"]):
        try:
            out = subprocess.run(ask, capture_output=True, text=True, timeout=10, stdin=subprocess.DEVNULL).stdout
        except (OSError, subprocess.TimeoutExpired):
            continue
        for name in out.split("\n"):
            name = re.sub(r"^Device [0-9A-F:]{17} ", "", name).replace("\\:", ":").strip()
            if len(name) >= 3 and name != "lo":
                report.hide(name)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--account", required=True)
    p.add_argument("--only", default="", help="of part a, these apps alone")
    p.add_argument("--heartbeat", action="store_true", help="stop when standard input ends or falls silent")
    p.add_argument("--now", type=float, help="the caller's clock, for g-after")
    p.add_argument("--sleep-by", choices=["login"], help="who was asked for the sleep: `login`, the screen must be locked")
    p.add_argument("part", choices=sorted(LIMITS))
    a = p.parse_args()
    stopper = Stopper(a.heartbeat)
    began = time.monotonic()
    desk, person, code = None, None, 0
    try:
        require_test_account(a.account)
        for d in (OUT, STATE):
            d.mkdir(mode=0o700, parents=True, exist_ok=True)
        signal.alarm(LIMITS[a.part])
        hide_names()
        if a.part == "account-open":
            account.open_(a.account)
        elif a.part == "account-close":
            account.close(a.account)
        else:
            person = Person(a.account)
            if a.part == "clean":
                importlib.import_module("clean").run(Box(person, None, ()))
            elif a.part == "g-after":
                if a.now:
                    check("G.after: the clock is right, within 10 s of the caller's", abs(time.time() - a.now) < 10,
                          {"seconds off": round(time.time() - a.now, 1)})
                importlib.import_module("part_g").after(Box(person, None, ()), a.sleep_by)
            else:
                desk = Desk(person, Devices)
                stopper.front = desk.front
                # A screen that went dark takes the first move to light up.
                desk.move(desk.width - 2, desk.height / 2)
                desk.move(desk.width - 20, desk.height / 2)
                time.sleep(0.5)
                module = importlib.import_module("part_" + a.part[0])
                run = module.before if a.part == "g-before" else module.run
                run(Box(person, desk, tuple(w for w in a.only.split(",") if w)))
    except Stop as e:
        with open(STATE / "stops.log", "a") as f:
            f.write(f"{a.part}: {e}\n")
        report.line("STOP", a.part, str(e))
        code = 3
    except Limit as e:
        check(f"{a.part}: within its {LIMITS[a.part]} s", False, str(e))
    except Exception as e:  # noqa: BLE001
        traceback.print_exc()
        check(f"{a.part}: ran to its end", False, f"{type(e).__name__}: {e}")
        if desk:
            try:
                desk.shot(f"ended-{a.part}")
            except Stop as stopped:
                say("no picture:", str(stopped))
    finally:
        stopper.is_closing = True
        signal.alarm(0)
        if desk:
            desk.input.close()
            say("input devices taken away")
    if person and os.path.ismount(person.home):
        s = os.statvfs(person.home)
        fact(f"{a.part}: the account's folder holds GiB", round((s.f_blocks - s.f_bfree) * s.f_frsize / 2**30, 2))
    c = report.COUNTS
    report.line("PART", a.part, {"seconds": round(time.monotonic() - began), **c})
    sys.stdout.flush()
    os._exit(code or (1 if c["FAIL"] else 0))


if __name__ == "__main__":
    main()
