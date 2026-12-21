"""The desktop's painter against our compositor (T258 stage 2, docs/painter.md): the compositor
(desktop/compositor, headless, with its test input) starts test/app/painter.tsx as a shell
process; pieces are shown with its control socket's `test_piece` and read back from its picture,
at scale 1 and 2:

- the painter names its set, and the compositor switches to it;
- a bar's middle is the painter's: blue with a red top edge 1 point deep (one row of pixels at
  scale 1, two at scale 2), navy in the dark;
- each button is its own color, a pressed one grey; a title has ink on white;
- a cursor is drawn (its hotspot within it);
- a shadow answered with a corner the protocol forbids is refused on our side (`badNumbers`), a
  piece whose `paint` throws is answered failed, and the painter goes on: no protocol error, one
  start of the painter all along;
- a set named while serving: the compositor switches to it; five at once: the fifth in ten seconds
  refused on our side, with no protocol error.

The compositor's binary: KIT_COMPOSITOR, or target/compositor/rouge-compositor (the kit workflow's
`compositor (arm64)` job builds it on runs that touch the painter, and the behaviour job puts it
there). Without one, the part prints an UNJUDGED line (listed in the run's summary, never a
pass), except on main, where the workflow always builds it and a missing one is a FAIL.

Linux:

    python3 packages/components/test/painter.py     # after building test/app/painter.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shutil, signal, socket, struct, subprocess, sys, tempfile, time, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
from behaviour import check, failures  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "painter.mjs")
COMPOSITOR = os.environ.get("KIT_COMPOSITOR") or os.path.join(KIT, "target", "compositor", "rouge-compositor")
SIZE = (480, 240)  # points; the compositor's --size is in pixels
BLUE, RED, NAVY = (0x20, 0x60, 0xC0), (0xE0, 0x30, 0x30), (0x10, 0x20, 0x40)
CLOSE, MINIMIZE, GREY, BLACK = (0xE0, 0x30, 0x30), (0xE0, 0xA0, 0x20), (0x80, 0x80, 0x80), (0, 0, 0)

# kind, state, width, height (points), text, x, y, dark
BAR = (1, 0, 120, 24, "", 20, 20, False)
BAR_DARK = (1, 0, 120, 24, "", 20, 60, True)
BUTTONS = [(3, 0, 20, 20, "", 160, 20, False), (3, 4, 20, 20, "", 190, 20, False), (3, 2 * 4 + 2, 20, 20, "", 220, 20, False)]
TITLE = (6, 0, 160, 24, "Documents", 260, 20, False)
CURSOR = (7, 0, 24, 24, "default", 20, 120, False)
SHADOW = (4, 10 * 2, 100, 100, "", 60, 120, False)
MASK = (5, 8, 16, 16, "", 180, 120, False)


def ask(path, req, timeout=10):
    """One request to the control socket; a picture's PNG comes back as the answer's "png"."""
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        s.settimeout(timeout)
        s.connect(path)
        s.sendall((json.dumps(req) + "\n").encode())
        buf = b""
        while not buf.endswith(b"\n"):
            chunk = s.recv(1)
            if not chunk:
                break
            buf += chunk
        answer = json.loads(buf)
        if answer.get("ok") and "bytes" in answer:
            data = b""
            while len(data) < answer["bytes"]:
                chunk = s.recv(answer["bytes"] - len(data))
                if not chunk:
                    break
                data += chunk
            answer["png"] = data
        return answer


def png_rows(data):
    """The compositor's own PNGs: 8-bit RGBA, not interlaced; rows of bytes."""
    pos, idat, w, h = 8, b"", 0, 0
    while pos < len(data):
        n, kind = struct.unpack(">I4s", data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + n]
        if kind == b"IHDR":
            w, h = struct.unpack(">II", body[:8])
        elif kind == b"IDAT":
            idat += body
        pos += 12 + n
    raw = zlib.decompress(idat)
    stride, rows, prev = w * 4, [], bytearray(w * 4)
    for y in range(h):
        f, line = raw[y * (stride + 1)], bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for i in range(stride):
            a = line[i - 4] if i >= 4 else 0
            b = prev[i]
            c = prev[i - 4] if i >= 4 else 0
            if f == 1:
                line[i] = (line[i] + a) & 255
            elif f == 2:
                line[i] = (line[i] + b) & 255
            elif f == 3:
                line[i] = (line[i] + (a + b) // 2) & 255
            elif f == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                line[i] = (line[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append(bytes(line))
        prev = line
    return rows


def pixel(rows, x, y):
    return tuple(rows[y][x * 4:x * 4 + 3])


def near(a, b, tol=3):
    return all(abs(p - q) <= tol for p, q in zip(a, b))


def wait_for(pred, timeout=10.0, step=0.1):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        v = pred()
        if v:
            return v
        time.sleep(step)
    return None


def show(ctl, piece):
    kind, state, w, h, text, x, y, dark = piece
    return ask(ctl, {"cmd": "test_piece", "kind": kind, "state": state, "width": w, "height": h, "text": text, "x": x, "y": y, "dark": dark})


def run(scale, work):
    name = f"kit-painter-{scale}"
    rt = os.path.join(work, name)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.setdefault("KIT_ADDON", os.path.join(KIT, "target", "addon", "kit_node_host.node"))
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    node = shutil.which("node") or "node"
    comp = subprocess.Popen(
        [COMPOSITOR, "--headless", "--size", f"{SIZE[0] * scale}x{SIZE[1] * scale}", "--scale", str(scale), "--renderer", "pixman",
         "--socket", name, "--control", "--no-shell-folders", "--shell", f"{node} {BUNDLE}"],
        cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, name + ".control")

    def text():
        return open(log_path, errors="replace").read()

    def lines(*words):
        return [l for l in text().splitlines() if all(w in l for w in words)]

    def picture():
        return png_rows(ask(ctl, {"cmd": "picture"})["png"])

    def at(rows, x, y):
        return pixel(rows, int(x * scale), int(y * scale))

    tag = f"painter.scale-{scale}"
    try:
        wait_for(lambda: os.path.exists(ctl))
        named = wait_for(lambda: lines("switched to set `kit-check`"), 20)
        check(f"{tag}.names-its-set", bool(named), (named or lines("shell process") or text().splitlines()[-8:])[:8])
        if not named:
            return

        for p in [BAR, BAR_DARK, *BUTTONS, TITLE, CURSOR]:
            r = show(ctl, p)
            if not r.get("ok"):
                check(f"{tag}.shown", False, {"piece": p, "answer": r})
        bx, by, bw = BAR[5], BAR[6], BAR[2]

        def bar_drawn():
            rows = picture()
            return rows if near(at(rows, bx + bw / 2, by + 12), BLUE) else None
        rows = wait_for(bar_drawn, 10) or picture()
        mid = int((bx + bw / 2) * scale)
        top = int(by * scale)
        column = [pixel(rows, mid, top + i) for i in range(scale + 2)]
        check(f"{tag}.bar", all(near(c, RED) for c in column[:scale]) and near(column[scale], BLUE),
              {"top rows from the bar's edge": column, "middle": at(rows, bx + bw / 2, by + 12)})
        check(f"{tag}.bar-dark", near(at(rows, BAR_DARK[5] + 60, BAR_DARK[6] + 12), NAVY), {"middle": at(rows, BAR_DARK[5] + 60, BAR_DARK[6] + 12)})
        got = [at(rows, p[5] + 10, p[6] + 10) for p in BUTTONS]
        check(f"{tag}.buttons", near(got[0], CLOSE) and near(got[1], MINIMIZE) and near(got[2], GREY), {"close, minimize, zoom pressed": got})
        tx, ty, tw, th = TITLE[5], TITLE[6], TITLE[2], TITLE[3]
        region = [at(rows, tx + i * 0.5, ty + j) for i in range(int(tw * 2)) for j in range(4, th - 4)]
        inked = sum(1 for c in region if max(c) < 96)
        white = sum(1 for c in region if min(c) > 240)
        check(f"{tag}.title", inked > 20 and white > len(region) // 2, {"inked": inked, "white": white, "of": len(region)})
        check(f"{tag}.cursor", near(at(rows, CURSOR[5] + 12, CURSOR[6] + 12), BLACK), {"middle": at(rows, CURSOR[5] + 12, CURSOR[6] + 12)})

        # The painter's resident size once it has painted (stage 4's memory decision).
        pid = next((int(l.split("(pid ")[1].split(")")[0]) for l in lines("shell process", "started (pid")), None)
        try:
            status = open(f"/proc/{pid}/status").read()
            rss = int(next(l.split()[1] for l in status.splitlines() if l.startswith("VmRSS:")))
        except (OSError, StopIteration, TypeError, ValueError):
            rss = None
        print(f"REPORT {tag}.painter-rss-kb: {json.dumps(rss)}")

        # Refused on our side, answered failed: the painter stays.
        show(ctl, SHADOW)
        show(ctl, MASK)
        refused = wait_for(lambda: lines("could not paint", "badNumbers"), 10)
        thrown = wait_for(lambda: lines("could not paint", "no corner masks on purpose"), 10)
        check(f"{tag}.refusals", bool(refused) and bool(thrown) and bool(lines("painter-check: not painted: badNumbers")),
              {"badNumbers": (refused or [""])[0][-200:], "thrown": (thrown or [""])[0][-200:]})

        # A set named while serving; then five at once. A coming set waits for every piece shown,
        # and one its painter cannot paint abandons it: the two refused pieces go first.
        ask(ctl, {"cmd": "test_piece_clear"})
        for p in [BAR, *BUTTONS, TITLE]:
            show(ctl, p)
        show(ctl, (6, 0, 160, 24, "switch", 260, 60, False))
        switched = wait_for(lambda: lines("switched to set `kit-check-2`"), 15)
        check(f"{tag}.switches-set", bool(switched), (switched or lines("painter:"))[-4:])
        show(ctl, (6, 0, 160, 24, "flood", 260, 100, False))
        flood = wait_for(lambda: lines("painter-check: refused: at most 4 sets"), 10)
        time.sleep(0.5)
        errors = lines("protocol error") + lines("too_many_hellos")
        starts = lines("shell process", "started (pid")
        check(f"{tag}.flood", bool(flood) and not errors, {"refused": (flood or [""])[0][-160:], "protocol errors": errors[:3]})
        check(f"{tag}.one-painter", len(starts) == 1 and comp.poll() is None, {"starts": len(starts), "ended": lines("shell process", "ended")[:3]})
    finally:
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        saved = os.path.join(KIT, "tests", "results", "painter")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, os.path.join(saved, f"compositor-{scale}.log"))


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        # On main the workflow always builds it and leaves `required` beside it: missing is a
        # failure there. Elsewhere UNJUDGED, which the run's summary lists and never counts as a
        # pass.
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("painter.compositor", False, f"no compositor at {where}, and this run must have one (main)")
            return len(failures)
        print(f"UNJUDGED painter: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the workflow's compositor job builds it on main and on runs that touch the painter, or with `ci painter`)")
        return 0
    work = tempfile.mkdtemp(prefix="kit-painter-")
    try:
        for scale in (1, 2):
            run(scale, work)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
