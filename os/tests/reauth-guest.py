#!/usr/bin/env python3
""""Is it really you?" in the guest (task T2530, D475; spec 26 section 18.6): a sandboxed app calls polkit's
CheckAuthorization on itself, and the answer comes by way of polkit's agent, the account service and the person's
desktop.

What is real: polkit, our agent, the account service with both switches on (ROUGE_REAUTH=on as the TEST image has
it, ROUGE_BETWEEN_PEOPLE=on set here, without which no desktop is asked anything), rouge-answers, Flatpak with its
bus proxy, and the app in its sandbox.

What is NOT: the desktop. A stand-in runs as the session's program, says and hears the compositor's lines and draws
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

RUN = "/run/g27"
APP = "org.rouge.Test.Reauth"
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
text = "(('system-bus-name', {'name': <'%s'>}), '%s', @a{ss} {}, uint32 1, '')" % (me, sys.argv[1])
def check():
    err = c.POINTER(GError)()
    args = parse(None, text.encode(), None, None, c.byref(err))
    reply = call(bus, b"org.freedesktop.PolicyKit1", b"/org/freedesktop/PolicyKit1/Authority",
                 b"org.freedesktop.PolicyKit1.Authority", b"CheckAuthorization", args, None, 0, 300000, None, c.byref(err))
    print(("result " + show(reply, 0).decode()) if reply else ("error " + said(err)), flush=True)
check()
# The same app, still running, asks once more when it is told to.
if sys.argv[2:] == ["twice"]:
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
            elif mode.startswith("wrong"):
                self.approve(question, WRONG.encode())
        elif what.get("answer") == "wrong" and mode == "wrong-then-yes":
            time.sleep(1.5)
            self.approve(question, self.password)
        elif what.get("answer") == "right":
            self.say(op="confirm", question=question)


def stand(name):
    p = ch.helpers()
    mine = os.environ["XDG_SESSION_ID"]
    s = Stand(p.g.RUN, name, lambda: p.out(f"loginctl show-session {mine} -p Active --value") == "yes")
    s.password = p.PASSWORD.encode()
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

    def __init__(self, user, action, twice=False):
        run = f"flatpak run --user {APP} {shlex.quote(action)}" + (" twice" if twice else "")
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

    def asks(mode, action=ACTION, twice=False):
        """The app asks, the stand-in in MODE: the app, and where the stand-in's log stood."""
        a.mode(mode)
        n = len(a.log())
        return Asking(p.A, action, twice), n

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
    it, n = asks("yes", twice=True)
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

    def lines():
        """Each `ask` and `ended` that the desktop has heard since the app's question, in its order."""
        said = [x.get("heard", {}) for x in a.log()[n:]]
        return [(x["say"], x.get("question"), x.get("what") or x.get("how")) for x in said if x.get("say") in ("ask", "ended")]

    wait(lambda: len(lines()) >= 4, 30)
    number, got = standing.get("question"), lines()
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
