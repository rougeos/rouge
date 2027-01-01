"""integrity.py's test of the question that an app's first start waits for (task T1733)."""

import contextlib
import json
import os
import re
import tempfile
import time

__all__ = ["t_first_question"]

from integrity_lib import *  # noqa: E402,F401,F403
import vmtest  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
CEILING_DOC = os.path.join(HERE, "..", "docs", "flatpak-ceiling.md")


def keys(qsock, *steps):
    """Keys of the machine's own keyboard, each (its QEMU name, whether it goes down)."""
    import socket
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(30)
    s.connect(qsock)
    with contextlib.closing(s), s.makefile("rw") as f:
        f.readline()
        events = ({"execute": "input-send-event", "arguments": {"events": [{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": key}}}]}}
                  for key, down in steps)
        for c in ({"execute": "qmp_capabilities"}, *events):
            f.write(json.dumps(c) + "\n")
            f.flush()
            while not {"return", "error"} & json.loads(f.readline()).keys():
                pass
            time.sleep(0.04)


def strokes(names):
    return [(n, down) for n in names for down in (True, False)]


class Desk:
    """A person's desktop in the machine, read by first-question-guest.py and used from its keyboard and pointer."""

    def __init__(self, v, qsock, note):
        self.v, self.qsock, self.note = v, qsock, note

    def guest(self, *words, timeout=900):
        rc, out = self.v.run(f"python3 -I /run/g38/first-question-guest.py {' '.join(words)} 2>&1", timeout=timeout)
        return rc, out.replace("\r", "").strip()

    def must(self, *words):
        rc, out = self.guest(*words)
        if rc != 0:
            raise RuntimeError(f"{' '.join(words)}: {rc}: {out[-1500:]}")
        return out

    def state(self):
        out = ""
        try:
            _, out = self.guest("state", timeout=90)
            return json.loads(out.splitlines()[-1])
        except (vmtest.NotRead, ValueError, IndexError):
            return {"desktop": [], "question": None, "dock": {}, "windows": [], "launcher": {}, "apps": {}, "errors": [out[-300:]]}

    def until(self, is_so, seconds, what):
        """The first state of which IS_SO holds, or the last one, and whether it held; noted as WHAT."""
        t0 = time.time()
        while True:
            s = self.state()
            held = bool(is_so(s))
            if held or time.time() - t0 > seconds:
                self.note(f"{what}: {'yes' if held else 'NO'}, {time.time() - t0:.1f} s\n    {json.dumps(s)}")
                return s, held
            time.sleep(0.3)

    def is_ready(self, seconds=90):
        """The desktop is there, with the dock's item and the launcher kept for its key."""
        return self.until(lambda s: s["dock"] and (now := s["launcher"]) and now["surface"] and now["ready"] and not now["open"] and not now["waits"],
                          seconds, "the desktop is ready")[1]

    def from_launcher(self, name):
        """Command-Space, the app's name and Return."""
        self.is_ready(30)
        keys(self.qsock, ("meta_l", True), ("spc", True), ("spc", False), ("meta_l", False))
        _, is_open = self.until(lambda s: s["launcher"].get("open"), 15, f"the launcher is open for {name}")
        keys(self.qsock, *strokes(name.lower()))
        time.sleep(1)
        keys(self.qsock, *strokes(["ret"]))
        return is_open

    def press_at(self, s, place):
        press(self.qsock, *place, size=s["screen"])

    def from_dock(self, app):
        s = self.state()
        if app not in s["dock"]:
            self.note(f"{app} is not in the dock: {json.dumps(s)}")
            return False
        self.press_at(s, s["dock"][app])
        return True

    def asked(self, name, seconds=30):
        """The question is on the screen, and it is about that app."""
        return self.until(lambda s: s["question"] and name in s["question"]["says"] and "question-answer" in s["question"]["at"],
                          seconds, f"the question about {name}")

    def answer(self, button):
        """A press on one of the question's buttons, once a person has had the time to see it."""
        time.sleep(1.5)
        s = self.state()
        if not s["question"] or button not in s["question"]["at"]:
            self.note(f"no {button} to press")
            return False
        x, y, w, h = s["question"]["at"][button]
        self.press_at(s, (x + w / 2, y + h / 2))
        return True

    def opens(self, app, seconds=60, in_front=True):
        """Its window is there, in front with the keyboard. Also whether a question was seen until then and just after."""
        seen = []
        s, came = self.until(lambda s: seen.append(s["question"] is not None) or any(w["app"] == app and (w["focused"] or not in_front) for w in s["windows"]),
                             seconds, f"{app} has its window{' in front' if in_front else ''}")
        time.sleep(2)
        return s, came, any(seen) or self.state()["question"] is not None

    def is_gone(self, app, seconds=20):
        """Nothing of it runs, and still nothing 3 s later."""
        def gone(s):
            now = s["apps"].get(app)
            return now and not now["units"] and not now["processes"] and s["question"] is None and not any(w["app"] == app for w in s["windows"])
        held = self.until(gone, seconds, f"nothing of {app} runs")[1]
        time.sleep(3)
        return held and bool(gone(self.state()))

    def close(self, app):
        self.guest("close", app)
        return self.is_gone(app)


def last(s, app):
    return s["apps"].get(app, {}).get("last")


def starts(s, app):
    return s["apps"].get(app, {}).get("starts")


def t_first_question():
    """G38 (task T1733): the question at an app's first start, on the desktop
    as it ships, answered with the machine's own keyboard and pointer
    (os/tests/first-question-guest.py)."""
    title = "An app's first start asks once, on the desktop, and the start never hangs"
    crit = ("Five sandboxed apps that ask for the person's files and for notifications. With the question taken out by the "
            "line of os/docs/flatpak-ceiling.md, one of them (Walnut) is opened from the launcher with no question, and is left open over a "
            "restart of the computer, after which the image's own list counts. (1) From the launcher and from the dock: the question comes; "
            "Don't Open leaves no window, no unit and no process of the app, which never ran; Open (by Return for an app whose "
            "publisher is confirmed, else by the pointer) has its window in front with the keyboard; the next start asks nothing. "
            "An app whose publisher nobody confirmed has its switches off, and gets no files. (2) The desktop's program killed while "
            "the question stands: within 40 s the question is there again and Open opens the app, or the start has ended and the next one asks. "
            "(3) Walnut, used before the question was there: asked once, then it has its data and the person's files. (4) The same line on the running computer: "
            "an app that nobody was asked about opens with the files and no question; taken back, its next start asks. "
            "An app that comes back by itself is never asked about: Walnut after the restart is tried and does not start; after "
            "its yes and a sign-out it comes back")
    ev, checks, facts = [], {}, []
    t0 = time.time()

    def note(text):
        ev.append(f"[{time.time() - t0:.0f} s] {text}")
        print(ev[-1], flush=True)

    def check(name, held):
        checks[name] = bool(held)
        note(f"check {name}: {bool(held)}")

    with open(CEILING_DOC) as f:
        way_back = re.search(r"^sed .*mount --bind .*$", f.read(), re.M).group(0)
    undo = "umount /usr/share/rouge/flatpak/ceiling"
    walnut, papaya, fennel, ginger, quince = (f"org.rouge.{a}" for a in ("Test.Walnut", "Test.Papaya", "Test.Fennel", "Test.Ginger", "Ask.Quince"))
    qsock = os.path.join(tempfile.mkdtemp(prefix="g38-"), "qmp")
    v = vm(overlay("G38"), "G38", memory=6144,
           extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-device", "qemu-xhci", "-device", "usb-kbd",
                       "-device", "usb-tablet", "-qmp", f"unix:{qsock},server=on,wait=off"])
    d = Desk(v, qsock, note)

    def push():
        v.run("mkdir -p /run/g38 && chmod 755 /run/g38", check=True)
        for name in ("first-question-guest.py", "flatpak-repo.sh"):
            push_file(v, os.path.join(HERE, name), f"/run/g38/{name}")
        with tempfile.NamedTemporaryFile("w", suffix=".sh") as f:
            f.write(way_back + "\n")
            f.flush()
            push_file(v, f.name, "/run/g38/way-back.sh")
        v.run("chmod 644 /run/g38/*", check=True)

    def before_the_question():
        _, out = v.run("bash /run/g38/way-back.sh 2>&1; grep -c '^ask ' /usr/share/rouge/flatpak/ceiling")
        note(f"the way back: {way_back}\n    {out.strip()}")
        d.must("setup")
        d.must("sign-in")
        d.is_ready()
        d.from_launcher("Walnut")
        s, came, was_asked = d.opens(walnut)
        check("before: opened with the files and no question", came and not was_asked and last(s, walnut) == "files=yes data=none")
        v.run(f"echo mine > /home/g38/apps/{walnut}/data/kept && chown --reference=/home/g38/apps/{walnut}/data /home/g38/apps/{walnut}/data/kept", check=True)
        # The desktop writes what is open once a person has seen it.
        d.until(lambda s: any(w["app"] == walnut and w["seen"] for w in s["windows"]), 20, "its window was seen")
        time.sleep(3)

    def restart():
        mark = v.mark()
        v.send("\nvarlinkctl call /run/systemd/io.systemd.Login io.systemd.Shutdown.Reboot '{}'\n")
        if not relogin(v, mark, timeout=600):
            raise RuntimeError("no login after the restart")
        push()
        _, out = v.run("grep '^ask ' /usr/share/rouge/flatpak/ceiling")
        check("the image's own list asks", out.split() == ["ask", "files", "ask", "notifications", "ask", "reauthentication"])
        d.must("sign-in")
        d.is_ready()

    def used_before():
        tried = False
        end = time.time() + 40
        while time.time() < end and not tried:
            tried = f"{walnut} is not started: nobody can be asked" in d.guest("said")[1]
            time.sleep(1)
        check("after the restart: its return is tried, and nobody is asked", tried and d.is_gone(walnut))
        d.from_launcher("Walnut")
        s, came = d.asked("Walnut")
        screendump(qsock, "G38-question")
        check("used before: opened by hand, it is asked about", came)
        check("a confirmed publisher: both switches are on", came and s["question"]["on"] == ["question-files-switch", "question-notifications-switch"])
        time.sleep(1.5)
        keys(qsock, *strokes(["ret"]))
        s, came, _ = d.opens(walnut)
        check("used before: Return opens it in front, with its data and the files", came and last(s, walnut) == "files=yes data=mine")
        _, out = v.run("cat /home/g38/files/g38-mark")
        check("used before: the person's file is as it was", out.strip() == "the person's")
        closed = d.close(walnut)
        d.from_launcher("Walnut")
        s, came, was_asked = d.opens(walnut)
        check("used before: the second start asks nothing", closed and came and not was_asked and starts(s, walnut) == 3)
        d.close(walnut)

    def by(way, app, name, wants, start):
        """Don't Open, Open and a second start."""
        start()
        s, came = d.asked(name)
        screendump(qsock, f"G38-{way}")
        check(f"{way}: the question comes", came)
        check(f"{way}: its switches", came and s["question"]["on"] == wants["on"])
        d.answer("question-close")
        check(f"{way}: Don't Open leaves nothing running", d.is_gone(app) and starts(d.state(), app) == 0)
        start()
        _, came = d.asked(name)
        d.answer("question-answer")
        s, opened, _ = d.opens(app)
        check(f"{way}: asked again, Open opens it in front", came and opened and last(s, app) == wants["last"])
        closed = d.close(app)
        start()
        s, opened, was_asked = d.opens(app)
        check(f"{way}: the second start asks nothing", closed and opened and not was_asked and starts(s, app) == 2 and last(s, app) == wants["last"])
        d.close(app)

    def desktop_killed():
        d.from_launcher("Fennel")
        s, came = d.asked("Fennel")
        killed = json.loads(d.must("kill-desktop").splitlines()[-1])
        note(f"killed: {killed}")

        def is_back(s):
            return s["question"] and "Fennel" in s["question"]["says"] and s["desktop"] and not set(s["desktop"]) & set(killed)

        def has_ended(s):
            now = s["apps"].get(fennel)
            return now and not now["units"] and not now["processes"]
        s, ok = d.until(lambda s: is_back(s) or has_ended(s), 40, "the question is back, or the start has ended")
        way = "the question came back" if is_back(s) else "the start ended" if ok else "neither"
        screendump(qsock, "G38-killed")
        # An end without a word passes, but no person should meet it: it is said by itself, with its status.
        _, status = v.run(f"journalctl -b -o cat --no-pager _UID=$(id -u g38) | grep -a '{fennel}.*status=[0-9]' | tail -1")
        facts.append(f"after the desktop's program was killed: {way}" + (f", and nothing told the person ({status.strip() or 'no status found'})" if way == "the start ended" else ""))
        note(facts[-1])
        check("killed: the question comes back or the start ends", came and len(killed) == 1 and ok)
        if way == "the start ended":
            d.is_ready()
            d.from_launcher("Fennel")
            _, ok = d.asked("Fennel")
        d.answer("question-answer")
        s, opened, _ = d.opens(fennel, in_front=False)
        check("killed: then Open opens it", ok and opened and last(s, fennel) == "files=yes data=none")
        d.close(fennel)

    def back_after_sign_out():
        d.from_launcher("Walnut")
        s, came, _ = d.opens(walnut)
        d.until(lambda s: any(w["app"] == walnut and w["seen"] for w in s["windows"]), 20, "its window was seen")
        time.sleep(3)
        before = starts(s, walnut)
        d.must("sign-out")
        d.must("sign-in")
        s, back, was_asked = d.opens(walnut, 90, in_front=False)
        check("an app with an answer comes back by itself and is not asked about",
              came and back and not was_asked and starts(s, walnut) == before + 1 and last(s, walnut) == "files=yes data=mine")
        d.close(walnut)

    def the_way_back():
        rc, _ = v.run("bash /run/g38/way-back.sh 2>&1")
        d.from_launcher("Ginger")
        s, came, was_asked = d.opens(ginger)
        check("the way back: one line, and the next start asks nothing and has the files",
              rc == 0 and came and not was_asked and last(s, ginger) == "files=yes data=none")
        closed = d.close(ginger)
        rc, _ = v.run(undo)
        d.from_launcher("Ginger")
        _, came = d.asked("Ginger")
        check("the way back undone: the next start asks", closed and rc == 0 and came)
        d.answer("question-close")
        check("the way back undone: Don't Open leaves nothing running", d.is_gone(ginger))

    try:
        v.start()
        v.login(300)
        push()
        before_the_question()
        restart()
        both = {"on": ["question-files-switch", "question-notifications-switch"], "last": "files=yes data=none"}
        for step in (used_before,
                     lambda: by("launcher", papaya, "Papaya", both, lambda: d.from_launcher("Papaya")),
                     lambda: by("dock", quince, "Quince", {"on": [], "last": "files=no data=none"}, lambda: d.is_ready(30) and d.from_dock(quince)),
                     desktop_killed, back_after_sign_out, the_way_back):
            step()
        checks["ran to its end"] = True
    except (vmtest.Timeout, vmtest.NotRead, RuntimeError, LookupError, ValueError, TypeError, OSError) as e:
        note(f"the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        with contextlib.suppress(Exception):
            screendump(qsock, "G38-end")
        checks["ran to its end"] = False
    with contextlib.suppress(vmtest.Timeout, vmtest.NotRead, RuntimeError):
        note("starts that were not made:\n" + d.guest("said")[1][-3000:])
        _, out = v.run("journalctl -b -o short-monotonic --no-pager | grep -a 'questions\\]\\|rouge-permissions\\|rouge-answers\\|shell process' | tail -40 | cut -c1-300")
        note(f"the services and the desktop:\n{out}")
        v.poweroff()
    v.stop()
    record("G38", title, crit, bool(checks) and all(checks.values()), "\n".join(facts) + f"\nchecks: {json.dumps(checks, indent=1)}\nG38 took {time.time() - t0:.0f} s\n" + "\n".join(ev))
