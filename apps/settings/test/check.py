"""Exercise Settings in Kit's headless Linux session with a disposable account and app permissions."""
from base64 import b64encode
import json
import os
from pathlib import Path
import select
import socket
import subprocess
import sys
import tempfile

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
BUILD = KIT.parent / "build"
sys.path.insert(0, str(KIT / "packages/components/test"))
sys.path.insert(0, str(KIT / "tests/lib"))
from checks import check, failures
from driving import click, key, typed, wait_for
from kitapp import App, CLI, NODE, find, run_folder, window_rect
from password import PLAIN, scan
from reading import node, bounds

FIELDS = {"current": "Current Password", "new": "New Password", "repeat": "Repeat New Password"}
PREFIX = "settings-password-"
# Made-up words, typed only in the disposable fixture. Keep diagnostics to state names.
CURRENT, NEW, OTHER = "hgptxkqjfrsl", "zqyvbphtjmks", "fmkqwxvpdnrt"
WRONG = b'{"error":"com.rougeos.Accounts.Refused","parameters":{"reason":"wrong"}}\0'


def reading(family, source, value):
    return {"lines": [
        {"family": family, "protocol": 1},
        {"source": source, "state": "noService" if value is None else "value", "value": value},
    ], "then": "wait"}


def computer_readings():
    """A computer in English whose clock is Zurich's."""
    def answered(value):
        return {"state": "value", "value": {"inForce": value, "kept": {"kind": "answered", "value": value}}}

    return {"lines": [
        {"family": "computer", "protocol": 1},
        {"source": "computer.keyboard", "state": "noService", "value": None},
        {"source": "computer.language", **answered("en_US.UTF-8")},
        {"source": "computer.timeZone", **answered("Europe/Zurich")},
    ], "then": "wait"}


def expect(app, name, item, label):
    def actual():
        words = node(app, "settings-" + item).get("label")
        if words and (item == "sound-device-detail" or item == "language-own-value"):
            # Kit isolates a name put into a text with two invisible direction marks.
            return words.removeprefix("\u2068").removesuffix("\u2069")
        return words

    check("settings." + name, wait_for(lambda: actual() == label, tries=40), actual())


def capture(app, name):
    folder = BUILD / "ci-logs" / "settings"
    folder.mkdir(parents=True, exist_ok=True)
    app.inspect.idle(5)
    app.inspect.present()
    app.inspect.snapshot(str(folder / f"{name}.png"))
    (folder / f"{name}.json").write_text(json.dumps(app.tree(), indent=2))


def open_password(app):
    """The password page, a step in from the account."""
    click(app, "settings-area-account")
    click(app, "settings-password-open")


def launch(home, desktop, accounts_socket=None, *, device=None, language="en", page=None, battery=None, session=None):
    data = home / "apps" / "com.rougeos.Settings" / "data"
    reserved = data.parent / "reserved"
    for folder in (data, reserved):
        folder.mkdir(mode=0o700, parents=True, exist_ok=True)
    plan = home / "readings.json"
    if device is None:
        device = {"name": "Speakers"}
    plan.write_text(json.dumps({
        "keyboard": reading("keyboard", "keyboard.settings", {
            "methods": [{"typing": "korean"}, {"layout": "fr"}, {"typing": "pinyin"}],
        } if desktop else None),
        "computer": computer_readings() if session else reading("computer", "computer.keyboard", None),
        "reopen": reading("reopen", "reopen.settings", {} if desktop else None),
        "appearance": reading("appearance", "appearance.settings", {} if desktop else None),
        "wallpaper": reading("wallpaper", "wallpaper.settings", {} if desktop else None),
        "power": reading("power", "power.battery", battery or ({"isPresent": False} if desktop else None)),
        "sound": reading("sound", "sound.output", {
            "isPresent": True, "volume": 0.4, "isMuted": False, **device,
        } if desktop else None),
    }))
    bundle = BUILD / "settings-password/app.mjs" if accounts_socket else APP / "dist/app.mjs"
    # A link exercises the real single-instance path on the test session’s bus.
    args = ("--uris", "rouge-settings:" + page) if page else ()
    return App(bundle=str(bundle), cwd=APP, size=None, args=args, env={
        **({"KIT_NEW_INSTANCE": None} if page else {}),
        "HOME": str(home), "XDG_DATA_HOME": str(data), "KIT_LANG": language,
        "KIT_APP_ID": data.parent.name, "ROUGE_RESERVED_DIR": str(reserved),
        "KIT_SYSTEM_HELPER": str(KIT / "packages/system/test/fakeHelper.mjs"),
        "FAKE_HELPER_PLAN": str(plan), "FAKE_HELPER_LOG": str(home / "readings.log"),
        "KIT_TEST_PASSWORD_SOCKET": accounts_socket,
        "XDG_CURRENT_DESKTOP": None,  # Standalone test session without the system accounts service.
        **(session or {}),
    })


