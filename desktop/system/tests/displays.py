"""The helper's display family (T3209): what it says of the compositor's file of the screens, and
the writes of the person's chosen sizes.

    python3 tests/displays.py TARGET_DIR

TARGET_DIR holds kit-system (cargo's release folder). Prints one PASS or FAIL line a case, and
exits non-zero on any FAIL. The compositor is stood in for by its file, and by a thread that
answers the wishes beside it.
"""
import json, os, select, subprocess, sys, tempfile, threading, time

HELPER = os.path.join(sys.argv[1], "kit-system")
SOURCE = "display.settings"
MINE, THEIRS = "0a1b2c3d4e5f6071", "89abcdef01234567"
failed = 0


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} displays.{name}{': ' + str(detail) if detail != '' and not ok else ''}", flush=True)
    failed += not ok


def put(path, what):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path + ".check", "w") as f:
        f.write(what if isinstance(what, str) else json.dumps(what))
    os.rename(path + ".check", path)


class Account:
    """A home and a runtime folder of its own."""

    def __init__(self):
        self.home = tempfile.mkdtemp(prefix="t3209-home-")
        self.runtime = tempfile.mkdtemp(prefix="t3209-run-")
        os.makedirs(os.path.join(self.home, "config"))
        self.kept = os.path.join(self.home, "config", "desktop", "screen-size.json")
        self.told = os.path.join(self.runtime, "rouge-compositor", "displays.json")

    def file(self):
        if not os.path.exists(self.kept):
            return None
        with open(self.kept) as f:
            text = f.read()
        try:
            return json.loads(text)
        except ValueError:
            return text


class Compositor(threading.Thread):
    """Answers each new wish as `say` has it (None: nothing), and notes what the choice file
    held as it was asked."""

    def __init__(self, account):
        super().__init__(daemon=True)
        self.account, self.say, self.wishes, self.seen = account, "applied", [], None
        self.start()

    def run(self):
        path = os.path.join(self.account.runtime, "rouge-compositor", "wish.json")
        while True:
            time.sleep(0.01)
            try:
                with open(path) as f:
                    wish = json.load(f)
                if wish["wish"] == self.seen:
                    continue
                self.seen = wish["wish"]
                self.wishes.append((wish["screen"], wish["size"], self.account.file()))
                if self.say is not None:
                    with open(self.account.told) as f:
                        told = json.load(f)
                    told["answers"] = [{"wish": wish["wish"], "result": self.say}]
                    put(self.account.told, told)
            except (OSError, ValueError, KeyError):
                pass


