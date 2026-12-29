#!/usr/bin/env python3
"""rouge-gtk-style as the image starts it (docs/gtk-style.md): by the person's service manager, from
units/, between the compositor and the session's apps, and again when the person changes how the system
looks. Its units are put in the runtime folder and taken away again.

    python3 test/style.py --program target/checked/rouge-gtk-style

It writes the account's two style files as the program does, and the file of how the system looks, and
takes them away again. So it refuses to run where one is there already. Run by hand, as test/unit.py.
"""
import argparse, json, os, signal, subprocess, sys, time
from pathlib import Path

UNIT, WATCH, COMPOSITOR, APP = "rouge-portal-gtk-style.service", "rouge-portal-gtk-style.path", "rouge-portal-check-compositor.service", "rouge-portal-check-app.service"
SESSION = "graphical-session.target"
RUNTIME = Path(f"/run/user/{os.getuid()}")
SWITCH = RUNTIME / "rouge-gtk-style"
# As the session gives it to every program (os/accounts/own/50-rouge-session). The service manager does
# not have it itself, so what a unit calls %E is another folder.
CONFIG = Path.home() / "config/xdg/config"
FOLDERS = [CONFIG / "gtk-3.0", CONFIG / "gtk-4.0"]
FILES = [folder / "gtk.css" for folder in FOLDERS]
CHOICE = Path.home() / "config/desktop/appearance.json"
# The account's data folder is there from the account's making (os/accounts); its icons folder need not be.
DATA = Path.home() / "config/xdg/data"
KDE = DATA / "icons/rouge-look/kdeglobals"
ELSEWHERE = Path.home() / "rouge-gtk-style-elsewhere"
ENVIRONMENT = {**os.environ, "XDG_RUNTIME_DIR": str(RUNTIME), "DBUS_SESSION_BUS_ADDRESS": f"unix:path={RUNTIME}/bus"}
failures = []


def check(what, ok, found=""):
    print(f"{'PASS' if ok else 'FAIL'}  {what}  [{found}]", flush=True)
    if not ok:
        failures.append(what)


def systemctl(*arguments):
    return subprocess.run(["systemctl", "--user", *arguments], env=ENVIRONMENT, capture_output=True, text=True)


