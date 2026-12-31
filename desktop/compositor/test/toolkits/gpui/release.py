"""What a released GPUI program has mapped, and what our compositor takes it
for: release.py COMPOSITOR PROGRAM OUT."""
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import toolkits  # noqa: E402

compositor, program, out = sys.argv[1:4]
work = tempfile.mkdtemp(prefix="release-")
comp, rt, ctl = toolkits.start_compositor(os.path.abspath(compositor), work, 1)
env = toolkits.client_env(os.path.join(work, "no-root"), rt, [])
log = open(os.path.join(out, "release.log"), "w")
proc = subprocess.Popen([os.path.abspath(program)], env=env, stdout=log, stderr=log, start_new_session=True, cwd=rt)
try:
    win, end = None, time.monotonic() + 60
    while not win and time.monotonic() < end and proc.poll() is None:
        win = next((w for w in ctl.ask({"cmd": "windows"}).get("windows", []) if w.get("mapped")), None)
        time.sleep(0.3)
    if not win:
        raise SystemExit("no window: " + open(log.name, errors="replace").read()[-3000:])
    time.sleep(8)
    win = next(w for w in ctl.ask({"cmd": "windows"})["windows"] if w.get("mapped"))
    print(json.dumps({"the_compositor_says": win.get("toolkit"), "app_id": win.get("app_id"), "size": [win.get("width"), win.get("height")]}))
    names = {" ".join(row.split()[5:]) for row in open(f"/proc/{proc.pid}/maps")}
    print("mapped:", " ".join(sorted(os.path.basename(n) for n in names if n.startswith("/"))))
    data = open(program, "rb").read()
    print("library names in the program:", " ".join(sorted({m.decode() for m in re.findall(rb"lib[a-zA-Z0-9_+-]{2,30}\.so(?:\.[0-9]+)?", data)})))
    where = sorted({m.decode() for m in re.findall(rb"checkouts/gpui-[0-9a-f]+/[0-9a-f]+", data)})
    print("GPUI's checkout named in the program:", where)
    for mark in (b"gpui_platform_linux", b"gpui_linux", b"crates/gpui/src", b"/gpui-"):
        print(f"the program holds {mark.decode()!r}: {data.count(mark)} times")
    print("the program's size:", len(data))
    rect = [win["x"], win["y"], win["width"], win["height"]]
    with open(os.path.join(out, "release.png"), "wb") as f:
        f.write(toolkits.picture(ctl.path, rect))
finally:
    toolkits.stop_window(proc)
    comp.terminate()
    shutil.rmtree(work, ignore_errors=True)