class Helper:
    def __init__(self, account, env=None):
        env = dict(os.environ, HOME=account.home, XDG_RUNTIME_DIR=account.runtime) if env is None else env
        self.proc = subprocess.Popen([HELPER, "display"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env)
        self.buf, self.ids, self.value = b"", 0, None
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
        if "state" in line:
            self.value = line
        return line

    def told(self, state, value=None, timeout=5.0):
        wanted = {"source": SOURCE, "state": state, **({} if value is None else {"value": value})}
        end = time.monotonic() + timeout
        while self.value != wanted:
            if self.next(max(0, end - time.monotonic())) is None:
                return False
        return True

    def write(self, value, before_end=None):
        self.ids += 1
        self.proc.stdin.write((json.dumps({"write": SOURCE, "id": self.ids, "value": value}) + "\n").encode())
        self.proc.stdin.flush()
        if before_end is not None:
            before_end()
        end = time.monotonic() + 8
        while True:
            line = self.next(max(0, end - time.monotonic()))
            if line is None or line.get("write") == self.ids:
                self.detail = (line or {}).get("detail")
                return (line or {}).get("result")

    def stop(self):
        self.proc.stdin.close()
        try:
            return self.proc.wait(5)
        except subprocess.TimeoutExpired:
            self.proc.kill()


def screen(monitor, is_built_in):
    size = {"width": 1440, "height": 900}
    return {"id": monitor, "isBuiltIn": is_built_in, "sizes": [size], "default": size, "now": size}


size = lambda width, height: {"width": width, "height": height}

account = Account()
helper = Helper(account)
report(helper.first == {"protocol": 1, "family": "display"} and helper.told("unknown"), "no-file-is-not-known", (helper.first, helper.value))
screens = {"screens": [screen(MINE, True), screen(THEIRS, False)]}
put(account.told, screens)
report(helper.told("value", screens), "the-compositors-screens-are-told-as-it-comes", helper.value)
changed = {"screens": [dict(screen(MINE, True), now=size(1280, 800), chosen=size(1680, 1050), problem="failed")]}
put(account.told, changed)
report(helper.told("value", changed), "and-each-change", helper.value)
put(account.told, "{")
report(helper.told("unknown"), "a-file-that-cannot-be-taken-is-not-known", helper.value)
put(account.told, {"screens": []})
report(helper.told("value", {"screens": []}), "no-screen-is-an-empty-list", helper.value)
os.remove(account.told)
report(helper.told("unknown"), "the-file-gone-is-not-known", helper.value)
put(account.told, screens)
helper.told("value", screens)

report(account.file() is None, "nothing-is-written-unasked", account.file())
compositor = Compositor(account)
result = helper.write({"screen": THEIRS, "size": size(1920, 1080)})
report((result, account.file()) == ("done", {THEIRS: [1920, 1080]}), "a-size-is-kept", (result, account.file()))
report(compositor.wishes == [(THEIRS, [1920, 1080], None)], "it-is-asked-of-the-compositor-before-it-is-kept", compositor.wishes)
absent = "ffffffffffffffff"
result = helper.write({"screen": absent + "-2", "size": size(1600, 900)})
report((result, account.file()) == ("done", {THEIRS: [1920, 1080], absent: [1600, 900]}), "a-screen-that-is-not-there-is-no-error", (result, account.file()))
result = helper.write({"screen": THEIRS, "isDefault": True})
report((result, account.file()) == ("done", {absent: [1600, 900]}), "the-default-keeps-nothing", (result, account.file()))
report([w[:2] for w in compositor.wishes[1:]] == [(THEIRS, None)], "the-default-is-shown-first-too-and-an-absent-screen-is-not-asked", compositor.wishes)

kept = {absent: [1600, 900]}
for word in ("not_offered", "too_large", "failed"):
    compositor.say = word
    result = helper.write({"screen": THEIRS, "size": size(1920, 1080)})
    report((result, helper.detail, account.file()) == ("refused", word, kept), f"{word}-is-told-and-not-kept", (result, helper.detail, account.file()))
compositor.say = "superseded"
result = helper.write({"screen": THEIRS, "size": size(1920, 1080)})
report((result, account.file()) == ("superseded", kept), "one-overtaken-is-not-kept", (result, account.file()))
compositor.say = "gone"
result = helper.write({"screen": THEIRS, "size": size(1920, 1080)})
report((result, account.file()) == ("unknown", kept), "a-screen-unplugged-while-tried-is-not-kept", (result, account.file()))
compositor.say = None
started = time.monotonic()
result = helper.write({"screen": THEIRS, "size": size(1920, 1080)})
report((result, account.file()) == ("unknown", kept) and time.monotonic() - started < 7, "no-word-in-time-is-not-known-and-not-kept", (result, account.file()))


def replaced():
    time.sleep(0.5)
    put(os.path.join(account.runtime, "rouge-compositor", "wish.json"), {"wish": "another", "screen": MINE, "size": None})


result = helper.write({"screen": THEIRS, "size": size(1920, 1080)}, replaced)
report((result, account.file()) == ("superseded", kept), "one-whose-wish-another-replaced-is-superseded", (result, account.file()))
compositor.say = "applied"
told = account.told
os.remove(told)
result = helper.write({"screen": THEIRS, "size": size(1920, 1080)})
report((result, account.file()) == ("unavailable", kept), "with-the-screens-not-known-nothing-is-kept", (result, account.file()))
put(told, screens)

# The helper ended while it waits.
compositor.say = None
asked = len(compositor.wishes)
other = Helper(account)
other.proc.stdin.write((json.dumps({"write": SOURCE, "id": 1, "value": {"screen": THEIRS, "size": size(1920, 1080)}}) + "\n").encode())
other.proc.stdin.flush()
end = time.monotonic() + 5
while len(compositor.wishes) == asked and time.monotonic() < end:
    time.sleep(0.01)
other.proc.kill()
other.proc.wait()
time.sleep(0.3)
report(len(compositor.wishes) == asked + 1 and account.file() == kept, "a-helper-ended-in-between-keeps-nothing", account.file())
compositor.say = "applied"
for value in ({"screen": "eDP-1", "size": size(1440, 900)}, {"screen": MINE, "size": size(0, 900)}, {"screen": MINE},
              {"screen": MINE, "size": size(1440, 900), "isDefault": True}, {"screen": "../x", "isDefault": True}):
    result = helper.write(value)
    report((result, account.file()) == ("invalid", {absent: [1600, 900]}), f"{json.dumps(value)}-is-invalid", (result, account.file()))

# What an earlier compositor kept, by the connector's name.
put(account.kept, {"eDP-1": [1440, 900]})
result = helper.write({"screen": THEIRS, "size": size(1920, 1080)})
report((result, account.file()) == ("done", {"eDP-1": [1440, 900], THEIRS: [1920, 1080]}), "another-screens-choice-leaves-the-old-entry", (result, account.file()))
result = helper.write({"screen": MINE, "isDefault": True})
report((result, account.file()) == ("done", {THEIRS: [1920, 1080]}), "the-built-in-screens-default-takes-the-old-entry-too", (result, account.file()))
put(account.kept, {"eDP-1": [1440, 900]})
result = helper.write({"screen": MINE, "size": size(1680, 1050)})
report((result, account.file()) == ("done", {MINE: [1680, 1050]}), "and-so-does-its-choice", (result, account.file()))
put(account.kept, "{")
result = helper.write({"screen": MINE, "size": size(1680, 1050)})
report((result, account.file()) == ("done", {MINE: [1680, 1050]}) and os.path.exists(account.kept + ".broken"), "a-broken-file-is-put-aside", (result, account.file()))
report(helper.stop() == 0, "it-ends-with-its-input")

# What an app in a sandbox has: no session's runtime folder, and a home of its own.
bare = Account()
env = {"PATH": os.environ["PATH"], "HOME": bare.home}
helper = Helper(bare, env)
report(helper.told("noService"), "with-no-runtime-folder-there-is-no-service", helper.value)
result = helper.write({"screen": THEIRS, "size": size(1920, 1080)})
report((result, bare.file()) == ("unavailable", None), "and-nothing-can-be-chosen", (result, bare.file()))
helper.stop()

sys.exit(1 if failed else 0)
