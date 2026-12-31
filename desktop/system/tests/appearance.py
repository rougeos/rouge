"""The helper's families of the desktop's own settings files over account folders made for them
(appearance, T1732; keyboard; network, T2160): what each says of its file in `~/config/desktop`,
and the writes that change one key of it.

    python3 tests/appearance.py TARGET_DIR

TARGET_DIR holds kit-system (cargo's release folder). Prints one PASS or FAIL line a case, and
exits non-zero on any FAIL. A full disk is stood in for by a limit on the size of the files the
helper may write, which fails the write of the new file at the same place.
"""
import fcntl, json, os, resource, select, shutil, signal, stat, subprocess, sys, tempfile, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "kit", "tests", "lib"))
from threads import switches  # noqa: E402

target = sys.argv[1]
HELPER = os.path.join(target, "kit-system")
SOURCE = "appearance.settings"
failed = 0
logs = []


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} appearance.{name}{': ' + str(detail) if detail != '' and not ok else ''}", flush=True)
    failed += not ok


class Account:
    """A home folder of its own, with `config` and, unless not wanted, `config/desktop`."""

    def __init__(self, is_made=True):
        self.home = tempfile.mkdtemp(prefix="t1732-appearance-")
        self.folder = os.path.join(self.home, "config", "desktop")
        self.path = os.path.join(self.folder, "appearance.json")
        os.makedirs(self.folder if is_made else os.path.dirname(self.folder))

    def put(self, what):
        """Replaces the file as any writer does."""
        with open(self.path + ".check", "wb") as f:
            f.write(what if isinstance(what, bytes) else json.dumps(what).encode())
        os.rename(self.path + ".check", self.path)

    def bytes(self, name="appearance.json"):
        """What the file holds, or None with no file."""
        path = os.path.join(self.folder, name)
        if not os.path.exists(path):
            return None
        with open(path, "rb") as f:
            return f.read()

    def file(self):
        return json.loads(self.bytes() or b"null")


class Helper:
    def __init__(self, account, limit=None, family="appearance"):
        def limited():
            # The write that would pass the limit fails, as on a full disk, and ends nothing.
            signal.signal(signal.SIGXFSZ, signal.SIG_IGN)
            resource.setrlimit(resource.RLIMIT_FSIZE, (limit, limit))

        self.log = tempfile.TemporaryFile()
        # Under the limit its log is thrown away: a file would be held to the same size.
        self.proc = subprocess.Popen([HELPER, family], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=subprocess.DEVNULL if limit else self.log,
                                     env=dict(os.environ, HOME=account.home), preexec_fn=limited if limit else None)
        self.buf, self.ids, self.source = b"", 0, f"{family}.settings"
        self.value = None
        self.first = self.next()
        self.next()

    def next(self, timeout=5.0):
        end = time.monotonic() + timeout
        while b"\n" not in self.buf:
            left = end - time.monotonic()
            if left <= 0 or not select.select([self.proc.stdout.fileno()], [], [], left)[0]:
                return None
            chunk = os.read(self.proc.stdout.fileno(), 65536)
            if not chunk:
                return None
            self.buf += chunk
        line, self.buf = self.buf.split(b"\n", 1)
        line = json.loads(line)
        # What the source says now, however the line was read.
        if "state" in line:
            self.value = line
        return line

    def send(self, value):
        self.ids += 1
        line = {"write": self.source, "id": self.ids, "value": value}
        self.proc.stdin.write((json.dumps(line) + "\n").encode())
        self.proc.stdin.flush()

    def answer(self, timeout=5.0):
        """The answer to the last write, and the values told before it."""
        values, end = [], time.monotonic() + timeout
        while True:
            line = self.next(max(0, end - time.monotonic()))
            if line is None or line.get("write") == self.ids:
                return line, values
            values.append(line)

    def write(self, value):
        self.send(value)
        line, _ = self.answer()
        return line or {}

    def told(self, value, timeout=5.0):
        """Whether the source comes to say `value`."""
        wanted = {"source": self.source, "state": "value", "value": value}
        if self.value == wanted:
            return True
        end = time.monotonic() + timeout
        while True:
            line = self.next(max(0, end - time.monotonic()))
            if line is None:
                return False
            if line == wanted:
                return True

    def said(self):
        self.log.seek(0)
        return self.log.read().decode()

    def stop(self):
        self.proc.stdin.close()
        try:
            return self.proc.wait(3)
        except subprocess.TimeoutExpired:
            self.proc.kill()
            return None


