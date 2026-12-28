"""The helper's wallpaper family over account folders made for it (T1528): the desktop's own copy of
the picture chosen, the file that names it, and every reason for which nothing is chosen.

    python3 tests/wallpaper.py TARGET_DIR

TARGET_DIR holds kit-system-fake-helper (cargo's release folder), whose picture helper is the one
written here: a picture is a file that says what the helper is to answer. Prints one PASS or FAIL
line a case, and exits non-zero on any FAIL.
"""
import fcntl, json, os, resource, select, shutil, signal, socket, stat, subprocess, sys, tempfile, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "tests", "lib"))
from threads import switches  # noqa: E402

HELPER = os.path.join(sys.argv[1], "kit-system-fake-helper")
SOURCE = "wallpaper.settings"
failed = 0
root = tempfile.mkdtemp(prefix="t1528-wallpaper-")
tried, decoder = os.path.join(root, "tried"), os.path.join(root, "picture-helper")
with open(decoder, "w") as f:
    f.write(f"""#!{sys.executable}
import json, os, sys, time
asked = json.loads(os.pread(0, 4096, 0))
os.write(os.open({tried!r}, os.O_WRONLY | os.O_APPEND | os.O_CREAT, 0o600), (json.dumps([asked["name"], sys.argv[1:], sorted(set(os.environ) - {{"LC_CTYPE"}})]) + "\\n").encode())
time.sleep(asked.get("wait", 0))
if "error" in asked:
    print(json.dumps({{"protocol": 1, "error": asked["error"], "detail": "from the file"}}))
    sys.exit(1)
w, h = map(int, sys.argv[sys.argv.index("--fill") + 1].split("x"))
print(json.dumps({{"protocol": 1, "kind": "png", "width": w, "height": h, "color": "srgb"}}), flush=True)
sys.stdout.buffer.write(bytes(w * h * 4 - asked.get("short", 0)))
""")
os.chmod(decoder, 0o700)
# (LC_CTYPE is Python's own, set as it starts with no language.)


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} wallpaper.{name}{': ' + str(detail) if detail != '' and not ok else ''}", flush=True)
    failed += not ok


def picture(name, folder=root, **says):
    path = os.path.join(folder, name)
    with open(path, "w") as f:
        json.dump({"name": name, **says}, f)
    return path


def tries():
    if not os.path.exists(tried):
        return []
    with open(tried) as f:
        return [json.loads(line) for line in f]


class Account:
    def __init__(self):
        self.home = tempfile.mkdtemp(prefix="account-", dir=root)
        self.folder = os.path.join(self.home, "config", "desktop")
        self.copies = os.path.join(self.folder, "wallpapers")
        self.path = os.path.join(self.folder, "wallpaper.json")
        os.makedirs(os.path.dirname(self.folder))

    def file(self):
        if not os.path.exists(self.path):
            return None
        with open(self.path) as f:
            return json.load(f)

    def there(self):
        return sorted(os.listdir(self.copies)) if os.path.isdir(self.copies) else []

    def copy(self):
        """The copy that the file names, by what is in it; None where it is not the only one."""
        name = (self.file() or {}).get("picture")
        if name is None or self.there() != [name]:
            return None
        with open(os.path.join(self.copies, name)) as f:
            return json.load(f)["name"]


