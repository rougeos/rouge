"""The accent that follows the wallpaper (T2949), over account folders made for it: the appearance
and wallpaper families together, as setup and Settings run them.

    python3 tests/accent.py TARGET_DIR

TARGET_DIR holds kit-system-fake-helper (cargo's release folder), whose picture helper is the one
written here: a picture is a file that says which colors it is painted in, in bands. Prints one PASS
or FAIL line a case, and exits non-zero on any FAIL.
"""
import fcntl, json, os, resource, select, shutil, signal, subprocess, sys, tempfile, time

HELPER = os.path.join(sys.argv[1], "kit-system-fake-helper")
OURS = {"yellow": "#f0b100", "green": "#00c950", "teal": "#00bba7", "blue": "#2b7fff", "purple": "#8e51ff", "red": "#fb2c36"}
failed = 0
root = tempfile.mkdtemp(prefix="t2949-accent-")
decoder = os.path.join(root, "picture-helper")
with open(decoder, "w") as f:
    f.write(f"""#!{sys.executable}
import json, os, sys, time
asked = json.loads(os.pread(0, 4096, 0))
time.sleep(asked.get("wait", 0))
if "error" in asked:
    print(json.dumps({{"protocol": 1, "error": asked["error"]}}))
    sys.exit(1)
w, h = map(int, sys.argv[sys.argv.index("--fill") + 1].split("x"))
print(json.dumps({{"protocol": 1, "kind": "png", "width": w, "height": h, "color": "srgb"}}), flush=True)
rows, done, share = 0, 0, 0
for color, part in asked.get("paint", [["#808080", 1]]):
    share += part
    rows = round(h * share) - done
    done += rows
    sys.stdout.buffer.write((bytes.fromhex(color[1:]) + b"\\xff") * w * rows)
sys.stdout.buffer.write((b"\\0\\0\\0\\xff") * w * (h - done))
""")
os.chmod(decoder, 0o700)


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} accent.{name}{': ' + str(detail) if detail != '' and not ok else ''}", flush=True)
    failed += not ok


def picture(name, *paint, side=None, **says):
    """A picture painted in `paint`: colors, or (color, share). `side` is what its side file holds."""
    path = os.path.join(tempfile.mkdtemp(prefix="pictures-", dir=root), name)
    bands = [[p, 1 / len(paint)] if isinstance(p, str) else list(p) for p in paint] or [["#808080", 1]]
    with open(path, "w") as f:
        json.dump({"name": name, "paint": bands, **says}, f)
    if side is not None:
        with open(path + ".json", "wb") as f:
            f.write(side if isinstance(side, bytes) else json.dumps(side).encode())
    return path


def sided(accent, **more):
    return {"version": 1, "accent": accent, **more}


class Account:
    def __init__(self):
        self.home = tempfile.mkdtemp(prefix="account-", dir=root)
        self.folder = os.path.join(self.home, "config", "desktop")
        os.makedirs(self.folder)

    def path(self, name):
        return os.path.join(self.folder, name + ".json")

    def file(self, name="appearance"):
        if not os.path.isfile(self.path(name)):
            return None
        with open(self.path(name)) as f:
            return json.load(f)

    def put(self, name, value):
        with open(self.path(name) + ".check", "w") as f:
            json.dump(value, f)
        os.rename(self.path(name) + ".check", self.path(name))

    def look(self):
        """The switch and the color, as the file has them."""
        file = self.file() or {}
        return file.get("accentFollowsWallpaper"), file.get("accentColor")


class Helper:
    def __init__(self, account, family, limit=None):
        def limited():
            signal.signal(signal.SIGXFSZ, signal.SIG_IGN)
            resource.setrlimit(resource.RLIMIT_FSIZE, (limit, limit))

        self.source = f"{family}.settings"
        self.proc = subprocess.Popen([HELPER, family], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                                     env=dict(os.environ, HOME=account.home, KIT_FAKE_UNITS=root, KIT_FAKE_DECODER=decoder),
                                     preexec_fn=limited if limit else None)
        self.buf, self.ids, self.value = b"", 0, None
        self.next()
        self.next()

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

    def send(self, key, value):
        self.ids += 1
        self.proc.stdin.write((json.dumps({"write": self.source, "id": self.ids, "value": {key: value}}) + "\n").encode())
        self.proc.stdin.flush()
        return self.ids

    def answer(self, id):
        while (line := self.next(20)) is not None:
            if line.get("write") == id:
                return line.get("result")
        return None

    def write(self, key, value):
        return self.answer(self.send(key, value))

    def told(self, is_it, timeout=5.0):
        end = time.monotonic() + timeout
        while not (self.value is not None and is_it(self.value)):
            if self.next(max(0, end - time.monotonic())) is None:
                return False
        return True

    def stop(self):
        self.proc.stdin.close()
        try:
            return self.proc.wait(20)
        except subprocess.TimeoutExpired:
            self.proc.kill()
            return None


