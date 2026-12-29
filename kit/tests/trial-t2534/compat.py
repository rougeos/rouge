"""T2534, a trial that never lands: each app with the three variables and without, in light and in dark, with the real
rouge-portal and no writer. KDE's apps also with our folder there and empty, and not there."""
import collections, io, json, os, re, shutil, signal, socket, subprocess, sys, time, traceback
from pathlib import Path

from PIL import Image, ImageDraw

HOME, RT, OUT, W = Path.home(), Path(os.environ["XDG_RUNTIME_DIR"]), Path(os.environ["KIT_JOB_FILES"]), Path("/tmp/t2534")
DATA, STATE = Path(os.environ["XDG_DATA_HOME"]), HOME / "config/desktop/appearance.json"
PORTALS, UNITS, LOOK = Path("/usr/share/xdg-desktop-portal"), Path("/src/desktop/portal/units"), DATA / "icons/rouge-look"
THREE = ["--env=QT_QPA_PLATFORMTHEME=kde", "--env=PLASMA_INTEGRATION_USE_PORTAL=1", "--env=XDG_CONFIG_DIRS=/run/host/user-share/icons/rouge-look:/app/etc/xdg:/etc/xdg"]
seen = 0


def until(test, seconds, pause=0.1):
    end = time.monotonic() + seconds
    while not (value := test()) and time.monotonic() < end:
        time.sleep(pause)
    return value


class Compositor:
    def __init__(self, name):
        env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "DISPLAY")}
        self.name, self.path = name, str(RT / f"{name}.control")
        self.log = open(W / f"{name}.log", "w")
        self.process = subprocess.Popen(["/src/desktop/compositor/target/checked/rouge-compositor", "--headless", "--size", "2560x1600", "--scale", "2", "--renderer", "pixman",
                                         "--socket", name, "--control", "--no-shell-folders", "--wallpaper", "none"], env=dict(env, ROUGE_COMPOSITOR_TEST_INPUT="1"), stdout=self.log, stderr=subprocess.STDOUT)
        if not until(lambda: os.path.exists(self.path), 20):
            raise RuntimeError("the compositor did not start")
        subprocess.run(["dbus-update-activation-environment", f"WAYLAND_DISPLAY={name}"], check=True)

    def ask(self, request):
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.settimeout(30)
            s.connect(self.path)
            s.sendall((json.dumps(request) + "\n").encode())
            with s.makefile("rb") as f:
                answer = json.loads(f.readline())
                if not answer.get("ok"):
                    raise RuntimeError(f"{request}: {answer}")
                if "bytes" in answer:
                    answer["png"] = f.read(answer["bytes"])
        return answer

    def windows(self):
        return [w for w in self.ask({"cmd": "windows"})["windows"] if w["mapped"]]

    def stop(self):
        self.process.terminate()
        self.process.wait()


