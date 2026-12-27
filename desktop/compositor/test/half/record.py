"""Trial, not to land (T1803): what is behind a blur moving a pixel a frame, recorded both ways
(set_material `half` off and on) at scale 2, as animated PNGs of the blurred window's inside, and
one with the two side by side (full size at the left). record.py TARGET OUT. On a software
painter: what a card samples is not in it."""

import importlib.util
import os
import struct
import sys
import tempfile
import zlib

spec = importlib.util.spec_from_file_location("hc", os.path.join(os.path.dirname(__file__), "..", "headless-check.py"))
hc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(hc)

FRAMES, SCALE, GAP = 24, 2, 16


def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


def animated(path, frames):
    """`frames`: lists of RGBA rows, all of one size; a tenth of a second each, for ever."""
    w, h = len(frames[0][0]) // 4, len(frames[0])
    out, seq = [b"\x89PNG\r\n\x1a\n", chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)), chunk(b"acTL", struct.pack(">II", len(frames), 0))], 0
    for n, rows in enumerate(frames):
        out.append(chunk(b"fcTL", struct.pack(">IIIIIHHBB", seq, w, h, 0, 0, 1, 10, 0, 0)))
        seq += 1
        data = zlib.compress(b"".join(b"\0" + row for row in rows))
        if n == 0:
            out.append(chunk(b"IDAT", data))
        else:
            out.append(chunk(b"fdAT", struct.pack(">I", seq) + data))
            seq += 1
    out.append(chunk(b"IEND", b""))
    with open(path, "wb") as f:
        f.write(b"".join(out))


def main(target, out):
    target = os.path.abspath(target)
    hc.SIZE = (1600, 1200)
    with tempfile.TemporaryDirectory(prefix="rouge-record-") as rt:
        comp, ctl, cenv, log = hc.start("gles", target, rt, "record", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                        ("--no-shell-folders", "--scale", str(SCALE)))
        probes = []
        try:
            def told(cmd, **words):
                r = hc.ask(ctl, {"cmd": cmd, **words}, timeout=120)
                assert r["ok"], (cmd, words, r)
                return r

            def opened(line, rect=None):
                pr = hc.Probe(target, cenv)
                probes.append(pr)
                before = {w["id"] for w in told("windows")["windows"]}
                pr(line)
                w = hc.wait_for(lambda: next((w for w in told("windows")["windows"] if w["id"] not in before and w["mapped"]), None), 5)
                assert w, line
                if rect:
                    pr(f"material win rects {rect} 0")
                    pr("material win commit")
                return pr, [(w["x"] + 8) * SCALE, (w["y"] + 8) * SCALE, (w["width"] - 16) * SCALE, (w["height"] - 16) * SCALE]

            behind, _ = opened("toplevel 700 500 202020")
            opened("toplevel 380 300 30ffffff", "0 0 380 300")
            _, box = opened("toplevel 420 320 03000000", "0 0 420 320")
            assert hc.wait_for(lambda: told("material")["stats"]["materials"] == 2, 5)
            for kind in ("lines", "text"):
                ways = {}
                for way in (False, True):
                    seen = ways[way] = []
                    for shift in range(FRAMES):
                        behind(f"paint {kind} {shift}")
                        told("set_material", on=True, reblur=True, half=way)
                        told("bench", frames=2)
                        seen.append([bytes(r) for r in hc.png_rgba(told("picture", rect=box)["png"])[2]])
                    # None before the first turn with it on, and some after.
                    assert (told("material")["stats"]["halved"] > 0) == (way or kind != "lines")
                    animated(os.path.join(out, f"moving-{kind}-{'half' if way else 'full'}.png"), seen)
                gap = b"\xff\0\0\xff" * GAP
                animated(os.path.join(out, f"moving-{kind}-side-by-side.png"),
                         [[a + gap + b for a, b in zip(x, y)] for x, y in zip(ways[False], ways[True])])
                moved = sum(a != b for a, b in zip(ways[False][0], ways[False][1]))
                apart = max(abs(p - q) for x, y in zip(ways[False], ways[True]) for a, b in zip(x, y) for p, q in zip(a, b))
                print(f"recorded {kind}: {FRAMES} frames a way, {box[2]}x{box[3]}; rows that move from the first frame to the next {moved}; "
                      f"the two ways {apart} of 255 apart at most")
                assert moved and apart, "nothing moves, or the switch made no difference"
        finally:
            for pr in probes:
                pr.close()
            hc.stop(comp, log)


main(*sys.argv[1:])
