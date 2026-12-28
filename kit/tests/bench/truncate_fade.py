#!/usr/bin/env python3
"""What a truncation costs while a list of cut titles scrolls. `--cut fade` (T315): the
components' test app packages/components/test/app/truncateFade.tsx (built by behaviour.sh or by
hand) has the same list of 400 cut titles with `truncate-fade` (tf-list-fade) and with
`truncate`'s ellipsis (tf-list-plain). `--cut middle` (T861): test/app/truncateMiddleTables.tsx has
three tables of cut names: 10,000 rows cut in the middle, 10,000 cut at the end, and 200 cut in the
middle, which cost the same when only the rows in view pay.
Each is glided from its top to 3,000 pt and back, ROUNDS times, through the
inspect interface; per side it reports the frames drawn and the process's CPU time per frame
drawn, by thread (from /proc, 10 ms ticks, so the rounds are many), on the painter given (the CPU
painter by default; `--painter shipped`, the one the app would pick, where a GPU is). Interleaved
rounds, so load drifts hit both sides. Linux, in the headless session, at the session's scale (run it at 1 and at 2).

    python3 tests/bench/truncate_fade.py [--cut fade|middle] [--rounds 12] [--painter cpu|shipped]"""
import argparse, json, os, sys, time

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App  # noqa: E402

# By cut: the test app, and each side's list and name in the result.
CUTS = {
    "fade": ("truncateFade", {"tf-list-fade": "fade", "tf-list-plain": "ellipsis"}),
    "middle": ("truncateMiddleTables", {"tm-middle-list": "middle_10000", "tm-end-list": "end_10000", "tm-few-list": "middle_200"}),
}


def tree_pids(root):
    """`root` and its descendants."""
    kids = {}
    for p in os.listdir("/proc"):
        if p.isdigit():
            try:
                kids.setdefault(int(open(f"/proc/{p}/stat").read().rsplit(")", 1)[1].split()[1]), []).append(int(p))
            except (OSError, ValueError, IndexError):
                pass
    out, todo = [], [root]
    while todo:
        q = todo.pop()
        out.append(q)
        todo.extend(kids.get(q, []))
    return out


def thread_cpu(pid):
    """CPU ms of every thread of `pid` and its descendants, by thread name."""
    hz = os.sysconf("SC_CLK_TCK")
    out = {}
    for tid in [(p, t) for p in tree_pids(pid) for t in (os.listdir(f"/proc/{p}/task") if os.path.isdir(f"/proc/{p}/task") else [])]:
        try:
            t = open(f"/proc/{tid[0]}/task/{tid[1]}/stat").read()
        except OSError:
            continue
        name = t[t.index("(") + 1:t.rindex(")")]
        f = t.rsplit(")", 1)[1].split()
        out[name] = out.get(name, 0) + (int(f[11]) + int(f[12])) * 1000 / hz
    return out


def compare(bundle, names, rounds, painter, env=None):
    """The frames and the processor's time a frame of each list of `names` (its id, and its name in the
    result), glided from its top to 3,000 pt and back `rounds` times, one list after the other."""
    a = App(bundle=bundle, size="900x760", painter=painter, env=env)
    sides = list(names)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        tot = {k: {"frames": 0, "cpu": {}} for k in sides}
        for r in range(rounds):
            for lid in sides[r % len(sides):] + sides[:r % len(sides)]:
                f0, c0 = a.frame(), thread_cpu(a.p.pid)
                for y in (3000, 0):
                    a.inspect.call("scroll", id=lid, y=y, glide=400)
                    time.sleep(0.6)
                a.inspect.idle(5)
                f1, c1 = a.frame(), thread_cpu(a.p.pid)
                t = tot[lid]
                t["frames"] += f1 - f0
                for k, v in c1.items():
                    t["cpu"][k] = t["cpu"].get(k, 0) + v - c0.get(k, 0)
                time.sleep(1.0)  # the scroll bar's hold and fade, outside the count
        out = {}
        for lid, t in tot.items():
            n = t["frames"]
            if n < 20 * rounds:
                raise RuntimeError(f"{lid} did not glide: {n} frames in {rounds} rounds")
            busy = sorted(t["cpu"].items(), key=lambda kv: -kv[1])
            out[names[lid]] = {
                "frames": t["frames"],
                "cpu_ms_per_frame": round(sum(t["cpu"].values()) / n, 2),
                "by_thread": {k: round(v / n, 2) for k, v in busy[:4] if v > 0},
            }
        return {"rounds": rounds, "painter": painter, "load": os.getloadavg()[0], **out}
    finally:
        a.stop()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cut", choices=CUTS, default="fade")
    ap.add_argument("--rounds", type=int, default=12)
    ap.add_argument("--painter", default="cpu")
    args = ap.parse_args()
    app, names = CUTS[args.cut]
    bundle = os.path.join(KIT, "packages", "components", "test", "app", "dist", f"{app}.mjs")
    print(json.dumps(compare(bundle, names, args.rounds, args.painter), indent=1))


if __name__ == "__main__":
    main()
