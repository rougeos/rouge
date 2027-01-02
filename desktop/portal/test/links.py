#!/usr/bin/env python3
"""The check of the opening of web links (README.md, "Web links"): the built program on private buses, with
a stand-in for the compositor that has only `rouge_press_v1`, and in the step `own` one for rouge-apps,
for an app's own kind of link (docs/app-links.md). In the step `through` the real front end
is asked by an app in a sandbox, and a stand-in browser is started; in the other steps this check is in the
front end's place.

    python3 -I test/links.py --program target/checked/rouge-portal [--only NAME] [--no-front-end]
                             [--compositor TARGET] [--any-caller PATH]

With `--any-caller` (the program built with the feature `any-caller`, for a machine of the workflow's has
no login session) the step `asked` runs too: the whole way of the question about an app's link, with a
stand-in browser and two stand-in apps, and this check in the desktop's place. There `--program` is the
build without the feature, and the step `shut` shows that it refuses a program that is in no login session.

Needs what check.py needs, and bubblewrap for `through`. With `--compositor` (the folder of a built
compositor with its test hooks and probe) the step `whole` runs too: the real compositor in the stand-in's
place, the app's window pressed in, and the browser's window brought forward with the token.
"""
import argparse, contextlib, importlib.util, json, os, socket, struct, subprocess, sys, tempfile, threading, time, traceback
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from awake import sandboxed  # noqa: E402
from check import FRONT, FRONT_ENDS, NAME, PATH, SETTINGS, Bus, Gio, GLib, check, failures, timed, until  # noqa: E402

CHOOSER, REQUEST = "org.freedesktop.impl.portal.AppChooser", "org.freedesktop.impl.portal.Request"
BUS = ("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus")
FILM, TALK = "org.example.Film", "org.example.Talk"
MAIL = "org.example.Post"
QUESTIONS = "com.rougeos.LinkQuestions"
BROWSER, OTHER, LIAR = "org.example.Browser", "org.example.Another", "org.example.Aaa"
WEB, HTTPS = "x-scheme-handler/http", "x-scheme-handler/https"
MANAGER = "rouge_press_manager_v1"
# In every address, to be looked for in the log.
MARKER = "address-not-to-be-logged"
ADDRESS = f"https://{MARKER}.example/sign-in?state=1"
DONE, CANCELED, ENDED = 0, 1, 2
paths = iter(range(1, 10**6))


class Compositor:
    """Its socket, and `rouge_press_v1`. `pressed`: by app, the token of a press, told once. `gone`: what
    `goes_to` said, as (token, app). With `is_stuck` it reads and answers nothing to `ask`."""

    def __init__(self, path):
        self.pressed, self.asked, self.gone, self.is_stuck = {}, [], [], False
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(str(path))
        self.listener.listen()
        threading.Thread(target=self.accept, daemon=True).start()

    def accept(self):
        with contextlib.suppress(OSError):
            while True:
                connection, _ = self.listener.accept()
                threading.Thread(target=self.serve, args=(connection,), daemon=True).start()

    def serve(self, connection):
        objects, hung = {1: "display"}, False
        def tell(object, event, body=b""):
            connection.sendall(struct.pack("=II", object, (8 + len(body)) << 16 | event) + body)
        def text(value):
            return struct.pack("=I", len(value) + 1) + value + bytes(4 - len(value) % 4)
        def take(size):
            data = b""
            while len(data) < size:
                if not (more := connection.recv(size - len(data))):
                    raise EOFError
                data += more
            return data
        with contextlib.suppress(EOFError, OSError):
            while True:
                object, second = struct.unpack("=II", take(8))
                request, body = second & 0xffff, take((second >> 16) - 8)
                kind = objects.get(object)
                if (kind, request) == ("display", 0):
                    if not hung:
                        id, = struct.unpack("=I", body)
                        tell(id, 0, bytes(4))
                        tell(1, 1, body)
                elif (kind, request) == ("display", 1):
                    id, = struct.unpack("=I", body)
                    objects[id] = "registry"
                    tell(id, 0, struct.pack("=I", 7) + text(MANAGER.encode()) + struct.pack("=I", 2))
                elif (kind, request) == ("registry", 0):
                    objects[struct.unpack("=I", body[-4:])[0]] = "manager"
                elif (kind, request) == ("manager", 2):
                    said, at = [], 0
                    for _ in range(2):
                        size, = struct.unpack_from("=I", body, at)
                        said.append(body[at + 4:at + 4 + size - 1].decode())
                        at += 4 + size + -size % 4
                    self.gone.append(tuple(said))
                elif (kind, request) == ("manager", 1):
                    id, size = struct.unpack("=II", body[:8])
                    app = body[8:8 + size - 1].decode()
                    self.asked.append(app)
                    objects[id] = "answer"
                    if self.is_stuck:
                        hung = True
                    elif (token := self.pressed.pop(app, None)) is not None:
                        tell(id, 0, text(token.encode()))
                    else:
                        tell(id, 1)


class Apps:
    """rouge-apps' socket, with `Links` alone. `says`: by kind of link, the answer as it is sent; None
    for no answer ever."""

    def __init__(self, path):
        path.parent.mkdir()
        self.says, self.asked, self.held = {}, [], []
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(str(path))
        self.listener.listen()
        threading.Thread(target=self.accept, daemon=True).start()

    def accept(self):
        with contextlib.suppress(OSError):
            while True:
                connection, _ = self.listener.accept()
                threading.Thread(target=self.serve, args=(connection,), daemon=True).start()

    def serve(self, connection):
        data = b""
        while b"\0" not in data:
            if not (more := connection.recv(4096)):
                return
            data += more
        call = json.loads(data.split(b"\0")[0])
        scheme = call["parameters"]["scheme"]
        self.asked.append(scheme)
        if (answer := self.says.get(scheme)) is None:
            self.held.append(connection)
            return
        connection.sendall(answer.encode() + b"\0")
        connection.close()


def links_answer(scheme, kind="app", ids=(TALK,), place="account"):
    install = {"installation": "1"} if place == "account" else {"installation_missing": "not-recorded"}
    declaring = [{"id": id, "name": "Talk", "source": "flathub", "place": place, **install, "entries": [id]} for id in ids]
    return json.dumps({"parameters": {"scheme": scheme, "kind": kind, "apps": declaring}})


