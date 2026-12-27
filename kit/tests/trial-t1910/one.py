"""T1910's trial, never to land. one.py APP MODE HOME OUT: starts one app twice with one kind of Home, on a compositor and a
bus of its own, and writes what was seen to OUT/result.json. Nothing is pressed or typed in the app."""
import json, os, signal, subprocess, sys, time
from pathlib import Path

app, mode, home, out = sys.argv[1], sys.argv[2], Path(sys.argv[3]), Path(sys.argv[4])
SEEN, LATEST, SETTLE = 40, 80, 12  # seconds: looked at after; waited for a window at the most; from the window to the look
here, runtime = Path(__file__).resolve().parent, Path(os.environ["XDG_RUNTIME_DIR"])
own = home.with_name(home.name + "-own")
out.mkdir(parents=True, exist_ok=True)
for folder in (own, *(home / "user" / name for name in ("Documents", "Downloads", "Music", "Pictures", "Videos"))):
    folder.mkdir(parents=True, exist_ok=True)

if os.environ.get("TRIAL") == "named":  # the app is told where the person's Downloads folder is
    settings = home / ".var/app" / app / "config"
    settings.mkdir(parents=True)
    (settings / "user-dirs.dirs").write_text('XDG_DOWNLOAD_DIR="$HOME/user/Downloads"\n')

(out / "sway").write_text(f"output HEADLESS-1 resolution 1200x800\nxwayland force\ndefault_border none\nexec sh -c 'echo $DISPLAY > {out}/display'\n")
sway = subprocess.Popen(["sway", "-c", str(out / "sway")], env={**os.environ, "WLR_BACKENDS": "headless", "WLR_RENDERER": "pixman", "WLR_LIBINPUT_NO_DEVICES": "1"},
                        stdout=subprocess.DEVNULL, stderr=open(out / "sway.log", "w"), start_new_session=True)
end = time.monotonic() + 20
while time.monotonic() < end and not (list(runtime.glob("sway-ipc.*")) and list(runtime.glob("wayland-?")) and (out / "display").exists() and (out / "display").read_text().strip()):
    time.sleep(0.1)
# A person's session has sound and says that it is a Wayland one: some apps end without either.
sound = subprocess.Popen(["pulseaudio", "-n", "--daemonize=no", "--exit-idle-time=-1", "-L", "module-null-sink", "-L", "module-native-protocol-unix"], env={**os.environ, "HOME": str(runtime)},
                         stdout=subprocess.DEVNULL, stderr=open(out / "sound.log", "w"), start_new_session=True)
end = time.monotonic() + 10
while time.monotonic() < end and not (runtime / "pulse/native").exists():
    time.sleep(0.1)
os.environ.update(XDG_SESSION_TYPE="wayland", SWAYSOCK=str(next(runtime.glob("sway-ipc.*"))), WAYLAND_DISPLAY=next(runtime.glob("wayland-?")).name, DISPLAY=(out / "display").read_text().strip())
if os.environ.get("TRIAL") == "x11":  # an X11 session: nothing says Wayland
    os.environ["XDG_SESSION_TYPE"] = "x11"
    del os.environ["WAYLAND_DISPLAY"]
run = lambda *command: subprocess.run(command, capture_output=True, text=True, timeout=30).stdout


def windows():
    found = []
    def walk(node):
        if node.get("pid") and node.get("type") in ("con", "floating_con"):
            found.append({"id": node["id"], "app": node.get("app_id") or (node.get("window_properties") or {}).get("class") or "", "title": node.get("name") or "", "x11": bool(node.get("window")), "size": f"{node['rect']['width']}x{node['rect']['height']}"})
        for child in node.get("nodes", []) + node.get("floating_nodes", []):
            walk(child)
    try:
        walk(json.loads(run("swaymsg", "-r", "-t", "get_tree") or "{}"))
    except (ValueError, subprocess.TimeoutExpired):
        pass
    return found


def inside():
    """The processes in this app's sandboxes: other apps are tried beside it, but one Home at a time."""
    found = []
    for process in Path("/proc").glob("[0-9]*"):
        try:
            if f"name={app}\n" in (process / "root/.flatpak-info").read_text():
                found.append(int(process.name))
        except (OSError, ValueError):
            pass
    return found


def at_work():
    """Those of them that are the app: not the sandbox's own first process, nor the bus proxy, which sees the machine's folders."""
    found = []
    for pid in inside():
        try:
            if Path(f"/proc/{pid}/comm").read_text().strip() not in ("bwrap", "xdg-dbus-proxy") and Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[0] != "Z":
                found.append(pid)
        except OSError:
            pass
    return found


def files(top):
    """Every file under `top` that is not in a mount of its own: path, bytes. Empty folders are not listed."""
    found, device, mounted = [], os.stat(top).st_dev, mount_points()
    for folder, names, plain in os.walk(top):
        names[:] = [n for n in names if os.path.islink(f"{folder}/{n}") or os.lstat(f"{folder}/{n}").st_dev == device]
        for name in [*plain, *(n for n in names if os.path.islink(f"{folder}/{n}"))]:
            path = os.path.relpath(f"{folder}/{name}", top)
            try:
                if path not in mounted:
                    found.append([path, os.lstat(f"{folder}/{name}").st_size])
            except OSError:
                pass
    return sorted(found)[:4000]


