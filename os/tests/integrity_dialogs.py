"""integrity.py's test of the file dialogs that Files shows for another app (T2950), G53: in a signed-in person's
session, an app in a sandbox and a program outside one ask the portal, the dialog is worked with the machine's
keyboard, and what came of it is read from the portal's answer and from the disk (os/tests/dialogs-guest.py)."""
import json
import os
import re
import shlex
import time

__all__ = ["t_file_dialogs"]

from integrity_lib import *  # noqa: E402,F401,F403
import vmtest  # noqa: E402

USER, FOLDER = "g53", "/run/g53"
# The longest an app may wait to hear that its dialog is gone (the service's own bound, D504).
BOUND = 30
title = "An app's Open and Save are answered by Files: in a sandbox and outside one (TEST image)"
crit = ("os/tests/dialogs-guest.py, in a signed-in person's session: the tests' Flatpak app, which by itself reaches none of the "
        "person's files, and a program outside any sandbox ask the portal for a file or a folder; the dialog that Files shows is "
        "found through the accessibility tree and worked with the machine's keyboard; each row is judged by the portal's answer and "
        "by the bytes on the disk. One file and several are read; a new name is saved and an old file is replaced after the "
        "question; a folder is chosen with what is in it; Home itself and a hidden folder of Home are not given; of files with mixed "
        "rights only those that may be written are, and none with Allow changes off; Cancel answers 1; with Files ended or standing "
        "still the app hears 2 within 30 s; the sandboxed app that was given a folder does not reach the one beside it. A sandboxed "
        "app alone has the choice Allow changes")


class Ended(Exception):
    pass


def t_file_dialogs():
    """G53 (task T2950)."""
    here = os.path.dirname(os.path.abspath(__file__))
    password = f"g53-{os.urandom(6).hex()}"
    qsock = os.path.join(A.work, "g53-qmp.sock")
    v = vm(overlay("G53"), "G53", memory=3072, extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800",
                                              "-qmp", f"unix:{qsock},server=on,wait=off"])
    ev, checks, t0 = [], {}, time.time()

    def judged(row, ok, detail=""):
        checks[row] = bool(ok) and checks.get(row, True)
        line = f"--- [{time.time() - t0:.0f} s] {row}: {'yes' if ok else 'NO'} {detail}"
        ev.append(line)
        print(line, flush=True)
        return ok

    def guest(command, *args, limit=120):
        words = " ".join(shlex.quote(str(a)) for a in (command, USER, *args))
        rc, out = v.run(f"python3 -I {FOLDER}/dialogs-guest.py {words} 2>&1", timeout=limit)
        lines = [line for line in out.replace("\r", "").splitlines() if line.strip()]
        return lines[-1] if lines else f"rc={rc}"

    try:
        v.start()
        v.login(300)
        if v.run("test -e /usr/lib/systemd/user/rouge-portal.service")[0] != 0:
            v.poweroff()
            record("G53", title, crit, "recorded", "this image has no portal service")
            return
        v.run(f"mkdir -p {FOLDER}/out && chmod 755 {FOLDER} && chmod 1777 {FOLDER}/out", check=True)
        for name in ("dialogs-guest.py", "flatpak-repo.sh"):
            push_file(v, os.path.join(here, name), f"{FOLDER}/{name}")
        v.run(f"chmod 644 {FOLDER}/*.py {FOLDER}/*.sh", check=True)
        v.run(f"NEWPASSWORD={password} rouge-accounts create {USER} --size 2G", check=True)
        (rc_in, o_in), (rc_st, o_st) = sign_in_to_desktop(v, qsock, USER, password, FOLDER)
        ev.append(f"--- sign in (rc {rc_in}): {o_in}\n--- start (rc {rc_st}): {o_st}")
        if rc_in != 0 or rc_st != 0:
            raise Ended("the session did not start")
        # A screen reader reads: the programs started from here on say what they show.
        ev.append(f"--- a screen reader reads: {guest('reads')}")
        guest("files", "restart")
        _, out = v.run(f"python3 -I {FOLDER}/dialogs-guest.py setup {USER} 2>&1", timeout=1800)
        out = out.replace("\r", "")
        for n, ok in re.findall(r"^check (.+?): (True|False)$", out, re.M):
            judged(n, ok == "True")
        if "end setup" not in out or not all(checks.values()):
            ev.append(out[-3000:])
            raise Ended("the setup did not come to its end")
        guest("clear")
        Rows(v, guest, judged, checks).run()
        checks["ran to its end"] = True
        v.poweroff()
    except (vmtest.Timeout, RuntimeError, IndexError, OSError, Ended) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{guest_tail(v)}")
        checks["ran to its end"] = False
    finally:
        v.stop()
    ev.insert(0, f"--- G53 took {time.time() - t0:.0f} s")
    record("G53", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(ev))


