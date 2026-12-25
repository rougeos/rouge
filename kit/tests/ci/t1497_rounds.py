#!/usr/bin/env python3
"""Trial only (T1497): the first check of edit-menu.mac, many starts of its app.

    t1497_rounds.py ROUNDS quiet|busy VARIANT...
      repaired        as the check does it
      unrepaired     with the pointer program as on main
"""
import os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
TESTS = os.path.join(HERE, "..", "..", "packages", "components", "test")
sys.path.insert(0, TESTS)
import mac_input  # noqa: E402
from mac_input import App, Stopped, Window  # noqa: E402
import edit_menu as em  # noqa: E402


def one(pointer, variant):
    app = App(bundle=em.BUNDLE, size=em.SIZE, painter="shipped", env={"KIT_SYSTEM_MENUS": "0", "KIT_TRACE_WINDOW": "1"
})
    seen, got, p = [], None, None
    try:
        app.wait_first_frame(30)
        app.wait_sockets()
        app.inspect.idle(5)
        window = Window(app, pointer)
        window.run("activate", app.p.pid)
        seen.append((time.time() * 1000, f"front {window.run('front').stdout.strip()} ours {app.p.pid}"))
        p = em.Person(app, em.MacHand(window))
        got, more = em.no_field(p)
        seen += more
        lines = em.timeline(p, seen + getattr(window, "printed", []))
    except (em.Stuck, Stopped, RuntimeError) as e:
        got = f"{type(e).__name__}: {e} {getattr(e, 'seen', '')}"
        lines = em.timeline(p, seen) if p else [str(s) for s in seen]
    finally:
        app.stop()
    return got, lines


def main():
    rounds, load, variants = int(sys.argv[1]), sys.argv[2], sys.argv[3:]
    failed = 0
    with tempfile.TemporaryDirectory(prefix="mi-") as work:
        pointers = {}
        for name, src in (("repaired", mac_input.POINTER_SRC), ("unrepaired", os.path.join(HERE, "macpointer.unrepaired.swift"))):
            pointers[name] = os.path.join(work, f"macpointer-{name}")
            subprocess.run(["swiftc", "-O", "-o", pointers[name], src], check=True)
        busy = []
        if load == "busy":
            busy = [subprocess.Popen(["yes"], stdout=subprocess.DEVNULL) for _ in range(os.cpu_count())]
        try:
            for variant in variants:
                bad, shown = 0, 0
                for n in range(rounds):
                    got, lines = one(pointers[variant], variant)
                    ok = got == ["", ["bar-edit"]]
                    bad += not ok
                    if (not ok and bad <= 4) or (ok and shown < 2):
                        shown += ok
                        print(f"round {n} {variant} {load} {'ok' if ok else 'BAD'} got {got}\n  " + "\n  ".join(lines), flush=True)
                name = f"edit-menu.rounds.{variant}.{load}"
                print(f"{'FAIL' if bad else 'PASS'} {name}: {bad} of {rounds} failed", flush=True)
                failed += bool(bad)
        finally:
            for b in busy:
                b.kill()
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
