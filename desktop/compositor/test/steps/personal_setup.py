"""Personal setup before the desktop (T2946, personal_setup.rs; docs/proposals/personal-setup.md): the rows
of its check table that the compositor's part and a stand-in program can show. The stand-in is the probe as a
piece (`personal_setup = yes`); the accounts list is a folder of the step's own."""
import json
import os
import re
import signal
import socket
import time

SECONDS = (26, 26)  # pixman and gles on a hosted runner, as the check prints them
BAR, PANEL, UNDER = (0x00, 0xcc, 0x00), (0x11, 0x22, 0x33), (0xaa, 0x55, 0x22)
BLACK = (0, 0, 0)
ESC, TAB, Q, W, H, M, A, B = 1, 15, 16, 17, 35, 50, 30, 48
CTRL, ALT, LOGO, SPACE, LEFT, F4 = 29, 56, 125, 57, 105, 62


def step(hc, renderer, target, work):
    rt = os.path.join(work, renderer + "-personal-setup")
    os.mkdir(rt, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))

    def say(ok, *said):
        """`say(ok, what)`, or `say(*desk.shows(..), what)`, whose colors are printed where it fails."""
        what = said[-1] if ok else ": ".join([said[-1], *map(str, said[:-1])])
        hc.check(bool(ok), f"{renderer}: {what} (T2946)")
        return ok

    class Desk:
        """A compositor with a bar, and a stand-in for setup that runs `command`."""

        def __init__(self, name, listed="due", command=None, env=None, again=None, locks=False, ready=False):
            self.name = name
            self.rt = again.rt if again else os.path.join(rt, name)
            self.folder, self.list = (os.path.join(self.rt, d) for d in ("shell.d", "list"))
            self.listeners, self.bar, self.panel, self.probes = {}, None, None, []
            if not again:
                for d in (self.rt, self.folder, self.list):
                    os.mkdir(d, 0o700)
            self.said(listed)
            self.accounts = self.note = None
            env = dict(env or {})
            started = ()
            if locks:
                # As on a screen: it starts locked, with a permission to open once, so that another person
                # brought forward locks it.
                cred = os.path.join(self.rt, "credentials")
                os.makedirs(cred, exist_ok=True)
                with open(os.path.join(cred, "permit"), "w") as f:
                    f.write(f"{int((time.clock_gettime(time.CLOCK_BOOTTIME) + 30) * 1e6)}\n")
                env["CREDENTIALS_DIRECTORY"] = cred
                started = ("--start", "locked")
                # (With nothing that checks a password the screen is not locked at all.)
                check = os.path.join(self.rt, "check.sock")
                self.accounts = hc.Accounts(check, "word")
                env["ROUGE_COMPOSITOR_TEST_CHECK"] = check
            if ready:
                # A session's compositor, which says when it is ready (session.rs).
                tools = os.path.join(self.rt, "bin")
                os.mkdir(tools, 0o700)
                with open(os.path.join(tools, "systemctl"), "w") as f:
                    f.write("#!/bin/sh\nexit 0\n")
                os.chmod(os.path.join(tools, "systemctl"), 0o755)
                self.note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
                self.note.bind(os.path.join(self.rt, "notify"))
                env["NOTIFY_SOCKET"] = os.path.join(self.rt, "notify")
                env["PATH"] = tools + ":" + os.environ.get("PATH", "")
            for piece, keys in (("bar", "order = 10\nfeed = yes\nkeys = system\nlauncher = org.rouge.Launcher\n"), ("setup", "order = 20\npersonal_setup = yes\n")):
                path = os.path.join(self.rt, piece + ".sock")
                if os.path.exists(path):
                    os.unlink(path)
                listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
                listener.bind(path)
                listener.listen(8)
                self.listeners[piece] = listener
                run = command if piece == "setup" and command else f"{probe} --connect {path}"
                with open(os.path.join(self.folder, piece + ".shell"), "w") as f:
                    f.write(f"command = {run}\n{keys}")
            env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_ACCOUNTS_LIST": self.list, **env}
            self.log_name = name
            began = time.monotonic()
            self.comp, self.ctl, self.cenv, self.log = hc.start(renderer, target, self.rt, name, env, ("--shell-folders", self.folder, *started))
            self.began = began

        def said(self, what):
            """The accounts list: "due", "done" (no field), "damaged", or None: no file."""
            file = os.path.join(self.list, f"{os.getuid()}.json")
            if what is None:
                if os.path.exists(file):
                    os.unlink(file)
                return
            own = {"account": "a", "revision": 2, "own": True, "name": "new"}
            if what == "due":
                own["personal_setup"] = "due"
            text = "{" if what == "damaged" else json.dumps({"version": 1, "complete": True, "accounts": [own]})
            with open(file + ".new", "w") as f:
                f.write(text)
            os.rename(file + ".new", file)

        def is_up(self):
            self.bar = hc.ShellProbe(self.listeners["bar"])
            self.bar("layer bar top 0 40 00cc00 anchor=tlr exclusive=40")
            self.panel = hc.ShellProbe(self.listeners["setup"])
            self.panel("has zwlr_layer_shell_v1")

        def ready(self, within):
            """The seconds from the start to READY=1, or None where it did not come `within` from now."""
            self.note.settimeout(within)
            try:
                while "READY=1" not in self.note.recv(4096).decode(errors="replace").split("\n"):
                    pass
            except (TimeoutError, BlockingIOError):
                return None
            return time.monotonic() - self.began

        def presses(self):
            return int(self.panel("pointer").split()[3])

        def draws(self, name="panel", more=""):
            return self.panel(f"layer {name} top 400 300 112233 exclusive=-1 keyboard=exclusive {more}")

        def under(self):
            """An app's window below, with a log of what the pointer does to it."""
            app = hc.Probe(target, self.cenv)
            app("toplevel 700 500 aa5522")
            app(f"log {os.path.join(self.rt, 'app.pointer')}")
            self.probes.append(app)
            return app

        def at(self):
            return hc.ask(self.ctl, {"cmd": "personal_setup"})

        def do(self, cmd, **words):
            return hc.told_to(self.ctl, {"cmd": cmd, **words})

        def key(self, *codes):
            for code in codes:
                self.do("test_key", code=code, state="press")
            for code in reversed(codes):
                self.do("test_key", code=code, state="release")

        def screen(self, output=None):
            r = self.do("picture", **({"output": output} if output else {}))
            return hc.png_rgba(r["png"])

        def colors(self, output=None):
            """At the top (where the bar is), at a corner of the window below, and in the middle."""
            w, h, rows = self.screen(output)
            # (The pointer is drawn in the middle of the screen until it is moved.)
            return hc.pixel(rows, w // 2, 10), hc.pixel(rows, 100, h // 2), hc.pixel(rows, w // 2 + 60, h // 2 + 40)

        def shows(self, want, output=None, timeout=5):
            hc.wait_for(lambda: all(hc.close(a, b) for a, b in zip(self.colors(output), want)), timeout)
            got = self.colors(output)
            return all(hc.close(a, b) for a, b in zip(got, want)), got

        def windows(self):
            return [(w["app_id"], w["x"], w["y"], w["width"], w["height"], w.get("minimized")) for w in hc.ask(self.ctl, {"cmd": "windows"})["windows"]]

        def logged(self, *words):
            text = open(os.path.join(self.rt, self.log_name + ".log"), errors="replace").read().splitlines()
            return [l for l in text if all(w in l for w in words)]

        def pointer_events(self):
            with open(os.path.join(self.rt, "app.pointer")) as f:
                return [json.loads(l) for l in f.read().splitlines()[1:]]

        def pid(self, piece="setup"):
            lines = self.logged(f"shell process `{piece}` started")
            return int(re.search(r"\(pid (\d+)", lines[-1]).group(1))

        def stop(self, kill=False):
            for p in (self.bar, self.panel):
                if p:
                    p.close()
            if kill:
                self.comp.kill()
                self.comp.wait()
                self.log.close()
            else:
                hc.stop(self.comp, self.log)
            for app in self.probes:
                app.close()
            for listener in self.listeners.values():
                listener.close()
            if self.accounts:
                self.accounts.stop()
            if self.note:
                self.note.close()

    def ordinary():
        """Rows 2 and the failed read: nothing is started, and nothing covers."""
        for name, listed in (("done", "done"), ("unread", None), ("damaged", "damaged")):
            d = Desk("wayland-ps-" + name, listed)
            try:
                d.bar = hc.ShellProbe(d.listeners["bar"])
                d.bar("layer bar top 0 40 00cc00 anchor=tlr exclusive=40")
                time.sleep(0.5)
                got = d.at()
                say(got["at"] == "off" and not got["runs"] and not d.logged("shell process `setup` started"),
                    f"an account that is not due, as `{name}` reads, starts no program of setup: {got}")
                say(hc.close(d.colors()[0], BAR), f"and has its desktop: {d.colors()}")
                say(len(d.logged("personal setup")) == (0 if name == "done" else 1), f"and one line at most in the log: {d.logged('personal setup')}")
            finally:
                d.stop()
        # The ordinary sign-in is not slower: nothing is waited for that is not started (the bound is 2 s).
        d = Desk("wayland-ps-ready", "done", ready=True)
        try:
            d.bar = hc.ShellProbe(d.listeners["bar"])
            d.bar("layer bar top 0 40 00cc00 anchor=tlr exclusive=40")
            took = d.ready(4)
            say(took is not None and took < 1.5, f"READY=1 does not wait for setup's piece where it is not due: {took}")
        finally:
            d.stop()
        d = Desk("wayland-ps-first", ready=True)
        try:
            d.is_up()
            early = d.ready(0.4)
            d.draws()
            took = d.ready(3)
            say(early is None and took is not None and took < 1.9, f"and where it is due READY=1 waits for the program's first picture: {early}, then {took}")
        finally:
            d.stop()

    def covers():
        """Rows 1, 3, 4, 5 and 9, and the end."""
        d = Desk("wayland-ps-covers", locks=True)
        try:
            d.is_up()
            say(*d.shows((BLACK, BLACK, BLACK)), "a due account sees black before its program has drawn, not the bar")
            d.draws()
            say(*d.shows((BLACK, BLACK, PANEL)), "then the program's surface over black, without the bar")
            app = d.under()
            say(*d.shows((BLACK, BLACK, PANEL)), "a window that opens meanwhile is not seen")
            say(d.at()["at"] == "up" and hc.ask(d.ctl, {"cmd": "input"}).get("keys", {}).get("by") == "personal_setup",
                f"the control socket says who takes the input: {hc.ask(d.ctl, {'cmd': 'input'})}")

            # Row 3: what would act on the desktop is the program's key instead.
            before, keys_before = d.windows(), app("keys")
            say(app("kfocus") == "kfocus none" and d.panel("kfocus") != "kfocus none", f"the keyboard is the program's, not the window's: {app('kfocus')}, {d.panel('kfocus')}")
            for what, chord in (("Command-Space", (LOGO, SPACE)), ("Command-Tab", (LOGO, TAB)), ("Command-Q", (LOGO, Q)), ("Command-W", (LOGO, W)),
                                ("Command-M", (LOGO, M)), ("Command-H", (LOGO, H)), ("Alt-F4", (ALT, F4)), ("Control-Left", (CTRL, LEFT)), ("a letter", (A,))):
                got = lambda: int(d.panel("keys").split()[1])
                was = got()
                d.key(*chord)
                hc.wait_for(lambda: got() == was + len(chord), 2)
                say(got() == was + len(chord) and d.windows() == before, f"{what} reaches the program and does nothing to the desktop: {got() - was} of {len(chord)} keys, {d.windows()}")
            say(app("keys") == keys_before, f"the window below got no key: {keys_before} then {app('keys')}")
            say(*d.shows((BLACK, BLACK, PANEL)), "and nothing opened over the cover")
            d.do("test_click", x=120, y=380)
            d.do("test_click", x=600, y=10)
            say(not [e for e in d.pointer_events() if e.get("k") == "button"] and app("kfocus") == "kfocus none",
                f"a click beside the panel reaches no window: {d.pointer_events()}")

            was = d.presses()
            d.do("test_click", x=400, y=300)
            say(hc.wait_for(lambda: d.presses() > was, 2), f"a click on the panel is the program's: {d.panel('pointer')}")

            # What records must be seen (D87): the shell's dot is drawn over setup.
            corner = lambda: hc.pixel(d.screen()[2], hc.SIZE[0] - 8, 8)
            d.bar("layer com.rougeos.Shell.recording-dot overlay 16 16 ff00ff anchor=tr exclusive=-1")
            say(hc.wait_for(lambda: hc.close(corner(), (0xff, 0x00, 0xff)), 3), f"the dot for a microphone in use is seen over setup: {corner()}")
            d.bar("layer-destroy com.rougeos.Shell.recording-dot")
            say(hc.wait_for(lambda: hc.close(corner(), BLACK), 3), f"and goes: {corner()}")

            # The keys for the volume work as ever.
            d.bar("feed")
            d.key(115)
            hc.wait_for(lambda: "volumeUp" in d.bar("feed"), 3)
            say("volumeUp" in d.bar("feed"), f"the key for the volume is still the shell's: {d.bar('feed')[:200]}")

            # Row 4: a second screen, black until it has a surface.
            added = d.do("test_screen_add", width=1280, height=720)["output"]
            say(*d.shows((BLACK, BLACK, BLACK), added), "a screen plugged in meanwhile shows black, never the desktop")
            d.draws("second", "screen=1")
            say(*d.shows((BLACK, BLACK, PANEL), added), "and the program's surface once it has one")
            d.do("test_screen_remove", output=added)

            # Row 9: locked and unlocked.
            d.key(CTRL, LOGO, Q)
            say(hc.stage_is(d.ctl, "locked"), f"the screen locks over setup: {hc.lock_state(d.ctl)}")
            say(not hc.close(d.colors()[2], PANEL), f"and setup is not seen on the locked screen: {d.colors()}")
            d.do("unlock")
            say(*d.shows((BLACK, BLACK, PANEL)), "unlocking comes back to setup")
            d.do("test_lock", event="sleep")
            say(hc.stage_is(d.ctl, "locked"), f"a sleep locks it too: {hc.lock_state(d.ctl)}")
            say(hc.wait_for(lambda: not hc.close(d.colors()[2], PANEL), 3), f"and over setup: {d.colors()}")
            d.do("unlock")
            say(*d.shows((BLACK, BLACK, PANEL)), "and it is there after")
            was = int(d.panel("keys").split()[1])
            d.key(A)
            say(hc.wait_for(lambda: int(d.panel("keys").split()[1]) == was + 1, 2), f"and the keyboard is the program's again: {d.panel('keys')}")

            # Another person brought forward, and this one back.
            d.do("test_lock", event="away")
            say(hc.stage_is(d.ctl, "locked"), f"another person brought forward locks it: {hc.lock_state(d.ctl)}")
            d.do("test_lock", event="front")
            d.do("unlock")
            say(*d.shows((BLACK, BLACK, PANEL)), "and coming back finds setup")

            # Row 5: only the field's removal ends it.
            for what in ("damaged", None):
                d.said(what)
                time.sleep(1.0)
                say(d.at()["at"] == "up" and d.shows((BLACK, BLACK, PANEL))[0], f"a list that is {what or 'removed'} does not end it: {d.at()}")

            # The end, with a key and a button held on the panel (the press that confirmed the last choice).
            d.do("test_key", code=B, state="press")
            d.do("test_button", x=400, y=300, state="press")
            released, buttoned = int(d.panel("keys").split()[5]), d.presses()
            d.said("done")
            say(hc.wait_for(lambda: d.at()["at"] != "up", 3), f"the field gone ends it: {d.at()}")
            ended = time.monotonic()
            say(*d.shows((BAR, UNDER, PANEL), timeout=1.5), "the desktop is there at once, under the program's surface")
            d.do("test_key", code=B, state="release")
            d.do("test_button", x=120, y=380, state="release")
            time.sleep(0.3)
            buttons = [e for e in d.pointer_events() if e.get("k") == "button"]
            held, keys = app("enter-keys"), app("keys").split()
            say(not buttons and held.split() == ["held"] and (keys[1], keys[5]) == (keys_before.split()[1], keys_before.split()[5]),
                f"what was held down as setup ended reaches no window as it goes up: {buttons}, {held}, {keys}")
            say(int(d.panel("keys").split()[5]) == released + 1, f"and the program was told that the key went up: {d.panel('keys')} after {released} releases")
            say(d.presses() == buttoned + 1, f"and that the button did: {d.panel('pointer')} after {buttoned}")
            now = d.at()
            say(now["at"] == "leaving" and now["runs"], f"the program still fades out: {now}")
            # (Where the fading panel is, over the window.)
            say(app("kfocus") == "kfocus main", f"and the desktop has the keyboard meanwhile: {app('kfocus')}")
            d.do("test_click", x=300, y=380)
            say(hc.wait_for(lambda: [e for e in d.pointer_events() if e.get("k") == "button"], 2),
                f"and a press where the panel still is goes to the window: {d.pointer_events()}")
            hc.wait_for(lambda: not d.at()["runs"], 4)
            took = time.monotonic() - ended
            say(not d.at()["runs"] and d.at()["at"] == "off" and 1.0 < took < 3.5, f"the program is ended after 2 s: {d.at()} at {took:.1f} s")
            say(*d.shows((BAR, UNDER, UNDER)), "and the desktop is whole")
            d.said("due")
            time.sleep(1.0)
            say(d.at()["at"] == "off" and len(d.logged("shell process `setup` started")) == 1, f"a later \"due\" covers no shown desktop: {d.at()}")
        finally:
            d.stop()

    def fails():
        """Row 7: a program that ends at once, and one that draws nothing."""
        for name, command, env in (("ends", "/usr/bin/false", {}), ("mute", None, {"ROUGE_COMPOSITOR_TEST_PERSONAL_SETUP_DRAWS_MS": "1500"})):
            d = Desk("wayland-ps-" + name, command=command, env=env)
            try:
                began = time.monotonic()
                d.bar = hc.ShellProbe(d.listeners["bar"])
                d.bar("layer bar top 0 40 00cc00 anchor=tlr exclusive=40")
                hc.wait_for(lambda: d.at()["at"] == "off", 8)
                took = time.monotonic() - began
                got = d.at()
                say(got["at"] == "off" and not got["runs"] and took < 5 and d.logged("it stays due"),
                    f"a program that {'draws nothing' if name == 'mute' else name} gives the person the desktop: {got} at {took:.1f} s, {d.logged('personal setup')}")
                say(hc.close(d.colors()[0], BAR), f"which is seen: {d.colors()}")
                if name == "ends":
                    say(len(d.logged("shell process `setup`", "starting it again")) == 2, f"after three ends: {d.logged('shell process `setup`')}")
                file = os.path.join(d.list, f"{os.getuid()}.json")
                say("personal_setup" in open(file).read(), "and the field is as it was")
            finally:
                d.stop()

    def dies():
        """Row 6, and a compositor that died twice."""
        d = Desk("wayland-ps-dies")
        try:
            for n in (1, 2):
                d.is_up()
                d.draws()
                say(*d.shows((BLACK, BLACK, PANEL)), f"setup is shown at sign-in {n}")
                d.stop(kill=True)
                d = Desk(f"wayland-ps-dies-{n}", again=d)
            time.sleep(0.5)
            say(d.at()["at"] == "off" and d.logged("2 compositors ended"), f"after two compositors that died while it showed, the next does not show it: {d.at()}")
            d.stop()
            d = Desk("wayland-ps-dies-3", again=d)
            time.sleep(0.5)
            say(d.at()["at"] == "off", f"and not the one after it: {d.at()}")
        finally:
            d.stop()
        d = Desk("wayland-ps-clean")
        try:
            d.is_up()
            d.draws()
            for n in (1, 2, 3):
                d.stop()
                d = Desk(f"wayland-ps-clean-{n}", again=d)
                time.sleep(0.3)
                got = d.at()
                if not say(got["at"] == "up", f"a compositor that ends in order is no death: shown again, time {n}: {got}"):
                    break
                d.is_up()
        finally:
            d.stop()

    def way_back():
        """Row 8."""
        d = Desk("wayland-ps-back")
        try:
            d.is_up()
            d.draws()
            app = d.under()
            say(*d.shows((BLACK, BLACK, PANEL)), "setup covers")
            os.kill(d.pid(), signal.SIGSTOP)
            keys_before = app("keys").split()
            d.key(LOGO, ESC)
            hc.wait_for(lambda: d.at()["at"] == "off", 2)
            got = d.at()
            say(got["at"] == "off" and not got["runs"], f"Command-Escape puts it away, under a stopped program: {got}")
            say(*d.shows((BAR, UNDER, UNDER)), "and the desktop is there")
            d.do("test_key", code=A, state="press")
            d.do("test_key", code=A, state="release")
            say(app("kfocus") == "kfocus main" and int(app("keys").split()[1]) == int(keys_before[1]) + 1,
                f"with the keys its window's, and no Escape among them: {keys_before} then {app('keys')}")
            d.stop()
            d = Desk("wayland-ps-back-again", again=d)
            time.sleep(0.5)
            say(d.at()["at"] == "off" and d.logged("put away for this sign-in"), f"a compositor that starts again in this sign-in does not show it: {d.at()}")
        finally:
            d.stop()

    def line():
        """T2964: the program's own line has the screens, the main one first, and a level after a key for it."""
        d = Desk("wayland-ps-line", locks=True)

        def said(cmd="feed", of=None):
            r = (of or d.panel)(cmd)
            return [json.loads(l) for l in json.loads(r)["lines"]] if r.startswith("{") else []

        def screens():
            found = [l["screens"] for l in said() if "screens" in l]
            return found[-1] if found else None

        def levels():
            return [l for l in said() if "level" in l]

        def tell(kind, at=10000, muted=False):
            """The desktop's program says how a level stands."""
            text = json.dumps({"level": kind, "at": at, "muted": muted}, separators=(",", ":")) + "\n"
            d.bar("feed-write " + text.encode().hex())

        def is_asked():
            states = [l for l in said(of=d.bar) if "focus" in l]
            return bool(states) and states[-1].get("levels") is True

        def told(kind, key=None, **how):
            """What the program has more after a key, if any, and the desktop's program's word."""
            was = len(levels())
            if key:
                d.key(key)
            tell(kind, **how)
            hc.wait_for(lambda: len(levels()) > was, 0.6)
            return levels()[was:]

        try:
            d.is_up()
            d.draws()
            say(*d.shows((BLACK, BLACK, PANEL)), "setup covers, with its line")
            say(hc.wait_for(lambda: screens() is not None, 3) and said()[0] == {"setup": 1} and len(screens()) == 1,
                f"its program is told the line's version and then the screens: {said()}")
            main = screens()[0]
            second = d.do("test_screen_add", width=1280, height=720)["output"]
            say(hc.wait_for(lambda: screens() == [main, second], 3), f"a screen plugged in is said, after the main one: {screens()}")
            third = d.do("test_screen_add", width=640, height=480)["output"]
            say(hc.wait_for(lambda: screens() == [main, second, third], 3), f"and another: {screens()}")
            d.do("test_screen_remove", output=second)
            say(hc.wait_for(lambda: screens() == [main, third], 3), f"one taken away is said: {screens()}")
            d.do("test_screen_remove", output=main)
            say(hc.wait_for(lambda: screens() == [third], 3), f"and the main one taken away leaves another first: {screens()}")

            say(hc.wait_for(is_asked, 3), "the desktop's program is asked how a level stands")
            was = told("volume")
            say(was == [], f"a level with no key, as at the first reading or from an app, is not passed on: {was}")
            for name, code, kind, how in (("Volume Up at full", 115, "volume", {}), ("Mute", 113, "volume", {"at": 10000, "muted": True}),
                                          ("Brightness Up", 225, "brightness", {"at": 5000}), ("the keyboard's light", 230, "keyboard", {"at": 0})):
                got = told(kind, code, **how)
                say(got == [{"level": kind, "at": how.get("at", 10000), "muted": how.get("muted", False)}], f"{name} gives the program the level: {got}")
            got = told("brightness", 115)
            say(got == [], f"nor one of another level than the key's, as a screen that dims by itself: {got}")
            d.key(115)
            was = len(levels())
            for _ in range(8):
                tell("volume")
            time.sleep(0.6)
            say(len(levels()) - was == 4, f"a key gives four lines at most: {len(levels()) - was}")
            d.key(115)
            time.sleep(1.2)
            got = told("volume")
            say(got == [], f"and none a second after it: {got}")

            d.key(115)
            d.key(CTRL, LOGO, Q)
            # Told at once, while the key is still fresh: the screen is shut from the shortcut on.
            got = told("volume")
            say(got == [], f"a key just before the lock gives setup's program nothing once locked: {got}")
            say(hc.stage_is(d.ctl, "locked"), f"locked over setup: {hc.lock_state(d.ctl)}")
            got = told("volume", 115)
            say(got == [], f"the locked screen's program alone is told there, not setup's: {got}")
            d.do("unlock")
            say(hc.stage_is(d.ctl, "open"), f"opened: {hc.lock_state(d.ctl)}")
            got = told("volume", 115)
            say(len(got) == 1, f"and setup's again after: {got}")

            d.said("done")
            say(hc.wait_for(lambda: d.at()["at"] == "leaving", 3), f"setup leaves: {d.at()}")
            got = told("volume", 115)
            say(got == [], f"nothing is said on the line as setup leaves: {got}")
            say(hc.wait_for(lambda: not is_asked(), 3), "and the desktop's program is asked no longer")
            extra = [l for l in said() if not set(l) <= {"setup", "screens", "level", "at", "muted"}]
            say(extra == [], f"nothing else of the desktop was ever on the line: {extra}")
        finally:
            d.stop()

    ordinary()
    line()
    covers()
    fails()
    dies()
    way_back()
