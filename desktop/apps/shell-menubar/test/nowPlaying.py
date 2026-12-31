"""What plays, in the middle of the menu bar (T555), under the headless session's compositor (sway).

The bar as it ships (../desktop/apps/shell), its system helper on a private session bus with a stand-in player
(kit-system-fake-player):

- with no player there is no item; a song playing is in the bar by name, and as paused once paused;
  the item goes when the player does;
- the pointer over the item brings the panel out, and its leaving takes it back; the panel's button
  reaches the player;
- a press and a drag on the panel's line ask the player for that place, not for one in a song that
  has changed under the pointer; where the player cannot go to a place the line takes no press;
- the feed's media keys reach the player;
- a volume change while the panel is out shows in the panel's own place, and the panel is back after;
- the level's bars move with what the output plays, over the helper and a stand-in recording tool: a
  low tone moves the low bar, a high one the high bar, silence none, and data that stops leaves dots;
- the recording tool runs only while the bars can be seen to move: not with no player, paused, muted,
  locked, with the panel out, or with motion reduced, when the bars are the still ones.

The level's look, over test/app/level.tsx: the
bar around a camera housing is exactly as tall as the housing, with the level after it; on the plain
bar the level is after the title; its bars are as tall as their numbers, and dots while paused; and
with another song the item, the artist and the level move to their places over several frames (T338).

    python3 ../desktop/apps/shell-menubar/test/nowPlaying.py     # after building the bar and test/app/level.tsx
"""
import json, os, shutil, signal, socket, subprocess, sys, tempfile, time, traceback

import menubar as m
from kitapp import App, find, pointer, results_folder
from checks import check, failures
from shell import output_size, pixels, shown_surface

PLAYERS = [p for p in (os.path.join(m.KIT, "target", "addon", "kit-system-fake-player"),
                       os.path.join(m.SYSTEM, "target", "release", "kit-system-fake-player")) if os.access(p, os.X_OK)]
LEVEL = os.path.join(m.HERE, "app", "dist", "level.mjs")


def wait(read, want, timeout=8):
    """`read()` once `want(it)` holds, or as it is after `timeout`."""
    end = time.time() + timeout
    got = read()
    while time.time() < end and not want(got):
        time.sleep(0.1)
        got = read()
    return got


def node(app, id):
    return find(app.tree(), id)


def named(tree, id):
    """Every node of this name."""
    out = [tree] if tree.get("id") == id else []
    return out + [n for c in tree.get("children", []) for n in named(c, id)]


def middle(app, id):
    got = wait(lambda: node(app, id), bool)
    if got is None:
        raise RuntimeError("no node " + id)
    b = got["bounds"]
    return int(b[0] + b[2] / 2), int(b[1] + b[3] / 2)