# The person's installation of Flatpak, and where it puts the entries of its apps, which the session's
# folders of data name.
INSTALLATION = "home/.local/share/flatpak"
EXPORTS = f"{INSTALLATION}/exports/share"


def install(work, id, text):
    """An entry as Flatpak lays one out: in the app's installed copy, with a link to it."""
    file = Path(f"app/{id}/current/active/export/share/applications/{id}.desktop")
    (work / INSTALLATION / file).parent.mkdir(parents=True, exist_ok=True)
    (work / INSTALLATION / file).write_text(text)
    entry = work / EXPORTS / f"applications/{id}.desktop"
    entry.parent.mkdir(parents=True, exist_ok=True)
    entry.unlink(missing_ok=True)
    entry.symlink_to(Path("../../..") / file)


def flatpak(work):
    """What the program asks of Flatpak: whether an app can write in a folder. Those listed in
    `writes` can, and no other."""
    program = work / "bin/flatpak"
    program.parent.mkdir(exist_ok=True)
    program.write_text(f'#!/bin/sh\nwhile [ "$1" != -- ]; do shift; done\nif grep -qxsF "$2" {work}/writes; then echo read-write; else echo hidden; fi\n')
    program.chmod(0o755)


def apps(work, *browsers, chosen=None, plain=()):
    """The person's installed browsers, each a stand-in that writes down what it is started with, and their
    list of defaults. `LIAR` is what GIO's cache offers first and whose entry declares nothing. Each is a
    Flatpak's, as its entry says, but those in `plain`."""
    folder = work / EXPORTS / "applications"
    folder.mkdir(parents=True, exist_ok=True)
    (work / "home/.config").mkdir(parents=True, exist_ok=True)
    for entry in folder.glob("*.desktop"):
        entry.unlink()
    flatpak(work)
    for id in (*browsers, LIAR):
        program = work / f"bin/{id}"
        program.parent.mkdir(exist_ok=True)
        program.write_text(f'#!/bin/sh\nprintf "%s\\n%s\\n" "$1" "$XDG_ACTIVATION_TOKEN" > {work}/opened-{id}.part\nmv {work}/opened-{id}.part {work}/opened-{id}\n')
        program.chmod(0o755)
        declares = "" if id == LIAR else f"MimeType={WEB};{HTTPS};\nCategories=Network;WebBrowser;\n"
        of = "" if id in plain else f"X-Flatpak={id}\n"
        install(work, id, f"[Desktop Entry]\nType=Application\nName={id}\nExec={program} %u\nStartupNotify=true\n{of}{declares}")
    offered = ";".join(f"{id}.desktop" for id in (LIAR, *browsers))
    (folder / "mimeinfo.cache").write_text(f"[MIME Cache]\n{WEB}={offered};\n{HTTPS}={offered};\n")
    default = f"[Default Applications]\n{WEB}={chosen}.desktop\n{HTTPS}={chosen}.desktop\n" if chosen else ""
    (work / "home/.config/mimeapps.list").write_text(default)


def call(path, method, more=False, **parameters):
    """One call on a varlink socket: the connection and a reader of its answers."""
    connection = socket.socket(socket.AF_UNIX)
    connection.settimeout(10)
    connection.connect(str(path))
    # (A caller that is refused is told and hung up on before it is heard: its words may then find nobody.)
    with contextlib.suppress(BrokenPipeError):
        connection.sendall(json.dumps({"method": method, "parameters": parameters, "more": more}).encode() + b"\0")
    def answers():
        data = b""
        with contextlib.suppress(OSError):
            while part := connection.recv(65536):
                data += part
                while b"\0" in data:
                    message, data = data.split(b"\0", 1)
                    yield json.loads(message)
    return connection, answers()


class Shell:
    """The desktop's program in this check's hands: it follows the portal's questions, and says how the
    screen is (`is_locked`) whenever it is asked."""

    def __init__(self, path):
        self.path, self.is_locked, self.question, self.checks = path, False, None, 0
        assert until(path.exists, 5), "no socket of the portal's"
        self.connection, answers = call(path, f"{QUESTIONS}.Watch", more=True)
        self.connection.settimeout(None)
        def follow():
            for told in answers:
                told = told["parameters"]
                self.question = told["question"]
                if told["check"] is not None:
                    self.checks += 1
                    self.say("Screen", locked=self.is_locked, check=told["check"])
        threading.Thread(target=follow, daemon=True).start()

    def say(self, method, **parameters):
        connection, answers = call(self.path, f"{QUESTIONS}.{method}", **parameters)
        with connection:
            answer = next(answers, {})
        return answer.get("error", "").rpartition(".")[2] or "done"

    def asked(self):
        """The question, once there is one."""
        until(lambda: self.question, 5)
        return self.question

    def gone(self):
        self.connection.shutdown(socket.SHUT_RDWR)
        self.connection.close()


class Answers:
    """rouge-answers' socket, with the two calls about links. `kept`: by kind, the choice."""

    def __init__(self, path):
        self.kept, self.calls, self.is_full = {}, [], False
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(str(path))
        self.listener.listen()
        threading.Thread(target=self.accept, daemon=True).start()

    def accept(self):
        with contextlib.suppress(OSError):
            while True:
                connection, _ = self.listener.accept()
                with connection:
                    data = b""
                    while b"\0" not in data and (more := connection.recv(4096)):
                        data += more
                    message = json.loads(data.split(b"\0")[0])
                    method, parameters = message["method"].rpartition(".")[2], message["parameters"]
                    self.calls.append(method)
                    if method == "SaveLink" and self.is_full:
                        connection.sendall(json.dumps({"error": "com.rougeos.Answers.Full", "parameters": {}}).encode() + b"\0")
                        continue
                    if method == "SaveLink":
                        self.kept[parameters["scheme"]] = parameters
                    link = self.kept.get(parameters["scheme"])
                    connection.sendall(json.dumps({"parameters": {"link": link} if link else {}}).encode() + b"\0")


