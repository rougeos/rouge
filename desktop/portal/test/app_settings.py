#!/usr/bin/env python3
"""The check of `com.rougeos.AppSettings`, an app's call for its own page of Settings (src/app_settings.rs,
D578): the built program on a private bus, a stand-in for the compositor that has only `rouge_press_v1`,
one for Settings and one for rouge-apps' `SettingsPages`, and **real callers**: apps in a real Flatpak sandbox, with Flatpak's own proxy
between them and the bus, and programs in no sandbox, in units of the person's service manager.

    python3 -I test/app_settings.py --program target/checked/rouge-portal

Needs a login session with the person's service manager, flatpak with the runtime
org.freedesktop.Platform//24.08 in the installation that `FLATPAK_USER_DIR` names, xdg-dbus-proxy, GLib's
gdbus and Python module, and a dbus-daemon that gives a descriptor of a caller's process
(newer-bus.sh). It installs three apps of its own in that installation and removes them.
"""
import argparse, json, os, platform, re, shlex, socket, subprocess, sys, tempfile, threading, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
sys.path.append(str(Path(__file__).resolve().parents[3] / "kit/tests/lib"))
from check import SETTINGS as PORTAL_SETTINGS, Bus, Gio, GLib, check, failures, until  # noqa: E402
from press_compositor import Compositor  # noqa: E402

NAME, PATH = "com.rougeos.AppSettings", "/com/rougeos/AppSettings"
FILM, MUTE, OTHER = "org.example.Film", "org.example.Mute", "org.example.Talk"
# An id with a hyphen, which Flatpak writes `\x2d` in the scope's name.
TWO = "org.example.Two-Words"
# (The version can be another for a machine that has another installed.)
RUNTIME = f"org.freedesktop.Platform/{platform.machine()}/{os.environ.get('ROUGE_CHECK_RUNTIME', '24.08')}"
SESSION = f"/run/user/{os.getuid()}"


class Settings:
    """A stand-in for Settings: its name, and `Open`, each call written down."""

    def __init__(self, bus):
        self.opened, self.loop = [], GLib.MainContext()
        # Seconds before an answer; and whether it leaves the bus in place of answering.
        self.delay, self.is_lost = 0, False
        self.bus = bus
        node = Gio.DBusNodeInfo.new_for_xml('<node><interface name="org.freedesktop.Application"><method name="Open">'
                                            '<arg type="as" direction="in"/><arg type="a{sv}" direction="in"/></method></interface></node>')
        def answer(*call):
            self.opened.append(call[5].unpack())
            if self.is_lost:
                call[0].close_sync(None)
                return
            time.sleep(self.delay)
            call[-1].return_value(None)
        def serve(connection, loop):
            loop.push_thread_default()
            connection.register_object("/com/rougeos/Settings", node.interfaces[0], answer, None, None)
            while not connection.is_closed():
                loop.iteration(True)
        def begin():
            self.connection, self.loop = bus.connect(), GLib.MainContext()
            self.connection.set_exit_on_close(False)
            threading.Thread(target=serve, args=(self.connection, self.loop), daemon=True).start()
        self.begin = begin
        begin()

    def name(self, is_owned):
        method, arguments = ("RequestName", GLib.Variant("(su)", ("com.rougeos.Settings", 4))) if is_owned else ("ReleaseName", GLib.Variant("(s)", ("com.rougeos.Settings",)))
        self.connection.call_sync("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", method, arguments, None, 0, 5000, None)


class Apps:
    """rouge-apps' socket, with `SettingsPages` alone, as os/docs/apps-service.md has it. `has`: by app,
    the rows of its page, or a word for why its description cannot be used, or the page's fields as
    they are sent. `says`: an answer to give in place of that. `asked`: how often it was asked.
    `delay`: seconds before it answers."""

    def __init__(self, path):
        path.parent.mkdir()
        self.has, self.says, self.asked, self.delay = {}, None, 0, 0
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(str(path))
        self.listener.listen()
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            connection, _ = self.listener.accept()
            data = b""
            while b"\0" not in data and (more := connection.recv(4096)):
                data += more
            assert json.loads(data.split(b"\0")[0])["method"] == "com.rougeos.Apps.SettingsPages"
            self.asked += 1
            time.sleep(self.delay)
            described = lambda rows: {"version": 1, "groups": [{"id": "g", "rows": [{"id": row, "kind": "switch", "label": {"en": "A"}} for row in rows]}]}
            fields = lambda rows: rows if isinstance(rows, dict) else {"unusable": rows} if isinstance(rows, str) else {"description": described(rows)}
            pages = [{"id": id, "commit": "c", "place": "image", **fields(rows)} for id, rows in self.has.items()]
            connection.sendall(json.dumps(self.says or {"parameters": {"pages": pages}}).encode() + b"\0")
            connection.close()


