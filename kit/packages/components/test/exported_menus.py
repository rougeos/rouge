#!/usr/bin/env python3
"""The menus of an app's windows, on the session bus for the desktop alone (T741;
docs/proposals/app-commands-on-the-desktop.md; crates/backend-rune/src/bus/menus.rs and menu_address.rs).
The app (app/exportedMenus.tsx) under our compositor, headless, on a bus of the check's own, where
programs of the check's stand for the desktop (the one that has its name) and for others.

- `exported.address`: the compositor is told where each window's menus are, once: the unique name of one connection
  and a path of the window's own. `.none`: a window with no
  menus gives none. `.none-at-all`: an app without any is not on the bus for them.
- `.no-name`: that connection has no name.
- `.nobody`: with no desktop, nobody is told anything, and nothing runs.
- `.desktop`: the desktop reads the titles alone, or a menu's items: ticks, gray, shortcuts, lines and submenus, and an
  underscore in a title written twice.
- `.others`: anybody else is refused meanwhile, and so is one that was the desktop before.
- `.press`: an item that the desktop presses runs once, in its own window. `.press-elsewhere`: the item of another
  window, a gray one and a menu run nothing.
- `.closed-menu`: what changes in a menu that is not open is not told. `.open-menu`: in an open one it is, by a
  signal to everyone that holds two numbers and no word. `.closed-again`: and no more once it is closed.
  `.left`: nor of a window whose bar the desktop has closed, until it reads it again.
  `.opened-late`: what changed after a menu was read and before it is open is told as it opens. `.next-desktop`:
  another desktop has none open.
- `.boxed`: the app itself behind Flatpak's bus filter, with the one right that its package asks for (it may see the
  desktop's name): the desktop reads its menus, runs an item and hears of a change, in an open menu and of the
  titles. `.boxed-without`: with no right it answers nobody. UNJUDGED without `xdg-dbus-proxy`.
- `.boxed.quit-alone` (T3030): behind the same filter, a menu that holds only Quit is no title of the bar's; with an
  item more it is one, and goes again.
- `.not-whole`: a call with more in it than it takes is answered with an error, and does nothing.
- `.sandboxed`: a program behind the proxy that a sandbox has, which knows the connection and the path, gets nothing,
  not even which objects there are. UNJUDGED without `xdg-dbus-proxy`.
- `.gone`: a window that closes takes its address back before its surface goes, and its object with it.
- `.another-in-it`: what is shown next, in another window (one without menus) or in the same (one without commands), is
  not shown with the menus of what was there before. Nor is a window whose commands go while it stays.
- `.shown-again`: a window that is closed for a while comes back with an address of its own and the menus of now.
- `.loose`: what is in no `<Window>` has its menus on the bus too, and none once its commands go.
- `.hangs`: while the bus takes nothing, the app draws and answers. What changed meanwhile is told afterwards.
- `.at-rest`: the thread that answers does not wake while nobody asks.

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow, where a
missing one is a FAIL. Linux:

    python3 packages/components/test/exported_menus.py     # after building test/app/exportedMenus.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import contextlib, json, os, shutil, signal, subprocess, sys, tempfile, threading, time

from gi.repository import Gio, GLib

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import shape  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, wait_for  # noqa: E402
from kitapp import App, line_call  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "exportedMenus.mjs")
DESKTOP = "com.rougeos.Menus"
MENU = "com.canonical.dbusmenu"
BUS = "org.freedesktop.DBus"
DENIED = "org.freedesktop.DBus.Error.AccessDenied"
INVALID = "org.freedesktop.DBus.Error.InvalidArgs"
GONE = "org.freedesktop.DBus.Error.UnknownObject"
# How long something that must not come is waited for.
QUIET_S = 0.4
# The items of a menu whose changes are more than a socket holds.
MANY = 12000


def judge(name, ok, seen, app=None):
    check(f"exported.{name}", bool(ok), seen if ok or app is None else {**seen, "log": app.said()})


class Menus:
    """The app, with these windows at its start."""

    def __init__(self, work, label, env, *windows):
        self.sock = os.path.join(work, label + ".sock")
        self.a = App(bundle=BUNDLE, size=None, painter="cpu", args=("--title-bar", "hidden"),
                     env={"MENUS_SOCK": self.sock, "MENUS_START": json.dumps(windows), "WAYLAND_DEBUG": "client", **env})
        self.a.wait_first_frame(30)
        self.a.wait_sockets()

    def set(self, *windows):
        return line_call(self.sock, windows, 10)["ran"]

    def ran(self):
        return line_call(self.sock, None, 10)["ran"]

    def addresses(self):
        """Of each window in the order they were made: what the compositor was told, and whether the address was taken
        back before the surface went."""
        of, by_surface, by_object = [], {}, {}
        for kind, id_, what, args in shape.requests(self.a.err_path):
            ids = [m[1] for m in shape.OBJECT.findall(args)]
            if what == "get_xdg_surface":
                by_surface[ids[1]] = {"told": [], "is_taken_back": None}
                of.append(by_surface[ids[1]])
            elif kind == "wl_surface" and what == "destroy" and (w := by_surface.pop(id_, None)) and w["told"]:
                w["is_taken_back"] = bool(w["is_taken_back"])
            elif kind == "org_kde_kwin_appmenu_manager" and what == "create":
                by_object[ids[0]] = by_surface[ids[1]]
            elif kind == "org_kde_kwin_appmenu" and what == "set_address":
                by_object[id_]["told"].append(tuple(args.split('"')[1::2]))
            elif kind == "org_kde_kwin_appmenu" and what == "release":
                by_object.pop(id_)["is_taken_back"] = True
        return of

    def said(self):
        """The end of its log without the requests, for a check that fails."""
        with open(self.a.err_path, errors="replace") as f:
            return [line for line in f.read().splitlines() if not line.startswith("[")][-12:]

    def thread(self):
        """How often the thread that answers has gone to sleep; None where there is none."""
        for t in os.listdir(f"/proc/{self.a.p.pid}/task"):
            at = f"/proc/{self.a.p.pid}/task/{t}/"
            with open(at + "comm") as f:
                if f.read().strip() != "kit-menus":
                    continue
            with open(at + "status") as f:
                return int(next(line.split()[1] for line in f if line.startswith("voluntary_ctxt_switches")))
        return None


@contextlib.contextmanager
def session_bus(work):
    """A bus for as long as the block runs: its address, and its process."""
    address = f"unix:path={os.path.join(work, 'session.bus')}"
    bus = subprocess.Popen(["dbus-daemon", "--session", "--nofork", "--print-address=1", "--address=" + address], stdout=subprocess.PIPE, text=True)
    try:
        bus.stdout.readline()
        yield address, bus.pid
    finally:
        bus.terminate()
        bus.wait(10)


class Refused(Exception):
    """A call was answered with an error, by this name."""


class Program:
    """A connection to the bus, and the changes of menus that come to it: those that are sent to it, and to everyone."""

    def __init__(self, address):
        flags = Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION
        self.bus = Gio.DBusConnection.new_for_address_sync(address, flags, None, None)
        self.signals, self.sent_to = [], set()
        self.bus.add_filter(self.passes)
        self.bus.signal_subscribe(None, MENU, None, None, None, Gio.DBusSignalFlags.NONE,
                                  lambda _bus, _from, path, _of, member, args: self.signals.append((member, path, args.unpack())))

    def passes(self, _bus, message, is_incoming):
        if is_incoming and message.get_interface() == MENU:
            self.sent_to.add(message.get_destination())
        return message

    def call(self, to, path, interface, member, args=None):
        try:
            return self.bus.call_sync(to, path, interface, member, args, None, Gio.DBusCallFlags.NONE, 5000, None).unpack()
        except GLib.Error as e:
            raise Refused(Gio.DBusError.get_remote_error(e) or str(e)) from e

    def ask(self, member, *args):
        """Of the bus itself."""
        sig = "".join("u" if isinstance(a, int) else "s" for a in args)
        return self.call(BUS, "/org/freedesktop/DBus", BUS, member, GLib.Variant(f"({sig})", args))

    def take(self, name):
        """The name is this one's: whether it is now."""
        return self.ask("RequestName", name, 4) == (1,)

    def close(self):
        self.bus.close_sync(None)


