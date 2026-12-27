from common import *
# T2091: apps of GTK 3 from Flathub: what each is taken for at its first window, and what it has mapped by then.
KIND, SCALE, SIZE, APPS = sys.argv[1], int(sys.argv[2]), tuple(map(int, sys.argv[3].split("x"))), sys.argv[4:]
MARK = re.compile(r"^lib(gtk-|gdk-3|SDL|sdl|decor|wx_|Qt|xul|cef|gegl)")
subprocess.run(["flatpak", "override", "--user", "--filesystem=xdg-config/gtk-4.0/gtk.css:ro", "--filesystem=xdg-config/gtk-3.0/gtk.css:ro"])
style("on"); name = f"wl-{KIND}"; comp, ctl, env, log = start(OLD if KIND == "before" else NEW, name, SCALE, SIZE); print(f"--- {KIND}")
subprocess.run(["dbus-update-activation-environment", f"WAYLAND_DISPLAY={name}"])
def lines(pid):
    try: return Path(f"/proc/{pid}/maps").read_text().splitlines()
    except OSError: return []
for app in APPS:
    short = app.split(".")[-1]; had = len(answers(name))
    for v in ("3.0", "4.0"): (home / f".var/app/{app}/config/gtk-{v}").mkdir(parents=True, exist_ok=True)
    began = time.monotonic()
    subprocess.Popen(["flatpak", "run", "--user", app], env={**os.environ, "WAYLAND_DISPLAY": name}, stdout=open(O / f"{short}.log", "w"), stderr=subprocess.STDOUT, start_new_session=True)
    got = until(lambda: answers(name)[had:], 90)
    if not got:
        print(f"{short}: no window in 90 s: {(O / f'{short}.log').read_text()[-300:]!r}", flush=True); subprocess.run(["flatpak", "kill", app], capture_output=True); continue
    said, pid, ms, late = got[0]; pid = pid or late; at = lines(pid)
    files = {}
    for l in at:
        if "/" in l: files.setdefault(l.rsplit("/", 1)[-1].strip(), []).append(l)
    marks = sorted(n for n in files if MARK.match(n)); size = sum(len(l) + 1 for l in at)
    first3 = next((sum(len(x) + 1 for x in at[:i]) for i, l in enumerate(at) if "libgtk-3.so" in l), None)
    exe = os.readlink(f"/proc/{pid}/exe") if pid and os.path.exists(f"/proc/{pid}") else None
    print(f"{short}: {[a[:3] if a[0] else ('not read', a[3]) for a in got]} after {time.monotonic() - began:.1f} s; {exe}; list of {size} bytes, GTK 3 at byte {first3}; {marks}", flush=True)
    time.sleep(10)
    later = sorted(n for n in {l.rsplit('/', 1)[-1].strip() for l in lines(pid) if '/' in l} if MARK.match(n))
    if later != marks: print(f"   10 s later also: {sorted(set(later) - set(marks))}")
    print(f"   windows: {[(w['title'][:40], w['toolkit'], w['factor'], w['own']) for w in mapped(ctl)]}; all answers: {[a[:3] if a[0] else ('not read', a[3]) for a in answers(name)[had:]]}", flush=True)
    # Who brought SDL or libdecor: the mapped files that name it as needed.
    if any(m.startswith(("libSDL", "libdecor")) for m in later):
        needs = {}
        for l in {l.split(None, 5)[5].strip() for l in lines(pid) if "/" in l and ".so" in l}:
            try: text = subprocess.run(["readelf", "-d", f"/proc/{pid}/root{l}"], capture_output=True, text=True, timeout=10).stdout
            except Exception: continue
            for n in re.findall(r"NEEDED.*\[(lib(?:SDL|decor)[^\]]*)\]", text): needs.setdefault(n, []).append(l.rsplit("/", 1)[-1])
        print(f"   needed by: {needs}", flush=True)
    for _ in range(3):
        if len(mapped(ctl)) < 2: break
        hc.ask(ctl, {"cmd": "test_key", "code": 1}); time.sleep(1.5)
    time.sleep(1); print(f"   in the picture: {[(w['title'][:40], w['toolkit'], w['factor'], w['own'], [w['width'], w['height']]) for w in mapped(ctl)]}", flush=True)
    (out / f"{short}-{KIND}.png").write_bytes(hc.ask(ctl, {"cmd": "picture"})["png"])
    subprocess.run(["flatpak", "kill", app], capture_output=True); until(lambda: not mapped(ctl), 10)
hc.stop(comp, log)
