#!/usr/bin/env python3
"""Quick Look from the key press to the screen (T102): the time to the frame with the panel and its
thumbnail, and to the frame with the file's own picture. Run in the session on whose screen it is
measured, by the person whose session it is, with no rights of its own:

    python3 table.py PRESSES PHOTO [PHOTO ...]

It opens the app (packages/components/test/perf/quickLookTimes.tsx) over the PHOTOs and says READY.
Then keys.py, as root, presses the keys; what it prints goes to the file PRESSES, which this reads.
It ends by itself: at most a minute for the first press, and two for the keys.

The times end when the compositor says that the frame was on screen. They start just before the
press is written to the kernel's virtual keyboard: a real keyboard's own delay is not in them."""
import json, os, signal, socket, statistics, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
APP = "com.rougeos.QuickLookTimes"
BAR = 100
FOR_FIRST, FOR_KEYS = 60, 125


def control(request):
    """One answer of the compositor's test socket, or None where it has none."""
    path = os.path.join(os.environ.get("XDG_RUNTIME_DIR", ""), os.environ.get("WAYLAND_DISPLAY", "") + ".control")
    try:
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(3)
            s.connect(path)
            s.sendall(json.dumps({"cmd": request}).encode() + b"\n")
            return json.loads(s.makefile().readline())
    except (OSError, ValueError):
        return None


def presses_in(path):
    """The presses so far, (monotonic time, what, photo), and whether they are all there."""
    try:
        lines = open(path).read().splitlines()
    except OSError:
        return [], False
    rows = [line.split() for line in lines]
    return [(float(r[0]), r[1], int(r[2])) for r in rows if len(r) == 3], ["done"] in rows


def wait(until, seconds):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if until():
            return True
        time.sleep(0.05)
    return False


def has_keyboard():
    """Whether the app's window has the keyboard; None where the compositor has no test socket."""
    windows = (control("windows") or {}).get("windows")
    return None if windows is None else any(w["focused"] and w["app_id"] == APP for w in windows)


class Watch:
    """Looks five times a second whether the app's window still has the keyboard."""

    def __init__(self):
        self.held = time.monotonic()  # the last time it was seen to
        self.is_lost = self.is_over = False
        threading.Thread(target=self.look, daemon=True).start()

    def look(self):
        while not self.is_over:
            asked = time.monotonic()
            if has_keyboard() is False:
                self.is_lost = True
                return
            self.held = asked
            time.sleep(0.2)


def shown_as(ms):
    return f"{ms:7.1f}" if ms is not None else "      -"


