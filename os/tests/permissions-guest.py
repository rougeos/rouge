#!/usr/bin/python3
"""The test of a start that waits for the person's answer, inside the guest
(os/services/permissions/README.md, os/docs/flatpak-ceiling.md; task T1733).
Run as root by os/tests/accounts.py, part RP, on the TEST image. With our
Flatpak, rouge-answers, rouge-permissions and rouge-apps as they are in the
image, a small signed repository (flatpak-repo.sh, beside this file) and a
ceiling with the `ask` lines, put in the place of the image's.

    permissions-guest.py all  makes the accounts rp1 and rp2, signs them in, and
                              runs RP1 to RP9
    permissions-guest.py call SOCKET METHOD PARAMETERS
                              (as anybody) one call; prints the reply
    permissions-guest.py refuse SOCKET
                              (as a person) a service that refuses each call
    permissions-guest.py dialog PLAN LOG
                              (as a person) the desktop's part: does with each
                              question what the file PLAN says, and writes what
                              it saw to LOG, a JSON object a line

Prints one JSON object on its last line: {"results": [[id, passed, evidence],
...]}. A result passes only when every one of its checks ran and held.
"""
import concurrent.futures
import glob
import json
import os
import pwd
import re
import socket
import statistics
import subprocess
import sys
import threading
import time

ME = os.path.abspath(__file__)
HERE = os.path.dirname(ME)
PASSWORD = "rp-Tested-7713"
ANSWERS = "/run/rouge-answers/answers"
STATE = "/var/lib/rouge/area/services/rouge-answers"
SHARE = "/usr/share/rouge/flatpak"
SOURCE, PORT = "rouge-test", 8014
RUNTIME = "org.rouge.Test.Platform"
SPOKEN = "org.freedesktop.Notifications=talk"
# The apps of the test: what each asks for.
FILES = "[Context]\nfilesystems=home;\n"
NOTICES = f"[Session Bus Policy]\n{SPOKEN}\n"
# Whether it is the person (D475): the app declares that it talks to polkit.
POLKIT = "[System Bus Policy]\norg.freedesktop.PolicyKit1=talk\n"
# From inside an app: whether polkit's list and its question can be reached, and
# one of its other methods.
ASK_POLKIT = ("c() { o=$(gdbus call --system --dest org.freedesktop.PolicyKit1 --object-path /org/freedesktop/PolicyKit1/Authority "
              '--method org.freedesktop.PolicyKit1.Authority."$@" 2>&1); o=${o//$\'\\n\'/ }; echo "${o:0:150}"; }; '
              'echo "list=$(c EnumerateActions en)"; '
              'echo "check=$(c CheckAuthorization "(\'system-bus-name\', {\'name\': <\':1.999999\'>})" com.rougeos.reauthenticate "@a{ss} {}" "uint32 0" "")"; '
              'echo "other=$(c RevokeTemporaryAuthorizationById x)"')
CHECKS = {
    "RP1": ["asked", "yes", "once", "no", "closed", "closed-again", "risk-alone", "nothing-to-ask", "by-the-image",
            "family", "odd-token", "apps-brought-back", "apps-gone"],
    "RP2": ["update-closed", "asked-again", "update-yes", "same-words"],
    "RP3": ["not-shown", "not-shown-later", "no-desktop", "must-not", "must-not-later", "service-gone", "service-gone-later", "service-silent", "service-refuses"],
    "RP4": ["gone", "slow", "damaged", "well-again", "root", "service", "other-person"],
    "RP5": ["together", "removed", "taken-down", "reinstalled", "another-install"],
    "RP6": ["copy", "copy-after-update", "copy-after-removal", "copy-newest", "copy-other-install", "newest-other-install", "copy-own-words", "bus", "own-status", "variable", "only-1"],
    "RP7": ["call", "start"],
    "RP8": ["shown", "access", "asks", "first-start", "access-unread", "command-line", "switch-off"],
    "RP9": ["asked", "asks-only", "no", "switched-off", "switched-on", "undeclared", "update"],
}
# The most that asking rouge-answers may add to an ordinary start, in the
# middle of COUNT of them, and a start in which nothing is asked.
CALL_MAX_US = 10_000
COUNT = 40
done = {}


def note(tid, key, good, line):
    assert key in CHECKS[tid], (tid, key)
    done.setdefault(tid, {})[key] = (bool(good), str(line)[:3000])
    print(f"{tid} {key} {'ok' if good else 'FAIL'}: {line}", file=sys.stderr, flush=True)


def results():
    out = []
    for tid, keys in CHECKS.items():
        seen = done.get(tid, {})
        lines = [("" if seen[k][0] else "FAIL: ") + f"[{k}] {seen[k][1]}" if k in seen else f"FAIL: [{k}] not reached" for k in keys]
        out.append([tid, all(k in seen and seen[k][0] for k in keys), "\n".join(lines)])
    print(json.dumps({"results": out}))


def sh(cmd, timeout=120, env=None):
    try:
        r = subprocess.run(cmd, shell=True, capture_output=True, text=True, timeout=timeout, env={**os.environ, **(env or {})})
    except subprocess.TimeoutExpired:
        return 124, f"{cmd}: did not end in {timeout} s"
    return r.returncode, (r.stdout + r.stderr).strip()


def must(cmd, timeout=120, env=None):
    rc, out = sh(cmd, timeout, env)
    if rc != 0:
        raise RuntimeError(f"{cmd}: {rc}: {out[-800:]}")
    return out


def until(is_so, seconds):
    end = time.monotonic() + seconds
    while not is_so():
        if time.monotonic() > end:
            return False
        time.sleep(0.05)
    return True


# --- Run by a person's own programs.


def messages(s):
    rest = b""
    while piece := s.recv(65536):
        rest += piece
        while b"\0" in rest:
            message, rest = rest.split(b"\0", 1)
            yield json.loads(message)


def call(path, method, parameters):
    """The first reply; a connection that ends without one is tried again."""
    end = time.monotonic() + 15
    while time.monotonic() < end:
        s = socket.socket(socket.AF_UNIX)
        s.settimeout(100)
        try:
            s.connect(path)
            s.sendall(json.dumps({"method": method, "parameters": parameters}).encode() + b"\0")
            for reply in messages(s):
                return reply
        except (ConnectionResetError, BrokenPipeError):
            pass
        time.sleep(0.1)
    return {"closed": True}


def refuse(path):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    if os.path.exists(path):
        os.unlink(path)
    listener = socket.socket(socket.AF_UNIX)
    listener.bind(path)
    listener.listen()
    while True:
        s = listener.accept()[0]
        s.recv(65536)
        s.sendall(b'{"error":"com.rougeos.Permissions.Failed","parameters":{}}\0')
        s.close()


