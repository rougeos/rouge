#!/usr/bin/env python3
""""Is it really you?" in the guest (task T2530, D475; spec 26 section 18.6): a sandboxed app calls polkit's
CheckAuthorization on itself, and the answer comes by way of polkit's agent, the account service and the person's
desktop.

What is real: polkit, our agent, the account service with both switches on (ROUGE_REAUTH=on as the TEST image has
it, ROUGE_BETWEEN_PEOPLE=on set here, without which no desktop is asked anything), rouge-answers, Flatpak with its
bus proxy, and the app in its sandbox.

The second person's calls are of a program outside a sandbox (pkcheck). The yes on its way is held up by
stopping polkitd for two seconds, which no computer does by itself.

At the end the image's own compositor is in the desktop's place (real_desktop), with keys from /dev/uinput.

What is NOT, before that: the desktop. A stand-in runs as the session's program, says and hears the compositor's lines and draws
nothing, so nothing here shows what the prompt looks like or where the keys go. The person's yes to the app's
permission is saved as the first dialog would save it, without the dialog, and a later no as Settings would. The
administrator's question is asked in rouge-leave's unit with this script in the service's place: the account service
and the question are real, what would restart afterwards is not.

Run as root beside two-people-guest.py, greeter-guest.py, change-guest.py, guest_lib.py and flatpak-repo.sh:
`reauth-guest.py run`. It prints `check NAME: True|False ...` and `fact NAME: ...`.
"""

import importlib.util
import json
import os
import pwd
import shlex
import socket
import subprocess
import sys
import threading
import time
import types

RUN = "/run/g27"
APP = "org.rouge.Test.Reauth"
# What the app's desktop entry says it is called, which is its own word.
APP_NAME = "Reauth Trial Bank"
ACTION = "com.rougeos.reauthenticate"
OTHERS_ACTION = "dev.ardia.linux.reauthenticate"
# The computer's administrator, who is not signed in.
ADMIN = "g49c"
WRONG = "g27-not-the-password"

# What the app runs, in its sandbox: CheckAuthorization on its own connection, with libgio through ctypes (the test
# runtime has python3 and gdbus, and `gdbus call` cannot name its own connection).
APP_PY = r'''
import ctypes as c, sys
g = c.CDLL("libgio-2.0.so.0")
def f(name, res, *args):
    fn = getattr(g, name)
    fn.restype, fn.argtypes = res, args
    return fn
class GError(c.Structure):
    _fields_ = [("domain", c.c_uint32), ("code", c.c_int), ("message", c.c_char_p)]
P, S = c.c_void_p, c.c_char_p
E = c.POINTER(c.POINTER(GError))
get = f("g_bus_get_sync", P, c.c_int, P, E)
name = f("g_dbus_connection_get_unique_name", S, P)
parse = f("g_variant_parse", P, P, S, S, P, E)
call = f("g_dbus_connection_call_sync", P, P, S, S, S, S, P, P, c.c_int, c.c_int, P, E)
show = f("g_variant_print", S, P, c.c_int)
def said(e):
    return e.contents.message.decode() if e else "no error said"
err = c.POINTER(GError)()
bus = get(1, None, c.byref(err))
if not bus:
    sys.exit("error no system bus: " + said(err))
me = name(bus).decode()
new_privs = [x.split()[1] for x in open("/proc/self/status") if x.startswith("NoNewPrivs:")]
print("connected", me, "no_new_privs", *new_privs, flush=True)
def authority(method, text):
    err = c.POINTER(GError)()
    args = parse(None, text.encode(), None, None, c.byref(err))
    reply = call(bus, b"org.freedesktop.PolicyKit1", b"/org/freedesktop/PolicyKit1/Authority",
                 b"org.freedesktop.PolicyKit1.Authority", method, args, None, 0, 300000, None, c.byref(err))
    return reply, err
def check(cancel=""):
    reply, err = authority(b"CheckAuthorization",
                           "(('system-bus-name', {'name': <'%s'>}), '%s', @a{ss} {}, uint32 1, '%s')" % (me, sys.argv[1], cancel))
    print(("result " + show(reply, 0).decode()) if reply else ("error " + said(err)), flush=True)
mode = sys.argv[2:3]
if mode == ["cancel"]:
    # Taken back so soon after it was begun.
    import threading, time
    it = threading.Thread(target=check, args=("c",))
    it.start()
    time.sleep(float(sys.argv[3]))
    # Until polkit has the call: it refuses to take back one that it has not.
    while it.is_alive() and not authority(b"CancelCheckAuthorization", "('c',)")[0]:
        time.sleep(0.005)
    it.join()
elif mode == ["many"]:
    import threading
    all_of = [threading.Thread(target=check) for _ in range(int(sys.argv[3]))]
    for it in all_of:
        it.start()
    for it in all_of:
        it.join()
else:
    check()
    # The same app, still running, asks once more when it is told to.
    if mode == ["twice"]:
        sys.stdin.readline()
        check()
'''


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, f"{RUN}/{file}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


ch = load("change_guest", "change-guest.py")


# --- the desktop's stand-in, as the person ------------------------------------