def exercise(home, desktop):
    # A missing service cannot tell us that the machine has no battery.
    app = launch(home, desktop)
    try:
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        if not desktop:
            rect = window_rect(app.p.pid)
            check("settings.size", rect and [rect["width"], rect["height"]] == [980, 680], rect)
            # With no saved place the window opens on the account.
            expect(app, "first-place", "header-title", "Account")
            click(app, "settings-area-power")
            expect(app, "no-power", "battery-status-label", "Battery service unavailable")
            expect(app, "unknown-hardware", "header-title", "Battery")
            capture(app, "unavailable")
            open_password(app)
            expect(app, "no-accounts", "password-status-label", "Accounts service unavailable")
            check("settings.no-password-form", not node(app, PREFIX + "submit"), "no service")
            click(app, "settings-area-apps")
            expect(app, "no-reopen-service", "header-title", "Apps")
            click(app, "settings-area-appearance")
            expect(app, "no-appearance", "appearance-status-label", "Appearance settings unavailable")
            click(app, "settings-area-sound")
            expect(app, "sound", "header-title", "Sound")
            expect(app, "no-sound", "sound-status-label", "Sound service unavailable")
            controls = [key for key in ("settings-sound-volume-knob", "settings-sound-mute") if node(app, key)]
            check("settings.no-controls", not controls, controls)
        else:
            expect(app, "reopen", "header-title", "Sound")
            expect(app, "level", "sound-volume-row-value", "40%")
            for key in ("settings-sound-volume-knob", "settings-sound-mute"):
                bounds = wait_for(lambda: node(app, key).get("bounds"), tries=40)
                check(key, bounds and min(bounds[2:]) > 0, bounds)
            capture(app, "sound")
            click(app, "settings-area-apps")
            expect(app, "general", "header-title", "Apps")
            expect(app, "general.reopen", "reopen", "Open Apps Again When You Sign In")
            capture(app, "general")
            click(app, "settings-area-power")
            expect(app, "desktop", "header-title", "Power")
            expect(app, "no-battery", "battery-status-label", "No battery detected")
            capture(app, "power")
    finally:
        app.stop()


def appearance(home):
    app = launch(home, desktop=True)
    mode, accent, picture = "settings-appearance-mode-", "settings-appearance-accent-", "settings-wallpaper-"

    def chosen(name, item):
        check("settings." + name, wait_for(lambda: "selected" in node(app, item).get("states", []), tries=40),
              node(app, item).get("states"))

    try:
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        click(app, "settings-area-appearance")
        expect(app, "appearance.title", "header-title", "Appearance")
        chosen("appearance.automatic", mode + "auto")
        names = [node(app, mode + one).get("label") for one in ("auto", "light", "dark")]
        check("settings.appearance.names", names == ["Automatic", "Light", "Dark"], names)
        capture(app, "appearance-theme")
        click(app, mode + "dark")
        chosen("appearance.dark", mode + "dark")
        # The keys: an arrow moves along the row, Return chooses.
        app.action(mode + "dark", "focus")
        key("Left")
        key("Return")
        chosen("appearance.keys", mode + "light")
        click(app, accent + "teal")
        chosen("appearance.accent", accent + "teal")
        app.action(accent + "teal", "focus")
        key("Right")
        key("space")
        chosen("appearance.accent-keys", accent + "green")
        click(app, "settings-appearance-match")
        check("settings.appearance.match", wait_for(lambda: "checked" in node(app, "settings-appearance-match").get("states", [])),
              node(app, "settings-appearance-match").get("states"))
        click(app, "settings-tabs-wallpaper")
        chosen("wallpaper.gradient", picture + "gradient")
        click(app, picture + "Glacier")
        chosen("wallpaper.glacier", picture + "Glacier")
        capture(app, "appearance-wallpaper")
        # The row scrolls to the picture the keys reach.
        app.action(picture + "Glacier", "focus")
        for _ in range(4):
            key("Right")
        key("Return")
        chosen("wallpaper.keys", picture + "gradient")
        app.inspect.call("resize", width=720, height=480)
        check("settings.wallpaper.minimum", wait_for(lambda: app.inspect.call("layout")["window"] == [720, 480]),
              app.inspect.call("layout")["window"])
        capture(app, "appearance-wallpaper-small")
        click(app, "settings-tabs-theme")
        # Not which one is chosen: the stand-in forgets what was written once no page watches it.
        check("settings.appearance.theme-small", wait_for(lambda: all(
            (box := bounds(app, mode + one)) and box[0] + box[2] <= 720 for one in ("auto", "light", "dark")), tries=40),
              [bounds(app, mode + one) for one in ("auto", "light", "dark")])
        capture(app, "appearance-theme-small")
    finally:
        app.stop()