def dialog(plan, log):
    """What the desktop does with a question. The plan is read at each one:
    {"shows": bool, "yes": [word, ...] or null for a press on Close, "after":
    seconds}; without "yes" the question stays."""
    path = f"{os.environ['XDG_RUNTIME_DIR']}/rouge-permissions/questions"

    def say(**what):
        with open(log, "a") as f:
            f.write(json.dumps({"at": time.monotonic(), **what}) + "\n")

    def press(question):
        with open(plan) as f:
            do = json.load(f)
        number = question["number"]
        if do.get("shows", True):
            say(shown=call(path, "com.rougeos.Permissions.Shown", {"number": number}))
        if "yes" not in do:
            return
        time.sleep(do.get("after", 0))
        if do["yes"] is None:
            say(closed=call(path, "com.rougeos.Permissions.Close", {"number": number}))
        else:
            answers = [{"word": p["word"], "yes": p["word"] in do["yes"]} for p in question["permissions"]]
            say(answered=call(path, "com.rougeos.Permissions.Answer", {"number": number, "answers": answers}))

    s = socket.socket(socket.AF_UNIX)
    s.connect(path)
    s.sendall(b'{"method":"com.rougeos.Permissions.Watch","more":true}\0')
    for message in messages(s):
        question = message.get("parameters", {}).get("question")
        say(question=question, error=message.get("error"))
        if question:
            threading.Thread(target=press, args=(question,), daemon=True).start()
    say(ended=True)


# --- Run as root.


def uid(user):
    return pwd.getpwnam(user).pw_uid


def unit(user, *more):
    """The beginning of a command that runs in a unit of the person's own
    manager, as whatever the desktop starts does."""
    return ["systemd-run", "-M", f"{user}@", "--user", "--collect", "--wait", "-q", "-P", "--expand-environment=no", *more]


def quoted(words):
    return " ".join("'" + w.replace("'", "'\\''") + "'" for w in words)


def as_user(user, cmd, timeout=120):
    return sh(quoted([*unit(user), "sh", "-c", cmd]), timeout)


class Start:
    """`flatpak run` of an app, as a person: its exit status, what it wrote and
    how long it took."""

    def __init__(self, user, app, script="", env=(), options=()):
        self.begun = time.monotonic()
        script = script or ('f=no; [ -e "$HOME/files/rp-mark" ] && f=yes; w=no; echo x 2>/dev/null > "$HOME/files/rp-wrote" && w=yes; '
                            'echo "ran files=$f writes=$w variable=${ROUGE_START_WITHOUT_QUESTIONS-unset}"')
        command = [*unit(user), *(f"--setenv={e}" for e in env), "flatpak", *options, "run", "--command=bash", app, "-c", script]
        self.process = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)

    def end(self, timeout=60):
        try:
            self.out = self.process.communicate(timeout=timeout)[0].strip()
        except subprocess.TimeoutExpired:
            # What it started may hold its output open.
            self.process.kill()
            self.process.stdout.close()
            self.process.wait()
            self.out = "it did not end"
        self.rc, self.seconds = self.process.returncode, round(time.monotonic() - self.begun, 1)
        return self

    def has(self, files):
        """It ran, with the person's files or without them."""
        word = "yes" if files else "no"
        return self.rc == 0 and f"ran files={word} writes={word} variable=unset" in self.out

    def stopped(self, status):
        return self.rc == status and "ran" not in self.out.split() and "is not started" in self.out

    def __repr__(self):
        return f"(status {self.rc} after {self.seconds} s: {self.out[-400:]})"


class Dialog:
    """The desktop of a person, as the test plays it."""

    def __init__(self, user):
        self.user, self.plan, self.log = user, f"/run/rp/{user}.plan", f"/run/rp/{user}.log"
        self.do()
        self.open()

    def open(self):
        """One is there, and none of an old one's questions is in the log."""
        with open(self.log, "w"):
            pass
        os.chmod(self.log, 0o666)
        must(quoted(["systemd-run", "-M", f"{self.user}@", "--user", "--collect", "-q", "-u", "rp-dialog",
                     "/usr/bin/python3", "-I", ME, "dialog", self.plan, self.log]))
        if not until(self.lines, 10):
            raise RuntimeError(f"{self.user}: no dialog: {sh('journalctl -b -n 30 --no-pager')[1]}")

    def close(self):
        """It ends by itself once the service it watches has stopped, and its
        unit is forgotten then: gone already is as good as stopped (5)."""
        cmd = f"systemctl --user -M {self.user}@ stop rp-dialog"
        rc, out = sh(cmd)
        if rc not in (0, 5):
            raise RuntimeError(f"{cmd}: {rc}: {out[-800:]}")

    def do(self, **plan):
        with open(self.plan + ".new", "w") as f:
            json.dump(plan, f)
        os.chmod(self.plan + ".new", 0o644)
        os.rename(self.plan + ".new", self.plan)

    def lines(self):
        with open(self.log) as f:
            return [json.loads(line) for line in f.read().splitlines()]

    def questions(self):
        return [line["question"] for line in self.lines() if line.get("question")]

    def new(self, before):
        """The questions after the first `before`: kind, app and words."""
        return [(q["kind"], q["id"], [p["word"] for p in q["permissions"]]) for q in self.questions()[before:]]


def answers_of(user, app):
    """What rouge-answers has: the words said yes to, those said no to, and
    whether an install is named."""
    rc, out = as_user(user, f"python3 -I {ME} call {ANSWERS} com.rougeos.Answers.Read '{json.dumps({'app': app})}'")
    try:
        found = json.loads(out.splitlines()[-1])["parameters"]["apps"][0]
    except (ValueError, KeyError, IndexError):
        return rc, out
    words = {w["word"]: w["state"] for w in found["words"]}
    return [w for w in words if words[w] == "yes"], [w for w in words if words[w] == "no"], "asked" in found


class Repo:
    """The source of the test's apps."""

    def __init__(self):
        self.dir = f"{HERE}/repo"
        must(f"bash {HERE}/flatpak-repo.sh {self.dir}", 600)
        self.arch = must("flatpak --default-arch")
        key = must(f"GNUPGHOME={self.dir}/gnupg gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ {{ print $10; exit }}'")
        self.sign = f"--gpg-sign={key} --gpg-homedir={self.dir}/gnupg"

    def publish(self, *apps):
        """Each app: its id, what it asks for, and for one that its source
        knows, the name there. That one is confirmed."""
        for app, context, name in apps:
            d = f"{HERE}/app"
            must(f"rm -rf {d}; mkdir -p {d}/files/share/app-info/xmls {d}/export/share/dbus-1/services {d}/export/share/applications")
            with open(f"{d}/metadata", "w") as f:
                f.write(f"[Application]\nname={app}\nruntime={RUNTIME}/{self.arch}/1\nsdk={RUNTIME}/{self.arch}/1\ncommand=bash\n\n{context}")
            with open(f"{d}/files/build", "w") as f:
                f.write(str(time.time()))
            if name:
                with open(f"{d}/xml", "w") as f:
                    f.write(f'<components version="0.8"><component type="desktop"><id>{app}</id><name>{name}</name><custom>'
                            '<value key="flathub::verification::verified">true</value><value key="flathub::verification::website">example.org</value>'
                            '</custom></component></components>')
                must(f"gzip -c {d}/xml > {d}/files/share/app-info/xmls/{app}.xml.gz && rm {d}/xml")
            if app.endswith("Bus"):
                with open(f"{d}/export/share/dbus-1/services/{app}.service", "w") as f:
                    f.write(f"[D-BUS Service]\nName={app}\nExec=bash -c 'echo opened >> \"$HOME/files/rp-bus\"'\n")
            must(f"flatpak build-export {self.sign} {self.dir}/repo {d} stable")
        must(f"flatpak build-update-repo {self.sign} {self.dir}/repo && chmod -R a+rX {self.dir}/repo", 300)


