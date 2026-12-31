"""The fonts behind the code font, with the image's fonts (D492; T2934): named in order.
Run by image_fonts.py, which gives the image's fontconfig.

- `image-fonts.mono.named`: an app drawing monospace text holds Commit Mono, Noto Sans Mono and
  DejaVu Sans Mono, and no other monospace family of the system. The renderer loads every family a
  list names, so the two behind are read whether or not a character needs them.
- `image-fonts.mono.behind`: a line of Russian and then a `❯` open no further font: the named ones
  serve them, not one that the system's search finds.
- `image-fonts.mono.heights`: a line with a character from behind is as tall as one without.

The files are those the app opens, seen by inotify: the renderer reads a font into memory, so it
is not among the mappings. Fontconfig's cache is made before, so that opening a font is the app's
own doing. A REPORT line gives the files of each step and the app's memory (PSS) after it."""
import ctypes, os, struct, subprocess, time

from kitapp import App, RUN, find, pss_kb  # noqa: E402
from checks import check  # noqa: E402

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
    env_app = {"FONTCONFIG_FILE": env["FONTCONFIG_FILE"], "KIT_FONT_CODE": None}
    subprocess.run(["fc-cache"], env=env, check=True, timeout=300, capture_output=True)
    listed = subprocess.run(["fc-list", "--format", "%{file}\n"], env=env, check=True, capture_output=True, text=True, timeout=60).stdout.split()
    ours = subprocess.run(["node", os.path.join(HERE, "..", "..", "cli", "node", "fonts.mjs"), "get", "KIT_FONT_CODE"], check=True, capture_output=True, text=True, timeout=60).stdout.strip().split(":")
    opens = Opens({os.path.dirname(f) for f in listed + ours})
    a = App(bundle=bundle, size="420x300", n=41, env=env_app)
    steps = {}
    try:
        a.wait_first_frame()
        a.wait_sockets()
        for step in ("plain", "russian", "prompt"):
            if step != "plain":
                a.action(f"mf-{step}")
            a.inspect.idle(5)
            time.sleep(0.5)
            steps[step] = (opens.take(), memory(a))
        tree = a.tree()
        os.makedirs(out, exist_ok=True)
        a.inspect.snapshot(os.path.join(out, "mono.png"))
    finally:
        a.stop()

    def has(step, name):
        return any(f.startswith(name) for f in steps[step][0])

    for step, (files, pss) in steps.items():
        print(f"REPORT image-fonts.mono.{step}: {pss} kB PSS, opened {' '.join(files) or 'none'}", flush=True)
    named = ("CommitMono", "NotoSansMono", "DejaVuSansMono")
    others = [f for f in steps["plain"][0] if "Mono" in f and not f.startswith(named)]
    check("image-fonts.mono.named", all(has("plain", n) for n in named) and not others, steps["plain"][0])
    check("image-fonts.mono.behind", not steps["russian"][0] and not steps["prompt"][0],
          {step: files for step, (files, _) in steps.items()})
    ids = ["mf-plain"] + [f"mf-{kind}-{look}" for kind in ("russian", "prompt") for look in ("regular", "semibold", "italic")]
    nodes = {i: find(tree, i) for i in ids}
    heights = {i: (n or {}).get("bounds", [0, 0, 0, None])[3] for i, n in nodes.items()}
    check("image-fonts.mono.heights", None not in heights.values() and len(set(heights.values())) == 1, heights)
