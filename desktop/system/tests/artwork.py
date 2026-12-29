"""kit-artwork against stand-in players on a private session bus (T677, step 1).

    python3 tests/artwork.py TARGET_DIR [bound]

TARGET_DIR holds kit-artwork, kit-system-fake-artwork, kit-system-fake-player and kit-system (cargo's
release folder). Prints one PASS or FAIL line a case, and exits non-zero on any FAIL. With `bound`,
only the cases of a picture and the song it was read from.

The program checked is kit-system-fake-artwork: kit-artwork's own code with a stand-in for the
base's decoding helper, and control groups read from a file, since a check cannot put a process in
a sandboxed app's scope. What this cannot show, and the image's test must: a real sandboxed
player's scope and facts, the real decoder, and the unit's limits.

The cases: a picture inside the message, for any player; a file in each of a sandboxed app's five
folders; every file that is refused (another app's, above the folder, through a link at the end, in
the middle and in the folder's own place, a pipe, a folder, a socket, one too large, an empty one)
and, for each, that no decoder was started; a home whose top is root's (the rule for another owner's is
a unit test, artwork/src/folder.rs); every doubt about who the player is; the addresses not
followed; what the decoder is given; its answers that are not whole, or whole from one that then
failed; one file the player writes its next song's picture into; a request for another song or
address than the player says now; the requests that are not one; the caller closing, and the decoder
ending with it; a player that never answers; and that nothing is printed.

Then `kit-system player` with that program behind its socket, a run a connection as the service
manager starts them: a player that says one song and answers with another, or goes on between the
two, whose picture is never shown or kept with the first; one that is another song at each read,
read again and asked once more; nothing asked while the artwork is not watched; the song's picture
after the song's own line, with its number; a file its player writes late; a newer song canceling
the run of the last; a song with none; the limits on starts under a player that changes its address
or its song all the time; answers that are not whole; no socket at all; and the helper at rest.
"""
import base64, json, os, select, shutil, signal, socket, subprocess, sys, tempfile, threading, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "kit", "tests", "lib"))
from threads import switches  # noqa: E402

target = sys.argv[1]
ARTWORK = os.path.join(target, "kit-system-fake-artwork")
HELPER = os.path.join(target, "kit-system")
SHIPPED = os.path.join(target, "kit-artwork")
FAKE = os.path.join(target, "kit-system-fake-player")
SIDE = 128
failed = 0


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} artwork.{name}{': ' + detail if detail else ''}", flush=True)
    failed += not ok


# Not under /tmp: a path there is the app's own /tmp, and Home and the runtime folder never are.
state = tempfile.mkdtemp(prefix="t677-artwork-", dir="/var/tmp")
home, runtime = os.path.join(state, "home"), os.path.join(state, "runtime")
os.makedirs(home)
os.makedirs(runtime, 0o700)
groups, started = os.path.join(state, "groups"), os.path.join(state, "started")
open(groups, "w").close()
daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-address=1", "--print-pid=1",
                         f"--address=unix:path={os.path.join(state, 'bus')}"], capture_output=True, text=True, check=True)
bus_pid = int(daemon.stdout.split()[1])

# The stand-in decoder says what it was given, in a file, and answers what the picture's first word
# asks for.
decoder, release = os.path.join(state, "decoder"), os.path.join(state, "release")
with open(decoder, "w") as f:
    f.write(f"""#!/usr/bin/python3 -I
import fcntl, json, os, select, sys, time
given = os.pread(0, 64, 0)
seals = fcntl.fcntl(0, fcntl.F_GET_SEALS)
fds = sorted(os.listdir("/proc/self/fd"))
with open({started!r}, "a") as f:
    f.write(json.dumps(dict(pid=os.getpid(), args=sys.argv[1:], env=sorted(os.environ), seals=seals,
                            fds=fds, size=os.fstat(0).st_size)) + "\\n")
word = given.split(b" ")[0].decode()
line = dict(protocol=1, kind="png", width={SIDE}, height={SIDE}, color="srgb")
pixels = bytes([given[-1]]) * ({SIDE} * {SIDE} * 4)
if word == "error":
    line, pixels = dict(protocol=1, error="damaged"), b""
elif word == "wrong":
    line["height"] = 64
elif word == "short":
    pixels = pixels[:-1]
elif word == "long":
    pixels += b"x"
elif word == "endless":
    pixels = pixels * 400
elif word == "hang":  # until the other end of its output goes, as the base's decoder watches for it
    gone = select.poll()
    gone.register(1, 0)
    gone.poll(60000)
    sys.exit(1)
elif word == "hold":  # until the check lets it go on
    while not os.path.exists({release!r}):
        time.sleep(0.005)
elif word == "killed":  # as the kernel ends it, over the unit's memory
    os.write(1, json.dumps(line).encode() + b"\\n" + pixels[:1000])
    os.kill(os.getpid(), 9)
elif word == "silent":
    sys.exit(1)
os.write(1, json.dumps(line).encode() + b"\\n")
sys.stdout.buffer.write(pixels)
sys.stdout.flush()
if word == "failed":  # all of an answer, then the end of a failure
    os._exit(3)
""")
os.chmod(decoder, 0o755)
env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=daemon.stdout.split()[0], HOME=home, XDG_RUNTIME_DIR=runtime,
           KIT_FAKE_DECODER=decoder, KIT_FAKE_GROUPS=groups)


def digest(kind, data, d=0x6c62272e07bb014262b821756295c58d):
    """The published 128-bit FNV-1a of a part (its kind, its length, itself) after those before it:
    kit_artwork::song's, written a second time, so that a change of it is seen here."""
    for byte in kind + len(data).to_bytes(8, "little") + data:
        d = ((d ^ byte) * 0x0000000001000000000000000000013b) & ((1 << 128) - 1)
    return d