def ceiling(is_asking):
    """The image's own ceiling, or that with the questions: what every app gets
    in it for want of a dialog is asked about."""
    sh(f"umount {SHARE}")
    if not is_asking:
        return
    share = f"{HERE}/share"
    # Without the image's own apps, 1.5 GB of them (T515), whose folder stays, empty.
    must(f"rm -rf {share}; mkdir -p {share}/core; find {SHARE} -mindepth 1 -maxdepth 1 ! -name core -exec cp -a -t {share} {{}} + && chmod 755 {share} {share}/core")
    with open(f"{share}/ceiling") as f:
        text = f.read()
    asking, n = re.subn(r"(?ms)^#yes$.*?^#end$\n", "ask files\nask notifications\nportal org.freedesktop.portal.Notification\n", text)
    if n == 0 and "\nask files\n" not in text:
        raise RuntimeError("the image's ceiling has neither a #yes block nor the questions")
    # The image's list gets this line once its dialog has the word (T2530).
    if "\nask reauthentication\n" not in asking:
        asking += "ask reauthentication\n"
    with open(f"{share}/ceiling", "w") as f:
        f.write(asking)
    must(f"mount --bind {share} {SHARE}")


def app(name):
    return f"org.rouge.Ask.{name}"


def install(*names, user="rp1"):
    rc, out = as_user(user, f"flatpak install --user -y --noninteractive {SOURCE} {' '.join(map(app, names))} 2>&1", 300)
    if rc != 0:
        raise RuntimeError(f"install {names}: {out[-800:]}")


def rp1(repo, d):
    n = len(d.questions())
    d.do(yes=["files"], after=1)
    s = Start("rp1", app("Files"), env=["XDG_ACTIVATION_TOKEN=rp-token"]).end()
    asked = d.questions()[n:]
    wanted = {"kind": "first", "id": app("Files"), "name": "The asker", "name_from": "source", "source": "The test", "maker": "confirmed",
              "publisher": "example.org", "risks": [], "running": False, "token": "rp-token", "permissions": [{"word": "files", "on": True}]}
    note("RP1", "asked", len(asked) == 1 and {k: v for k, v in asked[0].items() if k != "number"} == wanted, asked)
    note("RP1", "yes", s.has(files=True) and 1 <= s.seconds < 20 and answers_of("rp1", app("Files")) == (["files"], [], True), (s, answers_of("rp1", app("Files"))))
    s = Start("rp1", app("Files")).end()
    note("RP1", "once", s.has(files=True) and len(d.questions()) == n + 1, s)

    # Nobody confirmed this one: its switches start off, and it is a risk.
    d.do(yes=[])
    s = [Start("rp1", app("Both")).end(), Start("rp1", app("Both")).end()]
    q = d.questions()[n + 1:]
    note("RP1", "no", all(x.has(files=False) for x in s) and len(q) == 1 and q[0]["maker"] == "not_confirmed" and q[0]["risks"] == ["maker-not-confirmed"]
         and q[0]["name"] == app("Both") and q[0]["name_from"] == "app" and q[0]["permissions"] == [{"word": "files", "on": False}, {"word": "notifications", "on": False}]
         and answers_of("rp1", app("Both")) == ([], ["notifications", "files"], True), (s, q, answers_of("rp1", app("Both"))))
    d.do(yes=None)
    n = len(d.questions())
    s = Start("rp1", app("Close")).end()
    note("RP1", "closed", s.stopped(193) and d.new(n) == [("first", app("Close"), ["files"])] and answers_of("rp1", app("Close")) == ([], [], False), (s, d.new(n)))
    d.do(yes=["files"])
    s = Start("rp1", app("Close")).end()
    note("RP1", "closed-again", s.has(files=True) and d.new(n) == [("first", app("Close"), ["files"])] * 2, (s, d.new(n)))
    n = len(d.questions())
    d.do(yes=[])
    s = [Start("rp1", app("None")).end(), Start("rp1", app("None")).end()]
    note("RP1", "risk-alone", all(x.has(files=False) for x in s) and d.new(n) == [("first", app("None"), [])], (s, d.new(n)))
    n = len(d.questions())
    s = Start("rp1", app("Quiet")).end()
    note("RP1", "nothing-to-ask", s.has(files=False) and not d.new(n) and answers_of("rp1", app("Quiet")) == ([], [], True), (s, d.new(n)))
    # The TEST image's own list of the tests' apps, as the other tests need it.
    s = Start("rp1", app("Vouched")).end()
    note("RP1", "by-the-image", s.has(files=False) and not d.new(n), (s, d.new(n)))
    # A family of names is also the name itself.
    n = len(d.questions())
    s = Start("rp1", app("Family")).end()
    note("RP1", "family", s.has(files=False) and d.new(n) == [("first", app("Family"), ["notifications"])], (s, d.new(n)))
    # A token that is none is left out, and the person is asked all the same.
    d.do(yes=None)
    s = Start("rp1", app("Never"), env=["XDG_ACTIVATION_TOKEN=rp token"]).end()
    asked = d.questions()[n + 1:]
    note("RP1", "odd-token", s.stopped(193) and s.seconds < 8 and len(asked) == 1 and "token" not in asked[0], (s, asked))

    # Who an app is from is asked of rouge-apps, which is started for it; and
    # where that cannot be, the question says what is not known.
    apps, mine = "rouge-apps.socket rouge-apps.service", "rouge-permissions.socket rouge-permissions.service"
    # Its other units have their sockets in the same folder.
    halves = " ".join(f"rouge-apps-{x}.socket" for x in ("bus", "hold", "place", "pull", "rules"))
    folder = f"/run/user/{uid('rp1')}/rouge-apps"

    def without_apps(then):
        d.close()
        must(f"systemctl --user -M rp1@ stop {mine} {apps} {halves}; {then}; systemctl --user -M rp1@ start rouge-permissions.socket")
        d.open()
        s = Start("rp1", app("Never")).end()
        return s, d.questions(), sh("systemctl --user -M rp1@ show -P ActiveState rouge-permissions.service")[1]
    s, asked, state = without_apps(f"rm -rf {folder}")
    note("RP1", "apps-brought-back", s.stopped(193) and s.seconds < 9 and state == "active" and [q["risks"] for q in asked] == [[]] and asked[0]["name"] == "Nobody's", (s, asked, state))
    s, asked, state = without_apps(f"systemctl --user -M rp1@ mask --runtime {apps}; rm -rf {folder}")
    note("RP1", "apps-gone", s.stopped(193) and s.seconds < 9 and state == "active" and [(q["risks"], q["source"], q["name"], q["permissions"]) for q in asked]
         == [(["maker-not-confirmed", "unknown-source"], "", app("Never"), [{"word": "files", "on": False}])], (s, asked, state))
    d.close()
    must(f"systemctl --user -M rp1@ unmask --runtime {apps}; systemctl --user -M rp1@ start rouge-apps.socket {halves}; systemctl --user -M rp1@ stop {mine}; "
         "systemctl --user -M rp1@ start rouge-permissions.socket")
    d.open()


