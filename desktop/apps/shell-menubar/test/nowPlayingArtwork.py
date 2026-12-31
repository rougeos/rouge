"""The song's own picture in the menu bar (T677), under the headless session's compositor (sway), seen
on the screen itself.

The bar as it ships, its system helper, stand-in players on a private session bus, and behind the
helper's socket the artwork program itself (kit-system-fake-artwork: its code, with a stand-in for
the base's decoder and for the control groups). Each song's picture is one plain strong color, which
no gradient has, so that whose picture is on the screen is read from the pixels.

    python3 ../desktop/apps/shell-menubar/test/nowPlayingArtwork.py   # after building the bar

With `KIT_JOB_FILES` set, pictures of the bar and the panel are left there.
"""
import base64, itertools, json, os, shutil, signal, socket, subprocess, sys, tempfile, threading, time, traceback

import menubar as m
import nowPlaying as n
from kitapp import find, pointer, pss_kb
from checks import check, failures
from shell import output_size, pixels, shown_surface, sway

ARTWORKS = [p for p in (os.path.join(m.KIT, "target", "addon", "kit-system-fake-artwork"),
                        os.path.join(m.SYSTEM, "target", "release", "kit-system-fake-artwork")) if os.access(p, os.X_OK)]
SIDE = 128
ITEM = "bar-now-playing-item"
PANEL = "bar-now-playing-panel"

COLORS = {
    "red": (255, 0, 0), "green": (0, 255, 0), "blue": (0, 0, 255), "cyan": (0, 255, 255), "magenta": (255, 0, 255),
    "yellow": (255, 255, 0), "orange": (255, 128, 0), "violet": (128, 0, 255), "spring": (0, 255, 128), "rose": (255, 0, 128),
}
APP, INSTANCE = "org.example.Sonora", "4242"
SCOPE = f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-{APP}-{INSTANCE}.scope"

# The stand-in decoder: a picture's bytes are its pixels, but for one that says it is damaged.
DECODER = f"""#!/usr/bin/python3 -I
import json, os, sys
given = os.pread(0, {SIDE * SIDE * 4}, 0)
if given.startswith(b"wrong"):
    print(json.dumps(dict(protocol=1, error="damaged")))
    sys.exit(0)
sys.stdout.write(json.dumps(dict(protocol=1, kind="png", width={SIDE}, height={SIDE}, color="srgb")) + "\\n")
sys.stdout.flush()
os.write(1, given)
"""


def address(data):
    return "data:image/png;base64," + base64.b64encode(data).decode()


def flat(name):
    return address(bytes(COLORS[name] + (255,)) * (SIDE * SIDE))


def square(of):
    return address(bytes(v for y in range(SIDE) for x in range(SIDE) for v in (*of(x, y), 255)))