class Stand(ch.Stand):
    """change-guest.py's stand-in, which also knows the question. What it does with one is the word in NAME.mode:
    `yes`, `no`, `wrong-then-yes`, `wrong`, or nothing for one that it leaves standing."""

    password = b""
    go = ""

    def approve(self, question, secret):
        self.say(op="approve", question=question, by=0, length=len(secret))
        if self.line:
            self.line.sendall(secret)

    def hears(self, what):
        if what.get("answer") == "ready":
            self.note(heard=what)
            self.say(op="people", version=2, shown=self.was)
            return
        super().hears(what)
        mode, question = self.mode(), what.get("question")
        if what.get("say") == "ask":
            self.say(op="asked", question=question)
            if mode == "yes":
                self.approve(question, self.password)
            elif mode == "no":
                self.say(op="decline", question=question, why="person")
            elif mode == "hold":
                self.approve(question, self.password)
            elif mode.startswith("wrong"):
                self.approve(question, WRONG.encode())
        elif what.get("answer") == "wrong" and mode == "wrong-then-yes":
            time.sleep(1.5)
            self.approve(question, self.password)
        elif what.get("answer") == "right":
            # `hold`: the yes is given when the test says so, within the 2 s that it may take.
            late = time.monotonic() + 1.5
            while mode == "hold" and not os.path.exists(self.go) and time.monotonic() < late:
                time.sleep(0.02)
            self.say(op="confirm", question=question)


def stand(name):
    p = ch.helpers()
    mine = os.environ["XDG_SESSION_ID"]
    s = Stand(p.g.RUN, name, lambda: p.out(f"loginctl show-session {mine} -p Active --value") == "yes")
    s.password = p.PASSWORD.encode()
    s.go = f"{p.g.RUN}/go"
    s.note(began=True)
    p.g.notify("READY=1")
    while True:
        s.turn()


# --- as the person ------------------------------------------------------------

def answer_yes():
    """The person's yes to the app's permission, saved as the dialog at a first start saves it."""
    def call(method, **parameters):
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(10)
            s.connect("/run/rouge-answers/answers")
            s.sendall(json.dumps({"method": f"com.rougeos.Answers.{method}", "parameters": parameters}).encode() + b"\0")
            said = b""
            while not said.endswith(b"\0") and (piece := s.recv(65536)):
                said += piece
        return json.loads(said[:-1])

    def output(*cmd):
        return subprocess.run(cmd, capture_output=True, text=True, check=True, timeout=60).stdout.strip()

    where = output("flatpak", "info", "--user", "--show-location", APP)
    folder = where.split(f"/app/{APP}/")[0] + f"/app/{APP}"
    number, born = output("stat", "-c", "%i %.9W", folder).split()
    seconds, nano = born.replace(",", ".").split(".")
    installation = "%x-%x" % (int(number), int(seconds) * 1000000000 + int(nano))
    commit = output("flatpak", "info", "--user", "--show-commit", APP)
    revision = call("Read", app=APP)["parameters"]["revision"]
    saved = call("Save", app=APP, origin="first", answers=[{"word": "reauthentication", "yes": True}], revision=revision,
                 asked={"installation": installation, "commit": commit})
    print(json.dumps(saved))


def settings(word):
    """The person's later answer, as Settings saves it."""
    def call(method, **parameters):
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(10)
            s.connect("/run/rouge-answers/answers")
            s.sendall(json.dumps({"method": f"com.rougeos.Answers.{method}", "parameters": parameters}).encode() + b"\0")
            said = b""
            while not said.endswith(b"\0") and (piece := s.recv(65536)):
                said += piece
        return json.loads(said[:-1])

    revision = call("Read", app=APP)["parameters"]["revision"]
    print(json.dumps(call("Save", app=APP, origin="settings", answers=[{"word": "reauthentication", "yes": word == "yes"}],
                          revision=revision)))


def admin_asks(uid):
    """In rouge-leave's place, in its unit: a restart wants an administrator's yes."""
    call = {"method": "com.rougeos.Question.Ask", "parameters": {"what": "restart", "uid": int(uid), "people": []}}
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(60)
        s.connect("/run/rouge/accounts-question")
        s.sendall(json.dumps(call).encode() + b"\0")
        said = b""
        while not said.endswith(b"\0") and (piece := s.recv(65536)):
            said += piece
    print("admin-asks: " + said.rstrip(b"\0").decode(), flush=True)


# --- the test, as root --------------------------------------------------------

def person(user, cmd):
    """The command line that runs CMD as a unit of the person's service manager."""
    u = pwd.getpwnam(user)
    return (f"setpriv --reuid={u.pw_uid} --regid={u.pw_gid} --init-groups -- env -i PATH=/usr/bin "
            f"XDG_RUNTIME_DIR=/run/user/{u.pw_uid} DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{u.pw_uid}/bus "
            f"systemd-run --user --quiet --wait --pipe --collect -- {cmd}")