def status_menus(home):
    # A previous visit saved Power. The first link must override it.
    app = launch(home, desktop=True, page="wifi")
    try:
        app.wait_first_frame()
        app.wait_sockets()
        expect(app, "wifi.first", "header-title", "Network")
        expect(app, "wifi.unavailable", "wifi-status-label", "Network service unavailable")
        capture(app, "wifi")
        env = {k: v for k, v in os.environ.items() if k != "KIT_NEW_INSTANCE"}
        # The link's page, its area in the sidebar, and the title over it.
        for page, area, title in (("wifi", "network", "Network"), ("bluetooth", "devices", "Devices"),
                                  ("keyboard", "input", "Keyboard & Mouse"), ("battery", "power", "Power"),
                                  ("sound", "sound", "Sound")):
            click(app, "settings-search")
            typed("password")
            check(f"settings.{page}.filtered", wait_for(lambda: not node(app, "settings-area-" + area)), page)
            again = subprocess.run([NODE, CLI, "start", "--bundle", "dist/app.mjs", "--uris", "rouge-settings:" + page],
                                   cwd=APP, env=env, capture_output=True, text=True, timeout=10)
            check(f"settings.{page}.delivered", again.returncode == 0, again.stderr)
            expect(app, page + ".existing", "header-title", title)
            check(f"settings.{page}.visible", wait_for(lambda: node(app, "settings-area-" + area)
                  and not node(app, "settings-search").get("value")), page)
            if page == "bluetooth":
                expect(app, "bluetooth.unavailable", "bluetooth-status-label", "Bluetooth service unavailable")
                capture(app, "bluetooth")
            if page == "keyboard":
                expect(app, "keyboard.korean", "keyboard-korean-label", "Korean")
                expect(app, "keyboard.pinyin", "keyboard-pinyin-label", "Pinyin")
                expect(app, "keyboard.shortcut", "keyboard-key-value", "Control-Space")
                capture(app, "keyboard")
    finally:
        app.stop()


def places(home):
    """Tabs by pointer and by keys, Back and Forward, and the place kept over a restart."""
    home.mkdir(mode=0o700)
    battery = {"isPresent": True, "percentage": 72, "state": "discharging", "health": 93, "chargeCycles": 124}

    def shows(name, there, gone):
        def matches():
            return bool(node(app, "settings-" + there)) and not node(app, "settings-" + gone)

        check("settings.places." + name, wait_for(matches, tries=40), {"wanted": there, "gone": gone})

    app = launch(home, desktop=True, battery=battery)
    try:
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        click(app, "settings-area-sound")
        expect(app, "places.sound", "header-title", "Sound")
        check("settings.places.one-part-no-tabs", not node(app, "settings-tabs"), "Sound")
        click(app, "settings-area-power")
        shows("usage", "battery-status-label", "battery-health-label")
        click(app, "settings-tabs-health")
        shows("pointer", "battery-health-label", "battery-status-label")
        # The keyboard is on the pressed tab: an arrow goes to the next, Space chooses it.
        app.action("settings-tabs-health", "focus")
        key("Right")
        key("space")
        shows("keys", "sleep-status-label", "battery-health-label")
        capture(app, "places-sleep")
        # A tab takes no step of its own: Back leaves the area.
        click(app, "settings-nav-back")
        expect(app, "places.back", "header-title", "Sound")
        click(app, "settings-nav-forward")
        expect(app, "places.forward", "header-title", "Battery")
        shows("forward-tab", "sleep-status-label", "battery-status-label")
        app.inspect.idle(5)
    finally:
        app.stop()
    app = launch(home, desktop=True, battery=battery)
    try:
        app.wait_first_frame()
        app.wait_sockets()
        expect(app, "places.restart", "header-title", "Battery")
        shows("restart-tab", "sleep-status-label", "battery-status-label")
        app.inspect.call("resize", width=720, height=480)
        check("settings.places.minimum", wait_for(lambda: app.inspect.call("layout")["window"] == [720, 480]),
              app.inspect.call("layout")["window"])
        capture(app, "places-small")
    finally:
        app.stop()


