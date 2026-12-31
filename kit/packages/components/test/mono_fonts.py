"""The fonts behind the code font, with the image's fonts (D492; T2934): named in order, and opened
only for a character that needs them. Run by image_fonts.py, which gives the image's fontconfig.

- `image-fonts.mono.lazy`: an app drawing monospace text that Commit Mono has whole holds neither
  Noto Sans Mono nor DejaVu Sans Mono.
- `image-fonts.mono.order`: with a line of Russian it holds Noto Sans Mono and not DejaVu Sans Mono;
  with a `❯` after that, DejaVu Sans Mono too.
- `image-fonts.mono.heights`: a line with a character from behind is as tall as one without.

The files are the ones the app holds mapped (/proc/<pid>/maps). A REPORT line gives them and the
app's memory (PSS) at each step."""
import os, subprocess, time

from kitapp import App, RUN, find, pss_kb  # noqa: E402
from checks import check  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))


def opened(a):
    """The font files the app holds mapped, and its memory in kB, its children's with its own."""
    pids, i = [a.p.pid], 0
    while i < len(pids):
        pids += [int(p) for p in subprocess.run(["pgrep", "-P", str(pids[i])], capture_output=True, text=True).stdout.split()]
        i += 1
    files = set()
    for pid in pids:
        with open(f"/proc/{pid}/maps") as f:
            files |= {os.path.basename(line.split(None, 5)[5].strip()) for line in f if line.rstrip().endswith((".ttf", ".ttc", ".otf"))}
    return sorted(files), sum(pss_kb(pid) or 0 for pid in pids)


def run(env, out):
    bundle = os.path.join(HERE, "app", "dist", "monoFonts.mjs")
    subprocess.run(["node", os.path.join(HERE, "..", "..", "cli", "node", "cli.mjs"), "build", "--entry", "monoFonts.tsx",
                    "--css", "app.css", "--out", "dist/monoFonts.mjs"], cwd=os.path.join(HERE, "app"), check=True, timeout=120, stdout=subprocess.DEVNULL)
    a = App(bundle=bundle, size="420x300", n=41, env={"FONTCONFIG_FILE": env["FONTCONFIG_FILE"], "KIT_FONT_CODE": None})
    steps = {}
    try:
        a.wait_first_frame()
        a.wait_sockets()
        for step in ("plain", "russian", "prompt"):
            if step != "plain":
                a.action(f"mf-{step}")
            a.inspect.idle(5)
            time.sleep(0.5)
            steps[step] = opened(a)
        tree = a.tree()
        os.makedirs(out, exist_ok=True)
        a.inspect.snapshot(os.path.join(out, "mono.png"))
    finally:
        a.stop()

    def has(step, name):
        return any(f.startswith(name) for f in steps[step][0])

    for step, (files, pss) in steps.items():
        print(f"REPORT image-fonts.mono.{step}: {pss} kB PSS, fonts {' '.join(files)}", flush=True)
    check("image-fonts.mono.lazy", has("plain", "CommitMono") and not has("plain", "NotoSansMono") and not has("plain", "DejaVuSansMono"), steps["plain"][0])
    check("image-fonts.mono.order", has("russian", "NotoSansMono") and not has("russian", "DejaVuSansMono") and has("prompt", "DejaVuSansMono"),
          {step: files for step, (files, _) in steps.items()})
    ids = ["mf-plain"] + [f"mf-{kind}-{look}" for kind in ("russian", "prompt") for look in ("regular", "semibold", "italic")]
    nodes = {i: find(tree, i) for i in ids}
    heights = {i: (n or {}).get("bounds", [0, 0, 0, None])[3] for i, n in nodes.items()}
    check("image-fonts.mono.heights", None not in heights.values() and len(set(heights.values())) == 1, heights)