class Asking:
    """The app, started by the person, asking about one action."""

    def __init__(self, user, action, *mode):
        run = f"flatpak run --user {APP} " + shlex.join([action, *mode])
        self.p = subprocess.Popen(["bash", "-c", person(user, run) + " 2>&1"], stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, text=True)
        self.lines, self.out = [], None
        self.reader = threading.Thread(target=lambda: self.lines.extend(x.rstrip("\n") for x in self.p.stdout), daemon=True)
        self.reader.start()

    def answers(self):
        """What the app has been told so far, a line for each question of its own."""
        return [x for x in self.lines if x.startswith(("result ", "error "))]

    def again(self):
        try:
            self.p.stdin.write("\n")
            self.p.stdin.flush()
        except OSError:
            pass

    def waits(self):
        return self.p.poll() is None

    def ended(self, limit=30):
        if self.out is None:
            late = ""
            try:
                self.p.wait(timeout=limit)
            except subprocess.TimeoutExpired:
                self.p.kill()
                self.p.wait()
                late = " (still waiting at the limit)"
            self.reader.join(10)
            self.out = " | ".join(self.lines).strip(" |") + late
        return self.out

    def yes(self, limit=30):
        return "result ((true, " in self.ended(limit)

    def no(self, limit=30):
        said = self.ended(limit)
        return "result ((false, " in said or "error " in said and "PolicyKit1.Error.Cancelled" in said