def rp2(repo, d):
    d.do(yes=["files"])
    first = Start("rp1", app("Grows")).end()
    repo.publish((app("Grows"), FILES + "\n" + NOTICES, "The grower"))
    updated = as_user("rp1", f"flatpak update --user -y --noninteractive {app('Grows')} 2>&1", 300)
    n, what = len(d.questions()), ("update", app("Grows"), ["notifications"])
    d.do(yes=None)
    s = Start("rp1", app("Grows")).end()
    note("RP2", "update-closed", first.has(files=True) and s.has(files=True) and d.new(n) == [what], (first, updated, s, d.new(n)))
    d.do(yes=["notifications"])
    s = Start("rp1", app("Grows")).end()
    note("RP2", "asked-again", s.has(files=True) and d.new(n) == [what] * 2, (s, d.new(n)))
    s = Start("rp1", app("Grows")).end()
    note("RP2", "update-yes", s.has(files=True) and len(d.new(n)) == 2 and answers_of("rp1", app("Grows")) == (["notifications", "files"], [], True), (s, answers_of("rp1", app("Grows"))))
    # Another build that asks for nothing new.
    repo.publish((app("Grows"), FILES + "\n" + NOTICES, "The grower"))
    updated = as_user("rp1", f"flatpak update --user -y --noninteractive {app('Grows')} 2>&1", 300)
    s = Start("rp1", app("Grows")).end()
    note("RP2", "same-words", updated[0] == 0 and s.has(files=True) and len(d.new(n)) == 2, (updated, s))


def rp3(repo, d):
    """Nobody answers. Later is an app that was asked about before, and asks
    for more since."""
    d.do(yes=["files"])
    before = Start("rp1", app("Later")).end()
    repo.publish((app("Later"), FILES + "\n" + NOTICES, "The late one"))
    as_user("rp1", f"flatpak update --user -y --noninteractive {app('Later')}", 300)

    def both(env=()):
        two = [Start("rp1", app(name), env=env) for name in ("Never", "Later")]
        with concurrent.futures.ThreadPoolExecutor() as pool:  # each with its own time
            return list(pool.map(lambda s: s.end(100), two))

    # A dialog that cannot show it, as behind the lock: each question has its ten
    # seconds, one after the other.
    n = len(d.questions())
    d.do(shows=False)
    never, later = both()
    first, second = sorted(s.seconds for s in (never, later))
    in_turn = 9 < first < 18 < second < 30
    note("RP3", "not-shown", never.stopped(194) and in_turn and until(lambda: d.lines()[-1].get("question", 1) is None, 5), (never, d.lines()[-3:]))
    note("RP3", "not-shown-later", before.has(files=True) and later.has(files=True) and in_turn and len(d.new(n)) == 2, (before, later, d.new(n)))
    d.close()
    never, later = both()
    note("RP3", "no-desktop", never.stopped(194) and later.has(files=True) and all(9 < s.seconds < 20 for s in (never, later)), (never, later))
    d.do(yes=["files", "notifications"])
    d.open()
    never, later = both(["ROUGE_START_WITHOUT_QUESTIONS=1"])
    note("RP3", "must-not", never.stopped(194) and never.seconds < 8 and not d.questions(), (never, d.questions()))
    note("RP3", "must-not-later", later.has(files=True) and later.seconds < 8, later)
    d.close()
    units = "rouge-permissions.socket rouge-permissions.service"
    must(f"systemctl --user -M rp1@ stop {units}")
    never, later = both()
    note("RP3", "service-gone", never.stopped(194) and 9 < never.seconds < 20, never)
    note("RP3", "service-gone-later", later.has(files=True) and 9 < later.seconds < 20, later)
    must("systemctl --user -M rp1@ start rouge-permissions.socket")
    # Its socket takes the connection, and nobody reads it.
    must("systemctl --user -M rp1@ start rouge-permissions.service && systemctl --user -M rp1@ kill -s STOP rouge-permissions.service")
    never, later = both()
    must("systemctl --user -M rp1@ kill -s CONT rouge-permissions.service")
    note("RP3", "service-silent", never.stopped(194) and later.has(files=True) and all(9 < s.seconds < 20 for s in (never, later)), (never, later))
    # What it says itself is the same at every try.
    must(f"systemctl --user -M rp1@ stop {units}")
    must(quoted(["systemd-run", "-M", "rp1@", "--user", "--collect", "-q", "-u", "rp-refuse", "/usr/bin/python3", "-I", ME, "refuse",
                 f"/run/user/{uid('rp1')}/rouge-permissions/questions"]))
    time.sleep(1)
    never, later = both()
    must("systemctl --user -M rp1@ stop rp-refuse; systemctl --user -M rp1@ start rouge-permissions.socket")
    note("RP3", "service-refuses", never.stopped(194) and later.has(files=True) and all(s.seconds < 5 for s in (never, later)), (never, later))
    d.open()


def rp4(repo, d):
    """What was answered cannot be read; and who has no answers."""
    unread = "gets nothing that needs a yes: what you allowed it cannot be read"
    d.do(yes=["files"])
    n = len(d.questions())

    def less(s):
        return s.has(files=False) and unread in s.out
    must("systemctl stop rouge-answers.socket rouge-answers.service")
    s = [Start("rp1", app("Files")).end(), Start("rp1", app("Never")).end()]
    note("RP4", "gone", all(map(less, s)) and all(x.seconds < 4 for x in s), s)
    must("systemctl start rouge-answers.socket rouge-answers.service && systemctl kill -s STOP rouge-answers.service")
    s = Start("rp1", app("Files")).end()
    must("systemctl kill -s CONT rouge-answers.service")
    note("RP4", "slow", less(s) and 4.5 < s.seconds < 12, s)
    file = f"{STATE}/{uid('rp1')}.json"
    with open(file) as f:
        whole = f.read()
    for bad in (whole[:-9], "{}"):
        with open(file, "w") as f:
            f.write(bad)
        s = Start("rp1", app("Files")).end()
        if not less(s):
            break
    note("RP4", "damaged", less(s), s)
    with open(file, "w") as f:
        f.write(whole)
    s = Start("rp1", app("Files")).end()
    note("RP4", "well-again", s.has(files=True) and not d.new(n), (s, d.new(n)))

    # An app of the whole computer's, for root, a service and another person.
    system = "/tmp/rp-system"  # with the 500 MB that Flatpak wants free
    env = f"FLATPAK_SYSTEM_DIR={system}"
    # With the image's overrides: it is by one that an app which asks for "home"
    # asks for ~/files.
    must(f"rm -rf {system}; mkdir {system}; cp -a /var/lib/flatpak/overrides {system}/; export {env}; flatpak remote-add --system --gpg-import={repo.dir}/key.gpg {SOURCE} http://127.0.0.1:{PORT}/ && "
         f"flatpak install --system -y --noninteractive {SOURCE} {app('Shared')}", 300)
    must("systemctl start user@0.service")
    probe = "echo ran; echo user=; ls ~/files 2>&1 | head -3"
    root = sh(quoted(["systemd-run", "--user", "-M", "root@.host", "--collect", "--wait", "-q", "-P", f"--setenv={env}",
                      "flatpak", "run", "--command=bash", app("Shared"), "-c", "echo ran files=$([ -e ~/files ] && echo yes || echo no)"]))
    log = sh("journalctl -b -q -o cat -u rouge-answers -n 5")[1]
    note("RP4", "root", root[0] == 0 and "ran files=no" in root[1] and unread not in root[1] and not d.new(n), (root, log))
    # A service has no manager of a person's, so no app of its gets a scope and
    # starts: it ends there, at once, and nobody is asked. It has a home here:
    # without one Flatpak ends sooner, as it cannot write to "/".
    begun = time.monotonic()
    served = sh(quoted(["systemd-run", "--collect", "--wait", "-q", "-P", "-p", "User=rouge-example", "-p", "RuntimeDirectory=rp-service",
                        "--setenv=HOME=/run/rp-service", f"--setenv={env}",
                        "flatpak", "run", "--command=bash", app("Shared"), "-c", probe]))
    shown = sh(quoted(["systemd-run", "--collect", "--wait", "-q", "-P", "-p", "User=rouge-example", "-p", "RuntimeDirectory=rp-service",
                        "--setenv=HOME=/run/rp-service", f"--setenv={env}",
                       "flatpak", "info", "--show-permissions", app("Shared")]))
    note("RP4", "service", served[0] not in (0, 193, 194, 195) and unread not in served[1] and time.monotonic() - begun < 9 and shown[0] == 0 and "~/files" not in shown[1]
         and unread not in shown[1] and not d.new(n), (served, shown))
    first = Start("rp1", app("Shared"), env=[env]).end()
    other = Start("rp2", app("Shared"), env=[env, "ROUGE_START_WITHOUT_QUESTIONS=1"]).end()
    again = Start("rp1", app("Shared"), env=[env, "ROUGE_START_WITHOUT_QUESTIONS=1"]).end()
    note("RP4", "other-person", first.has(files=True) and other.stopped(194) and again.has(files=True), (first, other, again))


