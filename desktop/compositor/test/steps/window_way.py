"""A minimized window goes to its place in the dock on a path that bends, and comes back by it (T2464: to_dock.rs,
way.rs). Where it is on its way is held against the numbers of the preview that the design was chosen from (T1941)."""
import json
import math
import os
import socket
import time

SECONDS = (75, 80)  # pixman and gles on a hosted runner, as the check prints them

DOCK = "org.rouge.Shell.dock"
SCREEN = (1200, 800)
# The dock: its surface over the whole width, its bar in it.
HEIGHT, BAR = 80, (400, 8, 400, 64)
COLOR, WIDE, OTHER = (0x22, 0x22, 0x22), (0x33, 0x55, 0xAA), (0xCC, 0x88, 0x22)
# The preview's (kit/apps/prototypes/minimize/way.ts): the springs' durations, and the strength of the bend.
AWAY, BACK, STRONGEST = (0.3, 0.4), (0.42, 0.32), 800
# to_dock.rs, NAMED.
NAMED = 0.25


def bend(place, slot, width=SCREEN[0]):
    x = place[0] + place[2] / 2
    dx, dy = slot[0] + slot[2] / 2 - x, slot[1] + slot[3] / 2 - (place[1] + place[3] / 2)
    by = STRONGEST * max(-1, min(1, 2 * x / width - 1)) / max(1, math.hypot(dx, dy))
    return dy * by, -dx * by


def at_rest(at):
    """The six numbers of the path, each with its speed: the bend's lead and the width, the straight path and the height."""
    return [(v, 0) for v in (0, 0, at[2], at[0] + at[2] / 2, at[1], at[3])]


def goes(now, place, slot, ms, is_away):
    """The same `ms` after it is sent to the dock, or to its place. Each is on a spring that never swings past."""
    bx, by = bend(place, slot) if is_away else (0, 0)
    x, y, w, h = slot if is_away else place
    lead, along = AWAY if is_away else BACK
    out = []
    for (at, speed), to, duration in zip(now, (bx, by, w, x + w / 2 - bx, y - by, h), (lead,) * 3 + (along,) * 3):
        k, t = 2 * math.pi / duration, ms / 1000
        far, slope = at - to, speed + k * (at - to)
        out.append((to + (far + slope * t) * math.exp(-k * t), (slope - k * (far + slope * t)) * math.exp(-k * t)))
    return out


def body(now):
    bx, by, w, x, y, h = (v for v, _ in now)
    return [bx + x - w / 2, by + y, w, h]