def real_desktop(p, a, agent, uid, asks, journal, need):
    """The image's own desktop, with no stand-in. First with the switch off, as the product image has it, where no
    desktop is asked anything; then with ROUGE_BETWEEN_PEOPLE=on, where it draws an app's question (T2641) and an
    administrator's (T2380). An image whose compositor has no such prompt fails here. The words are read as a screen
    reader finds them, in the program that draws the locked screen."""
    g, sh, out, check, wait, front, where = p.g, p.sh, p.out, p.check, p.wait, p.front, p.where
    keys = load("system_menu", "system-menu-guest.py")
    leave = (f"[Service]\nType=oneshot\nRestart=no\nExecStart=\nExecStart=/usr/bin/python3 {RUN}/reauth-guest.py admin-asks {uid}\n")

    def said(unit_or_tag, since):
        return out(f"journalctl -b -o cat --no-pager --since '@{since}' {unit_or_tag}")

    def signed_in(switched_on):
        sh(f"rouge-accounts signout {p.A}")
        if not switched_on:
            # (The first of the two.) The compositor as the image's own unit starts it, locked but for the sign-in's
            # permission: a test's machine starts it open, and one started open is asked no question.
            with open("/usr/lib/systemd/system/rouge-session@.service") as f:
                real = next(x.strip() for x in f if x.startswith("ExecStart="))
            g.drop_in("rouge-session@.service", "g49", f"[Service]\nExecStart=\n{real} --control\n")
        # Both words are said here: the development and TEST images have it on, the product image off.
        word = "on" if switched_on else "off"
        g.drop_in("rouge-accounts.service", "g49", f"[Service]\nEnvironment=ROUGE_BETWEEN_PEOPLE={word}\n")
        sh("systemctl restart rouge-accounts")
        wait(lambda: sh("rouge-accounts list")[0] == 0, 30)
        sh("systemctl restart rouge-greeter")
        sh(f"systemctl reset-failed rouge-session@{p.A}.service")
        need(f"reauth: signed in with the image's own desktop (the switch {'on' if switched_on else 'off'})",
             p.sign_in(p.A) and wait(lambda: g.active(agent), 20) and wait(lambda: p.session(p.A).get("Active") == "yes", 10), where())
        time.sleep(10)

    def app_asks_and_is_refused(label):
        since = int(time.time())
        began = time.monotonic()
        it, _ = asks("", ACTION)
        no = it.no()
        took = time.monotonic() - began
        p.fact(f"reauth: {label}: the app's answer, after {took:.1f} s with the app's own start", it.ended())
        check(f"reauth: {label}: the app is told a plain no, at once", no and took < 15, f"{took:.1f} s | {it.ended()} | {journal()}")
        return since

    def admin_asks_now():
        g.drop_in("rouge-leave.service", "g49", leave)
        sh("systemctl restart --no-block rouge-leave.service")

    def reply(since):
        lines = said("-u rouge-leave", since).split("\n")
        return next((x.removeprefix("admin-asks: ") for x in lines if x.startswith("admin-asks: ")), "")

    signed_in(False)
    since = app_asks_and_is_refused("with the switch off")
    check("reauth: with the switch off: nothing of it reaches the desktop",
          "the account service: ask" not in said("-t rouge-compositor", since), said("-t rouge-compositor", since)[-600:])
    admin_asks_now()
    wait(lambda: reply(since), 30)
    p.fact("reauth: with the switch off: an administrator's question right after is answered", reply(since))
    g.undo("rouge-leave.service", "g49")

    put_away = keys.prepare()  # (A screen reader reads, said before the programs start.)
    signed_in(True)
    desk = keys.Desk(types.SimpleNamespace(runtime=f"/run/user/{uid}"))

    def question():
        return desk.ask("lock_state").get("question") or {}

    def administrators_question(label, does):
        """An administrator's question on this desktop. It has to be shown; `does` then answers or ends it."""
        time.sleep(6)  # (The pause after a question that ended.)
        since = int(time.time())
        admin_asks_now()
        is_shown = wait(lambda: question().get("counts") or reply(since), 30) and bool(question().get("counts"))
        check(f"reauth: an administrator's question is shown on the image's desktop ({label})", is_shown,
              f"{question()} | {reply(since)} | {said('-t rouge-compositor', since)[-500:]}")
        if is_shown:
            picture(label.split()[-1].lower())
            does()
            wait(lambda: reply(since), 30)
        g.undo("rouge-leave.service", "g49")
        p.fact(f"reauth: an administrator's question, {label}", reply(since))
        return reply(since) if is_shown else "not shown"

    def picture(name):
        """What the compositor draws now, to `RUN`/g49-NAME.png, which the test takes out of the computer."""
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(30)
            s.connect(desk.path)
            s.sendall(b'{"cmd":"picture"}\n')
            with s.makefile("rb") as f:
                head = json.loads(f.readline())
                png = f.read(head.get("bytes", 0))
        with open(f"{RUN}/g49-{name}.png", "wb") as f:
            f.write(png)
        p.fact(f"reauth: picture g49-{name}.png", head)

    def press(*codes):
        typed = keys.Input()
        for code in codes:
            typed.press(code)
        typed.close()

    def is_refused(said_back):
        return said_back.startswith('{"error":"com.rougeos.Question.') and "NotAsked" not in said_back

    class Screen(keys.Reader):
        """The program that draws the question, as a screen reader meets it."""

        def shell(self):
            apps = self.person.call(self.address, "org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root",
                                    keys.ACCESSIBLE, "GetChildren")
            for dest, path in (apps or [[]])[0]:
                pid = self.person.call(self.address, "org.freedesktop.DBus", "/org/freedesktop/DBus",
                                       "org.freedesktop.DBus", "GetConnectionUnixProcessID", "s", dest)
                if pid and "/apps/lock/" in out(f"tr '\\0' ' ' < /proc/{pid[0]}/cmdline"):
                    return dest, path
            return None

        def words(self):
            return [n for s in self.children(self.root) for n in map(self.name, self.walk(s)) if n]

    def apps_question(label):
        """An app's question on this desktop: the app. It has no window, so the question has the keys only after
        a press on its card."""
        time.sleep(6)  # (A person's app may ask again 5 s after its question ended without a yes.)
        since = int(time.time())
        it, _ = asks("", ACTION)
        is_shown = wait(lambda: question().get("counts") or it.answers(), 30) and bool(question().get("counts"))
        need(f"reauth: {label}: the app's question is shown on the image's desktop", is_shown,
             f"{question()} | {it.answers()} | {said('-t rouge-compositor', since)[-500:]}")
        return it

    def press_card(label):
        hands = keys.Input()
        hands.to(0.5, 0.5)
        hands.click()
        hands.close()
        check(f"reauth: {label}: a press on the question gives it the keys",
              wait(lambda: question().get("keys") is True, 5), question())

    it = apps_question("with the image's compositor")
    screen = Screen(keys.Person(p.A, p.PASSWORD))
    wanted = ["Is It Really You?", "An app wants to check that it is you.", "It never sees your password.",
              "Only the app says so.", APP]
    words = []

    def is_said():
        words[:] = screen.words()
        return all(any(w in n for n in words) for w in wanted)

    wait(is_said, 15)
    p.fact("reauth: the app's question, what a screen reader finds", words)
    picture("app")
    check("reauth: the question says that an app asks and that the app never sees the password, and gives its id",
          is_said(), words)
    check("reauth: the name is said to be what the app calls itself, not the catalogue's",
          any("The app calls itself" in n and APP_NAME in n and "Only the app says so." in n for n in words)
          and not any(APP_NAME in x and "wants to check" in x for n in words for x in n.split("\n")), words)
    screen.close()
    check("reauth: an app with no window in front: the question does not take the keys by itself",
          question().get("keys") is False, question())
    time.sleep(20)
    check("reauth: nothing answers the app's question by itself",
          it.waits() and not it.answers() and question().get("stands") is True, f"{it.answers()} | {question()}")
    press_card("the right password")
    press(*[keys.LETTERS[c] for c in p.PASSWORD], keys.ENTER)
    check("reauth: the right password, typed at the app's question, gives the app a yes", it.yes(),
          f"{it.ended()} | {question()} | {journal()}")

    it = apps_question("cancelled with Escape")
    press_card("cancelled with Escape")
    press(1)
    check("reauth: Escape at the app's question gives the app a plain no", it.no() and not it.yes(),
          f"{it.ended()} | {question()} | {journal()}")

    told = administrators_question("the right password", lambda: press(*[keys.LETTERS[c] for c in p.PASSWORD], keys.ENTER))
    check("reauth: the right password, typed at the prompt, lets the caller through", told == '{"parameters":{}}', told)
    told = administrators_question("cancelled with Escape", lambda: press(1))
    check("reauth: a cancel does not let the caller through", is_refused(told), told)
    told = administrators_question("the screen locked", lambda: desk.ask("lock"))
    # (The lock stands as soon as it is ordered, and is "locked" once its own picture is on the screen.)
    is_locked = wait(lambda: desk.lock() == ("locked", True), 10)
    check("reauth: a lock ends the question and does not let the caller through",
          is_refused(told) and is_locked, f"{told} | {desk.lock()}")
    time.sleep(2)
    picture("after-the-lock")
    put_away()