def value(of):
    return {"source": SOURCE, "state": "value", "value": of}


def at_rest(pid):
    time.sleep(0.5)
    before = sum(switches(pid).values())
    time.sleep(3)
    return sum(switches(pid).values()) - before


# Nothing there, and not even the desktop's folder.
account = Account(is_made=False)
helper = Helper(account)
report(helper.first == {"protocol": 1, "family": "appearance"}, "first-line", helper.first)
report(helper.value == value({}), "no-file", helper.value)
answer = helper.write({"contrast": None})
report(answer.get("result") == "done" and not os.path.exists(account.path), "a-reset-with-no-file-makes-none", answer)

answer = helper.write({"colorScheme": "dark"})
report(answer.get("result") == "done" and account.file() == {"colorScheme": "dark"}, "a-write-makes-folder-and-file", answer)
report(helper.told({"colorScheme": "dark"}), "the-write-is-told", helper.value)
report(sorted(os.listdir(account.folder)) == ["appearance.json"], "nothing-else-is-left", os.listdir(account.folder))

account.put({"colorScheme": "dark", "fromALaterImage": {"a": [1, "b"]}, "contrast": "very"})
report(helper.told({"colorScheme": "dark"}), "another-writer-is-followed-and-a-wrong-value-is-its-default", helper.value)
helper.write({"isMotionReduced": True})
report(account.file() == {"colorScheme": "dark", "fromALaterImage": {"a": [1, "b"]}, "contrast": "very", "isMotionReduced": True},
       "other-and-unknown-keys-are-kept", account.file())
helper.write({"contrast": "high"})
helper.write({"accentColor": "#0A84ff"})
helper.write({"isColoringOtherApps": True})
report(helper.told({"colorScheme": "dark", "contrast": "high", "accentColor": "#0A84ff", "accentFollowsWallpaper": False, "isMotionReduced": True, "isColoringOtherApps": True}), "every-key", helper.value)
helper.write({"isColoringOtherApps": None})
helper.write({"accentColor": None})
report("accentColor" not in account.file() and (account.file() or {}).get("fromALaterImage"), "null-takes-the-key-out", account.file())

before = os.stat(account.path)
answers = [helper.write({"contrast": "high"}), helper.write({"accentColor": None})]
after = os.stat(account.path)
report([a.get("result") for a in answers] == ["done", "done"] and (before.st_ino, before.st_mtime_ns) == (after.st_ino, after.st_mtime_ns),
       "a-write-that-changes-nothing-writes-nothing", (answers, before.st_ino, after.st_ino))

kept = account.bytes()
wrong = [{"colorScheme": "dusk"}, {"accentColor": "red"}, {"contrast": 1}, {"isMotionReduced": "true"}, {"isColoringOtherApps": 1}, {"fromALaterImage": None},
         {"colorScheme": "light", "contrast": "high"}, {}, None, "dark"]
answers = [helper.write(w).get("result") for w in wrong]
report(answers == ["invalid"] * len(wrong) and account.bytes() == kept, "what-no-key-takes-is-invalid", answers)

woke = at_rest(helper.proc.pid)
report(woke == 0, "rest", f"{woke} wakeups")

# What is not the object expected: what was last understood stays.
last = {"colorScheme": "dark", "contrast": "high", "isMotionReduced": True}
helper.told(last)


