"""T1910's trial, never to land. trial.py APP...: installs each app and tries it with three kinds of Home, three apps at a time.
A mode that differs from today's (no window, other titles, a word of a read-only file system) is tried once more, with today's
beside it."""
import json, os, queue, shlex, subprocess, sys, threading, time
from pathlib import Path

here, out = Path(__file__).resolve().parent, Path(os.environ["KIT_JOB_FILES"])
apps, ready, say, results = sys.argv[1:], queue.Queue(2), threading.Lock(), []
began = time.monotonic()
clock = lambda: f"{(time.monotonic() - began) / 60:4.1f} min"


def told(*words):
    with say:
        print(clock(), *words, flush=True)


def install():
    for number, app in enumerate(apps):
        for turn in range(3):
            r = subprocess.run(["flatpak", "--user", "install", "-y", "--noninteractive", "flathub", app], capture_output=True, text=True)
            if r.returncode == 0:
                break
            time.sleep(5)
        info = subprocess.run(["flatpak", "--user", "info", app], capture_output=True, text=True).stdout
        facts = {k.strip(): v.strip() for k, _, v in (l.partition(":") for l in info.splitlines()) if k.strip() in ("Version", "Commit", "Runtime", "License", "Installed")}
        if r.returncode:
            told("NOT INSTALLED", app, (r.stderr or r.stdout)[-300:])
        ready.put((number, app, facts if r.returncode == 0 else None))
    for _ in range(3):
        ready.put(None)


def start_of(app):
    """What the app's launcher runs, without a file: some apps only print their usage when started bare."""
    if os.environ.get("TRIAL") == "bare":
        return [app]
    for line in (Path(os.environ["FLATPAK_USER_DIR"]) / f"exports/share/applications/{app}.desktop").read_text().splitlines():
        if line.startswith("Exec="):
            words = shlex.split(line[5:])
            url = ["http://127.0.0.1:8099/file"] if os.environ.get("TRIAL") in ("download", "named") else []
            return [w for w in words[words.index("run") + 1:] if w not in ("@@", "@@u", "@@f") and not (len(w) == 2 and w[0] == "%")] + url
    raise ValueError("no Exec line")


def one(number, app, mode, again=""):
    home, runtime, files = Path(f"/home/a{number}{mode[0]}{again}"), Path(f"/tmp/t1910/r{number}{mode[0]}{again}"), out / app / (mode + again)
    for folder in (home, runtime):
        folder.mkdir(parents=True, mode=0o700)
    files.mkdir(parents=True)
    filled = f"MODE, HOME, APP, OWN, OUT = {(mode, str(home), app, f'{home}-own', str(files))!r}"
    text = (here / "bwrap-trial").read_text().replace('MODE, HOME, APP, OWN, OUT = "", "", "", "", ""', filled)
    (runtime / "bwrap").write_text(text)
    (runtime / "bwrap").chmod(0o755)
    env = {**os.environ, "XDG_RUNTIME_DIR": str(runtime), "HOME": str(home), "FLATPAK_BWRAP": str(runtime / "bwrap")}
    try:
        env["START"] = json.dumps(start_of(app))
    except (OSError, ValueError) as e:
        told("no launcher, started bare:", app, repr(e)[:120])
        env["START"] = json.dumps([app])
    r = None
    try:
        r = subprocess.run(["dbus-run-session", "--", "python3", "-B", str(here / "one.py"), app, mode, str(home), str(files)], env=env, capture_output=True, text=True, timeout=400)
        result = json.loads((files / "result.json").read_text())
    except (OSError, ValueError, subprocess.TimeoutExpired) as e:
        told("NO RESULT", app, mode, repr(e)[:200], r.stderr[-600:] if r else "")
        result = {"app": app, "mode": mode, "starts": [], "fault": repr(e)[:300]}
    subprocess.run("rm -rf {0} {0}-own {1}".format(home, runtime), shell=True)
    return result


has_window = lambda result: len(result["starts"]) == 2 and all(s["windows"] for s in result["starts"])
titles = lambda result: [sorted({w["title"] for w in s["windows"]}) for s in result["starts"]]
says = lambda result: any(s["says_read_only"] for s in result["starts"])
differs = lambda today, other: not has_window(other) or titles(today) != titles(other) or says(other) and not says(today)