class Desk:
    """A bus with the program on it, a compositor, and this check around them."""

    def __init__(self, work, program, front_end, compositor=True):
        self.work = work
        (work / "home").mkdir()
        apps(work, BROWSER)
        # (Read by the build for checks alone.)
        self.answers = Answers(work / "answers")
        self.bus = Bus(work, f"env WAYLAND_DISPLAY=wayland-t ROUGE_PORTAL_TEST_ANSWERS={work}/answers {program}", front_end, (SETTINGS, CHOOSER),
                       more={"XDG_DATA_DIRS": f"{work}/system:{work / EXPORTS}:/usr/local/share:/usr/share"})
        self.compositor = Compositor(work / "run/wayland-t") if compositor else None
        self.front = None
        if not front_end:
            self.front = self.bus.connect()
            self.front.call_sync(*BUS, "RequestName", GLib.Variant("(su)", (FRONT, 4)), None, 0, 5000, None)
        self.bus.read_all()

    def path(self):
        return f"/org/freedesktop/portal/desktop/request/1_2/t{next(paths)}"

    def arguments(self, path, app=FILM, kind=HTTPS, choices=(LIAR, BROWSER, OTHER), link=ADDRESS, **more):
        options = {"content_type": GLib.Variant("s", kind), **({} if link is None else {"uri": GLib.Variant("s", link)}), **more}
        return GLib.Variant("(ossasa{sv})", (path, app, "", list(choices), options))

    def choose(self, app=FILM, front=None, path=None, **more):
        """The answer, or the error's name."""
        try:
            return (front or self.front).call_sync(NAME, PATH, CHOOSER, "ChooseApplication", self.arguments(path or self.path(), app, **more), None, 0, 10000, None).unpack()
        except GLib.Error as error:
            return Gio.DBusError.get_remote_error(error) or error.message

    def begin(self, app=FILM, **more):
        """Asked, and not waited for: the request's path and where its answer comes."""
        path, answer = self.path(), []
        def done(connection, result, _):
            try:
                answer.append(connection.call_finish(result).unpack())
            except GLib.Error as error:
                answer.append(Gio.DBusError.get_remote_error(error) or error.message)
        self.front.call(NAME, PATH, CHOOSER, "ChooseApplication", self.arguments(path, app, **more), None, 0, 20000, None, done, None)
        return path, answer

    def press(self, app=FILM, token="a-token"):
        self.compositor.pressed[app] = token

    def log(self):
        return self.bus.log.read_text()


# ---------------------------------------------------------------- the steps
def quiet():
    """Past the time for which an app that asked without a press is refused at once."""
    until(lambda: False, 0.6)


def opens(desk):
    """The press, the default browser, and what is refused."""
    desk.press(token="t-1")
    answer = desk.choose()
    check("after a press: the browser and the compositor's token, for the app that asks", answer == (DONE, {"choice": BROWSER, "activation_token": "t-1"}) and desk.compositor.asked == [FILM], (answer, desk.compositor.asked))
    check("and the compositor is told, before the answer, that the link goes to the browser", desk.compositor.gone == [("t-1", BROWSER)], desk.compositor.gone)
    answer = desk.choose()
    check("without another press: canceled", answer == (CANCELED, {}), answer)
    check("and nothing more is said to go anywhere", len(desk.compositor.gone) == 1, desk.compositor.gone)
    quiet()
    desk.press(TALK)
    answer = desk.choose()
    check("another app's press does not count", answer == (CANCELED, {}) and TALK in desk.compositor.pressed, answer)
    quiet()
    desk.press()
    answer = desk.choose(kind=WEB, link=f"HTTP://{MARKER}.example/")
    check("an http link as an https one, also with capitals", answer[0] == DONE, answer)
    for what, link in (("an http link named as an https one", f"http://{MARKER}.example/"), ("a link of another kind", f"{MARKER}:x"), ("a link with no kind", MARKER), ("no link", None)):
        desk.compositor.asked.clear()
        desk.press()
        answer = desk.choose(link=link)
        check(f"{what}: canceled, and the compositor is not asked", answer == (CANCELED, {}) and not desk.compositor.asked, (answer, desk.compositor.asked))

    for what, kind in (("a mail link", "x-scheme-handler/mailto"), ("a file", "text/html"), ("a folder", "inode/directory"), ("a file's address", "x-scheme-handler/file"), ("no kind", "")):
        desk.compositor.asked.clear()
        desk.press()
        answer = desk.choose(kind=kind)
        check(f"{what}: canceled, and the compositor is not asked", answer == (CANCELED, {}) and not desk.compositor.asked, (answer, desk.compositor.asked))
    for what, app in (("an empty id", ""), ("an id that is none", "Film")):
        desk.compositor.asked.clear()
        desk.press(app)
        answer = desk.choose(app)
        check(f"{what}: canceled, and the compositor is not asked", answer == (CANCELED, {}) and not desk.compositor.asked, answer)

    apps(desk.work, BROWSER, OTHER, chosen=OTHER, plain=(OTHER,))
    desk.compositor.gone.clear()
    desk.press()
    answer = desk.choose()
    check("the browser the person chose, and not the first offered", answer[1].get("choice") == OTHER, answer)
    check("one that is no Flatpak: the compositor is not told of it, and the token is left to it", not desk.compositor.gone, desk.compositor.gone)
    # What Flatpak did not write is not believed, where it is what the front end starts.
    exported = (desk.work / EXPORTS / f"applications/{BROWSER}.desktop").read_text()
    for what, folder, text in (("an entry of the person's own over the app's", "home/.local/share", exported),
                               ("one of the person's own that names another app", "home/.local/share", exported.replace(f"X-Flatpak={BROWSER}", f"X-Flatpak={OTHER}")),
                               ("one of a folder of the session's that is before Flatpak's", "system", exported)):
        apps(desk.work, BROWSER, chosen=BROWSER)
        over = desk.work / folder / f"applications/{BROWSER}.desktop"
        over.parent.mkdir(parents=True, exist_ok=True)
        over.write_text(text)
        desk.compositor.gone.clear()
        desk.press()
        answer = desk.choose()
        check(f"{what}: the link goes to it, and the compositor is not told", answer[1].get("choice") == BROWSER and not desk.compositor.gone, (answer, desk.compositor.gone))
        over.unlink()
    # In Flatpak's own folder of the person's installation, the entry counts as Flatpak lays it out, and
    # where Flatpak says that the app cannot write there.
    entry = desk.work / EXPORTS / f"applications/{BROWSER}.desktop"
    for what, is_file in (("Flatpak's folder, the first case", True), ("Flatpak's folder, the second case", False)):
        apps(desk.work, BROWSER, chosen=BROWSER)
        if is_file:
            entry.unlink()
            entry.write_text(exported)
        else:
            (desk.work / "writes").write_text(f"{BROWSER}\n")
        desk.compositor.gone.clear()
        desk.press()
        answer = desk.choose()
        check(f"{what}: the link goes to it, and the compositor is not told", answer[1].get("choice") == BROWSER and not desk.compositor.gone, (answer, desk.compositor.gone))
        (desk.work / "writes").unlink(missing_ok=True)
    # (Another sorts before Browser.)
    for what, chosen in (("two browsers and none chosen", None), ("the chosen browser is gone", "org.example.Gone")):
        apps(desk.work, BROWSER, OTHER, chosen=chosen)
        desk.press()
        answer = desk.choose()
        check(f"{what}: one all the same, the first by id", answer[1].get("choice") == OTHER, answer)
    for what, browsers, offered in (("no browser is installed", (), (LIAR,)), ("no browser is among the offered", (BROWSER,), (LIAR,))):
        apps(desk.work, *browsers)
        desk.compositor.asked.clear()
        desk.press()
        answer = desk.choose(choices=offered)
        check(f"{what}: canceled, once the compositor was asked", answer == (CANCELED, {}) and desk.compositor.asked == [FILM], (answer, desk.compositor.asked))
    # (Which of the two, the computer's own browsers decide; the program's unit tests hold the words.)
    said = [desk.log().count(why) for why in ("there is no web browser", "the front end offers no web browser")]
    check("the log says once why no browser is used", max(said) == 1, said)


