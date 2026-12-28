"""T1683, a trial and not a check: one click on LibreOffice Writer's Paste button, its window behind,
right after something new is copied in another app. With the compositor's order as it is and with four
others (`T1683` in its environment): what the app is told, what it asks, and what is in the file.
An order that ends in `+tap` has the press and the release at once, as a tap on a touchpad.

    writer.py ROOT FILES SHIM BINARY ORDER...
"""
import base64, json, os, re, select, shutil, signal, subprocess, sys, tempfile, time
sys.path.insert(0, os.environ["TOOLKITS"])
import toolkits

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT, FILES, SHIM, BINARY = (os.path.abspath(p) for p in sys.argv[1:5])
CTRL, A, C, S, V, ENTER, END, LEFT = 29, 30, 46, 31, 47, 28, 107, 0x110
AT = (327, 75)   # Writer's Paste button
XCU = '<?xml version="1.0" encoding="UTF-8"?>\n<oor:items xmlns:oor="http://openoffice.org/2001/registry" xmlns:xs="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><item oor:path="/org.openoffice.Office.Common/Save/Document"><prop oor:name="WarnAlienFormat" oor:op="fuse"><value>false</value></prop></item></oor:items>\n'
PLAIN = ("text/plain;charset=utf-8", "text/plain", "UTF8_STRING", "STRING", "TEXT")
TOLD = r"pointer[#@]\d+\.button|keyboard[#@]\d+\.(enter|leave)|device[#@]\d+\.selection|offer[#@]\d+\.receive|source[#@]\d+\.(cancelled|send)|set_selection|SHIM|WARNING|CRITICAL"