def refusal(of):
    """The name of the error that a call is answered with; None where it is answered."""
    try:
        of()
    except Refused as e:
        return str(e)
    return None


class Of:
    """What `program` asks of the menus at an address."""

    def __init__(self, program, address):
        self.program, self.address = program, address

    def layout(self, id_, depth, names=()):
        return self.program.call(*self.address, MENU, "GetLayout", GLib.Variant("(iias)", (id_, depth, names)))[1]

    def about(self, id_):
        return self.program.call(*self.address, MENU, "AboutToShow", GLib.Variant("(i)", (id_,)))

    def event(self, id_, what):
        return self.program.call(*self.address, MENU, "Event", GLib.Variant("(isvu)", (id_, what, GLib.Variant("i", 0), 0)))

    def titles(self):
        """The bar's: each title with its number."""
        return {says["label"]: id_ for id_, says, _ in self.layout(0, 1)[2]}


def changes(program, since, path):
    """The menus of the object at `path` that `program` was told are others, from the `since`th signal on. None for
    a signal of any other kind, or with anything but two numbers in it."""
    told = [(member, body) for member, at, body in program.signals[since:] if at == path]
    return [body[1] if member == "LayoutUpdated" and [type(part) for part in body] == [int, int] else None for member, body in told]


def by_title(layout):
    return {says.get("label", says.get("type")): id_ for id_, says, _ in layout[2]}


