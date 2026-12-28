#!/usr/bin/env python3
"""Runs web-probe on Linux under our own compositor with no screen. Runs without root.

From a checkout, where the engine's environment (CEF_PATH, KIT_CEF_DIR, KIT_WEB_HELPER) is the
caller's (crates/web-cef):

    python3 -I tests/tools/web-probe/run-linux.py check --compositor BIN --probe BIN --out DIR
    python3 -I tests/tools/web-probe/run-linux.py scales --compositor BIN --probe BIN --out DIR
    python3 -I tests/tools/web-probe/run-linux.py memory --compositor BIN --probe BIN --out DIR

`check` says which of the probe's measurements came out, and ends with `PASS: 0 failed` or
`FAIL: n failed`. `scales` does the same for the pictures and the input at each screen scale.
`memory` prints the memory of 1, 5 and 30 pages.

From a reading pack (PACK.md), on a machine with a graphics card:

    python3 -I run-linux.py reading
    python3 -I run-linux.py compare

Each writes one text file, web-view-reading.txt or web-view-compare.txt. It ends what it started.
"""
import argparse
import os
import re
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import time
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
# The engine asks no server for anything of its own.
QUIET = "--disable-component-update --disable-background-networking"
# (name, the pattern a good run's output holds)
CHECKS = (
    ("the first page drew a first frame", r"^cold first frame: Some\("),
    ("a second view drew a first frame", r"^warm first frame .*: Some\("),
    ("an animating page presented frames", r"frames presented in the last 5 s: [1-9]"),
    ("the window drew the animating page's frames as they came", r"callback to submit: n=([3-9]\d|\d{3,}) "),
    ("a resize was answered by frames of the new width", r"matched by a frame of exactly that width: [1-9]"),
    ("twice the pixels at scale 2", r"^scale 2: .*frame Some\(\(760, "),
    ("the page repainted under the pointer", r"^pointer move to the frame with the hover change: n=[1-9]"),
    ("a click reached the field", r'^click in field: Some\("focus:field"\)'),
    ("typed characters reached the page", r"^key to the next frame after the page saw the character: n=[1-9]"),
    ("the select's list came as a second picture", r"^select popup frames: [1-9]"),
    ("the wheel scrolled the page", r"^wheel to the next frame after the page scrolled: n=[1-9]"),
)
# What the engine is started with, in the order tried until a frame comes as a dmabuf.
FLAGS = ("", "--ozone-platform=wayland", "--ozone-platform=wayland --use-angle=vulkan --enable-features=Vulkan",
         "--ozone-platform=wayland --use-gl=angle --use-angle=gl-egl --ignore-gpu-blocklist")


