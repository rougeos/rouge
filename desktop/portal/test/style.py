#!/usr/bin/env python3
"""rouge-gtk-style as the image starts it (docs/gtk-style.md): by the person's service manager, from
units/, before the compositor. Its unit is put in the runtime folder and taken away again.

    python3 test/style.py --program target/checked/rouge-gtk-style

It writes the account's two style files as the program does, and takes them away again. So it refuses to
run where one is there already. Run by hand, as test/unit.py.
"""
import argparse, os, shutil, signal, subprocess, sys
from pathlib import Path

UNIT, COMPOSITOR = "rouge-gtk-style.service", "rouge-gtk-style-check.service"
RUNTIME = Path(f"/run/user/{os.getuid()}")
SWITCH = RUNTIME / "rouge-gtk-style"
CONFIG = Path.home() / ".config"
FOLDERS = [CONFIG / "gtk-3.0", CONFIG / "gtk-4.0"]
FILES = [folder / "gtk.css" for folder in FOLDERS]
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
    if show("LoadState") != "not-found" or show("ActiveState", "graphical-session-pre.target") == "active":
        sys.exit(f"{UNIT} is installed here already, or a graphical session runs")
    if there := [str(path) for path in (*FILES, SWITCH, ELSEWHERE) if os.path.lexists(path)]:
        sys.exit(f"left alone: {there}")
    made = [folder for folder in (CONFIG, *FOLDERS) if not folder.exists()]
    CONFIG.mkdir(exist_ok=True)
    units = RUNTIME / "systemd/user"
    unit, wanted, compositor = units / UNIT, units / "graphical-session-pre.target.wants" / UNIT, units / COMPOSITOR
    text = (Path(__file__).parent.parent / "units" / UNIT).read_text()
    shipped = "ExecStart=/usr/libexec/rouge-portal/rouge-gtk-style off\n"
    assert text.count(shipped) == 1

    def start(command):
        """The unit with this command, started as the session does: something that wants the target, and
        comes after it, as the compositor's unit. It writes down whether the switch was there by then."""
        systemctl("stop", COMPOSITOR, UNIT)
        systemctl("reset-failed", COMPOSITOR, UNIT)
        unit.write_text(text.replace(shipped, f"Environment=XDG_CONFIG_HOME={CONFIG}\nExecStart={command}\n"))
        systemctl("daemon-reload")
        done = systemctl("start", COMPOSITOR)
        return done.returncode, show("Result"), show("ActiveState"), show("StatusText", COMPOSITOR)

    try:
        wanted.parent.mkdir(parents=True, exist_ok=True)
        wanted.symlink_to(f"../{UNIT}")
        compositor.write_text(
            "[Unit]\nWants=graphical-session-pre.target\nAfter=graphical-session-pre.target\n"
            "[Service]\nType=notify\nNotifyAccess=all\n"
            f"ExecStart=/bin/sh -c 'if [ -e {SWITCH} ]; then S=on; else S=off; fi; systemd-notify --ready --status=$S; exec sleep 600'\n")
        got = start(f"{program} off")
        check("as it is shipped, it makes nothing", got == (0, "success", "active", "off") and not any(map(os.path.lexists, (*FILES, SWITCH, *(f for f in FOLDERS if f in made)))), got)
        got = start(f"{program} on")
        check("on: both files and the switch are there before the compositor starts", got == (0, "success", "active", "on") and all(file.is_file() for file in FILES), got)
        check("and the switch names both", SWITCH.exists() and SWITCH.read_text() == "gtk-3.0\ngtk-4.0\n")
        first = show("ExecMainStartTimestampMonotonic")
        systemctl("restart", COMPOSITOR)
        check("a compositor that starts again does not run it again", show("ExecMainStartTimestampMonotonic") == first and show("StatusText", COMPOSITOR) == "on")
        got = start(f"{program} off")
        check("off again: nothing is left", got == (0, "success", "active", "off") and not any(map(os.path.lexists, (*FILES, SWITCH))), got)
        got = start(f"/bin/sh -c 'echo no >{ELSEWHERE}'")
        check("it can write nowhere else in the home folder, and the compositor starts all the same", got[:3] == (0, "exit-code", "failed") and not ELSEWHERE.exists(), got)
        got = start("/bin/sleep 60")
        check("one that hangs is ended, and the compositor starts", got[:3] == (0, "timeout", "failed"), got)
    finally:
        systemctl("stop", COMPOSITOR, UNIT)
        for file in (compositor, wanted, unit, *FILES, SWITCH, ELSEWHERE):
            file.unlink(missing_ok=True)
        systemctl("daemon-reload")
        systemctl("reset-failed", COMPOSITOR, UNIT)
        for folder in reversed(made):
            if folder.exists() and not any(folder.iterdir()):
                folder.rmdir()
    print(f"{len(failures)} failed" if failures else "all passed")
    sys.exit(bool(failures))


main()
