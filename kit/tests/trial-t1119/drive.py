"""T1119's trial, never to land: what browsers and video players from the store send, each in its real sandbox, to keep the
screen on, and when they end it.    drive.py MODE APP...
MODE: today (no portal for it), portal, refuse (the portal says no), older (the screen saver's name alone), both."""
import functools, http.server, json, os, re, subprocess, sys, threading, time
from pathlib import Path

mode, apps = sys.argv[1], sys.argv[2:]
here, home = Path(__file__).resolve().parent, Path.home()
out, work, clips = Path(os.environ["KIT_JOB_FILES"]), Path(f"/tmp/t1119/{mode}"), home / "clips"
runtime = Path(os.environ["XDG_RUNTIME_DIR"])
work.mkdir(parents=True, exist_ok=True)
has_portal = mode in ("portal", "refuse", "both")
Path("/usr/share/xdg-desktop-portal/portals/trial.portal").write_text(
    "[portal]\nDBusName=org.freedesktop.impl.portal.desktop.trial\nInterfaces=" + ("org.freedesktop.impl.portal.Inhibit;" if has_portal else "") + "\n")
Path("/usr/share/xdg-desktop-portal/rouge-portals.conf").write_text("[preferred]\ndefault=none\n" + ("org.freedesktop.impl.portal.Inhibit=trial\n" if has_portal else ""))
WORDS = {"today": [], "portal": ["portal"], "refuse": ["refuse"], "older": ["older"], "both": ["portal", "older"]}[mode]
log = work / "standin"
log.write_text("")
run = lambda *command, **more: subprocess.run(command, capture_output=True, text=True, **more).stdout
quiet = {"stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL}
subprocess.Popen([sys.executable, "-B", str(here / "standin.py"), str(log), *WORDS], stderr=open(work / "standin.err", "w"))


def wait(seconds, until=lambda: False):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if until():
            return True
        time.sleep(0.1)
    return bool(until())


for old in [*runtime.glob("sway-ipc.*"), *runtime.glob("wayland-*")]:
    old.unlink()
(work / "sway").write_text("output HEADLESS-1 resolution 1200x800\nfocus_follows_mouse no\nxwayland disable\n")
subprocess.Popen(["sway", "-c", str(work / "sway")], env={**os.environ, "WLR_BACKENDS": "headless", "WLR_RENDERER": "pixman", "WLR_LIBINPUT_NO_DEVICES": "1"},
                 stdout=subprocess.DEVNULL, stderr=open(work / "sway.log", "w"), start_new_session=True)
wait(10, lambda: list(runtime.glob("sway-ipc.*")) and list(runtime.glob("wayland-?")))
os.environ.update(SWAYSOCK=str(next(runtime.glob("sway-ipc.*"))), WAYLAND_DISPLAY=next(runtime.glob("wayland-?")).name)
print(f"\n######## {mode}. In the place of the desktop:", ", ".join(WORDS) or "nothing", "| the stand-in:", wait(10, lambda: "ready" in log.read_text()))

# A keyboard and a pointer that stay: without them no window is the focused one, and a browser may ask only for that one.
fifo = work / "input"
fifo.unlink(missing_ok=True)
os.mkfifo(fifo)
subprocess.Popen([str(here.parents[1] / "target/release/vinput"), str(fifo), "1200", "800"], stdout=subprocess.DEVNULL, stderr=open(work / "vinput.log", "w"))
hands = open(fifo, "w")
for line in ("move 600 790", "key 42 down", "key 42 up"):
    hands.write(line + "\n")
    hands.flush()
    time.sleep(0.2)
print("the seat:", [(one["name"], one["capabilities"]) for one in json.loads(run("swaymsg", "-r", "-t", "get_seats"))])

command = {"now": "stop"}


class Page(http.server.SimpleHTTPRequestHandler):
    """The page asks four times a second what to do."""

    def do_GET(self):
        if self.path == "/do":
            self.send_response(200)
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            self.wfile.write(command["now"].encode())
        else:
            super().do_GET()

    def log_message(self, *_):
        pass


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Page, directory=str(clips)))
threading.Thread(target=server.serve_forever, daemon=True).start()
site = f"http://127.0.0.1:{server.server_port}"