def exported(work, env, address):
    app = Menus(work, "two", env, {"key": "a", "isBold": True, "canErase": False}, {"key": "b"}, {"key": "none", "hasMenus": False})
    try:
        wait_for(lambda: sum(bool(w["told"]) for w in app.addresses()) >= 2, 10, 0.02)
        time.sleep(QUIET_S)
        windows = app.addresses()
        told = [w["told"] for w in windows]
        shown = [t[0] for t in told if len(t) == 1]
        is_one = len(shown) == 2 and len({name for name, _ in shown}) == 1 and len(set(shown)) == 2 and shown[0][0].startswith(":")
        judge("address", is_one, {"windows": windows}, app)
        judge("none", len(windows) == 3 and told.count([]) == 1, {"told": told}, app)
        if not is_one:
            return
        name = shown[0][0]
        desk, other = Program(address), Program(address)

        owners = {n: desk.ask("GetNameOwner", n)[0] for n in desk.ask("ListNames")[0] if not n.startswith(":")}
        judge("no-name", name not in owners.values(), {"menus": name, "names": owners})

        # Nobody is the desktop yet.
        early = [refusal(lambda: Of(desk, at).layout(0, -1)) for at in shown]
        numbers = range(1, 12)
        pressed = {refusal(lambda n=n, at=at: Of(desk, at).event(n, "clicked")) for at in shown for n in numbers}
        judge("nobody", early == [DENIED] * 2 and pressed == {DENIED} and app.ran() == [], {"reads": early, "presses": sorted(map(str, pressed)), "ran": app.ran()}, app)

        is_desktop = desk.take(DESKTOP)
        of = [Of(desk, at) for at in shown]
        bars = [o.layout(0, 1) for o in of]
        # (Which address is which window's: a's Bold has a tick.)
        texts = [o.layout(o.titles()["Text"], 1) for o in of]
        ticks = [text[2][0][1].get("toggle-state") for text in texts]
        a, b = (0, 1) if ticks == [1, 0] else (1, 0)
        edit = of[a].layout(of[a].titles()["Edit"], 1)
        # (Control: nothing here says that the key with the logo is Command, as our desktop does.)
        bold = {"label": "Bold", "shortcut": [["Control", "B"]], "toggle-type": "checkmark", "toggle-state": 1}
        erase = {"label": "Erase__All", "shortcut": [["Shift", "Control", "Backspace"]], "enabled": False}
        text = texts[a][2]
        whole = of[a].layout(0, -1)
        recent = whole[2][0][2][2]
        is_read = [
            is_desktop and sorted(ticks) == [0, 1],
            [(says, items) for _, says, items in bars[a][2]] == [({"label": t, "children-display": "submenu"}, []) for t in ("Text", "Edit")],
            [says for _, says, _ in text] == [bold, {"type": "separator"}, {"label": "Recent", "children-display": "submenu"}],
            [says for _, says, _ in edit[2]] == [erase],
            [says for _, says, _ in recent[2]] == [{"label": "One"}],
            of[a].layout(edit[0], 1, ("enabled",))[2][0][1] == {"enabled": False},
            of[a].about(edit[0]) == (False,),
        ]
        judge("desktop", all(is_read), {"as wanted": is_read, "bar": bars[a], "text": text, "edit": edit, "whole": whole}, app)

        late = [refusal(lambda: Of(other, shown[a]).layout(0, 1)), refusal(lambda: Of(other, shown[a]).about(edit[0])),
                refusal(lambda: Of(other, shown[a]).event(text[0][0], "clicked"))]

        # A press.
        one = [by_title(o.layout(0, -1)[2][0][2][2])["One"] for o in of]
        of[b].event(one[b], "clicked")
        wait_for(app.ran, 5, 0.02)
        time.sleep(QUIET_S)
        judge("press", app.ran() == ["b one"], {"ran": app.ran(), "numbers": one}, app)
        elsewhere = refusal(lambda: of[a].event(one[b], "clicked"))
        for id_ in (edit[2][0][0], edit[0], text[1][0]):
            of[a].event(id_, "clicked")
        time.sleep(QUIET_S)
        judge("press-elsewhere", elsewhere == INVALID and app.ran() == ["b one"], {"of another window": elsewhere, "ran": app.ran()}, app)

        # What changes.
        rest = {"key": "none", "hasMenus": False}
        since = len(desk.signals)
        app.set({"key": "a", "isBold": False, "canErase": False}, {"key": "b"}, rest)
        time.sleep(QUIET_S)
        now = of[a].layout(texts[a][0], 1)[2][0][1]["toggle-state"]
        judge("closed-menu", desk.signals[since:] == [] and now == 0, {"told": desk.signals[since:], "tick": now}, app)
        of[a].event(texts[a][0], "opened")
        since, theirs = len(desk.signals), len(other.signals)
        app.set({"key": "a", "isBold": True, "canErase": True}, {"key": "b", "isBold": True}, rest)
        wait_for(lambda: desk.signals[since:], 5, 0.02)
        time.sleep(QUIET_S)
        is_told = changes(desk, since, shown[a][1]) == [texts[a][0]] and changes(other, theirs, shown[a][1]) == [texts[a][0]] and desk.sent_to == {None}
        ticks = of[a].layout(texts[a][0], 1)[2][0][1]["toggle-state"]
        judge("open-menu", is_told and ticks == 1, {"told": desk.signals[since:], "sent to": sorted(map(str, desk.sent_to)), "tick": ticks, "others": other.signals[theirs:]}, app)
        of[a].event(texts[a][0], "closed")
        since = len(desk.signals)
        app.set({"key": "a", "canErase": True}, {"key": "b"}, rest)
        time.sleep(QUIET_S)
        judge("closed-again", desk.signals[since:] == [], {"told": desk.signals[since:]}, app)
        # (Read anew, as the desktop does: one that was closed counts as not read.)
        of[a].layout(texts[a][0], 1)
        app.set({"key": "a", "canErase": True, "isBold": True}, {"key": "b"}, rest)
        time.sleep(QUIET_S)
        before = of[a].about(texts[a][0])
        of[a].event(texts[a][0], "opened")
        wait_for(lambda: desk.signals[since:], 5, 0.02)
        time.sleep(QUIET_S)
        seen = {"new before": before, "told": changes(desk, since, shown[a][1]), "new after": of[a].about(texts[a][0])}
        judge("opened-late", seen == {"new before": (True,), "told": [texts[a][0]], "new after": (False,)}, seen, app)
        of[a].event(texts[a][0], "closed")

        # More than a call takes.
        more = GLib.Variant("i", 0)
        calls = [("GetLayout", GLib.Variant("(iiasi)", (0, 1, [], 0))), ("AboutToShow", GLib.Variant("(ii)", (0, 0))),
                 ("Event", GLib.Variant("(isvui)", (one[a], "clicked", more, 0, 0)))]
        said = [refusal(lambda c=c: desk.call(*shown[a], MENU, *c)) for c in calls]
        time.sleep(QUIET_S)
        judge("not-whole", said == [INVALID] * 3 and app.ran() == ["b one"], {"said": said, "ran": app.ran()}, app)
        sandboxed(work, address, shown[a], other, app)

        # Another desktop.
        of[a].event(texts[a][0], "opened")
        desk.ask("ReleaseName", DESKTOP)
        after = refusal(lambda: of[a].layout(0, 1))
        judge("others", late == [DENIED] * 3 and after == DENIED, {"others": late, "one that was the desktop": after}, app)
        is_next = other.take(DESKTOP)
        since, theirs = len(desk.signals), len(other.signals)
        app.set({"key": "a", "isBold": True}, {"key": "b"}, rest)
        time.sleep(QUIET_S)
        seen = {"is desktop": is_next, "old": desk.signals[since:], "new": other.signals[theirs:], "reads": refusal(lambda: Of(other, shown[a]).layout(0, 1))}
        judge("next-desktop", seen == {"is desktop": True, "old": [], "new": [], "reads": None}, seen, app)

        # The bar is closed as the desktop goes to another window: of this one nothing more is said.
        of_next = Of(other, shown[a])
        of_next.titles()
        of_next.event(0, "closed")
        since = len(other.signals)
        app.set({"key": "a", "hasCommands": False}, {"key": "b"}, rest)
        time.sleep(QUIET_S)
        left = other.signals[since:]
        # (Read again, it is told of again.)
        of_next.titles()
        since = len(other.signals)
        app.set({"key": "a", "isBold": True}, {"key": "b"}, rest)
        wait_for(lambda: other.signals[since:], 5, 0.02)
        judge("left", left == [] and 0 in changes(other, since, shown[a][1]), {"told after it was left": left, "told after it was read again": other.signals[since:]}, app)

        before = app.thread()
        time.sleep(2)
        judge("at-rest", before is not None and app.thread() == before, {"sleeps before": before, "after 2 s": app.thread()}, app)

        # A window goes.
        app.set({"key": "a", "isBold": True}, rest)
        gone = wait_for(lambda: refusal(lambda: Of(other, shown[b]).layout(0, 1)), 5, 0.02)
        wait_for(lambda: [w for w in app.addresses() if w["is_taken_back"] is not None], 5, 0.02)
        backs = [w["is_taken_back"] for w in app.addresses() if w["told"] == [shown[b]]]
        judge("gone", gone == GONE and backs == [True] and refusal(lambda: Of(other, shown[a]).layout(0, 1)) is None,
              {"its object": gone, "taken back": backs, "the other's": refusal(lambda: Of(other, shown[a]).layout(0, 1))}, app)
        desk.close()
        other.close()
    finally:
        app.a.stop()