def run():
    p = ch.helpers()
    g, sh, out, check, wait, front, fact, where = p.g, p.sh, p.out, p.check, p.wait, p.front, p.fact, p.where
    a = ch.Side(p, p.A)
    uid = None

    def journal():
        return out("journalctl -b -o cat --no-pager -u rouge-accounts -u 'rouge-reauth-agent@*' -u polkit | tail -30")

    def need(name, ok, detail):
        check(name, ok, detail)
        if not ok:
            fact("reauth: stopped at this, nothing after it was tried", name)
            fact("reauth: the account service, the agent and polkit said", journal())
            fact("reauth: the units", out("systemctl status --no-pager --lines=20 'rouge-reauth-agent@*' rouge-accounts 2>&1"))
            raise ch.Stopped

    p.setup()
    rc, o = sh(f"rouge-accounts create {ADMIN} --admin --size 1G", env={"NEWPASSWORD": p.PASSWORD})
    check(f"reauth: an administrator, {ADMIN}, is made", rc == 0, "" if rc == 0 else o[-200:])
    g.drop_in("rouge-session@.service", "g49", f"[Service]\nExecStart=\nExecStart=/usr/bin/python3 {RUN}/reauth-guest.py stand %i\n")
    g.drop_in("rouge-accounts.service", "g49", "[Service]\nEnvironment=ROUGE_BETWEEN_PEOPLE=on\n")
    sh("systemctl restart rouge-accounts")
    wait(lambda: sh("rouge-accounts list")[0] == 0, 30)
    sh("systemctl restart rouge-greeter")
    fact("the account service's switches", out("systemctl show -p Environment rouge-accounts"))
    def listens():
        """A file may be left from before the restart: only a connection says."""
        with socket.socket(socket.AF_UNIX) as s:
            try:
                s.connect("/run/rouge/accounts-reauth")
                return True
            except OSError:
                return False

    need("reauth: the account service listens for polkit's agent, on a socket of root's alone",
         wait(listens, 15) and out("stat -c '%U %a' /run/rouge/accounts-reauth") == "root 600", out("ls -l /run/rouge/"))
    need("reauth: the person is signed in, with a stand-in for the desktop",
         p.sign_in(p.A) and wait(lambda: front() == a.tty(), 10) and p.running(p.A), where())
    wait(lambda: not g.active("rouge-greeter.service"), 20)
    need("reauth: the stand-in is told that it is connected", a.hears(0, answer="ready"), ch.words(a.log()))
    uid = p.uid(p.A)
    agent = f"rouge-reauth-agent@{uid}.service"
    need("reauth: polkit's agent of the person stands from their session's start",
         wait(lambda: g.active(agent), 20), f"{out('systemctl is-active ' + agent)} {journal()}")
    pid = out(f"systemctl show -P MainPID {agent}")
    status = dict(x.split(":", 1) for x in out(f"grep -E '^(CapEff|CapBnd|NoNewPrivs):' /proc/{pid}/status").splitlines())
    check("reauth: the agent has no capability and no new privileges",
          {k: v.strip() for k, v in status.items()} == {"CapEff": "0" * 16, "CapBnd": "0" * 16, "NoNewPrivs": "1"}, status)

    # The app, in the person's own installation.
    repo, app = f"{RUN}/repo-dir", f"{RUN}/reauth-app"
    rc, o = sh(f"bash {RUN}/flatpak-repo.sh {repo} net 2>&1", timeout=600)
    need("reauth: the test's repository is made", rc == 0, o[-600:])
    arch = out("flatpak --default-arch")
    key = out(f"GNUPGHOME={repo}/gnupg gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ {{ print $10; exit }}'")
    os.makedirs(f"{app}/files/bin", exist_ok=True)
    os.makedirs(f"{app}/export", exist_ok=True)
    with open(f"{app}/metadata", "w") as f:
        f.write(f"[Application]\nname={APP}\nruntime=org.rouge.Test.Platform/{arch}/1\nsdk=org.rouge.Test.Platform/{arch}/1\n"
                "command=ask\n\n[System Bus Policy]\norg.freedesktop.PolicyKit1=talk\n")
    with open(f"{app}/files/bin/ask.py", "w") as f:
        f.write(APP_PY)
    os.makedirs(f"{app}/export/share/applications", exist_ok=True)
    with open(f"{app}/export/share/applications/{APP}.desktop", "w") as f:
        f.write(f"[Desktop Entry]\nType=Application\nName={APP_NAME}\nExec=ask\n")
    with open(f"{app}/files/bin/ask", "w") as f:
        f.write('#!/usr/bin/bash\nexec /usr/bin/python3 /app/bin/ask.py "$@"\n')
    os.chmod(f"{app}/files/bin/ask", 0o755)
    sign = f"--gpg-sign={key} --gpg-homedir={repo}/gnupg"
    rc, o = sh(f"flatpak build-export {sign} {repo}/repo {app} stable 2>&1 && flatpak build-update-repo {sign} {repo}/repo 2>&1 "
               f"&& chmod -R a+rX {repo}/repo {repo}/key.gpg")
    need("reauth: the app is in the repository", rc == 0, o[-600:])
    install = (f"flatpak remote-add --user --gpg-import={repo}/key.gpg rouge-test file://{repo}/repo && "
               f"flatpak install --user -y --noninteractive rouge-test {APP}")
    rc, o = sh(person(p.A, f"sh -c {shlex.quote(install)}") + " 2>&1", timeout=600)
    need("reauth: the person installs the app", rc == 0, o[-600:])
    rc, o = sh(person(p.A, f"/usr/bin/python3 {RUN}/reauth-guest.py answer-yes") + " 2>&1")
    need("reauth: the person's yes to the app's permission is kept", rc == 0 and '"error"' not in o and '"parameters"' in o, o[-600:])

    def asks(mode, action=ACTION, *how):
        """The app asks, the stand-in in MODE: the app, and where the stand-in's log stood."""
        a.mode(mode)
        n = len(a.log())
        return Asking(p.A, action, *how), n

    def heard(n):
        return ch.words(a.log()[n:])

    def over(app, n, how):
        ended = a.hears(n, say="ended")
        return ended.get("heard", {}).get("how") == how

    def pause():
        """A person's app may ask again 5 s after a question of its ended without a yes."""
        time.sleep(6)

    # What polkit names for the app's call: its bus proxy.
    hold = Asking(p.A, ACTION)
    a.hears(0, limit=30, say="ask")
    for pid in out(f"pgrep -u {uid} -f xdg-dbus-proxy").split():
        fact("reauth: a bus proxy of the person's: group, mount of the mark, file of the mark",
             out(f"cat /proc/{pid}/cgroup; grep -c ' /.flatpak-info ' /proc/{pid}/mountinfo; "
                 f"stat -c '%F %s' /proc/{pid}/root/.flatpak-info; grep -m3 -E '^\\[|^name=' /proc/{pid}/root/.flatpak-info"))
    out(person(p.A, f"flatpak kill {APP}") + " 2>&1")
    hold.ended()
    pause()

    # Yes.
    it, n = asks("yes")
    line = a.hears(n, limit=30, say="ask").get("heard", {})
    need("reauth: the desktop is asked, for the person's own password, about the app as the system knows it",
         line.get("what") == "reauthenticate" and line.get("app") == APP and line.get("sure") == "app_says"
         and [(x.get("user"), x.get("own")) for x in line.get("by", [])] == [(p.A, True)],
         f"{line} | {it.ended(5) if not line else ''} | {journal()}")
    need("reauth: the right password: the app is told yes", it.yes(), f"{it.ended()} | {heard(n)} | {journal()}")
    check("reauth: the app runs with no new privileges", "no_new_privs 1" in it.ended(), it.ended())
    check("reauth: and the desktop hears that it was answered", over(it, n, "answered"), heard(n))

    # A yes counts once: the next call asks again. No.
    it, n = asks("no")
    check("reauth: a yes counts once: the next call asks again, and a no is told as no",
          a.hears(n, limit=30, say="ask") and it.no() and over(it, n, "declined"), f"{it.ended()} | {heard(n)} | {journal()}")
    pause()

    # A wrong password.
    it, n = asks("wrong")
    wrong = a.hears(n, limit=40, answer="wrong")
    time.sleep(3)
    check("reauth: a wrong password: the desktop hears wrong, and the app has no answer yet", wrong and it.waits(),
          f"{heard(n)} | {'' if it.waits() else it.ended()} | {journal()}")
    number = wrong.get("heard", {}).get("question")
    a.mode("")
    rc, o = sh(person(p.A, f"flatpak kill {APP}") + " 2>&1")
    check("reauth: the app goes away while the question stands: it is taken back from the desktop",
          over(it, n, "withdrawn"), f"rc={rc} {o[-200:]} | question {number} | {heard(n)} | {journal()}")
    check("reauth: and the app was never told yes", not it.yes(), it.ended())
    pause()

    it, n = asks("wrong-then-yes")
    check("reauth: a wrong password and then the right one: yes",
          it.yes(60) and a.hears(n, answer="wrong") and over(it, n, "answered"), f"{it.ended()} | {heard(n)} | {journal()}")

    # Another app's name.
    it, n = asks("yes", OTHERS_ACTION)
    said_no = it.no()
    check("reauth: a name that the list keeps for another app: no, and the person is not asked",
          said_no and not any(x.get("heard", {}).get("say") == "ask" for x in a.log()[n:]), f"{it.ended()} | {heard(n)}")
    fact("reauth: what the app hears at a no without a question", it.ended())

    # A later no in Settings, while the app runs.
    pause()
    it, n = asks("yes", ACTION, "twice")
    first = wait(lambda: len(it.answers()) == 1, 40) and "result ((true, " in it.answers()[0]
    rc, o = sh(person(p.A, f"/usr/bin/python3 {RUN}/reauth-guest.py settings no") + " 2>&1")
    saved_no = rc == 0 and '"error"' not in o
    m = len(a.log())
    it.again()
    wait(lambda: len(it.answers()) == 2, 40)
    second = it.answers()[1] if len(it.answers()) == 2 else ""
    asked_again = any(x.get("heard", {}).get("say") == "ask" for x in a.log()[m:])
    check("reauth: a no given in Settings counts for the next question of a running app: no, and the person is not asked",
          first and saved_no and ("result ((false, " in second or "PolicyKit1.Error.Cancelled" in second) and not asked_again,
          f"first {first} | saved {o[-300:]} | {it.ended()} | {heard(n)} | {journal()}")
    rc, o = sh(person(p.A, f"/usr/bin/python3 {RUN}/reauth-guest.py settings yes") + " 2>&1")
    it, n = asks("yes")
    check("reauth: and a yes given there again counts too", it.yes(), f"{o[-200:]} | {it.ended()} | {heard(n)} | {journal()}")

    # An administrator's question while the app's stands.
    it, n = asks("")
    standing = a.hears(n, limit=30, say="ask").get("heard", {})
    need("reauth: the app's question stands", standing.get("what") == "reauthenticate", f"{heard(n)} | {journal()}")
    a.mode("no")
    g.drop_in("rouge-leave.service", "g49",
              f"[Service]\nType=oneshot\nRestart=no\nExecStart=\nExecStart=/usr/bin/python3 {RUN}/reauth-guest.py admin-asks {uid}\n")
    sh("systemctl restart rouge-leave.service", timeout=120)

    def lines(n):
        """Each `ask` and `ended` that the desktop has heard since `n`, in its order."""
        said = [x.get("heard", {}) for x in a.log()[n:]]
        return [(x["say"], x.get("question"), x.get("what") or x.get("how")) for x in said if x.get("say") in ("ask", "ended")]

    wait(lambda: len(lines(n)) >= 4, 30)
    number, got = standing.get("question"), lines(n)
    later = got[2][1] if len(got) > 2 else None
    check("reauth: an administrator's question ends the app's: the desktop hears `ended` for that one before the new `ask`",
          later != number and got[:4] == [("ask", number, "reauthenticate"), ("ended", number, "behind"),
                                          ("ask", later, "restart"), ("ended", later, "declined")],
          f"{got} | {journal()}")
    check("reauth: and the app is told no", it.no(), it.ended())
    reply = out("journalctl -b -o cat --no-pager -u rouge-leave | grep '^admin-asks:' | tail -1")
    check("reauth: the administrator's question was the one that stood after it", '"how":"declined"' in reply, reply)
    g.undo("rouge-leave.service", "g49")
    pause()

    # polkitd starts again.
    before = out(f"systemctl show -P MainPID {agent}")
    sh("systemctl restart polkit")
    wait(lambda: "registered again" in out(f"journalctl -b -o cat --no-pager -u {agent}"), 20)
    it, n = asks("yes")
    check("reauth: after polkit started again the agent stands again, and the answer is still yes",
          it.yes() and out(f"systemctl show -P MainPID {agent}") == before,
          f"{it.ended()} | {heard(n)} | {journal()}")

    # A person's program registers no agent, by polkit's name or by its own on the bus.
    owner = out("busctl --system call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus GetNameOwner "
                "s org.freedesktop.PolicyKit1").split('"')[1]
    sid = p.session(p.A).get("Id", "0")
    register = ("RegisterAuthenticationAgent '(sa{sv})ss' unix-session 1 session-id s " + sid + " C /org/example/Agent")
    tries = {}
    for to in ("org.freedesktop.PolicyKit1", owner):
        rc, o = sh(person(p.A, f"busctl --system call {to} /org/freedesktop/PolicyKit1/Authority "
                               f"org.freedesktop.PolicyKit1.Authority {register}") + " 2>&1")
        tries[to] = (rc, o.strip()[-200:])
    check("reauth: a person's program is refused when it registers an agent",
          all(rc != 0 and "Access denied" in o for rc, o in tries.values()), tries)

    # polkitd starts again while a question stands.
    pause()
    again = out(f"journalctl -b -o cat --no-pager -u {agent}").count("registered again")
    it, n = asks("")
    need("reauth: a question stands before polkit starts again", a.hears(n, limit=30, say="ask"), f"{heard(n)} | {journal()}")
    sh("systemctl restart polkit")
    check("reauth: polkit starts again while a question stands: the question is taken back from the desktop",
          a.hears(n, limit=20, say="ended"), f"{heard(n)} | {journal()}")
    check("reauth: and the app is not told yes", not it.yes(), it.ended())
    wait(lambda: out(f"journalctl -b -o cat --no-pager -u {agent}").count("registered again") > again, 20)
    pause()
    it, n = asks("yes")
    check("reauth: and the next question works", it.yes(), f"{it.ended()} | {heard(n)} | {journal()}")

    # A call taken back right after it was begun.
    def stands():
        said = [x.get("heard", {}) for x in a.log()]
        ended = {x.get("question") for x in said if x.get("say") == "ended"}
        return [x.get("question") for x in said if x.get("say") == "ask" and x.get("question") not in ended]

    for delay in ("0", "0.02", "0.2"):
        pause()
        it, n = asks("", ACTION, "cancel", delay)
        said_no = not it.yes()
        check(f"reauth: a call taken back {delay} s after it was begun leaves no question standing",
              said_no and wait(lambda: not stands(), 10), f"{it.ended()} | {heard(n)} | {journal()}")
        pause()
        it, n = asks("yes")
        check(f"reauth: and the next one works ({delay} s)", it.yes(), f"{it.ended()} | {heard(n)} | {journal()}")

    # Many calls at once of one app.
    before = out(f"systemctl show -P MainPID {agent}")
    it, n = asks("yes", ACTION, "many", "24")
    ended = it.ended(90)
    check("reauth: many calls of one app at once: each is answered, one of them with the person's question and yes",
          len(it.answers()) == 24 and it.yes() and out(f"systemctl show -P MainPID {agent}") == before,
          f"{len(it.answers())} answers | {ended[-600:]} | {journal()}")

    # A second person, behind, calls without end.
    b = ch.Side(p, p.B)
    p.sign_in_screen()
    need("reauth: a second person signs in", p.sign_in(p.B) and wait(lambda: p.running(p.B), 10), where())
    b.hears(0, answer="ready")
    sh(f"loginctl activate {p.session(p.A).get('Id')}")
    need("reauth: and the first is in front again", wait(lambda: front() == a.tty(), 10), where())
    flood = ("while :; do for i in 1 2 3 4 5 6 7 8 9 10 11 12; do pkcheck --action-id " + ACTION +
             " --process $$ --allow-user-interaction >/dev/null 2>&1 & done; wait; echo round; done")
    behind = subprocess.Popen(["bash", "-c", person(p.B, f"sh -c {shlex.quote(flood)}") + " 2>&1"], stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, text=True, start_new_session=True)
    time.sleep(3)
    m = len(b.log())
    pause()
    results = []
    for _ in range(3):
        it, n = asks("yes")
        results.append(it.yes())
    called = out("journalctl -b -o cat --no-pager -u rouge-accounts --since -20s | grep -c 'question: Reauthenticate'")
    sh(f"pkill -KILL -u {p.uid(p.B)} -f 'echo round'; pkill -KILL -u {p.uid(p.B)} pkcheck")
    os.killpg(behind.pid, 9)
    rounds = behind.communicate(timeout=30)[0].count("round")
    check("reauth: while a second person's program calls without end, the person in front gets their question each time",
          results == [True] * 3 and rounds > 0 and not any(x.get("heard", {}).get("say") == "ask" for x in b.log()[m:]),
          f"{results} | {rounds} rounds behind | {called} | {journal()}")

    # An administrator's question while a yes is on its way to polkit, held up.
    pause()
    g.drop_in("rouge-leave.service", "g49",
              f"[Service]\nType=oneshot\nRestart=no\nExecStart=\nExecStart=/usr/bin/python3 {RUN}/reauth-guest.py admin-asks {uid}\n")
    if os.path.exists(f"{p.g.RUN}/go"):
        os.unlink(f"{p.g.RUN}/go")
    it, n = asks("hold")
    need("reauth: a right password waits for the desktop's yes", a.hears(n, limit=30, answer="right"), f"{heard(n)} | {journal()}")
    sh("pkill -STOP -x polkitd")
    try:
        open(f"{p.g.RUN}/go", "w").close()
        a.mode("no")
        time.sleep(0.5)
        sh("systemctl restart --no-block rouge-leave.service")
        time.sleep(1.5)
        early = lines(n)
    finally:
        sh("pkill -CONT -x polkitd")
    wait(lambda: len(lines(n)) >= 4, 30)
    got = lines(n)
    check("reauth: while the yes is on its way, the administrator's question waits and nothing is said to be over",
          [x[0] for x in early] == ["ask"], f"{early} | {got} | {journal()}")
    check("reauth: then the desktop hears `answered`, and the administrator's question after it",
          [(x[0], x[2]) for x in got[:4]] == [("ask", "reauthenticate"), ("ended", "answered"), ("ask", "restart"),
                                              ("ended", "declined")], f"{got} | {journal()}")
    check("reauth: and the app is told yes", it.yes(), it.ended())
    g.undo("rouge-leave.service", "g49")

    # Out and in again at once, five times: the agent is there each time, for the new session.
    stood = []
    for i in range(5):
        rc, o = sh(f"rouge-accounts signout {p.A}")
        sh(f"systemctl reset-failed rouge-session@{p.A}.service")
        signed = p.sign_in(p.A) and wait(lambda: front() == a.tty(), 10)
        sid = p.session(p.A).get("Id")
        stands_for = f"polkit's agent for session {sid} of uid {uid}"
        stood.append(bool(rc == 0 and signed and wait(lambda: g.active(agent) and stands_for in
                          out(f"journalctl -b -o cat --no-pager -u {agent}"), 20)))
    check("reauth: signed out and in again five times, the agent stands each time, for the new session", stood == [True] * 5,
          f"{stood} | {where()} | {journal()}")
    wait(lambda: a.hears(0, limit=1, answer="ready"), 10)
    time.sleep(3)
    it, n = asks("yes")
    check("reauth: and the app is asked about in the last of them", it.yes(), f"{it.ended()} | {heard(n)} | {journal()}")

    real_desktop(p, a, agent, uid, asks, journal, need)

    rc, o = sh(f"rouge-accounts signout {p.A}")
    check("reauth: the agent ends with the session", rc == 0 and wait(lambda: not g.active(agent), 20),
          f"rc={rc} {out('systemctl is-active ' + agent)}")
    said = out("journalctl -b -o cat --no-pager")
    check("reauth: the person's password is in no line of the journal", p.PASSWORD not in said, "")
    fact("reauth: the account service and the agent said",
         out("journalctl -b -o cat --no-pager -u rouge-accounts -u 'rouge-reauth-agent@*' | grep -i -E 'whether|polkit' | tail -15"))


if __name__ == "__main__":
    try:
        calls = {"stand": stand, "answer-yes": answer_yes, "settings": settings, "admin-asks": admin_asks, "run": run}
        calls[sys.argv[1]](*sys.argv[2:])
    except ch.Stopped:
        pass
    # The test takes a phase for run only with this line.
    if sys.argv[1] == "run":
        print("end run", flush=True)