def limits(desk):
    """Sizes, how many, a front end that goes, and a compositor that hangs."""
    other = desk.bus.connect()
    desk.press()
    answer = desk.choose(front=other)
    check("who is not the front end gets an error and nothing is asked", isinstance(answer, str) and not desk.compositor.asked, answer)
    answer = desk.choose(choices=["a" * 256] + [f"org.example.Other{n}" for n in range(3000)] + [BROWSER])
    check("however many apps are offered, and however long a name, the browser is found among them", answer[0] == DONE and answer[1].get("choice") == BROWSER, answer)
    desk.press()
    answer = desk.front.call_sync(NAME, PATH, CHOOSER, "UpdateChoices", GLib.Variant("(oas)", (desk.path(), [BROWSER])), None, 0, 5000, None).unpack()
    check("new choices are taken", answer == (), answer)

    desk.compositor.is_stuck = True
    path, first = desk.begin()
    until(lambda: desk.compositor.asked, 3)
    took = timed(lambda: desk.bus.read_all())
    check("while the compositor hangs, the settings are answered at once", took < 0.25, f"{took:.3f} s")
    answer = desk.choose()
    check("an app has one request at a time", answer == (CANCELED, {}) and not first, (answer, first))
    open_ones = [desk.begin(f"org.example.App{n}") for n in range(7)]
    until(lambda: False, 0.2)
    ninth = desk.choose("org.example.Ninth")
    check("and 8 are open in all at the most", ninth == (CANCELED, {}) and not first, ninth)
    check("a compositor that does not answer ends in canceled", until(lambda: first, 8) and first[0] == (CANCELED, {}), first)
    until(lambda: all(answer for _, answer in open_ones), 10)

    quiet()
    path, closed = desk.begin()
    until(lambda: False, 0.2)
    reply = desk.front.call_sync(NAME, path, REQUEST, "Close", None, None, 0, 5000, None).unpack()
    check("a request that the front end closes is ended", reply == () and until(lambda: closed, 2) and closed[0] == (ENDED, {}), (reply, closed))

    desk.compositor.asked.clear()
    answer = desk.choose()
    check("closed before its answer, the app is refused at once, and the compositor is not asked", answer == (CANCELED, {}) and not desk.compositor.asked, (answer, desk.compositor.asked))
    quiet()
    path, gone = desk.begin()
    until(lambda: False, 0.2)
    desk.front.call_sync(*BUS, "ReleaseName", GLib.Variant("(s)", (FRONT,)), None, 0, 5000, None)
    desk.front.call_sync(*BUS, "RequestName", GLib.Variant("(su)", (FRONT, 4)), None, 0, 5000, None)
    until(lambda: False, 3)
    check("a front end that goes away takes its requests with it", not gone, gone)
    desk.compositor.is_stuck = False
    desk.press(token="t-2")
    answer = desk.choose()
    check("and the next one is served", answer[0] == DONE, answer)
    bad = None
    try:
        desk.front.call_sync(NAME, PATH, CHOOSER, "ChooseApplication", GLib.Variant("(s)", ("x",)), None, 0, 5000, None)
    except GLib.Error as error:
        bad = Gio.DBusError.get_remote_error(error)
    check("arguments that do not fit are refused", bad == "org.freedesktop.DBus.Error.InvalidArgs", bad)

    quiet()
    desk.compositor.asked.clear()
    began = GLib.get_monotonic_time()
    answers = [desk.choose(TALK) for _ in range(50)]
    # (One question for each half second that the loop took, and the first.)
    most = 2 + (GLib.get_monotonic_time() - began) // 500_000
    desk.press()
    other_one = []
    took = timed(lambda: other_one.append(desk.choose()))
    asked = desk.compositor.asked.count(TALK)
    check("an app that asks without a press over and over is mostly not asked about, and another app's link opens",
          all(answer == (CANCELED, {}) for answer in answers) and asked <= most < 50 and other_one[0][0] == DONE and took < 1,
          (asked, most, other_one, f"{took:.3f} s"))


def arguments_of_own(app=BROWSER, scheme="example", choices=(TALK,)):
    return dict(app=app, kind=f"x-scheme-handler/{scheme}", choices=choices, link=f"{scheme}://{MARKER}?code={MARKER}")


