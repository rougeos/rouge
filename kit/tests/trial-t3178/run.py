"""T3178, a trial that never lands: our three lights in place of GTK's own buttons. Argument: the output's scale."""
import io, json, os, shutil, signal, socket, subprocess, sys, time, traceback
from pathlib import Path
from PIL import Image, ImageChops, ImageDraw

HERE = Path(__file__).parent
SCALE = int(sys.argv[1])
HOME, RT, OUT, W = Path.home(), Path(os.environ["XDG_RUNTIME_DIR"]), Path(os.environ["KIT_JOB_FILES"]), Path("/tmp/t3178")
CONFIG = Path(os.environ["XDG_CONFIG_HOME"])
BEGAN = time.monotonic()

HIDE = """
/* Rouge trial (T3178): the window's own buttons keep their room and are not seen. A dialog that libadwaita
   draws inside its window keeps its Close: it is no window, and nothing of ours can stand there. */
windowcontrols > button, headerbar button.titlebutton { opacity: 0; }
dialog windowcontrols > button { opacity: 1; }
"""
# name: command, the shape's window title (None: the app's own), seconds to settle
SHAPES = {s: (["python3", str(HERE / "app4.py"), s], s, 3) for s in
          ("plain", "split", "tall", "gtkbar", "nobuttons", "nobar", "undecorated", "ownframe", "fixed", "two", "adwdialog", "about", "gtkdialog", "fullscreen")}
SHAPES["two"] = (SHAPES["two"][0], "two-front", 3)
SHAPES["adwdialog"] = (SHAPES["adwdialog"][0], "plain", 4)
SHAPES["about"] = (SHAPES["about"][0], "plain", 4)
SHAPES |= {s: (["python3", str(HERE / "app3.py"), s], s, 3) for s in ("plain3", "ownframe3", "gtkdialog3", "fullscreen3")}
SHAPES |= {"nautilus": (["nautilus", "--new-window"], None, 8), "text-editor": (["gnome-text-editor", "--standalone"], None, 6),
           "calculator": (["gnome-calculator"], None, 5), "adw-demo": (["adwaita-1-demo"], None, 6), "widgets4": (["gtk4-widget-factory"], None, 6),
           "meld": (["meld"], None, 7), "widgets3": (["gtk3-widget-factory"], None, 6), "foot": (["foot"], None, 4)}


def said(word, **what):
    print(word, json.dumps(what, ensure_ascii=False), flush=True)


def until(test, seconds, pause=0.15):
    end = time.monotonic() + seconds
    while not (value := test()) and time.monotonic() < end:
        time.sleep(pause)
    return value


class Compositor:
    def __init__(self, name, lights):
        env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "DISPLAY")}
        self.name, self.path = name, str(RT / f"{name}.control")
        self.log = open(W / f"{name}.log", "w")
        self.process = subprocess.Popen(["/src/desktop/compositor/target/checked/rouge-compositor", "--headless", "--size", f"{1280 * SCALE}x{800 * SCALE}", "--scale", str(SCALE),
                                         "--renderer", "gles", "--socket", name, "--control", "--no-shell-folders", "--wallpaper", "gradient", "--shell", str(W / "painter")],
                                        env=dict(env, ROUGE_COMPOSITOR_TEST_INPUT="1", ROUGE_TRIAL_LIGHTS=lights), stdout=self.log, stderr=subprocess.STDOUT)
        if not until(lambda: os.path.exists(self.path), 20):
            raise RuntimeError("the compositor did not start: " + (W / f"{name}.log").read_text()[-1500:])
        subprocess.run(["dbus-update-activation-environment", f"WAYLAND_DISPLAY={name}"], check=True)

    def ask(self, request):
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.settimeout(20)
            s.connect(self.path)
            s.sendall((json.dumps(request) + "\n").encode())
            with s.makefile("rb") as f:
                answer = json.loads(f.readline())
                if answer.get("ok") and "bytes" in answer:
                    answer["png"] = f.read(answer["bytes"])
        return answer

    def windows(self):
        return [w for w in self.ask({"cmd": "windows"})["windows"] if w["mapped"]]

    def window(self, title):
        all_ = self.windows()
        found = [w for w in all_ if w["title"] == title] or [w for w in all_ if w["focused"]] or all_
        return found[-1] if found else None

    def shot(self):
        return Image.open(io.BytesIO(self.ask({"cmd": "picture"})["png"])).convert("RGB")

    def click(self, x, y):
        self.ask({"cmd": "test_motion", "x": x, "y": y})
        time.sleep(0.25)
        for state in ("press", "release"):
            self.ask({"cmd": "test_button", "x": x, "y": y, "state": state})
            time.sleep(0.15)

    def stop(self):
        self.process.terminate()
        self.process.wait()