class Trial:
    def __init__(self, order):
        self.order, self.is_tap = order, order.endswith("+tap")
        os.environ["T1683"] = order.removesuffix("+tap")
        self.work = tempfile.mkdtemp(prefix="t1683-")
        self.comp, self.rt, self.ctl = toolkits.start_compositor(BINARY, self.work, 1)
        self.h, _ = self.start([sys.executable, HERE + "/holder.py"], {"GSK_RENDERER": "cairo"}, "holder", subprocess.PIPE)
        self.hw = self.window(set())["id"]
        os.makedirs(self.work + "/lo/user")
        open(self.work + "/lo/user/registrymodifications.xcu", "w").write(XCU)
        open(self.work + "/t.txt", "w").write("some words")
        self.copy("before", True)
        before = {w["id"] for w in self.wins()}
        self.a, self.log = self.start([ROOT + "/usr/lib64/libreoffice/program/soffice", f"-env:UserInstallation=file://{self.work}/lo", "--norestore", "--nologo", "--writer", self.work + "/t.txt"],
                                      {"SAL_USE_VCLPLUGIN": "gtk3", "LD_PRELOAD": SHIM}, "app", None)
        self.window(before)
        time.sleep(10)
        self.w = self.window(before)["id"]
        self.focus(self.w)
        time.sleep(1)

    def start(self, argv, env, name, out):
        e = toolkits.client_env(ROOT, self.rt, [])
        e.update(env, HOME=self.work + "/own", XDG_CONFIG_HOME=self.work + "/own/c", LC_ALL="C.UTF-8", WAYLAND_DEBUG="client", XDG_ACTIVATION_TOKEN=self.ctl.ask({"cmd": "test_token"}).get("token") or "")
        os.makedirs(self.work + "/own/c", exist_ok=True)
        e["PATH"] = ROOT + "/usr/bin:" + e["PATH"]
        log = open(f"{self.work}/{name}.log", "w")
        return subprocess.Popen(argv, env=e, stdin=subprocess.PIPE, stdout=out or log, stderr=log, text=True, bufsize=1, start_new_session=True, cwd=self.work), log.name

    def wins(self):
        return [w for w in self.ctl.ask({"cmd": "windows"})["windows"] if w["mapped"]]

    def window(self, before, patience=90):
        end = time.monotonic() + patience
        while time.monotonic() < end:
            new = [w for w in self.wins() if w["id"] not in before]
            if new:
                return max(new, key=lambda w: w["width"] * w["height"])
            time.sleep(0.1)
        raise RuntimeError("no window")

    def key(self, *codes):
        for s, cs in (("press", codes), ("release", codes[::-1])):
            for c in cs:
                self.ctl.ask({"cmd": "test_key", "code": c, "state": s})
                time.sleep(0.03)

    def focus(self, i):
        self.ctl.ask({"cmd": "test_focus", "id": i})
        time.sleep(0.3)

    def copy(self, text, has_html):
        self.focus(self.hw)
        d = {k: text for k in PLAIN} | ({"text/html": f"<b>{text}</b>"} if has_html else {})
        self.h.stdin.write("copy " + json.dumps({k: base64.b64encode(v.encode()).decode() for k, v in d.items()}) + "\n")
        select.select([self.h.stdout], [], [], 6)[0] and self.h.stdout.readline()
        time.sleep(0.3)

    def click(self):
        x, y = AT
        self.ctl.ask({"cmd": "test_motion", "x": x, "y": y})
        time.sleep(0.2)
        if self.is_tap:
            return self.ctl.ask({"cmd": "test_click", "x": x, "y": y})
        for s in ("press", "release"):
            self.ctl.ask({"cmd": "test_button", "x": x, "y": y, "state": s, "button": LEFT})
            time.sleep(0.06)

    def shot(self, name):
        try:
            open(f"{FILES}/{self.order}-{name}.png", "wb").write(toolkits.picture(self.rt + "/toolkits.control", [0, 0, 1280, 800]))
        except Exception as e:
            print("no picture:", e)

    def said(self, mark):
        t = open(self.log, errors="replace").read()[mark:]
        return [re.sub(r"^\[ *([\d.]+)\] (\{[^}]*\} )?", r"\1 ", l)[:420] for l in t.splitlines() if re.search(TOLD, l) and not re.search(r"primary", l)]

    def saved(self):
        self.key(CTRL, S)
        time.sleep(1.5)
        return open(self.work + "/t.txt", errors="replace").read().strip("\ufeff\n")

    def paste(self, i, has_html, how):
        new = f"new-{i};"
        own = how == "behind, after its own copy"
        if own:   # its own words copied, the caret then at their end
            self.focus(self.w)
            self.key(CTRL, A)
            time.sleep(0.3)
            self.key(CTRL, C)
            time.sleep(0.8)
            self.key(CTRL, END)
            time.sleep(0.3)
        self.copy(new, has_html)
        if how == "behind, told before":   # in front once since the copy, then behind again
            self.focus(self.w)
            time.sleep(1)
            self.focus(self.hw)
        if how.startswith("in front"):
            self.focus(self.w)
            time.sleep(1)
        elif next(w for w in self.wins() if w["id"] == self.w)["focused"]:
            return "it was in front"
        n, mark = len(self.wins()), os.path.getsize(self.log)
        self.key(CTRL, V) if how == "in front, Ctrl+V" else self.click()
        time.sleep(2.5)
        box = len(self.wins()) > n
        told = self.said(mark)
        if box:
            self.shot(f"box-{i}")
            self.key(ENTER)
            time.sleep(0.5)
        t = self.saved()
        was, self.saved_text = self.saved_text, t
        r = "the new text" if t.count(new) == 1 and len(t) == len(was) + len(new) else ("a message window, " if box else "") + ("nothing added" if t == was else f"the file: {t[:90]!r}")
        return r, told

    def run(self):
        out, logs = {}, {}
        self.saved_text = "some words"
        i = 0
        for how, has_html, times in (("behind", True, 2), ("behind, told before", True, 4), ("behind, told before", False, 3), ("in front, its button", True, 1), ("in front, Ctrl+V", True, 1),
                                     ("behind, after its own copy", True, 3), ("behind, after its own copy", False, 2)):
            name = how + (", text and HTML" if has_html else ", text alone")
            for k in range(times):
                i += 1
                r = self.paste(i, has_html, how)
                if isinstance(r, str):
                    out.setdefault(name, []).append(r)
                    continue
                out.setdefault(name, []).append(r[0])
                if k == times - 1:
                    logs[name] = r[1]
        return out, logs

    def end(self):
        for p in (getattr(self, "a", None), self.h):
            try:
                os.killpg(p.pid, signal.SIGKILL)
            except Exception:
                pass
        self.comp.terminate()
        self.comp.wait(10)
        for f in ("app.log", "compositor.log", "holder.log"):
            try:
                shutil.copy(f"{self.work}/{f}", f"{FILES}/{self.order}-{f}")
            except OSError:
                pass


os.makedirs(FILES, exist_ok=True)
for order in sys.argv[5:]:
    t = None
    try:
        t = Trial(order)
        out, logs = t.run()
        print(f"== {order}")
        for k, v in out.items():
            print(f"  {k}: {v.count('the new text')} of {len(v)}" + (f"  {v}" if v.count("the new text") < len(v) else ""))
        for k, v in logs.items():
            open(f"{FILES}/{order}-{re.sub('[^a-zA-Z]+', '-', k)}.txt", "w").write("\n".join(v) + "\n")
    except Exception as e:
        print(f"== {order}: FAILED {e!r}")
    finally:
        t and t.end()
    sys.stdout.flush()
