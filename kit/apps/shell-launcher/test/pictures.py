"""Pictures of the launcher's panel over a light and a dark picture and over the desktop's own gradient,
light and dark, with a window behind it. For a person to look at; it judges nothing. Run in kit/."""
import math, os, struct, sys, time, zlib

KIT = os.getcwd()
sys.path.insert(0, os.path.join(KIT, "apps", "shell-launcher", "test"))
import launcher  # noqa: E402
from launcher import BUNDLE, Desktop, ask, wait_for  # noqa: E402
from timing import installed  # noqa: E402

OUT = sys.argv[1]
os.makedirs(OUT, exist_ok=True)
SHELL_BACKGROUND = os.path.join(KIT, "apps", "shell-background")


def wallpaper(path, base, blobs, wide=1200, high=800):
    """A soft picture: a base color and wide disks of others, with a few sharp stripes so that a blur shows."""
    rows = []
    for y in range(high):
        row = bytearray([0])
        for x in range(wide):
            c = [float(v) for v in base]
            for bx, by, r, color in blobs:
                k = math.exp(-(((x - bx) ** 2 + (y - by) ** 2) / (2 * r * r)))
                c = [a + (b - a) * k for a, b in zip(c, color)]
            if (x + y // 2) % 160 < 14:
                c = [a * 0.8 + b * 0.2 for a, b in zip(c, blobs[0][3])]
            row += bytes(int(max(0, min(255, v))) for v in c)
        rows.append(bytes(row))
    chunk = lambda kind, body: struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", wide, high, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(b"".join(rows), 6)) + chunk(b"IEND", b""))


PAPERS = {
    "light": ((236, 228, 214), [(300, 260, 190, (250, 170, 120)), (900, 220, 220, (150, 200, 245)), (700, 650, 200, (190, 225, 160))], "#ecd9c4"),
    "dark": ((18, 22, 40), [(320, 300, 180, (120, 50, 140)), (880, 260, 200, (20, 110, 150)), (650, 640, 190, (150, 70, 40))], "#3a2d55"),
}


def main():
    for paper, (base, blobs, tint) in PAPERS.items():
        path = os.path.join(OUT, f"wallpaper-{paper}.png")
        wallpaper(path, base, blobs)

        def prepare(d, path=path):
            installed(40)(d)
            # The picture behind everything: the desktop's background as a second piece.
            node, cli = os.path.realpath(launcher.NODE), launcher.CLI
            given = {"KIT_ADDON": os.path.join(KIT, "target", "addon", "kit_node_host.node"), "HOME": d.at("home")}
            command = " ".join(["/usr/bin/env", *(f"{k}={v}" for k, v in given.items()), node, cli, "start", "--app", SHELL_BACKGROUND, "--bundle",
                                os.path.join(SHELL_BACKGROUND, "dist", "app.mjs"), "--wallpaper", path])
            d.background = f"command = {command}\norder = 10\n"

        d = None
        real_mkdir = os.mkdir

        def mkdir(p, *a, **k):
            """The second piece's file, as soon as the folder for the pieces is there."""
            real_mkdir(p, *a, **k)
            if p.endswith("shell.d"):
                with open(os.path.join(p, "background.shell"), "w") as f:
                    f.write(BACKGROUND[0])

        BACKGROUND = [""]

        def both(desktop):
            prepare(desktop)
            BACKGROUND[0] = desktop.background

        os.mkdir = mkdir
        try:
            d = Desktop(BUNDLE, prepare=both)
        finally:
            os.mkdir = real_mkdir
        opened = []
        try:
            if not wait_for(lambda: d.now()["ready"], 40, 0.02):
                print(f"{paper}: never ready: {d.text()[-1500:]}", flush=True)
                continue
            wait_for(lambda: len(d.listed()[0]) == 20, 20, 0.05)
            opened.append(launcher.window(d.ours))
            time.sleep(2)
            ask(d.ctl, {"cmd": "set_tint", "color": tint})
            for look in ("light", "dark"):
                d.app.call("appearance", dark=look == "dark")
                opened[0].inspect.call("appearance", dark=look == "dark")
                time.sleep(1)
                for how in ("material", "opaque"):
                    ask(d.ctl, {"cmd": "set_material", "on": how == "material"})
                    time.sleep(0.7)
                    d.is_ready()
                    d.chord()
                    time.sleep(0.7)
                    with open(os.path.join(OUT, f"launcher-{look}-over-{paper}-{how}.png"), "wb") as f:
                        f.write(ask(d.ctl, {"cmd": "picture"})["png"])
                    if how == "material":
                        d.type("photo")
                        time.sleep(1)
                        with open(os.path.join(OUT, f"launcher-{look}-over-{paper}-{how}-typed.png"), "wb") as f:
                            f.write(ask(d.ctl, {"cmd": "picture"})["png"])
                        d.key(launcher.ESC)
                        time.sleep(0.3)
                    d.chord()
                    d.is_closed()
            print(f"{paper}: told {(d.app.call('window').get('material') or {}).get('launcher')}", flush=True)
        except Exception as e:
            print(f"{paper}: {e!r} {d.text()[-1500:]}", flush=True)
        finally:
            for w in opened:
                w.stop()
            d.stop(f"pictures-{paper}")


main()
