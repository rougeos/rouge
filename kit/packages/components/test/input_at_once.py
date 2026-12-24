#!/usr/bin/env python3
"""A key and a click made while something moves reach the app at once (T908;
test/app/inputAtOnce.tsx). Run in the session of packages/components/test/behaviour.sh, part
`input-at-once`.

The renderer can give a key or a press to the app when it arrives, or with the window's next
frame. With the next frame, an input made while a ring turns waits half a refresh on average, and
the frame that takes it leaves without the app's answer (docs/threads.md, "Input at once").

The same app is started as we ship it, and with the renderer told to wait for the frame
(`RUNE_KEYBOARD_DISPATCH` and `RUNE_POINTER_DISPATCH`, `batched`). In each, `COUNT` keys and
`COUNT` clicks are made with the session's virtual devices, at moments spread evenly over the
refresh. What is judged is the difference of the two medians, from an input made to the app's
handler: what a slow runner adds is in both.

- `input-at-once.keys`, `input-at-once.clicks`: as shipped, an input reaches the app at least
  `SOONER_MS` sooner. FAIL too when an input never came. UNJUDGED when the ring did not keep the
  window drawing (nothing was tested). A slow runner is judged like any other, without the speed
  gauge: on one 1.5 times slower than the reference, keys came 8 ms sooner and clicks 24, and with
  the setting off 0 (run gh-51391313178).

Then, as shipped, the order of what is typed fast (a key each `BURST_GAP_S`, faster than anyone
types) into a text of 300 lines that the app gives back at every change, the ring still turning:

- `input-at-once.long-text`: letters, arrows, Return and Backspace; the text is what they make one
  after the other, and nothing else in it has changed.
- `input-at-once.held-key`: K held down for `HELD_S`, then Z at once: a run of k, more than one,
  then the z, and no k after it.
- `input-at-once.composing`: A, an input method's composition "e", its commit "é", B, in one write:
  "aéb". UNJUDGED if the commit never reached the field. A key made while a composition shows is
  `held-typing.ime-composition`'s.
- `input-at-once.key-then-click`: three keys, a click in the other field, three keys, in one write:
  each three in its own field.
"""
import json, os, re, statistics, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, centre, find, send_input  # noqa: E402

COUNT = 34
REFRESH_S = 1 / 60
# From one input to the next: six refreshes, and a part of one that spreads the moments evenly
# over the refresh whatever the count (the golden ratio's).
GAP_S = (6 + 0.618) * REFRESH_S
# Half a refresh is 8.3 ms; half of that is far from both answers.
SOONER_MS = 4
# Frames a second under which the ring did not keep the window drawing.
MIN_FRAMES = 40
# Keys by what they type, or their name (evdev codes).
CODES = {"a": 30, "b": 48, "c": 46, "d": 32, "e": 18, "f": 33, "k": 37, "z": 44, " ": 57,
         "Return": 28, "Backspace": 14, "Left": 105, "Right": 106}
BURST_GAP_S = 0.012
HELD_S = 1.2
# One turn of the burst, eight times over: 14 keys, 112 in all with their releases under the
# hold's limit of inputs kept (256).
BURST = ["a", "b", "c", "Left", "d", "Right", " ", "e", "Backspace", "f", "Return", "Left", "z", "Right"] * 8


def noted(a, kind):
    """When each input of a kind reached the app, as the app wrote it."""
    out = []
    with open(a.err_path, errors="replace") as f:
        for line in f:
            if line.startswith('{"atOnce"'):
                n = json.loads(line)
                if n["atOnce"] == kind:
                    out.append(n["at"])
    return out


def stroke(key):
    return f"key {CODES[key]} down\nkey {CODES[key]} up\n"


def made(keys):
    """The text these keys make, one after the other."""
    text, at = "", 0
    for k in keys:
        if k == "Left":
            at -= 1
        elif k == "Right":
            at += 1
        elif k == "Backspace":
            text, at = text[:at - 1] + text[at:], at - 1
        else:
            text, at = text[:at] + ("\n" if k == "Return" else k) + text[at:], at + 1
    return text


def settled(a, id):
    """A field's text once it has stopped changing (the ring never lets the window rest)."""
    text, since, end = None, time.time(), time.time() + 20
    while time.time() < end and time.time() - since < 0.6:
        time.sleep(0.05)
        now = (find(a.tree(), id) or {}).get("value")
        if now != text:
            text, since = now, time.time()
    return text


def added(before, after, want):
    """What was typed into a text at one place; None when more than that has changed. `want` is a
    pattern: where the typed text begins as what follows it does, it can be read at several places,
    and the reading that matches is the one given."""
    head, size = len(os.path.commonprefix([before, after])), len(after) - len(before)
    read = [after[at:at + size] for at in range(head, max(-1, head - max(size, 0) - 1), -1) if size >= 0 and after[at + size:] == before[at:]]
    return next((r for r in read if re.fullmatch(want, r)), read[0] if read else None)