class Scene:
    """One compositor, one app, the shape's window."""
    count = 0

    def __init__(self, shape, scheme, hidden, lights=""):
        Scene.count += 1
        command, self.title, wait = SHAPES[shape]
        (HOME / "config/desktop/appearance.json").write_text(json.dumps({"colorScheme": scheme}))
        subprocess.run([str(W / "gtk-style"), "on"], check=True)
        for v in ("gtk-3.0", "gtk-4.0"):
            f = CONFIG / v / "gtk.css"
            if hidden:
                f.write_text(f.read_text() + HIDE)
            else:
                f.write_text(f.read_text().split("\n/* Rouge trial")[0])
        time.sleep(0.3)
        self.comp = Compositor(f"wayland-{Scene.count}", lights)
        time.sleep(1.5)  # the painter
        env = dict(os.environ, WAYLAND_DISPLAY=self.comp.name, GDK_BACKEND="wayland")
        if shape in ("plain3", "ownframe3", "gtkdialog3", "fullscreen3", "meld", "widgets3") and scheme == "dark":
            env["GTK_THEME"] = "Adwaita:dark"
        self.app = subprocess.Popen(command, env=env, stdin=subprocess.DEVNULL, stdout=open(W / f"{shape}.app.log", "a"), stderr=subprocess.STDOUT, start_new_session=True)
        if not until(self.comp.windows, 25):
            log = (W / f"{shape}.app.log").read_text(errors="replace")[-900:]
            self.__exit__()
            raise RuntimeError(f"{shape}: no window: {log}")
        time.sleep(wait)

    def __enter__(self):
        return self

    def __exit__(self, *_):
        try:
            os.killpg(self.app.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        self.app.wait()
        self.comp.stop()

    def window(self):
        return self.comp.window(self.title)


def points(shot, x0, y0, x1, y1):
    s = SCALE
    return shot.crop((max(0, int(s * x0)), max(0, int(s * y0)), min(shot.width, int(s * x1)), min(shot.height, int(s * y1))))


def corner(shot, w):
    """The top left of the window, 210 by 80 points, at 2 pixels a point of 2x (1x enlarged without smoothing)."""
    top = 36 if w["decorated"] else 4
    c = points(shot, w["x"] - 4, w["y"] - top, w["x"] + 206, w["y"] - top + 84)
    return c.resize((210 * 4, 84 * 4), Image.NEAREST if SCALE == 1 else Image.LANCZOS)


def whole(shot, w):
    return points(shot, w["x"] - 24, w["y"] - (52 if w["decorated"] else 24), w["x"] + w["width"] + 24, w["y"] + w["height"] + 36)


def boxes(shown, hidden, w, shape):
    """Their buttons: what differs in the top of the window between the shown and the hidden picture (window points)."""
    top, deep = (0, 110) if shape not in ("adwdialog", "about") else (0, w["height"])
    area = (w["x"], w["y"] + top, w["x"] + w["width"], w["y"] + deep)
    d = ImageChops.difference(points(shown, *area), points(hidden, *area)).convert("L").point(lambda v: 255 if v > 10 else 0)
    found, seen = [], d.load()
    todo = {(x, y) for y in range(d.height) for x in range(d.width) if seen[x, y]}
    gap = 3 * SCALE
    while todo:
        stack = [todo.pop()]
        xs, ys = [stack[0][0]], [stack[0][1]]
        while stack:
            x, y = stack.pop()
            for nx in range(x - gap, x + gap + 1):
                for ny in range(y - gap, y + gap + 1):
                    if (nx, ny) in todo:
                        todo.remove((nx, ny)); stack.append((nx, ny)); xs.append(nx); ys.append(ny)
        b = [min(xs) / SCALE, min(ys) / SCALE + top, (max(xs) + 1) / SCALE, (max(ys) + 1) / SCALE + top]
        if b[2] - b[0] >= 3 and b[3] - b[1] >= 1:
            found.append([round(v, 1) for v in b])
    return sorted(found)[:6]


def centres(found):
    return [[round((b[0] + b[2]) / 2, 1), round((b[1] + b[3]) / 2, 1)] for b in found]


def strip(name, parts):
    img = Image.new("RGB", (sum(p.width for _, p in parts) + 12 * (len(parts) - 1), max(p.height for _, p in parts) + 28), (255, 0, 255))
    x = 0
    for label, p in parts:
        img.paste((255, 255, 255), (x, 0, x + p.width, 28))
        ImageDraw.Draw(img).text((x + 8, 6), label, fill=(0, 0, 0), font_size=16)
        img.paste(p, (x, 28)); x += p.width + 12
    img.save(OUT / f"{name}.png")


def told(w, comp):
    return {k: w.get(k) for k in ("title", "toolkit", "factor", "width", "height", "decorated")} | {"windows": len(comp.windows())}


def one(shape, scheme, rule):
    tag = f"{shape}-{'dark' if scheme == 'dark' else 'light'}-{SCALE}x"
    pics = {}
    for kind, hidden, lights in (("theirs", False, ""), ("hidden", True, ""), ("ours", True, rule)):
        with Scene(shape, scheme, hidden, lights) as s:
            w = s.window()
            shot = s.comp.shot()
            if shape == "two":
                behind = [o for o in s.comp.windows() if o["title"] == "two"]
                if behind and kind == "ours":
                    whole(shot, behind[0]).save(OUT / f"{tag}-inactive.png")
            pics[kind] = (shot, w)
            if kind == "ours":
                said("SCENE", tag=tag, **told(w, s.comp))
                if shape.startswith("fullscreen"):
                    shot.resize((shot.width // SCALE, shot.height // SCALE)).save(OUT / f"{tag}-screen.png")
                else:
                    whole(shot, w).save(OUT / f"{tag}-window.png")
    (ts, tw), (hs, hw), (os_, ow) = pics["theirs"], pics["hidden"], pics["ours"]
    found = boxes(ts, hs, hw, shape)
    said("THEIRS", tag=tag, boxes=found, centres=centres(found))
    if shape in ("adwdialog", "about"):
        whole(ts, tw).save(OUT / f"{tag}-theirs.png")
        whole(hs, hw).save(OUT / f"{tag}-hidden.png")
    strip(f"{tag}-corner", [("theirs", corner(ts, tw)), ("hidden", corner(hs, hw)), ("ours, by one rule", corner(os_, ow))])


def calibrate(shape, scheme="light"):
    shots = []
    for hidden in (False, True):
        with Scene(shape, scheme, hidden) as s:
            shots.append((s.comp.shot(), s.window()))
    found = boxes(shots[0][0], shots[1][0], shots[1][1], shape)
    said("CALIBRATE", shape=shape, boxes=found, centres=centres(found), **{k: shots[1][1].get(k) for k in ("toolkit", "factor")})
    cx, cy = centres(found)[0]
    return round(cx - 6), round(cy - 6)


def presses(rule, x, y):
    for scheme, name in (("light", "light"),):
        with Scene("plain", scheme, True, rule) as s:
            w = s.window()
            at = lambda w, i: (w["x"] + x + 6 + 20 * i, w["y"] + y + 6)
            s.comp.ask({"cmd": "test_motion", "x": at(w, 0)[0], "y": at(w, 0)[1]})
            time.sleep(1)
            corner(s.comp.shot(), w).save(OUT / f"press-hover-{SCALE}x.png")
            s.comp.click(*at(w, 2)); time.sleep(2)
            m = s.window()
            said("PRESS", maximize=[m["width"], m["height"]], before=[w["width"], w["height"]], maximized=m.get("maximized"))
            corner(s.comp.shot(), m).save(OUT / f"press-maximized-{SCALE}x.png")
            s.comp.click(*at(m, 2)); time.sleep(2)
            r = s.window()
            said("PRESS", restored=[r["width"], r["height"]])
            s.comp.click(*at(r, 1)); time.sleep(2)
            said("PRESS", after_minimize=[o.get("minimized") for o in s.comp.ask({"cmd": "windows"})["windows"]])
        with Scene("plain", scheme, True, rule) as s:
            w = s.window()
            s.comp.click(w["x"] + x + 6, w["y"] + y + 6)
            said("PRESS", closed=bool(until(lambda: not s.comp.windows(), 6)))
        with Scene("gtkdialog", scheme, True, rule) as s:
            w = s.window()
            s.comp.click(w["x"] + x + 6, w["y"] + y + 6)
            said("PRESS", dialog_closed=bool(until(lambda: len(s.comp.windows()) == 1, 6)), left=[o["title"] for o in s.comp.windows()])


def gap():
    """A press where GNOME's hidden button is and no light of ours: right of our third."""
    for shape, at in (("plain", (73, 17)), ("plain3", (77, 17))):
        with Scene(shape, "light", True, "*:11,11,0;*3:12,12,0") as s:
            w = s.window()
            s.comp.click(w["x"] + at[0], w["y"] + at[1]); time.sleep(2)
            m = s.window()
            said("GAP", shape=shape, at=at, before=[w["width"], w["height"]], after=[m["width"], m["height"]])
    print("WHOLE: 2 broken 0", flush=True)


def main():
    if sys.argv[2:] == ["gap"]:
        return gap()
    broken = 0
    rule = ""
    try:
        x, y = calibrate("plain")
        x3, y3 = calibrate("plain3")
        rule = f"*:{x},{y},0;*3:{x3},{y3},0"
        said("RULE", gtk4=[x, y], gtk3=[x3, y3])
        presses(rule, x, y)
    except Exception:
        traceback.print_exc(); broken += 1
    for scheme, shapes in (("dark", list(SHAPES)), ("light", ["adwdialog", "about", "plain", "plain3", "undecorated"])):
        for shape in shapes:
            if time.monotonic() - BEGAN > 2100:
                said("SKIPPED", shape=shape, scheme=scheme); continue
            try:
                one(shape, scheme, rule)
            except Exception:
                traceback.print_exc(); broken += 1
                said("BROKEN", shape=shape, scheme=scheme)
    for log in W.glob("wayland-*.log"):
        log.unlink()
    print(f"WHOLE: {Scene.count} broken {broken}", flush=True)


main()