def said(name, what, answer):
    """A step of its own for one answer of rouge-apps: the log says each reason once in a minute, so
    that only a program of its own shows which reason this answer had."""
    def step(desk):
        service = Apps(desk.work / "run/rouge-apps/apps")
        service.says["example"] = answer
        apps(desk.work, BROWSER, chosen=BROWSER)
        desk.press(BROWSER)
        got = desk.choose(**arguments_of_own())
        check(f"rouge-apps says {what}: canceled, with no app named", got == (CANCELED, {}) and service.asked == ["example"]
              and "opening an app's link: no app is named for this kind of link" in desk.log() and "the person did not choose" not in desk.log(), (got, service.asked))
    step.__name__ = name
    return step


SAID = [
    said("said_system", "the system's own kind", links_answer("example", "system")),
    said("said_error", "an error beside an answer", links_answer("example").replace("{", '{"error":"com.rougeos.Apps.Failed",', 1)),
    said("said_nonsense", "nonsense", "yes"),
    said("said_none", "no app", links_answer("example", ids=())),
]


def own(desk):
    """An app's own kind of link: who may ask, the press, what rouge-apps says, and the bounds. No
    question is drawn here, with no desktop's program following, so whatever gets as far as asking the
    person opens nothing. The store of
    kept choices has a fixed place, and no stand-in here: where it is not there, a link gets as far as
    reading it (`cargo test` has its calls, with a stand-in)."""
    service = Apps(desk.work / "run/rouge-apps/apps")
    service.says["example"] = links_answer("example")
    apps(desk.work, BROWSER, OTHER, chosen=BROWSER)
    arguments = arguments_of_own
    def link(app=BROWSER, press=True, **more):
        desk.compositor.asked.clear()
        service.asked.clear()
        if press:
            desk.press(app)
        return desk.choose(**arguments(app, **more))
    canceled = (CANCELED, {})

    answer = link()
    check("from the person's browser, after a press: rouge-apps is asked, and with nothing that draws the question nothing opens",
          answer == canceled and desk.compositor.asked == [BROWSER] and service.asked == ["example"], (answer, desk.compositor.asked, service.asked))
    stored = os.path.exists("/run/rouge-answers/answers")
    why = "the person did not choose an app" if stored else "the kept choice could not be read"
    check("the log says how far it got", f"opening an app's link: {why}" in desk.log())
    desk.compositor.asked.clear()
    service.asked.clear()
    other = desk.choose(**{**arguments(), "link": f"other://{MARKER}"})
    check("a link of another kind than named: canceled, and nothing is asked", other == canceled and not desk.compositor.asked and not service.asked, (other, service.asked))
    for what, app in (("an app that is no browser", FILM), ("an app that only declares web links", OTHER)):
        answer = link(app)
        check(f"{what}: canceled, and rouge-apps is not asked", answer == canceled and not service.asked, (answer, service.asked))
    for what, app in (("an unnamed program", ""), ("an id that is none", "Browser")):
        answer = link(app)
        check(f"{what}: canceled, and nothing is asked", answer == canceled and not desk.compositor.asked and not service.asked, (answer, desk.compositor.asked))
    answer = link(press=False)
    check("without a press: canceled, and rouge-apps is not asked", answer == canceled and not service.asked, (answer, service.asked))
    quiet()
    desk.press(BROWSER, token="")
    answer = link(press=False)
    check("a press with an empty token is none: canceled, and rouge-apps is not asked", answer == canceled and not service.asked, (answer, service.asked))
    quiet()
    for what, choices in (("another app alone is offered", ("org.example.Stranger",)), ("nothing is offered", ())):
        quiet()
        answer = link(choices=choices)
        check(f"{what}: rouge-apps is asked all the same", answer == canceled and service.asked == ["example"], (answer, service.asked))
    quiet()
    for what, more in (("a mail link", dict(scheme="mailto")), ("a file's address", dict(scheme="file")), ("a kind in capitals", dict(scheme="Example"))):
        answer = link(**more)
        check(f"{what}: canceled, and neither the compositor nor rouge-apps is asked", answer == canceled and not desk.compositor.asked and not service.asked, (answer, desk.compositor.asked))
    # A link of Settings' from a sandbox, the browser's too (D578): a public page goes on as any app's
    # own link; an app's own settings do not, however written, and nobody is asked.
    service.says["rouge-settings"] = links_answer("rouge-settings")
    def settings(uri):
        quiet()
        desk.compositor.asked.clear()
        service.asked.clear()
        desk.press(BROWSER)
        return desk.choose(**{**arguments(scheme="rouge-settings"), "link": uri})
    for what, uri in (("an app's settings", f"rouge-settings:apps?app={TALK}"), ("the same in capitals", f"ROUGE-SETTINGS:apps?app={TALK}"),
                      ("the page written otherwise", f"rouge-settings:%61pps?app={TALK}"), ("a page that Settings does not have", "rouge-settings:accounts")):
        answer = settings(uri)
        check(f"a link to {what}: canceled, and neither the compositor nor rouge-apps is asked", answer == canceled and not desk.compositor.asked and not service.asked, (answer, desk.compositor.asked, service.asked))
    answer = settings("rouge-settings:sound")
    check("a link to a public page of Settings goes on as before", desk.compositor.asked == [BROWSER] and service.asked == ["rouge-settings"], (answer, desk.compositor.asked, service.asked))
    # No answer from rouge-apps.
    del service.says["example"]
    quiet()
    service.asked.clear()
    desk.press(BROWSER)
    path, first = desk.begin(**arguments())
    until(lambda: service.asked, 3)
    # (Past the half second for which an app is refused until its press is known.)
    quiet()
    desk.compositor.asked.clear()
    desk.press(BROWSER)
    answer = desk.choose(**arguments())
    check("a caller has one request at a time", answer == canceled and not desk.compositor.asked and not first, (answer, first))
    took = timed(lambda: until(lambda: first, 12))
    check("an answer of rouge-apps that does not come ends in canceled, in some seconds", first == [canceled] and took < 8, (first, f"{took:.1f} s"))
    quiet()
    service.asked.clear()
    desk.press(BROWSER)
    path, closed = desk.begin(**arguments())
    until(lambda: service.asked, 3)
    reply = desk.front.call_sync(NAME, path, REQUEST, "Close", None, None, 0, 5000, None).unpack()
    check("a caller that goes away ends its request", reply == () and until(lambda: closed, 2) and closed[0] == (ENDED, {}), (reply, closed))

    # How many are open at once, before who asks is known: the compositor hangs, so each stays open.
    desk.compositor.is_stuck = True
    quiet()
    # (What was asked before is not one of the 32 waited for.)
    desk.compositor.asked.clear()
    began = time.monotonic()
    waiting = [desk.begin(**arguments(f"org.example.App{n}")) for n in range(32)]
    until(lambda: len(desk.compositor.asked) >= 32, 1.5)
    desk.compositor.asked.clear()
    more = desk.choose(**arguments("org.example.More"))
    check("32 links of apps' own are open in all at the most", more == canceled and not desk.compositor.asked and not any(answer for _, answer in waiting), (more, desk.compositor.asked))
    path, web = desk.begin(TALK)
    check("and they keep no web link out", until(lambda: TALK in desk.compositor.asked, 1) and not web, (desk.compositor.asked, web))
    ended = until(lambda: web and all(answer for _, answer in waiting), 8)
    took = time.monotonic() - began
    check("and each of them ends, as soon as the compositor is given up on", ended and took < 4.5, (sum(bool(answer) for _, answer in waiting), f"{took:.1f} s"))