def sound_names(home):
    for case, language, device, label in (
        ("numbered", "de", {"name": "Headphones 2", "kind": "headphones", "number": 2}, "Kopfhörer 2"),
        ("named", "de", {"name": "Speakers"}, "Speakers"),
        ("future", "de", {"name": "Rear Panel 2", "kind": "future", "number": 2}, "Rear Panel 2"),
        ("unnamed", "en", {}, "Device name unknown"),
    ):
        app = launch(home, desktop=True, device=device, language=language)
        try:
            app.wait_first_frame()
            app.wait_sockets()
            app.inspect.idle(5)
            click(app, "settings-area-sound")
            expect(app, "sound." + case, "sound-device-detail", label)
        finally:
            app.stop()


def language_time(home, listener):
    """Language & Time over a made-up account and image, with no service to save anything."""
    home.mkdir(mode=0o700)
    for name in ("de_CH.utf8", "en_US.utf8", "fr_FR.utf8", "ko_KR.utf8"):
        (home / "locales" / name).mkdir(parents=True)
        (home / "locales" / name / "LC_CTYPE").touch()
    (home / "accounts.json").write_text(json.dumps({"version": 1, "complete": True, "accounts": [{
        "account": "test-account", "name": "tester", "own": True, "signed_in": True, "revision": 3,
        "display_name": "Tester", "administrator": False, "may": ["change"],
        "language": "de_CH.UTF-8", "more_languages": ["ko_KR.UTF-8"],
    }]}))
    # What this made-up sign-in set.
    session = {"LANG": "en_US.UTF-8", "LANGUAGE": None, "PANGO_LANGUAGE": None, "LC_TIME": None}
    row = "settings-language-"
    change, dialog = row + "region-change", row + "dialog"
    for language in ("en", "de", "ko"):
        app = launch(home, desktop=True, accounts_socket=listener.getsockname(), language=language, session=session)
        try:
            app.wait_first_frame()
            app.wait_sockets()
            app.inspect.idle(5)
            click(app, "settings-area-language")
            expect(app, language + ".saved", "language-own-value",
                   {"en": "German (Switzerland)", "de": "Deutsch (Schweiz)", "ko": "독일어(스위스)"}[language])
            capture(app, "language-" + language)
            if language != "en":
                app.inspect.call("resize", width=720, height=480)
                check("settings.language.narrow." + language,
                      wait_for(lambda: app.inspect.call("layout")["window"] == [720, 480]), "size")
                capture(app, "language-small-" + language)
                continue
            expect(app, "language.waiting", "language-own-detail", "Waits until you sign in again")
            for item in ("more-ko_KR.UTF-8-label", "formats", "date-value", "time-value", "number-value"):
                check("settings.language." + item, wait_for(lambda: node(app, row + item), tries=40), item)
            check("settings.language.typing", node(app, "settings-keyboards"), "the shared section")
            # By keys alone: open the region's list, type a name, Return.
            app.action(change, "focus")
            key("space")
            check("settings.language.dialog", wait_for(lambda: node(app, dialog + "-list")), "opened")
            check("settings.language.search-focus",
                  wait_for(lambda: "focused" in node(app, dialog + "-search").get("states", []), tries=40),
                  node(app, dialog + "-search").get("states"))
            typed("french")
            capture(app, "language-choosing")
            key("Return")
            check("settings.language.chosen", wait_for(lambda: not node(app, dialog + "-list")), "closed")
            # Nothing answers here: the choice is not shown as saved.
            expect(app, "language.not-saved", "language-choice-label", "Region: French (France)")
            expect(app, "language.kept", "language-region-value", "Follows the Language")
            capture(app, "language-not-saved")
            click(app, "settings-tabs-time")
            expect(app, "language.zone", "time-zone-value", "Zurich")
            check("settings.language.no-zone-control", not node(app, "settings-time-zone-change"), "read only")
            capture(app, "time")
            click(app, "settings-search")
            typed("time zone")
            check("settings.language.search", wait_for(lambda: node(app, "settings-area-language")
                  and not node(app, "settings-area-sound")), node(app, "settings-search").get("value"))
        finally:
            app.stop()