def work():
    while (job := ready.get()) is not None:
        number, app, facts = job
        record = {"app": app, "facts": facts, "modes": {}}
        if facts:
            record["modes"] = {mode: one(number, app, mode) for mode in (("seventh",) if os.environ.get("TRIAL") == "folders" else ("today", "ro", "seventh"))}
            if "today" in record["modes"] and has_window(record["modes"]["today"]) and (bad := [m for m in ("ro", "seventh") if differs(record["modes"]["today"], record["modes"][m])]):
                record["again"] = {mode: one(number, app, mode, "2") for mode in ("today", *bad)}
            subprocess.run(["flatpak", "--user", "uninstall", "-y", "--noninteractive", app], capture_output=True)
            sheet(app)
        results.append(record)
        (out / app).mkdir(exist_ok=True)
        (out / app / "record.json").write_text(json.dumps(record, indent=1))
        with say:
            report(record)


def sheet(app):
    """Six pictures on one: the three Homes side by side, the first start above the second."""
    pictures = [out / app / mode / f"{turn}.jpg" for turn in (1, 2) for mode in ("today", "ro", "seventh")]
    shown = [str(p) if p.exists() else "null:" for p in pictures]
    subprocess.run(["montage", *shown, "-tile", "3x2", "-geometry", "600x400+4+4", "-background", "#808080", str(out / f"{app}.jpg")], stderr=subprocess.DEVNULL)


def report(record):
    print(f"\n######## {record['app']} {(record['facts'] or {}).get('Version', '')} ({clock()})")
    for name, modes in (("", record["modes"]), (" again", record.get("again", {}))):
        for mode, r in modes.items():
            for turn, s in enumerate(r["starts"], 1):
                print(f"  {mode + name:<14} start {turn}: window {'after ' + str(s['window_after_s']) + ' s' if s['window_after_s'] is not None else 'none'}, "
                      f"{'runs' if s['runs'] else 'ended'} at {s['looked_after_s']} s, exit {s['exit']}{', closed when asked' if s.get('closed_by_itself') else ''}: {[w['title'] for w in s['windows']]}")
                if s["says_read_only"]:
                    print("      says:", s["says_read_only"][:3])
                if not s["windows"]:
                    print("      last lines:", *s["last_lines"][-8:], sep="\n        ")
            if r.get("own_home"):
                print("      in its own Home:", summary(r["own_home"]))
            if mode == "today" and r["starts"] and r["starts"][0]["memory_home"]:
                print("      in today's Home, in memory:", summary(r["starts"][0]["memory_home"]))
            if r.get("own_empty_folders"):
                print("      empty folders it made there:", r["own_empty_folders"][:12])
            if r.get("in_user"):
                print("      in ~/user:", summary(r["in_user"]))
            if r.get("beside"):
                print("      declared persistent, or beside its data:", r["beside_bytes"], "(its whole Home)" if r["whole_home_declared"] else "")
    sys.stdout.flush()


def summary(files):
    if isinstance(files, str):
        return files
    total = {}
    for path, size in files:
        name = "/".join(path.split("/")[:2])
        total[name] = [total.get(name, [0, 0])[0] + 1, total.get(name, [0, 0])[1] + size]
    return ", ".join(f"{n} ({c} files, {b} bytes)" for n, (c, b) in sorted(total.items(), key=lambda x: -x[1][1])[:14])


if os.environ.get("TRIAL") == "repeat":
    # One app, eight fresh Homes of each kind, side by side: whether a missing window is the Home's doing or chance.
    app = apps[0]
    print(subprocess.run(["flatpak", "--user", "install", "-y", "--noninteractive", "flathub", app], capture_output=True, text=True).returncode, "installed", app)
    rounds = queue.Queue()
    [rounds.put((k, mode)) for k in range(8) for mode in ("today", "ro", "seventh")]
    def repeat():
        while True:
            try:
                k, mode = rounds.get_nowait()
            except queue.Empty:
                return
            results.append((mode, k, [bool(s["windows"]) for s in one(k, app, mode, f"r{k}")["starts"]]))
    threads = [threading.Thread(target=repeat) for _ in range(3)]
    [t.start() for t in threads]
    [t.join() for t in threads]
    for mode in ("today", "ro", "seventh"):
        seen = [r[2] for r in results if r[0] == mode and len(r[2]) == 2]
        print(f"REPEAT {app} {mode}: {len(seen)} rounds, a window at the first start {sum(s[0] for s in seen)}, at the second {sum(s[1] for s in seen)}")
    (out / "repeat.json").write_text(json.dumps(sorted(results)))
    sys.exit()

threads = [threading.Thread(target=install), *(threading.Thread(target=work) for _ in range(3))]
[t.start() for t in threads]
[t.join() for t in threads]
(out / "results.json").write_text(json.dumps(results))
print(f"\n{clock()}: {len(results)} of {len(apps)} apps, {sum(1 for r in results if r['facts'])} installed")
sys.exit(len(results) != len(apps))
