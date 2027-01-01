#!/usr/bin/env python3
"""TEMPORARY (T3023): one press on a question that came by itself, as a person's pointer makes it."""
import os, sys, time, json

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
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
    service = q.serve()
    for draw_ms in (0, 300, 1200):
        for target in ("link-confirm", "link-refuse", "link-close"):
            scenario(service, f"bare/{target}/draw{draw_ms}", target, draw_ms=draw_ms)
        scenario(service, f"window/link-confirm/draw{draw_ms}", "link-confirm", window=(L.EDITOR, (1200, 800)), draw_ms=draw_ms)
finally:
    print("LOG-BEGIN", flush=True)
    for line in q.d.text().splitlines():
        if "MARK" in line or "TRACE" in line or "press on a question" in line or "[links]" in line:
            print(line[:300], flush=True)
    print("LOG-END", flush=True)
    q.stop("repro")