def one(app, variables, folder, scheme):
    global seen
    subprocess.run(["flatpak", "--user", "override", "--reset"], check=True)
    if variables:
        subprocess.run(["flatpak", "--user", "override", *THREE], check=True)
    shutil.rmtree(DATA / "icons", ignore_errors=True)
    if folder:
        LOOK.mkdir(parents=True)
    # Each start is a first one: nothing an earlier start kept.
    shutil.rmtree(HOME / ".var/app" / app, ignore_errors=True)
    STATE.write_text(json.dumps({"colorScheme": scheme}))
    time.sleep(0.7)
    comp = Compositor(f"wl-{seen}")
    seen += 1
    tag = f"{'with' if variables else 'without'}{'' if folder else '-nofolder'}"
    log = W / f"{app}-{tag}-{scheme}.log"
    try:
        began = time.monotonic()
        with open(log, "w") as out:
            p = subprocess.Popen(["flatpak", "run", "--user", app], env={**os.environ, "WAYLAND_DISPLAY": comp.name}, stdin=subprocess.DEVNULL, stdout=out, stderr=subprocess.STDOUT, start_new_session=True)
        opened = until(lambda: comp.windows() or p.poll() is not None, 45, 0.05) and comp.windows()
        took = round(time.monotonic() - began, 1)
        time.sleep(8)
        windows = comp.windows()
        shot = Image.open(io.BytesIO(comp.ask({"cmd": "picture"})["png"])).convert("RGB")
        light = dark = size = None
        if windows:
            w = max(windows, key=lambda w: w["width"] * w["height"])
            crop = shot.crop(tuple(int(v * 2) for v in (w["x"], w["y"], w["x"] + w["width"], w["y"] + w["height"])))
            counts = collections.Counter(crop.getdata())
            total = sum(counts.values())
            light = round(sum(n for c, n in counts.items() if min(c) >= 200) / total, 2)
            dark = round(sum(n for c, n in counts.items() if max(c) <= 90) / total, 2)
            size = f"{w['width']}x{w['height']}"
        words = re.findall(r"(?im)^.*\b(?:error|critical|warning|fail\w*|segmentation|abort\w*|cannot|could not)\b.*$", log.read_text(errors="replace"))
        errors = sorted({re.sub(r"0x[0-9a-f]+|\d+", "N", line)[:180] for line in words})
        result = dict(open=bool(windows), took=took if opened else None, windows=len(windows), size=size, light=light, dark=dark, running=p.poll() is None, errors=errors)
        print("START", json.dumps(dict(app=app, tag=tag, scheme=scheme, **{k: v for k, v in result.items() if k != "errors"}, error_lines=len(errors))), flush=True)
        shot.resize((640, 400)).save(W / f"{app}-{tag}-{scheme}.png")
        return result
    finally:
        subprocess.run(["flatpak", "kill", app], capture_output=True)
        try:
            os.killpg(p.pid, signal.SIGKILL)
        except (ProcessLookupError, NameError, UnboundLocalError):
            pass
        comp.stop()


def sheet(app, tags):
    """One picture for one app: a row for each case, light and dark beside each other."""
    page = Image.new("RGB", (1280, 420 * len(tags)), "white")
    draw = ImageDraw.Draw(page)
    for row, tag in enumerate(tags):
        for column, scheme in enumerate(("light", "dark")):
            path = W / f"{app}-{tag}-{scheme}.png"
            if path.is_file():
                page.paste(Image.open(path), (640 * column, 420 * row + 20))
            draw.text((640 * column + 8, 420 * row + 4), f"{app} {tag} {scheme}", fill="black")
    page.save(OUT / f"{app}.png")


def main():
    for name in ("portals/rouge.portal", "rouge-portals.conf"):
        (PORTALS / name).write_text((UNITS / Path(name).name).read_text())
    (W / "backend").write_text(f"#!/bin/sh\nexec /src/desktop/portal/target/checked/rouge-portal 2>>{W}/backend.log\n")
    (W / "backend").chmod(0o755)
    for app in (W / "apps").read_text().split():
        kde = app.startswith("org.kde.")
        cases = [(False, True), (True, True)] + ([(True, False)] if kde else [])
        results = {}
        for variables, folder in cases:
            for scheme in ("light", "dark"):
                try:
                    results[variables, folder, scheme] = one(app, variables, folder, scheme)
                except Exception:
                    print("BROKEN", app, variables, folder, scheme, traceback.format_exc()[-600:], flush=True)
        for (variables, folder, scheme), found in results.items():
            without = results.get((False, True, scheme))
            if variables and without:
                print("ONLY-WITH", app, "folder" if folder else "nofolder", scheme, json.dumps([e for e in found["errors"] if e not in without["errors"]][:4]), flush=True)
                print("ONLY-WITHOUT", app, "folder" if folder else "nofolder", scheme, json.dumps([e for e in without["errors"] if e not in found["errors"]][:3]), flush=True)
        sheet(app, ["without", "with"] + (["with-nofolder"] if kde else []))
    print(f"WHOLE compat: {seen} starts", flush=True)


if __name__ == "__main__":
    main()