class Desk:
    """An account with a helper of each family."""

    def __init__(self):
        self.account = Account()
        self.looks, self.wall = Helper(self.account, "appearance"), Helper(self.account, "wallpaper")

    def choose(self, path):
        return self.wall.write("picture", path)

    def follow(self, on=True):
        return self.looks.write("accentFollowsWallpaper", on)

    def look(self):
        return self.account.look()

    def stop(self):
        self.looks.stop()
        self.wall.stop()


# Nobody has chosen: the wallpaper changes nothing.
desk = Desk()
report(desk.wall.value == {} and desk.looks.value == {}, "nothing-chosen-says-nothing", (desk.wall.value, desk.looks.value))
answer = desk.choose(picture("Sunset.webp", "#3a8ee6", side=sided("#db6639")))
report(answer == "done" and desk.look() == (None, None), "with-no-choice-made-a-picture-leaves-the-accent", (answer, desk.look()))
report(desk.wall.told(lambda v: v.get("choice") == "picture" and v.get("picture")), "a-picture-is-told-as-the-choice", desk.wall.value)

# Turning it on matches the present picture at once, by its side file and not by its colors.
answer = desk.follow()
report(answer == "done" and desk.look() == (True, "#db6639"), "turning-it-on-matches-at-once", (answer, desk.look()))
report(desk.looks.told(lambda v: v == {"accentFollowsWallpaper": True, "accentColor": "#db6639"}), "an-app-is-told-both-and-nothing-else", desk.looks.value)

# While it is on, the accent goes with each picture.
glacier = picture("Glacier.webp", "#d04020", side=sided("#368ad8", other=1))
answer = desk.choose(glacier)
report(answer == "done" and desk.look() == (True, "#368ad8"), "a-new-picture-brings-its-color", (answer, desk.look()))

# Turning it off keeps the color; the next picture changes nothing.
answer = desk.follow(False)
desk.choose(picture("Spectrum.webp", side=sided("#9565db")))
report(answer == "done" and desk.look() == (False, "#368ad8"), "off-keeps-the-color", (answer, desk.look()))
answer = desk.follow()
report(answer == "done" and desk.look() == (True, "#9565db"), "on-again-matches-the-present-one", (answer, desk.look()))

# Choosing by hand turns it off: another color, the same one, and the default.
for name, color in (("another-color", "#00c950"), ("the-same-color", "#9565db"), ("the-default", None)):
    desk.follow()
    answer = desk.looks.write("accentColor", color)
    report(answer == "done" and desk.look() == (False, color), f"choosing-{name}-by-hand-turns-it-off", (answer, desk.look()))

# With no choice made, a choice by hand is one against following.
fresh = Desk()
answer = fresh.looks.write("accentColor", None)
report(answer == "done" and fresh.look() == (False, None), "a-hand-choice-before-the-switch-turns-it-off", (answer, fresh.look()))
answer = fresh.looks.write("accentFollowsWallpaper", None)
report(answer == "done" and fresh.look() == (None, None), "the-switch-can-be-put-back-to-nobody-chose", (answer, fresh.look()))
answers = [fresh.looks.write("accentFollowsWallpaper", w) for w in ("yes", 1)]
report(answers == ["invalid"] * 2 and fresh.look() == (None, None), "the-switch-is-true-or-false", answers)
answers = [fresh.looks.write("accentMatchedTo", "0000000000000000")]
report(answers == ["invalid"], "what-the-helper-notes-is-not-written-by-an-app", answers)