def show(name, unit=UNIT):
    return systemctl("show", unit, "--value", "-p", name).stdout.strip()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--program", required=True, type=Path)
    program = parser.parse_args().program.resolve()
    # Ended from outside, it still takes away what it made.
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    if show("LoadState") != "not-found" or show("ActiveState", SESSION) == "active":
        sys.exit(f"{UNIT} is installed here already, or a graphical session runs")
    if there := [str(path) for path in (*FILES, SWITCH, ELSEWHERE, CHOICE, KDE) if os.path.lexists(path)]:
        sys.exit(f"left alone: {there}")
    units = RUNTIME / "systemd/user"
    unit, compositor, app, target = units / UNIT, units / COMPOSITOR, units / APP, units / f"{SESSION}.d/50-rouge-check.conf"
    watch, wanted = units / WATCH, [units / f"{SESSION}.wants" / name for name in (UNIT, WATCH, APP)]
    ours = CONFIG.parent.parent, CHOICE.parent, CONFIG.parent, CONFIG, *FOLDERS, units.parent, units, wanted[0].parent, target.parent, DATA, DATA / "icons", KDE.parent
    made = [folder for folder in ours if not folder.exists()]
    CONFIG.mkdir(parents=True, exist_ok=True)
    CHOICE.parent.mkdir(exist_ok=True)
    DATA.mkdir(parents=True, exist_ok=True)
    # As the base system's lines make them before the session: the unit may write these alone.
    for folder in (*FOLDERS, KDE.parent):
        folder.mkdir(parents=True, exist_ok=True)
    text = (Path(__file__).parent.parent / "units" / UNIT).read_text()
    shipped = "ExecStart=/usr/libexec/rouge-portal/rouge-gtk-style on\n"
    assert text.count(shipped) == 1

    def start(command):
        """The unit with this command, in a session that starts: what came of it, whether the compositor
        was ready before it had ended, and whether the switch was there for an app."""
        systemctl("stop", COMPOSITOR, WATCH, UNIT, APP)
        systemctl("reset-failed", COMPOSITOR, WATCH, UNIT, APP)
        unit.write_text(text.replace(shipped, f"Environment=XDG_CONFIG_HOME={CONFIG} XDG_DATA_HOME={DATA}\nExecStart={command}\n"))
        systemctl("daemon-reload")
        began = time.monotonic()
        systemctl("start", COMPOSITOR)
        ready = time.monotonic() - began
        while show("ActiveState", APP) != "active" and time.monotonic() - began < 15:
            time.sleep(0.05)
        return show("Result"), show("ActiveState"), "in time" if ready < 2 else f"{ready:.1f} s", show("StatusText", APP)

    said = f"ExecStart=/bin/sh -c 'if [ -e {SWITCH} ]; then S=on; else S=off; fi; systemd-notify --ready --status=$S; exec sleep 600'\n"

    def choose(appearance):
        """What the person has set, a new file over the old one; then whether our colors are in GTK 4's
        file, once the unit has ended after it."""
        before = show("ExecMainExitTimestampMonotonic")
        new = CHOICE.with_suffix(".new")
        new.write_text(json.dumps(appearance))
        new.rename(CHOICE)
        until = time.monotonic() + 5
        while (show("ExecMainExitTimestampMonotonic") in ("0", before) or show("ActiveState") != "inactive") and time.monotonic() < until:
            time.sleep(0.05)
        return "@media" in FILES[1].read_text()

    try:
        # The two as the image has them (os/files/test-session).
        for path in (*wanted, target):
            path.parent.mkdir(parents=True, exist_ok=True)
        for path in wanted:
            path.symlink_to(f"../{path.name}")
        target.write_text(f"[Unit]\nRequisite={COMPOSITOR}\nAfter={COMPOSITOR}\n")
        watch.write_text((Path(__file__).parent.parent / "units" / WATCH).read_text())
        compositor.write_text(
            f"[Unit]\nUpholds={SESSION}\nBefore={SESSION}\nWants=graphical-session-pre.target\nAfter=graphical-session-pre.target\n"
            f"[Service]\nType=notify\nNotifyAccess=all\n{said}ExecStopPost=-/usr/bin/systemctl --user stop {SESSION}\n")
        app.write_text(f"[Unit]\nPartOf={SESSION}\nAfter={SESSION}\n[Service]\nType=notify\nNotifyAccess=all\n{said}")
        got = start(f"{program} off")
        check("off: nothing for GTK, and KDE's file all the same", got == ("success", "inactive", "in time", "off") and not any(map(os.path.lexists, (*FILES, SWITCH))) and KDE.is_file(), got)
        got = start(f"{program} on")
        check("on, as it is shipped: both files and the switch are there before the session's apps start", got == ("success", "inactive", "in time", "on") and all(file.is_file() for file in FILES), got)
        check("and the switch names both", SWITCH.exists() and SWITCH.read_text() == "gtk-3.0\ngtk-4.0\n")
        scheme = lambda: next((line for line in (KDE.read_text() if KDE.is_file() else "").splitlines() if line.startswith("ColorScheme=")), "")
        check("on: KDE's file of ours is there too, and its folder made", scheme() == "ColorScheme=RougeLight-f0b100", scheme())
        first = show("ExecMainStartTimestampMonotonic", APP)
        systemctl("restart", COMPOSITOR)
        until = time.monotonic() + 15
        while (show("ActiveState", APP), show("ExecMainStartTimestampMonotonic", APP) != first) != ("active", True) and time.monotonic() < until:
            time.sleep(0.05)
        now = show("ExecMainStartTimestampMonotonic", APP)
        check("a compositor that starts again starts the apps again, and they find the switch", now != first and show("StatusText", APP) == "on", (first, now))
        got = choose({"colorScheme": "dark"}), choose({"colorScheme": "dark", "isColoringOtherApps": True}), choose({"isColoringOtherApps": False})
        check("while the session runs: our colors are in GTK 4's file once the person asks for them, and gone when they do not", got == (False, True, False), got)
        got = []
        for appearance in ({"colorScheme": "dark"}, {"colorScheme": "dark", "accentColor": "#9141ac"}, {"colorScheme": "light"}):
            choose(appearance)
            got.append(scheme())
        check("and KDE's file follows each change of the look and of the accent", got == ["ColorScheme=RougeDark-f0b100", "ColorScheme=RougeDark-9141ac", "ColorScheme=RougeLight-f0b100"], got)
        # Ten in a row, each looked at: more than a unit may start by default.
        got = [choose({"isColoringOtherApps": n % 2 == 0}) for n in range(10)]
        check("however often they change their mind", got == [True, False] * 5 and SWITCH.read_text() == "gtk-3.0\ngtk-4.0\n", got)
        got = start(f"{program} off")
        check("off again: nothing of GTK's is left, and KDE's file stays", got == ("success", "inactive", "in time", "off") and not any(map(os.path.lexists, (*FILES, SWITCH))) and KDE.is_file(), got)
        KDE.unlink()
        for folder in (*FOLDERS, KDE.parent, KDE.parent.parent):
            folder.rmdir()
        got = start(f"{program} on")
        check("with the three folders not there nothing is written, and the session starts all the same", got == ("exit-code", "failed", "in time", "off") and not any(map(os.path.lexists, (*FOLDERS, KDE.parent.parent, SWITCH))), got)
        got = start(f"/bin/sh -c 'echo no >{ELSEWHERE}'")
        check("it can write nowhere else in the home folder, and the session starts all the same", got == ("exit-code", "failed", "in time", "off") and not ELSEWHERE.exists(), got)
        got = start("/bin/sleep 60")
        check("one that hangs is ended; the compositor does not wait for it, and the apps start", got == ("timeout", "failed", "in time", "off"), got)
    finally:
        systemctl("stop", COMPOSITOR, WATCH, UNIT, APP)
        for file in (compositor, app, target, *wanted, unit, watch, *FILES, SWITCH, ELSEWHERE, CHOICE, KDE):
            file.unlink(missing_ok=True)
        systemctl("daemon-reload")
        systemctl("reset-failed", COMPOSITOR, WATCH, UNIT, APP)
        for folder in reversed(made):
            if folder.exists() and not any(folder.iterdir()):
                folder.rmdir()
    print(f"{len(failures)} failed" if failures else "all passed")
    sys.exit(bool(failures))


main()