def account(home, revision, may, *, developer=None):
    # The service replaces the file atomically, including when permissions change.
    file = home / "accounts.json"
    temp = file.with_suffix(".new")
    temp.write_text(json.dumps({"version": 1, "complete": True, "accounts": [{
        "account": "test-account", "name": "tester", "own": True, "signed_in": True,
        "revision": revision, "administrator": developer is not None, "may": may,
        **({} if developer is None else {"dev_mode": developer}),
    }]}))
    temp.replace(file)


def has_marker(data):
    # A prefix catches an intermediate edit, too. Six letters encode as two complete base64 groups.
    for word in (CURRENT, NEW, OTHER):
        prefix = word[:6].encode()
        if prefix in data or b64encode(prefix) in data:
            return True
    return False


def private(name, data, control):
    # Each source must also contain recognizable ordinary text, or this proves nothing.
    found = control.encode() in data
    leaked = has_marker(data)
    check("settings.password.private." + name, found and not leaked,
          {"control found": found, "marker found": leaked, "bytes": len(data)})


def fields(app, name, expected):
    def matches():
        tree = app.tree()
        return all(state in (find(tree, PREFIX + field) or {}).get("states", [])
                   for field, state in zip(FIELDS, expected, strict=True))

    ok = wait_for(matches, tries=40)
    tree = app.tree()
    check("settings.password." + name, ok,
          [(find(tree, PREFIX + field) or {}).get("states") for field in FIELDS])
    private("inspect." + name, json.dumps(tree).encode(), "Current Password")


def refused(app, listener, name, field):
    # Inspect omits a private field's description but keeps its invalid state and keyboard focus.
    def shown():
        states = node(app, PREFIX + field).get("states", [])
        return "focused" in states and "invalid" in states

    ok = wait_for(shown, tries=40)
    sent = bool(select.select([listener], [], [], 0)[0])
    check("settings.password." + name, ok and not sent,
          {"field": field, "focused and invalid": ok, "sent": sent})


def receive(listener, name, revision, current, new=None):
    method = "SetDevMode" if new is None else "SetPassword"
    # Hold the answer until the caller has checked the pending state. Read one whole
    # request, comparing the synthetic inputs only here, on the service's side.
    try:
        caller, _ = listener.accept()
    except socket.timeout:
        raise AssertionError(f"No {method} request after {name}") from None
    caller.settimeout(5)
    message = b""
    while not message.endswith(b"\0"):
        piece = caller.recv(4096)
        if not piece:
            break
        message += piece
    expected = {"method": "com.rougeos.Accounts." + method, "parameters": {
        "revision": revision, "password": b64encode(current.encode()).decode(),
        **({"dev_mode": True} if new is None else {"new_password": b64encode(new.encode()).decode()}),
    }}
    try:
        actual = json.loads(message[:-1]) if message.endswith(b"\0") else None
    except ValueError:
        actual = None
    check("settings.password.request." + name, actual == expected,
          {"revision": revision, "bytes": len(message)})
    return caller


def fill(app, current, new, repeat):
    for field, word in zip(FIELDS, (current, new, repeat), strict=True):
        click(app, PREFIX + field)
        typed(word)


def controller_states(logs):
    prefix = b"settings-password-state "
    return [line[len(prefix):] for line in logs.splitlines() if line.startswith(prefix)]


