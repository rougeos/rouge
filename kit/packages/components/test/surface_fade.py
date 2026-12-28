"""A trial (T2491): what the compositor's blur does while the plate in front of it fades, scales and
blurs, on both of the compositor's renderers. A line a picture: the time, how much of the stripes is
left (of 255) beside the plate's start side, just inside it, and in its middle, and what the program
last told of its place. What a fade should show inside is between the two ends at every time."""
import json, os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import CLI, Inspect, NODE  # noqa: E402
from compositor import ask, start, stop, wait_for  # noqa: E402
from pixels import png_rows  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "surfaceFade.mjs")
OUT = os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results")
LEFT, TOP, WIDE, HIGH = 120, 50, 240, 96


def left_of(rows, x):
    """The stripes' strength over one period from x, in the plate's middle rows."""
    row = rows[TOP + HIGH // 2]
    v = [row[i * 4] for i in range(x, x + 16)]
    return max(v) - min(v)


def run(renderer, work):
    state = os.path.join(work, f"state-{renderer}")

    def say(word):
        with open(state + ".new", "w") as f:
            f.write(word)
        os.rename(state + ".new", state)

    say("none")
    insp = os.path.join(work, f"{renderer}.sock")
    comp, log, log_path, ctl = start(1, work, f"fade-{renderer}", f"{NODE} {CLI} start --bundle {BUNDLE}",
                                     {"KIT_SHELL": "1", "KIT_INSPECT": insp, "MATERIAL_STATE": state}, renderer=renderer)
    app, seen = Inspect(insp), 0

    def told():
        try:
            return ((app.call("window").get("material") or {}).get("panel") or {}).get("rects")
        except Exception:
            return None

    def picture():
        return ask(ctl, {"cmd": "picture"})["png"]

    try:
        wait_for(lambda: os.path.exists(ctl))
        wait_for(lambda: left_of(png_rows(picture()), LEFT + 100) > 200, 40)
        time.sleep(1)
        for word, long in (("held", 1.5), ("none", 0.7), ("whole", 3.6), ("none", 3.6)):
            say(word)
            t0, taken = time.monotonic(), []
            while time.monotonic() - t0 < long:
                taken.append((time.monotonic() - t0, picture(), told()))
                time.sleep(0.04 if word != "held" else 0.2)
            print(f"-- {renderer}: {word}, {len(taken)} pictures", flush=True)
            before = None
            for k, (t, png, rects) in enumerate(taken):
                rows = png_rows(png, TOP + HIGH)
                line = (left_of(rows, LEFT - 20), left_of(rows, LEFT + 2), left_of(rows, LEFT + 112), rects)
                seen += 1
                if line != before:
                    print(f"{t:.2f} s: beside {line[0]}, inside the side {line[1]}, middle {line[2]}, told {rects}")
                before = line
                if k % 10 == 0:
                    with open(os.path.join(OUT, f"{renderer}-{word}-{k:03d}-{t:.1f}.png"), "wb") as f:
                        f.write(png)
    finally:
        print("log:", [l[-200:] for l in open(log_path, errors="replace").read().splitlines() if "rror" in l][-5:])
        stop(comp, log, log_path, f"surface-fade-{renderer}.log")
    return seen


def main():
    work = tempfile.mkdtemp(prefix="kit-sf-", dir="/tmp")
    seen = {r: run(r, work) for r in ("pixman", "gles")}
    ok = all(n > 40 for n in seen.values())
    print(f"{'PASS' if ok else 'FAIL'} surface-fade: pictures {json.dumps(seen)}, {0 if ok else 1} failed")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
