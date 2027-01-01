"""A person's view of Settings, the folder dialog and the computer, shared by the scenarios."""
import json
import time
import traceback

RE = "/usr/libexec/rouge-environments/rouge-env"
ENVS = "settings-environments"
RESULTS = []


def verdict(step, good, **facts):
    RESULTS.append((step, bool(good)))
    print(f"STEP {'PASS' if good else 'FAIL'} {step} | {json.dumps(facts, default=str, ensure_ascii=False)[:1800]}", flush=True)
    return bool(good)


def say(*words):
    print("note:", *words, flush=True)


def summary():
    bad = [s for s, ok in RESULTS if not ok]
    print(f"SUMMARY {len(RESULTS) - len(bad)} passed, {len(bad)} failed: {bad}")


def part(p, name, fn):
    print(f"#### {name}", flush=True)
    try:
        fn()
    except Exception:  # noqa: BLE001
        traceback.print_exc()
        verdict(name + ": the script ran to its end (NOT a product verdict)", False)
        try:
            p.shot("stopped-" + name.split()[0])
            p.dump(name)
            p.d.key("esc")
            time.sleep(1)
        except Exception:  # noqa: BLE001
            traceback.print_exc()


class Person:
    def __init__(self, d):
        self.d = d
        self.u = None

    def shot(self, name):
        try:
            self.d.shot(name)
        except Exception as e:  # noqa: BLE001
            say("no picture", name, e)

    # -- reading
    def ui(self):
        self.u = self.d.call("ui", timeout=120)
        return self.u

    def window(self, app):
        """The window a press on APP's tree lands in: the newest of them."""
        ws = sorted((w for w in self.u["windows"] if w["app_id"] == app), key=lambda w: w["id"])
        return ws[-1] if ws else None

    def nodes(self, tree="Settings"):
        return self.u["trees"].get(tree, [])

    def node(self, nid, tree="Settings"):
        return next((n for n in self.nodes(tree) if n[0] == nid), None)

    def texts(self, tree="Settings"):
        out = []
        for n in self.nodes(tree):
            if n[2] and n[2] not in out:
                out.append(n[2])
        return out

    def find(self, word, tree="Settings"):
        return [t for t in self.texts(tree) if word in t]

    def dump(self, what):
        u = self.u or self.ui()
        print(f"---- dump: {what}\nwindows {json.dumps(u['windows'])}\nerrors {u['errors']}")
        for name, ns in u["trees"].items():
            for n in ns:
                if n[0] or n[2]:
                    print(name[0], json.dumps([n[0], n[1], n[2], n[3], n[4]], ensure_ascii=False))
        for n in u["shell"]:
            if n[0] or (n[2] and len(n[2]) > 2):
                print("D", json.dumps(n[:3] + n[3:4], ensure_ascii=False))

    def until(self, what, right, seconds=25, every=0.7):
        end = time.monotonic() + seconds
        while True:
            u = self.ui()
            try:
                if right(u):
                    return u
            except (KeyError, IndexError, TypeError, StopIteration, AttributeError):
                pass
            if time.monotonic() > end:
                self.dump(what)
                self.shot("timeout")
                raise TimeoutError(what)
            time.sleep(every)

    def wait_node(self, nid, tree="Settings", seconds=25):
        self.until(nid, lambda u: self.node(nid, tree), seconds)
        time.sleep(0.6)
        self.ui()
        return self.node(nid, tree)

    # -- acting
    def point(self, win, n):
        x, y, w, h = n[3]
        return win["x"] + x + w / 2, win["y"] + y + h / 2

    def wheel(self, win, button):
        self.d.events([self.d.pointer(win["x"] + win["width"] * 0.65, win["y"] + win["height"] / 2)], 0.1)
        for _ in range(3):
            for down in (True, False):
                self.d.events([[{"type": "btn", "data": {"down": down, "button": button}}]], 0.03)
        time.sleep(0.8)

    def press(self, nid, tree="Settings", app="com.rougeos.Settings", seconds=25, count=1):
        self.wait_node(nid, tree, seconds)
        for _ in range(8):
            n, win = self.node(nid, tree), self.window(app)
            x, y, w, h = n[3]
            middle = y + h / 2
            if middle > win["height"] - 8:
                self.wheel(win, "wheel-down")
            elif middle < 56 and not nid.startswith("settings-back"):
                self.wheel(win, "wheel-up")
            else:
                break
            self.ui()
        if "disabled" in (n[4] or []):
            say("pressing a control that reads as off:", nid)
        self.d.click(*self.point(win, n), count=count)
        time.sleep(1.0)
        self.ui()

    def type(self, text):
        names = {" ": "spc", ".": "dot", "-": "minus", "/": "slash", "_": "shift+minus", "\n": "ret", ">": "shift+dot"}
        for ch in text:
            self.d.key(("shift+" + ch.lower()) if ch.isupper() else names.get(ch, ch), 0.03)

    # -- the computer
    def sh(self, code, timeout=200, check=True):
        r = self.d.call("sh", code, str(timeout), timeout=timeout + 60)
        if check and r["rc"]:
            raise RuntimeError(f"guest sh {code[:80]}: {r['out'][-800:]}")
        return r["out"]

    def envs(self):
        out = self.sh(f"{RE} list")
        got = json.loads(out[out.index("["):]) if "[" in out and out.lstrip().startswith("[") else json.loads(out)
        got = got if isinstance(got, list) else got.get("environments", got)
        return {e["name"]: e for e in got}

    def in_env(self, eid, code, timeout=600):
        return self.sh(f"{RE} run {eid} -- sh -c '{code}' 2>&1", timeout=timeout, check=False)

    def hashes(self, *folders):
        return self.d.call("hashes", *folders, timeout=120)

    def dock(self, app):
        """A press on APP's icon in the dock."""
        self.ui()
        n = next(n for n in self.u["shell"] if n[0] == "dock-" + app)
        x, _, w, _ = n[3]
        self.d.click(x + w / 2, self.d.size[1] - 44)
        time.sleep(2)
        self.ui()

    # -- Settings
    def open_settings(self):
        self.sh("busctl --user --timeout=60 call com.rougeos.Settings /com/rougeos/Settings "
                "org.freedesktop.Application Activate 'a{sv}' 0")
        self.until("a Settings window", lambda u: self.window("com.rougeos.Settings") and self.node("settings-search"), 60)
        time.sleep(2)
        self.ui()
        if not self.window("com.rougeos.Settings")["focused"]:
            self.dock("com.rougeos.Settings")
        say("windows:", [(x["app_id"], x["focused"]) for x in self.u["windows"]])

    def area(self, name):
        self.ui()
        if self.node("settings-back") and name == "environments":
            self.press("settings-back")
        self.press("settings-area-" + name)

    def developer_mode_on(self):
        self.area("account")
        if self.node("settings-area-environments"):
            return
        say("account page:", self.texts())
        self.shot("account-before")
        self.press("settings-developer-mode")
        self.wait_node("settings-developer-enable-confirm")
        say("turn on dialog:", [t for t in self.texts() if len(t) > 25])
        self.shot("developer-dialog")
        self.press("settings-developer-password")
        self.type(self.d.password)
        time.sleep(0.5)
        self.press("settings-developer-enable-confirm")
        self.until("developer mode on", lambda u: self.node("settings-area-environments"), 60)
        time.sleep(2)
        self.ui()
        say("account page after:", self.texts())
        self.shot("account-after")

    def add_folder(self, testid, name):
        """Presses Add under Folders and chooses ~/NAME in the system's folder dialog."""
        before = len(self.u["windows"])
        self.press(testid)
        self.until("the folder dialog", lambda u: len(u["windows"]) > before and self.node("file-dialog-open", "Files"), 60)
        time.sleep(2)
        self.ui()
        self.shot("chooser-" + name)
        say("chooser:", self.window("com.rougeos.Files"), self.texts("Files")[:40])

        def row(u):
            return next((n for n in self.nodes("Files") if (n[0] or "").startswith("file-dialog") and
                         n[1] not in ("group",) and (n[2] == name or (n[0] or "").endswith("-" + name))), None)
        if not row(self.u):
            home = next((n for n in self.nodes("Files") if "sidebar" in (n[0] or "") and (n[0] or "").endswith("home")), None)
            if home:
                self.d.click(*self.point(self.window("com.rougeos.Files"), home))
                time.sleep(1.5)
        self.until(f"{name} in the dialog", row, 20)
        x, y = self.point(self.window("com.rougeos.Files"), row(self.u))
        self.d.click(x, y)
        time.sleep(1)
        self.ui()
        self.shot("chooser-chosen-" + name)
        self.press("file-dialog-open", "Files", "com.rougeos.Files")
        self.until("the dialog gone", lambda u: len(u["windows"]) == before, 30)
        time.sleep(1)
        self.ui()

    def remove_buttons(self, prefix):
        """(testid, path shown) of each folder row's minus."""
        return [(n[0], n[2]) for n in self.nodes() if (n[0] or "").startswith(prefix + "-remove-")]

    def add_environment(self, name, folders):
        """Through the dialog: Projects is there by default and is taken out unless asked for."""
        self.press(ENVS + "-new")
        self.wait_node(ENVS + "-name")
        say("add dialog:", self.texts())
        self.shot("add-dialog-" + name)
        default = self.remove_buttons(ENVS + "-draft")
        self.press(ENVS + "-name")
        self.type(name)
        for folder in folders:
            if folder != "Projects":
                self.add_folder(ENVS + "-draft-add", folder)
        if "Projects" not in folders:
            for tid, label in self.remove_buttons(ENVS + "-draft"):
                if "Projects" in (label or ""):
                    self.press(tid)
        say("add dialog before Add:", self.texts())
        self.shot("add-dialog-filled-" + name)
        self.press(ENVS + "-edit-confirm")
        self.until("the dialog closed", lambda u: not self.node(ENVS + "-name"), 40)
        time.sleep(2)
        self.ui()
        return default

    def to_list(self):
        """Back to the list of environments: by the Back button, else by the sidebar."""
        self.ui()
        if self.node("settings-back"):
            self.press("settings-back")
            if self.node("settings-back"):
                say("Back did not go back; leaving by the sidebar")
                self.press("settings-area-general")
                self.press("settings-area-environments")
        elif not self.node(ENVS + "-new"):
            self.press("settings-area-environments")
        self.wait_node(ENVS + "-new")

    def open_environment(self, eid):
        self.to_list()
        self.press(f"{ENVS}-{eid}")
        self.wait_node(ENVS + "-rename")
        time.sleep(2)
        self.ui()


def start(d):
    p = Person(d)
    d.call("setup", getattr(d, "account_size", "24G"), getattr(d, "role", "--admin"), timeout=900)
    f = d.call("facts")
    pin = getattr(d, "pin", "72fe67ec1c")
    verdict(f"the image is the one under test (kit {pin})", f["pin"].startswith(pin), **f)
    p.sh("mkdir -p Projects Alpha Beta Gamma Beside && echo project-file > Projects/projects.txt && echo alpha-file > Alpha/alpha.txt "
         "&& mkdir -p Alpha/deep && echo deep-file > Alpha/deep/deep.txt && echo beta-file > Beta/beta.txt && echo gamma-file > Gamma/gamma.txt "
         "&& echo secret-beside > Beside/secret.txt && echo secret-home > secret-at-home.txt")
    time.sleep(8)
    p.ui()
    say("at the start:", [(x["app_id"], x["focused"]) for x in p.u["windows"]], p.u["errors"])
    return p