class Player:
    def __init__(self, bus, **song):
        self.proc = subprocess.Popen([PLAYERS[0], "Check"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     env=dict(os.environ, DBUS_SESSION_BUS_ADDRESS=bus))
        self.said = b""
        os.set_blocking(self.proc.stdout.fileno(), False)
        self.tell(**song)

    def tell(self, **change):
        self.proc.stdin.write((json.dumps(change) + "\n").encode())
        self.proc.stdin.flush()

    def calls(self, want=None, timeout=3):
        """The methods called since the last look, waiting for `want` if it is given."""
        def read():
            self.said += self.proc.stdout.read() or b""
            return [l.split("called ", 1)[1] for l in self.said.decode().splitlines() if l.startswith("fake-player: called ")]
        got = wait(read, lambda c: want is None or want in c, timeout)
        self.said = b""
        return got

    def stop(self):
        self.proc.stdin.close()
        self.proc.wait(5)


def light(box):
    """How much of the bar's ink is in `box`: the sum of what is lighter than the black."""
    _, _, px = pixels(box)
    return sum(max(px[i:i + 3]) for i in range(0, len(px), 3) if max(px[i:i + 3]) > 12)


def way_out(bar, name, leave, id="bar-now-playing-item"):
    """The item's way out, read frame by frame with the clock of the motions slowed (T2907): after
    `leave()` it is still drawn, fainter each time, and then is not."""
    x, y, w, h = node(bar, id)["bounds"]
    box = (int(x) - 8, int(y), int(w) + 16, int(h) or m.HEIGHT)
    before = light(box)
    bar.inspect.call("motion_scale", scale=0.1, surface="menu-bar")
    leave()
    wait(lambda: m.label(bar, "bar-now-playing-item"), lambda l: l is None)
    seen = []
    for moment in range(10):
        seen.append(light(box))
        subprocess.run(["grim", "-g", "%d,%d %dx%d" % box, os.path.join(results_folder(), f"now-playing-{name}-{moment}.png")], timeout=10, check=True)
        time.sleep(0.25)
    time.sleep(3.0)
    after = light(box)
    bar.inspect.call("motion_scale", scale=None, surface="menu-bar")
    on_the_way = [v for v in seen if 0.05 * before < v < 0.95 * before]
    check(f"nowPlaying.leaves-slowly-{name}", len(on_the_way) >= 2 and after < 0.02 * before,
          {"light before": before, "on the way": seen, "after": after})


def player_checks():
    state = tempfile.mkdtemp(prefix="menubar-bus-")
    bus = "unix:path=" + os.path.join(state, "bus")
    daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-address=1", "--print-pid=1", "--address=" + bus],
                            capture_output=True, text=True, check=True)
    bus_pid = int(daemon.stdout.split()[1])
    os.environ["DBUS_SESSION_BUS_ADDRESS"] = bus
    sound = m.sound_state()
    image = m.image_folder(tempfile.mkdtemp(prefix="menubar-image-"))
    home = os.path.join(state, "home")
    os.makedirs(os.path.join(home, "config", "desktop"))
    ours, theirs = socket.socketpair()
    # A state line after the version, as the compositor's: until one has come the screen is taken
    # as locked.
    m.send(ours, {"feed": 1}, {"focus": None})

    def plays(mode):
        """What the stand-in recording tool records from now on."""
        with open(os.path.join(sound, "record.new"), "w") as f:
            f.write(mode + "\n")
        os.replace(os.path.join(sound, "record.new"), os.path.join(sound, "record"))

    def is_recording():
        path = os.path.join(sound, "record.pid")
        if not os.path.exists(path):
            return False
        try:
            with open(f"/proc/{int(open(path).read())}/stat") as f:
                return f.read().rsplit(")", 1)[1].split()[0] != "Z"
        except (OSError, ValueError):
            return False

    def records(want):
        return wait(is_recording, lambda r: r == want, 5) == want

    plays("silence")
    # The bar's home is its own (the appearance file), but its caches stay the session's: the checks
    # after this one (width_check) read frames, and count on what this bar's first draws compiled.
    was = dict(os.environ)
    os.environ.setdefault("XDG_CACHE_HOME", os.path.join(os.environ["HOME"], ".cache"))
    os.environ["KIT_WATCH_DRAWN"] = "bar-now-playing-level"
    bar = m.start_bar(theirs.fileno(), "UTC", 21, None, sound, image, home)
    os.environ.clear()
    os.environ.update(was)
    theirs.close()
    player = None
    item = "bar-now-playing-item"
    label = lambda: m.label(bar, item)
    there = lambda id: node(bar, id) is not None
    try:
        bar.wait_sockets(30)
        shown_surface(bar)
        time.sleep(2.0)
        check("nowPlaying.none-without-player", label() is None, {"item": label()})
        check("nowPlaying.records-nothing-without-player", not os.path.exists(os.path.join(sound, "record.starts")),
              {"starts": os.path.exists(os.path.join(sound, "record.starts"))})

        player = Player(bus, status="Playing", title="Salt", artist=["Nord"])
        playing = wait(label, lambda l: l == "Now Playing: Salt, Nord")
        check("nowPlaying.shows", playing == "Now Playing: Salt, Nord", {"item": playing})
        player.tell(status="Paused")
        paused = wait(label, lambda l: l == "Paused: Salt, Nord")
        check("nowPlaying.paused", paused == "Paused: Salt, Nord", {"item": paused})
        player.tell(status="Playing")
        wait(label, lambda l: l == "Now Playing: Salt, Nord")
        time.sleep(0.6)

        ow, oh = output_size()
        away = (ow // 4, oh - 100)

        def panel_out():
            # From away, with the panel gone: a pointer that never left would not bring it again.
            pointer("move", *away)
            wait(lambda: there("bar-now-playing-panel"), lambda t: not t)
            time.sleep(0.6)
            x, y = middle(bar, item)
            pointer("move", x, y + 1)
            pointer("move", x, y)
            is_out = wait(lambda: there("bar-now-playing-panel"), bool)
            time.sleep(0.8)
            return is_out

        before = there("bar-now-playing-panel")
        is_out = panel_out()
        pointer("move", *away)
        is_back = wait(lambda: there("bar-now-playing-panel"), lambda t: not t)
        check("nowPlaying.panel-on-hover", not before and is_out and not is_back,
              {"before": before, "over the item": is_out, "after leaving": is_back})

        time.sleep(0.6)
        player.calls()
        is_out = panel_out()
        if is_out:
            x, y = middle(bar, "bar-now-playing-panel-next")
            pointer("move", x, y)
            time.sleep(0.3)
            pointer("click")
        pressed = player.calls("Next")
        check("nowPlaying.panel-button", is_out and pressed == ["Next"], {"panel": is_out, "called": pressed})

        # The volume while the panel is out: in its place, and no pill of its own.
        is_out = panel_out()
        m.key(ours, "volumeDown")
        in_place = wait(lambda: m.label(bar, "bar-now-playing-overlay-change"), lambda l: l == "Volume, 94%", 3)
        pill = m.label(bar, "bar-overlay-change")
        after = wait(lambda: (there("bar-now-playing-overlay-change"), there("bar-now-playing-panel")),
                     lambda t: t == (False, True))
        check("nowPlaying.volume-in-the-panels-place",
              is_out and in_place == "Volume, 94%" and pill is None and after == (False, True),
              {"panel": is_out, "in its place": in_place, "the pill": pill, "after (change, panel)": after})
        pointer("move", *away)
        wait(lambda: there("bar-now-playing-panel"), lambda t: not t)

        player.calls()
        heard = []
        for key, method in (("play", "Pause"), ("next", "Next"), ("previous", "Previous")):
            m.key(ours, key)
            heard.append([key, method, player.calls(method)])
        check("nowPlaying.media-keys", all(got == [method] for _, method, got in heard), {"key, wanted, called": heard})

        # The level beside the song.
        dots, still = [3, 3, 3, 3], [7, 12, 9, 6]
        # (The play key above paused it.)
        player.tell(status="Playing")
        # Where the level comes to rest: the item is still moving when the song has just come back.
        time.sleep(0.3)
        rest = wait(lambda: bar.inspect.drawn("bar-now-playing-level", surface="menu-bar"),
                    lambda d: d is not None and not d.get("moving"), 5)
        x = round(rest["bounds"][0])

        def bars(want):
            got = wait(lambda: heights(x), lambda g: all(abs(a - b) <= 1 for a, b in zip(g, want)), 5)
            return all(abs(a - b) <= 1 for a, b in zip(got, want)), got

        for name, mode, want in (("low-tone-moves-the-low-bar", "tone 80 0.5", [14, 3, 3, 3]),
                                 ("high-tone-moves-the-high-bar", "tone 6000 0.5", [3, 3, 3, 14]),
                                 ("silence-moves-none", "silence", dots)):
            plays(mode)
            is_seen, got = bars(want)
            check(f"nowPlaying.{name}", records(True) and is_seen, {"rows lit": got, "wanted": want, "recording": is_recording()})
        plays("tone 80 0.5")
        moved, _ = bars([14, 3, 3, 3])
        plays("stop")
        is_seen, got = bars(dots)
        check("nowPlaying.dots-when-the-numbers-stop", moved and is_seen, {"moved before": moved, "rows lit": got})
        def frames(seconds):
            """The frames the app drew in `seconds`."""
            bar.inspect.call("lists", record=True)
            time.sleep(seconds)
            return len(bar.inspect.call("lists", record=False).get("drawn") or [])

        # What the bars cost: a frame for a reading at most, nothing drawn in between, and nothing at
        # all once paused. The most, 110, is 4 s of the helper's most (25 readings a second, so 100)
        # and 10 to spare; a spring between readings draws every screen frame, some 240.
        plays("music")
        time.sleep(1.5)
        drawn_playing = frames(4.0)
        check("nowPlaying.draws-no-more-than-it-is-told", 20 <= drawn_playing <= 4 * 25 + 10,
              {"frames in 4 s": drawn_playing, "most": 4 * 25 + 10})
        player.tell(status="Paused")
        time.sleep(1.5)
        drawn_paused = frames(3.0)
        # (One frame may be the clock's minute.)
        check("nowPlaying.draws-nothing-when-paused", drawn_paused <= 1, {"frames in 3 s": drawn_paused})
        player.tell(status="Playing")
        plays("tone 80 0.5")

        def lets_go(name, begin, end, want):
            """`begin` has the tool ended and the bars at `want`; `end` has it record again."""
            was = records(True)
            begin()
            let_go = records(False)
            is_seen, got = (True, None) if want is None else bars(want)
            end()
            back = records(True)
            check(f"nowPlaying.{name}", was and let_go and is_seen and back,
                  {"recording before": was, "let go": let_go, "rows lit": got, "wanted": want, "recording after": back})

        lets_go("rests-while-paused", lambda: player.tell(status="Paused"), lambda: player.tell(status="Playing"), dots)
        lets_go("rests-while-muted", lambda: m.sound_control(sound, "mute 1"), lambda: m.sound_control(sound, "mute 0"), dots)
        # The bar is drawn here all the same: the lock that covers it is the compositor's.
        lets_go("rests-while-locked", lambda: m.send(ours, {"focus": None, "locked": True}),
                lambda: m.send(ours, {"focus": None, "locked": False}), still)

        def appearance(value):
            path = os.path.join(home, "config", "desktop", "appearance.json")
            with open(path + ".new", "w") as f:
                json.dump(value, f)
            os.replace(path + ".new", path)

        lets_go("still-with-motion-reduced", lambda: appearance({"isMotionReduced": True}), lambda: appearance({}), still)
        lets_go("rests-while-the-panel-is-out", panel_out, lambda: pointer("move", *away), None)

        # A place in the song, from the panel's line (T837).
        length = 200.0
        line = "bar-now-playing-position-line"
        player.tell(status="Paused", title="Tide", length=int(length * 1e6))
        wait(label, lambda l: l == "Paused: Tide, Nord")
        player.calls()

        def places(want=None, timeout=3):
            """The places the player was asked for since the last look, in seconds."""
            return [int(c.split()[1]) / 1e6 for c in player.calls(want, timeout) if c.startswith("SetPosition ")]

        def along(share):
            """The point at `share` of the line: the place that takes the press reaches 4 past each end."""
            x, y, w, h = node(bar, line)["bounds"]
            return int(x + 4 + share * (w - 8)), int(y + h / 2)

        is_out = panel_out()
        got = wait(lambda: node(bar, line), bool)
        check("nowPlaying.line-is-a-slider",
              is_out and got is not None and got.get("role") == "slider" and m.label(bar, line) == "Position",
              {"panel": is_out, "node": got and {k: got.get(k) for k in ("role", "bounds")}})

        def near(got, share):
            # A point of the line is about a second of this song.
            return len(got) == 1 and abs(got[0] - share * length) <= 3

        pointer("move", *along(0.25))
        time.sleep(0.2)
        pointer("click")
        clicked = places("SetPosition")
        check("nowPlaying.line-press", near(clicked, 0.25), {"asked": clicked, "wanted": 0.25 * length})

        time.sleep(1.5)
        pointer("move", *along(0.4))
        time.sleep(0.2)
        pointer("down")
        pointer("move", *along(0.6))
        pointer("move", *along(0.75))
        held = places(timeout=1)
        pointer("up")
        dragged = places("SetPosition")
        check("nowPlaying.line-drag", held == [] and near(dragged, 0.75),
              {"while held": held, "on release": dragged, "wanted": 0.75 * length})

        time.sleep(1.5)
        pointer("move", *along(0.5))
        time.sleep(0.2)
        pointer("down")
        player.tell(title="Ebb")
        time.sleep(1.0)
        pointer("move", *along(0.6))
        time.sleep(0.2)
        pointer("up")
        late = places(timeout=1.5)
        check("nowPlaying.line-held-over-another-song", late == [], {"asked": late})

        where = along(0.3)
        player.tell(canSeek=False)
        gone = wait(lambda: there(line), lambda t: not t)
        shown = there("bar-now-playing-position")
        pointer("move", *where)
        time.sleep(0.2)
        pointer("click")
        asked = places(timeout=1.5)
        check("nowPlaying.line-only-shows-where-it-cannot", not gone and shown and asked == [],
              {"a slider": gone, "the position shown": shown, "asked": asked})
        pointer("move", *away)

        time.sleep(1.0)

        def back():
            player.tell(status="Playing", title="Salt", artist=["Nord"])
            wait(label, lambda l: l == "Now Playing: Salt, Nord")
            time.sleep(1.0)

        back()
        way_out(bar, "stopped", lambda: player.tell(status="Stopped"))
        back()
        way_out(bar, "crashed", lambda: player.proc.kill())
        player = Player(bus, status="Playing", title="Salt", artist=["Nord"])
        back()

        way_out(bar, "quit", lambda: player.stop())

        # As on a desktop: the app that quits had the keyboard, and another has it then.
        m.send(ours, {"focus": {"app_id": "com.rougeos.Tasks", "title": "Tasks"}})
        player = Player(bus, status="Playing", title="Salt", artist=["Nord"])
        back()

        def quits_focused():
            player.stop()
            m.send(ours, {"focus": {"app_id": "org.example.Other", "title": "Other"}})

        way_out(bar, "quit-with-the-focus", quits_focused)
        player = Player(bus, status="Playing", title="Salt", artist=["Nord"])
        back()

        def stops_and_quits():
            player.tell(status="Stopped")
            time.sleep(0.02)
            player.stop()

        way_out(bar, "stops-then-quits", stops_and_quits)
        player = Player(bus, status="Playing", title="Salt", artist=["Nord"])
        back()
        appearance({"isMotionReduced": True})
        time.sleep(1.0)
        way_out(bar, "quit-with-motion-reduced", lambda: player.stop())
        appearance({})
        player = Player(bus, status="Playing", title="Salt", artist=["Nord"])
        back()
        panel_out()
        way_out(bar, "quit-with-the-panel-out", lambda: player.stop(), "bar-now-playing-panel")
        pointer("move", *away)
        player = None
        check("nowPlaying.records-nothing-once-its-player-is-gone", records(False), {"recording": is_recording()})
        gone = wait(label, lambda l: l is None)
        check("nowPlaying.gone-with-its-player", gone is None, {"item": gone})
    except Exception as e:
        check("nowPlaying.run", False, {"error": str(e)[:200], "at": traceback.format_exc()[-900:]})
    finally:
        bar.stop()
        if failures:
            m.log_tail(bar)
        if player is not None:
            player.stop()
        ours.close()
        os.kill(bus_pid, signal.SIGTERM)
        del os.environ["DBUS_SESSION_BUS_ADDRESS"]
        for folder in (state, sound, image):
            shutil.rmtree(folder, ignore_errors=True)


def level_app(shape, state="playing", change=False):
    a = App(bundle=LEVEL, painter="shipped", n=22, cwd=m.PROGRAM,
            env={"BAR": shape, "STATE": state, "CHANGE": "1" if change else "0",
                 "KIT_WATCH_DRAWN": "bar-now-playing-item,bar-now-playing-text-artist,bar-now-playing-level"})
    a.wait_sockets(30)
    shown_surface(a)
    time.sleep(2.0 if not change else 0.5)
    return a


def drawn(app, id):
    """Where the node is drawn, `[x, y, width, height]`: what is inside a button is not in the tree."""
    got = app.inspect.drawn(id, surface="menu-bar")
    if got is None:
        raise RuntimeError("nothing drawn for " + id)
    return got["bounds"]


def heights(x):
    """The rows of light in the middle of each of the four bars of a level that starts at `x`."""
    w, h, px = pixels((x, 0, 18, 34))
    return [sum(sum(px[(r * w + c) * 3:(r * w + c) * 3 + 3]) > 3 * 96 for r in range(h)) for c in (1, 6, 11, 16)]


def level_checks():
    ow, _ = output_size()
    for shape, height in (("housing", 34), ("plain", 28)):
        for state in ("playing", "paused"):
            a = level_app(shape, state)
            try:
                # The band, not the surface around it, which has the same name.
                bar = min((n["bounds"] for n in named(a.tree(), "menu-bar")), key=lambda b: b[3])
                item = node(a, "bar-now-playing-item")["bounds"]
                level = drawn(a, "bar-now-playing-level")
                seen = {"bar": bar, "item": item, "level": level, "output": ow}
                if state == "playing":
                    if shape == "housing":
                        # The housing is the middle 220 points: the artwork before it, the level after.
                        system = node(a, "menu-bar-system")["bounds"]  # (every item takes the whole bar, T2768)
                        check("nowPlaying.bar-as-tall-as-the-housing", bar[3] == height and item[3] == height and system[1::2] == [0, height],
                              dict(seen, system=system))
                        check("nowPlaying.level-after-the-housing",
                              level[0] >= ow / 2 + 110 and item[0] + 8 + 18 <= ow / 2 - 110, seen)
                    else:
                        artist = drawn(a, "bar-now-playing-text-artist")
                        check("nowPlaying.level-after-the-title",
                              bar[3] == height and level[0] >= artist[0] + artist[2], dict(seen, artist=artist))
                got = heights(round(level[0]))
                want = [7, 12, 9, 6] if state == "playing" else [3, 3, 3, 3]
                check(f"nowPlaying.level-heights-{shape}-{state}", all(abs(g - w) <= 1 for g, w in zip(got, want)),
                      {"rows lit": got, "wanted": want, "at": level})
            finally:
                a.stop()


def width_check():
    """Another song, frame by frame: the item's width, the artist's place and the level's each have
    frames under way (between 5 and 95 % of the way), and no frame takes more than half of it."""
    a = level_app("plain", change=True)
    try:
        a.inspect.call("lists", record=True)
        a.inspect.present()  # a frame from before the change: a size taken at once draws none
        time.sleep(3.0)
        drawn = [f.get("nodes") or {} for f in a.inspect.call("lists", record=False).get("drawn") or []]
        parts = {"width": ("bar-now-playing-item", 2), "artist": ("bar-now-playing-text-artist", 0),
                 "level": ("bar-now-playing-level", 0)}
        for name, (id, side) in parts.items():
            v = [n[id]["rect"][side] for n in drawn if (n.get(id) or {}).get("rect")]
            # The first song change in the record: from the first value to the one it comes to rest at.
            start = next((i for i, x in enumerate(v) if abs(x - v[0]) > 0.5), None)
            run = [] if start is None else v[start - 1:start + 1]
            # Only this change: up to where the value turns back for the next song.
            for x in [] if start is None else v[start + 1:start + 40]:
                if (x - run[-1]) * (run[1] - run[0]) < -0.5:
                    break
                run.append(x)
            way = run[-1] - run[0] if run else 0
            under = sum(0.05 < (x - run[0]) / way < 0.95 for x in run) if way else 0
            step = max((abs(q - p) for p, q in zip(run, run[1:])), default=0) / abs(way) if way else 1
            check(f"nowPlaying.another-song-moves-{name}", abs(way) >= 8 and under >= 4 and step <= 0.5,
                  {"way": way, "largest step": round(step, 2), "frames under way": under, "frames": len(v)})
    finally:
        a.stop()


if __name__ == "__main__":
    if m.HELPER is None or not PLAYERS or not shutil.which("dbus-daemon"):
        check("nowPlaying.run", False, {"error": "needs the system helper, the stand-in player and dbus-daemon",
                                        "helper": m.HELPER, "player": PLAYERS, "dbus-daemon": shutil.which("dbus-daemon")})
    else:
        player_checks()
        level_checks()
        width_check()
    sys.exit(len(failures))
