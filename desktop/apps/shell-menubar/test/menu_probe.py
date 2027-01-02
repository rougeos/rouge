"""Trial only (T3192), removed before the branch lands: where the time goes at the first menu after
the start. The setup of menu_key.py, with the first presses timed, the program's threads sampled and,
with `gdb`, their stacks taken."""
import os, re, signal, subprocess, sys, tempfile, threading, time, datetime, shutil
import menu_key as m
from menu_key import *  # noqa: F401,F403

GDB = os.environ.get("PROBE_GDB")
TICK = os.sysconf("SC_CLK_TCK")


def threads(pid):
    out = {}
    try:
        for tid in os.listdir(f"/proc/{pid}/task"):
            with open(f"/proc/{pid}/task/{tid}/schedstat") as f:
                ran, waited = f.read().split()[:2]
            with open(f"/proc/{pid}/task/{tid}/stat") as f:
                s = f.read()
            name = s[s.index("(") + 1:s.rindex(")")]
            rest = s[s.rindex(")") + 2:].split()
            out[int(tid)] = (name, int(ran) / 1e6, int(waited) / 1e6, rest[0], int(rest[7]), int(rest[9]))
    except OSError:
        pass
    return out


def main(work, presses, busy):
    rt, home, folder = (os.path.join(work, d) for d in ("run", "home", "shell.d"))
    for d in (rt, home, folder):
        os.mkdir(d, 0o700)
    share = os.path.join(work, "image", "share")
    os.makedirs(os.path.join(share, "applications"))
    inspect = inspect_path(os.path.join(RUN, "inspect-probe.sock"))
    addon = os.environ.get("KIT_ADDON") or os.path.join(KIT, "target", "addon", "kit_node_host.node")
    helper = os.environ.get("KIT_SYSTEM_HELPER") or os.path.join(KIT, "target", "addon", "kit-system")
    given = {"KIT_INSPECT": inspect, "KIT_ADDON": addon, "KIT_SYSTEM_HELPER": helper, "KIT_SYSTEM_IMAGE": os.path.dirname(share),
             "KIT_TEST_IMAGE_SHARE": share, "KIT_TEST_OWNER_UNCHECKED": "1", "KIT_TRACE": "1", "KIT_TRACE_WINDOW": "1", "KIT_TRACE_LAUNCH": "1"}
    login = m.NoWork(work, "system")
    given["DBUS_SYSTEM_BUS_ADDRESS"] = login.address
    wrap = os.path.join(work, "wrap.py")
    with open(wrap, "w") as f:
        f.write("import ctypes, os, sys\nctypes.CDLL(None).prctl(0x59616d61, ctypes.c_ulong(-1))\nos.execv(sys.argv[1], sys.argv[1:])\n")
    with open(os.path.join(folder, "shell.shell"), "w") as f:
        f.write(f"command = /usr/bin/env {' '.join(f'{k}={v}' for k, v in given.items())} /usr/bin/python3 {wrap} {NODE} {CLI} start --app {m.PROGRAM} --bundle {m.PROGRAM}/dist/app.mjs\n"
                "order = 20\nreserves = yes\nfeed = yes\napps = yes\napp_menus = yes\nmay_lock = yes\nmenu = com.rougeos.Shell.menu-bar\nlauncher = com.rougeos.Shell.launcher\n")
    name = "probe"
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, HOME=home, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env["ROUGE_COMPOSITOR_LOG"] = "rouge_compositor=info,rouge_compositor::menu_key=debug,rouge_compositor::popup_grab=debug"
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman",
                             "--socket", name, "--control", "--shell-folders", folder, "--wallpaper", "none"],
                            cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, name + ".control")
    window = None
    gdb = None
    try:
        wait_for(lambda: os.path.exists(ctl), 15)
        bar = Inspect(inspect)

        def tree():
            try:
                return bar.tree()
            except (InspectError, OSError):
                return {}

        began = time.time()
        assert wait_for(lambda: find(tree(), "menu-bar-system"), 90), "no bar"
        print(f"bar after {time.time() - began:.1f} s")

        def key(code, state=None):
            ask(ctl, dict({"cmd": "test_key", "code": code}, **({"state": state} if state else {})))

        token = ask(ctl, {"cmd": "test_token"})["token"]
        window = App(bundle=WINDOW, size="1000x700", painter="cpu", cwd=KIT,
                     env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name, "XDG_ACTIVATION_TOKEN": token})
        window.wait_first_frame(60)
        window.wait_sockets()

        def focused():
            return any(w.get("focused") for w in ask(ctl, {"cmd": "windows"}).get("windows", []))

        wait_for(focused, 30)
        bar_at = time.time()
        print(f"window focused {bar_at - began:.1f} s after the start was waited for")
        time.sleep(float(os.environ.get("PROBE_WAIT", "6")))
        pid = None
        for p in filter(str.isdigit, os.listdir("/proc")):
            try:
                with open(f"/proc/{p}/cmdline", "rb") as f:
                    words = f.read().split(b"\0")
                with open(f"/proc/{p}/environ", "rb") as f:
                    if b"--app" in words and inspect.encode() in f.read():
                        pid = int(p)
            except OSError:
                pass
        print("program", pid)
        for p in filter(str.isdigit, os.listdir("/proc")):
            try:
                with open(f"/proc/{p}/cmdline", "rb") as f:
                    words = f.read().split(b"\0")
                if words[1:2] == [b"session"] and words[0].endswith(b"kit-system"):
                    status = dict(l.split(":", 1) for l in open(f"/proc/{p}/status").read().splitlines())
                    ran = sum(v[1] for v in threads(int(p)).values())
                    print(f"COST helper rss {status['VmRSS'].split()[0]} kB, threads {status['Threads'].strip()}, ran {ran:.1f} ms, asked {login.came}")
            except OSError:
                pass
        rss = dict(l.split(":", 1) for l in open(f"/proc/{pid}/status").read().splitlines())["VmRSS"].split()[0]
        print(f"COST program rss {rss} kB, ran {sum(v[1] for v in threads(pid).values()):.0f} ms")
        if GDB:
            script = os.path.join(work, "gdb.py")
            with open(script, "w") as f:
                f.write("""
import gdb, time
for c in ("set pagination off", "set confirm off", "handle SIGINT stop noprint nopass", "handle SIGUSR1 nostop noprint pass", "handle SIGPIPE nostop noprint pass", "set print frame-arguments none"):
    gdb.execute(c)
gdb.write("ATTACHED\\n"); gdb.flush()
while True:
    try:
        gdb.execute("continue")
    except gdb.error as e:
        break
    gdb.write("SAMPLE %.3f\\n" % time.time())
    for t in gdb.selected_inferior().threads():
        try:
            with open("/proc/%d/task/%d/stat" % (t.ptid[0], t.ptid[1])) as f:
                pass
            t.switch()
            fr, names = gdb.newest_frame(), []
            while fr is not None and len(names) < 60:
                names.append(fr.name() or (gdb.solib_name(fr.pc()) or "?").split("/")[-1])
                fr = fr.older()
        except Exception as e:
            names = [str(e)]
        gdb.write("T %s|%s\\n" % (t.name, ";".join(names)))
    gdb.flush()
""")
            out = os.path.join(os.environ.get("KIT_JOB_FILES", work), "gdb.txt")
            gdb = subprocess.Popen([GDB, "-batch", "-nx", "-p", str(pid), "-x", script], stdout=open(out, "w"), stderr=subprocess.STDOUT,
                                   env=dict(os.environ, **({"LD_LIBRARY_PATH": os.environ["PROBE_LIBS"]} if "PROBE_LIBS" in os.environ else {})))
            if not wait_for(lambda: "ATTACHED" in open(out, errors="replace").read(), 120):
                print("gdb did not attach", open(out).read()[-2000:])
            time.sleep(1)
        late = int(os.environ.get("PROBE_LATE_LOAD", "0"))
        if late:
            busy.extend(subprocess.Popen([sys.executable, "-c", "while True: pass"]) for _ in range(late))
            busy.append(subprocess.Popen([sys.executable, "-c", f"import subprocess\nwhile True: subprocess.run([{NODE!r}, '-e', '0'])"]))
        for n in range(presses):
            samples = []
            stop = threading.Event()

            def sample():
                while not stop.is_set():
                    samples.append((time.time(), threads(pid)))
                    time.sleep(0.005)
            s = threading.Thread(target=sample)
            s.start()
            start_at = 0 if n == 0 else len(open(log_path, errors="replace").read())
            before = threads(pid)
            at = time.time()
            key(CTRL, "press")
            key(ESC)
            key(CTRL, "release")
            seen = None
            sent = 0
            while time.time() - at < 6:
                if GDB and time.time() - at < 4 and time.time() - at > sent * 0.1:
                    os.kill(pid, signal.SIGINT)
                    sent += 1
                if seen is None and find(tree(), MENU):
                    seen = time.time() - at
                if seen is not None and time.time() - at > max(2.5, seen + 0.3):
                    break
                time.sleep(0.02)
            stayed = bool(find(tree(), MENU))
            after = threads(pid)
            stop.set()
            s.join()
            print(f"=== press {n + 1}: menu in the tree after {seen and round(seen * 1000)} ms, there at the end: {stayed}, keyboard left the window: {not focused()}")
            for tid, (tname, ran, waited, state, minf, majf) in sorted(after.items(), key=lambda kv: -(kv[1][1] - before.get(kv[0], (0, 0, 0))[1])):
                b = before.get(tid, (tname, 0, 0, "", 0, 0))
                if ran - b[1] > 5:
                    print(f"   thread {tname}: ran {ran - b[1]:.0f} ms, waited for a processor {waited - b[2]:.0f} ms, faults {minf - b[4]}/{majf - b[5]}")
            if n == 0:
                main_tid = pid
                last = None
                bucket = 0
                for when, th in samples:
                    t = when - at
                    if t < bucket or main_tid not in th:
                        continue
                    name_, ran, waited, state, minf, majf = th[main_tid]
                    total = sum(v[1] for v in th.values())
                    if last:
                        print(f"   at {t * 1000:5.0f}: main ran {ran - last[0]:4.0f} waited {waited - last[1]:4.0f} state {state}; all threads ran {total - last[2]:5.0f}")
                    last = (ran, waited, total)
                    bucket = t + 0.1
            text = open(log_path, errors="replace").read()[start_at:]
            for line in text.splitlines():
                mm = re.match(r"(\S+Z)\s+\w+\s+(.*)", line)
                if not mm or "could not resolve anchor" in line:
                    continue
                t = datetime.datetime.fromisoformat(mm[1].replace("Z", "+00:00")).timestamp() - at
                print(f"   {t * 1000:7.0f}  {re.sub(r'rouge_compositor::(shell: shell process `shell`: )?', '', mm[2])[:420]}")
            if find(tree(), MENU):
                key(ESC)
            wait_for(lambda: find(tree(), MENU) is None and focused(), 10)
            time.sleep(3)
    finally:
        if gdb:
            gdb.terminate()
        if window:
            window.stop()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        login.answers.set()
        login.bus.kill()
        shutil.copy(log_path, os.path.join(os.environ.get("KIT_JOB_FILES", "/tmp"), "probe-compositor.log"))


if __name__ == "__main__":
    if os.environ.get("PROBE_EARLY"):
        open("/tmp/t3192-early", "w").close()
    elif os.path.exists("/tmp/t3192-early"):
        os.unlink("/tmp/t3192-early")
    work = tempfile.mkdtemp(prefix="probe-")
    load = int(sys.argv[1]) if len(sys.argv) > 1 else 0
    busy = [subprocess.Popen([sys.executable, "-c", "while True: pass"]) for _ in range(load)]
    try:
        print(f"######## load {load}, processors {os.cpu_count()}")
        main(work, int(sys.argv[2]) if len(sys.argv) > 2 else 3, busy)
    finally:
        for p in busy:
            p.kill()
        shutil.rmtree(work, ignore_errors=True)