def asked_by(row, options="@a{sv} {}"):
    return ["gdbus", "call", "--session", "--timeout", "20", "--dest", NAME, "--object-path", PATH, "--method", f"{NAME}.Open", f"'{row}'", options]


def result(process):
    """What a call came to: "" where it was answered, else the error's name."""
    out, err = process.communicate(timeout=60)
    if process.returncode == 0:
        return ""
    found = re.search(r"(com\.rougeos\.AppSettings\.\w+|org\.freedesktop\.DBus\.Error\.\w+)", err)
    return found.group(1) if found else err.strip() or out


def start(command, address, **more):
    """A program of the person's, whose session bus is the check's."""
    environment = {**os.environ, "DBUS_SESSION_BUS_ADDRESS": address, "XDG_RUNTIME_DIR": SESSION, **more}
    return subprocess.Popen(command, env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)


def in_unit(unit, command, address):
    """`command` in a service of the person's manager, as the desktop starts an app."""
    return start(["systemd-run", "--user", "--quiet", "--collect", "--pipe", "--wait", f"--unit={unit}",
                  f"--setenv=DBUS_SESSION_BUS_ADDRESS={address}", f"--setenv=FLATPAK_USER_DIR={os.environ['FLATPAK_USER_DIR']}", *command], f"unix:path={SESSION}/bus")


def sandbox(id, row, options="@a{sv} {}", before=""):
    """The command of one start of the app `id` that calls, after `before`."""
    # (The check's stand-in for the document portal mounts nothing.)
    return ["flatpak", "run", "--no-documents-portal", "--command=sh", id, "-c", f"{before}{shlex.join(asked_by(row, options))}"]


def twice(id):
    """One start of the app `id` that calls, and calls again at once."""
    return ["flatpak", "run", "--no-documents-portal", "--command=sh", id, "-c", f"{shlex.join(asked_by(''))}; {shlex.join(asked_by(''))}"]


def named_in(process):
    """The errors that the calls of `process` came to, each by its name."""
    out, err = process.communicate(timeout=60)
    return re.findall(r"com\.rougeos\.AppSettings\.\w+", err)


def build(work, id, talks):
    """An app with nothing in it but its metadata, which runs the runtime's own shell."""
    app = work / id
    (app / "files").mkdir(parents=True)
    (app / "export").mkdir()
    policy = f"\n[Session Bus Policy]\n{NAME}=talk\n" if talks else ""
    (app / "metadata").write_text(f"[Application]\nname={id}\nruntime={RUNTIME}\ncommand=sh\n{policy}")
    subprocess.run(["flatpak", "build-export", "--disable-sandbox", str(work / "repo"), str(app)], check=True, stdout=subprocess.DEVNULL)


def proxies():
    """The control group of each proxy that Flatpak has running."""
    groups = []
    for process in Path("/proc").iterdir():
        try:
            if process.name.isdigit() and (process / "comm").read_text().strip() == "xdg-dbus-proxy":
                groups.append((process / "cgroup").read_text().strip())
        except OSError:
            pass
    return groups


def quiet():
    """Past the time for which an app that asked without a press is refused at once."""
    time.sleep(0.6)