def sandboxed(work, address, at, direct, app):
    """A program that may talk to other makers' programs, through the proxy that Flatpak gives it."""
    if not (binary := shutil.which("xdg-dbus-proxy")):
        print("UNJUDGED exported.sandboxed: SKIPPED, no xdg-dbus-proxy", flush=True)
        return
    path = os.path.join(work, "proxy.bus")
    proxy = subprocess.Popen([binary, address, path, "--filter", "--talk=org.example.*"])
    try:
        wait_for(lambda: os.path.exists(path), 5, 0.02)
        inside = Program("unix:path=" + path)
        introspect = lambda who: who.call(*at, "org.freedesktop.DBus.Introspectable", "Introspect")
        ran = app.ran()
        got = [refusal(lambda: introspect(inside)), refusal(lambda: Of(inside, at).layout(0, -1)), refusal(lambda: Of(inside, at).event(1, "clicked")),
               refusal(lambda: inside.take(DESKTOP) or "not the desktop")]
        seen = {"inside": got, "its bus": refusal(lambda: inside.ask("GetId")), "outside": MENU in introspect(direct)[0], "ran": app.ran()}
        judge("sandboxed", None not in got and seen["its bus"] is None and seen["outside"] and seen["ran"] == ran, seen, app)
        inside.close()
    finally:
        proxy.terminate()
        proxy.wait(10)


