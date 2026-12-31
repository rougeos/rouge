"""GPUI, which maps no file that tells it: told by two of its own paths in the program (T2908; src/gpui.rs).
The first window waits for none of it, a stroke under way keeps its class, and the next is divided by 3."""
import os
import time

SECONDS = (12, 12)  # pixman and gles on a hosted runner

SLOW = 1.5  # seconds a program not read before takes longer to read


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-gpui")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(ok, f"{renderer}: gpui: {what}")
    program = hc.gpui_program(target, rt, "as GPUI's")
    half = hc.gpui_program(target, rt, "with one path", hc.GPUI_PATHS[:1])
    clock = [5_000_000_000]
    probes = []

    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-gpui", {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_GPUI_MS": str(int(SLOW * 1000))})

    def app(of):
        p = hc.Probe(of, cenv)
        probes.append(p)
        p("scrolled")  # (connected)
        t = time.monotonic()
        p("toplevel 300 300 3355aa")
        return p, float(p("first-configure")), t

    toolkit = lambda: hc.window(ctl).get("toolkit")

    def point():
        w = hc.window(ctl)
        hc.ask(ctl, {"cmd": "test_motion", "x": w["x"] + 150, "y": w["y"] + 100})

    def move(dy, n):
        for _ in range(n):
            clock[0] += 8_000
            hc.ask(ctl, {"cmd": "test_scroll", "source": "finger", "dy": dy, "time_us": clock[0]})

    def lift():
        clock[0] += 400_000  # (at rest before they lift: no glide)
        hc.ask(ctl, {"cmd": "test_scroll", "source": "finger", "dy": 0, "time_us": clock[0]})

    def got(p):
        r = p("scrolled").split()
        p("scrolled-reset")
        return float(r[2]), int(r[4])

    def closed(p):
        p.close()
        hc.wait_for(lambda: not hc.ask(ctl, {"cmd": "windows"})["windows"], 3)

    try:
        hc.ask(ctl, {"cmd": "set_scrolling", "gain": 1, "v_half": 0, "top": 1})
        p, plain, _ = app(target)
        closed(p)
        p, waited, opened = app(program)
        say(waited < plain + 100 and toolkit() == "unknown",
            f"its first window waits {waited:.0f} ms ({plain:.0f} for another program) and nothing for the read of {SLOW} s: it is {toolkit()} yet")
        point()
        got(p)
        move(6, 5)
        known = hc.wait_for(lambda: toolkit() == "gpui", SLOW + 5)
        say(known and time.monotonic() - opened >= SLOW, f"then it is known: {toolkit()}")
        move(6, 5)
        lift()
        first = got(p)
        say(abs(first[0] - 60) < 0.1 and first[1] == 1, f"a stroke under way as it is learnt goes as it began: 60 points of a finger are sent as {first}")
        move(6, 10)
        lift()
        second = got(p)
        say(abs(second[0] - 20) < 0.1 and second[1] == 1, f"the next is divided by 3: {second}")
        hc.ask(ctl, {"cmd": "test_scroll", "source": "wheel", "dy": 15, "v120_y": 120})
        wheel = got(p)
        say(abs(wheel[0] - 15) < 0.02, f"a wheel's click as before: {wheel}")
        closed(p)
        p, _, opened = app(program)
        known = hc.wait_for(lambda: toolkit() == "gpui", SLOW + 5)
        took = time.monotonic() - opened
        say(known and took < SLOW, f"the same program again is not read again: {toolkit()} after {took * 1000:.0f} ms")
        closed(p)
        p, _, _ = app(half)
        time.sleep(SLOW + 1)
        point()
        got(p)
        move(6, 10)
        lift()
        r = got(p)
        say(toolkit() == "unknown" and abs(r[0] - 60) < 0.1, f"one of the two paths is not enough: {toolkit()}, {r}")
    finally:
        for p in probes:
            p.close()
        hc.stop(comp, log)
