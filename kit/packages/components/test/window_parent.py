"""A window that belongs to another program's window (T1070): `<Window parent isModal>`, for a dialog
that another app asked for. Under our compositor, headless, which says of each window what it is a
dialog of and what holds it (its control socket).

The asking app is a small Wayland client in this file: windows of one color, each with a handle that it
gives out (xdg-foreign). The dialog is the only window of an app that runs without one
(test/app/windowParent.tsx). Its requests, in the order it sent them, are read from its own trace of the
display's protocol. The example (test/app/fileDialog.tsx) is a dialog as a file app writes it, used with
real keys.

`beside-its-own`: an app with an ordinary window and two dialogs over two apps' windows. Each has a parent,
a mark and an end of its own.

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow,
where a missing one is a FAIL. Linux:

    python3 packages/components/test/window_parent.py     # after building test/app/windowParent.tsx and fileDialog.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import contextlib, json, os, shutil, socket, struct, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from content_size import LateProxy, Session, said  # noqa: E402
from kitapp import App  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from shape import OBJECT, REQUEST  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "windowParent.mjs")
EXAMPLE = os.path.join(HERE, "app", "dist", "fileDialog.mjs")
EXAMPLE_SIZE = (860, 560)
# The one app that is asked for dialogs, by its id (crates/backend-rune/src/bus/dialogs.rs).
FILES, ASKER = "com.rougeos.Files", "com.rougeos.test.Asker"
KIT_SECTION = {"id": "com.rougeos.test.WindowParent", "runsWithoutWindow": True, "opens": ["inode/directory"], "size": [420, 260], "titleBar": "hidden"}
# Of the framework (crates/backend-rune/src/busy.rs) and of the fixture.
LETS_GO_S, STUCK_S, LATER_S = 3.0, 6.0, 1.0
ALONE = "a window is shown on its own"
BOTH = [("one", True), ("two", True)]  # as `pairs` says it: a dialog over each, holding it
NOBODY = "wayland:" + "Z" * 32
DOWN, SPACE, RETURN, ESCAPE = 108, 57, 28, 1  # as the kernel numbers the keys
ASKED_FIRST = ["set_parent_of", "set_modal"]  # what a modal dialog asks for before its first picture


class Asker:
    """An app that asks: a client of the display with as many windows as it is told to make."""

    def __init__(self, session):
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock.connect(os.path.join(session.rt, session.name))
        self.lock = threading.Lock()
        self.turn = threading.Lock()  # one message is heard, or one window closed, at a time
        self.last_id, self.globals, self.kinds, self.handles, self.error = 1, {}, {}, {}, None
        self.registry = self.new("registry")
        self.send(1, 1, struct.pack("=I", self.registry))
        threading.Thread(target=self.read, daemon=True).start()
        wanted = {"wl_compositor": 4, "wl_shm": 1, "xdg_wm_base": 1, "zxdg_exporter_v2": 1}
        if not wait_for(lambda: all(w in self.globals for w in wanted), 5, 0.02):
            raise RuntimeError(f"the compositor offers no {sorted(set(wanted) - set(self.globals))}")
        self.bound = {name: self.bind(name, version) for name, version in wanted.items()}

    def new(self, kind):
        self.last_id += 1
        self.kinds[self.last_id] = kind
        return self.last_id

    def send(self, id, op, args=b"", fd=None):
        whole = struct.pack("=II", id, (len(args) + 8) << 16 | op) + args
        with self.lock:
            if fd is None:
                self.sock.sendall(whole)
            else:
                socket.send_fds(self.sock, [whole], [fd])

    @staticmethod
    def text(s):
        raw = s.encode() + b"\0"
        return struct.pack("=I", len(raw)) + raw + b"\0" * (-len(raw) % 4)

    def bind(self, name, version):
        id = self.new(name)
        self.send(self.registry, 0, struct.pack("=I", self.globals[name]) + self.text(name) + struct.pack("=II", version, id))
        return id

    def read(self):
        data = b""
        while True:
            try:
                more = self.sock.recv(1 << 16)
            except OSError:
                return
            if not more:
                return
            data += more
            while len(data) >= 8:
                id, word = struct.unpack_from("=II", data)
                size = word >> 16
                if len(data) < size:
                    break
                with self.turn:
                    self.heard(id, word & 0xFFFF, data[8:size])
                data = data[size:]

    def heard(self, id, op, args):
        kind = self.kinds.get(id)
        if (id, op) == (1, 0):
            self.error = args[12:].rstrip(b"\0").decode(errors="replace")
        elif (kind, op) == ("registry", 0):
            name, length = struct.unpack_from("=II", args)
            self.globals[args[8:8 + length - 1].decode()] = name
        elif (kind, op) == ("xdg_wm_base", 0):
            self.send(id, 3, args[:4])  # pong
        elif (kind, op) == ("xdg_surface", 0):
            self.send(id, 4, args[:4])  # ack_configure
            self.kinds[id] = "configured"
        elif (kind, op) == ("configured", 0):
            self.send(id, 4, args[:4])
        elif (kind, op) == ("exported", 0):
            length = struct.unpack_from("=I", args)[0]
            self.handles[id] = "wayland:" + args[4:4 + length - 1].decode()

    def window(self, title, size=(600, 400)):
        """A window on the screen, and its handle."""
        w, h = size
        surface, xdg, toplevel = self.new("surface"), self.new("xdg_surface"), self.new("toplevel")
        self.send(self.bound["wl_compositor"], 0, struct.pack("=I", surface))
        self.send(self.bound["xdg_wm_base"], 2, struct.pack("=II", xdg, surface))
        self.send(xdg, 1, struct.pack("=I", toplevel))
        self.send(toplevel, 2, self.text(title))
        self.send(toplevel, 3, self.text(ASKER))
        self.send(surface, 6)
        if not wait_for(lambda: self.kinds[xdg] == "configured", 5, 0.02):
            raise RuntimeError(f"the asking window is not configured: {self.error}")
        fd = os.memfd_create("asker")
        try:
            os.write(fd, b"\x40\x80\x40\xff" * (w * h))
            pool, buffer = self.new("pool"), self.new("buffer")
            self.send(self.bound["wl_shm"], 0, struct.pack("=I", pool) + struct.pack("=i", w * h * 4), fd)
        finally:
            os.close(fd)
        self.send(pool, 0, struct.pack("=IiiiiI", buffer, 0, w, h, w * 4, 1))
        self.send(surface, 1, struct.pack("=Iii", buffer, 0, 0))
        self.send(surface, 2, struct.pack("=iiii", 0, 0, w, h))
        self.send(surface, 6)
        exported = self.new("exported")
        self.send(self.bound["zxdg_exporter_v2"], 1, struct.pack("=II", exported, surface))
        handle = wait_for(lambda: self.handles.get(exported), 5, 0.02)
        if not handle:
            raise RuntimeError(f"the asking window has no handle: {self.error}")
        return {"title": title, "handle": handle, "objects": (toplevel, xdg, surface)}

    def close_window(self, window):
        """A size that was on its way to it is not answered: a client that answers for a window that is gone
        is ended, and all its windows go."""
        with self.turn:
            for id in window["objects"]:
                self.kinds[id] = "gone"
                self.send(id, 0)

    def close(self):
        # The thread that reads holds the socket open until it is told.
        with contextlib.suppress(OSError):
            self.sock.shutdown(socket.SHUT_RDWR)
        self.sock.close()


class WithoutImporter(LateProxy):
    """The compositor's socket as on a desktop where no app can use a handle: the registry does not name
    that part of the protocol."""

    def __init__(self, path, target):
        super().__init__(path, target, "nobody", 0)
        self.hidden = 0

    def passing(self, data, n, from_client):
        if from_client:
            return super().passing(data, n, True)
        on = []
        for id, op, args, whole in self.messages(data, n, False):
            if (id, op) == (1, 1):
                self.objects.pop((n, struct.unpack_from("=I", args)[0]), None)
            if self.objects.get((n, id)) == "wl_registry" and op == 0 and b"zxdg_importer_v2\0" in args:
                self.hidden += 1
            else:
                on.append(whole)
        return b"".join(on)


def windows(session):
    return [w for w in ask(session.ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]


def by_title(session, title):
    return next((w for w in windows(session) if w["title"] == title), None)


def dialogs(session):
    return [w for w in windows(session) if w["app_id"] != ASKER]


def stand(session, over):
    """What the compositor says of the dialog and of the window that asked: the dialog is over it, it is
    held by the dialog, both or neither."""
    dialog, asker = next(iter(dialogs(session)), None), by_title(session, over)
    return {"shown": dialog is not None, "over": bool(dialog and asker and dialog["dialog"]["parent"] == asker["id"]),
            "held": bool(dialog and asker and asker["dialog"]["held_by"] == dialog["id"])}


def pairs(session):
    """Every dialog that is over a window of the asking app: that window's title, and whether the dialog holds
    it."""
    seen = {w["id"]: w for w in windows(session)}
    over = [(w, seen.get(w["dialog"]["parent"])) for w in seen.values() if w["app_id"] != ASKER]
    return sorted((parent["title"], parent["dialog"]["held_by"] == w["id"]) for w, parent in over if parent)


def becomes(session, over, want, timeout=5.0):
    """Waits until it stands so; what it was at the end."""
    want = dict(zip(("shown", "over", "held"), want))
    wait_for(lambda: stand(session, over) == want, timeout, 0.05)
    seen = stand(session, over)
    return seen == want, seen


def gone(session, ids):
    """Waits until none of these windows is there. One on its way out may stand already as the one after it
    is to stand: what is asked of the next is asked once the last is gone."""
    return bool(wait_for(lambda: not ids & {w["id"] for w in windows(session)}, 5, 0.02))


def before_first_frame(log):
    """What the app asked for each of its windows before that had a picture, of the two that count: a list a
    window, in the order they were made. None for one that has had no picture."""
    made, surface_of, window_of, dialog_of = [], {}, {}, {}
    for line in open(log, errors="replace"):
        m = REQUEST.search(line)
        if not m:
            continue
        kind, id_, what, args = m.groups()
        named = dict(OBJECT.findall(args))
        if (kind, what) == ("xdg_wm_base", "get_xdg_surface"):
            surface_of[named["xdg_surface"]] = named["wl_surface"]
        elif (kind, what) == ("xdg_surface", "get_toplevel"):
            window = {"asked": [], "has_picture": False}
            made.append(window)
            window_of[surface_of[id_]] = window_of[named["xdg_toplevel"]] = window
        elif (kind, what) == ("xdg_wm_dialog_v1", "get_xdg_dialog"):
            dialog_of[named["xdg_dialog_v1"]] = window_of.get(named["xdg_toplevel"])
        elif kind == "wl_surface" and what == "attach" and id_ in window_of and not args.lstrip().startswith(("nil", "null", "None")):
            window_of[id_]["has_picture"] = True
        else:
            window = {("zxdg_imported_v2", "set_parent_of"): window_of.get(named.get("wl_surface")), ("xdg_dialog_v1", "set_modal"): dialog_of.get(id_)}.get((kind, what))
            if window and not window["has_picture"]:
                window["asked"].append(what)
    return [w["asked"] if w["has_picture"] else None for w in made]


def off_first(log):
    """For each window that closed with a parent, in order: whether it was off the screen before the parent was
    taken from it. A compositor lets it leave as a dialog only then."""
    surface_of, child_of, given, on_screen, left, ends = {}, {}, {}, {}, {}, []
    for line in open(log, errors="replace"):
        m = REQUEST.search(line)
        if not m:
            continue
        kind, id_, what, args = m.groups()
        named = dict(OBJECT.findall(args))
        if (kind, what) == ("xdg_wm_base", "get_xdg_surface"):
            surface_of[named["xdg_surface"]] = named["wl_surface"]
        elif (kind, what) == ("xdg_surface", "get_toplevel"):
            surface_of[named["xdg_toplevel"]] = surface_of[id_]
        elif (kind, what) == ("zxdg_imported_v2", "set_parent_of"):
            child_of[id_] = named["wl_surface"]
            left.pop(named["wl_surface"], None)
        elif (kind, what) == ("zxdg_imported_v2", "destroy") and id_ in child_of:
            child = child_of.pop(id_)
            left[child] = not on_screen.get(child)
        elif (kind, what) == ("wl_surface", "attach"):
            given[id_] = not args.lstrip().startswith(("nil", "null", "None"))
        elif (kind, what) == ("wl_surface", "commit") and id_ in given:
            on_screen[id_] = given.pop(id_)
        elif (kind, what) == ("xdg_toplevel", "destroy") and surface_of.get(id_) in left:
            ends.append(left.pop(surface_of[id_]))
    return ends


@contextlib.contextmanager
def dialog(work, session, painter="cpu", n=0, bundle=BUNDLE, args=(), **env):
    others = {w["id"] for w in windows(session)}
    a = App(bundle=bundle, size=None, n=n, painter=painter, cwd=work, args=args,
            env={"KIT_NEW_INSTANCE": "test", "WAYLAND_DEBUG": "client", **session.env, **env})
    try:
        a.wait_sockets(30)
        yield a
    finally:
        left = {w["id"] for w in dialogs(session)} - others
        a.stop()
        gone(session, left)


def press(a, id):
    """A press of a control, once the window has drawn all it was told: on a slow GPU painter the frames that
    show it are still on their way when the compositor has it."""
    a.inspect.idle()
    a.action(id)


def press_for_next(a, session, id):
    """A press that closes the dialog for another one, which opens a moment later: until the first is gone."""
    last = {w["id"] for w in dialogs(session)}
    press(a, id)
    return gone(session, last)


def lines(a):
    return [l for l in said(a) if ALONE in l]


def over_a_window(work, session, asker, painter):
    """One dialog, from its first frame to its end."""
    name = f"window-parent.{{}}.{painter}"
    one, two = asker.window("one"), asker.window("two")
    with dialog(work, session, painter, PARENT=one["handle"], PARENT_MODAL="1", PARENT_NEXT=two["handle"]) as a:
        ok, seen = becomes(session, "one", (True, True, True), 30)
        first = before_first_frame(a.err_path)
        check(name.format("first-frame"), ok and first == [ASKED_FIRST], {**seen, "asked_before_the_first_frame": first, **({} if ok else {"stderr": said(a)})})
        press(a, "wp-modal")
        free = becomes(session, "one", (True, True, False))
        press(a, "wp-modal")
        held = becomes(session, "one", (True, True, True))
        check(name.format("modal-changes"), free[0] and held[0], {"not_modal": free[1], "modal": held[1]})
        # The app does not come to the end of this press for a while; its drawing side goes on answering.
        press(a, "wp-stuck")
        at = time.monotonic()
        let_go = wait_for(lambda: not stand(session, "one")["held"], STUCK_S - 0.5, 0.05) and time.monotonic() - at
        there = stand(session, "one")
        back = wait_for(lambda: stand(session, "one")["held"], STUCK_S + 3, 0.05) and time.monotonic() - at
        check(name.format("stuck"), bool(let_go) and LETS_GO_S - 0.3 <= let_go <= LETS_GO_S + 1 and there["over"] and bool(back) and back >= STUCK_S - 0.3,
              {"let_go_after_s": let_go and round(let_go, 2), "then": there, "held_again_after_s": back and round(back, 2)})
        press(a, "wp-another")
        moved, was = becomes(session, "two", (True, True, True)), stand(session, "one")
        check(name.format("another-parent"), moved[0] and not was["over"] and not was["held"], {"the_next": moved[1], "the_first": was})
        # Closed by its app, which goes on running; the next window belongs to nobody, and the one after to
        # the first window again.
        first_gone = press_for_next(a, session, "wp-alone")
        alone = becomes(session, "two", (True, False, False))
        free = stand(session, "one")
        second_gone = press_for_next(a, session, "wp-again")
        again = becomes(session, "one", (True, True, True))
        press(a, "wp-close")
        closed = becomes(session, "one", (False, False, False))
        time.sleep(0.3)
        check(name.format("next-window"), first_gone and alone[0] and not free["over"] and second_gone and again[0] and closed[0] and a.p.poll() is None and not lines(a),
              {"each_was_gone_first": first_gone and second_gone, "none": alone[1], "again": again[1], "closed": closed[1], "running": a.p.poll() is None, "log": lines(a)})
        # The first, over the second window by then, and the last. The one between had no parent.
        ends = off_first(a.err_path)
        check(name.format("leaves-as-a-dialog"), ends == [True, True], {"off_the_screen_before_its_parent_goes": ends})
    asker.close_window(one)
    asker.close_window(two)


def ends(work, session, asker):
    """How a dialog lets go when an app is no longer there: its own, or the one that asked."""
    one = asker.window("one")
    with dialog(work, session, PARENT=one["handle"], PARENT_MODAL="1") as a:
        held = becomes(session, "one", (True, True, True), 30)
        a.p.kill()
        gone = becomes(session, "one", (False, False, False))
        check("window-parent.app-killed", held[0] and gone[0], {"before": held[1], "after": gone[1]})
    with dialog(work, session, PARENT=one["handle"], PARENT_MODAL="1", PARENT_NEXT=NOBODY) as a:
        held = becomes(session, "one", (True, True, True), 30)
        press(a, "wp-another")
        left = becomes(session, "one", (True, False, False))
        said_it = wait_for(lambda: lines(a), 3)
        check("window-parent.another-that-is-gone", held[0] and left[0] and len(said_it or []) == 1, {"before": held[1], "after": left[1], "log": said_it})
    with dialog(work, session, PARENT=one["handle"], PARENT_MODAL="1") as a:
        held = becomes(session, "one", (True, True, True), 30)
        asker.close_window(one)
        wait_for(lambda: by_title(session, "one") is None, 5)
        left = next((w["dialog"] for w in dialogs(session)), None)
        a.inspect.call("drawn", ids=["wp-page"])
        check("window-parent.asker-closes", held[0] and left is not None and left["parent"] is None and a.p.poll() is None, {"before": held[1], "after": left})


def on_its_own(work, session, asker):
    """No window to belong to: an ordinary window, a line in the log, and never the handle in it."""
    one = asker.window("one")
    proxy = WithoutImporter(os.path.join(session.rt, "without-importer"), os.path.join(session.rt, session.name))
    cases = {
        "gone": (NOBODY, {}, "gone, or was refused"),
        "x11": ("x11:1a2b3c4", {}, "X11 program's"),
        "unreadable": ("elsewhere:Secret7", {}, "cannot be read"),
        "no-protocol": (one["handle"], {"WAYLAND_DISPLAY": "without-importer"}, "has no way to"),
        "none": (None, {}, None),
    }
    try:
        for case, (handle, env, why) in cases.items():
            with dialog(work, session, PARENT=handle, PARENT_MODAL="1", **env) as a:
                ok, seen = becomes(session, "one", (True, False, False), 30)
                log = wait_for(lambda: lines(a), 3 if why else 0.5) or []
                secret = handle.split(":")[1] if handle else None
                # The trace of the display's protocol has it, as the display is told it; ours has not.
                told = [l for l in said(a) if secret and secret in l]
                right = len(log) == 1 and why in log[0] if why else not log
                check(f"window-parent.on-its-own.{case}", ok and right and not told, {**seen, "log": log, "handle_told": bool(told), **({"kept_from_the_app": proxy.hidden} if env else {})})
                if case == "gone":
                    was_gone = press_for_next(a, session, "wp-again")
                    ok, seen = becomes(session, "one", (True, False, False))
                    log = wait_for(lambda: len(lines(a)) == 2 and lines(a), 3)
                    check("window-parent.on-its-own.gone.again", was_gone and ok and bool(log) and why in log[1], {**seen, "log": log or lines(a)})
    finally:
        proxy.close()
    asker.close_window(one)


def two_at_once(work, session, asker):
    """Two apps' dialogs over two windows: neither changes the other's."""
    one, two = asker.window("one"), asker.window("two")
    with dialog(work, session, n=0, PARENT=one["handle"], PARENT_MODAL="1") as a, dialog(work, session, n=1, PARENT=two["handle"], PARENT_MODAL="1"):
        both = wait_for(lambda: pairs(session) == BOTH, 30)
        before = pairs(session)
        press(a, "wp-close")
        left = wait_for(lambda: len(dialogs(session)) == 1 and pairs(session) == [("two", True)], 5)
        free = by_title(session, "one")["dialog"]["held_by"] is None
        check("window-parent.two-at-once", bool(both) and bool(left) and free, {"both": before, "after_one_closed": pairs(session), "the_first_is_free": free})
    asker.close_window(one)
    asker.close_window(two)


def beside_its_own(work, session, asker):
    """An app's ordinary window, and two dialogs of the same app over two other apps' windows."""
    one, two = asker.window("one"), asker.window("two")

    def ordinary():
        w = by_title(session, "Ordinary")
        return w and {k: w[k] for k in ("x", "y", "width", "height", "dialog")}

    def becomes_pairs(want, timeout=5.0):
        came = wait_for(lambda: pairs(session) == want, timeout, 0.05)
        return bool(came), pairs(session)

    with dialog(work, session, PARENT=one["handle"], PARENT_NEXT=two["handle"], PARENT_BESIDE="1", KIT_NEW_INSTANCE=None) as a:
        def own(id):
            """A press in the ordinary window, whichever was used last."""
            a.inspect.idle(5, surface="ordinary")
            a.inspect.act(id, surface="ordinary")

        alone = wait_for(ordinary, 30)
        own("wp-ask")
        both = becomes_pairs(BOTH, 10)
        own("wp-count")
        counted = wait_for(lambda: "pressed 1" in json.dumps(a.inspect.call("tree", surface="ordinary")), 5)
        after, first = ordinary(), before_first_frame(a.err_path)
        belongs_to_none = bool(after) and after["dialog"]["held_by"] is None and after["dialog"]["parent"] is None
        check("window-parent.beside-its-own", bool(alone) and both[0] and bool(counted) and after == alone and belongs_to_none and first == [[], ASKED_FIRST, ASKED_FIRST],
              {"dialogs": both[1], "before": alone, "after": after, "takes_a_press": bool(counted), "asked_before_each_first_frame": first})
        own("wp-second")
        free = becomes_pairs([("one", True), ("two", False)])
        own("wp-second")
        held = becomes_pairs(BOTH)
        check("window-parent.beside-its-own.mark", free[0] and held[0], {"the_second_not_modal": free[1], "again": held[1]})
        own("wp-stuck")
        at = time.monotonic()
        let_go = becomes_pairs([("one", False), ("two", False)], STUCK_S - 0.5)
        after_s = time.monotonic() - at
        back = becomes_pairs(BOTH, STUCK_S)
        check("window-parent.beside-its-own.stuck", let_go[0] and LETS_GO_S - 0.3 <= after_s <= LETS_GO_S + 1 and back[0],
              {"let_go": let_go[1], "after_s": round(after_s, 2), "once_it_answers": back[1]})
        # The person uses a dialog, then another app's window, each by a press where no other covers it. The
        # launch comes with a token, as the launcher's does: the window that it brings forward gets the keyboard.
        def click(window, x, y):
            for cmd in ("test_motion", "test_click"):
                ask(session.ctl, {"cmd": cmd, "x": window["x"] + x, "y": window["y"] + y})
            return bool(wait_for(lambda: next((w["focused"] for w in windows(session) if w["id"] == window["id"]), False), 5))

        def launched(method, *args):
            three = asker.window("three", (1200, 800))
            before = click(by_title(session, "three"), 40, 40)
            token = ask(session.ctl, {"cmd": "test_token"})["token"]
            code = subprocess.run(["gdbus", "call", "--session", "--timeout", "10", "--dest", KIT_SECTION["id"], "--object-path", "/" + KIT_SECTION["id"].replace(".", "/"),
                                   "--method", f"org.freedesktop.Application.{method}", *args, f"{{'activation-token': <'{token}'>}}"], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
            came = wait_for(lambda: by_title(session, "Ordinary")["focused"], 5)
            seen = {"then_another_app": before, "status": code.returncode, "has_it_now": [w["title"] for w in windows(session) if w["focused"]], "dialogs": pairs(session), "error": code.stderr[-200:]}
            asker.close_window(three)
            wait_for(lambda: not by_title(session, "three"), 5)
            return before and code.returncode == 0 and bool(came) and seen["dialogs"] == BOTH, seen

        on_top = [w for w in dialogs(session) if w["title"] == "Open"][-1]
        used = click(on_top, on_top["width"] // 2, on_top["height"] - 40)
        ok, seen = launched("Activate")
        check("window-parent.beside-its-own.launch", used and ok, {"a_dialog_was_used": used, **seen})
        # With a folder it waits for the app's word, and this app says none. The dialog is under the ordinary
        # window by now, so it is given the keyboard with no press.
        ask(session.ctl, {"cmd": "test_focus", "id": on_top["id"]})
        used = bool(wait_for(lambda: next(w["focused"] for w in windows(session) if w["id"] == on_top["id"]), 5))
        ok, seen = launched("Open", f"['file://{work}']")
        check("window-parent.beside-its-own.launch-with-a-folder", used and ok, {"a_dialog_was_used": used, **seen})
        own("wp-done")
        left = becomes_pairs([("two", True)])
        left = (left[0] and bool(wait_for(lambda: len(dialogs(session)) == 2, 5)), left[1])
        first, stays = by_title(session, "one"), ordinary()
        if not first:
            raise RuntimeError(f"the app that asked has no window any more: {asker.error}")
        check("window-parent.beside-its-own.one-lets-go", left[0] and first["dialog"]["held_by"] is None and stays == alone,
              {"dialogs": left[1], "the_first": first["dialog"], "the_ordinary_one": stays})
        # A window of the app's own stays for the one that a commit brings in its place; a dialog of another
        # app's does not, however late that one has content.
        own("wp-instead")
        at = time.monotonic()
        went = becomes_pairs([], 3)
        after_s, before = time.monotonic() - at, by_title(session, "Instead")
        shown = wait_for(lambda: by_title(session, "Instead"), LATER_S + 3)
        check("window-parent.beside-its-own.goes-at-once", went[0] and after_s < 0.3 and not before and bool(shown),
              {"after_s": round(after_s, 3), "dialogs": went[1], "the_other_was_there": bool(before), "and_came": bool(shown)})
    asker.close_window(one)
    asker.close_window(two)


class Portal:
    """The desktop's portal service, as it asks Files for a dialog (packages/apps/test/standIn.py)."""

    def __init__(self):
        self.p = subprocess.Popen(["python3", os.path.join(KIT, "packages", "apps", "test", "standIn.py"), "service"],
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.answers = []
        self.p.stdout.readline()
        threading.Thread(target=self.read, daemon=True).start()
        self.tell({"owns": True})
        wait_for(lambda: self.answers, 5, 0.02)

    def read(self):
        for line in self.p.stdout:
            self.answers.append(json.loads(line))

    def tell(self, line):
        self.p.stdin.write(json.dumps(line) + "\n")
        self.p.stdin.flush()

    def choose(self, n, title, handle, more=""):
        self.tell({"n": n, "member": "Choose", "args": f"('{n}', 'open', {{'title': <'{title}'>, 'parent': <'{handle}'>, 'modal': <true>{more}}})"})

    def answer(self, n, timeout=5):
        return wait_for(lambda: next((a for a in self.answers if a.get("n") == n), None), timeout, 0.05)

    def close(self):
        self.p.kill()
        self.p.wait()


def asked_when_stuck(files, session, asker, portal):
    """Nothing waits for an answer but the portal's question: the dialog lets go all the same."""
    one = asker.window("one")
    with dialog(files, session, PARENT=one["handle"], PARENT_MODAL="1", PARENT_SERVES="1", KIT_NEW_INSTANCE=None) as a:
        held = becomes(session, "one", (True, True, True), 30)
        press(a, "wp-stuck-later")
        time.sleep(LATER_S + 0.5)
        portal.tell({"n": 100, "member": "Alive", "args": "()"})
        at = time.monotonic()
        let_go = wait_for(lambda: not stand(session, "one")["held"], STUCK_S - 1, 0.05) and time.monotonic() - at
        back = wait_for(lambda: stand(session, "one")["held"], STUCK_S, 0.05)
        check("window-parent.stuck-when-asked", held[0] and bool(let_go) and LETS_GO_S - 0.3 <= let_go <= LETS_GO_S + 1 and bool(back),
              {"before": held[1], "let_go_after_s": let_go and round(let_go, 2), "held_again": bool(back), "answer": portal.answer(100)})
    asker.close_window(one)


def as_an_app_writes_it(files, session, asker, portal):
    """The example, asked for a dialog as Files is: as wide as a file window, with a list and Quick Look, by
    real keys."""
    one = asker.window("one")

    def key(code):
        ask(session.ctl, {"cmd": "test_key", "code": code})

    def looks(a, name=None):
        tree = json.dumps(a.tree())
        return "fd-look" in tree and (name is None or tree.count(name) > 1)

    account = os.path.join(files, "account")
    for name in ("Drafts", "Photos"):
        os.makedirs(os.path.join(account, "files", name))
    with dialog(files, session, bundle=EXAMPLE, args=("--windowless",), KIT_NEW_INSTANCE=None, HOME=account) as a:
        portal.tell({"n": 200, "member": "Alive", "args": "()"})
        portal.answer(200, 20)
        portal.choose(1, "Attach a picture", one["handle"])
        opened = becomes(session, "one", (True, True, True), 20)
        window = next(iter(dialogs(session)), {})
        a.inspect.idle()
        size = (window.get("width"), window.get("height"))
        check("window-parent.example.opens", opened[0] and size == EXAMPLE_SIZE and window["focused"] and window["title"] == "Attach a picture",
              {**opened[1], "size": size, "focused": window.get("focused"), "title": window.get("title"), **({} if opened[0] else {"answer": portal.answer(1, 0.1), "stderr": said(a)})})
        # Nothing was pressed or clicked: the list has the keyboard from the start.
        key(DOWN)
        key(DOWN)
        key(SPACE)
        shown = wait_for(lambda: looks(a, "Picture 3.png"), 5)
        a.inspect.idle()
        saved = os.path.join(KIT, "tests", "results", "window-parent")
        os.makedirs(saved, exist_ok=True)
        a.inspect.snapshot(os.path.join(saved, "file-dialog.png"))
        key(ESCAPE)
        dismissed = wait_for(lambda: not looks(a), 5)
        time.sleep(0.3)
        still, early = stand(session, "one"), portal.answer(1, 0.1)
        key(ESCAPE)
        closed, said_so = becomes(session, "one", (False, False, False)), portal.answer(1)
        check("window-parent.example.escape-one-at-a-time", bool(shown) and bool(dismissed) and all(still.values()) and not early and closed[0] and bool(said_so) and said_so["body"][0] == "canceled",
              {"panel_shown": bool(shown), "panel_dismissed": bool(dismissed), "then": still, "answered_early": early, "after_the_second": closed[1], "answered": said_so})
        free = by_title(session, "one")
        # The app goes on without a window, and is asked again at once. Two Escapes are no typing to the
        # compositor, so the dialog that opens after them takes the keyboard.
        portal.choose(2, "Another", one["handle"])
        again = becomes(session, "one", (True, True, True))
        has_keyboard = next(iter(dialogs(session)), {}).get("focused")
        a.inspect.idle()
        key(DOWN)
        key(RETURN)
        closed, said_so = becomes(session, "one", (False, False, False)), portal.answer(2)
        check("window-parent.example.again", free["focused"] and again[0] and has_keyboard and closed[0] and bool(said_so),
              {"the_window_that_asked_has_the_keyboard": free["focused"], "again": again[1], "has_the_keyboard": has_keyboard, "after_return": closed[1], "answered": said_so})
        a_folder(a, session, portal, one, saved, os.path.join(account, "files"))
    asker.close_window(one)


def a_folder(a, session, portal, one, saved, home):
    """The same example picks a folder, and the person chooses between saving and reading only (T1718)."""
    def asked(n, access):
        """Whether the dialog opened with the keyboard and its folders. Two keys within a second are typing to the
        compositor, and a dialog that opens then does not take the keyboard."""
        time.sleep(1.1)
        portal.choose(n, "Choose a folder", one["handle"], f", 'picks': <'folders'>, 'folder': <b'{home}'>" + (f", 'access': <'{access}'>" if access else ""))
        opened = becomes(session, "one", (True, True, True))
        listed = wait_for(lambda: "Photos" in json.dumps(a.tree()), 5)
        a.inspect.idle()
        return opened[0] and bool(listed) and bool(next(iter(dialogs(session)), {}).get("focused"))

    def answered(n):
        """The outcome, the items' names and what the app may do."""
        said_so = portal.answer(n) or {}
        outcome, table = (said_so.get("body") or [said_so.get("error"), []])
        table = dict(table)
        return outcome, [bytes(item[1]).decode() for item in table.get("items", [])], table.get("access")

    down, results = lambda: ask(session.ctl, {"cmd": "test_key", "code": DOWN}), {}
    # The folder that is shown is Home: the dialog says so, stays, and goes on to one that can be given.
    results["opened"] = asked(3, "save")
    press(a, "fd-open")
    results["home_refused"] = bool(wait_for(lambda: "fd-refusal" in json.dumps(a.tree()), 5)) and not portal.answer(3, 0.1)

    def pictures(name):
        for dark in (False, True):
            a.inspect.call("appearance", dark=dark)
            a.inspect.idle()
            a.inspect.snapshot(os.path.join(saved, f"{name}-{'dark' if dark else 'light'}.png"))
        a.inspect.call("appearance", dark=None)

    pictures("folder-dialog-refused")
    press(a, "fd-read")
    down()
    results["refusal_goes"] = bool(wait_for(lambda: "fd-refusal" not in json.dumps(a.tree()), 5))
    a.inspect.idle()
    pictures("folder-dialog")
    press(a, "fd-open")
    results["read_only"] = answered(3)
    becomes(session, "one", (False, False, False))
    results["opened_again"] = asked(4, "save")
    down()
    a.inspect.idle()
    press(a, "fd-open")
    results["left_as_it_was"] = answered(4)
    becomes(session, "one", (False, False, False))
    results["opened_without"] = asked(5, None) and "fd-read" not in json.dumps(a.tree())
    down()
    a.inspect.idle()
    press(a, "fd-open")
    results["no_choice"] = answered(5)
    becomes(session, "one", (False, False, False))
    check("window-parent.example.folder", results == {
        "opened": True, "home_refused": True, "refusal_goes": True, "read_only": ("chosen", ["Drafts"], "read"), "opened_again": True, "left_as_it_was": ("chosen", ["Drafts"], "save"),
        "opened_without": True, "no_choice": ("chosen", ["Drafts"], None)}, {**results, "stderr": said(a)[-5:]})


def main():
    for bundle in (BUNDLE, EXAMPLE):
        if not os.path.exists(bundle):
            check("window-parent.app", False, f"no bundle at {os.path.relpath(bundle, KIT)} (behaviour.sh builds it)")
            return len(failures)
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("window-parent.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED window-parent: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-window-parent-", dir="/tmp")
    try:
        files = os.path.join(work, "files")
        os.mkdir(files)
        for folder, section in ((work, KIT_SECTION), (files, {**KIT_SECTION, "id": FILES})):
            with open(os.path.join(folder, "package.json"), "w") as f:
                json.dump({"name": "window-parent", "private": True, "kit": section}, f)
        os.environ["ROUGE_COMPOSITOR_TEST_INPUT"] = "1"
        session = Session(work, 1)
        asker = portal = None
        try:
            if not session.started():
                check("window-parent.session", False, open(session.log_path, errors="replace").read()[-1500:])
                return len(failures)
            asker = Asker(session)
            for painter in ("cpu", "gpu"):
                over_a_window(work, session, asker, painter)
            ends(work, session, asker)
            on_its_own(work, session, asker)
            two_at_once(work, session, asker)
            beside_its_own(work, session, asker)
            portal = Portal()
            asked_when_stuck(files, session, asker, portal)
            as_an_app_writes_it(files, session, asker, portal)
        finally:
            for one in (portal, asker):
                if one:
                    one.close()
            session.stop()
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