def boxed(work, env, address):
    """The app behind the proxy that Flatpak gives it, whose rule its package says (node/package.mjs)."""
    if not (binary := shutil.which("xdg-dbus-proxy")):
        print("UNJUDGED exported.boxed: SKIPPED, no xdg-dbus-proxy", flush=True)
        return
    for label, rules in (("boxed", [f"--see={DESKTOP}"]), ("boxed-without", [])):
        path = os.path.join(work, label + ".bus")
        proxy = subprocess.Popen([binary, address, path, "--filter", *rules])
        app = None
        try:
            wait_for(lambda: os.path.exists(path), 5, 0.02)
            app = Menus(work, label, dict(env, DBUS_SESSION_BUS_ADDRESS="unix:path=" + path), {"key": "a", "canErase": True})
            told = wait_for(lambda: [t for w in app.addresses() for t in w["told"]], 10, 0.02)
            desk = Program(address)
            desk.take(DESKTOP)
            time.sleep(QUIET_S)
            if not told:
                judge(label, False, {"told": told}, app)
            elif not rules:
                got = refusal(lambda: Of(desk, told[0]).layout(0, 1))
                judge(label, got == DENIED, {"the desktop": got}, app)
            else:
                of = Of(desk, told[0])
                titles = of.titles()
                of.event(titles["Text"], "opened")
                tick = lambda: of.layout(titles["Text"], 1)[2][0][1]["toggle-state"]
                before = tick()
                of.event(by_title(of.layout(0, -1)[2][0][2][2])["One"], "clicked")
                ran = wait_for(app.ran, 5, 0.02)
                since = len(desk.signals)
                app.set({"key": "a", "canErase": True, "isBold": True})
                wait_for(lambda: desk.signals[since:], 5, 0.02)
                in_menu, ticked = changes(desk, since, told[0][1]), tick()
                since = len(desk.signals)
                app.set({"key": "a", "hasCommands": False})
                wait_for(lambda: 0 in changes(desk, since, told[0][1]), 5, 0.02)
                of_titles, left = changes(desk, since, told[0][1]), list(of.titles())
                seen = {"titles": list(titles), "ticks": [before, ticked], "ran": ran, "told of the menu": in_menu, "told of the titles": of_titles, "titles after": left}
                judge(label, list(titles) == ["Text", "Edit"] and [before, ticked] == [0, 1] and ran == ["a one"]
                      and titles["Text"] in in_menu and 0 in of_titles and left != list(titles), seen, app)
                quit_menus(app, of)
            desk.close()
        finally:
            if app:
                app.a.stop()
            proxy.terminate()
            proxy.wait(10)