def photo(x, y):
    """A made-up picture like a photograph: a sun low over water, with grain."""
    grain = (x * 7919 + y * 104729) % 23 - 11
    is_light = (x - 84) ** 2 + (y - 58) ** 2 < 289 or (y > 76 and abs(x - 84) < 34 - (y - 76) / 2 and (y + x * 3 % 5) % 6 < 2)
    color = ((252, 214, 140) if is_light else (34 + (127 - y) // 2, 52 + (127 - y) // 2, 84 + (127 - y) // 2) if y > 76
             else (60 + y * 2, 70 + y, 130 - y // 3))
    return tuple(max(0, min(255, v + grain)) for v in color)


def dots(x, y):
    """Black dots in the middle of each 8 by 8 of white: averaged down, nearly white everywhere; drawn
    by taking a pixel here and there, black or patterned."""
    return (0, 0, 0) if x % 8 in (3, 4) and y % 8 in (3, 4) else (255, 255, 255)


def hue(pixel):
    """The color whose picture this pixel is of, at any brightness (a fade over the black bar)."""
    top = max(pixel)
    if top <= 40 or min(pixel) > 0.06 * top + 6:
        return None
    of = [v / top for v in pixel]
    return next((name for name, c in COLORS.items() if all(abs(a - b / 255) < 0.1 for a, b in zip(of, c))), None)


def seen(rect):
    """What a rectangle of the screen holds: each color's pixels, and how many are lit at all."""
    w, h, px = pixels(rect)
    found, lit = {}, 0
    for i in range(0, w * h * 3, 3):
        p = px[i:i + 3]
        if max(p) > 40:
            lit += 1
            name = hue(p)
            if name:
                found[name] = found.get(name, 0) + 1
    return found, lit


class Service:
    """The service manager's part: a run of the artwork program for each connection to the socket."""

    def __init__(self, env):
        self.path = os.path.join(os.environ["XDG_RUNTIME_DIR"], "rouge-now-playing", "artwork")
        os.makedirs(os.path.dirname(self.path), exist_ok=True)
        self.env, self.runs = env, []
        self.listening = socket.socket(socket.AF_UNIX)
        self.listening.bind(self.path)
        self.listening.listen(8)
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            try:
                connection, _ = self.listening.accept()
            except OSError:
                return
            self.runs.append(subprocess.Popen([ARTWORKS[0]], stdin=connection, env=self.env))
            connection.close()

    def close(self):
        self.listening.shutdown(socket.SHUT_RDWR)
        self.listening.close()
        os.unlink(self.path)
        for run in self.runs:
            run.wait(8)


class Watch:
    """Reads a rectangle of the screen over and over, on a thread of its own, while songs change."""

    def __init__(self, rect):
        self.rect, self.frames, self.is_over = rect, [], False
        self.thread = threading.Thread(target=self.read)
        self.thread.start()
        time.sleep(0.15)

    def read(self):
        while not self.is_over:
            at = time.monotonic()
            found, lit = seen(self.rect)
            colors = {name for name, count in found.items() if count >= 12}
            # With no picture's color, the song's gradient, if the square is drawn whole (16 points by 16,
            # less its corners); one turned nearly to its edge is neither.
            what = colors or ({"gradient"} if lit >= 200 else set())
            self.frames.append((at, what, found, lit))

    def end(self, after=0.0):
        time.sleep(after)
        self.is_over = True
        self.thread.join()
        return self.frames


def runs(frames):
    """What was on the screen, in order, each change once; turning frames left out."""
    out = []
    for _, what, _, _ in frames:
        name = "+".join(sorted(what))
        if name and (not out or out[-1] != name):
            out.append(name)
    return out


def checks():
    state = tempfile.mkdtemp(prefix="artwork-bus-", dir="/var/tmp")
    home, app_home = os.path.join(state, "home"), os.path.join(state, "app-home")
    os.makedirs(os.path.join(home, "config", "desktop"))
    os.makedirs(os.path.join(app_home, "apps", APP, "cache"))
    bus = "unix:path=" + os.path.join(state, "bus")
    daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-address=1", "--print-pid=1", "--address=" + bus],
                            capture_output=True, text=True, check=True)
    bus_pid = int(daemon.stdout.split()[1])
    was_bus = os.environ.get("DBUS_SESSION_BUS_ADDRESS")
    os.environ["DBUS_SESSION_BUS_ADDRESS"] = bus
    decoder, groups = os.path.join(state, "decoder"), os.path.join(state, "groups")
    with open(decoder, "w") as f:
        f.write(DECODER)
    os.chmod(decoder, 0o755)
    open(groups, "w").close()
    service = Service(dict(os.environ, HOME=app_home, KIT_FAKE_DECODER=decoder, KIT_FAKE_GROUPS=groups))
    facts = os.path.join(os.environ["XDG_RUNTIME_DIR"], ".flatpak", INSTANCE)
    sound, image = m.sound_state(), m.image_folder(tempfile.mkdtemp(prefix="menubar-image-"))
    ours, theirs = socket.socketpair()
    m.send(ours, {"feed": 1}, {"focus": None})
    os.environ.setdefault("XDG_CACHE_HOME", os.path.join(os.environ["HOME"], ".cache"))
    bar = m.start_bar(theirs.fileno(), "UTC", 23, None, sound, image, home)
    theirs.close()
    players, member = [], None

    def appearance(value):
        path = os.path.join(home, "config", "desktop", "appearance.json")
        with open(path + ".new", "w") as f:
            json.dump(value, f)
        os.replace(path + ".new", path)
        time.sleep(0.8)

    try:
        bar.wait_sockets(30)
        shown_surface(bar)
        time.sleep(1.5)
        ow, oh = output_size()
        away = (ow // 4, oh - 100)
        pointer("move", *away)

        def node(id):
            return find(bar.tree(), id)

        def box(id):
            x, y, w, h = node(id)["bounds"]
            return int(x), int(y), int(round(w)), int(round(h))

        def until(rect, want, timeout=6):
            """The colors in `rect` once `want(colors, lit)`, or as they are after `timeout`."""
            end = time.time() + timeout
            while True:
                found, lit = seen(rect())
                if want(found, lit) or time.time() > end:
                    return found, lit
                time.sleep(0.05)

        def bar_rect():
            # The artwork's end of the item: the level is at the other.
            x, y, w, h = box(ITEM)
            return x, y, 32, h

        def is_only(name, least):
            return lambda found, lit: set(found) == {name} and found[name] >= least

        def panel_out():
            pointer("move", *away)
            n.wait(lambda: node(PANEL), lambda t: not t)
            time.sleep(0.5)
            x, y, w, h = box(ITEM)
            pointer("move", x + w // 2, y + h // 2 + 1)
            pointer("move", x + w // 2, y + h // 2)
            is_out = n.wait(lambda: node(PANEL), bool)
            time.sleep(0.8)
            return is_out

        def panel_art():
            x, y, _, _ = box(PANEL)
            return x + 8, y + 8, 56, 56

        # Every title is as wide as any other (but for its digits), so that the item, which is
        # centred, keeps its artwork where it is watched.
        numbers = itertools.count(11)

        def play(art):
            players[0].tell(title=f"Song {next(numbers)}", artUrl=art)

        players.append(n.Player(bus, status="Playing", title="Song 10", artist=["Nord"], artUrl=flat("red")))
        n.wait(lambda: node(ITEM), bool)
        found, _ = until(bar_rect, is_only("red", 180))
        check("nowPlayingArtwork.in-the-bar", set(found) == {"red"} and 180 <= found["red"] <= 290, {"colors": found})
        is_out = panel_out()
        found, _ = until(panel_art, is_only("red", 1300)) if is_out else ({}, 0)
        check("nowPlayingArtwork.in-the-panel", is_out and set(found) == {"red"} and 1300 <= found["red"] <= 1620,
              {"panel": bool(is_out), "colors": found})
        pointer("move", *away)
        n.wait(lambda: node(PANEL), lambda t: not t)
        time.sleep(0.6)

        def change(art, want, seconds=1.6, tell_after=()):
            """The frames of the bar's artwork from a change of song; `tell_after`: (seconds, address) for
            the same song."""
            time.sleep(0.5)
            watch = Watch(bar_rect())
            at = time.monotonic()
            play(art)
            for after, later in tell_after:
                time.sleep(max(0, at + after - time.monotonic()))
                players[0].tell(artUrl=later)
            frames = watch.end(max(0, at + seconds - time.monotonic()))
            ends = runs(frames)
            return at, frames, ends, bool(ends) and ends[-1] == want

        def last_of(frames, at, name):
            return max((t - at for t, what, _, _ in frames if name in what), default=0)

        def first_of(frames, at, name):
            return min((t - at for t, what, _, _ in frames if name in what), default=99)

        # A picture that comes within the wait: one turn, straight to it.
        at, frames, ran, is_there = change(None, "green", tell_after=[(0.05, flat("green"))])
        check("nowPlayingArtwork.soon-one-turn", is_there and ran == ["red", "green"],
              {"seen": ran, "new after ms": round(first_of(frames, at, "green") * 1000)})

        # A player with no picture: the gradient.
        at, frames, ran, is_there = change(None, "gradient")
        check("nowPlayingArtwork.gradient-without-one", is_there and ran == ["green", "gradient"] and last_of(frames, at, "green") < 0.75,
              {"seen": ran, "the last one until ms": round(last_of(frames, at, "green") * 1000)})

        # One that downloads its cover first (Sonora): the same song has its address later.
        play(flat("red"))
        until(bar_rect, is_only("red", 180))
        at, frames, ran, is_there = change(None, "cyan", seconds=2.6, tell_after=[(1.2, flat("cyan"))])
        check("nowPlayingArtwork.late", is_there and ran == ["red", "gradient", "cyan"] and last_of(frames, at, "red") < 0.75
              and first_of(frames, at, "cyan") >= 1.2,
              {"seen": ran, "old until ms": round(last_of(frames, at, "red") * 1000),
               "new at ms": round(first_of(frames, at, "cyan") * 1000)})

        for name, art in (("wrong", address(b"wrong")), ("web-address", "https://i.example.org/image/ab67"),
                          ("not-an-address", "nothing like one")):
            play(flat("blue"))
            until(bar_rect, is_only("blue", 180))
            at, frames, ran, is_there = change(art, "gradient")
            found, lit = seen(bar_rect())
            check(f"nowPlayingArtwork.gradient-{name}", is_there and ran == ["blue", "gradient"] and not found and lit > 180,
                  {"seen": ran, "colors": found, "lit": lit})

        # Ten songs skipped through: it ends on the last, and nothing older than the wait is shown.
        names = list(COLORS)
        play(flat("red"))
        until(bar_rect, is_only("red", 180))
        time.sleep(4.0)
        watch = Watch(bar_rect())
        told = [(time.monotonic() - 10, "red")]
        for i, name in enumerate(names[1:] + names[:1], 1):
            told.append((time.monotonic(), name))
            play(flat(name))
            time.sleep(0.12)
        frames = watch.end(2.5)
        stale = []
        for t, what, _, _ in frames:
            # Shown: one of the songs that was on at some time in the 0.75 s before.
            was = {name for (since, name), (until_, _) in zip(told, told[1:] + [(t + 9, None)]) if since <= t and until_ >= t - 0.75}
            stale += [(round((t - told[1][0]) * 1000), c) for c in what - {"gradient"} if c not in was]
        found, _ = seen(bar_rect())
        check("nowPlayingArtwork.skipping-ends-on-the-last", set(found) == {"red"} and not stale,
              {"at the end": found, "shown too late (ms, color)": stale[:6], "seen": runs(frames)})

        # Two players: the one that starts is shown, and no frame after has the other's.
        play(flat("green"))
        until(bar_rect, is_only("green", 180))
        time.sleep(0.6)
        watch = Watch(bar_rect())
        other = subprocess.Popen([n.PLAYERS[0], "Other"], stdin=subprocess.PIPE, stdout=subprocess.DEVNULL,
                                 env=dict(os.environ, DBUS_SESSION_BUS_ADDRESS=bus))

        def tell_other(**change_):
            other.stdin.write((json.dumps(change_) + "\n").encode())
            other.stdin.flush()

        time.sleep(0.4)
        at = time.monotonic()
        tell_other(status="Playing", title="Song 90", artist=["Nord"], artUrl=flat("violet"))
        frames = watch.end(1.6)
        ran = runs(frames)
        check("nowPlayingArtwork.two-players", ran[-1:] == ["violet"] and ran[0] == "green" and last_of(frames, at, "green") < 0.6,
              {"seen": ran, "the other's until ms": round(last_of(frames, at, "green") * 1000)})
        other.stdin.close()
        other.wait(5)
        found, _ = until(bar_rect, is_only("green", 180))
        check("nowPlayingArtwork.back-to-the-first", set(found) == {"green"}, {"colors": found})

        # The player leaves: the picture goes with the item, never back to the colors first.
        time.sleep(0.6)
        watch = Watch(bar_rect())
        players.pop().stop()
        ran = runs(watch.end(1.5))
        check("nowPlayingArtwork.kept-as-the-player-leaves", ran[:1] == ["green"] and "gradient" not in ran and node(ITEM) is None,
              {"seen": ran, "item": node(ITEM) is not None})

        # A player whose picture is a file in its own cache folder (Sonora), none at first.
        players.append(n.Player(bus, status="Playing", title="Song 91", artist=["Nord"]))
        member = subprocess.Popen(["sleep", "600"])
        with open(groups, "w") as f:
            f.write(f"{players[0].proc.pid} {SCOPE}\n{member.pid} {SCOPE}\n")
        os.makedirs(facts, exist_ok=True)
        with open(os.path.join(facts, "info"), "w") as f:
            f.write(f"[Application]\nname={APP}\n\n[Context]\nshared=ipc;\n")
        with open(os.path.join(facts, "pid"), "w") as f:
            f.write(str(member.pid))
        n.wait(lambda: node(ITEM), bool)
        time.sleep(1.0)
        found, lit = seen(bar_rect())
        cover = os.path.join(app_home, "apps", APP, "cache", "cover.png")
        with open(cover, "wb") as f:
            f.write(bytes(COLORS["orange"] + (255,)) * (SIDE * SIDE))
        players[0].tell(artUrl=f"file://{cover}")
        after, _ = until(bar_rect, is_only("orange", 180))
        check("nowPlayingArtwork.file-in-its-cache", not found and lit > 180 and set(after) == {"orange"},
              {"before": found, "after": after})

        # With motion reduced it does not turn: the square is never narrow. (The renderer is told by
        # the inspect interface's stand-in for the system's setting, and tells the app at its next
        # frame: one change first.)
        bar.inspect.call("reduced_motion", on=True)
        play(flat("cyan"))
        until(bar_rect, is_only("cyan", 180))
        time.sleep(0.6)

        narrow = []
        for i, name in enumerate(("red", "green", "blue", "yellow")):
            watch = Watch(bar_rect())
            play(flat(name))
            frames = watch.end(1.0)
            narrow += [lit for _, _, found_, lit in frames if 20 < sum(found_.values()) and lit < 150]
        found, _ = seen(bar_rect())
        check("nowPlayingArtwork.reduced-motion", set(found) == {"yellow"} and not narrow, {"colors": found, "narrow frames": narrow})
        bar.inspect.call("reduced_motion", on=False)

        # Memory and time over a day's worth of songs: eight pictures, turn after turn.
        eight = [flat(name) for name in names[:8]]
        took = []
        rss = []
        for i in range(120):
            name = names[i % 8]
            at = time.monotonic()
            players[0].tell(title=f"Song {20 + i % 8}", artUrl=eight[i % 8], track=1000 + i % 8)
            if i % 10 == 0:
                found, _ = until(bar_rect, is_only(name, 150), 3)
                took.append(round((time.monotonic() - at) * 1000))
                rss.append(pss_kb(bar.p.pid))
                time.sleep(0.3)
            else:
                time.sleep(0.45)
        found, _ = until(bar_rect, is_only(names[119 % 8], 180))
        rss.append(pss_kb(bar.p.pid))
        check("nowPlayingArtwork.memory-over-many-songs", set(found) == {names[119 % 8]} and rss[-1] - rss[2] < 20000,
              {"PSS KB every 10 songs": rss, "ms to the picture": took, "at the end": found})

        # The pictures themselves, at the scales of screens.
        name = json.loads(sway("-t", "get_outputs", "-r"))[0]["name"]
        files = os.environ.get("KIT_JOB_FILES")
        try:
            for scale in ("1", "1.75", "2"):
                sway("output", name, "scale", scale)
                time.sleep(1.5)
                pointer("move", *away)
                play(square(dots))
                time.sleep(1.5)
                x, y, _, h = box(ITEM)
                # The middle of the artwork: 8 points in, the 16 points' own middle.
                w_, h_, px = pixels((x + 11, y + h // 2 - 5, 10, 10))
                low = min(px)
                check(f"nowPlayingArtwork.sharp-at-{scale}", low > 180, {"darkest": low, "lightest": max(px), "pixels": (w_, h_)})
                def shot(what, look, rect):
                    if files:
                        subprocess.run(["grim", "-g", rect, os.path.join(files, f"{what}-{look}-{scale}.png")], check=True)

                # The pictures: the bar, then the panel, which a press brings out and only a player
                # that leaves takes back here.
                players[0].tell(title="Harbor Evening", artUrl=square(photo))
                for look in ("light", "dark"):
                    appearance({"colorScheme": look})
                    x, y, w, h = box(ITEM)
                    shot("bar", look, f"{x - 20},0 {w + 40}x{h}")
                bar.inspect.act(ITEM, surface="menu-bar")
                is_out = n.wait(lambda: node(PANEL), bool)
                time.sleep(0.8)
                check(f"nowPlayingArtwork.pictured-{scale}", bool(is_out), {"panel": bool(is_out)})
                for look in ("light", "dark"):
                    appearance({"colorScheme": look})
                    if is_out:
                        x, y, w, h = box(PANEL)
                        shot("panel", look, f"{x - 60},0 {w + 120}x{y + h + 8}")
                # A press holds it out until the pointer has been over it and left, which the
                # stand-in pointer can do at scale 1 only.
                sway("output", name, "scale", "1")
                time.sleep(1.0)
                if is_out:
                    x, y, w, h = box(PANEL)
                    pointer("move", x + w // 2, y + h // 2)
                    time.sleep(0.5)
                    pointer("move", *away)
                n.wait(lambda: node(PANEL), lambda t: not t)
                time.sleep(0.8)
        finally:
            sway("output", name, "scale", "1")
    except Exception as e:
        check("nowPlayingArtwork.run", False, {"error": str(e)[:200], "at": traceback.format_exc()[-900:]})
    finally:
        bar.stop()
        if failures:
            m.log_tail(bar)
        for player in players:
            player.stop()
        if member is not None:
            member.kill()
        service.close()
        ours.close()
        os.kill(bus_pid, signal.SIGTERM)
        if was_bus is None:
            del os.environ["DBUS_SESSION_BUS_ADDRESS"]
        for folder in (state, sound, image, facts):
            shutil.rmtree(folder, ignore_errors=True)


if __name__ == "__main__":
    if m.HELPER is None or not n.PLAYERS or not ARTWORKS or not shutil.which("dbus-daemon"):
        check("nowPlayingArtwork.run", False, {"error": "needs the system helper, the stand-in player and artwork program, and dbus-daemon",
                                               "helper": m.HELPER, "player": n.PLAYERS, "artwork": ARTWORKS})
    else:
        checks()
    sys.exit(len(failures))
