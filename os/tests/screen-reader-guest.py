#!/usr/bin/env python3
"""G50's rows on the screen reader before sign-in (task T2711).

Run as root in the TEST image:

    screen-reader-guest.py screen USER UNIT   the screen of UNIT is in front, run by USER (rouge-greeter, rouge-setup)
    screen-reader-guest.py form FIFO          the window that is read, run as the screen's user

Prints one line of JSON: the checks, and what was seen. The desktop's compositor is played by calls of
`systemctl --user` as the screen's user. No key is pressed, so what the reader echoes of keys is not tried
here; what it says of a form's fields is, a password's among them.
"""
import contextlib
import json
import os
import pwd
import re
import shutil
import subprocess
import sys
import time
import traceback

READER = "rouge-screen-reader.service"
TARGET = "rouge-voice.target"
PROGRAMS = ("pipewire", "wireplumber", "speech-dispatcher", "sd_espeak")
# Typed into the password's field, a letter at a time: none of these letters is in a word the form or Orca says alone.
MARKER = "zqxjvk"
PLAIN = "Marigold"
GIVEN = "Command sent to output module: |<speak>"
DROPIN = "/run/systemd/user/speech-dispatcher.service.d/g50-log.conf"


def form(fifo):
    """A GTK 3 form of a plain field, a list and a password's field, which does what a line of FIFO says."""
    import gi
    gi.require_version("Gtk", "3.0")
    from gi.repository import GLib, Gtk

    w = Gtk.Window(title="Trial form")
    w.set_decorated(False)
    box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
    fields = {}
    for key, name in (("plain", "Your name"), ("secret", "Password")):
        label = Gtk.Label(label=name)
        entry = Gtk.Entry()
        entry.get_accessible().set_name(name)
        label.set_mnemonic_widget(entry)
        box.add(label)
        box.add(entry)
        fields[key] = entry
    fields["secret"].set_visibility(False)
    fields["list"] = Gtk.ComboBoxText()
    for word in ("Portuguese", "Swahili"):
        fields["list"].append_text(word)
    fields["list"].set_active(0)
    box.add(fields["list"])
    w.add(box)
    w.connect("destroy", Gtk.main_quit)
    w.show_all()

    def command(fd, _):
        for line in os.read(fd, 4096).decode().split("\n"):
            if not line:
                continue
            word, _, rest = line.partition(" ")
            if word == "focus":
                fields[rest].grab_focus()
            elif word == "type":
                # As a typed letter reaches a field: inserted at the caret, which moves.
                entry = fields[rest[0] == "s" and "secret" or "plain"]
                at = entry.get_position()
                entry.insert_text(rest[2:], at)
                entry.set_position(at + 1)
        return True

    GLib.io_add_watch(os.open(fifo, os.O_RDWR | os.O_NONBLOCK), GLib.IO_IN, command)
    Gtk.main()


if sys.argv[1] == "form":
    form(sys.argv[2])
    sys.exit()

name, unit = sys.argv[2], sys.argv[3]
me = pwd.getpwnam(name)
RUN = f"/run/user/{me.pw_uid}"
AS = ["setpriv", f"--reuid={me.pw_uid}", f"--regid={me.pw_gid}", "--init-groups", "--", "env", "-i", "PATH=/usr/bin:/bin",
      f"XDG_RUNTIME_DIR={RUN}", f"DBUS_SESSION_BUS_ADDRESS=unix:path={RUN}/bus"]
LOG = f"{RUN}/speech-dispatcher/speech-dispatcher.log"
# The form stands in for the setup's program, so that it has the screen and the keyboard as that one does, and
# the screen draws and is not started again after 60 s.
HERE = "/run/g50-reader"
FIFO = f"{HERE}/orders"
PROGRAM = "/usr/libexec/rouge-setup/program"
UNIT_DROPIN = "/run/systemd/system/rouge-setup-first.service.d/g50-form.conf"
checks, seen = {}, {}


def own(*cmd, timeout=60):
    p = subprocess.run(AS + list(cmd), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout)
    return p.returncode, p.stdout.strip() or p.stderr.strip()


def ctl(*args):
    return own("systemctl", "--user", *args)


def shown(what, of=READER):
    return ctl("show", of, "-p", what, "--value")[1]


def until(what, seconds):
    start = time.monotonic()
    while time.monotonic() < start + seconds:
        if what():
            return round(time.monotonic() - start, 3)
        time.sleep(0.05)
    return None