def rp5(repo, d):
    n = len(d.questions())
    d.do(yes=["files"], after=3)
    two = [Start("rp1", app("Twice")) for _ in range(2)]
    two = [s.end() for s in two]
    note("RP5", "together", all(s.has(files=True) for s in two) and d.new(n) == [("first", app("Twice"), ["files"])], (two, d.new(n)))
    # It stays on the screen, longer than a question that is not shown.
    n = len(d.questions())
    d.do()
    s = Start("rp1", app("Gone"))
    until(lambda: d.new(n), 10)
    time.sleep(12)
    stood = s.process.poll() is None and d.lines()[-1].get("question", 1) is not None
    removed = as_user("rp1", f"flatpak uninstall --user -y --noninteractive {app('Gone')} 2>&1")
    begun = time.monotonic()
    s.end()
    note("RP5", "removed", stood and removed[0] == 0 and s.stopped(195) and time.monotonic() - begun < 5, (stood, removed, s))
    note("RP5", "taken-down", until(lambda: d.lines()[-1].get("question", 1) is None, 5), d.lines()[-2:])
    # A new install has no old answer, though rouge-answers was not told.
    n = len(d.questions())
    had = answers_of("rp1", app("Twice"))
    as_user("rp1", f"flatpak uninstall --user -y --noninteractive {app('Twice')}")
    install("Twice")
    kept = answers_of("rp1", app("Twice"))
    d.do(yes=None)
    s = Start("rp1", app("Twice")).end()
    note("RP5", "reinstalled", had == kept == (["files"], [], True) and s.stopped(193) and d.new(n) == [("first", app("Twice"), ["files"])], (had, kept, s, d.new(n)))
    # The answer is about the install that the question was about, and no other.
    n = len(d.questions())
    d.do()
    s = Start("rp1", app("Twice"))
    until(lambda: d.new(n) and "shown" in d.lines()[-1], 15)
    said = json.dumps({"number": d.questions()[-1]["number"], "answers": [{"word": "files", "yes": True}]})
    answered = as_user("rp1", f"cd $FLATPAK_USER_DIR && cp -a app/{app('Twice')} rp-other && mv app/{app('Twice')} rp-one && mv rp-other app/{app('Twice')} && "
                              f"python3 -I {ME} call $XDG_RUNTIME_DIR/rouge-permissions/questions com.rougeos.Permissions.Answer '{said}'")
    s.end()
    note("RP5", "another-install", answered[0] == 0 and s.stopped(195) and len(d.new(n)) == 1, (answered, s, d.new(n)))
    d.do(yes=[])
    s = Start("rp1", app("Twice")).end()
    done["RP5"]["another-install"] = (done["RP5"]["another-install"][0] and s.has(files=False) and len(d.new(n)) == 2, f"{done['RP5']['another-install'][1]}; then {s}")


# From inside an app, a request to the Flatpak portal for a copy of it, which
# writes what it has (busctl: see SPAWN in flatpak-guest.py).
SPAWN = r"""
ay() { local s=$1 i; printf '%d' $((${#s} + 1)); for ((i = 0; i < ${#s}; i++)); do printf ' %d' "'${s:i:1}"; done; printf ' 0'; }
W='f=no; [ -e "$HOME/files/rp-mark" ] && f=yes; echo "files=$f variable=${ROUGE_START_WITHOUT_QUESTIONS-unset}" > "$XDG_DATA_HOME/copy'${NAME-}'"'
for g in "$@"; do
  busctl --user call org.freedesktop.portal.Flatpak /org/freedesktop/portal/Flatpak org.freedesktop.portal.Flatpak Spawn \
    'ayaaya{uh}a{ss}ua{sv}' $(ay /) 3 $(ay bash) $(ay -c) $(ay "$W") 0 0 ${FLAGS:-0} 0
done
"""


# The same call with the portal's own word for a copy in each place that an app
# can write: the options, the variable, and the command and its arguments,
# which on a command line of Flatpak's would start another app.
OWN_WORDS = SPAWN.split("for g in")[0] + r"""
spawn() { busctl --user -- call org.freedesktop.portal.Flatpak /org/freedesktop/portal/Flatpak org.freedesktop.portal.Flatpak Spawn 'ayaaya{uh}a{ss}ua{sv}' $(ay /) "$@"; }
spawn 3 $(ay bash) $(ay -c) $(ay "${W/copy/copy-options}") 0 0 0 2 running-copy b true extra-args as 2 --running-copy=1-1 --filesystem=home
spawn 3 $(ay bash) $(ay -c) $(ay "${W/copy/copy-variable}") 0 1 ROUGE_START_WITHOUT_QUESTIONS 1 0 0
spawn 5 $(ay --running-copy=1-1) $(ay --command=bash) $(ay OTHER) $(ay -c) $(ay "${W/copy/copy-command}") 0 0 0 0
"""