def guest_tail(v):
    try:
        return tail(v).replace("\r", "")
    except (vmtest.Timeout, RuntimeError, OSError):
        return ""


class Rows:
    """The rows, each once from the sandboxed app and once from a program outside a sandbox."""

    def __init__(self, v, guest, judged, checks):
        self.v, self.guest, self.judged, self.checks = v, guest, judged, checks
        self.asked = 0
        self.home = f"/home/{USER}/files"

    # --- the machine's keyboard ---

    def keys(self, *codes):
        """The keys go down in their order and come up in the other."""
        for down, order in ((True, codes), (False, codes[::-1])):
            self.v.qmp("input-send-event",
                       events=[{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": c}}} for c in order])
            time.sleep(0.03)

    def typed(self, words):
        for c in words:
            self.keys({" ": "spc", "-": "minus", ".": "dot"}.get(c, c))

    # --- what is on the screen ---

    def see(self, name, what, limit=20):
        return self.guest("tree", "wait", name, what, limit, limit=limit + 120) == "yes"

    def must(self, ok, words):
        if not ok:
            raise Ended(words)

    def select(self, name):
        """The list's selection is put on the row of that name by the arrow keys."""
        row = f"^{name} "
        self.must(self.see(row, "there"), f"no row {name}")
        for key in ["down"] * 12 + ["up"] * 12:
            if self.see(row, "selected", 1):
                return
            self.keys(key)
        raise Ended(f"the keys do not select {name}")

    def extend(self, name):
        self.keys("shift", "down")
        self.must(self.see(f"^{name} ", "selected", 10), f"Shift and Down did not take {name} too")

    # --- a request ---

    def ask(self, where, method, **options):
        """The app asks, and the dialog is there with the keyboard."""
        self.asked += 1
        self.token = f"t{self.asked}"
        self.where = where
        options.setdefault("current_folder", f"{self.home}/g53")
        job = json.dumps({"token": self.token, "method": method, "options": options,
                          "elsewhere": [f"{self.home}/g53/beside/secret.txt"]})
        said = self.guest("ask", self.token, where, job, limit=200)
        self.must(said == "asked", f"the call: {said}")

    def shown(self):
        self.must(self.see("Cancel", "there", 30), "no dialog within 30 s")
        self.must(self.see("*", "focused", 10), "the dialog has no keyboard")

    def answer(self, limit=40):
        got = self.guest("answer", self.token, limit, limit=limit + 60)
        try:
            return json.loads(got)
        except ValueError:
            return {"words": got}

    def chosen(self, names):
        """The answer of 0 with one address for each of `names`, below g53; what the app then did with each."""
        got = self.answer()
        self.must(got.get("code") == 0, f"the answer: {json.dumps(got)[:600]}")
        real = [f"{self.home}/g53/{n}" for n in names]
        if self.where == "host":
            self.must(sorted(got["uris"]) == sorted(real), f"the addresses: {got['uris']}")
        else:
            self.must(sorted(os.path.basename(u) for u in got["uris"]) == sorted(os.path.basename(n) for n in names)
                      and all("/doc/" in u and not u.startswith(self.home) for u in got["uris"]),
                      f"the addresses: {got['uris']}")
        return {os.path.basename(x["path"]): x for x in got["did"]}

    def disk(self, name):
        try:
            return json.loads(self.guest("disk", name))
        except ValueError:
            return "?"

    def canceled(self):
        got = self.answer()
        self.must(got.get("code") == 1 and got.get("uris") == [], f"the answer: {json.dumps(got)[:600]}")

    def choose_is_off(self):
        self.must(self.see("Choose Folder|Choose This Folder", "disabled", 10), "the button that chooses is not off")

    # --- the rows ---

    def one(self, where):
        self.ask(where, "OpenFile")
        self.shown()
        if where == "host":
            self.must(self.see("*Allow changes", "gone", 0), "a program outside a sandbox is offered Allow changes")
        self.select("one.txt")
        before = self.disk("g53/one.txt")
        self.keys("ret")
        did = self.chosen(["one.txt"])
        self.must(did["one.txt"]["read"] == {"ok": True, "said": before}, f"read: {did}")
        self.must(self.disk("g53/one.txt") == before + self.token + "\n", "what the app wrote is not in the file")

    def several(self, where):
        self.ask(where, "OpenFile", multiple=True)
        self.shown()
        self.select("pear.txt")
        self.extend("plum.txt")
        self.extend("quince.txt")
        names = ["pear.txt", "plum.txt", "quince.txt"]
        before = {n: self.disk(f"g53/{n}") for n in names}
        self.keys("ret")
        did = self.chosen(names)
        self.must(all(did[n]["read"] == {"ok": True, "said": before[n]} for n in names), f"read: {did}")

    def save_name(self, where, name):
        self.ask(where, "SaveFile", current_name="suggested.txt")
        self.shown()
        self.must(self.see("Save As", "focused", 10), "the name has not the keyboard")
        self.keys("ctrl", "a")
        self.typed(name)
        self.must(self.guest("tree", "text", "Save As", name, 10) == "yes", "the typed name is not in the field")

    def new(self, where):
        name = f"new-{where}.txt"
        self.must(self.disk(f"g53/{name}") is None, "there before")
        self.save_name(where, name)
        self.keys("ret")
        did = self.chosen([name])
        self.must(did[name]["write"]["ok"], f"write: {did}")
        self.must(self.disk(f"g53/{name}") == self.token + "\n", "the bytes on the disk are not the app's")
        self.must(self.disk("g53/suggested.txt") is None, "the suggested name is on the disk")

    def asks_to_replace(self, words):
        """The question is there and has the keyboard, and no button of it is the one that Return presses (T3097)."""
        self.must(self.see("Replace", "there", 10), words)
        end = time.monotonic() + 10
        while self.see("Save As", "focused", 0):
            self.must(time.monotonic() < end, "the name keeps the keyboard under the question")
        self.must(not self.see("Cancel|Replace", "focused", 1), "the question begins on a button")

    def over(self, where):
        name = f"over-{where}.txt"
        self.ask(where, "SaveFile", current_name=name)
        self.shown()
        self.must(self.see("Save As", "focused", 10), "the name has not the keyboard")
        self.keys("ret")
        self.asks_to_replace("no question before a file is replaced")
        self.keys("ret")
        self.must("answered" not in self.answer(2) and self.disk(f"g53/{name}") == "old contents\n",
                  "Return at the question answered the app or changed the file")
        self.must(self.see("Replace", "there", 0), "Return closes the question")
        self.keys("esc")
        self.must(self.see("Replace", "gone", 10), "Escape does not close the question")
        self.must("answered" not in self.answer(2) and self.disk(f"g53/{name}") == "old contents\n",
                  "Escape at the question answered the app or changed the file")
        self.must(self.see("Save As", "focused", 10), "the name has not the keyboard again")
        self.keys("ret")
        self.asks_to_replace("no question the second time")
        self.keys("tab")
        self.must(self.see("Cancel", "focused", 10), "Tab does not reach Cancel")
        self.keys("tab")
        self.must(self.see("Replace", "focused", 10), "Tab does not reach Replace")
        self.keys("spc")
        did = self.chosen([name])
        self.must(did[name]["write"]["ok"], f"write: {did}")
        self.must(self.disk(f"g53/{name}") == self.token + "\n", "the file is not replaced by the app's bytes")

    def folder(self, where):
        self.ask(where, "OpenFile", directory=True)
        self.shown()
        self.select("give")
        self.keys("ret")
        did = self.chosen(["give"])["give"]
        self.must(did["list"]["ok"] and "inside.txt" in did["list"]["said"]
                  and did["inside"] == {"ok": True, "said": "inside\n"} and did["new"]["ok"], f"in the folder: {did}")
        self.must(self.disk(f"g53/give/new-{self.token}") == self.token + "\n", "the new file is not on the disk")
        return did

    def beside(self, where):
        """Only the sandboxed app: what is beside the folder it was given."""
        did = self.folder(where)
        got = self.answer()
        self.must(not did["beside"][0]["ok"] and not got["elsewhere"][f"{self.home}/g53/beside/secret.txt"]["ok"],
                  f"beside the folder it was given: {did['beside']}, {got['elsewhere']}")

    def home_itself(self, where):
        self.ask(where, "OpenFile", directory=True, current_folder=self.home)
        self.shown()
        self.must(self.see("^g53 ", "there"), "Home is not listed")
        self.choose_is_off()
        self.keys("ret")
        self.must("answered" not in self.answer(3), "Return at Home answered the app")
        self.keys("esc")
        self.canceled()

    def hidden(self, where):
        # Selected in Home; then the dialog asked for in it, and a folder in it.
        self.ask(where, "OpenFile", directory=True, current_folder=self.home)
        self.shown()
        self.select(".g53hidden")
        self.choose_is_off()
        self.keys("esc")
        self.canceled()
        self.must(self.see("Cancel", "gone", 10), "the dialog stays")
        self.ask(where, "OpenFile", directory=True, current_folder=f"{self.home}/.g53hidden")
        self.shown()
        self.must(self.see("^sub ", "there"), "the hidden folder is not listed")
        self.choose_is_off()
        self.select("sub")
        self.choose_is_off()
        self.keys("esc")
        self.canceled()

    def mixed(self, where, allows):
        self.ask(where, "OpenFile", multiple=True, current_folder=f"{self.home}/g53/mixed")
        self.shown()
        self.select("ro.txt")
        self.extend("rw.txt")
        before = self.disk("g53/mixed/rw.txt")
        if where == "sandbox":
            self.must(self.see("*Allow changes", "checked", 10), "Allow changes is not offered, and on")
            if not allows:
                for _ in range(12):
                    if self.see("*Allow changes", "focused", 0):
                        break
                    self.keys("tab")
                    self.see("*Allow changes", "focused", 1)
                self.must(self.see("*Allow changes", "focused", 0), "Tab does not reach Allow changes")
                self.keys("spc")
                self.must(self.see("*Allow changes", "unchecked", 10), "Allow changes stays on")
        self.keys("ret")
        got = self.answer()
        self.must(got.get("code") == 0 and len(got.get("uris", [])) == 2, f"the answer: {json.dumps(got)[:600]}")
        did = {os.path.basename(x["path"]): x for x in got["did"]}
        self.must(did["ro.txt"]["read"]["ok"] and did["rw.txt"]["read"]["ok"], f"read: {did}")
        self.must(not did["ro.txt"]["write"]["ok"] and self.disk("g53/mixed/ro.txt") == "may not\n",
                  f"the file that may not be written: {did['ro.txt']}")
        self.must(did["rw.txt"]["write"]["ok"] == allows
                  and self.disk("g53/mixed/rw.txt") == (before + self.token + "\n" if allows else before),
                  f"the file that may be written, with Allow changes {allows}: {did['rw.txt']}")

    def cancel(self, where):
        self.ask(where, "OpenFile")
        self.shown()
        self.select("one.txt")
        self.keys("esc")
        self.canceled()
        self.must(self.see("Cancel", "gone", 10), "the dialog stays")
        self.ask(where, "SaveFile", current_name=f"canceled-{where}.txt")
        self.shown()
        self.keys("esc")
        self.canceled()
        self.must(self.disk(f"g53/canceled-{where}.txt") is None, "a canceled save left a file")

    def ending(self, where, how):
        """Files killed, or standing still, with the dialog up: the app hears 2 within the bound."""
        self.ask(where, "OpenFile")
        self.shown()
        self.must(self.guest("files", how).startswith("rc=0"), f"could not {how} Files")
        began = time.time()
        try:
            got = self.answer(BOUND + 10)
            took = time.time() - began
        finally:
            if how == "stop":
                self.guest("files", "go")
        self.must(got.get("code") == 2 and got.get("uris") == [] and took <= BOUND,
                  f"after {took:.0f} s: {json.dumps(got)[:400]}")
        self.judged(f"{where}: with Files {how}, heard within {BOUND} s", True, f"({took:.1f} s)")

    def run(self):
        rows = [("1 open one file", self.one), ("2 open several files", self.several), ("3 save under a new name", self.new),
                ("4 save over a file", self.over), ("5 choose a folder", self.folder), ("6 Home itself is refused", self.home_itself),
                ("7 a hidden folder of Home is refused", self.hidden),
                ("8 files of mixed rights, Allow changes on", lambda w: self.mixed(w, True)),
                ("9 Cancel", self.cancel), ("10 Files ended", lambda w: self.ending(w, "kill")),
                ("10 Files standing still", lambda w: self.ending(w, "stop"))]
        for where in ("sandbox", "host"):
            for row, do in rows:
                self.one_row(f"{where}: {row}", do, where)
        self.one_row("sandbox: 8 files of mixed rights, Allow changes off", lambda w: self.mixed(w, False), "sandbox")
        self.one_row("sandbox: 11 given a folder, not the one beside it", self.beside, "sandbox")

    def one_row(self, name, do, where):
        try:
            do(where)
            self.judged(name, True)
        except (Ended, KeyError, TypeError) as e:
            self.judged(name, False, f"{type(e).__name__}: {e}")
        # No dialog is left for the next row: Escape, and where that does not close it, Files is ended.
        if not self.see("Cancel", "gone", 3):
            self.keys("esc")
            self.keys("esc")
            if not self.see("Cancel", "gone", 5):
                self.guest("files", "kill")