def typing(a, field, long):
    """The lines about order, and how many failed."""
    failed = 0

    def say(name, verdict, **seen):
        print(f"{verdict} input-at-once.{name}: {json.dumps(seen, ensure_ascii=False)}", flush=True)
        return verdict == "FAIL"

    # The input method before the field takes focus, so that the compositor activates it there.
    send_input("ime-start\n")
    time.sleep(0.3)
    send_input(f"move {long[0]} {long[1]}\nclick\n")
    time.sleep(0.5)

    before, start = settled(a, "once-long"), time.time()
    for i, key in enumerate(BURST):
        time.sleep(max(0, start + i * BURST_GAP_S - time.time()))
        send_input(stroke(key))
    after = settled(a, "once-long")
    want = made(BURST)
    got = added(before, after, re.escape(want))
    failed += say("long-text", "PASS" if got == want else "FAIL", keys=len(BURST), characters=len(before), **({} if got == want else {"text": got, "want": want}))

    send_input(f"key {CODES['k']} down\n")
    time.sleep(HELD_S)
    send_input(f"key {CODES['k']} up\n" + stroke("z"))
    held = settled(a, "once-long")
    got = added(after, held, r"k{2,}z")
    failed += say("held-key", "PASS" if re.fullmatch(r"k{2,}z", got or "") else "FAIL", text=got)

    send_input(stroke("a") + "preedit e\nime é\n" + stroke("b"))
    composed = settled(a, "once-long")
    got = added(held, composed, "aéb|ab")
    failed += say("composing", "PASS" if got == "aéb" else "UNJUDGED" if got == "ab" else "FAIL", text=got, want="aéb")

    other = settled(a, "once-field")
    send_input("".join(map(stroke, "abc")) + f"move {field[0]} {field[1]}\nclick\n" + "".join(map(stroke, "def")))
    got = [added(composed, settled(a, "once-long"), "abc"), added(other, settled(a, "once-field"), "def")]
    failed += say("key-then-click", "PASS" if got == ["abc", "def"] else "FAIL", texts=got)
    send_input("ime-stop\n")
    return failed


def series(a, kind, text):
    """How long each of COUNT inputs took to reach the app, in ms; None when one never came."""
    before, sent, start = len(noted(a, kind)), [], time.time()
    for i in range(COUNT):
        time.sleep(max(0, start + i * GAP_S - time.time()))
        sent.append(time.time() * 1000)
        send_input(text)
    time.sleep(0.5)
    got = noted(a, kind)[before:]
    return [round(g - s, 1) for s, g in zip(sent, got)] if len(got) == COUNT else None


def measure(n, env, is_typed):
    a = App(bundle=os.path.join(HERE, "app", "dist", "inputAtOnce.mjs"), size="600x420", n=n, env=env)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(0.5)
        # vinput reads whole numbers only.
        (fx, fy), (tx, ty), long = ([int(v) for v in centre(a, id)] for id in ("once-field", "once-tap", "once-long"))
        # A long area's bounds are its whole text's, taller than the window: its first line instead.
        long[1] -= int(find(a.tree(), "once-long")["bounds"][3] / 2) - 14
        send_input(f"move {fx} {fy}\nclick\n")
        time.sleep(0.5)
        f0, t0 = a.frame(), time.time()
        keys = series(a, "key", stroke("a"))
        send_input(f"move {tx} {ty}\n")
        time.sleep(0.3)
        clicks = series(a, "click", "click\n")
        frames = round((a.frame() - f0) / (time.time() - t0), 1)
        return {"keys": keys, "clicks": clicks, "frames_per_s": frames, "failed": typing(a, (fx, fy), long) if is_typed else 0}
    finally:
        a.stop()


def main():
    shipped = measure(0, {"RUNE_KEYBOARD_DISPATCH": None, "RUNE_POINTER_DISPATCH": None}, True)
    waiting = measure(1, {"RUNE_KEYBOARD_DISPATCH": "batched", "RUNE_POINTER_DISPATCH": "batched"}, False)
    frames = min(shipped["frames_per_s"], waiting["frames_per_s"])
    failed = shipped["failed"]
    for kind in ("keys", "clicks"):
        now, then = shipped[kind], waiting[kind]
        line = {"count": COUNT, "sooner_bound_ms": SOONER_MS, "frames_per_s": frames}
        if now is None or then is None:
            failed += 1
            print(f"FAIL input-at-once.{kind}: an input never reached the app: {json.dumps({**line, 'shipped': now, 'with_the_frame': then})}", flush=True)
            continue
        a, b = statistics.median(now), statistics.median(then)
        line.update(shipped_ms=round(a, 1), with_the_frame_ms=round(b, 1), sooner_ms=round(b - a, 1))
        if frames < MIN_FRAMES:
            print(f"UNJUDGED input-at-once.{kind}: the window drew {frames} frames a second, under {MIN_FRAMES}: {json.dumps(line)}", flush=True)
            continue
        ok = b - a >= SOONER_MS
        failed += not ok
        print(f"{'PASS' if ok else 'FAIL'} input-at-once.{kind}: {json.dumps(line)}", flush=True)
    return failed


if __name__ == "__main__":
    sys.exit(1 if main() else 0)