def app_permissions(home, listener):
    home.mkdir(mode=0o700)
    reply = home / "reauthentication"
    microphone_reply = home / "microphone"
    reply.touch()
    microphone_reply.touch()
    app = launch(home, desktop=True, accounts_socket=listener.getsockname())
    prefix = "settings-identity-org.example."
    browser, calendar, mail = prefix + "Browser-switch", prefix + "Calendar-switch", prefix + "Mail-choice"
    microphone = "settings-microphone-org.example."
    browser_mic, recorder_mic = microphone + "Browser-switch", microphone + "Recorder-switch"

    def controls(phase, *, calendar_allowed, mic_allowed, saving=None):
        expected = ((browser, True, "org.example.Browser"), (calendar, calendar_allowed, "org.example.Calendar"),
                    (mail, None, "org.example.Mail"), (browser_mic, mic_allowed, "org.example.Browser"),
                    (recorder_mic, False, "org.example.Recorder"))

        def matches():
            tree = app.tree()
            for item, checked, app_id in expected:
                control = find(tree, item)
                if not control or ("disabled" in control.get("states", [])) != (saving is not None):
                    return False
                if checked is not None and (control.get("role") != "switch"
                                            or ("checked" in control.get("states", [])) != checked):
                    return False
                detail = find(tree, item.rsplit("-", 1)[0] + "-detail")
                if not detail:
                    return False
                if item == saving:
                    if (detail.get("role") != "status" or detail.get("label") != "Saving…"
                            or "live-polite" not in detail.get("states", [])):
                        return False
                elif detail.get("label") != app_id:
                    return False
            return True

        check("settings." + phase, wait_for(matches),
              {item: node(app, item).get("states") for item, _, _ in expected})

    try:
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        click(app, "settings-area-privacy")
        expect(app, "identity.title", "header-title", "Privacy")
        expect(app, "microphone.section", "microphone", "Microphone")
        expect(app, "microphone.label", "microphone-org.example.Browser-switch", "Allow Browser to use the microphone")
        expect(app, "identity.section", "identity", "Ask you to confirm it’s you")
        expect(app, "identity.pending", "identity-org.example.Files-value", "Ask on Next Open")
        expect(app, "identity.unavailable", "identity-org.example.Notes-value", "Unavailable")
        expect(app, "permissions.incomplete", "permissions-status-label", "Some app permissions couldn’t be checked.")
        extra = [name for name in ("Files", "Mail", "Notes") if node(app, prefix + name + "-switch")]
        check("settings.identity.no-switch", not extra, extra)
        extra = [name for name in ("Calendar", "Files", "Mail", "Notes") if node(app, microphone + name + "-switch")]
        check("settings.microphone.no-switch", not extra, extra)
        controls("identity.initial", calendar_allowed=False, mic_allowed=True)
        capture(app, "permissions")
        app.inspect.call("resize", width=720, height=480)
        check("settings.identity.minimum", wait_for(lambda: app.inspect.call("layout")["window"] == [720, 480]),
              app.inspect.call("layout")["window"])
        capture(app, "permissions-small")

        app.action(browser_mic, "focus")
        check("settings.microphone.focus", wait_for(lambda: "focused" in node(app, browser_mic).get("states", [])),
              node(app, browser_mic).get("states"))
        key("space")
        controls("microphone.saving", calendar_allowed=False, mic_allowed=True, saving=browser_mic)
        capture(app, "microphone-saving")
        microphone_reply.write_text("saved")
        controls("microphone.saved", calendar_allowed=False, mic_allowed=False)

        app.action(browser, "focus")
        key("Tab")
        check("settings.identity.tab", wait_for(lambda: "focused" in node(app, calendar).get("states", [])),
              node(app, calendar).get("states"))
        key("space")
        controls("identity.saving", calendar_allowed=False, mic_allowed=False, saving=calendar)
        capture(app, "permissions-saving")
        reply.write_text("saved")
        controls("identity.saved", calendar_allowed=True, mic_allowed=False)
        click(app, "settings-search")
        typed("microphone")
        check("settings.microphone.search", wait_for(lambda: node(app, "settings-area-privacy")
              and not node(app, "settings-area-account")), node(app, "settings-search").get("value"))
    finally:
        app.stop()