def wanted(track, title, address):
    """What a request asks for: the song (its id, its title, no artist, album or address) and its picture's address."""
    song = digest(b"s", f"/org/mpris/MediaPlayer2/Track/{track}".encode())
    song = digest(b"-", b"", song) if title is None else digest(b"s", title.encode(), song)
    for _ in ("artist", "album", "url"):
        song = digest(b"-", b"", song)
    return f"{song:032x}{digest(b's', address.encode()):032x}"


class Fake:
    """A stand-in player, a process of its own."""

    def __init__(self, name):
        self.proc = subprocess.Popen([FAKE, name], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env)
        self.buf, self.track, self.title, self.address = b"", 0, None, None
        assert self.line() == "fake-player: ready"
        _, _, self.unique, pid = self.line().split()
        self.pid = int(pid)

    def line(self):
        # Its lines are cut here: two may come in one read, and a buffered reader would hold the
        # second where `select` does not see it.
        while b"\n" not in self.buf:
            assert select.select([self.proc.stdout], [], [], 5)[0], "the stand-in player says nothing"
            chunk = os.read(self.proc.stdout.fileno(), 4096)
            assert chunk, "the stand-in player ended"
            self.buf += chunk
        line, _, self.buf = self.buf.partition(b"\n")
        return line.decode().strip()

    def names(self, address):
        self.tell({"title": "A", "artUrl": address})

    def tell(self, change):
        if "title" in change:
            self.title, self.track = change["title"], self.track + 1
        self.track = change.get("track", self.track)
        self.address = change.get("artUrl", self.address)
        self.proc.stdin.write((json.dumps(change) + "\n").encode())
        self.proc.stdin.flush()
        assert self.line() == "fake-player: set"

    def request(self):
        """The request for the song it has."""
        return f"{self.unique} {wanted(self.track, self.title, self.address or '')}\n".encode()


class Service:
    """The service manager's part: a run of the program for each connection to the socket, or what
    `answer` says in its place."""

    def __init__(self):
        self.path = os.path.join(runtime, "rouge-now-playing", "artwork")
        os.makedirs(os.path.dirname(self.path), exist_ok=True)
        self.listening = socket.socket(socket.AF_UNIX)
        self.listening.bind(self.path)
        self.listening.listen(8)
        self.starts, self.most, self.runs, self.answer = [], 0, [], None
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            try:
                connection, _ = self.listening.accept()
            except OSError:
                return
            self.starts.append(time.monotonic())
            if self.answer is not None:
                connection.recv(300)
                connection.sendall(self.answer)
                connection.close()
                continue
            # A run closes its connection a moment before it has ended.
            time.sleep(0.01)
            self.runs = [r for r in self.runs if r.poll() is None]
            self.runs.append(subprocess.Popen([ARTWORK], stdin=connection, env=env))
            self.most = max(self.most, len(self.runs))
            connection.close()

    def close(self):
        self.listening.shutdown(socket.SHUT_RDWR)
        self.listening.close()
        os.unlink(self.path)