def quit_menus(app, of):
    """A menu that holds only Quit, and the same with an item more, as the desktop reads them from a sandbox (T3030)."""
    seen = {}
    for step, menu in (("alone", "alone"), ("with one more", "more"), ("alone again", "alone")):
        app.set({"key": "a", "quitMenu": menu})
        want = ["Writer", "Text", "Edit"] if menu == "more" else ["Text", "Edit"]
        wait_for(lambda: list(of.titles()) == want, 5, 0.02)
        time.sleep(QUIET_S)
        seen[step] = list(of.titles())
    judge("boxed.quit-alone", list(seen.values()) == [["Text", "Edit"], ["Writer", "Text", "Edit"], ["Text", "Edit"]], seen, app)


def another_in_it(work, env, address):
    app = Menus(work, "another", env, {"key": "a"})
    try:
        told = wait_for(lambda: [w["told"][0] for w in app.addresses() if w["told"]], 10, 0.02)
        desk = Program(address)
        desk.take(DESKTOP)
        titles = lambda at: list(Of(desk, at).titles())
        before = titles(told[0]) if told else None
        after = {}
        for of in ({"key": "b", "id": "a", "hasCommands": False}, {"key": "c", "hasMenus": False}, {"key": "a", "hasCommands": False}):
            app.set({"key": "a"})
            time.sleep(QUIET_S)
            since = len(app.addresses())
            app.set(of)
            time.sleep(QUIET_S)
            there = after[of["key"]] = []
            for at in {t for w in app.addresses() for t in w["told"]}:
                try:
                    there += titles(at)
                except Refused as e:
                    there += [] if str(e) == GONE else [str(e)]
            after["windows made for " + of["key"]] = len(app.addresses()) - since
        want = {"b": [], "windows made for b": 0, "c": [], "windows made for c": 1, "a": [], "windows made for a": 0}
        judge("another-in-it", before == ["Text", "Edit"] and after == want, {"before": before, "after": after}, app)
        desk.close()
    finally:
        app.a.stop()