def steps(work, bus, compositor, settings, apps):
    address = bus.address
    apps.has = {FILM: ["text-size", "one", "two"], MUTE: [], "com.rougeos.Files": []}
    apps.has[OTHER] = []
    apps.has[TWO] = []

    def call(command, press=FILM, token="press-1", **how):
        quiet()
        compositor.asked.clear()
        compositor.pressed.clear()
        settings.opened.clear()
        if press:
            compositor.pressed[press] = token
        got = result(start(command, address, **how))
        return got, [uris for uris, _ in settings.opened]

    def page(app, row=""):
        return [[f"rouge-settings:apps?app={app}" + (f"&row={row}" if row else "")]]

    print("\nsandbox", flush=True)
    got = call(sandbox(FILM, "text-size"))
    check("an app in a sandbox, after a press: Settings gets its own page and row", got == ("", page(FILM, "text-size")), got)
    check("the compositor was asked for that app", compositor.asked == [FILM], compositor.asked)
    data = settings.opened[0][1] if settings.opened else {}
    check("and Settings is given the press's token", data == {"activation-token": "press-1", "desktop-startup-id": "press-1"}, data)
    got = call(sandbox(FILM, "", f"{{'app': <'{OTHER}'>}}"), press=FILM)
    check("a name that it writes is not looked at: its own page", got == ("", page(FILM)) and compositor.asked == [FILM], (got, compositor.asked))
    got = call(sandbox(FILM, "", f"{{'app': <'{OTHER}'>, 'activation_token': <'made-up'>}}"), press=OTHER)
    check("nor for the press: with another app's press alone, nothing", got == (f"{NAME}.NoPress", []), got)
    got = call(sandbox(FILM, "", "{'activation_token': <'made-up'>}"), press=None)
    check("without a press, nothing, whatever token it brings", got == (f"{NAME}.NoPress", []), got)
    for what, row in (("a row that is none", "Not/A&row"), ("a row that its page does not have", "colour")):
        got = call(sandbox(FILM, row))
        check(f"{what} is left out, and the page opens", got == ("", page(FILM)), got)
    rows = apps.has.pop(FILM)
    got = call(sandbox(FILM, "text-size"))
    check("an app with no settings is refused, after a press too, and the press is not used", got == (f"{NAME}.Refused", []) and compositor.asked == [] and FILM in compositor.pressed, (got, compositor.asked))
    apps.has[FILM] = "too_large"
    got = call(sandbox(FILM, ""))
    check("and so is one whose description cannot be used", got == (f"{NAME}.Refused", []) and compositor.asked == [], (got, compositor.asked))
    apps.has[FILM] = rows
    # An image without `SettingsPages`.
    apps.says = {"error": "org.varlink.service.MethodNotFound", "parameters": {}}
    got = call(sandbox(FILM, ""))
    check("and so is every app while it cannot be told which have settings", got == (f"{NAME}.Refused", []) and compositor.asked == [], (got, compositor.asked))
    check("which the log says, in one line however often it is asked", call(sandbox(FILM, ""))[0] == f"{NAME}.Refused" and bus.log.read_text().count("does not say which apps have them") == 1, bus.log.read_text()[-500:])
    apps.says = None
    got = call(sandbox(MUTE, ""), press=MUTE)
    check("an app whose package does not ask for the call does not reach it", got[0].startswith("org.freedesktop.DBus.Error.") and got[1] == [] and compositor.asked == [], (got, compositor.asked))

    # How the desktop starts an app: a service of the person's manager that runs `flatpak run`.
    quiet()
    compositor.asked.clear()
    compositor.pressed[FILM] = "press-2"
    settings.opened.clear()
    got = result(in_unit(f"app-{FILM}@7.service", sandbox(FILM, ""), address))
    check("started by a unit as the desktop starts it: still known by its own scope", got == "" and [uris for uris, _ in settings.opened] == page(FILM), (got, settings.opened))

    # Two starts of one app at once: each has a proxy of its own in a scope of its own.
    quiet()
    compositor.pressed[FILM] = "press-3"
    settings.opened.clear()
    first = start(sandbox(FILM, "one", before="sleep 6; "), address)
    until(lambda: len(proxies()) >= 1, 15)
    second = start(sandbox(FILM, "two", before="sleep 2; "), address)
    until(lambda: len(proxies()) >= 2, 15)
    groups = proxies()
    print("      the proxies' control groups: " + "; ".join(groups), flush=True)
    check("each start's proxy is in a scope of the app's own", len(groups) == 2 and len(set(groups)) == 2 and all(re.search(rf"/app-flatpak-{re.escape(FILM)}-\d+\.scope$", group) for group in groups), groups)
    got = result(second)
    compositor.pressed[FILM] = "press-4"
    other = result(first)
    check("two starts of one app at once: both open its page", (got, other) == ("", "") and [uris for uris, _ in settings.opened] == page(FILM, "two") + page(FILM, "one"), (got, other, settings.opened))

    print("\nno sandbox", flush=True)
    got = call(asked_by("", f"{{'app': <'{OTHER}'>}}"), press=None)
    check("a program in no sandbox and no app's unit is believed, with no press asked", got == ("", page(OTHER)) and compositor.asked == [], (got, compositor.asked))
    got = call(asked_by(""), press=None)
    check("and one that names no app is refused", got == (f"{NAME}.Refused", []), got)
    got = call(asked_by("", "{'app': <'not an id&row=x'>}"), press=None)
    check("as is a name that is no app's id", got == (f"{NAME}.Refused", []), got)
    quiet()
    settings.opened.clear()
    got = result(in_unit("app-com.rougeos.Files@3.service", asked_by(""), address))
    check("an app of ours that names nothing is known by its unit", got == "" and [uris for uris, _ in settings.opened] == page("com.rougeos.Files"), (got, settings.opened))
    quiet()
    settings.opened.clear()
    got = result(in_unit("app-com.rougeos.Files@4.service", asked_by("", f"{{'app': <'{OTHER}'>}}"), address))
    check("a program in an app's unit that names itself is that app, not the unit's", got == "" and [uris for uris, _ in settings.opened] == page(OTHER), (got, settings.opened))

    # A sandbox that has no scope of an app's: the proxy by itself, in this check's own group.
    socket = work / "proxy-of-nobody"
    proxy = subprocess.Popen(["xdg-dbus-proxy", address, str(socket), "--filter", f"--talk={NAME}"])
    until(socket.exists, 5)
    quiet()
    settings.opened.clear()
    got = result(start(asked_by("", f"{{'app': <'{OTHER}'>}}"), f"unix:path={socket}"))
    proxy.kill()
    proxy.wait()
    check("a bus proxy in no app's scope is refused, with its word about who it is", got == f"{NAME}.Refused" and settings.opened == [], (got, settings.opened))

    got = call(asked_by("", "{'app': <'org.example.None'>}"), press=None)
    check("a program in no sandbox is refused for an app with no settings", got == (f"{NAME}.Refused", []), got)
    settings.name(False)
    got = call(asked_by("", f"{{'app': <'{OTHER}'>}}"), press=None)
    check("with no Settings the caller is told, and nothing opens", got == (f"{NAME}.Unavailable", []), got)
    settings.name(True)

    print("\nthe ids", flush=True)
    got = call(sandbox(TWO, ""), press=TWO)
    check("an app with a hyphen in its id is known by its scope as Flatpak writes it", got == ("", page(TWO)), got)
    got = call(asked_by("", "{'app': <'org.example'>}"), press=None)
    check("an id of two parts is no app's that can be installed", got == (f"{NAME}.Refused", []), got)

    print("\nlimits", flush=True)
    rows = apps.has.pop(FILM)
    quiet()
    apps.asked = 0
    got = named_in(start(twice(FILM), address))
    check("an app with no settings that asks again at once is refused, and rouge-apps is not asked again", got == [f"{NAME}.Refused"] * 2 and apps.asked == 1, (got, apps.asked))
    apps.has[FILM] = rows
    # One connection, two calls at once, for two apps: the second is not taken up.
    quiet()
    apps.delay = 1
    settings.opened.clear()
    one, results = bus.connect(), {}
    context = GLib.MainContext()
    context.push_thread_default()
    def done(connection, answer, which):
        try:
            connection.call_finish(answer)
            results[which] = ""
        except GLib.Error as error:
            results[which] = Gio.DBusError.get_remote_error(error)
    for which, app in (("first", OTHER), ("second", FILM)):
        one.call(NAME, PATH, NAME, "Open", GLib.Variant("(sa{sv})", ("", {"app": GLib.Variant("s", app)})), None, 0, 20000, None, done, which)
    until(lambda: (context.iteration(False), len(results) == 2)[1], 20)
    context.pop_thread_default()
    apps.delay = 0
    check("one connection has one call under way", results == {"first": "", "second": f"{NAME}.NoAnswer"} and [uris for uris, _ in settings.opened] == page(OTHER), (results, settings.opened))

    print("\nthe answer of rouge-apps", flush=True)
    good = dict(apps.has)
    for what, other in (("that cannot be read", {"description": {"version": 1, "groups": 7}}), ("of a newer shape", {"description": {"version": 2, "sections": []}})):
        apps.has = {**good, OTHER: other}
        got = call(sandbox(FILM, "text-size"))
        check(f"another app's page {what} refuses nobody else", got == ("", page(FILM, "text-size")), got)
    apps.has = good
    described = {"version": 1, "groups": []}
    apps.has = {**good, FILM: {"unusable": "too_large", "description": described}}
    got = call(sandbox(FILM, ""))
    check("a page that says it is unusable gives no settings, whatever else it holds", got == (f"{NAME}.Refused", []), got)
    apps.has = good
    entry = {"id": FILM, "commit": "c", "place": "image", "description": described}
    apps.says = {"parameters": {"pages": [entry, entry]}}
    got = call(sandbox(FILM, ""))
    check("an id that is there twice gives no settings", got == (f"{NAME}.Refused", []), got)
    said = lambda: bus.log.read_text().count("does not say which apps have them")
    before = said()
    apps.says = {"error": "org.varlink.service.MethodNotFound", "parameters": {}}
    call(sandbox(FILM, ""))
    check("and after a good answer the log says it again", said() == before + 1, (before, said()))
    apps.says = None

    print("\nwhat fails", flush=True)
    compositor.is_stuck = True
    quiet()
    compositor.asked.clear()
    got = named_in(start(twice(FILM), address))
    check("a compositor that does not answer is not taken for no press, and the app is not kept out", got == [f"{NAME}.Unavailable"] * 2 and compositor.asked == [FILM, FILM], (got, compositor.asked))
    compositor.is_stuck = False
    settings.delay = 4
    quiet()
    compositor.pressed[FILM] = "press-5"
    settings.opened.clear()
    first = start(sandbox(FILM, "one"), address)
    until(lambda: len(settings.opened) == 1, 20)
    compositor.pressed[FILM] = "press-6"
    second = result(start(sandbox(FILM, "two"), address))
    check("a second press while Settings starts is answered as unconfirmed, not as refused", (second, result(first)) == (f"{NAME}.NoAnswer", ""), second)
    settings.delay = 0
    settings.is_lost = True
    got = call(asked_by("", f"{{'app': <'{OTHER}'>}}"), press=None)
    check("where Settings has the link and its answer is lost, the caller is not told that nothing opened", got == (f"{NAME}.NoAnswer", page(OTHER)), got)
    settings.is_lost = False
    settings.begin()
    settings.name(True)

    print("\nthe name", flush=True)
    def dbus(method, signature, *arguments):
        return bus.connection.call_sync("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", method, GLib.Variant(signature, arguments), None, 0, 5000, None).unpack()[0]
    # (2: take it from its owner, 4: do not wait in line.)
    taken = dbus("RequestName", "(su)", NAME, 2 | 4)
    check("another that asks for the name, in the owner's place, is not given it", taken == 3, taken)
    bus.stop()
    got = result(start(asked_by("", f"{{'app': <'{OTHER}'>}}"), address))
    check("with the program gone, a call starts nothing by the name", got == "org.freedesktop.DBus.Error.ServiceUnknown" and not bus.is_running(), got)
    taken = dbus("RequestName", "(su)", NAME, 4)
    served = bus.read_all()
    owner = dbus("GetNameOwner", "(s)", NAME)
    check("where another holds the name first, the program runs on without it and the holder keeps it", taken == 1 and served and bus.is_running() and owner == bus.connection.get_unique_name(), (taken, owner))
    dbus("ReleaseName", "(s)", NAME)
    until(lambda: dbus("NameHasOwner", "(s)", NAME), 5)
    got = call(asked_by("", f"{{'app': <'{OTHER}'>}}"), press=None)
    check("when the holder lets go, the program has the name, and answers", got == ("", page(OTHER)) and bus.is_running(), got)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--program", required=True, type=Path)
    program = parser.parse_args().program.resolve()
    with tempfile.TemporaryDirectory(prefix="rouge-app-settings-") as folder:
        work = Path(folder).resolve()
        for id, talks in ((FILM, True), (MUTE, False), (TWO, True)):
            build(work, id, talks)
        subprocess.run(["flatpak", "--user", "remote-add", "--no-gpg-verify", "rouge-check", str(work / "repo")], check=True)
        try:
            subprocess.run(["flatpak", "--user", "install", "--noninteractive", "rouge-check", FILM, MUTE, TWO], check=True, stdout=subprocess.DEVNULL)
            (work / "home").mkdir()
            bus = Bus(work, f"env WAYLAND_DISPLAY=wayland-t {program}", None, (PORTAL_SETTINGS,))
            try:
                compositor = Compositor(work / "run/wayland-t")
                settings = Settings(bus)
                settings.name(True)
                apps = Apps(work / "run/rouge-apps/apps")
                bus.read_all()
                steps(work, bus, compositor, settings, apps)
            finally:
                if failures:
                    print("--- the log ---\n" + bus.log.read_text()[-4000:], flush=True)
                bus.close()
        finally:
            subprocess.run(["flatpak", "--user", "uninstall", "--noninteractive", FILM, MUTE, TWO], check=False, stdout=subprocess.DEVNULL)
            subprocess.run(["flatpak", "--user", "remote-delete", "--force", "rouge-check"], check=False)
    print(f"\n{'FAIL' if failures else 'PASS'}: {len(failures)} of the checks failed", flush=True)
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
