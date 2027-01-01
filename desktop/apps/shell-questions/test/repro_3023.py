#!/usr/bin/env python3
"""TEMPORARY (T3023): one press on a question that came by itself, as a person's pointer makes it."""
import os, sys, time, json

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import signal
os.environ["ROUGE_COMPOSITOR_TEST_PING_MS"] = "600"
import link_question as L
from painter import ask

q = L.Links()


def move(x, y):
    ask(q.d.ctl, {"cmd": "test_motion", "x": x, "y": y})


def press(x, y, held=0.1):
    ask(q.d.ctl, {"cmd": "test_button", "x": x, "y": y, "state": "press"})
    time.sleep(held)
    ask(q.d.ctl, {"cmd": "test_button", "x": x, "y": y, "state": "release"})


def centre(node):
    x, y, w, h = node["bounds"]
    return round(x + w / 2), round(y + h / 2)


def mark(words):
    print(f"MARK {words}", flush=True)
    q.d.log.write(f"MARK {words}\n")
    q.d.log.flush()


def another_question_first():
    """The card for a window that does not answer is pressed once: "Force Quit", which the compositor is asked about."""
    window = q.window("org.example.Notes")
    time.sleep(1.5)
    w = next(w for w in ask(q.d.ctl, {"cmd": "windows"})["windows"] if w["app_id"] == "org.example.Notes")
    mx, my = w["x"] + w["width"] // 2, w["y"] + w["height"] // 2
    os.kill(window.p.pid, signal.SIGSTOP)
    move(mx, my)
    press(mx, my)
    came = bool(L.wait_for(lambda: q.d.node("stuck-question"), 10, 0.05))
    mark(f"stuck came {came}")
    if came:
        time.sleep(1.5)
        (cx, cy, cw, ch), (x, y, bw, bh) = q.d.node("stuck-question")["bounds"], q.d.node("stuck-question-confirm")["bounds"]
        press(round(mx - cx - cw / 2 + x + bw / 2), round(my - cy - ch / 2 + y + bh / 2))
        time.sleep(1.5)
        print("RESULT another question answered:", q.d.node("stuck-question") is None, flush=True)
    if window.p.poll() is None:
        os.kill(window.p.pid, signal.SIGCONT)
    window.close()
    time.sleep(1)


def scenario(service, name, target, window=None, settle=8, draw_ms=0, rest=2):
    service.calls.clear()
    opened = q.window(window[0]) if window else None
    if window:
        time.sleep(1)
    if draw_ms:
        print(ask(q.d.ctl, {"cmd": "test_draw_time", "ms": draw_ms}), flush=True)
    move(40, 400)
    mark(f"{name}: asks")
    service.anew(L.EDITOR)
    came = bool(q.comes())
    time.sleep(settle)
    node = q.d.node(target)
    if node:
        x, y = centre(node)
        move(x, y)
        time.sleep(rest)
        mark(f"{name}: first press")
        press(x, y)
        time.sleep(3)
        first = list(service.calls)
        there = q.surface() is not None
        second = None
        if not first:
            mark(f"{name}: second press")
            press(x, y)
            time.sleep(3)
            second = list(service.calls)
        print(f"RESULT {name}: came {came} first {first} card-after {there} second {second}", flush=True)
    else:
        print(f"RESULT {name}: came {came}, no {target}", flush=True)
    if draw_ms:
        ask(q.d.ctl, {"cmd": "test_draw_time", "ms": 0})
    node = q.d.node("link-later") or q.d.node("link-done") or q.d.node("link-close")
    if node:
        x, y = centre(node)
        move(x, y)
        time.sleep(1)
        press(x, y)
        time.sleep(1)
    if opened:
        opened.close()
    service.ask()
    time.sleep(2)


try:
    time.sleep(3)
    print("desktop up:", q.up, flush=True)
    service = q.serve()
    another_question_first()
    scenario(service, "after-another-question", "link-confirm")
    for target in ("link-confirm", "link-refuse", "link-close"):
        scenario(service, f"bare/{target}", target)
    scenario(service, "window/link-confirm", "link-confirm", window=(L.EDITOR, (1200, 800)))
    scenario(service, "slow/link-confirm", "link-confirm", draw_ms=300)
finally:
    print("LOG-BEGIN", flush=True)
    for line in q.d.text().splitlines():
        if any(w in line for w in ("MARK", "TRACE", "press on a question", "[links]", "window ")):
            print(line[:300], flush=True)
    print("LOG-END", flush=True)
    q.stop("repro")