class Helper:
    """`kit-system player`, as the app's package runs it."""

    def __init__(self):
        self.proc = subprocess.Popen([HELPER, "player"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env)
        self.buf, self.current, self.artwork, self.lines = b"", None, None, []
        self.until(lambda: self.current is not None)

    def watch(self, *sources):
        self.proc.stdin.write((json.dumps({"watch": sources}) + "\n").encode())
        self.proc.stdin.flush()

    def until(self, is_so, limit=5.0):
        """Reads its lines until `is_so`, or the limit; says whether it was so."""
        end = time.monotonic() + limit
        while not is_so():
            left = end - time.monotonic()
            if left <= 0 or not select.select([self.proc.stdout], [], [], left)[0]:
                return False
            chunk = os.read(self.proc.stdout.fileno(), 1 << 16)
            if not chunk:
                return False
            *whole, self.buf = (self.buf + chunk).split(b"\n")
            for line in map(json.loads, whole):
                self.lines.append((line.get("source"), line.get("value")))
                if line.get("source") == "player.current":
                    self.current = line.get("value")
                elif line.get("source") == "player.artwork":
                    self.artwork = line.get("value")
        return True

    def picture(self):
        """The fill letter of the song's picture; None for none; False for another song's."""
        if self.artwork is None or self.artwork["track"] != self.current["track"] or self.artwork["player"] != self.current["player"]:
            return False
        if self.artwork["pixels"] is None:
            return None
        pixels = base64.b64decode(self.artwork["pixels"], validate=True)
        return chr(pixels[0]) if len(pixels) == SIDE * SIDE * 4 and len(set(pixels)) == 1 else pixels[:20]

    def shows(self, title, picture, limit=5.0):
        since = time.monotonic()
        is_so = self.until(lambda: self.current["title"] == title and self.picture() == picture, limit)
        self.took = time.monotonic() - since
        return is_so

    def switches(self):
        return sum(switches(self.proc.pid).values())

    def end(self):
        self.proc.stdin.close()
        return self.proc.wait(5)


class Run:
    """One request, as the socket's unit starts one."""

    def __init__(self, request, program=ARTWORK):
        self.ours, theirs = socket.socketpair()
        self.since = time.monotonic()
        self.proc = subprocess.Popen([program], stdin=theirs, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=env)
        theirs.close()
        if request is not None:
            self.ours.sendall(request)

    def answer(self, limit=8):
        """All it answers, until it closes; then how it ended, its peak memory and what it printed."""
        got = b""
        self.ours.settimeout(limit)
        try:
            while chunk := self.ours.recv(65536):
                got += chunk
        except (TimeoutError, ConnectionResetError):
            pass
        self.took = time.monotonic() - self.since
        return got, self.end()

    def end(self):
        self.printed = self.proc.stdout.read()
        _, status, usage = os.wait4(self.proc.pid, 0)
        self.proc.returncode = os.waitstatus_to_exitcode(status)
        self.peak = usage.ru_maxrss
        self.ours.close()
        return self.proc.returncode


def starts():
    if not os.path.exists(started):
        return []
    with open(started) as f:
        return [json.loads(l) for l in f]


printed = []


def ask(player, address=None, program=ARTWORK):
    """The fill byte of the picture answered, None for `none`, "changed", or what else came; and the
    number of decoders started for it."""
    if address is not None:
        player.names(address)
    before = len(starts())
    run = Run(player.request(), program)
    got, status = run.answer()
    printed.append(run.printed)
    n = len(starts()) - before
    ask.last = run
    if got in (b"none\n", b"changed\n") and status == 0:
        return None if got == b"none\n" else "changed", n
    head, pixels = got[:8], got[8:]
    if head == b"picture\n" and len(pixels) == SIDE * SIDE * 4 and len(set(pixels)) == 1 and status == 0:
        return chr(pixels[0]), n
    return (status, got[:40], len(got)), n


def is_gone(start):
    """Whether a decoder has ended, collected or not."""
    try:
        with open(f"/proc/{start['pid']}/stat") as f:
            return f.read().rsplit(")", 1)[1].split()[0] == "Z"
    except FileNotFoundError:
        return True


def is_gone_soon(start, limit=0.5):
    end = time.monotonic() + limit
    while not is_gone(start) and time.monotonic() < end:
        time.sleep(0.005)
    return is_gone(start)


def write(path, data=b"ok A"):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(data)
    return path


def only_of_its_song(player):
    """The helper asks for one song, and the player says another by the time the program reads it:
    after one read, the helper's own."""
    a, b = inside(b"ok A"), inside(b"ok B")
    player.tell({"title": "Before", "status": "Playing", "artUrl": None})
    helper = Helper()
    helper.watch("player.artwork")
    helper.until(lambda: False, 0.3)

    def pictures(title, seconds):
        """Every picture there was a line of while the player's last word was `title`."""
        seen, end = set(), time.monotonic() + seconds
        while time.monotonic() < end:
            helper.until(lambda: False, 0.02)
            if helper.current["title"] == title and helper.picture():
                seen.add(helper.picture())
        return seen

    # A player that has gone on to B and never says so: nothing with the song it did say. It is read
    # whole a second later, and B's own picture comes with B.
    n = len(service.starts)
    player.tell({"title": "Lies", "track": 900, "artUrl": a, "atRead": {"afterReads": 1, "title": "Other", "track": 901, "artUrl": b}})
    seen = pictures("Lies", 0.8)
    is_still = helper.current["title"] == "Lies"
    is_b = helper.shows("Other", "B", 3)
    report(is_still and seen == set() and is_b and len(service.starts) - n == 2, "bound.answers-another",
           f"with its song: {sorted(seen)}; then, read whole, B with B's own: {is_b}, {len(service.starts) - n} runs")
    # And back on the song it said, in the same words: that one, with its own.
    player.tell({"title": "Lies", "track": 900, "artUrl": a})
    is_ = helper.shows("Lies", "A")
    report(is_, "bound.back-on-what-it-said", f"{helper.took * 1000:.0f} ms")
    helper.until(lambda: False, 2)
    # A player that answers with B once, and is on its song all the while.
    n = len(service.starts)
    player.tell({"title": "Once", "track": 905, "artUrl": inside(b"ok O"), "atRead": {"afterReads": 1, "title": "Not it", "track": 906, "artUrl": b, "isOnce": True}})
    is_ = helper.shows("Once", "O", 3)
    report(is_ and len(service.starts) - n == 2, "bound.answers-another-once", f"{helper.took * 1000:.0f} ms, {len(service.starts) - n} runs")
    # A player that has gone on to B, its word of it 0.4 s behind.
    n = len(service.starts)
    player.tell({"title": "A", "track": 910, "artUrl": a, "atRead": {"afterReads": 1, "title": "B", "track": 911, "artUrl": b, "announceAfter": 400}})
    seen = pictures("A", 0.3)
    is_b = helper.shows("B", "B")
    report(seen == set() and is_b, "bound.goes-on", f"with A: {sorted(seen)}; then B's own: {is_b}, {len(service.starts) - n} runs")
    # A again: its own picture, asked for, and not what came while it was wanted the first time.
    n = len(service.starts)
    player.tell({"title": "A", "track": 910, "artUrl": a})
    seen = pictures("A", 1.5)
    report(seen == {"A"} and len(service.starts) - n == 1, "bound.nothing-wrong-kept", f"with A again: {sorted(seen)}, {len(service.starts) - n} run")
    # A player whose word on the bus leaves its track's id out, which its answers have: they count.
    n = len(service.starts)
    player.tell({"signalTrack": False, "title": "Short", "track": 920, "artUrl": inside(b"ok S")})
    is_ = helper.shows("Short", "S", 3)
    helper.until(lambda: False, 1.5)
    report(is_ and helper.picture() == "S" and len(service.starts) - n == 1, "bound.says-less-than-it-answers",
           f"{helper.took * 1000:.0f} ms, {len(service.starts) - n} runs")
    # It says the same again, for a pause and a start: nothing is taken away, and nothing started.
    n, k, number = len(service.starts), len(helper.lines), helper.current["track"]
    player.tell({"status": "Paused"})
    player.tell({"status": "Playing"})
    helper.until(lambda: False, 1.5)
    numbers = {value["track"] for source, value in helper.lines[k:] if source == "player.current"}
    pictures_said = [value for source, value in helper.lines[k:] if source == "player.artwork"]
    report(numbers == {number} and not pictures_said and helper.picture() == "S" and len(service.starts) == n, "bound.says-the-same-again",
           f"{len(helper.lines) - k} lines, {len(pictures_said)} of the artwork, {len(service.starts) - n} runs")
    # And its next song.
    n = len(service.starts)
    player.tell({"title": "Short 2", "track": 921, "artUrl": inside(b"ok T")})
    is_ = helper.shows("Short 2", "T", 3)
    report(is_ and len(service.starts) - n == 1, "bound.says-less-the-next-song", f"{helper.took * 1000:.0f} ms, {len(service.starts) - n} runs")
    # A player that is another song each time it is asked: read whole once, asked twice, and left.
    n, k = len(service.starts), len(helper.lines)
    player.tell({"signalTrack": True, "title": "Never", "track": 930, "artUrl": a, "newAtEachRead": True})
    helper.until(lambda: False, 5)
    seen = [value for source, value in helper.lines[k:] if source == "player.artwork" and value["pixels"]]
    title, titles = helper.current["title"], [value["title"] for source, value in helper.lines[k:] if source == "player.current"]
    report(not seen and helper.picture() is None and title.startswith("read ") and len(set(titles)) == 2 and len(service.starts) - n == 2,
           "bound.never-the-same", f"titles {sorted(set(titles))}, {len(seen)} pictures, {len(service.starts) - n} runs in 5 s")
    player.tell({"newAtEachRead": False, "title": "After", "track": 940, "artUrl": b})
    is_ = helper.shows("After", "B")
    report(is_, "bound.then-as-before", f"{helper.took * 1000:.0f} ms")
    helper.end()


def put_in(entries):
    """The control group each process is in."""
    with open(groups, "w") as f:
        f.writelines(f"{pid} {group}\n" for pid, group in entries.items())


def inside(data):
    return "data:image/png;base64," + base64.b64encode(data).decode()


APP, OTHER_APP, INSTANCE = "org.example.Player", "org.example.Other", "4242"
SLICE = "/user.slice/user-1000.slice/user@1000.service/app.slice"
SCOPE = f"{SLICE}/app-flatpak-{APP}-{INSTANCE}.scope"
facts = os.path.join(runtime, ".flatpak", INSTANCE)
old_tmp = os.path.join(runtime, ".flatpak", APP, "tmp")
own_data = os.path.join(home, "apps", APP, "data")
own_cache = os.path.join(home, "apps", APP, "cache")
own_tmpdir = os.path.join(home, "apps", APP, "tmp")
# What it sees as /tmp is the same folder.
own_tmp = own_tmpdir
own_runtime = os.path.join(runtime, "app", APP)

try:
    player = Fake("a")
    if sys.argv[2:] == ["bound"]:
        service = Service()
        only_of_its_song(player)
        sys.exit(1 if failed else 0)
    # A process of the instance, as its pid file names one.
    member = subprocess.Popen(["sleep", "600"])

    def make_known():
        put_in({player.pid: SCOPE, member.pid: SCOPE})
        write(os.path.join(facts, "info"), f"[Application]\nname={APP}\n\n[Context]\nshared=ipc;\n".encode())
        write(os.path.join(facts, "pid"), str(member.pid).encode())

    # A player nobody knows: the picture inside its message, and no file.
    is_ = ask(player, inside(b"ok I"))
    report(is_ == ("I", 1), "inside", f"{is_}, {ask.last.took * 1000:.0f} ms, peak {ask.last.peak} KB")
    given = starts()[-1]
    all_seals = 1 | 2 | 4 | 8 | 32  # sealing, shrinking, growing, writing, being executed
    report(given["args"] == ["--fill", "128x128", "--max-source", "4096", "--max-seconds", "3"] and given["seals"] == all_seals
           and given["env"] in ([], ["LC_CTYPE"]) and given["size"] == 4 and set(given["fds"]) <= {"0", "1", "2", "3"},
           "decoder-given", json.dumps(given))
    own_file = write(os.path.join(own_tmp, "cover.png"))
    is_ = ask(player, "file:///tmp/cover.png")
    report(is_ == (None, 0), "file-unknown-player", str(is_))
    is_ = ask(player, inside(b"x" * (1 << 20)))
    report(is_[0] == "x", "inside-largest", f"{is_}, {ask.last.took * 1000:.0f} ms, peak {ask.last.peak} KB")
    is_ = ask(player, inside(b"x" * ((1 << 20) + 1)))
    report(is_ == (None, 0), "inside-too-large", str(is_))
    is_ = ask(player, inside(b"x" * (2 << 20)))
    report(is_ == ("changed", 0), "address-too-long-is-none", str(is_))

    # A sandboxed app's five folders.
    make_known()
    is_ = ask(player, "file:///tmp/cover.png")
    report(is_ == ("A", 1), "file-tmp", f"{is_}, {ask.last.took * 1000:.0f} ms, peak {ask.last.peak} KB")
    write(os.path.join(own_data, "data", "a b", "1.png"), b"ok D")
    is_ = ask(player, f"file://{home}/apps/{APP}/data/data/a%20b/1.png")
    report(is_ == ("D", 1), "file-data", str(is_))
    write(os.path.join(own_cache, "c.png"), b"ok C")
    is_ = ask(player, f"file://{home}/apps/{APP}/cache/c.png")
    report(is_ == ("C", 1), "file-cache", str(is_))
    # The folder that its TMPDIR names.
    write(os.path.join(own_tmpdir, "browser", "t.png"), b"ok T")
    is_ = ask(player, f"file://{home}/apps/{APP}/tmp/browser/t.png")
    report(is_ == ("T", 1), "file-tmpdir", str(is_))
    write(os.path.join(own_runtime, "c.png"), b"ok R")
    is_ = ask(player, f"file://{runtime}/app/{APP}/c.png")
    report(is_ == ("R", 1), "file-runtime", str(is_))
    write(os.path.join(own_tmp, "large.png"), b"x" * 9_999_999 + b"L")
    is_ = ask(player, "file:///tmp/large.png")
    report(is_[1] == 1 and is_[0] == "x", "file-largest", f"{is_}, {ask.last.took * 1000:.0f} ms, peak {ask.last.peak} KB")

    # Files refused, none of them ever given to a decoder.
    write(os.path.join(home, "Pictures", "private.png"))
    write(os.path.join(old_tmp, "cover.png"))
    for name in ("data", "cache", "tmp"):
        write(os.path.join(home, "apps", OTHER_APP, name, "cover.png"))
    write(os.path.join(home, "apps", APP, "config", "cover.png"))
    write(os.path.join(home, "apps", APP, "cover.png"))
    write(os.path.join(own_tmp, "over.png"), b"x" * 10_000_001)
    write(os.path.join(own_tmp, "empty.png"), b"")
    os.symlink(os.path.join(home, "Pictures", "private.png"), os.path.join(own_tmp, "link.png"))
    os.symlink("cover.png", os.path.join(own_tmp, "near-link.png"))
    os.symlink(os.path.join(home, "Pictures"), os.path.join(own_tmp, "folder-link"))
    for folder in (own_data, own_cache, own_runtime):
        os.symlink(os.path.join(home, "Pictures", "private.png"), os.path.join(folder, "link.png"))
    os.mkfifo(os.path.join(own_tmp, "pipe.png"))
    listening = socket.socket(socket.AF_UNIX)
    listening.bind(os.path.join(own_tmp, "s"))
    for name, address in {
        "person's": f"file://{home}/Pictures/private.png",
        "other-app-data": f"file://{home}/apps/{OTHER_APP}/data/cover.png",
        "other-app-cache": f"file://{home}/apps/{OTHER_APP}/cache/cover.png",
        "other-app-tmpdir": f"file://{home}/apps/{OTHER_APP}/tmp/cover.png",
        "own-config": f"file://{home}/apps/{APP}/config/cover.png",
        "beside-own-folders": f"file://{home}/apps/{APP}/cover.png",
        "own-facts": f"file://{runtime}/.flatpak/{INSTANCE}/info",
        "old-place-of-tmp": f"file://{old_tmp}/cover.png",
        "above": f"file:///tmp/../../{OTHER_APP}/tmp/cover.png",
        "above-escaped": f"file:///tmp/%2e%2e/%2e%2e/{OTHER_APP}/tmp/cover.png",
        "above-and-back": "file:///tmp/../tmp/cover.png",
        "above-runtime": f"file://{runtime}/app/{APP}/../../.flatpak/{INSTANCE}/info",
        "above-data": f"file://{home}/apps/{APP}/data/../../{OTHER_APP}/data/cover.png",
        "link": "file:///tmp/link.png",
        "above-tmpdir": f"file://{home}/apps/{APP}/tmp/../config/cover.png",
        "link-in-data": f"file://{home}/apps/{APP}/data/link.png",
        "link-in-cache": f"file://{home}/apps/{APP}/cache/link.png",
        "link-in-tmpdir": f"file://{home}/apps/{APP}/tmp/link.png",
        "link-in-runtime": f"file://{runtime}/app/{APP}/link.png",
        "link-within": "file:///tmp/near-link.png",
        "link-on-the-way": "file:///tmp/folder-link/private.png",
        "pipe": "file:///tmp/pipe.png",
        "socket": "file:///tmp/s",
        "folder": "file:///tmp/",
        "folder-itself": "file:///tmp",
        "too-large": "file:///tmp/over.png",
        "empty": "file:///tmp/empty.png",
        "missing": "file:///tmp/none.png",
        "etc": "file:///etc/passwd",
        "proc": "file:///proc/self/environ",
        "device": "file:///dev/zero",
        "tmp-neighbor": "file:///tmpx/cover.png",
        "web": "https://example.org/a.png",
        "web-plain": "http://127.0.0.1/a.png",
        "other-host": "file://example.org/tmp/cover.png",
        "no-scheme": "/tmp/cover.png",
    }.items():
        is_ = ask(player, address)
        report(is_ == (None, 0) and ask.last.took < 2, f"refused.{name}", f"{is_}, {ask.last.took * 1000:.0f} ms")
    # The app's own folder replaced by a link to a person's: the reason the walk starts above it.
    for name, folder, address in [
        ("data", own_data, f"file://{home}/apps/{APP}/data/private.png"),
        ("cache", own_cache, f"file://{home}/apps/{APP}/cache/private.png"),
        ("tmpdir", own_tmpdir, f"file://{home}/apps/{APP}/tmp/private.png"),
        ("app", os.path.dirname(own_data), f"file://{home}/apps/{APP}/data/private.png"),
        ("tmp", own_tmp, "file:///tmp/private.png"),
        ("runtime", own_runtime, f"file://{runtime}/app/{APP}/private.png"),
    ]:
        os.rename(folder, folder + ".away")
        os.symlink(os.path.join(home, "Pictures"), folder)
        if name == "app":
            os.makedirs(os.path.join(home, "Pictures", "data"), exist_ok=True)
            write(os.path.join(home, "Pictures", "data", "private.png"))
        is_ = ask(player, address)
        report(is_ == (None, 0), f"refused.folder-is-a-link.{name}", str(is_))
        os.unlink(folder)
        os.rename(folder + ".away", folder)
    # The five folders give again: what was refused was refused for the link.
    at_home = [f"file://{home}/apps/{APP}/{path}" for path in ("data/data/a%20b/1.png", "cache/c.png", "tmp/browser/t.png")]
    got = [ask(player, a) for a in ("file:///tmp/cover.png", *at_home, f"file://{runtime}/app/{APP}/c.png")]
    report(got == [("A", 1), ("D", 1), ("C", 1), ("T", 1), ("R", 1)], "folders-again", str(got))

    # A home whose top is root's, as on the system's image: /var/tmp is, and anyone may make a
    # folder in it. `apps` there is made here or the case fails, so what is taken away is this run's.
    root_home = "/var/tmp"
    apps = os.path.join(root_home, "apps")
    made = False
    try:
        assert os.stat(root_home).st_uid == 0 != os.getuid(), f"{root_home} is not root's, seen by an ordinary account"
        os.mkdir(apps)
        made = True
        env["HOME"] = root_home
        for name in ("data", "cache", "tmp"):
            write(os.path.join(apps, APP, name, "c.png"), f"ok {name[0].upper()}".encode())
        got = [ask(player, f"file://{apps}/{APP}/{name}/c.png") for name in ("data", "cache", "tmp")]
        report(got == [("D", 1), ("C", 1), ("T", 1)], "root-home.folders", str(got))
        # There as anywhere: the app's own folder replaced by a link to a person's.
        os.rename(os.path.join(apps, APP), os.path.join(apps, "away"))
        os.symlink(os.path.join(apps, "away"), os.path.join(apps, APP))
        is_ = ask(player, f"file://{apps}/{APP}/data/c.png")
        report(is_ == (None, 0), "root-home.folder-is-a-link", str(is_))
    except (AssertionError, OSError) as error:
        report(False, "root-home", str(error))
    finally:
        env["HOME"] = home
        if made:
            shutil.rmtree(apps)

    # Every doubt about who it is: no file, and the picture in its message still.
    stranger = subprocess.Popen(["sleep", "600"])
    ended = subprocess.Popen(["true"])
    ended.wait()
    doubts = {
        "no-group": lambda: put_in({member.pid: SCOPE}),
        "session-group": lambda: put_in({player.pid: "/user.slice/user-1000.slice/session-2.scope", member.pid: SCOPE}),
        "service-group": lambda: put_in({player.pid: f"{SLICE}/app-org.example.Player@1.service", member.pid: SCOPE}),
        "group-within": lambda: put_in({player.pid: SCOPE + "/inner", member.pid: SCOPE}),
        "other-instance": lambda: put_in({player.pid: SCOPE.replace(INSTANCE, "4243"), member.pid: SCOPE}),
        "facts-of-another-app": lambda: write(os.path.join(facts, "info"), f"[Application]\nname={OTHER_APP}\n".encode()),
        "facts-with-no-name": lambda: write(os.path.join(facts, "info"), b"[Context]\nshared=network;\n"),
        "no-facts": lambda: os.unlink(os.path.join(facts, "info")),
        "no-process-named": lambda: os.unlink(os.path.join(facts, "pid")),
        "process-in-another-group": lambda: (put_in({player.pid: SCOPE, stranger.pid: SLICE}), write(os.path.join(facts, "pid"), str(stranger.pid).encode())),
        "process-ended": lambda: write(os.path.join(facts, "pid"), str(ended.pid).encode()),
        "process-not-a-number": lambda: write(os.path.join(facts, "pid"), b"1 2"),
    }
    for name, make in doubts.items():
        make_known()
        make()
        file, inner = ask(player, "file:///tmp/cover.png"), ask(player, inside(b"ok I"))
        report(file == (None, 0) and inner == ("I", 1), f"doubt.{name}", f"file {file}, inside {inner}")
    make_known()
    is_ = ask(player, "file:///tmp/cover.png")
    report(is_ == ("A", 1), "known-again", str(is_))

    # A player that keeps one file: the next song's picture is in it already, and that song is said
    # while the picture is decoded for the one before.
    write(os.path.join(own_tmp, "cover.png"), b"hold B")
    player.tell({"title": "First", "artUrl": "file:///tmp/cover.png"})
    before = len(starts())
    run = Run(player.request())
    while len(starts()) == before:
        time.sleep(0.005)
    player.tell({"title": "Second"})
    open(release, "w").close()
    got, status = run.answer()
    printed.append(run.printed)
    report((got, status) == (b"changed\n", 0), "one-file.the-next-song's", f"{got[:40]}, status {status}")
    is_ = ask(player)
    report(is_ == ("B", 1), "one-file.its-own", str(is_))

    # The decoder's answers that are not a whole one, and its end with them.
    for word in ["error", "wrong", "short", "long", "endless", "killed", "silent", "failed"]:
        is_ = ask(player, inside(f"{word} x".encode()))
        report(is_ == (None, 1) and ask.last.took < 2, f"decoder-{word}", f"{is_}, {ask.last.took * 1000:.0f} ms")
    is_ = ask(player, inside(b"ok I"), SHIPPED)
    report(is_ == (None, 0), "shipped-takes-no-setting", f"kit-artwork itself runs no stand-in: {is_}")

    # Asked for another song, or another address, than the player says now: nothing is opened or
    # decoded, and the answer says so.
    player.tell({"title": "Now", "artUrl": inside(b"ok N")})
    for name, request in {
        "title": wanted(player.track, "Before", player.address),
        "track": wanted(player.track - 1, "Now", player.address),
        "address": wanted(player.track, "Now", inside(b"ok B")),
    }.items():
        before = len(starts())
        run = Run(f"{player.unique} {request}\n".encode())
        got, status = run.answer()
        printed.append(run.printed)
        report((got, status, len(starts()) - before) == (b"changed\n", 0, 0), f"another-song.{name}", f"{got[:40]}, status {status}")
    is_ = ask(player)
    report(is_ == ("N", 1), "another-song.its-own", str(is_))
    is_ = ask(player, "")
    report(is_ == ("changed", 0), "another-song.no-address-now", str(is_))

    # A player that says more than any does (9 MB of title): not opened, so not even another song.
    player.tell({"title": "x" * 9_000_000})
    run = Run(f"{player.unique} {wanted(player.track, 'Now', inside(b'ok N'))}\n".encode())
    got, status = run.answer()
    printed.append(run.printed)
    report((got, status) == (b"none\n", 0), "says-too-much", f"{got[:40]}, status {status}")
    player.names(inside(b"ok N"))

    # Requests that are not one.
    some = b"0" * 64
    for name, request, least, most in [
        ("well-known-name", b"org.mpris.MediaPlayer2.a " + some + b"\n", 0, 1),
        ("no-song", player.unique.encode() + b"\n", 0, 1),
        ("song-cut-short", player.unique.encode() + b" " + some[1:] + b"\n", 0, 1),
        ("song-not-a-number", player.unique.encode() + b" " + some[1:] + b"g\n", 0, 1),
        ("address", b"file:///tmp/cover.png\n", 0, 1),
        ("too-long", b":1." + b"1" * 300 + b"\n", 0, 1),
        ("too-long-no-end", b":1." + b"1" * 5000, 0, 1),
        ("not-whole", b":1.1", 0.9, 1.6),
        ("nothing", None, 0.9, 1.6),
    ]:
        run = Run(request)
        got, status = run.answer()
        printed.append(run.printed)
        report(got == b"" and status == 1 and least <= run.took <= most, f"request.{name}", f"{got[:40]}, status {status}, {run.took * 1000:.0f} ms")
    run = Run(b":1.99999 " + some + b"\n")
    got, status = run.answer()
    printed.append(run.printed)
    report((got, status) == (b"none\n", 0), "request.nobody", f"{got[:40]}, status {status}")

    # The caller closes while the decoder is at work: both end at once.
    player.names(inside(b"hang x"))
    before = len(starts())
    run = Run(player.request())
    while len(starts()) == before:
        time.sleep(0.01)
    at = time.monotonic()
    run.ours.close()
    run.printed = run.proc.stdout.read()
    status = run.proc.wait(5)
    took = time.monotonic() - at
    printed.append(run.printed)
    is_ended = is_gone_soon(starts()[-1])
    report(status == 0 and took < 0.2 and is_ended, "caller-closes",
           f"status {status}, {took * 1000:.0f} ms; the decoder {'ended' if is_ended else 'STILL THERE'}, by its output's other end alone")

    # A decoder that never answers, and a player that never does: the whole run is bounded.
    run = Run(player.request())
    got, status = run.answer()
    printed.append(run.printed)
    report(got == b"" and status == 1 and 4.8 <= run.took <= 5.6 and is_gone_soon(starts()[-1]), "decoder-hangs", f"{got[:40]}, status {status}, {run.took:.2f} s")
    os.kill(player.pid, signal.SIGSTOP)
    run = Run(player.request())
    got, status = run.answer()
    printed.append(run.printed)
    os.kill(player.pid, signal.SIGCONT)
    report((got, status) == (b"none\n", 0) and 1.9 <= run.took <= 2.6, "player-hangs", f"{got[:40]}, status {status}, {run.took:.2f} s")

    # A picture is shown, and kept, only for the song it was read from.
    service = Service()
    only_of_its_song(player)
    service.starts.clear()

    # The helper, asking.
    player.tell({"title": "One", "status": "Playing", "artUrl": inside(b"ok 1")})
    helper = Helper()
    helper.until(lambda: False, 1.0)
    report(helper.current["title"] == "One" and helper.artwork is None and not service.starts, "asked.not-unwatched",
           f"{len(service.starts)} runs, no line of it")
    helper.watch("player.current", "player.artwork")
    is_ = helper.shows("One", "1")
    report(is_ and len(service.starts) == 1, "asked.watched", f"{helper.took * 1000:.0f} ms after the watch, {len(service.starts)} run")
    helper.lines.clear()
    player.tell({"title": "Two", "artUrl": inside(b"ok 2")})
    is_ = helper.shows("Two", "2")
    order = [(s.split(".")[1], bool(v.get("pixels"))) for s, v in helper.lines]
    report(is_ and order == [("current", False), ("artwork", False), ("artwork", True)], "asked.new-song", f"{helper.took * 1000:.0f} ms; lines {order}")
    n = len(service.starts)
    player.tell({"status": "Paused"})
    player.tell({"status": "Playing", "length": 5_000_000})
    helper.until(lambda: False, 0.5)
    report(helper.picture() == "2" and len(service.starts) == n, "asked.same-song", f"{len(service.starts) - n} more runs for a pause and a length")
    player.tell({"title": "Three", "artUrl": None})
    report(helper.shows("Three", None), "asked.no-address")

    make_known()
    late = os.path.join(own_tmp, "late.png")
    n = len(service.starts)
    player.tell({"title": "Late", "artUrl": "file:///tmp/late.png"})
    first = helper.shows("Late", None)
    helper.until(lambda: False, 0.5)
    write(late, b"ok L")
    is_ = helper.shows("Late", "L")
    report(first and is_ and len(service.starts) - n == 2, "asked.file-written-late", f"{len(service.starts) - n} runs")

    time.sleep(3)
    player.tell({"title": "Slow", "artUrl": inside(b"hang x")})
    helper.shows("Slow", None)
    helper.until(lambda: False, 0.5)
    player.tell({"title": "Quick", "artUrl": inside(b"ok Q")})
    is_ = helper.shows("Quick", "Q")
    report(is_ and helper.took < 1 and service.most == 1, "asked.newer-cancels",
           f"{helper.took * 1000:.0f} ms with the last one's decoder hanging; {service.most} run at once at most")

    # A player that changes its address, then its song, ten times a second.
    time.sleep(3)
    for name, change, seconds, is_one_song in [
        ("address", lambda i: {"artUrl": inside(b"ok %d" % i)}, 14, True),
        ("song", lambda i: {"title": f"S{i}", "artUrl": inside(b"ok %d" % (i % 10))}, 8, False),
    ]:
        # To a helper of its own, whose places are its own.
        helper.end()
        helper = Helper()
        helper.watch("player.artwork")
        n, since = len(service.starts), time.monotonic()
        for i in range(seconds * 10):
            player.tell(change(i))
            helper.until(lambda: False, 0.1)
        got, over = len(service.starts) - n, time.monotonic() - since
        most = 10 if is_one_song else 4 + int(over)
        report(3 <= got <= most and service.most == 1, f"asked.limit-{name}", f"{got} runs in {over:.1f} s of changes, at most {most}")
    last = f"S{8 * 10 - 1}"
    report(helper.shows(last, "9", 3), "asked.then-the-latest", f"{helper.took * 1000:.0f} ms after the last change")

    # One that goes on so has twenty places, which come back one every three seconds: its last song
    # has the next of them, and another's picture comes at once.
    for i in range(270):
        last = f"T{i}"
        player.tell({"title": last, "artUrl": inside(b"ok %d" % (i % 10))})
        helper.until(lambda: False, 0.1)
    is_served, took = helper.shows(last, "9", 4), helper.took
    got, most = len(service.starts) - n, 21 + int((time.monotonic() - since) / 3)
    report(is_served and most - 3 <= got <= most, "asked.limit-long", f"{got} runs, at most {most}; the last song's after {took * 1000:.0f} ms")
    other = Fake("other")
    other.tell({"title": "Other", "status": "Playing", "artUrl": inside(b"ok O")})
    is_ = helper.shows("Other", "O")
    report(is_ and helper.took < 1, "asked.one-leaves-the-others-some", f"{helper.took * 1000:.0f} ms")
    other.proc.stdin.close()
    other.proc.wait(5)

    # Answers that are not whole; to a new helper, whose places are its own.
    helper.end()
    helper = Helper()
    helper.watch("player.artwork")
    report(helper.shows(last, "9"), "asked.a-second-helper")
    for i, (name, answer) in enumerate({"short": b"picture\n" + b"x" * 65535, "long": b"picture\n" + b"x" * 65537, "nothing": b"", "other": b"x" * 65544}.items()):
        n, service.answer = len(service.starts), answer
        player.tell({"title": f"B{i}", "artUrl": inside(b"ok B")})
        is_ = helper.shows(f"B{i}", None)
        helper.until(lambda: len(service.starts) > n, 2)
        helper.until(lambda: False, 0.2)
        report(is_ and helper.picture() is None and len(service.starts) == n + 1, f"asked.answer-{name}", str(helper.picture()))
        time.sleep(1)
    service.answer = None

    n, before = len(service.starts), helper.switches()
    helper.until(lambda: False, 10)
    after = helper.switches()
    report(after == before and len(service.starts) == n, "asked.at-rest", f"{after - before} wakeups of any thread in 10 s, a player playing")
    helper.watch("player.current")
    player.tell({"title": "Unwatched", "artUrl": inside(b"ok U")})
    helper.until(lambda: False, 0.5)
    report(helper.current["title"] == "Unwatched" and len(service.starts) == n, "asked.no-longer-watched", f"{len(service.starts) - n} runs")
    service.close()
    helper.watch("player.artwork")
    player.tell({"title": "No socket", "artUrl": inside(b"ok N")})
    report(helper.shows("No socket", None), "asked.no-socket")
    report(helper.end() == 0, "asked.ends-with-its-app")

    report(not any(printed), "says-nothing", f"{len(printed)} runs; printed {[p for p in printed if p][:3]}")
finally:
    for name in ("member", "stranger"):
        if name in globals():
            globals()[name].kill()
    for name in ("player", "helper"):
        if name in globals():
            globals()[name].proc.kill()
    for start in starts():
        try:
            with open(f"/proc/{start['pid']}/cmdline", "rb") as f:
                if decoder.encode() in f.read():
                    os.kill(start["pid"], signal.SIGKILL)
        except (FileNotFoundError, ProcessLookupError):
            pass
    os.kill(bus_pid, signal.SIGTERM)
    shutil.rmtree(state, ignore_errors=True)
sys.exit(1 if failed else 0)