def developer_mode(home, listener):
    home.mkdir(mode=0o700)
    account(home, 7, ["dev_mode"], developer=False)
    app = launch(home, desktop=True, accounts_socket=listener.getsockname())
    switch = "settings-developer-mode"
    field = "settings-developer-password"
    try:
        app.wait_first_frame()
        app.wait_sockets()
        click(app, "settings-search")
        typed("developer")
        key("Return")
        expect(app, "developer.search", "header-title", "Account")
        expect(app, "developer.switch", "developer-mode", "Developer Mode")
        click(app, switch)
        expect(app, "developer.warning", "developer-enable", "Turn On Developer Mode?")
        click(app, field)
        typed(CURRENT)
        check("settings.developer.filled", "filled" in node(app, field).get("states", []), "protected entry")
        private("developer", json.dumps(app.tree()).encode(), "Turn On Developer Mode?")
        click(app, "settings-developer-enable-cancel")
        check("settings.developer.cancel", not select.select([listener], [], [], 0)[0]
              and "checked" not in node(app, switch).get("states", []), "no change")
        click(app, switch)
        check("settings.developer.cleared", "empty" in node(app, field).get("states", []), "reopened")
        click(app, field)
        typed(NEW)
        click(app, "settings-developer-enable-confirm")
        with receive(listener, "developer", 7, NEW) as caller:
            expect(app, "developer.hide", "developer-enable-cancel", "Hide")
            click(app, "settings-developer-enable-cancel")
            check("settings.developer.pending", not node(app, "settings-developer-enable")
                  and "disabled" in node(app, switch).get("states", []), "waiting for reply")
            account(home, 8, ["dev_mode"], developer=True)
            caller.sendall(b'{"parameters":{"revision":8}}\0')
        def enabled():
            states = node(app, switch).get("states", [])
            return "checked" in states and "disabled" not in states

        check("settings.developer.on", wait_for(enabled), "read back")
        click(app, switch)
        expect(app, "developer.stop", "developer-stop", "Turn Off Developer Mode?")
        click(app, "settings-developer-stop-cancel")
        check("settings.developer.keep", not node(app, "settings-developer-stop")
              and "checked" in node(app, switch).get("states", []), "still on")
    finally:
        app.stop()
    private("developer.logs", Path(app.err_path).read_bytes(), "settings-password-state")


def password(home, listener):
    # A fresh window database. Only this visit can have saved the Password page in it.
    home.mkdir(mode=0o700)
    account(home, 7, [])
    app = launch(home, desktop=True, accounts_socket=listener.getsockname())
    empty = ("empty",) * 3
    filled = ("filled",) * 3
    try:
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        # Account takes precedence over the matching keyword on the Password page.
        click(app, "settings-search")
        typed("account")
        key("Return")
        expect(app, "account", "header-title", "Account")
        check("settings.account.standard", not node(app, "settings-developer-mode"), "standard account")
        open_password(app)
        expect(app, "password-denied", "password-status-label", "You can’t change your password.")
        check("settings.password.no-right", not node(app, PREFIX + "submit"), "no permission")
        account(home, 7, ["password"])
        fields(app, "allowed", empty)
        tree = app.tree()
        for field, label in FIELDS.items():
            item = find(tree, PREFIX + field) or {}
            bounds = item.get("bounds")
            check("settings.password.field." + field, item.get("role") == "textbox"
                  and item.get("label") == label and bounds and min(bounds[2:]) > 0, bounds)
        expect(app, "password-button", "password-submit", "Change Password")
        capture(app, "password")

        click(app, PREFIX + "submit")
        refused(app, listener, "missing", "current")
        fill(app, CURRENT, NEW, OTHER)
        fields(app, "different", filled)
        for action in ("return", "button"):
            if action == "return":
                key("Return")
            else:
                typed(OTHER)
                click(app, PREFIX + "submit")
            refused(app, listener, "mismatch." + action, "repeat")
            fields(app, "correct-repeat." + action, ("filled", "filled", "empty"))

        typed(NEW)
        key("Return")
        with receive(listener, "return", 7, CURRENT, NEW) as caller:
            expect(app, "password-pending", "password-note", "Changing your password…")
            tree = app.tree()
            states = [(find(tree, PREFIX + field) or {}).get("states", []) for field in (*FIELDS, "submit")]
            check("settings.password.disabled", all("disabled" in state for state in states), states)
            private("inspect.pending", json.dumps(tree).encode(), "Changing your password")
            caller.sendall(WRONG)
        refused(app, listener, "wrong", "current")
        fields(app, "correct-current", ("empty", "filled", "filled"))

        typed(OTHER)
        click(app, PREFIX + "submit")
        with receive(listener, "button", 7, OTHER, NEW) as caller:
            account(home, 8, ["password"])
            caller.sendall(b'{"parameters":{"revision":8}}\0')
        expect(app, "password-success", "password-note", "Your password has been changed.")
        fields(app, "done", empty)

        fill(app, NEW, CURRENT, CURRENT)
        key("Return")
        receive(listener, "lost", 8, NEW, CURRENT).close()
        expect(app, "password-unknown", "password-note", "The accounts service could not confirm whether your password changed.")
        fields(app, "unknown", empty)
        check("settings.password.no-retry", not select.select([listener], [], [], 0)[0], "after a lost answer")

        # Leave the page with two entries still in the native fields, without sending again.
        fill(app, CURRENT, NEW, NEW)
        key("Return")
        with receive(listener, "before-close", 8, CURRENT, NEW) as caller:
            caller.sendall(WRONG)
        refused(app, listener, "wrong-before-close", "current")
        fields(app, "retained", ("empty", "filled", "filled"))

        # Kit's password check, on this fixture's child only. A separate word in
        # Search must be visible as a JavaScript string on both visits.
        words = {"current": CURRENT, "new": NEW, "other": OTHER}
        sent = {"sent " + name: b64encode(word.encode()).decode() for name, word in words.items()}
        for page in ("password", "sound"):
            if page == "sound":
                fields(app, "leaving", ("empty", "filled", "filled"))
                click(app, "settings-area-sound")
                expect(app, "password-closed", "header-title", "Sound")
            click(app, "settings-search")
            typed(PLAIN)
            visible = wait_for(lambda: node(app, "settings-search").get("value") == PLAIN)
            app.inspect.idle(5)
            records = controller_states(Path(app.err_path).read_bytes())
            latest = json.loads(records[-1]) if records else {}
            handles = [latest.get(name) for name in ("password", "newPassword", "repeat")]
            empty_handle = {"isEmpty": True, "isSame": False}
            expected = [empty_handle] * 3 if page == "sound" else [
                empty_handle, {"isEmpty": False, "isSame": False}, {"isEmpty": False, "isSame": True}]
            check("settings.password.handles." + page, handles == expected, {"matched": handles == expected})
            found, _ = scan(app.p.pid, {"plain": PLAIN, **words, **sent})
            check("settings.password.memory." + page + ".control", visible and found["plain js"] > 0,
                  {"ordinary text found": found["plain js"] > 0})
            in_js = any(found[name + " js"] for name in words)
            message = any(found[name] for name in sent)
            check("settings.password.memory." + page + ".private", not in_js and not message,
                  {"input in JavaScript": in_js, "message retained": message})
            left = [name for name in words if found[name]]
            check("settings.password.memory." + page + ".retained", left == (["new"] if page == "password" else []), left)
            key("Escape")
            app.inspect.idle(5)

        open_password(app)
        fields(app, "reopened", empty)
        check("settings.password.no-resubmit", not select.select([listener], [], [], 0)[0], "after reopening")

        # Last, type the same made-up word into an ordinary field. The very same check must find it.
        click(app, "settings-search")
        typed(CURRENT)
        found = wait_for(lambda: node(app, "settings-search").get("value") == CURRENT)
        check("settings.password.ordinary-text", found and has_marker(json.dumps(app.tree()).encode()),
              {"visible in search": found})
    finally:
        app.stop()

    logs = Path(app.err_path).read_bytes()
    states = b"\n".join(controller_states(logs))
    private("controller", states, '"isSame":true')
    private("logs", logs + (home / "readings.log").read_bytes(), "settings-password-state")
    reserved = home / "apps/com.rougeos.Settings/reserved"
    private("database", b"".join(file.read_bytes() for file in reserved.glob("windows.sqlite*")), "password")


