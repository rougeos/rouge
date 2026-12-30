"""T1151's trial: our compositor, the real Tasks app under a real service manager, started both ways."""
import json, os, socket, subprocess, time

RT = os.environ["XDG_RUNTIME_DIR"]
NAME = "wayland-t1151"
ADDON = "/src/kit/target/addon/kit_node_host.node"


def sh(*c, check=False):
    return subprocess.run(c, capture_output=True, text=True, check=check).stdout


def ask(req):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        s.settimeout(10)
        s.connect(f"{RT}/{NAME}.control")
        s.sendall((json.dumps(req) + "\n").encode())
        buf = bytearray()
        while b"\n" not in buf:
            chunk = s.recv(65536)
            if not chunk:
                break
            buf += chunk
    return json.loads(bytes(buf).split(b"\n")[0])


def windows():
    return ask({"cmd": "windows"})["windows"]


def until(f, seconds=30):
    end = time.time() + seconds
    while time.time() < end:
        got = f()
        if got:
            return got
        time.sleep(0.2)
    return None


def units():
    out = sh("systemctl", "--user", "list-units", "--plain", "--no-legend", "app-*")
    return sorted(line.split()[0] for line in out.splitlines() if "TaskManager" not in line and " running" in line)


def journal(unit_glob, since):
    return sh("journalctl", "--user", "--no-pager", "-o", "cat", f"--since=@{since}", "-u", unit_glob)


def press_on_trial():
    all_of = windows()
    w = next(w for w in all_of if w["title"] == "trial")
    boxes = [o.get("frame") or o for o in all_of if o is not w]
    free = lambda x, y: not any(b["x"] <= x < b["x"] + b["width"] and b["y"] <= y < b["y"] + b["height"] for b in boxes)
    points = [(x, y) for y in range(w["y"] + 100, w["y"] + w["height"] - 5, 10) for x in range(w["x"] + 5, w["x"] + w["width"] - 5, 10) if free(x, y)]
    if points:
        x, y = points[0]
    else:  # Wholly covered: the focus goes to it first.
        print("  (the trial window is covered)", windows())
        x, y = w["x"] + 5, w["y"] + w["height"] - 8
    for state in ("press", "release"):
        ask({"cmd": "test_button", "x": x, "y": y, "state": state})
    time.sleep(1)


def key(code):
    ask({"cmd": "test_key", "code": code})
    time.sleep(1)


def run(compositor, label, how, extra=()):
    print(f"=== {label}: {how}", flush=True)
    log = open(f"/tmp/comp-{label}.log", "w")
    comp = subprocess.Popen([compositor, "--headless", "--size", "1600x1000", "--renderer", "pixman", "--socket", NAME,
                             "--control", "--no-shell-folders", "--wallpaper", "none"],
                            env=dict(os.environ, ROUGE_COMPOSITOR_TEST_INPUT="1"), stdout=log, stderr=subprocess.STDOUT)
    try:
        assert until(lambda: os.path.exists(f"{RT}/{NAME}.control")), "no compositor"
        sh("systemctl", "--user", "set-environment", f"WAYLAND_DISPLAY={NAME}", f"KIT_ADDON={ADDON}",
           "KIT_SYSTEM_HELPER=/src/desktop/system/target/release/kit-system", *extra, check=True)
        since = int(time.time())
        if how == "rouge-dev-apps.service":
            sh("systemctl", "--user", "start", "rouge-dev-apps.service", check=True)
            expected = 2
        else:
            sh("systemctl", "--user", "start", "app-com.rougeos.Tasks.service", check=True)
            expected = 1
        assert until(lambda: len(windows()) >= expected, 60), f"no windows: {windows()} {journal('app-*', since)[-3000:]}"
        time.sleep(3)
        sh("systemctl", "--user", "start", "app-com.rougeos.TaskManager.service", check=True)
        seen = lambda: journal("app-com.rougeos.TaskManager.service", since)
        assert until(lambda: any(w["title"] == "trial" for w in windows()), 60), f"no trial window: {seen()[-3000:]}"
        until(lambda: "com.rougeos.Tasks" in seen(), 30)
        time.sleep(2)
        print("  units before:", units())
        print("  windows before:", [(w["app_id"], w["title"]) for w in windows()])
        links = [n for n in os.listdir(f"{RT}/systemd/units") if "rougeos" in n]
        print("  start links:", links)
        press_on_trial()
        key(15); key(57)  # Tab, then Space on the button
        time.sleep(8)
        said = [line for line in seen().splitlines() if line.startswith("TRIAL")]
        copies = [s for s in said if "com.rougeos.Tasks" in s]
        print("  copies read:", copies[0][:900] if copies else "none")
        print("  answers:", [s for s in said if not s.startswith("TRIAL copies")])
        print("  units after:", units())
        print("  windows after:", [(w["app_id"], w["title"]) for w in windows()])
    except Exception as e:
        print("  FAILED:", str(e)[:4000])
    finally:
        sh("systemctl", "--user", "stop", "app-*")
        sh("systemctl", "--user", "stop", "rouge-dev-apps.service")
        sh("systemctl", "--user", "reset-failed")
        sh("systemctl", "--user", "unset-environment", "KIT_RUNS_WITHOUT_WINDOW")
        comp.terminate()
        comp.wait(20)
        log.close()


ways = ["rouge-dev-apps.service", "app-com.rougeos.Tasks.service"]
for how in ways:
    run("/tmp/compositor-new", "main", how)
if os.path.exists("/tmp/compositor-old"):
    for how in ways:
        run("/tmp/compositor-old", "image28", how)
run("/tmp/compositor-new", "main-stays-without-window", ways[1], ["KIT_RUNS_WITHOUT_WINDOW=1"])
