"""A TRIAL for T741, not for landing: an Electron app that has one menu for the whole app, with two windows. Are the menus
that it registers for its windows the same, row for row? And which window does an item act on that is chosen in one
window's menu while the other window is in front?

ONE_MENU_APPS: a JSON file, a list of {name, command, env}. The app opens A and B at its start, and writes `RAN item |
the window it was given | the one with the focus`."""
import importlib.util, json, os, signal, subprocess, time

SECONDS = (300, 300)
MENU = "com.canonical.dbusmenu"


def other_step(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(os.path.dirname(os.path.abspath(__file__)), name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-one-menu")
    os.makedirs(rt, 0o700)
    registrar = other_step("windows_trial").Registrar()
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-one-menu-{renderer}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ())
    variant = registrar.GLib.Variant

    def windows():
        return sorted((w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]), key=lambda w: w["id"])

    def in_front():
        return next((w["title"] for w in windows() if w["focused"]), None)

    def front(title):
        window = next(w for w in windows() if w["title"] == title)
        hc.told_to(ctl, {"cmd": "test_focus", "id": window["id"]})
        hc.wait_for(lambda: in_front() == title, 5, 0.02)
        time.sleep(0.5)

    def call(at, member, args):
        return registrar.bus.call_sync(*at, MENU, member, args, None, 0, 2000, None).unpack()

    def whole(at):
        """The menu's rows, each with its number: what is filled as it opens is opened."""
        def read(id_, place):
            call(at, "AboutToShow", variant("(i)", (id_,)))
            rows = []
            for number, says, _ in call(at, "GetLayout", variant("(iias)", (id_, 1, [])))[1][2]:
                rows.append((place + (says.get("label", says.get("type", "?")),), {k: v for k, v in sorted(says.items())}, number))
                if says.get("children-display"):
                    rows += read(number, rows[-1][0])
            return rows
        return read(0, ())

    def press(at, label):
        number = next((n for place, _, n in whole(at) if place[-1].replace("_", "") == label), None)
        if number is None:
            return "NOT IN THE MENU"
        since = len(ran())
        call(at, "Event", variant("(isvu)", (number, "clicked", variant("i", 0), 0)))
        hc.wait_for(lambda: len(ran()) > since, 2, 0.02)
        return ran()[since:]

    def ran():
        return [l.strip() for l in open(out, errors="replace") if l.startswith("RAN")]

    try:
        for app in json.load(open(os.environ["ONE_MENU_APPS"])):
            registrar.menus.clear()
            out = os.path.join(rt, "app.log")
            env = dict(os.environ, XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY=cenv["WAYLAND_DISPLAY"], XDG_SESSION_TYPE="wayland", XDG_CURRENT_DESKTOP="Rouge",
                       XDG_ACTIVATION_TOKEN=hc.ask(ctl, {"cmd": "test_token"})["token"], HOME=rt, **app["env"])
            env.pop("DISPLAY", None)
            p = subprocess.Popen(app["command"], env=env, cwd=rt, stdin=subprocess.PIPE, stdout=open(out, "w"), stderr=subprocess.STDOUT, start_new_session=True)
            print(f"APP {app['name']}", flush=True)
            try:
                if not hc.wait_for(lambda: len(windows()) == 2 and len(registrar.menus) == 2, 40, 0.05):
                    print(f"  BROKEN: {windows()} {registrar.menus} {open(out, errors='replace').read()[-900:]}", flush=True)
                    continue
                time.sleep(1.5)
                titles = [w["title"] for w in windows()]
                print(f"  windows {titles}, registered {[(n, path) for (_, n), (_, path) in sorted(registrar.menus.items(), key=lambda m: m[0][1])]}, by {len({s for s, _ in registrar.menus})} connection(s)", flush=True)
                # (Both shown in the order they were made: the numbers are in the windows' order, as measured.)
                at = {t: (sender, path) for t, ((sender, _), (_, path)) in zip(titles, sorted(registrar.menus.items(), key=lambda m: m[0][1]))}
                rows = {t: whole(at[t]) for t in titles}
                a, b = ([(place, says) for place, says, _ in rows[t]] for t in titles)
                print(f"  rows {len(a)} and {len(b)}, the same {a == b}, their numbers too {[n for *_, n in rows[titles[0]]] == [n for *_, n in rows[titles[1]]]}", flush=True)
                for x, y in zip(a, b):
                    if x != y:
                        print(f"    differs: {x} {y}", flush=True)
                print(f"  {[' > '.join(place) for place, _ in a]}", flush=True)
                for first in titles:
                    front(first)
                    a, b = ([(place, says) for place, says, _ in whole(at[t])] for t in titles)
                    print(f"  {first} in front: the same {a == b}", flush=True)
                    for of in titles:
                        for label in app["items"]:
                            print(f"  {first} in front ({in_front()}), {label!r} chosen in the menu of {of}: {press(at[of], label)}", flush=True)
                a, b = ([(place, says) for place, says, _ in whole(at[t])] for t in titles)
                print(f"  after the presses: the same {a == b}", flush=True)
                for label in app["roles"]:
                    before = {w["title"]: (w["x"], w["y"], w["width"], w["height"], w.get("state")) for w in windows()}
                    first, of = titles[1], titles[0]
                    front(first)
                    said = press(at[of], label)
                    time.sleep(1.5)
                    after = {w["title"]: (w["x"], w["y"], w["width"], w["height"], w.get("state")) for w in windows()}
                    print(f"  {first} in front, the role {label!r} chosen in the menu of {of}: {said}, changed {[t for t in titles if before.get(t) != after.get(t)]}, there now {list(after)}", flush=True)
                    if len(after) < 2:
                        break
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
        hc.check(True, f"{renderer}: ONE MENU read (T741)")
    finally:
        registrar.loop.quit()
        hc.stop(comp, log)
