"""DESIGN ROUND (T2915), goes with it. Run in kit/ on a hosted runner (Linux), never on a person's machine:
it starts an app in the headless session. Frame by frame (the renderer's virtual clock, the motion slowed
so that the app's own timers keep step) the six movements, for this branch with edge A, B and none, and
for kit/joint-85. Says: any bar pixel brighter than without the edge; how far the shape's places are from
kit/joint-85's; contact sheets."""
import json, os, socket, subprocess, sys, time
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
RUNS = [("A", "new", "hairline"), ("B", "new", "point"), ("none", "new", "none"), ("base", "old", "none")]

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

def clock(**p):
    line(SOCK + ".renderer", {"jsonrpc": "2.0", "id": 1, "method": "clock", "params": p})

def press(i):
    for n in range(20):
        clock(advance=0.0)
        time.sleep(0.05)
        try:
            return kit(op="act", id=i, action="press")
        except RuntimeError:
            if n == 19:
                raise

def build():
    os.makedirs(os.path.join(HERE, "base"), exist_ok=True)
    subprocess.run(["git", "fetch", "-q", "--depth", "1", "origin", "kit/joint-85"], check=True)
    root = "desktop/apps/shell-menubar/src/"
    for f in subprocess.check_output(["git", "ls-tree", "--full-tree", "--name-only", "FETCH_HEAD", root], text=True).split():
        with open(os.path.join(HERE, "base", os.path.basename(f)), "wb") as o:
            o.write(subprocess.check_output(["git", "show", f"FETCH_HEAD:{f}"]))
    scene = open(os.path.join(HERE, "scene.tsx")).read()
    new = scene.replace('"SRC/', '"../../src/')
    old = scene.replace('"SRC/', '"./base/').replace('import { PillRoundContext, type PillRound } from "../../src/barEdge.tsx";\n', "")
    old = old.replace('as PillRound["rim"]', "").replace("<PillRoundContext.Provider value={{ rim: RIM, slow: SLOW }}>", "<>").replace("</PillRoundContext.Provider>", "</>")
    for name, text in (("new", new), ("old", old)):
        open(os.path.join(HERE, f"{name}.tsx"), "w").write(text)
        subprocess.run(["node", os.path.join(KIT, "packages/cli/node/cli.mjs"), "build", "--entry", f"test/t2915/{name}.tsx", "--css", "../shell/src/app.css",
                        "--out", os.path.join(OUT, f"{name}.mjs")], cwd=MENUBAR, check=True)

def shoot(name, bundle, rim, ground):
    for f in (SOCK, SOCK + ".renderer"):
        if os.path.exists(f):
            os.remove(f)
    log = open(os.path.join(FILES, f"app-{name}-{ground}.log"), "w")
    # The motion is slowed for this branch by its own switch; the base's components have none.
    app = subprocess.Popen(["node", os.path.join(KIT, "packages/cli/node/cli.mjs"), "start", "--bundle", os.path.join(OUT, f"{bundle}.mjs"), "--size", "384x180"],
                           env=dict(os.environ, KIT_INSPECT=SOCK, RUNE_CPU_FIRST="only", RIM=rim, GROUND=ground, SLOW=str(SLOW if bundle == "new" else 1),
                                    PHOTO=os.path.join(MENUBAR, "src/pillBorderPhoto.png")), stdout=log, stderr=subprocess.STDOUT)
    for _ in range(300):
        if os.path.exists(SOCK) and os.path.exists(SOCK + ".renderer"):
            break
        time.sleep(0.1)
    time.sleep(4)
    clock(mode="virtual")
    drawn, late = {}, 0.0
    slow = SLOW if bundle == "new" else 1
    for move, button, target in MOVES:
        d = os.path.join(OUT, f"{name}-{ground}", move.replace(" ", "-"))
        os.makedirs(d, exist_ok=True)
        kit(op="snapshot", path=f"{d}/warm.png")
        press(button)
        start = time.time()
        drawn[move] = []
        if slow == 1:
            # The base's timers are not slowed: all of them have run before the clock moves. Its places
            # are then its spring's alone, as this branch's are.
            time.sleep(0.3)
        for k in range(FRAMES):
            if k:
                # A step of the app's clock and of ours together, a little after each timer's time.
                wait = start + (k + 0.4) * STEP - time.time()
                if slow > 1 and wait > 0:
                    time.sleep(wait)
                elif slow > 1:
                    late = max(late, -wait)
                clock(advance=slow / 60)
                time.sleep(0.02)
            kit(op="snapshot", path=f"{d}/{k:02d}.png")
            drawn[move].append({i: (kit(op="drawn", id=i) or {}).get("bounds") for i in (target, f"{target}-edge")})
        for _ in range(20):
            clock(advance=2.0)
            time.sleep(0.6 if slow > 1 else 0.05)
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
drawn = {(n, g): shoot(n, b, r, g) for g in ("gray", "photo") for n, b, r in RUNS}
say = []
for g in ("gray", "photo"):
    for n in ("A", "B"):
        for move, _, target in MOVES:
            worst, at, whole = 0, None, 0
            for k in range(FRAMES):
                a, z = frame(n, g, move, k), frame("none", g, move, k)
                bar = (0, 0, a.width, 56)
                over = brightest(ImageChops.subtract(a.crop(bar), z.crop(bar)))
                whole = max(whole, brightest(ImageChops.subtract(a, z)))
                if over > worst:
                    worst, at = over, k
            say.append(f"bar {n} {g} {move}: brighter than without the edge by {worst} of 255 (frame {at}); the edge anywhere {whole}")
for g in ("gray", "photo"):
    for n in ("A", "B", "none"):
        for move, _, target in MOVES:
            pairs = [(x[target], y[target]) for x, y in zip(drawn[(n, g)][move], drawn[("base", g)][move])]
            most = max((abs(p - q) for x, y in pairs if x and y for p, q in zip(x, y)), default=0)
            gone = sum((x is None) != (y is None) for x, y in pairs)
            moved = sum(x is not None for x, _ in pairs)
            edge = max((abs(p - q) for v in drawn[(n, g)][move] if v[target] and v[f"{target}-edge"] for p, q in zip(v[target], v[f"{target}-edge"])), default=0)
            say.append(f"places {n} {g} {move}: from the base by {most:.3f} pt at most over {moved} frames, {gone} drawn in one only; the edge from its shape by {edge:.3f} pt")
    for move, _, _ in MOVES:
        differ = max(brightest(ImageChops.difference(frame("none", g, move, k), frame("base", g, move, k))) for k in range(FRAMES))
        say.append(f"pictures none against base {g} {move}: largest difference {differ} of 255")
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
