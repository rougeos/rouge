"""A TRIAL for T741, not for landing: which window a menu belongs to that an app registers with `RegisterWindow(number,
path)`, when the app has several windows. Nobody says, so this only counts: each window and its menu have the same
name, and after each thing that the app does, the windows by the compositor's numbers are put beside the menus, once by
the number that the app gave and once by the order in which they came.

WINDOWS_APPS: a JSON file, a list of {name, command, env}. An app reads lines: new, bare (a window with no menu), make
(not shown), show, hide, close, menu (gives a bare one its menu), popup, child."""
import json, os, signal, subprocess, threading, time

SECONDS = (300, 300)
REGISTRAR, MENU = "com.canonical.AppMenu.Registrar", "com.canonical.dbusmenu"
XML = """<node><interface name="com.canonical.AppMenu.Registrar">
<method name="RegisterWindow"><arg type="u" direction="in"/><arg type="o" direction="in"/></method>
<method name="UnregisterWindow"><arg type="u" direction="in"/></method>
<method name="GetMenuForWindow"><arg type="u" direction="in"/><arg type="s" direction="out"/><arg type="o" direction="out"/></method>
<signal name="WindowRegistered"><arg type="u"/><arg type="s"/><arg type="o"/></signal>
<signal name="WindowUnregistered"><arg type="u"/></signal></interface></node>"""
STORIES = {
    "one after the other": ["new A", "new B", "new C"],
    "the first two at once": ["new A;new B", "new C"],
    "shown in the other order": ["make A;make B;make C", "show C", "show B", "show A"],
    "the middle one closes, a new one opens": ["new A", "new B", "new C", "close B", "new D"],
    "the first one closes": ["new A", "new B", "close A", "new C"],
    "one without a menu between": ["new A", "bare B", "new C"],
    "one gets its menu late": ["bare A", "new B", "menu A"],
    "hidden, and shown again": ["new A", "new B", "hide A", "show A"],
    "a popup and a child between": ["new A", "popup A", "child B A", "new C"],
}


class Registrar:
    def __init__(self):
        import gi
        gi.require_version("Gio", "2.0")
        from gi.repository import Gio, GLib
        self.Gio, self.GLib, self.menus, self.count, self.log = Gio, GLib, {}, 0, []
        self.bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
        info = Gio.DBusNodeInfo.new_for_xml(XML).interfaces[0]
        self.bus.register_object("/com/canonical/AppMenu/Registrar", info, self.called, None, None)
        Gio.bus_own_name_on_connection(self.bus, REGISTRAR, Gio.BusNameOwnerFlags.NONE, None, None)
        self.loop = GLib.MainLoop()
        threading.Thread(target=self.loop.run, daemon=True).start()

    def called(self, conn, sender, path, interface, method, args, invocation):
        args = args.unpack()
        self.log.append(f"{method}{args}")
        if method == "RegisterWindow":
            self.count += 1
            self.menus[(sender, args[0])] = (self.count, args[1])
        elif method == "UnregisterWindow":
            self.menus.pop((sender, args[0]), None)
        invocation.return_value(self.GLib.Variant("(so)", ("", "/")) if method == "GetMenuForWindow" else None)

    def name_of(self, sender, path):
        """The menu's own word for its window: its first title."""
        try:
            ask = lambda member, args: self.bus.call_sync(sender, path, MENU, member, args, None, 0, 1000, None).unpack()
            ask("AboutToShow", self.GLib.Variant("(i)", (0,)))
            layout = ask("GetLayout", self.GLib.Variant("(iias)", (0, 1, [])))[1]
            return layout[2][0][1].get("label", "?").replace("&", "").replace("_", "") if layout[2] else "(empty)"
        except self.GLib.Error as e:
            return f"({e.message.split(':')[-1].strip()[:50]})"


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-windows")
    os.makedirs(rt, 0o700)
    registrar = Registrar()
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-windows-{renderer}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ())

    def windows():
        return sorted((w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]), key=lambda w: w["id"])

    tally = {}
    try:
        for app in json.load(open(os.environ["WINDOWS_APPS"])):
            for story, steps in STORIES.items():
                registrar.menus.clear(), registrar.log.clear()
                out = os.path.join(rt, "app.log")
                token = hc.ask(ctl, {"cmd": "test_token"})["token"]
                env = dict(os.environ, XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY=cenv["WAYLAND_DISPLAY"], XDG_SESSION_TYPE="wayland", XDG_CURRENT_DESKTOP="Rouge", XDG_ACTIVATION_TOKEN=token, HOME=rt)
                for name in ("DISPLAY", "QT_QPA_PLATFORMTHEME"):
                    env.pop(name, None)
                env.update(app["env"])
                p = subprocess.Popen(app["command"], env=env, cwd=rt, stdin=subprocess.PIPE, stdout=open(out, "w"), stderr=subprocess.STDOUT, start_new_session=True)
                print(f"STORY {app['name']} | {story}", flush=True)
                try:
                    if not hc.wait_for(lambda: "READY" in open(out, errors="replace").read(), 40, 0.05):
                        print(f"  BROKEN: {open(out, errors='replace').read()[-900:]}", flush=True)
                        continue
                    for do in steps:
                        since = len(registrar.log)
                        p.stdin.write("".join(f"{one}\n" for one in do.split(";")).encode())
                        p.stdin.flush()
                        time.sleep(1.5)
                        there = [w["title"] for w in windows()]
                        menus = [(number, came, registrar.name_of(sender, path), path) for (sender, number), (came, path) in list(registrar.menus.items())]
                        by_number = [m[2] for m in sorted(menus)]
                        by_coming = [m[2] for m in sorted(menus, key=lambda m: m[1])]
                        has_menu = [t for t in there if not t.startswith("bare")]
                        verdict = {}
                        for rule, order in (("number", by_number), ("coming", by_coming)):
                            verdict[rule] = "other count" if len(order) != len(there) else "right" if order == there else "WRONG"
                        for rule, v in verdict.items():
                            tally.setdefault((app["name"], rule), {}).setdefault(v, 0)
                            tally[(app["name"], rule)][v] += 1
                        print(f"  {do:24} windows {there} | by number {by_number} {verdict['number']} | by coming {by_coming} {verdict['coming']} | among those with menus {'right' if by_number == has_menu else 'no'} | {[m[0] for m in sorted(menus)]} | {registrar.log[since:]}", flush=True)
                finally:
                    for sig in (signal.SIGTERM, signal.SIGKILL):
                        try:
                            os.killpg(p.pid, sig)
                        except ProcessLookupError:
                            break
                        try:
                            p.wait(5)
                        except subprocess.TimeoutExpired:
                            continue
                    hc.wait_for(lambda: not windows(), 10)
        for (name, rule), counts in tally.items():
            print(f"TALLY {name} | by {rule} | {counts}", flush=True)
        hc.check(bool(tally), f"{renderer}: WINDOWS counted (T741)")
    finally:
        registrar.loop.quit()
        hc.stop(comp, log)