def stays(name, make):
    make()
    line = helper.next(0.7)
    report(line is None, name, line)


def replaced(make):
    make(account.path + ".check")
    os.rename(account.path + ".check", account.path)


elsewhere = os.path.join(account.home, "elsewhere.json")
with open(elsewhere, "w") as f:
    json.dump({"colorScheme": "light"}, f)
stays("cut-short-changes-nothing", lambda: account.put(b'{"colorScheme":"li'))
stays("a-link-changes-nothing", lambda: replaced(lambda p: os.symlink(elsewhere, p)))
stays("a-pipe-changes-nothing", lambda: replaced(os.mkfifo))
stays("too-large-changes-nothing", lambda: account.put({"colorScheme": "light", "padding": "x" * 20_000}))
os.unlink(account.path)
report(helper.told({}), "no-file-is-the-defaults", helper.value)
report(helper.stop() == 0, "ends-with-its-input")


def broken(name, make, is_it):
    """A write where something else is in the file's place: it is put aside, unopened."""
    account = Account()
    make(account.path)
    helper = Helper(account)
    at_start = helper.value
    answer = helper.write({"colorScheme": "dark"})
    aside = os.path.join(account.folder, "appearance.json.broken")
    said = helper.said()
    report(at_start == value({}) and answer.get("result") == "done" and account.file() == {"colorScheme": "dark"}
           and stat.S_ISREG(os.lstat(account.path).st_mode) and is_it(aside) and said.count("kept as appearance.json.broken") == 1,
           name, (at_start, answer, said))
    helper.stop()
    return account


def holds(text):
    def check(path):
        if not os.path.exists(path):
            return False
        with open(path, "rb") as f:
            return f.read() == text
    return check


cut = broken("a-broken-file-is-put-aside", lambda p: open(p, "wb").write(b'{"mine":1,'), holds(b'{"mine":1,'))
# Broken again: the last one wins.
with open(cut.path, "wb") as f:
    f.write(b"[1]")
helper = Helper(cut)
helper.write({"contrast": "high"})
report(cut.bytes("appearance.json.broken") == b"[1]" and cut.file() == {"contrast": "high"}, "the-last-broken-one-is-kept", cut.bytes("appearance.json.broken"))
helper.stop()
large = json.dumps({"padding": "x" * 20_000}).encode()
broken("a-file-too-large-is-put-aside", lambda p: open(p, "wb").write(large), holds(large))

target_file = tempfile.NamedTemporaryFile(prefix="t1732-target-", delete=False)
target_file.write(b'{"contrast":"high"}')
target_file.close()
linked = broken("a-link-is-put-aside", lambda p: os.symlink(target_file.name, p),
                lambda p: os.path.islink(p) and os.readlink(p) == target_file.name)
report(holds(b'{"contrast":"high"}')(target_file.name), "the-link-is-not-written-through")
broken("a-pipe-is-put-aside", os.mkfifo, lambda p: os.path.exists(p) and stat.S_ISFIFO(os.lstat(p).st_mode))

account = Account()
os.mkdir(account.path)
helper = Helper(account)
answer = helper.write({"colorScheme": "dark"})
report(answer.get("result") == "unavailable" and os.path.isdir(account.path), "a-folder-in-its-place-is-left", answer)
helper.stop()

# A full disk: the new file cannot be written whole.
account = Account()
account.put({"colorScheme": "light", "mine": "x" * 100})
old = account.bytes()
helper = Helper(account, limit=64)
answer = helper.write({"colorScheme": "dark"})
report(answer.get("result") == "refused" and answer.get("detail") and account.bytes() == old and os.listdir(account.folder) == ["appearance.json"],
       "a-full-disk-leaves-the-old-file-whole", (answer, os.listdir(account.folder)))
helper.stop()
with open(account.path, "wb") as f:
    f.write(b"not json " * 20)