# No wallpaper chosen, and the gradient: the accent stays, and the two are told apart.
answer = fresh.follow()
report(answer == "done" and fresh.look() == (True, None), "on-with-no-wallpaper-changes-no-color", (answer, fresh.look()))
answer = fresh.choose(None)
report(answer == "done" and fresh.wall.told(lambda v: v == {"choice": "gradient"}), "the-gradient-by-hand-is-told", (answer, fresh.wall.value))
again = Helper(fresh.account, "wallpaper")
report(again.value == {"choice": "gradient"}, "and-is-still-told-after-a-restart", again.value)
again.stop()
report(fresh.look() == (True, None), "the-gradient-changes-no-color", fresh.look())
fresh.choose(glacier)
answer = fresh.choose(None)
report(answer == "done" and fresh.look() == (True, "#368ad8") and fresh.wall.told(lambda v: v == {"choice": "gradient"}), "the-gradient-after-a-picture-keeps-its-color", (answer, fresh.look(), fresh.wall.value))

# A picture that is refused changes nothing.
desk.choose(glacier)
desk.follow()
before = (desk.account.file(), desk.account.file("wallpaper"))
answer = desk.choose(picture("bad", side=sided("#db6639"), error="damaged"))
report(answer == "refused" and (desk.account.file(), desk.account.file("wallpaper")) == before, "a-refused-picture-leaves-the-accent", (answer, desk.look()))

# Two quick changes: the last one, with its own color.
first = desk.wall.send("picture", picture("slow", side=sided("#111111"), wait=60))
time.sleep(0.3)
second = desk.wall.send("picture", picture("quick", side=sided("#222222")))
answers = [desk.wall.answer(first), desk.wall.answer(second)]
report(answers == ["superseded", "done"] and desk.look() == (True, "#222222"), "the-last-of-two-wins-with-its-color", (answers, desk.look()))
ids = [desk.wall.send("picture", picture(f"n{n}", side=sided(f"#00000{n}"))) for n in range(5)]
answers = [desk.wall.answer(i) for i in ids]
report(answers[-1] == "done" and desk.look() == (True, "#000004"), "and-of-five", (answers, desk.look()))

# The side file is read when the picture is chosen: it is not needed later.
kept = picture("kept", "#3a8ee6", side=sided("#ABCDEF"))
desk.follow(False)
desk.choose(kept)
os.unlink(kept + ".json")
os.unlink(kept)
desk.follow()
report(desk.look() == (True, "#ABCDEF"), "the-color-is-kept-with-the-copy", desk.look())

# Without a side file that is understood, the nearest of our accents to the picture's main color.
table = [
    ("sky", ["#3a8ee6"], "blue"), ("leaf", ["#3cb043"], "green"), ("water", ["#1aa99a"], "teal"),
    ("violet", ["#8b5cf6"], "purple"), ("crimson", ["#c8102e"], "red"), ("gold", ["#e0a800"], "yellow"),
    ("navy", ["#10245c"], "blue"), ("pale-sky", ["#a8c8f0"], "blue"),
    ("mostly-gray-with-a-blue-part", [("#808080", 0.6), ("#2060c0", 0.4)], "blue"),
    ("two-blues-and-a-red", [("#2060c0", 0.4), ("#3a8ee6", 0.35), ("#c8102e", 0.25)], "blue"),
    ("gray", ["#808080"], None), ("black-and-white", ["#000000", "#ffffff"], None), ("warm-gray", ["#8a8580"], None),
    ("very-mixed", ["#c8102e", "#e0a800", "#3cb043", "#1aa99a", "#3a8ee6", "#8b5cf6"], None),
    ("half-and-half", ["#c8102e", "#3a8ee6"], None),
    ("a-speck-of-red", [("#c8102e", 0.05), ("#808080", 0.95)], None),
]
desk.follow()
for name, paint, wanted in table:
    desk.choose(picture("start", side=sided("#123456")))
    answer = desk.choose(picture(name, *paint))
    color = OURS[wanted] if wanted else "#123456"
    report(answer == "done" and desk.look() == (True, color), f"a-persons-own-{name}", (answer, desk.look(), color))

