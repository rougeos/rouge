#!/usr/bin/env python3
"""How motion counts its time when the drawing stands still (T442): a measurement, not a check. Plays
test/app/stall.tsx with a stall made on purpose at one place (KIT_TEST_STALL, in the behaviour
checks' build; rows.rs) and prints every frame drawn around it: when the frame's time was read, when
it was on its way to the screen, and how much time the motion of each watched element has counted.

    python3 stall.py CASE BUTTON AFTER,PLACE,MS [RUNS [short]]"""
import json, math, os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App  # noqa: E402

DAMPING, OMEGA = 0.85, 2 * math.pi / 0.35


def way(t):
    """How far the roll's spring (0.35 s, bounce 0.15) is on its way t seconds after its start."""
    d = OMEGA * math.sqrt(1 - DAMPING ** 2)
    return 1 - math.exp(-DAMPING * OMEGA * t) * (math.cos(d * t) + DAMPING * OMEGA / d * math.sin(d * t))


def counted(x):
    """The time, in ms, at which that spring is x of its way (up to its first arrival)."""
    lo, hi = 0.0, 0.2
    if x >= way(hi):
        return None
    for _ in range(40):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if way(mid) < x else (lo, mid)
    return lo * 1000


IS_SHORT = "short" in sys.argv[5:]


def main():
    case, button, stall = sys.argv[1:4]
    runs = int(sys.argv[4]) if len(sys.argv) > 4 else 2
    env = {"KIT_WATCH_DRAWN": "st-long,st-0,st-1,st-2,st-3,st-4,st-5,st-6,st-7,st-8,st-9,sn,sn-0-*"}
    if stall != "none":
        env["KIT_TEST_STALL"] = stall
    a = App(bundle=os.path.join(HERE, "app", "dist", "stall.mjs"), size="640x420", env=env)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(1.2)
        for run in range(runs):
            a.inspect.act("st-start", "press")
            time.sleep(0.4)
            a.inspect.call("lists", record=True)
            a.inspect.act(button, "press")
            time.sleep(1.1)
            got = a.inspect.call("lists", record=False)
            show(f"{case} [{button}, stall {stall}] run {run + 1}", got)
            a.inspect.act("st-start", "press")
            time.sleep(1.2)
            a.inspect.idle(5)
    finally:
        a.stop()


def summary(drawn, first):
    """For the number's last place: the frames in which it has under 0.2 ink in all, and how each
    of its digits went."""
    ends, blank, runs, seen = {}, [], [], {}
    for i, d in enumerate(drawn[first:]):
        digits = {k: n for k, n in d["nodes"].items() if k.startswith("sn-0-")}
        if not digits:
            return
        for k in list(seen):
            if k not in digits:
                last = seen.pop(k)
                ends[k] = f"{k} gone at frame {i}, last drawn {'leaving' if last['exiting'] else 'ENTERING'} with ink {last['opacity']:.2f}"
        seen.update(digits)
        if sum(n["opacity"] for n in digits.values()) < 0.2:
            blank.append(d["at"])
        elif blank:
            runs.append((len(blank), d["at"] - blank[0]))
            blank = []
    longest = max(runs, default=(0, 0.0))
    print(f"   BLANK {longest[0]} frames, {longest[1]:.0f} ms; " + "; ".join(ends.values()), flush=True)


def show(title, got):
    frames, drawn, stalls = got["frames"], got["drawn"], got.get("stalls") or []
    print(f"== {title}: {len(frames)} frames, {len(drawn)} read, stalls "
          + ", ".join(f"{s['to'] - s['from']:.0f} ms {s['place']}" for s in stalls), flush=True)
    if len(frames) != len(drawn):
        print("   (frames and readings do not pair up)")
        return
    moving = [i for i, d in enumerate(drawn) if any(n.get("exiting") for n in d["nodes"].values())]
    if not moving:
        print("   nothing left")
        return
    first = max(moving[0] - 1, 0)
    begun = [f["started"] if f.get("started") is not None else f["at"] for f in frames]
    t0 = begun[moving[0]]
    summary(drawn, moving[0])
    if IS_SHORT:
        return
    centre = next((i for i, f in enumerate(frames) if stalls and drawn[i]["at"] >= stalls[0]["to"]), moving[0])
    last, long0 = {}, None
    for i in range(first, len(frames)):
        f, d = frames[i], drawn[i]
        row = d["nodes"].get("sn", {}).get("rect")
        cells = []
        for k, n in sorted(d["nodes"].items()):
            if k == "sn" or (k == "st-long" and n["opacity"] > 0.999):
                continue
            o = n["opacity"]
            if k == "st-long":
                ms, kind = o * 3000, "running"
            elif k.startswith("st-"):
                ms, kind = ((1 - o) * 1000, "leaving") if n["exiting"] else (o * 1000, "entering")
                if kind == "entering" and o > 0.999:
                    continue
            else:
                off = abs(n["rect"][1] - row[1]) / (n["rect"][3] or 1)
                if not n["exiting"] and off < 0.004:
                    continue
                ms, kind = counted(off if n["exiting"] else 1 - off), "leaving" if n["exiting"] else "entering"
            step = "" if ms is None or last.get(k, (None, None))[1] != kind or last[k][0] is None else f" (+{ms - last[k][0]:.0f})"
            last[k] = (ms, kind)
            cells.append(f"{k} {kind} ink {o:.2f} " + ("past 200 ms" if ms is None else f"{ms:.0f} ms{step}"))
        for k in list(last):
            if k not in d["nodes"]:
                cells.append(f"{k} gone")
                del last[k]
        if i > first + 3 and abs(i - centre) > 6 and i - moving[0] > 6:
            continue
        gap = begun[i] - begun[i - 1] if i else 0
        mark = " <- stood still" if any(s["to"] <= d["at"] and (i == 0 or s["to"] > drawn[i - 1]["at"]) for s in stalls) else ""
        print(f"   {i - moving[0]:3d}  begun {begun[i] - t0:6.1f} (+{gap:5.1f})  drawn {d['at'] - t0:6.1f}  | " + "; ".join(cells) + mark, flush=True)


main()
