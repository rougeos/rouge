#!/usr/bin/python3
"""Integrity test G51, inside the machine: who may change the computer's time
zone, its name, and the language and keyboard of its sign-in screen (T2960,
os/files/computer/60-rouge-computer.rules).

    computer-rights-guest.py NAME -- PREFIX...   as root. PREFIX runs a command
                                                 as the person whose session is
                                                 on the screen, from a service of
                                                 their own manager; their name is
                                                 NAME.

polkit is asked for each right, for the person as they are, as an administrator
and as nobody's session, and with no agent there: so a "yes" is one with no
question. Then systemd's own services are called: what is refused changes
nothing, and what is given is changed, read back and put back by root. A
refusal that is missing leaves the language or the keyboard changed: that row
is red then. Prints one line of JSON: {"checks": {...}, "seen": {...}}.
"""
import json
import os
import subprocess
import sys

TIME = ("org.freedesktop.timedate1", "/org/freedesktop/timedate1")
HOST = ("org.freedesktop.hostname1", "/org/freedesktop/hostname1")
LOCALE = ("org.freedesktop.locale1", "/org/freedesktop/locale1")
RIGHTS = {"zone": "org.freedesktop.timedate1.set-timezone", "name": "org.freedesktop.hostname1.set-static-hostname",
          "language": "org.freedesktop.locale1.set-locale", "keyboard": "org.freedesktop.locale1.set-keyboard",
          # Not in the rule: as systemd's policy has it, an administrator's password.
          "clock": "org.freedesktop.timedate1.set-time"}
EVERYBODY, ADMINISTRATOR = {"zone"}, {"zone", "name", "language", "keyboard"}
NOBODY = ["setpriv", "--reuid=65534", "--regid=65534", "--clear-groups", "--"]
ZONE, NAME = "Pacific/Chatham", "g51-by-an-administrator"


def run(*command):
    p = subprocess.run(command, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=60)
    return p.returncode, (p.stdout + p.stderr).strip()[-300:]


def call(prefix, to, method, *args):
    return run(*prefix, "busctl", "call", *to, to[0], method, *args)


def value(to, name):
    return run("busctl", "get-property", *to, to[0], name)[1]


def given(prefix):
    """The rights that polkit gives at once."""
    said = run(*prefix, "python3", "-I", os.path.abspath(__file__), "asks")[1].splitlines()
    return {key for key in RIGHTS if f"{key} 0" in said}


def asks():
    """As the one who asks: polkit is asked about this process. Not a shell's
    $$ in the command itself: systemd-run reads that as one of its own."""
    for key, action in RIGHTS.items():
        print(key, run("pkcheck", "--action-id", action, "--process", str(os.getpid()))[0])


def is_administrator(name):
    return "wheel" in run("id", "-Gn", name)[1].split()


def main():
    if sys.argv[1] == "asks":
        return asks()
    name, person = sys.argv[1], sys.argv[sys.argv.index("--") + 1:]
    os.environ["LC_ALL"] = "C"
    checks, seen = {}, {}

    def check(what, is_so, *more):
        checks[what] = bool(is_so)
        seen[what] = [sorted(x) if isinstance(x, set) else x for x in more]

    was = {"zone": value(TIME, "Timezone"), "name": value(HOST, "StaticHostname"), "language": value(LOCALE, "Locale"),
           "keyboard": value(LOCALE, "X11Layout")}
    seen["before"] = was
    was_administrator = is_administrator(name)
    try:
        run("rouge-accounts", "admin", name, "off")
        check("the person is no administrator", not is_administrator(name))
        got = given(person)
        check("the person at the screen is given the time zone, and nothing else", got == EVERYBODY, got)
        got = given(NOBODY)
        check("who has no session at the screen is given nothing", got == set(), got)

        rc, said = call(person, HOST, "SetStaticHostname", "sb", NAME, "false")
        check("the name: refused, and as it was", rc != 0 and value(HOST, "StaticHostname") == was["name"], said)
        rc, said = call(person, LOCALE, "SetLocale", "asb", "1", "LANG=fr_CH.UTF-8", "false")
        check("the language: refused, and as it was", rc != 0 and value(LOCALE, "Locale") == was["language"], said)
        rc, said = call(person, LOCALE, "SetX11Keyboard", "ssssbb", "ch", "", "fr", "", "false", "false")
        check("the keyboard: refused, and as it was", rc != 0 and value(LOCALE, "X11Layout") == was["keyboard"], said)
        rc, said = call(person, TIME, "SetTimezone", "sb", ZONE, "false")
        now = value(TIME, "Timezone")
        check("the time zone: changed by the person", rc == 0 and now == f's "{ZONE}"', said, now)

        run("rouge-accounts", "admin", name, "on")
        check("the person is an administrator", is_administrator(name))
        got = given(person)
        check("an administrator at the screen is given all four, and nothing else", got == ADMINISTRATOR, got)
        rc, said = call(person, HOST, "SetStaticHostname", "sb", NAME, "false")
        now = value(HOST, "StaticHostname")
        check("the name: changed by an administrator", rc == 0 and now == f's "{NAME}"', said, now)
    finally:
        run("rouge-accounts", "admin", name, "on" if was_administrator else "off")
        call([], TIME, "SetTimezone", "sb", was["zone"].split('"')[1], "false")
        call([], HOST, "SetStaticHostname", "sb", was["name"].split('"')[1], "false")
    after = {"zone": value(TIME, "Timezone"), "name": value(HOST, "StaticHostname")}
    check("root put the time zone and the name back", all(after[k] == was[k] for k in after), after)
    print(json.dumps({"checks": checks, "seen": seen}))


if __name__ == "__main__":
    main()