old = account.bytes()
helper = Helper(account, limit=8)
answer = helper.write({"colorScheme": "dark"})
report(answer.get("result") == "refused" and account.bytes() == old and os.listdir(account.folder) == ["appearance.json"],
       "a-full-disk-leaves-a-broken-file-where-it-is", (answer, os.listdir(account.folder)))
helper.stop()

account = Account()
account.put({"mine": "x" * (16 * 1024 - 20)})
old = account.bytes()
helper = Helper(account)
answer = helper.write({"colorScheme": "dark"})
report(answer.get("result") == "refused" and account.bytes() == old, "no-file-over-the-limit-is-made", answer)
helper.stop()

# Two writers. The check is one, held between its reading and its writing, and the helper the other.
account = Account()
account.put({})
helper = Helper(account)
lock = os.open(account.folder, os.O_RDONLY)
fcntl.flock(lock, fcntl.LOCK_EX)
read = account.file()
helper.send({"colorScheme": "dark"})
early, _ = helper.answer(0.6)
account.put({**read, "contrast": "high"})
fcntl.flock(lock, fcntl.LOCK_UN)
answer = early or helper.answer()[0]
report(early is None and (answer or {}).get("result") == "done" and account.file() == {"contrast": "high", "colorScheme": "dark"},
       "two-writers-lose-nothing", (early, answer, account.file()))

fcntl.flock(lock, fcntl.LOCK_EX)
old, began = account.bytes(), time.monotonic()
helper.send({"isMotionReduced": True})
answer, _ = helper.answer(8)
took = time.monotonic() - began
report((answer or {}).get("result") == "unavailable" and 1.9 <= took < 6 and account.bytes() == old, "a-lock-that-stays-is-waited-for-2-s", (answer, took))
fcntl.flock(lock, fcntl.LOCK_UN)
os.close(lock)

# And two helpers at once, each with a key of its own.
second = Helper(account)
for i in range(100):
    helper.send({"isMotionReduced": i % 2 == 1})
    second.send({"accentColor": f"#{i:06x}"})
done = [helper.answer()[0], second.answer()[0]]
report(all((a or {}).get("result") == "done" for a in done)
       and account.file() == {"contrast": "high", "colorScheme": "dark", "isMotionReduced": True, "accentColor": "#000063", "accentFollowsWallpaper": False},
       "two-helpers-at-once", (done, account.file()))
helper.stop()
second.stop()

# Not a folder where the folder should be, and one that would hold whoever opens it to read.
account = Account(is_made=False)
os.mkfifo(account.folder)
helper = Helper(account)
answer = helper.write({"colorScheme": "dark"})
report(answer.get("result") == "unavailable" and helper.stop() == 0, "a-pipe-for-the-folder-holds-nothing", answer)

# A home with no `config`: nothing is made in it.
account = Account(is_made=False)
os.rmdir(os.path.dirname(account.folder))
helper = Helper(account)
answer = helper.write({"colorScheme": "dark"})
report(answer.get("result") == "unavailable" and os.listdir(account.home) == [], "no-config-folder", answer)
helper.stop()

# The keyboard family is the same program on another file: its own keys, and nothing of the other's.
account = Account()
with open(os.path.join(account.folder, "keyboard.json"), "w") as f:
    json.dump({"shortcutKey": "alt", "fromALaterImage": 1}, f)
helper = Helper(account, family="keyboard")
report(helper.first == {"protocol": 1, "family": "keyboard"} and helper.value == {"source": "keyboard.settings", "state": "value", "value": {}},
       "keyboard.a-word-not-understood-is-not-set", (helper.first, helper.value))


def keyboard_write(value):
    result = helper.write(value).get("result")
    return result, json.loads(account.bytes("keyboard.json") or b"null")