def heard():
    return [json.loads(line) for line in log.read_text().splitlines()]


def windows():
    found = []

    def walk(node):
        if node.get("pid") and node.get("type") in ("con", "floating_con"):
            found.append({"app": node.get("app_id") or "", "title": (node.get("name") or "")[:50], "seen": node.get("visible"),
                          "wayland": (node.get("idle_inhibitors") or {}).get("application") == "enabled"})
        for child in node.get("nodes", []) + node.get("floating_nodes", []):
            walk(child)
    walk(json.loads(run("swaymsg", "-r", "-t", "get_tree") or "{}"))
    return found


def held(place):
    """The requests that nobody has ended, since a place in the stand-in's log."""
    now = {}
    for one in heard()[place:]:
        if one["what"] in ("hold", "refused"):
            now[one["way"], one["id"]] = one
        elif one["what"] == "end":
            now.pop((one["way"], one["id"]), None)
        elif one["what"] == "gone":
            now = {key: value for key, value in now.items() if value.get("sender") != one["sender"]}
    return now


def tell(step, place):
    """What the app asks for now, through each way, and what it asked for since the last step."""
    global told
    now = windows()
    kept = [f"{one['way']} {FLAGS.get(one.get('flags'), one.get('words'))}" + ("" if one["way"] == "older" else f" window={one['window']!r} reason={one['options'].get('reason')!r} app={one['app']!r}") + (" REFUSED" if one["what"] == "refused" else "")
            for one in held(place).values()]
    new = [one["what"] + ("" if one["what"] != "monitor" else f" app={one['app']!r}") + (f" {one['way']}" if "way" in one else "") for one in heard()[told:] if one["what"] != "gone"]
    told = len(heard())
    print(f"  {step:<44} window's own: {'YES' if any(one['wayland'] for one in now) else 'no ':<3} | kept: {'; '.join(kept) or '-'}\n{'':<47}heard since: {new or '-'} | windows: {[(one['title'], 'seen' if one['seen'] else 'hidden') for one in now]}")


FLAGS = {1: "LOGOUT", 2: "SWITCH", 4: "SUSPEND", 8: "IDLE", 12: "SUSPEND+IDLE"}
told = 0
FIREFOX = home / ".var/app/org.mozilla.firefox/trial"
FIREFOX.mkdir(parents=True, exist_ok=True)
(FIREFOX / "user.js").write_text("".join(f'user_pref("{key}", {value});\n' for key, value in {
    "media.autoplay.default": 0, "media.autoplay.blocking_policy": 0, "browser.aboutwelcome.enabled": "false", "browser.startup.homepage_override.mstone": '"ignore"', "browser.shell.checkDefaultBrowser": "false",
    "datareporting.policy.dataSubmissionEnabled": "false", "termsofuse.bypassNotification": "true", "browser.preonboarding.enabled": "false", "toolkit.telemetry.enabled": "false", "app.normandy.enabled": "false",
    "browser.tabs.warnOnClose": "false", "browser.warnOnQuit": "false"}.items()))
BROWSERS = {
    "org.mozilla.firefox": ["--env=MOZ_LOG=LinuxWakeLock:5", "org.mozilla.firefox", "--profile", str(FIREFOX)],
    "org.chromium.Chromium": ["org.chromium.Chromium", "--no-first-run", "--autoplay-policy=no-user-gesture-required", "--ozone-platform=wayland", "--password-store=basic"],
    "org.gnome.Epiphany": ["org.gnome.Epiphany"],
}
PLAYERS = {
    "io.mpv.Mpv": ["io.mpv.Mpv", "--vo=wlshm", "--loop", str(clips / "clip.webm")],
    "org.gnome.Showtime": ["org.gnome.Showtime", str(clips / "clip.webm")],
    "org.kde.haruna": ["org.kde.haruna", str(clips / "clip.webm")],
    "org.videolan.VLC": ["--socket=wayland", "--env=QT_QPA_PLATFORM=wayland", "org.videolan.VLC", "--no-qt-privacy-ask", str(clips / "clip.webm")],
}