def shown_again(work, env, address):
    app = Menus(work, "again", env, {"key": "a"}, {"key": "b"})
    try:
        told = lambda: [t for w in app.addresses() for t in w["told"]]
        wait_for(lambda: len(told()) >= 2, 10, 0.02)
        desk = Program(address)
        desk.take(DESKTOP)
        seen = {}
        for key, other in (("a", "b"), ("b", "a")):
            ticks = seen[key] = []
            # The same menus, and then others since it was closed.
            for is_bold in (False, True):
                before = told()
                app.set({"key": key, "isShown": False}, {"key": other})
                time.sleep(QUIET_S)
                if is_bold:
                    app.set({"key": key, "isShown": False, "isBold": True}, {"key": other})
                    time.sleep(QUIET_S)
                app.set({"key": key, "isBold": is_bold}, {"key": other})
                for at in wait_for(lambda: [t for t in told() if t not in before], 5, 0.02) or []:
                    of = Of(desk, at)
                    ticks.append(of.layout(of.titles()["Text"], 1)[2][0][1]["toggle-state"])
            app.set({"key": key}, {"key": other})
        judge("shown-again", seen == {"a": [0, 1], "b": [0, 1]}, seen, app)
        desk.close()
    finally:
        app.a.stop()


def loose(work, env, address):
    app = Menus(work, "loose", env, {"key": "a", "isLoose": True})
    try:
        told = wait_for(lambda: [t for w in app.addresses() for t in w["told"]], 10, 0.02)
        desk = Program(address)
        desk.take(DESKTOP)
        titles = lambda: list(Of(desk, told[0]).titles()) if told else None
        before = titles()
        app.set({"key": "a", "isLoose": True, "hasCommands": False})
        time.sleep(QUIET_S)
        seen = [before, titles()]
        judge("loose", seen == [["Text", "Edit"], []], {"told": told, "before and after": seen}, app)
        desk.close()
    finally:
        app.a.stop()


def hangs(work, env, address, pid):
    of_many = lambda can_erase: {"key": "a", "count": MANY, "canErase": can_erase}
    app = Menus(work, "hangs", env, of_many(True))
    try:
        told = wait_for(lambda: [t for w in app.addresses() for t in w["told"]], 10, 0.02)
        desk = Program(address)
        desk.take(DESKTOP)
        shown_at = told[0]
        of = Of(desk, shown_at)
        many = of.titles()["Many"]
        count = len(of.layout(many, 1)[2])
        of.event(many, "opened")
        os.kill(pid, signal.SIGSTOP)
        try:
            app.set(of_many(False))
            time.sleep(QUIET_S)
            app.set(of_many(True))
            time.sleep(0.1)
            start = time.monotonic()
            app.a.tree()
            took = time.monotonic() - start
        finally:
            os.kill(pid, signal.SIGCONT)
        wait_for(lambda: len(desk.signals) >= 2, 10, 0.02)
        time.sleep(QUIET_S)
        told = changes(desk, 0, shown_at[1])
        judge("hangs", count == MANY and took < 1 and told == [many, many], {"items": count, "answered after": round(took, 2), "told": desk.signals}, app)
        desk.close()
    finally:
        app.a.stop()


def without(work, env):
    app = Menus(work, "without", env, {"key": "none", "hasMenus": False})
    try:
        time.sleep(QUIET_S)
        told = [w["told"] for w in app.addresses()]
        judge("none-at-all", told == [[]] and app.thread() is None, {"told": told, "thread": app.thread()}, app)
    finally:
        app.a.stop()


def main():
    os.chdir(KIT)
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("exported", False, {"error": "no compositor, and this run must have one"})
        else:
            print("UNJUDGED exported: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    # What comes from the bus is heard on a thread of its own.
    threading.Thread(target=GLib.MainLoop().run, daemon=True).start()
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="em-", dir=os.path.join(KIT, "build")) as work, session_bus(work) as (address, pid):
        comp, log, log_path, rt, _ = shape.start(1, work, "exported")
        try:
            env = {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": "exported", "DBUS_SESSION_BUS_ADDRESS": address}
            exported(work, env, address)
            boxed(work, env, address)
            another_in_it(work, env, address)
            shown_again(work, env, address)
            loose(work, env, address)
            without(work, env)
            hangs(work, env, address, pid)
        finally:
            shape.stop(comp, log, log_path, "exported.log")
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