got = keyboard_write({"shortcutKey": "control"})
report(got == ("done", {"shortcutKey": "control", "fromALaterImage": 1}), "keyboard.a-write-keeps-the-other-keys", got)
told = helper.next()
report(told == {"source": "keyboard.settings", "state": "value", "value": {"shortcutKey": "control"}}, "keyboard.the-change-is-told", told)
got = keyboard_write({"colorScheme": "dark"})
report(got[0] == "invalid" and account.bytes() is None, "keyboard.a-key-of-the-appearance-is-invalid", got)
got = keyboard_write({"shortcutKey": None})
report(got == ("done", {"fromALaterImage": 1}), "keyboard.null-is-the-default", got)
listed = [{"typing": "pinyin"}, {"layout": "ch", "variant": "fr"}, {"typing": "ofALaterImage"}, {"layout": "us"}]
for methods in (listed, listed[:1], []):
    got = keyboard_write({"methods": methods})
    report(got == ("done", {"fromALaterImage": 1, "methods": methods}) and helper.told({"methods": methods}), f"keyboard.{len(methods)}-methods-are-written", got)
for name, methods in {
    "one": {"typing": "korean"}, "twice": [{"typing": "korean"}] * 2, "too-many": [{"layout": f"l{n}"} for n in range(17)],
    "both": [{"typing": "korean", "layout": "us"}], "a-variant-alone": [{"variant": "fr"}], "no-name": [{"typing": ""}],
    "a-path": [{"layout": "../us"}], "a-number": [{"typing": 1}], "more": [{"layout": "us", "options": "x"}],
}.items():
    got = keyboard_write({"methods": methods})
    report(got == ("invalid", {"fromALaterImage": 1, "methods": []}), f"keyboard.methods-{name}-is-invalid", got)
got = keyboard_write({"isForgettingWords": True})
report(got == ("done", {"fromALaterImage": 1, "methods": [], "isForgettingWords": True}) and helper.told({"methods": [], "isForgettingWords": True}), "keyboard.words-are-asked-to-be-forgotten", got)
for value in (False, "true", "/home", 1):
    got = keyboard_write({"isForgettingWords": value})
    report(got[0] == "invalid" and got[1]["isForgettingWords"] is True, f"keyboard.forgetting-{value}-is-invalid", got)
helper.stop()

# The screen family: when it locks by itself.
account = Account()
with open(os.path.join(account.folder, "screen.json"), "w") as f:
    json.dump({"lockAfter": 5, "fromALaterImage": 1}, f)
helper = Helper(account, family="screen")
report(helper.first == {"protocol": 1, "family": "screen"} and helper.value == {"source": "screen.settings", "state": "value", "value": {}},
       "screen.too-short-a-time-is-not-set", (helper.first, helper.value))
for value in (30, 86400, "never"):
    result = helper.write({"lockAfter": value}).get("result")
    got = json.loads(account.bytes("screen.json") or b"null")
    report((result, got) == ("done", {"lockAfter": value, "fromALaterImage": 1}), f"screen.{value}-is-written", (result, got))
    helper.next()
for value in (29, 86401, 60.5, "off", True):
    result = helper.write({"lockAfter": value}).get("result")
    report(result == "invalid", f"screen.{value}-is-invalid", result)
result = helper.write({"lockAfter": None}).get("result")
report((result, json.loads(account.bytes("screen.json"))) == ("done", {"fromALaterImage": 1}), "screen.null-is-the-default", result)
helper.stop()

# The reopen family: whether the apps that were open are opened again (T1806).
account = Account()
helper = Helper(account, family="reopen")
report(helper.first == {"protocol": 1, "family": "reopen"} and helper.value == {"source": "reopen.settings", "state": "value", "value": {}},
       "reopen.no-file-is-nothing-set", (helper.first, helper.value))
for value in (False, True):
    answer = helper.write({"isReopeningApps": value})
    got = json.loads(account.bytes("reopen.json") or b"null")
    report(answer.get("result") == "done" and got == {"isReopeningApps": value} and helper.told({"isReopeningApps": value}),
           f"reopen.{value}-is-kept-and-told", (answer, got))
