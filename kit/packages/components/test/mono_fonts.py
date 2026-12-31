"""The fonts behind the code font, with the image's fonts (D492; T2934): named in order.
Run by image_fonts.py, which gives the image's fontconfig. The window opens with no code anywhere;
code comes to it by a press.

- `image-fonts.mono.lazy`: with no code, the app has opened Commit Mono and the interface's font and
  no other.
- `image-fonts.mono.named`: at the first code it opens Noto Sans Mono and DejaVu Sans Mono, and no
  other monospace family of the system. The renderer reads every family a list names, so both are
  read whether or not a character needs them.
- `image-fonts.mono.unmoved`: the pixels of what was drawn before the first code are as they were.
- `image-fonts.mono.behind`: a line of Russian and then a `❯` open no further font: the named ones
  serve them, not one that the system's search finds.
- `image-fonts.mono.runs`: the run of Cyrillic is Noto Sans Mono's and that of `❯` DejaVu's, as the
  app says when it takes up the fonts (KIT_TEST_RUN_FONTS, code_font.rs).
- `image-fonts.mono.heights`: a line with a character from behind is as tall as one without.

The files are those the app opens, seen by inotify: the renderer reads a font into memory, so it
is not among the mappings. Fontconfig's cache is made before, so that opening a font is the app's
own doing. A REPORT line gives the files of each step and the app's memory (PSS) after it."""
import ctypes, json, os, struct, subprocess, time

from kitapp import App, RUN, find, pss_kb  # noqa: E402
from checks import check  # noqa: E402
from PIL import Image  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))


class Opens:
    """The files opened under the folders of `dirs` since the last `take` (inotify, IN_OPEN)."""

    def __init__(self, dirs):
        self.libc = ctypes.CDLL(None, use_errno=True)
        self.fd = self.libc.inotify_init1(os.O_NONBLOCK)
        if self.fd < 0:
            raise OSError(ctypes.get_errno(), "inotify_init1")
        for d in dirs:
            if self.libc.inotify_add_watch(self.fd, d.encode(), 0x20) < 0:
                raise OSError(ctypes.get_errno(), d)

    def take(self):
        names = set()
        while True:
            try:
                data = os.read(self.fd, 65536)
            except BlockingIOError:
                return sorted(names)
            at = 0
            while at < len(data):
                _, mask, _, size = struct.unpack_from("iIII", data, at)
                name = data[at + 16:at + 16 + size].rstrip(b"\0").decode()
                at += 16 + size
                if name.endswith((".ttf", ".ttc", ".otf")) and not mask & 0x40000000:
                    names.add(name)


def memory(a):
    """The app's memory in kB (PSS), its children's with its own."""
    pids, i = [a.p.pid], 0
    while i < len(pids):
        pids += [int(p) for p in subprocess.run(["pgrep", "-P", str(pids[i])], capture_output=True, text=True).stdout.split()]
        i += 1
    return sum(pss_kb(pid) or 0 for pid in pids)


def run(env, out):
    bundle = os.path.join(HERE, "app", "dist", "monoFonts.mjs")
    subprocess.run(["node", os.path.join(HERE, "..", "..", "cli", "node", "cli.mjs"), "build", "--entry", "monoFonts.tsx",
                    "--css", "app.css", "--out", "dist/monoFonts.mjs"], cwd=os.path.join(HERE, "app"), check=True, timeout=120, stdout=subprocess.DEVNULL)
    env_app = {"FONTCONFIG_FILE": env["FONTCONFIG_FILE"], "KIT_FONT_CODE": None, "KIT_TEST_RUN_FONTS": "разбирает ❯"}
    subprocess.run(["fc-cache"], env=env, check=True, timeout=300, capture_output=True)
    listed = subprocess.run(["fc-list", "--format", "%{file}\n"], env=env, check=True, capture_output=True, text=True, timeout=60).stdout.split()
    ours = subprocess.run(["node", os.path.join(HERE, "..", "..", "cli", "node", "fonts.mjs"), "get", "KIT_FONT_CODE"], check=True, capture_output=True, text=True, timeout=60).stdout.strip().split(":")
    opens = Opens({os.path.dirname(f) for f in listed + ours})
    a = App(bundle=bundle, size="420x420", n=41, env=env_app)
    os.makedirs(out, exist_ok=True)
    steps = {}
    try:
        a.wait_first_frame()
        a.wait_sockets()
        for step in ("start", "code", "russian", "prompt"):
            if step != "start":
                a.action(f"mf-{step}")
            a.inspect.idle(5)
            time.sleep(0.5)
            steps[step] = (opens.take(), memory(a))
            a.inspect.present()
            a.inspect.snapshot(os.path.join(out, f"mono-{step}.png"))
            if step == "start":
                before = find(a.tree(), "mf-text")["bounds"]
        tree = a.tree()
    finally:
        a.stop()
    runs = {}
    for line in open(a.err_path, errors="replace"):
        if '"run-font"' in line:
            told = json.loads(line[line.index("{"):])
            runs[told["word"]] = told["family"]

    def has(step, name):
        return any(f.startswith(name) for f in steps[step][0])

    for step, (files, pss) in steps.items():
        print(f"REPORT image-fonts.mono.{step}: {pss} kB PSS, opened {' '.join(files) or 'none'}", flush=True)
    start = steps["start"][0]
    check("image-fonts.mono.lazy", bool(start) and all(f.startswith(("CommitMono", "Inter")) for f in start), start)
    behind = ("NotoSansMono", "DejaVuSansMono")
    others = [f for f in steps["code"][0] if "Mono" in f and not f.startswith(("CommitMono", *behind))]
    check("image-fonts.mono.named", all(has("code", n) for n in behind) and not others, steps["code"][0])
    # Everything down to the foot of the ordinary line: the buttons and that line.
    foot = int(before[1] + before[3])
    pictures = [Image.open(os.path.join(out, f"mono-{step}.png")).convert("RGB") for step in ("start", "code")]
    top = [p.crop((0, 0, p.width, foot * p.width // 420)) for p in pictures]
    check("image-fonts.mono.unmoved", find(tree, "mf-text")["bounds"] == before and top[0].tobytes() == top[1].tobytes(), before)
    check("image-fonts.mono.behind", not steps["russian"][0] and not steps["prompt"][0],
          {step: files for step, (files, _) in steps.items()})
    check("image-fonts.mono.runs", runs == {"разбирает": "Noto Sans Mono", "❯": "DejaVu Sans Mono"}, runs)
    ids = [f"mf-{kind}-{look}" for kind in ("plain", "russian", "prompt") for look in ("regular", "semibold", "italic")]
    nodes = {i: find(tree, i) for i in ids}
    heights = {i: (n or {}).get("bounds", [0, 0, 0, None])[3] for i, n in nodes.items()}
    check("image-fonts.mono.heights", None not in heights.values() and len(set(heights.values())) == 1, heights)