def colours(path):
    """How many pixels of the PNG are pure red, green and blue (8 bits a channel, no interlace)."""
    data = open(path, "rb").read()
    pos, idat = 8, b""
    while pos < len(data):
        n, kind = struct.unpack(">I4s", data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + n]
        if kind == b"IHDR":
            w, h, depth, colour = struct.unpack(">IIBB", body[:10])
        elif kind == b"IDAT":
            idat += body
        pos += n + 12
    bpp = {2: 3, 6: 4}[colour]
    raw, row, prior = zlib.decompress(idat), w * bpp, bytearray(w * bpp)
    found = {(255, 0, 0): 0, (0, 255, 0): 0, (0, 0, 255): 0}
    for y in range(h):
        kind, line = raw[y * (row + 1)], bytearray(raw[y * (row + 1) + 1:(y + 1) * (row + 1)])
        for i in range(row):
            a = line[i - bpp] if i >= bpp else 0
            b = prior[i]
            c = prior[i - bpp] if i >= bpp else 0
            if kind == 1:
                line[i] = (line[i] + a) & 255
            elif kind == 2:
                line[i] = (line[i] + b) & 255
            elif kind == 3:
                line[i] = (line[i] + (a + b) // 2) & 255
            elif kind == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                line[i] = (line[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        for x in range(0, row, bpp):
            px = tuple(line[x:x + 3])
            if px in found:
                found[px] += 1
        prior = line
    return list(found.values())


def run(compositor, probe, mode, out, env, size="1920x1200", scale="1", renderer="pixman", hz=None, limit=420):
    """One probe under a compositor of its own. What it printed."""
    os.makedirs(out, exist_ok=True)
    rt = tempfile.mkdtemp(prefix="wp-")
    env = dict(env, XDG_RUNTIME_DIR=rt, KIT_PROBE_OUT=out, KIT_NEW_INSTANCE="test")
    env["KIT_WEB_FLAGS"] = f"{QUIET} {env.get('KIT_WEB_FLAGS', '')}"
    for name in ("WAYLAND_DISPLAY", "DISPLAY", "NOTIFY_SOCKET"):
        env.pop(name, None)
    if hz:
        env.update(ROUGE_COMPOSITOR_TEST_INPUT="1", ROUGE_COMPOSITOR_TEST_FLIPS="1", ROUGE_COMPOSITOR_TEST_REFRESH=str(hz))
    log = open(os.path.join(out, "compositor.log"), "w")
    comp = subprocess.Popen([compositor, "--headless", "--size", size, "--scale", scale, "--renderer", renderer,
                             "--socket", "wayland-wp", "--control", "--no-shell-folders", "--wallpaper", "none"],
                            env=env, stdout=log, stderr=subprocess.STDOUT)
    try:
        ctl = os.path.join(rt, "wayland-wp.control")
        end = time.monotonic() + 20
        while not os.path.exists(ctl):
            if comp.poll() is not None or time.monotonic() > end:
                return f"the compositor did not start:\n{open(log.name).read()[-2000:]}\n"
            time.sleep(0.1)
        penv = dict(env, WAYLAND_DISPLAY="wayland-wp", KIT_PROBE_COMPOSITOR=ctl, KIT_INSPECT=os.path.join(rt, "inspect.sock"))
        command = [probe, mode]
        if shutil.which("dbus-run-session"):
            command = ["dbus-run-session", "--", *command]
        p = subprocess.Popen(command, env=penv, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            text = p.communicate(timeout=limit)[0].decode(errors="replace")
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, signal.SIGKILL)
            text = p.communicate()[0].decode(errors="replace") + f"\nTIMEOUT: the probe did not end in {limit} s\n"
        return text + f"\nprobe exit status: {p.returncode}\n"
    finally:
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        shutil.rmtree(rt, ignore_errors=True)


def check(a):
    env = dict(os.environ, KIT_WEB_DEBUG="1")
    text = run(a.compositor, a.probe, "measure", a.out, env)
    print(text)
    failed = [name for name, pattern in CHECKS if not re.search(pattern, text, re.M)]
    picture = os.path.join(a.out, "chart-screen.png")
    seen = colours(picture) if os.path.exists(picture) else [0]
    print(f"pure red, green and blue pixels on the screen: {seen}")
    if min(seen) < 1000:
        failed.append("the page's colours are on the screen")
    if not re.search(r"^probe exit status: 0$", text, re.M):
        failed.append("the probe ended on its own with status 0")
    for name in failed:
        print("FAIL:", name)
    total = len(CHECKS) + 2
    print(f"{total - len(failed)} of {total} passed")
    print("PASS: 0 failed" if not failed else f"FAIL: {len(failed)} failed")
    return 1 if failed else 0


def scales(a):
    env = dict(os.environ)
    # A screen that holds the probe's window at scale 2.
    text = run(a.compositor, a.probe, "scales", a.out, env, size="2800x2000")
    print(text)
    lines = re.findall(r"^(PASS|FAIL) (scales\.\S+?):", text, re.M)
    failed = [name for kind, name in lines if kind == "FAIL"]
    # 1 for the load, 3 for each of 8 looks at a view, 3 for each of 3 scales with presses.
    if len(lines) != 34 or not re.search(r"^probe exit status: 0$", text, re.M):
        failed.append(f"the probe ran to its end with its 34 checks (it printed {len(lines)})")
    for name in failed:
        print("FAIL:", name)
    print("PASS: 0 failed" if not failed else f"FAIL: {len(failed)} failed")
    return 1 if failed else 0


def memory(a):
    text = run(a.compositor, a.probe, "memory", a.out, dict(os.environ))
    print("\n".join(l for l in text.splitlines() if re.match(r"(==| |probe|TIMEOUT)", l)))
    return 0 if re.search(r"30 pages: footprint", text) else 1


def at(samples, share):
    return sorted(samples)[min(len(samples) - 1, int(len(samples) * share))]


def compare(a, comp, probe, engine, out, env, say):
    """Old (the engine in the app's process) and new (in a program of its own), in turns."""
    size = (a.size or ["2560x1600"])[0]
    w, h = (int(v) for v in size.split("x"))
    presses, ends = {}, []
    say(f"a screen of {size} at scale 2 and {a.hz} Hz; old: the engine in the app's process, new: in a program of its own")
    for n, way in enumerate(("old", "new", "new", "old")):
        e = dict(env, KIT_PROBE_RATES="60,120", KIT_PROBE_SECONDS=str(a.seconds), KIT_PROBE_WINDOW=f"{w // 2}x{h // 2}")
        if way == "new":
            e["KIT_WEB_ENGINE"] = engine
        text = run(comp, probe, "reading", os.path.join(out, f"moving{n}"), e, size=size, scale="2", renderer=a.renderer, hz=a.hz, limit=180)
        keep = r"(==|first frame|moving page|  frames the|  time in|  engine's frame|  our drawing|  CPU|  memory|  wheel|NO FRAME|TIMEOUT|the compositor|the page does|probe failed)"
        pictures = sorted({"on the card" if k.startswith("dmabuf") else "through memory" for k in re.findall(r"^  \d+ x (.*)$", text, re.M)})
        say(f"\n# {way}, a moving page: pictures {' and '.join(pictures) or 'NONE'}")
        say("\n".join(l for l in text.splitlines() if re.match(keep, l)))
        ends.append(text)
        text = run(comp, probe, "rest", os.path.join(out, f"rest{n}"), e, size=size, scale="2", renderer=a.renderer, hz=a.hz, limit=180)
        for kind, values in re.findall(r"^samples ([a-z-]+) \[(.*)\]$", text, re.M):
            presses.setdefault((kind, way), []).extend(float(v) for v in values.split(",") if v.strip())
        ends.append(text)
    say("\n# One move, one key, on a page at rest: ms until")
    for kind, until in (("move", "the engine's picture"), ("move-drawn", "our drawing with it"), ("key", "the engine's picture"), ("key-drawn", "our drawing with it")):
        for way in ("old", "new"):
            v = presses.get((kind, way))
            say(f"{kind.split('-')[0]:4} to {until}, {way}: " + (f"n={len(v)} middle={at(v, .5):.2f} p95={at(v, .95):.2f} p99={at(v, .99):.2f}" if v else "NONE"))
    say(f"runs that ended by themselves: {sum('probe exit status: 0' in t for t in ends)} of {len(ends)}")


def reading(a):
    """The pack's reading: what stops the engine first, then what a frame costs on this card. Or the
    engine in the app's process against the engine in a program of its own."""
    started = time.monotonic()
    bin, cef = os.path.join(HERE, "bin"), os.path.join(HERE, "cef")
    out = os.path.abspath(a.out or f"web-view-{a.what}")
    os.makedirs(out, exist_ok=True)
    report = open(os.path.join(os.getcwd(), f"web-view-{a.what}.txt"), "w")

    def say(text):
        text = re.sub(r" \(GPU: .*\)", "", text)  # which card it is, is the machine's own business
        print(text, flush=True)
        report.write(text + "\n")
        report.flush()

    page = os.sysconf("SC_PAGE_SIZE")
    with open(os.path.join(cef, "libcef.so"), "rb") as f:
        head = f.read(64)
        phoff, size, count = struct.unpack_from("<Q", head, 32)[0], *struct.unpack_from("<HH", head, 54)
        f.seek(phoff)
        aligns = [struct.unpack_from("<Q", h, 48)[0] for h in (f.read(size) for _ in range(count)) if struct.unpack_from("<I", h)[0] == 1]
    say(f"machine: {os.uname().machine}, memory page {page} bytes")
    say(f"the engine's library is aligned to {min(aligns)} bytes: {'it can be loaded here' if min(aligns) >= page else 'IT CANNOT BE LOADED HERE'}")

    # Libraries the system lacks are taken from the pack, and no other: the system's own stay.
    extra = tempfile.mkdtemp(prefix="wp-lib-")
    env = dict(os.environ, KIT_CEF_DIR=cef, KIT_WEB_HELPER=os.path.join(bin, "kit-web-helper"))
    env["LD_LIBRARY_PATH"] = f"{extra}:{cef}"
    files = [os.path.join(cef, "libcef.so"), *(os.path.join(bin, n) for n in ("web-probe", "rouge-compositor"))]
    while True:
        missing, errors = set(), set()
        for f in files:
            r = subprocess.run(["ldd", f], env=env, capture_output=True, text=True)
            missing |= set(re.findall(r"^\s*(\S+) => not found", r.stdout, re.M))
            errors |= {l.strip() for l in (r.stdout + r.stderr).splitlines() if "GLIBC" in l and "not found" in l}
        have = {m for m in missing if os.path.exists(os.path.join(HERE, "lib", m))}
        new = [m for m in have if not os.path.exists(os.path.join(extra, m))]
        for m in new:
            os.symlink(os.path.join(HERE, "lib", m), os.path.join(extra, m))
        if not new:
            break
    say(f"libraries taken from the pack: {', '.join(sorted(os.listdir(extra))) or 'none'}")
    for e in sorted(errors) + [f"not found: {m}" for m in sorted(missing - have)]:
        say(f"CANNOT RUN: {e}")
    if errors or missing - have or min(aligns) < page:
        return 1

    comp, probe = os.path.join(bin, "rouge-compositor"), os.path.join(bin, "web-probe")
    if a.what == "compare":
        compare(a, comp, probe, os.path.join(cef, "kit-web-engine"), out, env, say)
        shutil.rmtree(extra, ignore_errors=True)
        say(f"\nend of the comparison, after {(time.monotonic() - started) / 60:.1f} minutes")
        return 0

    def one(name, flags, size, rates, seconds):
        w, h = (int(v) for v in size.split("x"))
        e = dict(env, KIT_WEB_FLAGS=flags, KIT_PROBE_RATES=rates, KIT_PROBE_SECONDS=str(seconds), KIT_PROBE_WINDOW=f"{w // 2}x{h // 2}")
        text = run(comp, probe, "reading", os.path.join(out, name), e, size=size, scale="2", renderer=a.renderer, hz=a.hz, limit=60 + 60 * len(rates.split(",")))
        keep = r"(==|first frame|moving page|  |NO FRAME|probe|TIMEOUT|window ready|kit: the window is drawn on|kit: surface|the compositor)"
        return text, "\n".join(l for l in text.splitlines() if re.match(keep, l))

    say("\n# Which of the engine's settings hands frames over on the card")
    best = ""
    for i, flags in enumerate(FLAGS):
        text, short = one(f"flags{i}", flags, "2560x1600", "60", 3)
        kinds = sorted(set(re.findall(r"^  \d+ x (.*)$", text, re.M)))
        say(f"[{flags or 'as the engine chooses'}] {'; '.join(kinds) or 'NO FRAME'}")
        if any(k.startswith("dmabuf") for k in kinds):
            best = flags
            break
    for size in a.size or ["2560x1600", "5120x2880"]:
        say(f"\n# {size} at scale 2, a screen of {a.hz} Hz, the page over the whole window; engine settings: {best or 'its own'}")
        say(one(size, best, size, "60,120", a.seconds)[1])
    shutil.rmtree(extra, ignore_errors=True)
    say("\nend of reading")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("what", choices=["check", "scales", "memory", "reading", "compare"])
    ap.add_argument("--compositor")
    ap.add_argument("--probe")
    ap.add_argument("--out")
    ap.add_argument("--size", action="append", help="reading: the screens to try, WxH in pixels")
    ap.add_argument("--hz", type=int, default=120)
    ap.add_argument("--seconds", type=int, default=10)
    ap.add_argument("--renderer", default="auto", help="reading: the compositor's renderer")
    a = ap.parse_args()
    if a.what in ("reading", "compare"):
        sys.exit(reading(a))
    a.compositor, a.probe, a.out = os.path.abspath(a.compositor), os.path.abspath(a.probe), os.path.abspath(a.out)
    sys.exit({"check": check, "scales": scales, "memory": memory}[a.what](a))


if __name__ == "__main__":
    main()