answers = [helper.write(value).get("result") for value in ({"isReopeningApps": "no"}, {"shortcutKey": "control"})]
report(answers == ["invalid"] * 2 and json.loads(account.bytes("reopen.json")) == {"isReopeningApps": True}, "reopen.what-the-key-does-not-take-is-invalid", answers)
answer = helper.write({"isReopeningApps": None})
report(answer.get("result") == "done" and json.loads(account.bytes("reopen.json")) == {}, "reopen.null-is-the-default", answer)
helper.stop()

# The network family: whether to look for sign-in pages. The same program, but a file that cannot be
# taken is not known: "nothing set" would be read as on.
NOT_KNOWN = {"source": "network.settings", "state": "unknown"}


def chosen(of):
    return {"source": "network.settings", "state": "value", "value": of}


class Network(Account):
    def __init__(self, is_made=True):
        super().__init__(is_made)
        self.path = os.path.join(self.folder, "network.json")

    def now(self):
        return json.loads(self.bytes("network.json") or b"null")


off = {"isSignInCheckOn": False}
account = Network()
helper = Helper(account, family="network")
report(helper.first == {"protocol": 1, "family": "network"} and helper.value == chosen({}), "network.no-file-is-nothing-set", (helper.first, helper.value))
answer = helper.write(off)
report(answer.get("result") == "done" and account.now() == off and helper.told(off), "network.a-choice-is-kept-and-told", (answer, account.now()))
account.put({"mine": 1})
report(helper.next() == chosen({}), "network.no-key-is-nothing-set")
answers = [helper.write(w).get("result") for w in ({"isSignInCheckOn": "false"}, {"shortcutKey": "control"})]
report(answers == ["invalid"] * 2 and account.now() == {"mine": 1}, "network.what-the-key-does-not-take-is-invalid", answers)


def locked():
    account.put(off)
    helper.next(0.5)
    os.chmod(account.path, 0)


def over(make):
    os.unlink(account.path)
    make(account.path)


elsewhere = os.path.join(account.home, "elsewhere.json")
with open(elsewhere, "w") as f:
    json.dump(off, f)
# Each from a choice that was known, and repaired by hand with nobody pressing anything.
for name, make in [("cut-short", lambda: account.put(b'{"isSignInCheckOn":fal')),
                   ("a-wrong-type", lambda: account.put({"isSignInCheckOn": "no"})),
                   ("null-in-the-file", lambda: account.put({"isSignInCheckOn": None})),
                   ("too-large", lambda: account.put({**off, "padding": "x" * 20_000})),
                   ("a-link", lambda: over(lambda p: os.symlink(elsewhere, p))),
                   ("a-pipe", lambda: over(os.mkfifo)),
                   ("cannot-be-read", locked)]:
    account.put(off)
    before = helper.told(off)
    make()
    got = helper.next()
    report(before and got == NOT_KNOWN, f"network.{name}-is-not-known", (before, got))
    account.put(off)
    got = helper.next()
    report(got == chosen(off), f"network.{name}-repaired-is-known-again", got)

os.chmod(account.path, 0)
helper.next()
answer = helper.write({"isSignInCheckOn": True})
line = helper.next(0.7)
os.chmod(account.path, 0o600)
report(answer.get("result") == "unavailable" and line is None and account.now() == off and helper.next() == chosen(off),
       "network.a-write-over-an-unread-file-fails", (answer, line, account.now()))

account.put(b"not json")
helper.next()
answer = helper.write(off)
report(answer.get("result") == "done" and account.now() == off and account.bytes("network.json.broken") == b"not json" and helper.told(off),
       "network.a-choice-over-a-broken-file-holds", (answer, account.now()))
os.unlink(account.path)
report(helper.next() == chosen({}), "network.the-file-taken-away-is-nothing-set")

