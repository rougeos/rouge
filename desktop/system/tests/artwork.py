"""kit-artwork against stand-in players on a private session bus (T677, step 1).

    python3 tests/artwork.py TARGET_DIR [bound|web]

TARGET_DIR holds kit-artwork, kit-system-fake-artwork, kit-system-fake-player and kit-system (cargo's
release folder). Prints one PASS or FAIL line a case, and exits non-zero on any FAIL. With `bound`,
only the cases of a picture and the song it was read from; with `web`, only those of a web address.

The program checked is kit-system-fake-artwork: kit-artwork's own code with a stand-in for the
base's decoding helper, and control groups read from a file, since a check cannot put a process in
a sandboxed app's scope. What this cannot show, and the image's test must: a real sandboxed
player's scope and facts, the real decoder, and the unit's limits.

The cases: a picture inside the message, for any player; a file in each of a sandboxed app's five
folders; every file that is refused (another app's, above the folder, through a link at the end, in
the middle and in the folder's own place, a pipe, a folder, a socket, one too large, an empty one)
and, for each, that no decoder was started; a home whose top is root's (the rule for another owner's is
a unit test, artwork/src/folder.rs); every doubt about who the player is; the addresses not
followed; a web address (the second step: who may have one, which addresses are connected to, a server
that redirects, is slow, endless, too large, lies or shows another certificate, what the web client holds,
and a probe in its place that can reach nothing); what the decoder is given; its answers that are not whole, or whole from one that then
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
import base64, json, os, select, shutil, signal, socket, ssl, subprocess, sys, tempfile, threading, time
import resource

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
sockets = []
for fd in fds:
    try:
        if os.readlink("/proc/self/fd/" + fd).startswith("socket:"):
            sockets.append(fd)
    except OSError:
        pass
with open({started!r}, "a") as f:
    f.write(json.dumps(dict(pid=os.getpid(), args=sys.argv[1:], env=sorted(os.environ), seals=seals,
                            fds=fds, sockets=sockets, size=os.fstat(0).st_size)) + "\\n")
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

    def __init__(self, request, program=ARTWORK, also=(), as_three=False, environment=None):
        self.ours, theirs = socket.socketpair()
        self.since = time.monotonic()
        self.proc = subprocess.Popen([program], stdin=theirs, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=dict(env, **(environment or {})),
                                     pass_fds=also, close_fds=not as_three, preexec_fn=(lambda: os.dup2(0, 3)) if as_three else None)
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


# The web (step 2). The names are a file, the server is here whatever address was judged, and the
# fake writes down what was looked up and connected to (fake-artwork/src/web.rs).
PUBLIC = "93.184.216.34"
PUBLIC6 = "2606:4700::1"
PICTURES = {"/a": b"ok A", "/b": b"ok B", "/large": b"x" * 9_999_999 + b"L"}


class Web:
    """A TLS server of the check's own certificate authority. What a path does is its name."""

    def __init__(self):
        def openssl(*words):
            subprocess.run(["openssl", *words], check=True, capture_output=True, cwd=state)

        def authority(name):
            openssl("req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1", "-nodes", "-days", "2",
                    "-keyout", f"{name}.key", "-out", f"{name}.pem", "-subj", f"/CN={name}",
                    "-addext", "basicConstraints=critical,CA:TRUE", "-addext", "keyUsage=critical,keyCertSign")

        def leaf(name, by, names):
            openssl("req", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1", "-nodes", "-keyout", f"{name}.key",
                    "-out", f"{name}.csr", "-subj", "/CN=covers")
            with open(os.path.join(state, f"{name}.ext"), "w") as f:
                f.write(f"subjectAltName={names}\nbasicConstraints=CA:FALSE\nextendedKeyUsage=serverAuth\n")
            openssl("x509", "-req", "-in", f"{name}.csr", "-CA", f"{by}.pem", "-CAkey", f"{by}.key", "-CAcreateserial",
                    "-days", "2", "-extfile", f"{name}.ext", "-out", f"{name}.pem")

        authority("trusted")
        authority("unknown")
        leaf("covers", "trusted", f"DNS:covers.example.com,IP:{PUBLIC},IP:{PUBLIC6}")
        leaf("stranger", "unknown", "DNS:stranger.example.com")
        self.context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        self.context.load_cert_chain(os.path.join(state, "covers.pem"), os.path.join(state, "covers.key"))
        other = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        other.load_cert_chain(os.path.join(state, "stranger.pem"), os.path.join(state, "stranger.key"))

        def by_name(connection, name, _):
            if name == "stranger.example.com":
                connection.context = other

        self.context.sni_callback = by_name
        self.listening = socket.socket()
        self.listening.bind(("127.0.0.1", 0))
        self.listening.listen(64)
        self.requests, self.plain = [], False
        self.go = threading.Event()
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            connection, _ = self.listening.accept()
            threading.Thread(target=self.one, args=(connection,), daemon=True).start()

    def one(self, raw):
        try:
            if self.plain:
                raw.recv(4096)
                raw.sendall(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\nok A")
                return
            with self.context.wrap_socket(raw, server_side=True) as connection:
                head = b""
                while b"\r\n\r\n" not in head:
                    more = connection.recv(4096)
                    if not more:
                        return
                    head += more
                path = head.split(b" ")[1].decode()
                self.requests.append(head.decode())
                self.answer(connection, path)
        except (OSError, ssl.SSLError):
            pass

    def answer(self, connection, path):
        def head(status, *more):
            connection.sendall("".join(f"{line}\r\n" for line in [f"HTTP/1.1 {status}", *more, "Connection: close", ""]).encode())

        def whole(body, status="200 OK"):
            head(status, f"Content-Length: {len(body)}")
            connection.sendall(body)

        def chunk(data):
            connection.sendall(f"{len(data):x}\r\n".encode() + data + b"\r\n")

        if path in PICTURES:
            whole(PICTURES[path])
        elif path == "/later-a":  # song A's picture, once the check lets it go
            self.go.wait(10)
            whole(b"ok A")
        elif path == "/redirect":
            head("302 Found", "Location: https://covers.example.com/a", "Content-Length: 0")
        elif path == "/not-found":
            whole(b"ok A", "404 Not Found")
        elif path == "/partial":
            head("206 Partial Content", "Content-Length: 4")
            connection.sendall(b"ok A")
        elif path == "/empty":
            whole(b"")
        elif path == "/garbage":
            connection.sendall(b"ok A, and no HTTP\r\n\r\n")
        elif path == "/announces-more":
            head("200 OK", "Content-Length: 100")
            connection.sendall(b"ok A")
        elif path == "/too-large":
            whole(b"x" * 10_000_001)
        elif path == "/too-large-unannounced":
            head("200 OK", "Transfer-Encoding: chunked")
            for _ in range(160):
                chunk(b"x" * 65536)
            connection.sendall(b"0\r\n\r\n")
        elif path == "/endless":
            head("200 OK", "Transfer-Encoding: chunked")
            while True:
                chunk(b"x" * 4096)
        elif path == "/slow":
            head("200 OK", "Content-Length: 1000")
            for _ in range(100):
                connection.sendall(b"x")
                time.sleep(0.2)


def noted(name):
    path = os.path.join(state, name)
    if not os.path.exists(path):
        return []
    with open(path) as f:
        return f.read().split()


def names(**of):
    write(os.path.join(state, "dns"), "".join(f"{name.replace('_', '.')} {addresses}\n" for name, addresses in of.items()).encode())


def children(pid):
    with open(f"/proc/{pid}/task/{pid}/children") as f:
        return [int(child) for child in f.read().split()]


def probe(*words):
    """What the probe said, and how it ended."""
    run = subprocess.run([os.path.abspath(ARTWORK), "probe", *map(str, words)], capture_output=True, timeout=20, env=env, cwd=state)
    return run.stdout.decode(), run.returncode


def web_cases(player, make_known):
    server = Web()
    version = int(probe("version")[0])
    needed = min(version, 10)
    print(f"artwork: this kernel's Landlock is version {version}; the web client here asks for {needed}, the shipped one for 10", flush=True)
    env.update(KIT_FAKE_DNS=os.path.join(state, "dns"), KIT_FAKE_LOOKUPS=os.path.join(state, "lookups"), KIT_FAKE_CONNECTS=os.path.join(state, "connects"),
               KIT_FAKE_PORT=str(server.listening.getsockname()[1]), KIT_FAKE_CA=os.path.join(state, "trusted.pem"), KIT_FAKE_LANDLOCK=str(needed),
               KIT_FAKE_NO_ROUTE="1.1.1.1", KIT_FAKE_DEAD="93.184.216.35")

    def network(is_given):
        shared = "network;ipc;" if is_given else "ipc;"
        write(os.path.join(facts, "info"), f"[Application]\nname={APP}\n\n[Context]\nshared={shared}\n".encode())

    def get(address):
        """The answer, the names looked up and the addresses connected to for it, and the requests."""
        before = len(noted("lookups")), len(noted("connects")), len(server.requests)
        is_ = ask(player, address)
        return is_[0], noted("lookups")[before[0]:], noted("connects")[before[1]:], len(server.requests) - before[2]

    def none(name, address, looked=None, connected=None):
        """`none`, with no decoder, and no more looked up or connected to than is said."""
        before = len(starts())
        is_, lookups, connects, _ = get(address)
        ok = is_ is None and len(starts()) == before and (looked is None or len(lookups) == looked) and (connected is None or len(connects) == connected)
        report(ok, f"web.{name}", f"{is_}, looked up {lookups}, connected to {connects}, {ask.last.took * 1000:.0f} ms")

    covers = "https://covers.example.com"
    make_known()
    network(True)
    names(covers_example_com=PUBLIC, stranger_example_com=PUBLIC)
    is_, lookups, connects, served = get(f"{covers}/a")
    request = server.requests[-1] if server.requests else ""
    report((is_, lookups, connects, served) == ("A", ["covers.example.com"], [PUBLIC], 1), "web.picture",
           f"{is_}, {lookups}, {connects}, {ask.last.took * 1000:.0f} ms, peak {ask.last.peak} KB")
    lines = [line.split(":")[0].lower() for line in request.split("\r\n")[1:] if line]
    report(request.startswith("GET /a HTTP/1.1\r\n") and set(lines) <= {"host", "accept"}, "web.says-no-more-than-it-must", repr(request))
    is_ = get(f"https://{PUBLIC}/a")
    report(is_[:3] == ("A", [], [PUBLIC]), "web.plain-number", str(is_))
    is_ = get(f"https://[{PUBLIC6}]/a")
    report(is_[:3] == ("A", [], [PUBLIC6]), "web.plain-number-ipv6", str(is_))
    is_ = get(f"{covers}/large")
    report(is_[0] == "x", "web.largest", f"{is_[0]}, {ask.last.took * 1000:.0f} ms")

    # Who may: no network, and a player nobody knows. Not even a lookup.
    network(False)
    none("no-network", f"{covers}/a", looked=0, connected=0)
    put_in({member.pid: SCOPE})
    network(True)
    none("unknown-player", f"{covers}/a", looked=0, connected=0)
    put_in({player.pid: f"{SLICE}/app-{APP.replace('-', '')}.service", member.pid: SCOPE})
    none("app-of-ours", f"{covers}/a", looked=0, connected=0)
    make_known()
    network(True)

    # Addresses that are not followed.
    for name, address in {"http": "http://covers.example.com/a", "other-port": "https://covers.example.com:8443/a", "user": "https://me@covers.example.com/a",
                          "one-label": "https://router/a", "local": "https://printer.local/a", "localhost": "https://a.localhost/a",
                          "internal": "https://db.internal/a", "home": "https://nas.home.arpa/a", "number": "https://2130706433/a",
                          "hex": "https://0x7f.0.0.1/a", "zone": "https://[fe80::1%25eth0]/a"}.items():
        none(name, address, looked=0, connected=0)
    # What a name leads to, and what a number is.
    for address in ["127.0.0.1", "10.0.0.1", "192.168.1.1", "172.16.0.1", "169.254.169.254", "100.64.0.1", "0.0.0.0", "224.0.0.1",
                    "::1", "::", "::ffff:127.0.0.1", "64:ff9b::a00:1", "2002:a00:1::", "fe80::1", "fd00::1", "2001:db8::1"]:
        names(covers_example_com=address)
        none(f"resolves-to-{address}", f"{covers}/a", looked=1, connected=0)
        literal = f"[{address}]" if ":" in address else address
        none(f"number-{address}", f"https://{literal}/a", looked=0, connected=0)
    names(covers_example_com="")
    none("no-address", f"{covers}/a", looked=1, connected=0)
    names(covers_example_com="1.1.1.1")
    none("not-the-default-route", f"{covers}/a", looked=1, connected=0)
    names(covers_example_com=f"10.0.0.1 {PUBLIC}")
    is_ = get(f"{covers}/a")
    report(is_[:3] == ("A", ["covers.example.com"], [PUBLIC]), "web.the-public-one-of-two", str(is_))
    names(covers_example_com=f"93.184.216.35 {PUBLIC}")
    is_ = get(f"{covers}/a")
    report(is_[:3] == ("A", ["covers.example.com"], ["93.184.216.35", PUBLIC]), "web.the-next-when-one-takes-none", str(is_))
    # A slow lookup and two addresses that say nothing: the third still has its time.
    env.update(KIT_FAKE_LOOKUP_MS="1900", KIT_FAKE_DEAD="93.184.216.35 93.184.216.36")
    names(covers_example_com=f"93.184.216.35 93.184.216.36 {PUBLIC}")
    is_ = get(f"{covers}/a")
    report(is_[:3] == ("A", ["covers.example.com"], ["93.184.216.35", "93.184.216.36", PUBLIC]), "web.time-is-left-for-the-third",
           f"{is_}, {ask.last.took * 1000:.0f} ms")
    del env["KIT_FAKE_LOOKUP_MS"]
    env["KIT_FAKE_DEAD"] = "93.184.216.35"
    # Sixteen addresses are judged and no more.
    private = " ".join(f"10.0.0.{n}" for n in range(16))
    names(covers_example_com=f"{private} {PUBLIC}")
    none("the-seventeenth-address", f"{covers}/a", looked=1, connected=0)
    names(covers_example_com=f"{private[:private.rindex(' ')]} {PUBLIC}")
    is_ = get(f"{covers}/a")
    report(is_[:3] == ("A", ["covers.example.com"], [PUBLIC]), "web.the-sixteenth-address", str(is_))
    names(covers_example_com=PUBLIC, stranger_example_com=PUBLIC, other_example_com=PUBLIC)

    # The server.
    is_ = get(f"{covers}/redirect")
    report(is_[0] is None and is_[3] == 1, "web.redirect-not-followed", str(is_))
    for path in ("not-found", "partial", "empty", "garbage", "announces-more", "too-large", "too-large-unannounced", "endless"):
        none(path, f"{covers}/{path}")
    none("certificate-of-another-name", "https://other.example.com/a")
    none("certificate-of-nobody-known", "https://stranger.example.com/a")
    server.plain = True
    none("no-tls", f"{covers}/a")
    server.plain = False
    none("slow", f"{covers}/slow")
    report(ask.last.took < 4.8, "web.slow-is-ended-in-time", f"{ask.last.took * 1000:.0f} ms")

    # What the web client is started with, by another program in its place: four descriptors, no
    # environment and `/`, though the run is given one more descriptor, not marked to be closed.
    recorder, seen = os.path.join(state, "recorder"), os.path.join(state, "seen")
    with open(recorder, "w") as f:
        f.write(f"""#!/usr/bin/python3 -I
import json, os
kinds = {{}}
for fd in os.listdir("/proc/self/fd"):
    try:
        kinds[fd] = os.readlink("/proc/self/fd/" + fd).split(":")[0]
    except OSError:
        pass
with open("/proc/self/environ", "rb") as f:
    environment = f.read().decode()
with open({seen!r}, "w") as f:
    json.dump(dict(kinds=kinds, environment=environment, folder=os.getcwd()), f)
""")
    os.chmod(recorder, 0o755)
    env["KIT_FAKE_CLIENT"] = recorder
    with open(__file__, "rb") as extra:
        player.names(f"{covers}/a")
        Run(player.request(), also=(extra.fileno(),)).answer()
    del env["KIT_FAKE_CLIENT"]
    with open(seen) as f:
        given = json.load(f)
    four = {fd: given["kinds"].get(fd) for fd in ("0", "1", "2", "3")}
    report(sorted(given["kinds"]) == ["0", "1", "2", "3"] and four == {"0": "pipe", "1": "pipe", "2": "/dev/null", "3": "socket"}
           and given["environment"] == "" and given["folder"] == "/", "web.client-is-given-four-things", json.dumps(given))

    # That it ends with the run, and is closed in while it waits.
    def held():
        player.names(f"{covers}/slow")
        run = Run(player.request())
        clients, end = [], time.monotonic() + 3
        while time.monotonic() < end:
            clients = children(run.proc.pid)
            if clients and "Seccomp:\t2" in open(f"/proc/{clients[0]}/status").read():
                break
            time.sleep(0.01)
        return run, clients

    run, clients = held()
    # It is not dumpable, so what it holds cannot be read from here: that is seen below.
    status = open(f"/proc/{clients[0]}/status").read() if len(clients) == 1 else ""
    report("NoNewPrivs:\t1" in status and "Seccomp:\t2" in status, "web.client-is-closed-in", f"{len(clients)} clients")
    run.ours.close()
    status = run.proc.wait(5)
    end = time.monotonic() + 1
    while clients and os.path.exists(f"/proc/{clients[0]}") and "State:\tZ" not in open(f"/proc/{clients[0]}/status").read() and time.monotonic() < end:
        time.sleep(0.01)
    gone = not clients or not os.path.exists(f"/proc/{clients[0]}") or "State:\tZ" in open(f"/proc/{clients[0]}/status").read()
    report(gone and status == 0, "web.client-ends-with-the-run", f"status {status}")

    # A run or a probe that a signal ends leaves no core: not to a file, and not to a program that
    # the kernel would give it to.
    def has_core(status):
        return os.WIFSIGNALED(status) and os.WCOREDUMP(status)

    soft, hard = resource.getrlimit(resource.RLIMIT_CORE)
    resource.setrlimit(resource.RLIMIT_CORE, (hard, hard))
    plain = subprocess.Popen(["sleep", "30"], cwd=state)
    plain.send_signal(signal.SIGABRT)
    _, status, _ = os.wait4(plain.pid, 0)
    plain.returncode = -signal.SIGABRT
    if has_core(status):
        player.names(f"{covers}/slow")
        run = Run(player.request())
        time.sleep(0.5)
        run.proc.send_signal(signal.SIGABRT)
        _, status, _ = os.wait4(run.proc.pid, 0)
        run.proc.returncode = -signal.SIGABRT
        report(os.WIFSIGNALED(status) and os.WTERMSIG(status) == signal.SIGABRT and not has_core(status), "web.a-run-that-crashes-leaves-no-core", str(status))
        ended = subprocess.Popen([os.path.abspath(ARTWORK), "probe", "both", str(needed), "socket", ""], env=env, cwd=state, stdout=subprocess.DEVNULL)
        _, status, _ = os.wait4(ended.pid, 0)
        ended.returncode = -signal.SIGSYS
        report(os.WIFSIGNALED(status) and os.WTERMSIG(status) == signal.SIGSYS and not has_core(status), "web.probe-ended-leaves-no-core", str(status))
    else:
        print("artwork: not shown here: no process of this machine leaves a core", flush=True)
    resource.setrlimit(resource.RLIMIT_CORE, (soft, hard))

    # An older kernel: no picture, and no byte to the server.
    env["KIT_FAKE_LANDLOCK"] = str(version + 1)
    before = len(server.requests)
    none("landlock-too-old", f"{covers}/a")
    report(len(server.requests) == before, "web.landlock-too-old-sends-nothing", f"{len(server.requests) - before} requests")
    env["KIT_FAKE_LANDLOCK"] = str(needed)

    # A probe in the web client's place.
    said = probe("both", needed, "nothing")
    report(said == ("done", 0), "web.probe-runs", str(said))
    other = subprocess.Popen(["sleep", "60"])
    listening = socket.socket(socket.AF_UNIX)
    path = os.path.join(state, "p")
    listening.bind(path)
    listening.listen(8)
    abstract = f"t677-probe-{os.getpid()}"
    by_name = socket.socket(socket.AF_UNIX)
    by_name.bind("\0" + abstract)
    by_name.listen(8)
    secret = write(os.path.join(state, "secret"))
    port = server.listening.getsockname()[1]
    attempts = {"open": secret, "create": os.path.join(state, "made"), "socket": "", "unix-socket": "", "path": path, "abstract": abstract, "tcp": port,
                "exec": "/bin/true", "fork": "", "signal": other.pid, "trace": other.pid, "io-uring": "", "executable": "", "duplicate": "",
                "mode": "", "namespace": "", "keys": ""}
    for what, argument in attempts.items():
        said = probe("both", needed, what, argument)
        report(said == ("", -signal.SIGSYS), f"web.probe-{what}", str(said))
    # The socket's options that the library uses, and no other: 6,1 is TCP_NODELAY, which may be set;
    # none is read. 88 is the kernel saying that a pipe is no socket, 1 the filter refusing.
    for what, argument, refused in [("socket-option", "6,1", 88), ("socket-option", "1,26", 1), ("socket-option", "6,31", 1),
                                    ("read-socket-option", "1,4", 1), ("read-socket-option", "6,11", 1)]:
        said = probe("both", needed, what, argument)
        report(said == (f"refused {refused}", 0), f"web.probe-{what}-{argument}", str(said))
    said = probe("threads", needed)
    report(said == ("unconfined", 0), "web.probe-with-a-second-thread", str(said))
    said = probe("both", needed, "exists", secret)
    report(said == ("refused 2", 0), "web.probe-cannot-tell-a-file-is-there", str(said))
    report(not os.path.exists(os.path.join(state, "made")) and other.poll() is None, "web.probe-left-nothing")
    # Landlock alone, under the filter, as far as this kernel has it; and the probe without either,
    # which shows that each attempt can do what it tries.
    for what, since in {"open": 1, "create": 1, "exec": 1, "tcp": 4, "abstract": 6, "signal": 6, "path": 9}.items():
        free, held_back = probe("none", 0, what, attempts[what]), probe("landlock", needed, what, attempts[what])
        if version < since:
            print(f"artwork: not shown here: Landlock's refusal of `{what}` (version {since})", flush=True)
            continue
        report((free[0] == "done" or what == "exec" and free == ("", 0)) and held_back[0].startswith("refused"), f"web.landlock-{what}",
               f"without: {free}, with: {held_back}")
    other.kill()
    other.wait()

    # The real way to an address: this machine's own are not beyond a gateway.
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as towards:
        try:
            towards.connect(("1.1.1.1", 9))  # no packet: only what address it would be sent from
            own = [towards.getsockname()[0]]
        except OSError:
            own = []
    for address in ["127.0.0.1", "::1", *own]:
        said = probe("route", address)
        report(said == ("false\n", 0), f"web.route-{address}", str(said))
    with open("/proc/net/route") as f:
        has_default = any(line.split()[1] == "00000000" and line.split()[2] != "00000000" for line in f.read().splitlines()[1:])
    said = probe("route", "1.1.1.1")
    if has_default:
        report(said == ("true\n", 0), "web.route-beyond-the-gateway", str(said))
    else:
        print(f"artwork: not shown here: this machine has no default route through a gateway ({said})", flush=True)

    web_with_the_helper(player, server, network)


def web_with_the_helper(player, server, network):
    """No picture of an older song over a newer one, and the limits, with web addresses."""
    covers = "https://covers.example.com"
    player.tell({"title": "Before", "status": "Playing", "artUrl": None})
    helper = Helper()
    helper.watch("player.artwork")
    helper.until(lambda: False, 0.3)
    server.go.clear()
    k = len(helper.lines)
    player.tell({"title": "Slow", "track": 800, "artUrl": f"{covers}/later-a"})
    helper.until(lambda: server.requests[-1:] and server.requests[-1].startswith("GET /later-a"), 3)
    player.tell({"title": "Next", "track": 801, "artUrl": f"{covers}/b"})
    is_b = helper.shows("Next", "B")
    server.go.set()
    helper.until(lambda: False, 1)
    letters = {chr(base64.b64decode(value["pixels"])[0]) for source, value in helper.lines[k:] if source == "player.artwork" and value["pixels"]}
    report(is_b and letters == {"B"} and helper.picture() == "B", "web.no-older-song-over-newer", f"pictures shown: {sorted(letters)}")
    # A new address every 100 ms for 3 s: three starts at once, then one a second.
    time.sleep(3.1)
    n, since = len(service.starts), time.monotonic()
    count = 0
    while time.monotonic() - since < 3:
        count += 1
        player.tell({"title": "Flood", "track": 802, "artUrl": f"{covers}/a?{count}"})
        helper.until(lambda: False, 0.1)
    started = len(service.starts) - n
    report(started <= 7, "web.a-new-address-all-the-time", f"{count} addresses, {started} runs in 3 s")
    helper.end()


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

    # As the service manager starts a run: the caller's connection is descriptor 3 too. The decoder
    # gets neither it nor any other connection.
    player.names(inside(b"ok I"))
    run = Run(player.request(), as_three=True)
    got, status = run.answer()
    report(got[:8] == b"picture\n" and starts()[-1]["sockets"] == [], "decoder-has-no-connection", f"{starts()[-1]['sockets']}, {status}")
    # A run that cannot start the thread that holds its limit: no picture, and nothing said.
    run = Run(player.request(), environment={"RUST_MIN_STACK": str(1 << 60)})
    got, status = run.answer()
    report((got, status, run.printed) == (b"", 1, b""), "no-thread-ends-quietly", f"{got[:20]}, {status}, {run.printed[:120]}")

    # A sandboxed app's five folders.
    if sys.argv[2:] == ["web"]:
        service = Service()
        web_cases(player, make_known)
        sys.exit(1 if failed else 0)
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

    # The web, step 2.
    service = Service()
    web_cases(player, make_known)
    service.close()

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
