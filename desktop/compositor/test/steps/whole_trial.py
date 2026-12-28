"""A TRIAL for T741, not for landing: real apps, our compositor's feed and `rouge-menus`, with this step in the shell's
place. Of each app: which menus the desktop would show, how long they took, and whether an item that is chosen runs in it.

WHOLE_APPS: a JSON file, a list of {name, command, env, item, windows}; WHOLE_HELPER: rouge-menus."""
import json, os, re, signal, socket, subprocess, threading, time

SECONDS = (200, 200)
BAR = "org.rouge.Shell.menu-bar"


class Helper:
    def __init__(self, env):
        self.p = subprocess.Popen([os.environ["WHOLE_HELPER"]], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env)
        self.said = []
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        for line in self.p.stdout:
            self.said.append((time.monotonic(), json.loads(line)))

    def say(self, line):
        self.p.stdin.write((json.dumps(line) + "\n").encode())
        self.p.stdin.flush()

    def wait(self, since, want, seconds):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            for at, line in list(self.said)[since:]:
                if want(line):
                    return at, line
            time.sleep(0.005)
        return None, None


def flat(items, place=()):
    for i in items:
        yield " > ".join([*place, i.get("title", "-")]), i
        yield from flat(i.get("items", []), (*place, i.get("title", "-")))


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-whole")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "bar.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "bar.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\napp_menus = yes\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-whole-{renderer}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", folder))
    helper, bar, n = None, None, 0
    say = lambda ok, what: hc.check(ok, f"{renderer}: WHOLE {what} (T741)")

    def lines():
        return [json.loads(l) for l in json.loads(bar("feed"))["lines"]]

    def focus():
        return [v for v in lines() if "focus" in v][-1]["focus"]

    def windows():
        return [w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]

    def click(x, y):
        for s in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": x, "y": y, "state": s})

    def look(app, seconds=6):
        """The window in front, told as the shell tells it: its menus' titles, and the whole."""
        since, told, end = len(helper.said), None, time.monotonic() + seconds
        last = None
        while time.monotonic() < end:
            now = focus()
            front = now and {k: now[k] for k in ("window", "isOnly", "client", "menus") if k in now}
            if front != last:
                helper.say({"front": front})
                last, since, told = front, len(helper.said), time.monotonic()
            at, line = helper.wait(since, lambda l: l.get("state") == "ready" and l.get("window") == (front or {}).get("window") and "menu" not in l and "all" not in l, 0.2)
            if line:
                time.sleep(1.5)
                if focus() and {k: focus()[k] for k in ("window", "isOnly", "client", "menus") if k in focus()} != last:
                    continue
                line = [l for _, l in helper.said[since:] if l.get("state") == "ready" and "menu" not in l and "all" not in l][-1]
                return last, line, round((at - told) * 1000, 1)
        return last, None, None

    def choose(app, front, line, item, out):
        nonlocal n
        since = len(helper.said)
        began = time.monotonic()
        helper.say({"window": line["window"], "binding": line["binding"], "all": True})
        at, whole = helper.wait(since, lambda l: l.get("all") and l.get("binding") == line["binding"], 5)
        if not whole or whole["state"] != "ready":
            return say(False, f"{app['name']}: the whole menu, {whole}")
        every = list(flat(whole["items"]))
        print(f"    whole in {(at - began) * 1000:.0f} ms, {len(every)} items: {[t for t, _ in every][:12]}", flush=True)
        found = [(t, i) for t, i in every if re.search(item, t) and not i.get("isDisabled")]
        if not found:
            return say(False, f"{app['name']}: no item like {item!r}")
        title, chosen = found[0]
        before = app["seen"](out)
        new = lambda: [x for x in app["seen"](out)[len(before) if app.get("writes") else 0:] if app.get("writes") or x not in before]
        n += 1
        click(700, 10)
        pressed = time.monotonic()
        bar("feed-write " + (json.dumps({"app_menu": "press", "window": line["window"], "n": n}) + "\n").encode().hex())
        answers = lambda: [v["app_menu"] for v in lines() if v.get("n") == n and "app_menu" in v]
        hc.wait_for(answers, 3, 0.005)
        now = time.monotonic()
        answer = answers()
        if answer == ["now"]:
            helper.say({"window": line["window"], "binding": line["binding"], "press": chosen["id"]})
        hc.wait_for(new, 5, 0.01)
        ran = time.monotonic()
        got = new()
        refused = [l for _, l in helper.said[since:] if l.get("state") == "refused"]
        say(answer == ["now"] and got and not refused, f"{app['name']}: {title!r} chosen, answered {answer} after {(now - pressed) * 1000:.0f} ms, ran {got} {(ran - now) * 1000:.0f} ms later, refused {refused}")

    def opened(_):
        return [w["title"] for w in windows()]

    def wrote(out):
        with open(out, errors="replace") as f:
            return [l.strip() for l in f if l.startswith("RAN")]

    def told(path):
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.settimeout(5)
            s.connect(path)
            s.sendall(b"null\n")
            return json.loads(s.makefile().readline())["ran"]

    try:
        bar = hc.ShellProbe(listener)
        bar(f"layer {BAR} top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        helper = Helper(dict(os.environ))
        helper.say({"own": True})
        _, owned = helper.wait(0, lambda l: "registrar" in l, 5)
        say(owned == {"registrar": "owned"}, f"the registrar's name: {owned}")
        time.sleep(0.5)
        for app in json.load(open(os.environ["WHOLE_APPS"])):
            app["seen"] = (lambda _: told(app["sock"])) if app.get("sock") else wrote if app.get("writes") else opened
            app["writes"] = bool(app.get("writes") or app.get("sock"))
            out = os.path.join(rt, "app.log")
            token = hc.ask(ctl, {"cmd": "test_token"})["token"]
            env = dict(os.environ, XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY=cenv["WAYLAND_DISPLAY"], XDG_SESSION_TYPE="wayland", XDG_CURRENT_DESKTOP="Rouge", XDG_ACTIVATION_TOKEN=token, HOME=rt, **app["env"])
            for name in ("DISPLAY", "QT_QPA_PLATFORMTHEME"):
                env.pop(name, None)
            env.update(app["env"])
            p = subprocess.Popen(app["command"], env=env, cwd=app.get("cwd", rt), stdout=open(out, "w"), stderr=subprocess.STDOUT, start_new_session=True)
            try:
                if not hc.wait_for(lambda: len(windows()) >= app.get("windows", 1), 40, 0.05):
                    say(False, f"{app['name']}: BROKEN, windows {windows()}: {open(out, errors='replace').read()[-1200:]}")
                    continue
                time.sleep(1)
                for w in windows()[:app.get("windows", 1)]:
                    click(w["x"] + w["width"] / 2, w["y"] + w["height"] - 6)
                    time.sleep(0.4)
                    front, line, took = look(app)
                    titles = line and [i.get("title") for i in line["items"]]
                    print(f"APP {app['name']} | window {w['title']!r} | front {json.dumps(front)} | titles {titles} | {took} ms", flush=True)
                    say(bool(line) == app.get("has", True), f"{app['name']}: menus {titles}, wanted {'some' if app.get('has', True) else 'none'}")
                    if line:
                        choose(app, front, line, app["item"], out)
                        time.sleep(0.5)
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
    finally:
        if helper:
            helper.p.stdin.close()
            helper.p.wait(5)
        if bar:
            bar.close()
        hc.stop(comp, log)
