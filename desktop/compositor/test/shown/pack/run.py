#!/usr/bin/env python3
"""T2131, a trial: what a second picture beside the screen's own costs on a real machine's card
(README.md). Headless compositors of the pack's own; no screen, session or setting is touched.

    python3 -I run.py [--seconds 3] [--size 3840x2160] [--windows card|shm]

One line a case. Everything goes to out/ beside the pack: shown.txt (also printed), shown.json and
pictures of the made-up windows.
"""
import argparse
import importlib.util
import json
import os
import platform
import signal
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("speed", os.path.join(HERE, "..", "..", "pack", "run.py"))
speed = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(speed)
hc = speed.hc
PACK = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(HERE))))
OUT = os.path.join(PACK, "out")
LINES = []

# Windows that draw every picture, windows that never change, a blur.
LOADS = [("little", 1, 2, 0), ("much", 6, 0, 1)]
# Name, what is asked for. The first round (10c5a1168) read every kind. This one asks two things: whether a pass now and then takes
# longer because a window is shown, or because the memory of the turn before is given back; and what the way through memory costs
# when a thread of its own copies.
TURNS = [
    ("none", None),
    ("window, by the rules", dict(what="window", rules=True)),
    ("copy, memory, copied on the loop", dict(what="copy", memory="here")),
    ("none, after that", None),
    ("window, by the rules, once more", dict(what="window", rules=True)),
    ("copy, memory, by a thread", dict(what="copy", memory="elsewhere")),
    ("copy, memory, by a thread, half", dict(what="copy", memory="elsewhere", half=True)),
    ("copy, memory, thread, the rules", dict(what="copy", memory="elsewhere", rules=True)),
    ("window, memory, thread, the rules", dict(what="window", memory="elsewhere", rules=True)),
    ("none, after", None),
]


def say(line=""):
    print(line, flush=True)
    LINES.append(line)


ENDS = (signal.SIGALRM, signal.SIGTERM, signal.SIGHUP, signal.SIGINT)


class Over(BaseException):
    """Ten minutes, or somebody ends it: nothing of ours stays."""


def over(number, frame):
    for n in ENDS:  # once: what is started is being ended
        signal.signal(n, signal.SIG_IGN)
    raise Over("ended after ten minutes" if number == signal.SIGALRM else "ended from outside")


def layout(told):
    """What kind of buffers, and nothing that says whose card it is."""
    words = told.split()
    if len(words) < 2 or not words[1].startswith("0x"):
        return told
    return f"on the card, {'in lines' if int(words[1].strip(','), 16) == 0 else 'in a layout of its own'}, {words[2]} plane(s)"


def of(values, part):
    v = sorted(values)
    return v[min(len(v) - 1, int(len(v) * part))] if v else float("nan")


def pair(values):
    """The middle one, and the slowest in a hundred."""
    return f"{of(values, 0.5):5.2f} /{of(values, 0.99):6.2f}"


def turn(d, front, name, req, seconds):
    if req is not None:
        req = dict(req)
        if req["what"] == "window":
            req["what"] = {"window": front}
        speed.asked(d.ctl, cmd="show", hold_ms=16, **req)
    time.sleep(0.5)
    speed.asked(d.ctl, cmd="shown")  # from here on
    time.sleep(seconds)
    got = speed.asked(d.ctl, cmd="shown")["shown"]
    if got["picture"]:
        got["picture"]["buffers"] = layout(got["picture"]["buffers"])
    png = None
    for _ in range(40 if req is not None else 0):
        r = hc.ask(d.ctl, {"cmd": "shown_picture"}, timeout=60)
        if r.get("ok"):
            png = r["png"]
            break
        time.sleep(0.005)
    speed.asked(d.ctl, cmd="show_end")
    time.sleep(0.2)
    return got, png