# An app in a sandbox: `open URI` through the portal, and its answer's code.
INSIDE = """
import sys
from gi.repository import Gio, GLib
flags = Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION
bus, responses = Gio.DBusConnection.new_for_address_sync(sys.argv[1], flags, None, None), {}
bus.signal_subscribe("org.freedesktop.portal.Desktop", "org.freedesktop.portal.Request", "Response", None, None, 0, lambda *signal: responses.update({signal[2]: signal[-1].unpack()[0]}))
for number, line in enumerate(sys.stdin):
    options = {"handle_token": GLib.Variant("s", f"r{number}"), "ask": GLib.Variant("b", True)}
    try:
        handle, = bus.call_sync("org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop", "org.freedesktop.portal.OpenURI", "OpenURI",
                                GLib.Variant("(ssa{sv})", ("", line.strip(), options)), None, 0, 20000, None).unpack()
    except GLib.Error as error:
        print(Gio.DBusError.get_remote_error(error), flush=True)
        continue
    end = GLib.get_monotonic_time() + 8_000_000
    while handle not in responses and GLib.get_monotonic_time() < end:
        GLib.MainContext.default().iteration(False)
    print(responses.get(handle), flush=True)
"""


def app_in_a_sandbox(desk):
    (desk.work / "inside.py").write_text(INSIDE)
    return sandboxed(desk.bus, FILM, 1, desk.work / "inside.py")


def asks(process, address):
    process.stdin.write(address + "\n")
    return process.stdout.readline().strip()


def started(desk, id=BROWSER):
    """What the browser was started with, once it was: the address and the token."""
    file = desk.work / f"opened-{id}"
    if not until(file.exists, 5):
        return None
    said = file.read_text().split("\n")
    file.unlink()
    return said[0], said[1]


def through(desk):
    """An app in a sandbox, the real front end, and the browser that it starts."""
    film = app_in_a_sandbox(desk)
    try:
        desk.press(token="t-through")
        code = asks(film, ADDRESS)
        said = started(desk)
        check("an app in a sandbox opens a link: the browser has the address and the compositor's token", code == str(DONE) and said == (ADDRESS, "t-through") and desk.compositor.asked == [FILM], (code, said, desk.compositor.asked))
        code = asks(film, ADDRESS)
        check("without a press, the app hears that it was canceled, and nothing starts", code == str(CANCELED) and not (desk.work / f"opened-{BROWSER}").exists(), code)
        for address in (f"mailto:{MARKER}@example.org", f"appname:{MARKER}"):
            desk.compositor.asked.clear()
            desk.press()
            code = asks(film, address)
            check(f"{address.split(':')[0]}: not opened", code != str(DONE) and not desk.compositor.asked, (code, desk.compositor.asked))
        check("the browser that declares nothing was never started", not (desk.work / f"opened-{LIAR}").exists())
    finally:
        film.kill()
        film.wait()


