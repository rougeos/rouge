"""What one part of the desktop's program does to another's animation (T808,
docs/proposals/several-surfaces.md, section 6), under the headless session's compositor (sway). The
parts share one thread, so a part that takes long to draw holds up the rest.

The bar's mark turns without end (test/app/surfaceGap.tsx). Meanwhile the launcher opens and closes,
a word is typed in it, which changes its rows at each key, and the lock screen comes up and goes:
the heaviest there are. The number is the longest time between two frames of the bar. Each is read
twice: with the parts in one program, and in two, the bar in its own, which is what the program
replaces. Every line has both, and the longest frame of the other part in the one program: its
update (the view, layout, text) and its encoding (on the software path, the painting).

Linux, in the headless session:

    python3 apps/prototypes/test/surface_gap.py [ROUNDS]     # after building test/app/surfaceGap.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App, loadavg  # noqa: E402
from behaviour import check, failures, not_judged, typed  # noqa: E402
from several_surfaces import shown  # noqa: E402
from shell import log_tail, output_size  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "surfaceGap.mjs")
WORD = "calendar"


def gaps(frames):
    """The longest time between two of these frames, and how many of the waits were over 25 ms: a
    frame missed at 60 Hz."""
    between = [b - a for a, b in zip(frames, frames[1:])]
    return {"frames": len(frames), "longest_ms": round(max(between), 1) if between else None, "over_25_ms": sum(b > 25 for b in between)}


def read(work, together, rounds):
    """The bar's gaps while each thing happens, with the parts in one program or in two."""
    state = os.path.join(work, "state.json")
    size = output_size()

    def say(*open_):
        with open(state + ".new", "w") as f:
            json.dump({"open": open_, "size": size}, f)
        os.rename(state + ".new", state)

    say()
    env = {"KIT_SHELL": "1", "KIT_SHELL_TRACE": "1", "GAP_STATE": state}
    parts = ["bar,launcher,lock"] if together else ["bar", "launcher,lock"]
    apps = [App(bundle=BUNDLE, painter="shipped", n=20 + i, cwd=work, env={**env, "GAP_PARTS": p}) for i, p in enumerate(parts)]
    bar, other = apps[0], apps[-1]
    here = ("bar",) if together else ()
    try:
        for a in apps:
            a.wait_sockets(30)
        if not shown(bar, "bar", timeout=30)[0]:
            raise RuntimeError("the bar is not shown")

        def during(f):
            bar.inspect.call("lists", record=True)
            f()
            frames = {}
            for fr in bar.inspect.call("lists", record=False)["frames"]:
                frames.setdefault((fr.get("window") or "").split(".")[-1], []).append(fr)
            seen = gaps([fr["at"] for fr in frames.pop("bar", [])])
            for name, drew in frames.items():
                worst = max(drew, key=lambda fr: (fr["update"] or 0) + (fr["encode"] or 0))
                seen[name] = {"frames": len(drew), "longest": {k: round(worst[k] or 0, 1) for k in ("update", "view", "encode")}, "built": worst["built"]}
            return seen

        def opened(name):
            for _ in range(rounds):
                say(name)
                if not shown(other, *here, name)[0]:
                    raise RuntimeError(f"{name} is not shown")
                time.sleep(0.4)
                say()
                shown(other, *here)
                time.sleep(0.2)

        def typing():
            for _ in range(rounds):
                typed(WORD)

        out = {"at rest": during(lambda: time.sleep(2)), "the launcher opens": during(lambda: opened("launcher"))}
        say("launcher")
        shown(other, *here, "launcher")
        time.sleep(0.4)
        out["a key in the launcher"] = during(typing)
        out["the lock screen comes up"] = during(lambda: opened("lock"))
        return out
    finally:
        for a in apps:
            a.stop()
            if failures:
                log_tail(a)


def main():
    rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 3
    work = tempfile.mkdtemp(prefix="kit-gap-", dir="/tmp")
    try:
        one, two = read(work, True, rounds), read(work, False, rounds)
        for what in one:
            seen = {"one_program": one[what], "two_programs": two[what], "load": loadavg()}
            a, b = one[what]["longest_ms"], two[what]["longest_ms"]
            if a is None or b is None or two["at rest"]["longest_ms"] > 60:
                not_judged(f"surface-gap.{what.replace(' ', '-')}", "the bar at rest missed frames here", seen)
            else:
                check(f"surface-gap.{what.replace(' ', '-')}", True, seen)
    except Exception as e:
        check("surface-gap", False, {"error": repr(e)[:800]})
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
