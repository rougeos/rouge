#!/usr/bin/env python3
"""Temporary (T3006): what the engine gives for a page's own cursor picture. Removed once measured."""
import base64, os, re, struct, sys, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
source = open(os.path.join(HERE, "web_cursors.py")).read()
source = source[:source.index("def main():")]
space = {"__file__": os.path.join(HERE, "web_cursors.py"), "__name__": "measure"}
exec(compile(source, "web_cursors.py", "exec"), space)


def png(side):
    chunk = lambda kind, body: struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))
    rows = (b"\0" + b"\xff\0\0\x80" * side) * side
    data = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", side, side, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b"")
    return "data:image/png;base64," + base64.b64encode(data).decode()


CASES = [(f"s{n}", f"cursor:url({png(n)}) 5 7, pointer") for n in (16, 32, 33, 64, 128, 129, 200, 256)]
CASES += [(f"d{n}", f"cursor:image-set(url({png(n)}) 2x) 5 7, pointer") for n in (32, 128, 256, 258)]
space["BOXES"][:] = [("pointer", "", "cursor:pointer", "pointer", False)] + [(name, "", style, "default", False) for name, style in CASES]
space["TURNING"] = ()


def cases(run):
    for name, *_ in space["BOXES"][1:]:
        run.to(run.box("blank"), "default")
        print(f"MEASURE case {run.scale}x {name}", flush=True)
        run.watch(run.box(name), 1.0)
        said = [line.strip() for line in open("/tmp/t3006-measure.log") if "MEASURE custom" in line] if os.path.exists("/tmp/t3006-measure.log") else []
        print(f"MEASURE case {run.scale}x {name}: {len(said)} so far; last: {said[-1] if said else None}", flush=True)


space["cases"] = cases
space["crossings"] = lambda run: None
space["still"] = lambda run: None
server = space["http"].server.ThreadingHTTPServer(("127.0.0.1", 0), space["Server"])
space["threading"].Thread(target=server.serve_forever, daemon=True).start()
with space["tempfile"].TemporaryDirectory(prefix="kit-web-cursor-") as work:
    for scale in space["SIZES"]:
        space["at_scale"](scale, f"http://127.0.0.1:{server.server_port}", work)
