"""DESIGN ROUND (T2915), goes with it. Run in kit/ on a hosted runner (Linux), never on a person's machine:
it starts an app in the headless session. Frames of the six movements in wall time, the motion and the app's timers slowed alike (this branch by
its own switch, kit/joint-85's copy by its constants), for this branch with edge A, B, none and a red one,
and for kit/joint-85. Says: any red edge pixel on the bar; how far the shape's places are from
kit/joint-85's; contact sheets."""
import json, os, re, socket, subprocess, sys, time
from PIL import Image, ImageChops

KIT = os.getcwd()
MENUBAR = os.path.join(KIT, "../desktop/apps/shell-menubar")
HERE = os.path.join(MENUBAR, "test/t2915")
OUT = os.path.join(KIT, "tests/run/t2915")
FILES = os.environ["KIT_JOB_FILES"]
SOCK = "/tmp/t2915.sock"
SLOW, FRAMES, EVERY = 24, 30, 2
STEP = SLOW / 60
MOVES = [("panel out", "go-panel", "shape"), ("panel to volume", "go-volume", "shape"), ("volume to panel", "go-panel", "shape"),
         ("panel into bar", "go-rest", "shape"), ("volume pill out", "go-pill", "pill"), ("volume pill into bar", "go-pill", "pill")]
RUNS = [("A", "new", "hairline", "gray"), ("A", "new", "hairline", "photo"), ("B", "new", "point", "gray"), ("B", "new", "point", "photo"),
        ("none", "new", "none", "gray"), ("base", "old", "none", "gray"), ("redA", "red", "hairline", "gray"), ("redB", "red", "point", "gray")]

def line(path, obj):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(30)
    s.connect(path)
    s.sendall((json.dumps(obj) + "\n").encode())
    r = b""
    while not r.endswith(b"\n"):
        c = s.recv(1 << 20)
        if not c:
            break
        r += c
    s.close()
    j = json.loads(r)
    if "error" in j:
        raise RuntimeError(f"{obj}: {j['error']}")
    return j

def kit(**kw):
    return line(SOCK, kw).get("ok")

def press(i):
    return kit(op="act", id=i, action="press")

def build():
    os.makedirs(os.path.join(HERE, "base"), exist_ok=True)
    subprocess.run(["git", "fetch", "-q", "--depth", "1", "origin", "kit/joint-85"], check=True)
    root = "desktop/apps/shell-menubar/src/"
    for f in subprocess.check_output(["git", "ls-tree", "--full-tree", "--name-only", "FETCH_HEAD", root], text=True).split():
        with open(os.path.join(HERE, "base", os.path.basename(f)), "wb") as o:
            o.write(subprocess.check_output(["git", "show", f"FETCH_HEAD:{f}"]))
    for name, keys in (("overlay.ts", r"duration: 300|contentInAt: 100|OVERLAY_START_MS = 30"), ("nowPlaying.ts", r"duration: 300|fadeMs: 200|inAtMs: 100|NOW_PLAYING_START_MS = \d+")):
        p = os.path.join(HERE, "base", name)
        text, n = re.subn(f"({keys})", lambda m: re.sub(r"\d+$", lambda d: str(int(d.group()) * SLOW), m.group()), open(p).read())
        print(f"the base's {name}: {n} times slowed", flush=True)
        open(p, "w").write(text)
    scene = open(os.path.join(HERE, "scene.tsx")).read()
    new = scene.replace('"SRC/', '"../../src/')
    old = scene.replace('"SRC/', '"./base/').replace('import { PillRoundContext, type PillRound } from "../../src/barEdge.tsx";\n', "")
    old = old.replace('as PillRound["rim"]', "").replace("<PillRoundContext.Provider value={{ rim: RIM, slow: SLOW }}>", "<>").replace("</PillRoundContext.Provider>", "</>")
    edge = os.path.join(MENUBAR, "src/barEdge.tsx")
    plain = open(edge).read()
    for name, text in (("new", new), ("old", old), ("red", new)):
        if name == "red":
            open(edge, "w").write(plain.replace("border-white/20", "border-[#ff0000]"))
        open(os.path.join(HERE, f"{name}.tsx"), "w").write(text)
        subprocess.run(["node", os.path.join(KIT, "packages/cli/node/cli.mjs"), "build", "--entry", f"test/t2915/{name}.tsx", "--css", "../shell/src/app.css",
                        "--out", os.path.join(OUT, f"{name}.mjs")], cwd=MENUBAR, check=True)
    open(edge, "w").write(plain)