def mount_points():
    """What is mounted in the Home, as the stand-in for bwrap wrote it down: an empty file there is not the app's."""
    lines = (out / "mounts").read_text().splitlines() if (out / "mounts").exists() else []
    return {os.path.relpath(m, home) for line in lines for m in line.split(": ", 1)[1].split()}



def empty_folders(top):
    """Folders the app made and left empty, two levels deep: not those that a mount needs."""
    needed = {"/".join(m.split("/")[:n]) for m in mount_points() for n in range(1, m.count("/") + 2)}
    found = [os.path.relpath(f"{folder}/{n}", top) for folder, names, _ in os.walk(top) for n in names if not os.path.islink(f"{folder}/{n}")]
    return sorted(f for f in found if f.count("/") < 4 and f not in needed and not any(p for _, _, p in os.walk(f"{top}/{f}")))[:200]


result = {"app": app, "mode": mode, "starts": []}
for turn in (1, 2):
    log, start, seen, titles = open(out / f"output-{turn}", "wb"), time.monotonic(), None, []
    child = subprocess.Popen(["flatpak", "run", "--env=GSK_RENDERER=cairo", "--env=LIBGL_ALWAYS_SOFTWARE=1", "--env=ZED_ALLOW_EMULATED_GPU=1", *json.loads(os.environ["START"])], stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True)
    clock = lambda: time.monotonic() - start
    # An app may hand over to a process of its own and end the one that Flatpak started.
    is_alive = lambda: child.poll() is None or bool(at_work())
    while clock() < LATEST:
        now = windows()
        if now and seen is None:
            seen = round(clock(), 1)
        for w in now:
            if (w["app"], w["title"]) not in titles:
                titles.append((w["app"], w["title"]))
        if not is_alive() or clock() >= SEEN and seen is not None and clock() >= seen + SETTLE:
            break
        time.sleep(0.5)
    record = {"window_after_s": seen, "windows": [{k: v for k, v in w.items() if k != "id"} for w in windows()], "titles": titles, "looked_after_s": round(clock(), 1), "runs": is_alive(), "exit": child.poll()}
    subprocess.run(["grim", "-t", "jpeg", "-q", "80", str(out / f"{turn}.jpg")], timeout=30, stderr=subprocess.DEVNULL, env={**os.environ, "WAYLAND_DISPLAY": next(runtime.glob("wayland-?")).name})
    record["memory_home"] = None
    for pid in at_work() if mode == "today" else []:
        try:
            seen_home = os.stat(f"/proc/{pid}/root{home}")
            if not os.path.exists(f"/proc/{pid}/root{home}/.var/app/{app}") or (seen_home.st_dev, seen_home.st_ino) == (home.stat().st_dev, home.stat().st_ino):
                continue  # a sub-sandbox without the app's data, or the machine's own folder
            record["memory_home"] = files(f"/proc/{pid}/root{home}")
            break
        except OSError as e:
            record["memory_home"] = f"not read: {e}"
    if record["runs"]:
        for w in windows():
            run("swaymsg", f"[con_id={w['id']}]", "kill")
        end = time.monotonic() + 8
        while time.monotonic() < end and is_alive():
            time.sleep(0.2)
        record["closed_by_itself"], record["exit"] = not is_alive(), child.poll()
    for pid in inside():
        try:
            os.kill(pid, signal.SIGKILL)
        except OSError:
            pass
    try:
        child.wait(10)
    except subprocess.TimeoutExpired:
        os.killpg(child.pid, signal.SIGKILL); child.wait()
    log.close()
    text = (out / f"output-{turn}").read_bytes()
    (out / f"output-{turn}").write_bytes(text[:200_000])
    lines = text.decode(errors="replace").splitlines()
    record["last_lines"], record["says_read_only"] = [l[:300] for l in lines[-20:]], [l[:300] for l in lines if "ead-only file system" in l or "EROFS" in l][:10]
    result["starts"].append(record)
    time.sleep(1.5)

data = home / ".var/app" / app
result["own_home"] = files(str(own)) if mode == "seventh" else None
result["own_empty_folders"] = empty_folders(str(own)) if mode == "seventh" else None
result["in_user"] = files(str(home / "user"))
result["beside"] = sorted(p.name for p in data.iterdir() if p.name not in ("data", "config", "cache", ".local", ".ld.so", "sandbox")) if data.exists() else []
result["beside_bytes"] = {n: sum(b for _, b in files(str(data / n))) if (data / n).is_dir() else (data / n).lstat().st_size for n in result["beside"]}
result["whole_home_declared"] = "declares its whole Home" in ((out / "mounts").read_text() if (out / "mounts").exists() else "")
(out / "result.json").write_text(json.dumps(result, indent=1))
os.killpg(sound.pid, signal.SIGTERM)
os.killpg(sway.pid, signal.SIGTERM)
