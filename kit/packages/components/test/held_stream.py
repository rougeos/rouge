#!/usr/bin/env python3
"""Keys and clicks while the app is sent a stream of events that are not input (T444;
test/app/heldStream.tsx). Run in the session of packages/components/test/behaviour.sh, part
`held-stream`.

The input hold waits for the app's answer to the input before (busy.rs, `input_made`), never
for the events the renderer sends because something scrolled, loaded or was laid out. An app
can be sent those without pause: Messages' thread list sent about 190 ranges a second (T471),
and while the hold waited for every event to be answered, its keys waited for a lull, up to
2.9 s. Here the app scrolls its own view every 16 ms and works 8 ms on each scroll event, so
it is busy with the stream most of the time; keys (the session's virtual keyboard, 120 ms apart)
and clicks (400 ms apart) are made through it, and each must reach the app's handler within
`BOUND_MS` of being sent, against the clock both share.

- `held-stream.keys`, `held-stream.clicks`: through the stream, every key and every click
  reached the app, each within `BOUND_MS`.
- `held-stream.alone`: the same with the stream off, and the stream's rate: the numbers.
  UNJUDGED, and the two above too, when the stream ran slower than `MIN_RATE` events a second
  (nothing was tested).

What an input waits for through the stream is the app's own queue, not the hold: one event of
the stream (8 ms of work) before its own, and a click two, as its press is answered before its
release goes. On the remote machine that is 0 to 23 ms for a key and 15 to 47 ms for a click
with the stream's work at 10 ms and a commit at each event (T444's log); with j's hold, keys
came 2 to 8 s late and clicks too or never. A line that would fail on a runner the speed gauge
finds slow (tests/conformance/speed.py, docs/ci.md "Unjudged by speed") is UNJUDGED with the
gauge's figures, not FAIL; the bound is never scaled.

Not with the hold trace (`KIT_HOLD_TRACE`): it pings the app after every event, which changes
the timing this part is about.
"""
import json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "conformance"))
from kitapp import SESSION, App, centre, find  # noqa: E402
from speed import runner_speed, too_slow  # noqa: E402

BOUND_MS = 50
MIN_RATE = 30
# a s d f g h j k l ; (evdev codes), 120 ms apart.
KEY_CODES = [30, 31, 32, 33, 34, 35, 36, 37, 38, 39]
KEY_GAP_S = 0.12
CLICKS = 10
CLICK_GAP_S = 0.4


def send(text):
    with open(os.path.join(SESSION, "vinput"), "w") as f:
        f.write(text)


def stamps(a, name):
    label = (find(a.tree(), f"stream-{name}") or {}).get("label") or ""
    body = label[len(f"stream-{name}="):]
    return [int(v) for v in body.split(",") if v]


def scrolls(a):
    label = (find(a.tree(), "stream-scrolls") or {}).get("label") or "stream-scrolls=0"
    return int(label[len("stream-scrolls="):])


def delays(sent, got):
    """How long after it was sent each input reached the app, in ms; None for one that never did."""
    out = [round(g - s, 1) for s, g in zip(sent, got)]
    return out + [None] * (len(sent) - len(got))


def phase(a, tap):
    k0, t0, s0, at0 = len(stamps(a, "keys")), len(stamps(a, "taps")), scrolls(a), time.time()
    sent_keys = []
    for code in KEY_CODES:
        sent_keys.append(time.time() * 1000)
        send(f"key {code} down\nkey {code} up\n")
        time.sleep(KEY_GAP_S)
    sent_taps = []
    for _ in range(CLICKS):
        sent_taps.append(time.time() * 1000)
        send(f"move {int(tap[0])} {int(tap[1])}\nclick\n")
        time.sleep(CLICK_GAP_S)
    a.inspect.idle(5)
    time.sleep(0.3)
    rate = (scrolls(a) - s0) / (time.time() - at0)
    return {
        "keys_ms": delays(sent_keys, stamps(a, "keys")[k0:]),
        "clicks_ms": delays(sent_taps, stamps(a, "taps")[t0:]),
        "stream_per_s": round(rate, 1),
    }


def within(ds):
    return all(d is not None and d <= BOUND_MS for d in ds)


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "heldStream.mjs"), size="600x420")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        field = centre(a, "stream-field")
        tap = centre(a, "stream-tap")

        def focus_field():
            # A real click: the stream's toggle, pressed by the inspect interface, may take the
            # focus.
            send(f"move {int(field[0])} {int(field[1])}\nclick\n")
            a.inspect.idle(5)
            time.sleep(0.3)

        focus_field()
        alone = phase(a, tap)
        a.action("stream-toggle")
        time.sleep(0.5)
        focus_field()
        streamed = phase(a, tap)
        a.action("stream-toggle")
        seen = {"bound_ms": BOUND_MS, "alone": alone, "stream": streamed}
        if streamed["stream_per_s"] < MIN_RATE:
            for name in ("keys", "clicks", "alone"):
                print(f"UNJUDGED held-stream.{name}: the stream ran at {streamed['stream_per_s']} a second, under {MIN_RATE}: {json.dumps(seen)}", flush=True)
            return 0
        failed = 0
        for name, ok, what in (("keys", within(streamed["keys_ms"]), streamed["keys_ms"]),
                               ("clicks", within(streamed["clicks_ms"]), streamed["clicks_ms"])):
            line = {"bound_ms": BOUND_MS, "ms": what, "stream_per_s": streamed["stream_per_s"]}
            slow = None if ok else too_slow(runner_speed())
            if slow:
                line["speed"] = runner_speed()
                print(f"UNJUDGED held-stream.{name}: {slow}: {json.dumps(line)}", flush=True)
                continue
            failed += not ok
            print(f"{'PASS' if ok else 'FAIL'} held-stream.{name}: {json.dumps(line)}", flush=True)
        print(f"PASS held-stream.alone: the numbers: {json.dumps(alone)}", flush=True)
        return failed
    finally:
        a.stop()


if __name__ == "__main__":
    sys.exit(1 if main() else 0)