# Side files that are not understood: the picture is a person's own.
bad = {
    "another-version": {"version": 2, "accent": "#db6639"}, "no-version": {"accent": "#db6639"},
    "version-as-text": {"version": "1", "accent": "#db6639"}, "bad-json": b"{", "not-an-object": b"[1]",
    "too-large": sided("#db6639", pad="x" * 5000), "a-named-color": sided("orange"), "a-short-color": sided("#fff"),
    "not-hex": sided("#zzzzzz"), "no-color": {"version": 1},
}
for name, side in bad.items():
    desk.choose(picture("start", side=sided("#123456")))
    answer = desk.choose(picture(name, "#3a8ee6", side=side))
    report(answer == "done" and desk.look() == (True, OURS["blue"]), f"a-side-file-with-{name}", (answer, desk.look()))
for name, make in (("a-link", lambda at: os.symlink(picture("real", side=sided("#db6639")) + ".json", at)), ("a-pipe", os.mkfifo), ("a-folder", os.mkdir)):
    desk.choose(picture("start", side=sided("#123456")))
    path = picture(name, "#3a8ee6")
    make(path + ".json")
    answer = desk.choose(path)
    report(answer == "done" and desk.look() == (True, OURS["blue"]), f"a-side-file-that-is-{name}", (answer, desk.look()))

# A picture chosen before this version has no color kept: turning it on reads the copy.
old = Desk()
old.choose(picture("old", "#3cb043"))
file = old.account.file("wallpaper")
old.account.put("wallpaper", {"picture": file["picture"], "mine": 1})
old.account.put("appearance", {"contrast": "high", "later": [1]})
answer = old.follow()
report(answer == "done" and old.look() == (True, OURS["green"]), "a-copy-from-before-is-read-again", (answer, old.look()))
report(old.account.file().get("later") == [1] and old.account.file("wallpaper").get("mine") == 1, "keys-not-known-are-kept", (old.account.file(), old.account.file("wallpaper")))

# Ended between the two files: the next helper puts them right.
half = Desk()
half.follow()
half.choose(picture("one", side=sided("#111111")))
looks = half.account.file() or {}
half.choose(picture("two", side=sided("#222222")))
half.stop()
for family in ("appearance", "wallpaper"):
    half.account.put("appearance", looks)
    helper = Helper(half.account, family)
    report(half.look() == (True, "#222222"), f"a-half-state-is-put-right-by-the-{family}-helper", half.look())
    helper.stop()
# But a color set by another writer, the picture staying, is left.
half.account.put("appearance", dict(half.account.file() or {}, accentColor="#333333"))
helper = Helper(half.account, "appearance")
report(half.look() == (True, "#333333"), "another-writers-color-is-left", half.look())
helper.stop()

# With nothing to put right, a helper's start waits for no writer.
lock = os.open(half.account.folder, os.O_RDONLY)
fcntl.flock(lock, fcntl.LOCK_EX)
for family in ("appearance", "wallpaper"):
    began = time.monotonic()
    helper = Helper(half.account, family)
    took = time.monotonic() - began
    report(helper.value is not None and took < 1.5, f"the-{family}-helper-starts-while-another-writes", (took, helper.value))
    helper.stop()
fcntl.flock(lock, fcntl.LOCK_UN)
os.close(lock)

# A write that cannot be made whole changes neither file.
full = Desk()
full.follow()
full.choose(picture("one", side=sided("#111111")))
full.wall.stop()
full.account.put("appearance", dict(full.account.file(), pad="x" * 300))
before = (full.account.file(), full.account.file("wallpaper"))
full.wall = Helper(full.account, "wallpaper", limit=250)
answer = full.choose(picture("2", side=sided("#222222")))
report(answer != "done" and (full.account.file(), full.account.file("wallpaper")) == before, "a-full-disk-changes-neither", (answer, full.look()))
report(not any(n.endswith(".new") for n in os.listdir(full.account.folder)), "and-leaves-no-new-file", os.listdir(full.account.folder))
full.wall.stop()
# With no appearance file that can be read, the picture is still chosen.
os.unlink(full.account.path("appearance"))
os.mkdir(full.account.path("appearance"))
full.wall = Helper(full.account, "wallpaper")
answer = full.choose(picture("3", side=sided("#333333")))
report(answer == "done" and full.account.file("wallpaper") != before[1], "an-appearance-file-that-cannot-be-read-stops-no-picture", answer)

for d in (desk, fresh, old, full):
    d.stop()
shutil.rmtree(root, ignore_errors=True)
sys.exit(1 if failed else 0)