def mine(programs):
    """The screen user's processes of these programs; a Python program goes by its script."""
    found = []
    for pid in filter(str.isdigit, os.listdir("/proc")):
        with contextlib.suppress(OSError):
            if os.stat(f"/proc/{pid}").st_uid != me.pw_uid:
                continue
            with open(f"/proc/{pid}/cmdline", "rb") as f:
                words = [os.path.basename(w).decode(errors="replace") for w in f.read().split(b"\0") if w]
            found += [w for w in words[:3] if w.startswith(programs)][:1]
    return sorted(found)


def readers():
    return mine(("orca",))


def nothing():
    return (not readers() and not mine(PROGRAMS) and shown("ActiveState") in ("inactive", "failed")
            and ctl("is-active", TARGET)[1] == "inactive")


def said():
    try:
        with open(LOG, errors="replace") as f:
            return [re.sub(r"<[^<>]*>", "", line.split(GIVEN, 1)[1]).strip() for line in f if GIVEN in line]
    except OSError:
        return []


def hear(pattern, since=0, seconds=20):
    return until(lambda: any(re.search(pattern, line, re.I) for line in said()[since:]), seconds)


def order(line):
    with contextlib.suppress(OSError):
        fd = os.open(FIFO, os.O_WRONLY | os.O_NONBLOCK)
        os.write(fd, f"{line}\n".encode())
        os.close(fd)


def put_dropin():
    with open("/usr/lib/systemd/user/speech-dispatcher.service") as f:
        line = next(l.strip() for l in f if l.startswith("ExecStart="))
    os.makedirs(os.path.dirname(DROPIN), exist_ok=True)
    with open(DROPIN, "w") as f:
        f.write(f"[Service]\nExecStart=\n{line} -l 5 -L %t/speech-dispatcher\n")
    ctl("daemon-reload")


def press():
    """The two keys: the voice and the reader, in one call. Seconds until the reader's first words."""
    since = len(said())
    began = time.monotonic()
    rc, out = ctl("start", TARGET, READER)
    if rc:
        raise OSError(f"start: {out}")
    started = round(time.monotonic() - began, 3)
    heard = hear(r"screen reader on", since, 60)
    return {"start returned": started, "first words": None if heard is None else round(time.monotonic() - began, 3)}


def cold():
    ctl("stop", TARGET)
    until(nothing, 15)
    subprocess.run(["sync"])
    with open("/proc/sys/vm/drop_caches", "w") as f:
        f.write("3\n")
    with contextlib.suppress(OSError):
        os.unlink(LOG)
    return press()


def memory():
    got = {}
    for label, of in (("reader", READER), ("accessibility bus", "at-spi-dbus-bus.service")):
        try:
            with open("/sys/fs/cgroup" + shown("ControlGroup", of) + "/memory.stat") as f:
                stat = dict(l.split() for l in f)
            got[label] = {k: int(stat[k]) >> 20 for k in ("anon", "file")} | {"all": int(shown("MemoryCurrent", of)) >> 20}
        except (OSError, ValueError, KeyError) as e:
            got[label] = str(e)
    return got


def compositor():
    return int(subprocess.run(["systemctl", "show", "-P", "MainPID", unit], capture_output=True, text=True).stdout or 0)


def greeter():
    rc, out = ctl("start", READER)
    time.sleep(3)
    seen["refused"] = {"rc": rc, "out": out[-200:], "state": shown("ActiveState"), "condition": shown("ConditionResult"),
                       "readers": readers()}
    checks["at the sign-in screen the reader's unit does not start"] = (
        shown("ActiveState") == "inactive" and shown("ConditionResult") == "no" and not readers())


def stand_in():
    """The setup's screen, started again with the form as its program."""
    os.makedirs(HERE, mode=0o755, exist_ok=True)
    shutil.copy(os.path.abspath(__file__), f"{HERE}/form.py")
    os.chmod(f"{HERE}/form.py", 0o644)
    with open(f"{HERE}/program", "w") as f:
        f.write(f"#!/bin/sh\nHOME={RUN} exec /usr/bin/python3 -I {HERE}/form.py form {FIFO}\n")
    os.chmod(f"{HERE}/program", 0o755)
    with contextlib.suppress(FileExistsError):
        os.mkfifo(FIFO)
    os.chown(FIFO, me.pw_uid, me.pw_gid)
    with open(f"/usr/lib/systemd/system/{unit}") as f:
        line = next(l.strip() for l in f if l.startswith("ExecStart=") and PROGRAM in l)
    os.makedirs(os.path.dirname(UNIT_DROPIN), exist_ok=True)
    with open(UNIT_DROPIN, "w") as f:
        f.write(f"[Service]\nExecStart=\n{line.replace(PROGRAM, HERE + '/program')}\n")
    subprocess.run(["systemctl", "daemon-reload"], check=True)
    subprocess.run(["systemctl", "restart", unit], check=True, timeout=120)
    time.sleep(5)