def rp6(repo, d):
    data = f"/home/rp1/apps/{app('Later')}/data"

    def copy(script):
        sh(f"rm -f {data}/copy")
        s = Start("rp1", app("Later"), script)
        there = until(lambda: os.path.exists(f"{data}/copy"), 20)
        time.sleep(0.3)
        return s, open(f"{data}/copy").read().strip() if there else "no copy"

    def open_until(go):
        """The app, which says that it is open and then waits for the file."""
        sh(f"rm -f {data}/open {data}/copy {go[1]}")
        s = Start("rp1", app("Later"), f': > "$XDG_DATA_HOME/open"; while [ ! -e "{go[0]}" ]; do read -t 0.2 x < /dev/zero; done; '
                                       'set -- 1; . "$HOME/files/rp-spawn"')
        until(lambda: os.path.exists(f"{data}/open"), 30)
        return s

    d.do(yes=["files", "notifications"])
    n = len(d.questions())
    with open("/home/rp1/files/rp-spawn", "w") as f:
        f.write(SPAWN)
    s, wrote = copy('set -- 1; . "$HOME/files/rp-spawn"')
    s.end()
    note("RP6", "copy", s.rc == 0 and wrote == "files=yes variable=unset" and d.new(n) == [("update", app("Later"), ["notifications"])], (s, wrote, d.new(n)))
    # Updated while it is open: the copy is of a build that nobody was asked
    # about, and starts with what the app has.
    n = len(d.questions())
    d.do(yes=None)
    s = open_until(("$HOME/files/rp-go", "/home/rp1/files/rp-go"))
    repo.publish((app("Later"), FILES + "sockets=pulseaudio;\n\n" + NOTICES, "The late one"))
    updated = as_user("rp1", f"flatpak update --user -y --noninteractive {app('Later')} 2>&1", 300)
    must("touch /home/rp1/files/rp-go")
    there = until(lambda: os.path.exists(f"{data}/copy"), 20)
    time.sleep(0.3)
    wrote = open(f"{data}/copy").read().strip() if there else "no copy"
    s.end()
    note("RP6", "copy-after-update", updated[0] == 0 and wrote == "files=yes variable=unset" and not d.new(n), (updated, s, wrote, d.new(n)))
    # Removed while it is open: the copy starts, and an install that is gone
    # has no answers.
    d.do(yes=["files"])
    s = open_until(("$XDG_DATA_HOME/go", f"{data}/go"))
    n = len(d.questions())
    removed = as_user("rp1", f"flatpak uninstall --user -y --noninteractive {app('Later')} 2>&1")
    must(f"touch {data}/go")
    there = until(lambda: os.path.exists(f"{data}/copy"), 20)
    time.sleep(0.3)
    wrote = open(f"{data}/copy").read().strip() if there else "no copy"
    s.end()
    note("RP6", "copy-after-removal", removed[0] == 0 and wrote == "files=no variable=unset" and not d.new(n), (removed, s, wrote, d.new(n)))

    # With the flag for the newest build (2) it is a start like any other: the
    # person is asked what they were not yet.
    def wrote(name, seconds=20):
        file = f"/home/rp1/apps/{app('Moves')}/data/{name}"
        until(lambda: os.path.exists(file), seconds)
        time.sleep(0.3)
        return sh(f"cat {file}")[1] if os.path.exists(file) else "no copy"

    def open_moves(script):
        d.do(yes=["files"])
        data = f"/home/rp1/apps/{app('Moves')}/data"
        sh(f"rm -f {data}/*")
        s = Start("rp1", app("Moves"), f': > "$XDG_DATA_HOME/open"; while [ ! -e "$XDG_DATA_HOME/go" ]; do read -t 0.2 x < /dev/zero; done; set -- 1; {script}')
        until(lambda: os.path.exists(f"{data}/open"), 30)
        return s, lambda: must(f"touch {data}/go")
    newest = 'FLAGS=2 NAME=-newest; . "$HOME/files/rp-spawn"'
    s, go = open_moves(newest)
    n = len(d.questions())
    repo.publish((app("Moves"), FILES + "\n" + NOTICES, "The mover"))
    updated = as_user("rp1", f"flatpak update --user -y --noninteractive {app('Moves')} 2>&1", 300)
    d.do(yes=["notifications"])
    go()
    got = wrote("copy-newest")
    s.end()
    note("RP6", "copy-newest", updated[0] == 0 and got == "files=yes variable=unset" and d.new(n) == [("update", app("Moves"), ["notifications"])], (updated, s, got, d.new(n)))
    # What was said about an install is said to its own copies alone.
    s, go = open_moves(f'. "$HOME/files/rp-spawn"; {newest}')
    n = len(d.questions())
    as_user("rp1", f"flatpak uninstall --user -y --noninteractive {app('Moves')}")
    install("Moves")
    other = Start("rp1", app("Moves")).end()
    asked = d.new(n)
    go()
    got = wrote("copy")
    note("RP6", "copy-other-install", other.has(files=True) and asked == [("first", app("Moves"), ["files", "notifications"])] and got == "files=no variable=unset" and d.new(n) == asked,
         (s.end(), other, got, d.new(n)))
    got = wrote("copy-newest", 5)
    note("RP6", "newest-other-install", s.rc == 0 and got == "no copy" and d.new(n) == asked, (s, got, d.new(n)))

    # An app that was told no, and one that the person was never asked about.
    # Only the portal says that a start is a running app's copy: the app's own
    # words bring it no more than it has, and no other app. Typed by the
    # person, the option starts that other app with nothing, and keeps nothing.
    mine, other = (f"/home/rp1/apps/{app(x)}/data" for x in ("Both", "Never"))
    sh(f"rm -f {mine}/copy* {other}/copy*")
    with open(f"{mine}/rp-own", "w") as f:
        f.write(OWN_WORDS.replace("OTHER", app("Never")))
    n = len(d.questions())
    s = Start("rp1", app("Both"), '. "$XDG_DATA_HOME/rp-own"')
    until(lambda: all(os.path.exists(f"{mine}/copy-{x}") for x in ("options", "variable")), 20)
    s.end()
    time.sleep(3)
    wrote = {x: sh(f"cat {x}")[1].split(" ")[0] for x in sorted(glob.glob(f"{mine}/copy*") + glob.glob(f"{other}/copy*"))}
    nobody = answers_of("rp1", app("Never"))
    typed = as_user("rp1", f"flatpak run --running-copy=1-1 --command=bash {app('Never')} -c "
                           "'echo files=$([ -e ~/files/rp-mark ] && echo yes || echo no); echo > $XDG_DATA_HOME/copy-command' 2>&1")
    note("RP6", "copy-own-words", wrote == {f"{mine}/copy-options": "files=no", f"{mine}/copy-variable": "files=no"}
         and typed[0] == 0 and "files=no" in typed[1] and os.path.exists(f"{other}/copy-command")
         and answers_of("rp1", app("Never")) == nobody and not d.new(n), (s, wrote, typed, nobody, d.new(n)))

    # A call on the bus, whose caller gives up before the person answers: the
    # app opens then, once.
    d.do(yes=["files"], after=6)
    sh("rm -f /home/rp1/files/rp-bus")
    called = as_user("rp1", "busctl --user call org.freedesktop.DBus / org.freedesktop.DBus ReloadConfig; "
                            f"busctl --user --timeout=2 call {app('Bus')} / org.freedesktop.DBus.Peer Ping 2>&1")
    early = os.path.exists("/home/rp1/files/rp-bus")
    until(lambda: os.path.exists("/home/rp1/files/rp-bus"), 15)
    time.sleep(2)
    opened = sh("cat /home/rp1/files/rp-bus")[1]
    note("RP6", "bus", called[0] != 0 and not early and opened == "opened" and d.new(n) == [("first", app("Bus"), ["files"])], (called, early, opened, d.new(n)))
    s = Start("rp1", app("Files"), "exit 193").end(), Start("rp1", app("Files"), "exit 7").end()
    note("RP6", "own-status", [x.rc for x in s] == [193, 7] and "is not started" not in s[0].out, s)
    # Read by flatpak run, and gone for the app and what it starts.
    inner = 'echo "ran $(bash -c \'echo variable=${ROUGE_START_WITHOUT_QUESTIONS-unset}\')"'
    seen = [Start("rp1", app("Files"), "", ["ROUGE_START_WITHOUT_QUESTIONS=1"]).end(), Start("rp1", app("Files"), inner, ["ROUGE_START_WITHOUT_QUESTIONS=1"]).end()]
    saved = sh("grep -a -l -r ROUGE_START_WITHOUT_QUESTIONS /run/user/%d/.flatpak" % uid("rp1"))
    note("RP6", "variable", seen[0].has(files=True) and seen[1].out == "ran variable=unset" and saved[1] == "", (seen, saved))
    # Another value than 1 is none: the person is asked.
    n = len(d.questions())
    d.do(yes=None)
    s = [Start("rp1", app("Never"), env=[f"ROUGE_START_WITHOUT_QUESTIONS={value}"]).end() for value in ("0", "yes", "")]
    note("RP6", "only-1", all(x.stopped(193) for x in s) and len(d.new(n)) == 3, (s, d.new(n)))