# A folder that cannot be written: the write is told, and what is shown stays what the disk has.
account.put(off)
helper.told(off)
os.chmod(account.folder, 0o500)
answer = helper.write({"isSignInCheckOn": True})
line = helper.next(0.7)
os.chmod(account.folder, 0o700)
report(answer.get("result") == "refused" and answer.get("detail") and line is None and account.now() == off,
       "network.a-folder-that-cannot-be-written", (answer, line, account.now()))

# Another writer while one writes: neither loses anything.
lock = os.open(account.folder, os.O_RDONLY)
fcntl.flock(lock, fcntl.LOCK_EX)
helper.send({"isSignInCheckOn": True})
early, _ = helper.answer(0.6)
account.put({**off, "mine": 1})
fcntl.flock(lock, fcntl.LOCK_UN)
os.close(lock)
answer = early or helper.answer()[0]
report(early is None and (answer or {}).get("result") == "done" and account.now() == {"isSignInCheckOn": True, "mine": 1},
       "network.two-writers-lose-nothing", (early, answer, account.now()))
said = helper.said()
report("isSignInCheckOn" not in said, "network.no-line-says-the-choice", said)
helper.stop()

account = Network()
account.put(off)
helper = Helper(account, limit=8, family="network")
answer = helper.write({"isSignInCheckOn": True})
report(helper.value == chosen(off) and answer.get("result") == "refused" and account.now() == off and helper.next(0.7) is None,
       "network.a-full-disk-leaves-the-choice", (helper.value, answer))
helper.stop()

account = Network()
account.put(b"[")
helper = Helper(account, family="network")
report(helper.value == NOT_KNOWN, "network.broken-at-the-start-is-not-known", helper.value)
helper.stop()

# A file where the folder should be, or where `config` should be: not known, until it is gone.
for name, blocked in [("the-folder", lambda a: a.folder), ("config", lambda a: os.path.dirname(a.folder))]:
    account = Network(is_made=False)
    if name == "config":
        os.rmdir(blocked(account))
    with open(blocked(account), "w"):
        pass
    helper = Helper(account, family="network")
    answer = helper.write(off)
    report(helper.value == NOT_KNOWN and answer.get("result") == "unavailable", f"network.a-file-for-{name}-is-not-known", (helper.value, answer))
    os.unlink(blocked(account))
    got = helper.next()
    report(got == chosen({}), f"network.a-file-for-{name}-taken-away-is-nothing-set", got)
    helper.stop()

# Another name that comes and goes in a watched parent has nothing read again. `config` is turned to
# another folder, which the watch does not see, so that a read would tell another value.
account = Network(is_made=False)
config = os.path.dirname(account.folder)
watched, other = os.path.join(account.home, "watched"), os.path.join(account.home, "other")
os.rmdir(config)
os.makedirs(watched)
os.makedirs(os.path.join(other, "desktop"))
with open(os.path.join(other, "desktop", "network.json"), "w") as f:
    json.dump(off, f)
os.symlink(watched, config)
helper = Helper(account, family="network")
os.symlink(other, config + ".new")
os.rename(config + ".new", config)
with open(os.path.join(watched, "beside"), "w"):
    pass
os.unlink(os.path.join(watched, "beside"))
line = helper.next(0.7)
report(line is None, "network.another-name-going-wakes-no-read", line)
# The awaited name does: the watch above was on.
os.mkdir(os.path.join(watched, "desktop"))
got = helper.next()
report(got == chosen(off), "network.the-awaited-name-is-heard", got)
helper.stop()

# A second person's choice is their own.
first, second = Network(), Network()
first.put(off)
helpers = [Helper(first, family="network"), Helper(second, family="network")]
report([h.value for h in helpers] == [chosen(off), chosen({})], "network.each-account-its-own", [h.value for h in helpers])
for h in helpers:
    h.stop()

sys.exit(1 if failed else 0)