def report(presses, seen, photos, offset, lost=None):
    """Prints the table. Its status is 0 if every press led to a thumbnail and a picture. `lost`:
    when the window was last seen with the keyboard, if it then lost it: no later press counts."""
    if lost is not None:
        late = sum(p[0] >= lost for p in presses)
        print(f"FAIL: the app's window lost the keyboard: {late} of {len(presses)} presses came after that and are left out. Stop keys.py if it still runs")
        presses = [p for p in presses if p[0] < lost]
    shows = [p for p in presses if p[1] in ("open", "step")]
    at = {}
    for s in seen:
        if s["seen"] in ("thumbnail", "picture"):
            at[s["seen"], s["n"]] = s
    count = sum(s["seen"] == "key" for s in seen)
    failed = [s for s in seen if s["seen"] == "failed"]
    is_astray = count < len(shows) or (lost is None and count > len(shows))
    if is_astray:
        print(f"FAIL: {len(shows)} presses were to show an item and the app showed {count}: the times below may be of the wrong press")
    rows = []
    for n, (pressed, what, photo) in enumerate(shows, 1):
        ms = {k: at[k, n]["at"] - (pressed + offset) * 1000 if (k, n) in at else None for k in ("thumbnail", "picture")}
        rows.append((n, what, photo, ms["thumbnail"], ms["picture"]))
    print("\npress  what   photo  to the thumbnail  to the picture   (ms)")
    for n, what, photo, thumbnail, picture in rows:
        print(f"{n:5}  {what:5}  {photo + 1:5}  {shown_as(thumbnail):>16}  {shown_as(picture):>14}{'   over' if (picture or 0) > BAR else ''}")
    print("\nThe first press of each photo is apart. Its file and the helper were read once already, for the thumbnail.")
    print(f"photo  what   presses  thumbnail: median  worst   picture: median  worst  over {BAR} ms")
    for photo in range(len(photos)):
        mine = [r for r in rows if r[2] == photo]
        for name, group in (("first", mine[:1]), ("open", [r for r in mine[1:] if r[1] == "open"]), ("step", [r for r in mine if r[1] == "step"])):
            t, p = ([r[i] for r in group if r[i] is not None] for i in (3, 4))
            if t and p:
                print(f"{photo + 1:5}  {name:5}  {len(group):7}  {statistics.median(t):17.1f}  {max(t):5.1f}  {statistics.median(p):15.1f}  {max(p):5.1f}  {sum(v > BAR for v in p):4} of {len(p)}")
    for photo, path in enumerate(photos):
        sizes = {tuple(at["picture", r[0]]["size"]) for r in rows if r[2] == photo and ("picture", r[0]) in at}
        print(f"photo {photo + 1}: {os.path.basename(path)}, {os.path.getsize(path) / 1e6:.1f} MB, decoded to {', '.join('%d x %d' % s for s in sorted(sizes)) or 'nothing'}")
    for f in failed[:5]:
        print(f"FAIL: showing {f.get('n')}: {f['why']}")
    missing = sum(r[3] is None or r[4] is None for r in rows)
    if missing:
        print(f"FAIL: {missing} presses led to no thumbnail or no picture")
    return 1 if missing or failed or is_astray or lost is not None or not rows else 0


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    path, photos = sys.argv[1], [os.path.abspath(p) for p in sys.argv[2:]]
    for p in photos:
        if not os.path.isfile(p) or ":" in p:
            sys.exit(f"table.py: {p}: not a file, or its path has a colon")
    if presses_in(path)[0]:
        sys.exit(f"table.py: {path} has presses of an earlier run: remove it")
    info = control("info") or {}
    print("commit", open(os.path.join(HERE, "commit")).read().strip())
    print("screen", json.dumps(info.get("output", "not known: the compositor has no test socket")), flush=True)

    fonts = "/usr/lib/rouge/kit/fonts/"
    defaults = {"KIT_ADDON": os.path.join(HERE, "kit_node_host.node"), "QL_PHOTOS": ":".join(photos)}
    if os.path.isdir(fonts):
        defaults |= {"KIT_FONT_INTERFACE": f"{fonts}InterVariable.ttf:{fonts}InterVariable-Italic.ttf", "KIT_FONT_CODE": f"{fonts}CommitMono-VF.ttf"}
    log = tempfile.TemporaryFile("w+")
    app = subprocess.Popen(["node", "kit-react.mjs", "start", "--bundle", "app.mjs", "--size", "980x640"], cwd=HERE,
                           env={**os.environ, **defaults}, stdout=subprocess.PIPE, stderr=log, text=True, start_new_session=True)
    seen = []

    def read():
        for line in app.stdout:
            if line.startswith('{"seen"'):
                seen.append(json.loads(line))

    threading.Thread(target=read, daemon=True).start()
    status = 1
    try:
        if not wait(lambda: any(s["seen"] == "ready" for s in seen) or app.poll() is not None, 20) or app.poll() is not None:
            log.seek(0)
            print(f"FAIL: the app did not come up: {seen}\n{log.read()[-3000:]}")
            return 1
        time.sleep(1)
        # Keys go to the window that has the keyboard: it must be this one.
        focused = has_keyboard()
        if focused is False:
            print("FAIL: the app's window does not have the keyboard: do not start keys.py")
            return 1
        if focused is None:
            print("The compositor has no test socket: a window that takes the keyboard would not be seen")
        watch = Watch()
        print(f"READY: start keys.py {len(photos)} now", flush=True)
        if not wait(lambda: presses_in(path)[0], FOR_FIRST):
            print(f"FAIL: no press in {FOR_FIRST} s")
            return 1
        whole = wait(lambda: presses_in(path)[1] or watch.is_lost or app.poll() is not None, FOR_KEYS)
        time.sleep(1)
        watch.is_over = True
        if not watch.is_lost and not whole or app.poll() is not None:
            print("FAIL: the keys or the app stopped before the end")
        status = report(presses_in(path)[0], seen, photos, time.time() - time.monotonic(), watch.held if watch.is_lost else None) or (0 if whole and app.poll() is None else 1)
        return status
    finally:
        try:
            os.killpg(app.pid, signal.SIGTERM)
            app.wait(5)
        except ProcessLookupError:
            pass
        except subprocess.TimeoutExpired:
            os.killpg(app.pid, signal.SIGKILL)


if __name__ == "__main__":
    sys.exit(main())