def whole(desk, target):
    """The real compositor: the app's window is pressed in, and the browser comes forward."""
    spec = importlib.util.spec_from_file_location("headless", Path(__file__).parents[2] / "compositor/test/headless-check.py")
    hc = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(hc)
    film = app_in_a_sandbox(desk)
    for renderer in ("pixman", "gles"):
        rt = str(desk.work / "run")
        with contextlib.suppress(FileNotFoundError):
            os.unlink(f"{rt}/wayland-t.control")
        comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-t", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
        probes, box, boxes = [], None, []
        def windows():
            return [w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]
        def opened(env, rgb, width):
            probe = hc.Probe(target, env)
            probes.append(probe)
            before = {w["id"] for w in windows()}
            probe(f"toplevel {width} 200 {rgb}")
            return probe, hc.wait_for(lambda: next((w["id"] for w in windows() if w["id"] not in before), None), 5)
        def focused():
            return [w["id"] for w in windows() if w["focused"]]
        try:
            # (Every program that connects is taken to be in the portal service's unit: there is no
            # service manager here, and the service connects anew for each question.)
            unit = "/user.slice/user-1000.slice/user@1000.service/session.slice/rouge-portal.service"
            assert hc.ask(ctl, {"cmd": "test_units", "entries": "/usr/share/applications", "group": unit}).get("ok")
            boxes.append(hc.Sandbox(rt, f"first-{renderer}", f"{rt}/wayland-t", engine="org.flatpak", app=BROWSER, instance="3"))
            browser, b = opened(dict(cenv, WAYLAND_DISPLAY=boxes[-1].path), "3355aa", 500)
            box = hc.Sandbox(rt, f"box-{renderer}", f"{rt}/wayland-t", engine="org.flatpak", app=FILM, instance="1")
            app, a = opened(dict(cenv, WAYLAND_DISPLAY=box.path), "aa3355", 300)
            code = asks(film, ADDRESS)
            check(f"{renderer}: before the person presses anything: canceled", code == str(CANCELED), code)
            quiet()
            w = next(w for w in windows() if w["id"] == a)
            r = hc.ask(ctl, {"cmd": "test_click", "x": w["x"] + w["width"] // 2, "y": w["y"] + w["height"] // 2})
            assert r.get("ok") and hc.wait_for(lambda: int(app("pointer").split()[3]) > 0, 3), f"the click did not arrive: {r}"
            code = asks(film, ADDRESS)
            said = started(desk)
            check(f"{renderer}: after a press in the app's window: the browser has the address and a token", code == str(DONE) and said and said[0] == ADDRESS and said[1], (code, said and said[0]))
            check(f"{renderer}: the browser's window comes to the front, before it has shown anything", hc.wait_for(lambda: focused() == [b] and windows()[-1]["id"] == b, 3), (focused(), b, a))
            browser(f"activate {said[1] if said else 'none'}")
            check(f"{renderer}: and stays there when it then shows that token", not hc.wait_for(lambda: focused() != [b], 0.5), (focused(), b))
            code = asks(film, ADDRESS)
            check(f"{renderer}: the same press again: canceled", code == str(CANCELED), code)
            # A browser that the token never reaches (an X11 one; one that runs already and drops it).
            # (Out of the way, so that the app's window can be pressed in again.)
            browser("close")
            boxes.append(hc.Sandbox(rt, f"browser-{renderer}", f"{rt}/wayland-t", engine="org.flatpak", app=BROWSER, instance="2"))
            _, far = opened(dict(cenv, WAYLAND_DISPLAY=boxes[-1].path), "33aa55", 120)
            quiet()
            # (A point of the app's window that no other window is over.)
            def point():
                ws = windows()
                at = next(n for n, w in enumerate(ws) if w["id"] == a)
                w, over = ws[at], ws[at + 1:]
                inside = lambda o, x, y: o["x"] <= x < o["x"] + o["width"] and o["y"] <= y < o["y"] + o["height"]
                every = ((w["x"] + x, w["y"] + y) for x in range(5, w["width"], 10) for y in range(5, w["height"], 10))
                return next(p for p in every if not any(inside(o, *p) for o in over))
            assert hc.ask(ctl, {"cmd": "test_focus", "id": a}).get("ok") and hc.wait_for(lambda: focused() == [a], 3), (focused(), a)
            x, y = point()
            assert hc.ask(ctl, {"cmd": "test_click", "x": x, "y": y}).get("ok") and hc.wait_for(lambda: focused() == [a], 3), (focused(), a)
            code = asks(film, ADDRESS)
            started(desk)
            check(f"{renderer}: a browser that shows no token comes to the front all the same", code == str(DONE) and hc.wait_for(lambda: focused() == [far] and windows()[-1]["id"] == far, 3), (code, focused(), far))
        finally:
            for probe in probes:
                probe.close()
            for one in [box, *boxes]:
                if one:
                    one.close()
            hc.stop(comp, log)
    film.kill()
    film.wait()


def of_a_kind(desk, id, name, scheme="example"):
    """An installed app that declares a kind of link of its own: a stand-in that writes down its start."""
    program = desk.work / f"bin/{id}"
    program.write_text(f'#!/bin/sh\nprintf "%s\\n%s\\n" "$1" "$XDG_ACTIVATION_TOKEN" > {desk.work}/opened-{id}.part\nmv {desk.work}/opened-{id}.part {desk.work}/opened-{id}\n')
    program.chmod(0o755)
    install(desk.work, id, f"[Desktop Entry]\nType=Application\nName={name}\nExec={program} %u\nStartupNotify=true\nX-Flatpak={id}\nMimeType=x-scheme-handler/{scheme};\n")


def asked(desk):
    """The whole way: the stand-in browser, in a sandbox, asks the real front end to open a link of an
    app's own kind; the desktop is asked, and the app that was chosen is started with the link."""
    apps(desk.work, FILM, chosen=FILM)
    for id, name in ((TALK, "Talk"), (MAIL, "Post")):
        of_a_kind(desk, id, name)
    with (desk.work / EXPORTS / "applications/mimeinfo.cache").open("a") as cache:
        cache.write(f"x-scheme-handler/example={TALK}.desktop;{MAIL}.desktop;\n")
    service = Apps(desk.work / "run/rouge-apps/apps")
    service.says["example"] = links_answer("example", ids=(TALK, MAIL))
    address = f"example://{MARKER}?code={MARKER}"
    socket_path = desk.work / "run/rouge-portal/links"
    film = app_in_a_sandbox(desk)
    nothing = lambda: not any((desk.work / f"opened-{id}").exists() for id in (TALK, MAIL))
    def ask(token):
        quiet()
        desk.press(token=token)
        film.stdin.write(address + "\n")
        film.stdin.flush()
    def ends():
        return film.stdout.readline().strip()
    try:
        shell = Shell(socket_path)
        ask("press-one")
        question = shell.asked()
        said = question and (question["browser"], question["scheme"], question["token"], [(app["id"], app["source"], app["can_open"]) for app in question["apps"]])
        check("the desktop is asked, with the browser, the kind, the browser's press and every app", said == (FILM, "example", "press-one", [(TALK, "flathub", True), (MAIL, "flathub", True)]), said)
        check("and nothing starts before the answer", nothing())
        number = question["number"]
        refused = [shell.say("Answer", number=number, app=BROWSER, token="x"), shell.say("Answer", number=number + "0", app=MAIL, token="x"), shell.say("Close", number="weblink-0-1")]
        check("an app that was not listed, and another question's number, answer nothing", refused == ["BadRequest", "Gone", "Gone"] and nothing(), refused)
        checks = shell.checks
        check("the person's answer is taken", shell.say("Answer", number=number, app=MAIL, token="press-answer") == "done")
        code, got = ends(), started(desk, MAIL)
        check("the chosen app is started with the link and the token of the answering press", code == str(DONE) and got == (address, "press-answer") and nothing(), (code, got and got[1]))
        check("and the compositor was told that the link goes to it, with that token", desk.compositor.gone == [("press-answer", MAIL)], desk.compositor.gone)
        check("the desktop was asked how the screen is, before the choice was kept and before the answer", shell.checks >= checks + 2, shell.checks - checks)
        check("and the choice is kept", desk.answers.kept.get("example", {}).get("id") == MAIL, desk.answers.kept)
        check("the same number answers nothing a second time", shell.say("Answer", number=number, app=TALK) == "Gone")

        ask("press-two")
        code, got = ends(), started(desk, MAIL)
        check("the kept choice opens with no question, with the browser's press", code == str(DONE) and got == (address, "press-two") and shell.question is None, (code, got and got[1]))

        service.says["example"] = links_answer("example", place="image")
        desk.answers.kept.clear()
        desk.answers.calls.clear()
        ask("press-system")
        code, got = ends(), started(desk, TALK)
        check("the system's own app, alone, is started with no question, and nothing is kept",
              code == str(DONE) and got == (address, "press-system") and shell.question is None and "ReadLink" in desk.answers.calls and "SaveLink" not in desk.answers.calls, (code, got and got[1], desk.answers.calls))
        service.says["example"] = links_answer("example")
        ask("press-account")
        question = shell.asked()
        check("any other app, alone, is asked about", bool(question) and [app["id"] for app in question["apps"]] == [TALK] and nothing(), question)
        if question:
            shell.say("Close", number=question["number"])
        check("and a no to it opens nothing", ends() == str(CANCELED) and nothing())
        service.says["example"] = links_answer("example", ids=(TALK, MAIL))

        # A full store: a yes opens all the same, and the next question promises nothing and keeps nothing.
        desk.answers.kept.clear()
        desk.answers.is_full = True
        said = []
        for token in ("press-full", "press-full-again", "press-full-after"):
            ask(token)
            question = shell.asked()
            desk.answers.calls.clear()
            shell.say("Answer", number=question["number"], app=MAIL, token=token)
            code, got = ends(), started(desk, MAIL)
            said.append((question["kept"], code, got == (address, token), "SaveLink" in desk.answers.calls))
        desk.answers.is_full = False
        check("a full store: said to the desktop once it is known, and no choice is kept that was not promised", said == [(True, str(DONE), True, True), (False, str(DONE), True, False), (True, str(DONE), True, True)], said)

        ask("press-three")
        number = shell.asked()["number"]
        shell.say("Close", number=number)
        check("a no: canceled, nothing starts and nothing is kept", ends() == str(CANCELED) and nothing() and not desk.answers.kept)

        ask("press-four")
        shell.asked()
        shell.say("Screen", locked=True)
        check("a lock ends the question with nothing", ends() == str(CANCELED) and nothing() and not desk.answers.kept and until(lambda: shell.question is None, 2))

        shell.say("Screen", locked=False)
        ask("press-five")
        number = shell.asked()["number"]
        shell.is_locked = True
        shell.say("Answer", number=number, app=MAIL, token="press-late")
        check("a yes on a screen that says it is locked opens nothing and keeps nothing", ends() == str(CANCELED) and nothing() and not desk.answers.kept)

        shell.is_locked = False
        shell.say("Screen", locked=False)
        ask("press-six")
        shell.asked()
        shell.gone()
        check("the desktop's program goes: canceled, and nothing starts", ends() == str(CANCELED) and nothing())
        ask("press-seven")
        check("with no desktop's program: canceled", ends() == str(CANCELED) and nothing() and not desk.answers.kept)
        check("no token is in the log", not any(token in desk.log() for token in ("press-one", "press-answer", "press-six")))
    finally:
        film.kill()
        film.wait()


def shut(desk):
    """The build without `any-caller`, on a machine whose programs are in no login session."""
    path = desk.work / "run/rouge-portal/links"
    assert until(path.exists, 5), "no socket of the portal's"
    connection, answers = call(path, f"{QUESTIONS}.Watch", more=True)
    with connection:
        seen = next(answers, {})
    check("a program that is in no login session: refused", seen.get("error") == f"{QUESTIONS}.NotAllowed", seen)


STEPS = [opens, limits, own, *SAID, through, asked, shut, whole]


def run(step, program, front_end, target):
    before = len(failures)
    with tempfile.TemporaryDirectory(prefix="rouge-portal-check-") as work:
        desk = Desk(Path(work).resolve(), program, front_end if step in (through, asked, whole) else None, step is not whole)
        try:
            step(desk, *([target] if step is whole else []))
        except Exception as error:
            place = traceback.extract_tb(error.__traceback__)[-1]
            check(f"the step ran to its end ({type(error).__name__}: {error}, line {place.lineno})", False)
        finally:
            desk.bus.close()
        log = desk.log() if desk.bus.log.exists() else ""
        check("nothing of an address is in the log", MARKER not in log)
        check("nothing in the log panicked", "panicked" not in log)
        if len(failures) > before:
            print("the programs' log\n" + log[-3000:], flush=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--program", required=True, type=Path)
    parser.add_argument("--only", action="append", choices=[step.__name__ for step in STEPS])
    parser.add_argument("--no-front-end", action="store_true")
    parser.add_argument("--compositor", type=Path)
    parser.add_argument("--any-caller", type=Path)
    options = parser.parse_args()
    front_end = None if options.no_front_end else next((path for path in FRONT_ENDS if os.access(path, os.X_OK)), None)
    if not front_end and not options.no_front_end:
        sys.exit("no xdg-desktop-portal here (--no-front-end if that is known)")
    for step in STEPS:
        if (options.only and step.__name__ not in options.only) or (step in (through, whole) and not front_end) or (step is whole and not options.compositor):
            continue
        if step in (asked, shut) and not (options.any_caller and front_end):
            print(f"\nNOT RUN: {step.__name__}", flush=True)
            continue
        print(f"\n{step.__name__}", flush=True)
        program = options.any_caller if step is asked else options.program
        print(f"      {timed(lambda: run(step, program.resolve(), front_end, options.compositor and options.compositor.resolve())):.1f} s", flush=True)
    print(f"\n{len(failures)} failed: {'; '.join(failures)}" if failures else "\nall passed", flush=True)
    sys.exit(bool(failures))


if __name__ == "__main__":
    main()