def setup():
    stand_in()
    area = "/var/lib/rouge/area"
    stamp = "/run/g50-stamp"
    open(stamp, "w").close()
    put_dropin()
    checks["before the keys no reader and nothing of sound runs"] = nothing()
    seen["press"] = [press()]
    checks["the keys bring the voice and the reader, which speaks"] = seen["press"][0]["first words"] is not None
    seen["press"] += [cold() for _ in range(2)]
    checks["its first words come within 30 s of the keys, also with cold caches"] = all(
        (r["first words"] or 99) < 30 for r in seen["press"])

    since = len(said())
    try:
        order("focus secret")
        time.sleep(1)
        order("focus plain")
        checks["a field of the form is read by its name"] = hear(r"your name", since) is not None
        for letter in PLAIN:
            order(f"type p {letter}")
            time.sleep(0.2)
        order("focus list")
        checks["a list is read with what is chosen in it"] = hear(r"portuguese", since) is not None
        order("focus plain")
        checks["what stands in a plain field is read"] = hear(PLAIN, since) is not None
        mark = len(said())
        order("focus secret")
        checks["the password's field is read as one"] = hear(r"password", mark) is not None
        for letter in MARKER:
            order(f"type s {letter}")
            time.sleep(0.7)
        # Away and back, so that the filled field is read again.
        order("focus plain")
        time.sleep(1)
        order("focus secret")
        time.sleep(4)
        lines = said()[since:]
        seen["said"] = lines[-40:]
        of_secret = said()[mark:]
        letters = [l for l in of_secret if MARKER in l.lower() or l.strip().lower() in set(MARKER)]
        checks["no letter of the password is said"] = not letters and not any(MARKER in l.lower() for l in lines)
        seen["password"] = {"lines": of_secret[-20:], "with a letter": letters}
        journal = subprocess.run(["journalctl", "-b", "--no-pager", "-o", "cat"], capture_output=True, text=True,
                                 errors="replace").stdout
        checks["the journal has nothing of the password"] = MARKER not in journal and len(journal) > 1000
        seen["memory"] = memory()
    except OSError as e:
        seen["form"] = str(e)

    wrote = subprocess.run(["find", area, "-newer", stamp, "-not", "-path", f"{area}/services/rouge-setup*"],
                           capture_output=True, text=True).stdout.split()
    seen["written"] = {"area": wrote[:10], "state": sorted(os.listdir(f"{RUN}/state")) if os.path.isdir(f"{RUN}/state") else None}
    checks["its settings stay in memory, under the user's run folder"] = (
        os.path.isdir(f"{RUN}/state/rouge-screen-reader")
        and not subprocess.run(["find", area, "-name", "rouge-screen-reader*"], capture_output=True, text=True).stdout)

    # Killed: it stays down (the compositor starts it again), and nothing of its processes stays.
    pid = int(shown("MainPID") or 0)
    if pid > 1:
        os.kill(pid, 9)
    time.sleep(2)
    seen["killed"] = {"pid": pid, "state": shown("ActiveState"), "readers": readers()}
    checks["a killed reader stays down and leaves no process"] = pid > 1 and seen["killed"]["state"] == "failed" and not readers()
    ctl("reset-failed", READER)
    press()
    ctl("stop", READER)
    time.sleep(1)
    checks["the compositor's stop of the reader's unit ends it"] = not readers() and shown("ActiveState") == "inactive"
    ctl("start", READER)
    ctl("stop", TARGET)
    checks["a stop of the voice ends the reader with it"] = until(nothing, 15) is not None

    press()
    pid = compositor()
    if pid > 1:
        os.kill(pid, 9)
    gone = until(nothing, 15)
    again = until(lambda: compositor() not in (0, pid), 30)
    time.sleep(3)
    seen["compositor"] = {"pid": pid, "gone after": gone, "back after": again, "readers": readers(), "voice": mine(PROGRAMS)}
    checks["when the compositor dies, neither reader nor voice stays"] = pid > 1 and gone is not None and nothing()


try:
    until(lambda: subprocess.run(["systemctl", "-q", "is-active", unit]).returncode == 0
          and ctl("show-environment")[0] == 0, 90)
    time.sleep(2)
    greeter() if name == "rouge-greeter" else setup()
except Exception as e:  # noqa: BLE001
    checks["the test ran to its end"] = False
    seen["error"] = f"{type(e).__name__}: {e} at {traceback.extract_tb(e.__traceback__)[-3:]}"
finally:
    ctl("stop", TARGET)
    for path in (DROPIN, UNIT_DROPIN):
        with contextlib.suppress(OSError):
            os.unlink(path)
    subprocess.run(["systemctl", "daemon-reload"])
print(json.dumps({"checks": checks, "seen": seen}))