def tell(load, name, rounds, seconds):
    passes = [p for got in rounds for p in got["passes"]]
    late = sum(p[2] is not None and p[2] > 0 for p in passes)
    skipped = sum(round((b[0] - a[0]) * 0.12) - 1 for got in rounds for a, b in zip(got["passes"], got["passes"][1:]))
    slowest = max((p[1] for p in passes), default=float("nan"))
    screen = f"screen {pair([p[1] for p in passes])}, slowest {slowest:5.2f}, missed {late} and nothing new {skipped} of {len(passes)}"
    pictures = [got["picture"] for got in rounds if got["picture"]]
    if not pictures:
        say(f"{load:6} {name:34} {screen}")
        return
    each = [p for got in pictures for p in got["pictures"]]
    copies = [c for got in pictures for c in got["copies"]]
    mapped = [c for got in pictures for c in got["mapped"]]
    failed = {got["failed"] for got in pictures if got["failed"]}
    size = "x".join(map(str, pictures[-1]["size"]))
    text = (f"card {pair([p[2] for p in each])}, till done {pair([p[3] for p in each])}, thread {pair([p[1] for p in each])}, "
            f"{len(each) / seconds / len(rounds):.0f}/s at {size}, left out {sum(got['no_time'] for got in pictures)} no time {sum(got['no_buffer'] for got in pictures)} no buffer, "
            f"begun without room {sum(got['no_room'] for got in pictures)}")
    if copies:
        # (Where the compositor's own thread copies, both figures are the same: mapping and copying together.)
        text += f", copying {pair(copies)}; the compositor's own thread for it {pair(mapped)}"
    if failed:
        text += f", FAILED: {'; '.join(sorted(failed))}"
    say(f"{load:6} {name:34} {screen} | {text}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--seconds", type=float, default=3.0)
    ap.add_argument("--size", default="3840x2160")
    ap.add_argument("--windows", choices=("card", "shm"), default="card")
    a = ap.parse_args()
    size = tuple(map(int, a.size.split("x")))
    os.makedirs(OUT, exist_ok=True)
    start = time.monotonic()
    with open(os.path.join(PACK, "commit")) as f:
        say(f"commit {f.read().strip()}, {platform.machine()}, {a.size} at 120 Hz, windows by {a.windows}")
    say("ms, the middle one / the slowest in a hundred. screen: from a pass's start to the card's word that it is done;")
    say("missed: that word came after the refresh it was for; nothing new: refreshes with no pass of their own. card: the picture's own time on the card; till done: with")
    say("the screen's frame before it; thread: what the compositor's thread was busy with it.")
    for number in ENDS:
        signal.signal(number, over)
    signal.alarm(590)
    everything, failed = [], 0
    for n, (load, drawing, still, blur) in enumerate(LOADS):
        rounds = {}
        for again in range(2):
            try:
                d = speed.Desktop((load, drawing, still, blur, size), a.windows)
            except (RuntimeError, OSError, AssertionError) as e:
                say(f"{load}: NOT MEASURED: {e}")
                failed += 1
                break
            try:
                front = speed.asked(d.ctl, cmd="windows")["windows"][-1]["id"]
                for name, req in TURNS:
                    try:
                        got, png = turn(d, front, name, req, a.seconds)
                    except RuntimeError as e:
                        if not again:
                            say(f"{load:6} {name:34} NOT MEASURED: {e}")
                            failed += 1
                        continue
                    rounds.setdefault(name, []).append(got)
                    if png and not again and n:
                        with open(os.path.join(OUT, f"{name.replace(', ', '-').replace(' ', '-')}.png"), "wb") as f:
                            f.write(png)
            except (RuntimeError, OSError, KeyError) as e:
                say(f"{load}: BROKEN OFF: {type(e).__name__}: {e}")
                failed += 1
            finally:
                d.close()
            if not n and not again:
                if any(s in speed.Desktop.renderer for s in ("llvmpipe", "softpipe")):
                    say("THIS IS NO CARD: the software painter. The times say nothing of a machine.")
        layouts = sorted({got["picture"]["buffers"] for r in rounds.values() for got in r if got["picture"]})
        say(f"{load}: buffers: {'; '.join(layouts)}")
        for name, _ in TURNS:
            if name in rounds:
                tell(load, name, rounds[name], a.seconds)
        everything.append({"load": load, "rounds": rounds})
        if failed and getattr(speed.Desktop, "last_said", None):
            for line in speed.Desktop.last_said:
                if "GL " not in line:  # those name the card
                    say(f"      {line[:300]}")
    say(f"THE END after {time.monotonic() - start:.0f} s, {failed} not measured")
    with open(os.path.join(OUT, "shown.txt"), "w") as f:
        f.write("\n".join(LINES) + "\n")
    with open(os.path.join(OUT, "shown.json"), "w") as f:
        json.dump(everything, f)
    return 1 if failed else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Over as e:
        sys.exit(f"NOT TO ITS END: {e}")