def rp7(repo, d):
    """What an ordinary start pays: one that has nothing to ask."""
    took, whole = [], []
    n = len(d.questions())
    for _ in range(COUNT):
        s = Start("rp1", app("Files"), "echo ran", options=["-v"]).end()
        found = re.findall(r"rouge-answers answered in (\d+) us", s.out)
        if s.rc != 0 or len(found) != 1:
            note("RP7", "call", False, s)
            return
        took.append(int(found[0]))
        whole.append(s.seconds)
    took.sort()
    line = f"{COUNT} starts: the call in the middle {statistics.median(took):.0f} us, the nine in ten under {took[COUNT * 9 // 10 - 1]} us, the longest {took[-1]} us; the limit for the middle: {CALL_MAX_US} us"
    note("RP7", "call", statistics.median(took) <= CALL_MAX_US and not d.new(n), line)
    note("RP7", "start", statistics.median(whole) < 5, f"a whole start in the middle {statistics.median(whole)} s, the longest {max(whole)} s, with the unit it runs in")


def rp8(repo, d):
    def permissions():
        return as_user("rp1", f"flatpak info --user --show-permissions {app('Files')}"), as_user("rp1", f"flatpak info --user --show-permissions {app('Both')}")
    n = len(d.questions())
    yes, no = permissions()
    note("RP8", "shown", yes[0] == no[0] == 0 and "~/files" in yes[1] and "~/files" not in no[1], (yes, no))

    def said_of(name):
        out = as_user("rp1", f"python3 -I {ME} call $XDG_RUNTIME_DIR/rouge-apps/apps com.rougeos.Apps.Access '{json.dumps({'id': app(name)})}'")[1]
        try:
            return json.loads(out.splitlines()[-1])["parameters"]
        except (ValueError, KeyError, IndexError):
            return {"access_missing": out, "first_start_missing": out, "asks_missing": out}

    def folders(name):
        """Whether it has the person's folder, or the word for why that is not known."""
        said = said_of(name)
        return said.get("access_missing") or "~/files" in [g["what"]["name"] for g in said["access"]["gets"]]

    def first_start(name):
        said = said_of(name)
        return said.get("first_start", said.get("first_start_missing"))

    def asks(name):
        said = said_of(name)
        return said.get("asks", said.get("asks_missing"))
    r = folders("Files"), folders("Both")
    note("RP8", "access", r == (True, False), r)
    # The words that an app declares, in the order in which rouge-answers has
    # them (RP1, no).
    r = [asks(name) for name in ("Files", "Both", "None")]
    note("RP8", "asks", r == [["files"], ["notifications", "files"], []], r)
    # Asked; opened with nothing to ask; never asked; and that one installed
    # again, with its data kept, before and after its question.
    r = [first_start(name) for name in ("Files", "None", "Never")]
    must(f"install -d -o rp1 -g rp1 /home/rp1/apps/{app('Never')}/data")
    d.do(yes=["files"])
    s = Start("rp1", app("Never")).end()
    r.append(first_start("Never"))
    gone = as_user("rp1", f"flatpak uninstall --user -y --noninteractive {app('Never')}")
    install("Never")
    r += [os.path.isdir(f"/home/rp1/apps/{app('Never')}/data"), first_start("Never")]
    note("RP8", "first-start", r == [False, False, True, False, True, True] and s.has(files=True), (r, s, gone))
    d.do()
    n = len(d.questions())
    must("systemctl stop rouge-answers.socket rouge-answers.service")
    r = folders("Files"), first_start("Files"), asks("Files")
    must("systemctl start rouge-answers.socket")
    note("RP8", "access-unread", r == ("answers-not-readable", "answers-not-readable", ["files"]), r)
    # A yes is for what the package asks for, and the command line is none.
    s = Start("rp1", app("Quiet"), options=[]).end()
    rc, out = as_user("rp1", f"flatpak run --filesystem=home --filesystem=~/files --command=bash {app('Quiet')} -c 'echo ran files=$([ -e ~/files/rp-mark ] && echo yes || echo no)' 2>&1")
    note("RP8", "command-line", s.has(files=False) and rc == 0 and "ran files=no" in out and not d.new(n), (s, rc, out))
    # The switch off: neither service is asked, and an app has what this
    # image's ceiling gives to every app.
    with open(f"{SHARE}/ceiling") as f:
        asking = f.read()
    with open(f"{HERE}/share/ceiling", "w") as f:
        f.write(re.sub(r"(?m)^ask .*$", "", asking) + "filesystem ~/files\n")
    must("systemctl stop rouge-answers.socket rouge-answers.service && systemctl --user -M rp1@ stop rouge-permissions.service")
    s = [Start("rp1", app("Both")).end(), Start("rp1", app("Never")).end()]
    had = folders("Both"), folders("Never"), first_start("Never"), asks("Never")
    ran = [must("systemctl show -P ActiveState rouge-answers.service"), must("systemctl --user -M rp1@ show -P ActiveState rouge-permissions.service")]
    note("RP8", "switch-off", all(x.has(files=True) for x in s) and had == (True, True, False, ["files"]) and ran == ["inactive"] * 2 and not d.new(n), (s, had, ran))
    must("systemctl start rouge-answers.socket")
    with open(f"{HERE}/share/ceiling", "w") as f:
        f.write(asking)


def may_ask(user, name):
    """Settings: the person changes the switch of "reauthentication"."""
    def answers(method, parameters):
        out = as_user(user, f"python3 -I {ME} call {ANSWERS} com.rougeos.Answers.{method} '{json.dumps(parameters)}'")[1]
        return json.loads(out.splitlines()[-1])

    def change(yes):
        revision = answers("Read", {"app": app(name)})["parameters"]["revision"]
        said = answers("Save", {"app": app(name), "origin": "settings", "answers": [{"word": "reauthentication", "yes": yes}], "revision": revision})
        if said.get("error"):
            raise RuntimeError(f"Save: {said}")
    return change