def shoot(name, bundle, rim, ground):
    for f in (SOCK, SOCK + ".renderer"):
        if os.path.exists(f):
            os.remove(f)
    log = open(os.path.join(FILES, f"app-{name}-{ground}.log"), "w")
    # The motion is slowed for this branch by its own switch; the base's components have none.
    app = subprocess.Popen(["node", os.path.join(KIT, "packages/cli/node/cli.mjs"), "start", "--bundle", os.path.join(OUT, f"{bundle}.mjs"), "--size", "384x180"],
                           env=dict(os.environ, KIT_INSPECT=SOCK, RUNE_CPU_FIRST="only", RIM=rim, GROUND=ground, SLOW=str(SLOW),
                                    PHOTO=os.path.join(MENUBAR, "src/pillBorderPhoto.png")), stdout=log, stderr=subprocess.STDOUT)
    for _ in range(300):
        if os.path.exists(SOCK) and os.path.exists(SOCK + ".renderer"):
            break
        time.sleep(0.1)
    time.sleep(4)
    drawn, late = {}, 0.0
    for move, button, target in MOVES:
        d = os.path.join(OUT, f"{name}-{ground}", move.replace(" ", "-"))
        os.makedirs(d, exist_ok=True)
        kit(op="snapshot", path=f"{d}/warm.png")
        press(button)
        start = time.time()
        drawn[move] = []
        for k in range(FRAMES):
            # A little after each of the app's slowed timers.
            wait = start + (k + 0.4) * STEP - time.time()
            if wait > 0:
                time.sleep(wait)
            elif k:
                late = max(late, -wait)
            kit(op="snapshot", path=f"{d}/{k:02d}.png")
            both = kit(op="drawn", ids=[target, f"{target}-edge"]) or {}
            drawn[move].append({i: (both.get(i) or {}).get("bounds") for i in (target, f"{target}-edge")})
        time.sleep(12)
    app.terminate()
    app.wait()
    print(f"{name} {ground}: taken, the latest step {late:.3f} s behind", flush=True)
    return drawn

def frame(name, ground, move, k):
    return Image.open(os.path.join(OUT, f"{name}-{ground}", move.replace(" ", "-"), f"{k:02d}.png")).convert("RGB")

def brightest(img):
    return max(e[1] for e in img.getextrema())

os.makedirs(OUT, exist_ok=True)
build()
drawn = {(n, g): shoot(n, bundle, rim, g) for n, bundle, rim, g in RUNS}
say = []
for n in ("redA", "redB"):
    for move, _, _ in MOVES:
        on, under, at = 0, 0, []
        for k in range(FRAMES):
            r, g, _ = frame(n, "gray", move, k).split()
            red = ImageChops.subtract(r, g).point(lambda v: 255 if v > 8 else 0)
            here = red.crop((0, 0, red.width, 56)).histogram()[255]
            on += here
            under += red.crop((0, 56, red.width, 260)).histogram()[255]
            if here:
                at.append(k)
        say.append(f"bar {n} {move}: red edge pixels on the bar {on} (frames {at}), under it {under}")
# A shape that reaches under the bar has its edge there. The bar is 28 pt; a point and a half of the
# shape under it is left for the time between the reading of its place and the picture.
for n in ("redA", "redB"):
    for move, _, target in MOVES:
        out, bare = 0, []
        for k in range(FRAMES):
            box = drawn[(n, "gray")][move][k][target]
            if box and box[1] + box[3] > 29.5:
                out += 1
                r, g, _ = frame(n, "gray", move, k).split()
                red = ImageChops.subtract(r, g).point(lambda v: 255 if v > 8 else 0)
                if not red.crop((0, 56, red.width, 260)).histogram()[255]:
                    bare.append(k)
        say.append(f"edge {n} {move}: {out} frames with the shape under the bar, of them without an edge: {bare}")
for n in ("none", "A", "B"):
    for move, _, target in MOVES:
        pairs = [(x[target], y[target]) for x, y in zip(drawn[(n, "gray")][move], drawn[("base", "gray")][move])]
        diffs = [max(abs(p - q) for p, q in zip(x, y)) for x, y in pairs if x and y]
        gone = sum((x is None) != (y is None) for x, y in pairs)
        edge = max((abs(p - q) for v in drawn[(n, "gray")][move] if v[target] and v[f"{target}-edge"] for p, q in zip(v[target], v[f"{target}-edge"])), default=0)
        ends = max((abs(p - q) for x, y in pairs[-3:] if x and y for p, q in zip(x, y)), default=0)
        say.append(f"places {n} {move}: from the base {max(diffs, default=0):.3f} pt at most (mean {sum(diffs) / max(1, len(diffs)):.3f}) over {len(diffs)} frames, {gone} drawn in one only, at the end {ends:.3f}; the edge from its shape {edge:.3f} pt")
for n in ("A", "B"):
    for g in ("gray", "photo"):
        rows = range(0, FRAMES, EVERY)
        sheet = Image.new("RGB", (len(MOVES) * 666 - 10, len(rows) * 270 - 10), (200, 48, 200))
        for c, (move, _, _) in enumerate(MOVES):
            for r, k in enumerate(rows):
                sheet.paste(frame(n, g, move, k).crop((56, 0, 712, 260)), (c * 666, r * 270))
        sheet.save(os.path.join(FILES, f"sheet-{n}-{'dark-grey' if g == 'gray' else 'dark-picture'}.png"))
json.dump({f"{n}-{g}": v for (n, g), v in drawn.items()}, open(os.path.join(FILES, "drawn.json"), "w"))
open(os.path.join(FILES, "report.txt"), "w").write("\n".join(say) + "\n")
print("\n".join(say))
