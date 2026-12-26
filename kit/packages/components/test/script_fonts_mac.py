#!/usr/bin/env python3
"""Thai and Korean are drawn from our own files on a Mac, not from the Mac's (D232, T1364; the Linux
check is image_fonts.py, whose probe asks fontconfig and so cannot run here).

The fixture (app/scriptFonts.tsx) renders a line of each off screen, at 400 and 600, scale 2:
as the app starts; with no file for any script; and with one of our two files as the only font
given. `os.mac.script-fonts.<script>`: the line as the app starts is the same pixels as with our
file alone, and not those of the line without it, at both weights. The ink is compared, not the
whole picture: the two ways may set the baseline apart.

A KIT_FONT_SCRIPTS from the environment stands for the launcher's in the first start.
The pictures are kept in tests/results/script-fonts. macOS only, with a display. No input is posted.

    KIT_ADDON=… python3 packages/components/test/script_fonts_mac.py

Exit status: 1 with a failure, else 0."""
import base64, json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures, not_judged  # noqa: E402

CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
NODE = os.environ.get("KIT_NODE", "node")
APP = os.path.join(HERE, "app")
BUNDLE = os.path.join(APP, "dist", "scriptFonts.mjs")
OUT = os.path.join(KIT, "tests", "results", "script-fonts")
# Each script's name, its line's key in the fixture and our file for it.
SCRIPTS = [("thai", "th", "RougeSystemThai.ttf"), ("korean", "ko", "RougeSystemKorean.ttf")]


def draw(name, **fonts):
    """The pictures of one start of the fixture, with these font variables."""
    out, log = os.path.join(OUT, f"{name}.json"), os.path.join(OUT, f"{name}.log")
    if os.path.exists(out):
        os.remove(out)
    with open(log, "w") as err:
        app = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "240x80"], cwd=KIT,
                               env=dict(os.environ, SCRIPT_FONTS_OUT=out, **fonts), stdout=err, stderr=err)
    try:
        end = time.time() + 20
        while not os.path.exists(out):
            if app.poll() is not None or time.time() > end:
                raise RuntimeError(f"{name}: no pictures (exit {app.poll()}): {open(log, errors='replace').read()[-800:]}")
            time.sleep(0.02)
        return json.load(open(out))
    finally:
        app.kill()
        app.wait()


def ink(picture):
    """The picture cut to what is unlike its first pixel: (width, height, pixels), or None."""
    pixels, stride = base64.b64decode(picture["pixels"]), picture["width"] * 4
    ground = pixels[:4]
    rows = [pixels[i:i + stride] for i in range(0, len(pixels), stride)]
    at = [(x, y) for y, row in enumerate(rows) for x in range(picture["width"]) if row[4 * x:4 * x + 4] != ground]
    if not at:
        return None
    left, right = min(x for x, _ in at), max(x for x, _ in at)
    top, bottom = at[0][1], at[-1][1]
    return right - left + 1, bottom - top + 1, b"".join(r[4 * left:4 * right + 4] for r in rows[top:bottom + 1])


def main():
    if sys.platform != "darwin":
        not_judged("os.mac.script-fonts", "SKIPPED, macOS only", sys.platform)
        return 0
    started = time.time()
    os.makedirs(OUT, exist_ok=True)
    try:
        subprocess.run([NODE, CLI, "build", "--entry", "scriptFonts.tsx", "--css", "app.css", "--out", "dist/scriptFonts.mjs"],
                       cwd=APP, check=True, timeout=60, capture_output=True)
        shipped = draw("shipped")
        without = draw("without", KIT_FONT_SCRIPTS="")
        for script, key, file in SCRIPTS:
            name, path = f"os.mac.script-fonts.{script}", os.path.join(KIT, "fonts", "files", file)
            if not os.path.exists(path):
                check(name, False, f"our file is not here: kit/fonts/files/{file}")
                continue
            alone = draw(f"alone-{script}", KIT_FONT_INTERFACE=path, KIT_FONT_SCRIPTS="")
            drawn = {}
            for weight in (400, 600):
                line = f"{key}-{weight}"
                got, ours, macs = ink(shipped[line]), ink(alone[line]), ink(without[line])
                drawn[weight] = ("nothing" if got is None else "our file and the Mac's alike, so it cannot be told" if ours == macs
                                 else "our file" if got == ours else "the Mac's own" if got == macs else "neither our file nor the Mac's own")
            check(name, set(drawn.values()) == {"our file"}, drawn)
    except (RuntimeError, subprocess.SubprocessError) as e:
        check("os.mac.script-fonts", False, str(getattr(e, "stderr", None) or e)[-1500:])
    print(f"script-fonts: {time.time() - started:.1f} s", flush=True)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