def rp9(repo, d):
    """Whether it is the person (D475): a line for an app that declares polkit,
    on for every app; after a no, polkit cannot be reached at all."""
    word = ["reauthentication"]
    # RP8 stopped the service that the dialog watched.
    d.close()
    d.open()

    def reaches(s):
        """It can ask polkit, and no more: the other method is the proxy's to refuse."""
        lines = dict(line.split("=", 1) for line in s.out.splitlines() if "=" in line)
        return (s.rc == 0 and lines.get("list", "").startswith("([(") and "NameHasNoOwner" in lines.get("check", "")
                and "org.freedesktop.DBus.Error.AccessDenied" in lines.get("other", ""))

    def no_bus(s):
        return s.rc == 0 and s.out.count("Could not connect") == 3

    n = len(d.questions())
    d.do(yes=word)
    s = Start("rp1", app("Asks"), ASK_POLKIT).end()
    asked = d.questions()[n:]
    note("RP9", "asked", len(asked) == 1 and asked[0]["kind"] == "first" and asked[0]["maker"] == "not_confirmed"
         and asked[0]["permissions"] == [{"word": "reauthentication", "on": True}], asked)
    note("RP9", "asks-only", reaches(s), s)

    d.do(yes=[])
    s = Start("rp1", app("Refused"), ASK_POLKIT).end()
    note("RP9", "no", no_bus(s) and d.new(n)[1:] == [("first", app("Refused"), word)]
         and answers_of("rp1", app("Refused")) == ([], word, True), (s, d.new(n), answers_of("rp1", app("Refused"))))

    change = may_ask("rp1", "Asks")
    n = len(d.questions())
    change(False)
    s = Start("rp1", app("Asks"), ASK_POLKIT).end()
    note("RP9", "switched-off", no_bus(s) and not d.new(n), (s, d.new(n)))
    change(True)
    s = Start("rp1", app("Asks"), ASK_POLKIT).end()
    note("RP9", "switched-on", reaches(s) and not d.new(n), (s, d.new(n)))

    # One that does not declare it: no line, and a switch set for it gives nothing.
    may_ask("rp1", "Quiet")(True)
    s = Start("rp1", app("Quiet"), ASK_POLKIT).end()
    note("RP9", "undeclared", no_bus(s) and not d.new(n), (s, d.new(n)))

    d.do(yes=["files"])
    first = Start("rp1", app("Learns"), ASK_POLKIT).end()
    repo.publish((app("Learns"), FILES + "\n" + POLKIT, "The learner"))
    updated = as_user("rp1", f"flatpak update --user -y --noninteractive {app('Learns')} 2>&1", 300)
    n = len(d.questions())
    d.do(yes=word)
    s = Start("rp1", app("Learns"), ASK_POLKIT).end()
    asked = d.questions()[n:]
    note("RP9", "update", no_bus(first) and reaches(s) and [(q["kind"], q["permissions"]) for q in asked] == [("update", [{"word": "reauthentication", "on": True}])],
         (first, updated, s, asked))
    d.do()


def everything():
    os.makedirs("/run/rp", exist_ok=True)
    os.chmod("/run/rp", 0o755)
    try:
        for user in ("rp1", "rp2"):
            must(f"rouge-accounts create {user} --size 2G", env={"NEWPASSWORD": PASSWORD})
            must(f"rouge-accounts signin {user}", env={"PASSWORD": PASSWORD})
            must(f"loginctl enable-linger {user}; systemctl start user@{uid(user)}.service")
        must("install -o rp1 -g rp1 -m 644 /dev/null /home/rp1/files/rp-mark")
        repo = Repo()
        repo.publish((app("Files"), FILES, "The asker"), (app("Both"), FILES + "\n" + NOTICES, None), (app("Close"), FILES, None), (app("None"), "", None),
                     (app("Quiet"), "", "The quiet one"), (app("Grows"), FILES, "The grower"), (app("Later"), FILES, "The late one"), (app("Never"), FILES, "Nobody's"),
                     (app("Twice"), FILES, "Two of it"), (app("Gone"), FILES, "The leaver"), (app("Bus"), FILES, "The called one"), (app("Shared"), FILES, None), (app("Vouched"), "", None), (app("Moves"), FILES, "The mover"),
                     (app("Family"), "[Session Bus Policy]\norg.freedesktop.Notifications.*=talk\n", "The family"),
                     (app("Asks"), POLKIT, None), (app("Refused"), POLKIT, None), (app("Learns"), FILES, "The learner"))
        # Nothing answers for Flathub or Flatport: nothing waits for them.
        must("echo 127.0.0.1 dl.flathub.org dl.flatport.org >> /etc/hosts")
        must(f"systemd-run --unit=rp-web python3 -m http.server {PORT} --bind 127.0.0.1 -d {repo.dir}/repo")
        with open("/run/rp/source.flatpakrepo", "w") as f:
            f.write("[Flatpak Repo]\nTitle=The test\n")
        ceiling(True)
        must(f"cp /run/rp/source.flatpakrepo {HERE}/share/remotes/{SOURCE}.flatpakrepo; echo {SOURCE} {app('Vouched')} >> {HERE}/share/confirmed")
        added = as_user("rp1", f"flatpak remote-add --user --gpg-import={repo.dir}/key.gpg {SOURCE} http://127.0.0.1:{PORT}/ 2>&1")
        if added[0] != 0:
            raise RuntimeError(f"remote-add: {added}")
        install("Files", "Both", "Close", "None", "Quiet", "Grows", "Later", "Never", "Twice", "Gone", "Bus", "Vouched", "Moves", "Family", "Asks", "Refused", "Learns")
        fetched = as_user("rp1", f"python3 -I {ME} call $XDG_RUNTIME_DIR/rouge-apps/apps com.rougeos.Apps.Refresh '{json.dumps({'source': SOURCE})}'")
        print(f"the catalogue: {fetched}", file=sys.stderr)
        d = Dialog("rp1")
        for part in (rp1, rp2, rp3, rp4, rp5, rp6, rp7, rp8, rp9):
            part(repo, d)
    except Exception:  # noqa: BLE001 - what was reached is in the results
        import traceback
        traceback.print_exc()
        print(sh("journalctl -b -q --no-pager -n 60")[1], file=sys.stderr)
        first = next(((t, k) for t, keys in CHECKS.items() for k in keys if k not in done.get(t, {})), None)
        if first:
            note(*first, False, traceback.format_exc())
    finally:
        results()


def main():
    cmd, args = sys.argv[1], sys.argv[2:]
    if cmd == "call":
        try:
            print(json.dumps(call(args[0], args[1], json.loads(args[2]))))
        except OSError as e:
            print(json.dumps({"oserror": str(e)}))
    elif cmd == "refuse":
        refuse(*args)
    elif cmd == "dialog":
        dialog(*args)
    elif cmd == "all":
        everything()
    else:
        sys.exit(__doc__)


main()
