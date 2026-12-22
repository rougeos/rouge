#!/usr/bin/env python3
"""T440's reproduction (not a check of the suite): two presses back to back on the corners
prototype, the first enabling the control the second lands on. Run in a headless session after
apps/prototypes/test/behaviour.sh --build-only.

- pointer: real pointer clicks (vinput), radius 10 then a top bar segment, the gap between the two
  clicks varied; counts the second clicks lost (radius 10 chosen, the segment not).
- turnaround: how long after a pointer click on radius 10 the bar is enabled in the tree.
- inspect: the same two presses by the inspect interface's act, as the check does; counts the
  refusals ("target declined action").
"""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import SESSION, App, InspectError, centre, pointer  # noqa: E402
from behaviour import focused, node  # noqa: E402

N = int(os.environ.get("T440_N", "30"))
GAPS = [float(g) for g in os.environ.get("T440_GAPS", "0,0.01,0.02,0.03,0.05,0.08,0.12,0.2").split(",")]
FITS = ("centre", "float", "capsule", "clear")


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "corners.mjs"), size="1200x820")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        states = lambda id: node(a, id).get("states") or []

        def act(id):
            for _ in range(50):
                try:
                    return a.action(id)
                except InspectError:
                    time.sleep(0.05)
            raise RuntimeError(f"could not press {id}")

        def square():
            act("corners-radius-square")
            for _ in range(100):
                if "disabled" in states("corners-bar-clear") and "checked" in states("corners-radius-square"):
                    break
                time.sleep(0.02)
            a.inspect.idle(5)

        def fit_now():
            return next((f for f in FITS + ("black",) if "checked" in states(f"corners-bar-{f}")), None)

        # Pointer clicks, on an idle machine and then with every core busy: the first click's
        # lines written to vinput, `gap` seconds, the second's (0: in the same write). The control
        # ("enabled"): the same with the bar already enabled (radius 16 first), so that a loss
        # there would not be the bar's disabled state.
        r10 = centre(a, "corners-radius-r10")
        at = {f: centre(a, f"corners-bar-{f}") for f in FITS}

        def send(text):
            with open(os.path.join(SESSION, "vinput"), "w") as f:
                f.write(text)

        load = []
        runs = [(g, l, False) for l in (False, True) for g in GAPS] + [(0.0, False, True), (0.0, True, True)]
        for gap, loaded, enabled in runs if os.environ.get("T440_POINTER", "1") == "1" else []:
            if loaded and not load:
                load = [subprocess.Popen([sys.executable, "-c", "while True: pass"]) for _ in range(os.cpu_count() or 4)]
            lost = first_lost = 0
            for i in range(N):
                square()
                if enabled:
                    act("corners-radius-r16")
                    a.inspect.idle(5)
                    time.sleep(0.1)
                cur = fit_now()
                want = next(f for f in FITS[i % len(FITS):] + FITS if f != cur)
                one = f"move {int(r10[0])} {int(r10[1])}\nclick\n"
                two = f"move {int(at[want][0])} {int(at[want][1])}\nclick\n"
                if gap:
                    send(one)
                    time.sleep(gap)
                    send(two)
                else:
                    send(one + two)
                a.inspect.idle(5)
                time.sleep(0.15)
                if "checked" not in states("corners-radius-r10"):
                    first_lost += 1
                elif "checked" not in states(f"corners-bar-{want}"):
                    lost += 1
            print("REPRO pointer " + json.dumps({"gap_s": gap, "loaded": loaded, "bar_enabled_before": enabled, "tries": N, "second_lost": lost, "first_lost": first_lost}), flush=True)
        for p in load:
            p.kill()

        # How long the app takes to answer the first click.
        ms = []
        for _ in range(10 if os.environ.get("T440_POINTER", "1") == "1" else 0):
            square()
            pointer("move", int(r10[0]), int(r10[1]))
            t0 = time.time()
            pointer("click")
            while "disabled" in states("corners-bar-clear") and time.time() - t0 < 5:
                pass
            ms.append(round((time.time() - t0) * 1000 - 30, 1))
        print("REPRO turnaround " + json.dumps({"ms_after_click_until_enabled_in_tree": sorted(ms)}), flush=True)

        # The keyboard: Space on the focused radius 10 segment, then Tab, `ms` apart. Tab should go
        # to the top bar's group, which the Space has just enabled; on the Case group, the Tab was
        # judged against the tree from before the app's answer.
        if os.environ.get("T440_KEYS", "1") == "1":
            for ms in (0, 20, 40, 80, 150):
                wrong = other = 0
                where = set()
                for i in range(N):
                    square()
                    for _ in range(50):
                        try:
                            a.action("corners-radius-r10", "focus")
                            break
                        except InspectError:
                            time.sleep(0.05)
                    a.inspect.idle(5)
                    time.sleep(0.1)
                    subprocess.run(["wtype", "-k", "space"] + (["-s", str(ms)] if ms else []) + ["-k", "Tab"], check=True, timeout=10)
                    a.inspect.idle(5)
                    time.sleep(0.15)
                    f = focused(a)
                    where.update(x for x in f if x)
                    if not any(str(x).startswith("corners-bar") for x in f):
                        if any(str(x).startswith("corners-case") for x in f):
                            wrong += 1
                        else:
                            other += 1
                print("REPRO keys " + json.dumps({"ms_between": ms, "tries": N, "tab_skipped_the_bar": wrong, "elsewhere": other, "focused_seen": sorted(where)[:8]}), flush=True)

        # The inspect interface, as the check does it.
        declined = 0
        errors = []
        for i in range(N * 2):
            square()
            want = FITS[i % len(FITS)]
            a.action("corners-radius-r10")
            try:
                a.action(f"corners-bar-{want}")
            except InspectError as e:
                declined += 1
                errors.append(str(e))
        print("REPRO inspect " + json.dumps({"tries": N * 2, "declined": declined, "errors": sorted(set(errors))}), flush=True)
    finally:
        a.stop()


if __name__ == "__main__":
    main()