def path(place, slot, ms, is_away):
    """Where the window's body is, `ms` after it set off from the one place to the other, at rest there."""
    return body(goes(at_rest(place if is_away else slot), place, slot, ms, is_away))


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: window_way: {what} (T2464)")
    rt = os.path.join(work, f"{renderer}-window-way")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    file = os.path.join(rt, "dock.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(file)
    listener.listen(4)
    with open(os.path.join(folder, "dock.shell"), "w") as f:
        # (A piece with an area says how much motion the person wants.)
        f.write(f"command = {probe} --connect {file}\norder = 10\nfeed = yes\ndock = {DOCK}\narea = org.rouge.Shell.column\n")

    def run(name, screen, scale, does, **more):
        """`does` with a compositor of its own, on a screen of that many points."""
        size, hc.SIZE = hc.SIZE, tuple(v * scale for v in screen)
        try:
            comp, ctl, cenv, log = hc.start(renderer, target, rt, name, {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_ENTERING": "1", **more},
                                            ("--shell-folders", folder, "--scale", str(scale)), corners=False)
        finally:
            hc.SIZE = size
        d = Desk(hc, target, ctl, cenv, hc.ShellProbe(listener), screen)
        try:
            does(d)
        finally:
            for p in d.probes:
                p.close()
            hc.stop(comp, log)

    run("way", SCREEN, 1, lambda d: paths(hc, d, say))
    run("way-else", SCREEN, 1, lambda d: otherwise(hc, d, say))
    run("way-icon", SCREEN, 1, lambda d: icon(hc, d, say))
    if renderer == "pixman":
        home = os.path.join(rt, "home")
        os.makedirs(home, 0o700)
        run("way-most", SCREEN, 1, lambda d: most(hc, d, say, home), ROUGE_SHORTCUT_KEY_FOLDER=home, ROUGE_COMPOSITOR_TEST_SCREEN_SECOND_MS="100")
    run("way-times", (1920, 1080), 2, lambda d: times(hc, renderer, d, say))


class Desk:
    """A desktop with a dock that says where the pictures belong."""

    def __init__(self, hc, target, ctl, cenv, dock, screen):
        self.hc, self.target, self.ctl, self.cenv, self.dock, self.screen, self.probes = hc, target, ctl, cenv, dock, screen, []
        dock(f"layer {DOCK} top {screen[0]} {HEIGHT} 222222 anchor=blr exclusive={HEIGHT} keyboard=none argb")
        self.bar(True)
        self.ask(cmd="test_motion", x=1, y=1)
        # A window goes where it is brought, and lines up with no other.
        self.ask(cmd="set_alignment", hold=0)
        time.sleep(0.3)

    def bar(self, is_there):
        self.dock(f"material layer:{DOCK} rects {' '.join(str(v) for v in BAR) + ' 20' if is_there else ''}".strip())
        self.dock(f"layer-commit {DOCK}")

    def ask(self, **req):
        return self.hc.told_to(self.ctl, req)

    def windows(self):
        return self.ask(cmd="windows")["windows"]

    def window(self, i):
        return next(w for w in self.windows() if w["id"] == i)

    def place(self, i):
        w = self.window(i)
        return [w["x"], w["y"], w["width"], w["height"]]

    def app(self, w, h, color=WIDE, at=None, is_seen=True):
        """A window with no frame of ours; `at`: where its corner is brought, and that is seen in a frame."""
        p = self.hc.Probe(self.target, self.cenv)
        self.probes.append(p)
        before = {v["id"] for v in self.windows()}
        p(f"toplevel {w} {h} {''.join(f'{c:02x}' for c in color)} app=org.example.App")
        p("frame 500")
        i = self.hc.wait_for(lambda: next((v["id"] for v in self.windows() if v["id"] not in before), None), 5)
        self.still()
        if at:
            x, y, *_ = self.place(i)
            self.ask(cmd="test_motion", x=x + 20, y=y + 20)
            self.ask(cmd="test_button", x=x + 20, y=y + 20, state="press")
            p("move")
            self.ask(cmd="test_motion", x=at[0] + 20, y=at[1] + 20)
            self.ask(cmd="test_button", x=at[0] + 20, y=at[1] + 20, state="release")
            assert self.hc.wait_for(lambda: self.place(i)[:2] == list(at), 3), f"it was not moved to {at}: {self.place(i)}"
            self.ask(cmd="test_motion", x=1, y=1)
            if is_seen:
                self.frame()
        return p, i

    def ways(self):
        return self.ask(cmd="ways")["ways"]

    def on_way(self, i):
        return next((w for w in self.ways()["windows"] if w["window"] == i), None)

    def still(self):
        busy = lambda: self.ways()["windows"] or self.ask(cmd="leaving")["leaving"]["windows"] or self.ask(cmd="entering")["entering"]["windows"]  # noqa: E731
        assert self.hc.wait_for(lambda: not busy(), 5), f"one is still on its way: {busy()}"

    def slot(self, *places, front=(0, 0, 0, 0)):
        """The dock says where each window's picture belongs, on the screen: (window, x, y, w, h). `front`: where
        its own pixels are over each, from the place's corner, as at an app's icon."""
        top = self.screen[1] - HEIGHT
        told = [v for i, x, y, w, h in places for v in (i >> 32, i & 0xFFFFFFFF, *(round(v * 256) for v in (x, y - top, w, h, 0, *front, 0, 0)))]
        self.dock(" ".join(["pictures", DOCK, "places", *map(str, told)]))
        self.dock(f"pictures {DOCK} commit")

    def minimize(self, p, i):
        p("minimize")
        assert self.hc.wait_for(lambda: self.window(i)["minimized"], 5), f"{i} was not minimized"

    def bring(self, i):
        for state in ("press", "release"):
            self.ask(cmd="test_button", x=self.screen[0] // 2, y=self.screen[1] - 3, state=state)
        assert self.dock("feed-write " + (json.dumps({"bring": i}) + "\n").encode().hex()) == "wrote"
        assert self.hc.wait_for(lambda: not self.window(i)["minimized"], 5), f"{i} did not come back"

    def hold(self, ms=None):
        self.ask(cmd="hold_ways", **({} if ms is None else {"ms": ms}))

    def frame(self):
        """The last frame drawn is what there is to look at: one of now."""
        n = self.ask(cmd="frames")["frames"]["drawn"]
        self.hc.wait_for(lambda: self.ask(cmd="frames")["frames"]["drawn"] > n + 1, 0.5, 0.01)

    def see(self):
        """The color at a point of the screen."""
        self.frame()
        rows = self.hc.png_rgba(self.ask(cmd="picture")["png"])[2]
        return lambda x, y: self.hc.pixel(rows, round(x), round(y))


def filled(hc, at, r, color):
    """The points just inside a rectangle that have another color, and those just outside it that have it."""
    x, y, w, h = r
    inside = [(x + w * i, y + h * j) for i in (0.1, 0.5, 0.9) for j in (0.1, 0.5, 0.9)]
    outside = [(x - 4, y + h / 2), (x + w + 4, y + h / 2), (x + w / 2, y - 4)]
    return [p for p in inside if not hc.close(at(*p), color, 4)] + [p for p in outside if hc.close(at(*p), color, 4)]


def paths(hc, d, say):
    near = lambda a, b, by=0.2: bool(a) and all(abs(x - y) <= by for x, y in zip(a, b))  # noqa: E731
    slot = [700, 740, 48, 32]

    # From the left, the middle and the right, as the preview's path is; and back.
    for what, x in (("on the left", 20), ("in the middle", 400), ("on the right", 760)):
        p, i = d.app(400, 300, at=(x, 100))
        home = d.place(i)
        for ms in (60, 150):
            d.slot((i, *slot))
            d.hold(ms)
            d.minimize(p, i)
            want = path(home, slot, ms, True)
            w = hc.wait_for(lambda: (w := d.on_way(i)) and near(w["at"], want) and w, 2) or d.on_way(i)
            off = filled(hc, d.see(), w["at"], WIDE)
            say(near(w["at"], want) and w["named"] and not off, f"a window {what} is {ms} ms on its way to the dock where the preview has it, and drawn there: {w}, {want} is meant, {off}")
            d.hold()
            d.still()
            d.hold(ms)
            d.bring(i)
            want = path(home, slot, ms, False)
            w = hc.wait_for(lambda: (w := d.on_way(i)) and near(w["at"], want) and w, 2) or d.on_way(i)
            off = filled(hc, d.see(), w["at"], WIDE)
            say(near(w["at"], want) and not off, f"and {ms} ms on its way back: {w}, {want} is meant, {off}")
            d.hold()
            d.still()
        say(d.place(i) == home and not filled(hc, d.see(), home, WIDE), f"a window {what} is back where it was: {d.place(i)}, {home}")
        d.minimize(p, i)
        d.still()
        p("drop-main")
        d.slot()

    # Moved, and minimized before a frame showed it there: it goes from where it was seen.
    p, i = d.app(400, 300, at=(20, 100), is_seen=False)
    d.slot((i, *slot))
    d.hold(60)
    d.minimize(p, i)
    w = hc.wait_for(lambda: d.on_way(i), 2)
    off = filled(hc, d.see(), w["at"], WIDE)
    say(not off, f"one that moved just before is drawn where it is on its way: {w}, {off}")
    d.hold()
    d.still()
    p("drop-main")
    d.slot()

    # In front of the other windows and of the dock; the small picture is there when it is.
    p, i = d.app(300, 200, at=(100, 100))
    q, _ = d.app(500, 590, OTHER, at=(500, 120))
    d.slot((i, *slot))
    d.hold(170)
    d.minimize(p, i)
    w = hc.wait_for(lambda: d.on_way(i), 2)
    at = d.see()
    over, x, y = path([100, 100, 300, 200], slot, 170, True), slot[0] + slot[2] - 4, slot[1] + slot[3] - 4
    say(500 < over[0] < 900 and over[1] + over[3] < 710 and not filled(hc, at, over, WIDE), f"on its way it is in front of another window: {over}, {filled(hc, at, over, WIDE)}")
    say(hc.close(at(x, y), COLOR, 4), f"and its small picture is not in the dock yet: {at(x, y)}")
    d.hold(330)
    over = path([100, 100, 300, 200], slot, 330, True)
    at = d.see()
    x, y = over[0] + 10, over[1] + over[3] / 2
    say(y > d.screen[1] - HEIGHT and x < slot[0] - 5 and hc.close(at(x, y), WIDE, 4), f"and it is in front of the dock: {over}, {at(x, y)}")
    d.hold()
    d.still()
    say(not filled(hc, d.see(), slot, WIDE), f"then the small picture is where it went: {filled(hc, d.see(), slot, WIDE)}")

    # What lies under it takes a press.
    d.bring(i)
    d.still()
    d.hold(150)
    d.minimize(p, i)
    x, y, w, h = path([100, 100, 300, 200], slot, 150, True)
    over = (max(x + w / 2, 520), y + h / 2)
    before = p("pointer"), q("pointer")
    d.ask(cmd="test_motion", x=over[0], y=over[1])
    d.ask(cmd="test_button", x=over[0], y=over[1], state="press")
    d.ask(cmd="test_button", x=over[0], y=over[1], state="release")
    after = p("pointer"), q("pointer")
    say(x < over[0] < x + w and after[0] == before[0] and after[1] != before[1], f"a press on it on its way is the window's under it: {before}, then {after}")
    d.hold()
    d.still()
    d.ask(cmd="test_motion", x=1, y=1)

    # Called back on its way, and sent off again: it turns round from where it is, at the speed it has.
    d.bring(i)
    d.still()
    turned, home, now, looks = d.ways()["turned"], d.place(i), at_rest(d.place(i)), []
    d.hold(90)
    for is_away in (True, False, True, False):
        now = goes(now, home, slot, 90, is_away)
        d.minimize(p, i) if is_away else d.bring(i)
        w = hc.wait_for(lambda: (w := d.on_way(i)) and near(w["at"], body(now)) and w, 1) or d.on_way(i)
        looks.append((near(w and w["at"], body(now)), w and w["at"], body(now)))
    off = [look for look in looks if not look[0]] or filled(hc, d.see(), body(now), WIDE)
    d.hold()
    d.still()
    say(d.ways()["turned"] == turned + 3 and not off and d.place(i) == home,
        f"called back on its way, minimized and called back again, it turns round each time from where it is, at its speed: {d.ways()['turned'] - turned} times, {off or looks}")

    # Not named at first, and then; and never.
    d.slot()
    d.hold(100)
    d.minimize(p, i)
    guess = [BAR[0] + BAR[2] - BAR[3] / 6 * 5, d.screen[1] - HEIGHT + BAR[1] + BAR[3] / 6, BAR[3] / 1.5, BAR[3] / 1.5]
    w = d.on_way(i)
    say(bool(w) and not w["named"] and near(w["slot"], guess), f"with no place named yet it sets off to the end of the dock's bar: {w}, {guess}")
    d.slot((i, *slot))
    w = hc.wait_for(lambda: (w := d.on_way(i)) and w["named"] and w, 1) or d.on_way(i)
    say(bool(w) and near(w["slot"], slot), f"and turns to its place once that is named: {w}")
    d.hold()
    d.still()
    d.bring(i)
    d.still()
    d.slot()
    faded = d.ways()["faded"]
    t = time.monotonic()
    d.minimize(p, i)
    stood = hc.wait_for(lambda: (w := d.on_way(i)) and w["strength"] < 1 and w, 2, 0.005)
    took = time.monotonic() - t
    d.still()
    say(bool(stood) and NAMED - 0.05 < took < NAMED + 0.3 and d.ways()["faded"] == faded + 1, f"never named one, it stops after {took:.2f} s and fades: {stood}")
    d.slot((i, *slot))
    say(hc.wait_for(lambda: not filled(hc, d.see(), slot, WIDE), 2), "and its small picture is there as soon as the dock names the place")

    # Past the screen's edge at its place: whole on its way.
    d.bring(i)
    d.still()
    d.ask(cmd="test_motion", x=360, y=120)
    d.ask(cmd="test_button", x=360, y=120, state="press")
    p("move")
    d.ask(cmd="test_motion", x=60, y=300)
    d.ask(cmd="test_button", x=60, y=300, state="release")
    d.ask(cmd="test_motion", x=600, y=790)
    d.frame()
    home = d.place(i)
    for does, is_away, ms in ((lambda: d.minimize(p, i), True, 150), (lambda: d.bring(i), False, 90)):
        d.hold(ms)
        does()
        want = path(home, slot, ms, is_away)
        off = filled(hc, d.see(), want, WIDE)
        say(home[0] < -150 and want[0] > 0 and not off, f"a window that is past the screen's edge is whole {'on its way' if is_away else 'on its way back'}: {home}, {want}, {off}")
        d.hold()
        d.still()

    # Closed by its app on its way.
    for is_away in (True, False):
        p, i = d.app(300, 200, at=(100, 100))
        d.slot((i, *slot))
        if not is_away:
            d.minimize(p, i)
            d.still()
        d.minimize(p, i) if is_away else d.bring(i)
        time.sleep(0.08)
        p("drop-main")
        first = d.on_way(i)
        looks = [w for _ in range(10) if (w := d.on_way(i))]
        d.still()
        say(bool(first) and first["strength"] < 1 and all(w["at"] == first["at"] for w in looks), f"closed by its app {'on its way' if is_away else 'on its way back'}, it stands and fades: {first}, {len(looks)} more looks")
    d.slot()

    # The lock ends it.
    p, i = d.app(300, 200, at=(100, 100))
    d.slot((i, *slot))
    d.hold(100)
    d.minimize(p, i)
    before = d.on_way(i)
    d.ask(cmd="lock")
    locked = hc.wait_for(lambda: not d.on_way(i), 2)
    d.ask(cmd="unlock")
    d.hold()
    say(bool(before) and locked, f"the lock ends it: {before}")


def icon(hc, d, say):
    """The app's icon at a small picture's corner is the dock's: it is told to draw none while the window is
    far, and what it has there comes over the window as it arrives."""
    # to_dock.rs, ICON_COMES and ICON_WHOLE.
    comes, whole = 2.5, 1.25
    # A place, and what the dock has in front of it: partly past it, as an icon at its corner is.
    slot, front = [700, 740, 48, 32], (28, 12, 26, 26)
    # One point of that inside the place, and one past it.
    points = ((slot[0] + 36, slot[1] + 20), (slot[0] + 51, slot[1] + 20))
    # (Over its place in the dock from the start, so that the window is over those points all the way.)
    p, i = d.app(900, 660, at=(280, 110))
    home = d.place(i)
    d.slot((i, *slot), front=front)

    def told():
        """What the dock was last told of the window."""
        lines = [json.loads(line) for line in json.loads(d.dock("feed"))["lines"]]
        last = next((line["windows"] for line in reversed(lines) if "windows" in line), [])
        return next((w for w in last if w["window"] == i), {})

    def covers(body, x, y):
        return body[0] + 1 < x < body[0] + body[2] - 1 and body[1] + 1 < y < body[1] + body[3] - 1

    size = lambda body: max(body[2] / slot[2], body[3] / slot[3])  # noqa: E731
    # The first moment at which the window is so large as each of these at most, or larger still.
    at = lambda want: next(ms for ms in range(0, 700) if size(path(home, slot, ms, True)) <= want)  # noqa: E731
    looks = [("far", 0), ("still far", at(comes + 0.4)), ("coming", at((comes + whole) / 2)), ("near", at(whole - 0.1))]
    seen = []
    d.hold(0)
    d.minimize(p, i)
    for what, ms in looks:
        d.hold(ms)
        body = path(home, slot, ms, True)
        strength = max(0, min(1, (comes - size(body)) / (comes - whole)))
        want = tuple(round(strength * o + (1 - strength) * w) for o, w in zip(COLOR, WIDE))
        coming = size(body) > comes
        hc.wait_for(lambda: told().get("coming", False) == coming, 1)
        see = d.see()
        here = [see(x, y) for x, y in points if covers(body, x, y)]
        w = d.on_way(i)
        ok = bool(here) and told().get("minimized") and told().get("coming", False) == coming and all(hc.close(c, want, 8) for c in here)
        seen.append(ok)
        say(ok, f"{what}, {ms} ms on its way and {size(body):.2f} times its place: the dock is told coming {coming}, and its own pixels are over the window at {strength:.2f}: {told()}, {here}, {want} is meant, {w}")
    d.hold()
    d.still()
    say(not told().get("coming") and hc.close(d.see()(*points[0]), COLOR, 4), f"there, it is not coming, and the dock's pixels are over its picture: {told()}")

    # Called back while it is still far: the dock is never told that it may draw the icon.
    d.bring(i)
    d.still()
    before = len(json.loads(d.dock("feed"))["lines"])
    d.hold(looks[1][1])
    d.minimize(p, i)
    hc.wait_for(lambda: told().get("coming"), 1)
    d.bring(i)
    d.hold()
    d.still()
    time.sleep(0.4)
    after = [w for line in json.loads(d.dock("feed"))["lines"][before:] for w in json.loads(line).get("windows", []) if w["window"] == i and w.get("minimized")]
    say(bool(after) and all(w.get("coming") for w in after), f"called back while far, it was never told as minimized without coming: {after}")


def otherwise(hc, d, say):
    """Its dialogs, a dock that is off the screen, and when there is no way or it ends at once."""
    slot = [700, 740, 48, 32]
    p, i = d.app(300, 200, at=(100, 100))
    d.slot((i, *slot))
    home = d.place(i)

    def held(ms=100):
        """Minimized, and held on its way."""
        d.hold(ms)
        d.minimize(p, i)
        return hc.wait_for(lambda: d.on_way(i), 2)

    def back():
        d.hold()
        if d.window(i)["minimized"]:
            d.bring(i)
        d.still()

    # A dialog of it.
    before = {w["id"] for w in d.windows()}
    p("extra 1 120 60 cc8822 child")
    p("frame 300")
    d.still()
    dialog = next(w["id"] for w in d.windows() if w["id"] not in before)
    x, y, w, h = d.place(dialog)
    for ms, does, is_away in ((100, lambda: d.minimize(p, i), True), (100, lambda: d.bring(i), False)):
        d.hold(ms)
        does()
        to = path(home, slot, ms, is_away)
        kx, ky = to[2] / home[2], to[3] / home[3]
        its = [to[0] + (x - home[0]) * kx, to[1] + (y - home[1]) * ky, w * kx, h * ky]
        off = filled(hc, d.see(), its, OTHER)
        say(not off, f"its dialog lies on it as before {'on its way' if is_away else 'on its way back'}: {to}, {its}, {off}")
        d.hold()
        d.still()
    p("extra-gone")
    d.still()

    # A dock that hides: to where its place is, under the screen's edge.
    d.dock(f"layer-zone {DOCK} 0")
    d.ask(cmd="test_motion", x=600, y=100)
    away = hc.wait_for(lambda: not hc.close(d.see()(600, d.screen[1] - 20), COLOR, 4), 6)
    w = held()
    say(away and bool(w) and w["named"] and w["slot"] == [slot[0], slot[1] + HEIGHT, *slot[2:]], f"with a dock that is away it goes to its place under the screen's edge: {w}")
    d.hold()
    d.still()
    d.dock(f"layer-zone {DOCK} {HEIGHT}")
    assert hc.wait_for(lambda: hc.close(d.see()(600, d.screen[1] - 20), COLOR, 4), 6), "the dock is not back"
    back()

    # What ends it at once.
    for what, does, undo in (("another scale", lambda: d.ask(cmd="set_scale", scale=1.25), lambda: d.ask(cmd="set_scale", scale=1)),
                             ("another desktop", lambda: d.ask(cmd="test_desktop_go", desktop=other), lambda: d.ask(cmd="test_desktop_go", desktop=first))):
        if what == "another desktop":
            first = d.ask(cmd="desktops")["rows"][0]["in_sight"]
            other = d.ask(cmd="test_desktop_add")["desktop"]
        w = held()
        does()
        gone = hc.wait_for(lambda: not d.on_way(i), 1)
        say(bool(w) and bool(gone) and d.window(i)["minimized"], f"{what} ends it at once, where it goes: {w}, then {d.on_way(i)}")
        d.hold()
        undo()
        time.sleep(0.8)
        back()

    # No way at all: the fade in its place.
    def fades(what):
        stats = lambda: d.ask(cmd="leaving")["leaving"]["window_stats"]  # noqa: E731
        was, made, looks = d.ways()["set_off"], stats()["made"], []
        for does in (lambda: d.minimize(p, i), lambda: d.bring(i)):
            does()
            small = str(i) in d.ask(cmd="window_pictures")["window_pictures"]["sizes"]
            looks.append((d.ways()["windows"], d.ways()["set_off"] - was, stats()["made"] - made, small))
            d.still()
        say([look[:3] for look in looks] == [([], 0, 1)] * 2 and looks[0][3], f"{what} it goes and comes by the fade, and has its small picture: {looks}, {stats()['why']}")

    for word, want in (("reduced", True), ("full", False)):
        assert d.dock("feed-write " + (json.dumps({"motion": word}) + "\n").encode().hex()) == "wrote"
        time.sleep(0.2)
        if want:
            fades("with reduced motion")
    w = held()
    say(bool(w), f"and with full motion again it is on its way: {w}")
    back()
    d.ask(cmd="test_screen_add", width=d.screen[0], height=d.screen[1])
    x, y, *_ = d.place(i)
    d.ask(cmd="test_motion", x=x + 20, y=y + 20)
    d.ask(cmd="test_button", x=x + 20, y=y + 20, state="press")
    p("move")
    # (In steps, as a hand does it: a frame has it on the second screen before the last one.)
    for by in (200, 210, 220):
        d.ask(cmd="test_motion", x=d.screen[0] + by, y=200)
        d.frame()
    d.ask(cmd="test_button", x=d.screen[0] + 220, y=200, state="release")
    assert hc.wait_for(lambda: d.place(i)[0] >= d.screen[0], 3), f"it is not on the second screen: {d.place(i)}"
    d.frame()
    fades("from another screen than the dock's")


def most(hc, d, say, home):
    """How many are on their way at once, and that a picture is let go when no frame comes for it."""
    apps = [d.app(200, 150, at=(100 + 160 * n, 100)) for n in range(5)]
    d.slot(*((i, 500 + 50 * n, 740, 40, 30) for n, (_, i) in enumerate(apps)))
    d.hold(100)
    for p, i in apps:
        d.minimize(p, i)
        # (More may not leave in a quarter of a second.)
        time.sleep(0.3)
    on, want = [w["window"] for w in d.ways()["windows"]], [i for _, i in apps[:4]]
    say(on == want, f"of five windows four are on their way at once: {on}, {want}")
    d.hold()
    d.still()

    p, i = apps[0]
    d.bring(i)
    d.still()
    d.frame()
    with open(os.path.join(home, "screen.new"), "w") as f:
        # (A second of it is a tenth of one here.)
        json.dump({"lockAfter": 30}, f)
    os.rename(os.path.join(home, "screen.new"), os.path.join(home, "screen.json"))
    screen = lambda: d.ask(cmd="test_idle")["screen"]  # noqa: E731
    drawn = lambda: d.ask(cmd="frames")["frames"]["drawn"]  # noqa: E731
    assert hc.wait_for(lambda: screen()["is_off"], 8), f"the screen does not go off: {screen()}"
    n = drawn()
    d.minimize(p, i)
    on = d.on_way(i)
    time.sleep(1)
    later = d.on_way(i)
    gone = hc.wait_for(lambda: not d.on_way(i) and not d.ask(cmd="leaving")["leaving"]["windows"], 2)
    say(bool(on) and bool(later) and bool(gone) and screen()["is_off"] and drawn() == n,
        f"minimized with the screen off, its picture is let go without a frame: {on}, after a second {later}, then {d.on_way(i)}, {drawn() - n} frames")


def times(hc, renderer, d, say):
    """The time of a pass at 4K and scale 2, for a small window and one that nearly fills the screen, beside the fade's."""
    slot = [900, 1020, 48, 32]

    def cost(does):
        d.ask(cmd="frame_cost", mode="times", age=1)
        does()
        time.sleep(0.75)
        d.still()
        steps = d.ask(cmd="frame_cost")["cost"]["steps"]
        d.ask(cmd="frame_cost", mode="off")
        # Milliseconds a pass, all its steps together: in the middle, and what 99 of 100 stay under at most.
        return {"frames": max(v["n"] for v in steps.values()), **{k: round(sum(v[k + "_us"] for v in steps.values()) / 1000, 2) for k in ("mean", "p99")}}

    sizes = {"small": (420, 300), "large": (1800, 960)}
    for what, (w, h) in sizes.items():
        p, i = d.app(w, h)
        for named in (False, True):
            # With no place and no bar there is no way to go: the fade in place.
            d.slot(*([(i, *slot)] if named else []))
            d.bar(named)
            set_off = d.ways()["set_off"]
            away = cost(lambda: d.minimize(p, i))
            back = cost(lambda: d.bring(i))
            assert d.ways()["set_off"] == set_off + 2 * named, "it did not go the way that is measured"
            print(f"MEASURE window_way {renderer} {what} {'way' if named else 'fade'}: away {away}, back {back}", flush=True)
        p("drop-main")