def play_pause(app):
    """By the name a player gives itself on the bus, else by the space bar."""
    names = re.findall(r"org\.mpris\.MediaPlayer2\.\S+", run("busctl", "--user", "list", "--no-legend"))
    if names:
        run("busctl", "--user", "call", names[0], "/org/mpris/MediaPlayer2", "org.mpris.MediaPlayer2.Player", "PlayPause")
        return names[0]
    subprocess.run(["wtype", "-s", "1000", " "])
    return "the space bar"


def start(app, words):
    said = open(work / f"{app}.log", "a")
    return subprocess.Popen(["flatpak", "run", "--user", "--log-session-bus", *words], stdout=said, stderr=said, start_new_session=True)


def aside(is_hidden):
    run("swaymsg", "workspace", "2" if is_hidden else "1")


def picture(app, step):
    run("grim", str(out / f"{mode}-{app}-{step}.png"))


for app in apps:
    is_browser, place, told = app in BROWSERS, len(heard()), len(heard())
    print(f"\n---- {mode}, {app}")
    (work / f"{app}.log").write_text("")
    command["now"] = "stop"
    process = start(app, BROWSERS[app] + [site + "/page.html"] if is_browser else PLAYERS[app])
    if not wait(90, windows):
        print("  NO WINDOW after 90 s")
        picture(app, "nothing")
    else:
        wait(12)
        if is_browser:
            tell("a page, nothing plays", place)
            for what, step in (("video", "a video with sound plays"), ("stop", "paused"), ("muted", "the same, muted, plays"), ("stop", "paused"), ("silent", "a video that has no sound plays"), ("stop", "paused"), ("sound", "sound alone plays"), ("stop", "paused"),
                               ("lock", "the page's own request (Screen Wake Lock)"), ("stop", "given back"), ("video", "a video with sound plays")):
                command["now"] = what
                wait(8)
                tell(step, place)
                picture(app, what) if what != "stop" else None
            subprocess.run(["flatpak", "run", "--user", *BROWSERS[app], site + "/other.html"], timeout=30, **quiet) if app != "org.gnome.Epiphany" else None
            if app != "org.gnome.Epiphany":
                wait(10)
                tell("another tab is in front of it", place)
                picture(app, "other-tab")
                subprocess.run(["wtype", "-s", "1000", "-M", "ctrl", "-k", "w", "-m", "ctrl"])
                wait(6)
                tell("that tab closed again", place)
        else:
            tell("plays", place)
            picture(app, "plays")
            by = play_pause(app)
            wait(6)
            tell(f"paused, by {by}"[:44], place)
            play_pause(app)
            wait(6)
            tell("plays again", place)
        aside(True)
        wait(8)
        tell("its window is not seen, it plays", place)
        aside(False)
        wait(6)
        tell("seen again", place)
        subprocess.run(["flatpak", "kill", app], **quiet)
        wait(15, lambda: process.poll() is not None and not windows())
        wait(3)
        tell("ended by force", place)
    subprocess.run(["flatpak", "kill", app], **quiet)
    wait(5)
    lines = (work / f"{app}.log").read_text(errors="replace").splitlines()
    asked = {}
    for line in lines:
        # The bus as the sandbox's own proxy tells it: also a call that it does not let through.
        found = re.search(r"(\S*(?:ScreenSaver|PowerManagement|SessionManager|portal\.Inhibit|portal\.Request)\S*)", line)
        if found and ("call" in line or "HIDDEN" in line or "DENIED" in line):
            words = re.sub(r"\bat \S*/request/\S+", "at the request", re.sub(r"\b[CB]\d+\b|:1\.\d+", "_", line)).strip()[:170]
            asked[words] = asked.get(words, 0) + 1
    print("  on its bus, in order of the first:", *[f"\n    {count:>3} x {words}" for words, count in list(asked.items())[:24]] or ["(nothing)"])
    said = [line for line in lines if re.search(r"nhibit|monitor|WakeLock", line) and not re.search(r"-> |<- |^\*|^[CB]\d", line)]
    print("  in its own words:", *[f"\n    {line[:200]}" for line in list(dict.fromkeys(re.sub(r"^\[?[\d:. /-]+|0x[0-9a-f]+", "", line) for line in said))[:14]] or ["(nothing)"])
run("swaymsg", "exit")