class Helper:
    def __init__(self, account, limit=None, decoder=decoder):
        def limited():
            # The write that would pass the limit fails, as on a full disk, and ends nothing.
            signal.signal(signal.SIGXFSZ, signal.SIG_IGN)
            resource.setrlimit(resource.RLIMIT_FSIZE, (limit, limit))

        self.log = tempfile.TemporaryFile()
        self.proc = subprocess.Popen([HELPER, "wallpaper"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=subprocess.DEVNULL if limit else self.log,
                                     env=dict(os.environ, HOME=account.home, KIT_FAKE_UNITS=root, KIT_FAKE_DECODER=decoder),
                                     preexec_fn=limited if limit else None)
        self.buf, self.ids = b"", 0
        self.first = self.next()
        self.value = (self.next() or {}).get("value")

    def next(self, timeout=10.0):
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
            self.value = line.get("value")
        return line

    def send(self, value):
        self.ids += 1
        self.proc.stdin.write((json.dumps({"write": SOURCE, "id": self.ids, "value": value}) + "\n").encode())
        self.proc.stdin.flush()
        return self.ids

    def answer(self, id):
        while (line := self.next()) is not None:
            if line.get("write") == id:
                return line.get("result"), line.get("detail")
        return None

    def choose(self, picture):
        return self.answer(self.send({"picture": picture}))

    def told(self, value, timeout=5.0):
        end = time.monotonic() + timeout
        while self.value != value and self.next(max(0, end - time.monotonic())) is not None:
            pass
        return self.value == value

    def stop(self):
        self.proc.stdin.close()
        try:
            return self.proc.wait(10)
        except subprocess.TimeoutExpired:
            self.proc.kill()
            return None


account = Account()
helper = Helper(account)
report(helper.first == {"protocol": 1, "family": "wallpaper"} and helper.value == {}, "no-file-is-the-gradient", (helper.first, helper.value))
answer = helper.choose(None)
report(answer == ("done", None) and account.file() is None, "none-where-none-is-makes-no-file", answer)

beach = picture("beach")
answer = helper.choose(beach)
name = (account.file() or {}).get("picture") or "none"
report(answer == ("done", None) and account.copy() == "beach", "a-choice-is-a-copy-that-the-file-names", (answer, account.file(), account.there()))
report(helper.told({"picture": os.path.join(account.copies, name)}), "an-app-is-told-where-the-copy-is", helper.value)
mode = stat.S_IMODE(os.stat(os.path.join(account.copies, name)).st_mode) if account.there() else None
report(mode == 0o600, "the-copy-is-the-persons-alone", mode)
report(tries() == [["beach", ["--fill", "64x64", "--kinds", "jpeg,png,webp,avif,jxl,tiff,bmp,gif"], []]],
       "it-is-drawn-once-with-nothing-of-ours", tries())
os.unlink(beach)
hills = os.path.join(root, "link")
os.symlink(picture("hills"), hills)
answer = helper.choose(hills)
report(answer == ("done", None) and account.copy() == "hills", "the-next-one-takes-its-place-and-its-copy-goes", (answer, account.there()))
odd = os.path.join(os.fsencode(root), b"odd-\xff.jpg")
os.rename(picture("odd"), odd)
answer = helper.choose(list(odd))
report(answer == ("done", None) and account.copy() == "odd", "a-path-that-is-no-text", (answer, account.there()))
helper.told({"picture": os.path.join(account.copies, account.file()["picture"])})

# Whatever is refused leaves the wallpaper as it is, and no copy behind.
before, value = account.file(), helper.value


def refuses(name, path, wanted):
    answer = helper.choose(path)
    kept = account.file() == before and account.copy() == "odd" and helper.next(0.3) is None
    ok = answer is not None and (answer == wanted if wanted[1] is not None else answer[0] == wanted[0])
    report(ok and kept, name, (answer, account.file(), account.there()))


for word in ("unsupported", "damaged", "tooLarge", "outOfTime"):
    refuses(f"the-picture-helper-says-{word}", picture(f"bad-{word}", error=word), ("refused", word))
for word in ("cannotConfine", "badRequest", "failed"):
    refuses(f"the-picture-helper-says-{word}", picture(f"bad-{word}", error=word), ("unavailable", f"the picture helper: {word}"))
refuses("the-picture-helper-says-less-than-a-picture", picture("short", short=1), ("unavailable", "the picture helper: failed"))
refuses("nothing-is-there", os.path.join(root, "gone.jpg"), ("refused", "notFound"))
refuses("a-folder", root, ("refused", "notAFile"))
fifo, plug = os.path.join(root, "fifo"), os.path.join(root, "plug")
os.mkfifo(fifo)
refuses("a-pipe-holds-nothing", fifo, ("refused", "notAFile"))
listener = socket.socket(socket.AF_UNIX)
listener.bind(plug)
refuses("a-socket", plug, ("refused", "notAFile"))
shut = picture("shut")
os.chmod(shut, 0)
if os.getuid() == 0:
    report(False, "one-that-may-not-be-read", "not judged: this check is not to run as root")
else:
    refuses("one-that-may-not-be-read", shut, ("refused", "notReadable"))
large = os.path.join(root, "large")
with open(large, "w") as f:
    f.truncate(512 * 1024 * 1024 + 1)
count = len(tries())
refuses("a-file-over-the-helpers-limit", large, ("refused", "tooLarge"))
report(len(tries()) == count, "a-file-over-the-limit-is-not-tried", len(tries()) - count)
os.unlink(large)
wrong = [{"picture": "beach.jpg"}, {"picture": ""}, {"picture": 1}, {"picture": [47, 256]}, {"picture": {}}, {"other": beach}, {}, None, {"picture": hills, "other": 1}]
answers = [helper.answer(helper.send(w)) for w in wrong]
report(answers == [("invalid", None)] * len(wrong) and account.file() == before, "what-the-key-does-not-take-is-invalid", answers)

# What a writer that was ended left is removed; what one is making, and what is not ours, stays.
left, making, mine = "a1", "a2", "mine.txt"
for name in (left, making, mine):
    picture(name, account.copies)
held = os.open(os.path.join(account.copies, making), os.O_RDONLY)
fcntl.flock(held, fcntl.LOCK_EX)
answer = helper.choose(hills)
name = (account.file() or {}).get("picture") or "none"
report(answer == ("done", None) and account.there() == sorted([name, making, mine]), "what-was-left-goes-and-what-is-being-made-stays", (answer, account.there()))
os.close(held)
os.unlink(os.path.join(account.copies, mine))

# A newer choice while one is made.
count = len(tries())
ids = [helper.send({"picture": picture("slow", wait=1.5)})]
end = time.monotonic() + 10
while len(tries()) == count and time.monotonic() < end:
    time.sleep(0.02)
ids += [helper.send({"picture": picture(n)}) for n in ("second", "third")]
answers = [helper.answer(i) for i in ids]
report(answers == [("superseded", None), ("superseded", None), ("done", None)] and account.copy() == "third", "the-newest-choice-wins", (answers, account.there()))
report([t[0] for t in tries()[count:]] == ["slow", "third"], "one-that-is-over-is-not-tried", tries()[count:])

helper.told({"picture": os.path.join(account.copies, (account.file() or {}).get("picture") or "none")})
time.sleep(0.5)
start = sum(switches(helper.proc.pid).values())
time.sleep(3)
woke = sum(switches(helper.proc.pid).values()) - start
report(woke == 0, "rest", f"{woke} wakeups")

answer = helper.choose(None)
report(answer == ("done", None) and account.file() == {} and account.there() == [] and helper.told({}), "the-gradient-again-keeps-no-copy", (answer, account.file(), account.there()))

# The app goes as soon as it has asked.
helper.send({"picture": picture("last", wait=0.5)})
report(helper.stop() == 0 and account.copy() == "last", "a-choice-is-finished-when-the-app-has-gone", (account.file(), account.there()))
helper.log.seek(0)
said = helper.log.read().decode()
report(said == "", "no-line-says-what-was-chosen", said)

# What is in the file is a copy's name, or nothing.
for text in ("../screen.json", "/etc/passwd", "..", "A1"):
    with open(account.path, "w") as f:
        json.dump({"picture": text}, f)
    helper = Helper(account)
    report(helper.value == {}, f"the-file-names-{text}", helper.value)
    helper.stop()

# A full disk: the copy cannot be written whole.
account = Account()
helper = Helper(account, limit=64)
answer = helper.choose(picture("wide", padding="x" * 200))
report(answer == ("refused", "noSpace") and account.there() == [] and account.file() is None, "a-full-disk", (answer, account.there()))
helper.stop()

helper = Helper(account, decoder="/nonexistent")
answer = helper.choose(picture("unseen"))
report(answer is not None and answer[0] == "unavailable" and account.there() == [], "no-picture-helper", (answer, account.there()))
helper.stop()

# Two helpers, each with choices of its own.
two = [Helper(account), Helper(account)]
sent = [(h, h.send({"picture": picture(f"of-{i}-{n}")})) for n in range(5) for i, h in enumerate(two)]
answers = [h.answer(i) for h, i in sent]
report({a[0] if a else None for a in answers} <= {"done", "superseded"} and answers[-1] == answers[-2] == ("done", None) and account.copy() in ("of-0-4", "of-1-4"),
       "two-helpers-at-once-leave-one-copy", (answers, account.file(), account.there()))
for h in two:
    h.stop()

shutil.rmtree(root, ignore_errors=True)
sys.exit(1 if failed else 0)