if __name__ == "__main__":
    # Three parts, side by side in the shards: `pages` (links, places, hardware states), and on the bundle
    # of test/password.tsx `account` (Developer Mode, the password, app permissions) and `language`.
    part = sys.argv[1] if len(sys.argv) > 1 else None
    if part not in ("pages", "account", "language"):
        sys.exit("usage: check.py pages|account|language")
    if any(Path(path).exists() for path in ("/run/rouge/accounts-list", "/run/rouge/accounts-ask", "/run/rouge-idle-guard/socket",
                                          "/run/rouge/network", "/run/rouge-bluetooth/socket")):
        sys.exit("Settings check requires an isolated Linux session without system accounts or sleep services.")
    BUILD.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=BUILD, prefix="settings-") as root:
        if part == "pages":
            exercise(Path(root), desktop=False)
            exercise(Path(root), desktop=True)
            status_menus(Path(root))
            places(Path(root) / "places")
            sound_names(Path(root))
            appearance(Path(root))
            sys.exit(len(failures))
        with tempfile.TemporaryDirectory(dir=run_folder()) as run, socket.socket(socket.AF_UNIX) as listener:
            listener.bind(str(Path(run) / "accounts"))
            listener.listen()
            listener.settimeout(6)
            if part == "language":
                language_time(Path(root) / "language", listener)
            else:
                developer_mode(Path(root) / "developer", listener)
                password(Path(root) / "account", listener)
                app_permissions(Path(root) / "permissions", listener)
    sys.exit(len(failures))
