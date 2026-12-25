#!/usr/bin/env python3
"""The logic of rouge-gpu-cdi (os/files/gpu-cdi/; task T1562), with no
graphics card: made-up /dev, /sys, /proc and /usr trees in a scratch folder,
and the descriptions written into its run/cdi. Run as root with CAP_MKNOD
(podman leaves it out by default), in the image itself, by base.yml's lint
step:

    podman run --rm --cap-add=MKNOD -v os/tests:/t:ro IMAGE \\
      python3 -I /t/gpu-cdi.py /usr/libexec/rouge/gpu-cdi

Prints one line per check and exits non-zero if any failed.
"""
import fcntl
import json
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import time

PROGRAM = os.path.abspath(sys.argv[1])
FAILED = []
AMD, INTEL, NVIDIA, VIRTIO = "0x1002", "0x8086", "0x10de", "0x1af4"


def check(name, ok, seen=""):
    print(("ok: " if ok else "FAIL: ") + name + ("" if ok or seen == "" else f": {seen}"))
    if not ok:
        FAILED.append(name)


class Tree:
    def __init__(self):
        self.root = tempfile.mkdtemp()
        os.makedirs(self.path("/dev/dri"))
        self.minor = 0

    def path(self, p):
        return self.root + p

    def write(self, p, text):
        os.makedirs(os.path.dirname(self.path(p)), exist_ok=True)
        with open(self.path(p), "w") as f:
            f.write(text)

    def node(self, p, major=1, minor=3):
        os.makedirs(os.path.dirname(self.path(p)), exist_ok=True)
        os.mknod(self.path(p), stat.S_IFCHR | 0o666, os.makedev(major, minor))

    def card(self, render, bus, vendor):
        """A card: its render node and its place in sysfs."""
        d = f"/sys/devices/pci0000:00/{bus}"
        self.write(d + "/vendor", vendor + "\n")
        os.makedirs(self.path(f"/sys/class/drm/{render}"), exist_ok=True)
        os.symlink(self.path(d), self.path(f"/sys/class/drm/{render}/device"))
        self.node(f"/dev/dri/{render}", 226, int(render[7:]))

    def nvidia(self, bus, minor, node=True):
        self.write(f"/proc/driver/nvidia/gpus/{bus}/information",
                   f"Model: \t\t A card\nDevice Minor: \t {minor}\nBus Location: \t {bus}\n")
        if node:
            self.node(f"/dev/nvidia{minor}", 195, minor)

    def driver(self, files=("/usr/lib/x/libone.so.1.2",)):
        for i, n in enumerate(("nvidiactl", "nvidia-modeset", "nvidia-uvm", "nvidia-uvm-tools")):
            self.node(f"/dev/{n}", 195, 250 + i)
        lines = []
        for f in files:
            self.write(f, "x")
            lines.append(f"{f} /usr/lib64/{os.path.basename(f)}")
        self.write("/usr/share/rouge/gpu/nvidia.mounts", "\n".join(lines) + "\n")

    def run(self, path=None):
        env = dict(os.environ)
        if path:
            env["PATH"] = path + ":" + env["PATH"]
        t = time.monotonic()
        r = subprocess.run(["sh", PROGRAM, "--root", self.root], capture_output=True, text=True, env=env, timeout=60)
        r.seconds = time.monotonic() - t
        return r

    def specs(self):
        """{kind: {"devices": {name: [node]}, "nodes": [], "mounts": []}}; every
        *.json and *.yaml in run/cdi, as CDI reads them."""
        out = {}
        d = self.path("/run/cdi")
        for f in sorted(os.listdir(d)) if os.path.isdir(d) else []:
            if not f.endswith((".json", ".yaml")):
                continue
            s = json.load(open(os.path.join(d, f)))
            e = s.get("containerEdits", {})
            out[s["kind"]] = {
                "devices": {x["name"]: [n["path"] for n in x["containerEdits"]["deviceNodes"]] for x in s["devices"]},
                "nodes": [n["path"] for n in e.get("deviceNodes", [])],
                "mounts": [(m["hostPath"], m["containerPath"], m["options"]) for m in e.get("mounts", [])],
                "mode": stat.S_IMODE(os.stat(os.path.join(d, f)).st_mode),
            }
        return out

    def names(self):
        return {k: v["devices"] for k, v in self.specs().items()}

    def close(self):
        shutil.rmtree(self.root, ignore_errors=True)


def shim(tree, name, script):
    """A folder for PATH whose NAME is SCRIPT."""
    d = tree.path("/shim")
    os.makedirs(d, exist_ok=True)
    with open(f"{d}/{name}", "w") as f:
        f.write("#!/bin/sh\n" + script)
    os.chmod(f"{d}/{name}", 0o755)
    return d


def r(i):
    return f"/dev/dri/renderD{i}"


def none():
    t = Tree()
    p = t.run()
    check("no card: nothing written", p.returncode == 0 and t.specs() == {}, (p.returncode, p.stderr, t.specs()))
    t.close()


def virtio():
    t = Tree()
    t.card("renderD128", "0000:00:02.0", VIRTIO)
    p = t.run()
    check("a virtio card: system/gpu=all alone", p.returncode == 0 and t.names() == {"system/gpu": {"all": [r(128)]}},
          (p.stderr, t.names()))
    s = t.specs().get("system/gpu", {})
    check("the file is 0644, with no mounts and no other node",
          s.get("mode") == 0o644 and s.get("mounts") == [] and s.get("nodes") == [], s)
    check("the folder is 0755", stat.S_IMODE(os.stat(t.path("/run/cdi")).st_mode) == 0o755)
    t.close()


def amd():
    t = Tree()
    t.card("renderD128", "0000:0a:00.0", AMD)
    t.card("renderD129", "0000:03:00.0", AMD)
    t.node("/dev/kfd", 235, 0)
    t.run()
    s = t.specs()
    check("AMD: numbers follow the bus, not the node's name",
          s.get("amd.com/gpu", {}).get("devices") == {"0": [r(129)], "1": [r(128)], "all": [r(129), r(128)]}, t.names())
    check("AMD: /dev/kfd goes with any of them", s.get("amd.com/gpu", {}).get("nodes") == ["/dev/kfd"], s)
    check("system/gpu has both and kfd, under `all` only",
          s.get("system/gpu", {}).get("devices") == {"all": [r(129), r(128), "/dev/kfd"]}, t.names())
    t.close()


def mixed():
    t = Tree()
    t.card("renderD128", "0000:65:00.0", AMD)
    t.card("renderD129", "0000:00:02.0", INTEL)
    t.run()
    n = t.names()
    check("Intel and AMD: a kind each",
          n.get("intel.com/gpu") == {"0": [r(129)], "all": [r(129)]}
          and n.get("amd.com/gpu") == {"0": [r(128)], "all": [r(128)]}
          and n.get("system/gpu") == {"all": [r(129), r(128)]} and "nvidia.com/gpu" not in n, n)
    t.close()


def nvidia():
    t = Tree()
    # Minor 0 is on the higher bus: nvidia-smi calls the other card 0.
    t.card("renderD128", "0000:65:00.0", NVIDIA)
    t.card("renderD129", "0000:17:00.0", NVIDIA)
    t.driver(("/usr/lib/x/libone.so.1.2", "/usr/bin/smi"))
    t.nvidia("0000:65:00.0", 0)
    t.nvidia("0000:17:00.0", 1)
    with open(t.path("/usr/share/rouge/gpu/nvidia.mounts"), "a") as f:
        f.write("/usr/lib/x/gone.so /usr/lib64/gone.so\n")
        f.write('/usr/bin/smi /x"y\n')
    p = t.run()
    s = t.specs()
    nv = s.get("nvidia.com/gpu", {})
    check("Nvidia: card 0 is the first on the bus, with its render node under the host's name",
          nv.get("devices") == {"0": ["/dev/nvidia1", r(129)], "1": ["/dev/nvidia0", r(128)],
                                "all": ["/dev/nvidia1", r(129), "/dev/nvidia0", r(128)]}, nv.get("devices"))
    ctl = ["/dev/nvidiactl", "/dev/nvidia-modeset", "/dev/nvidia-uvm", "/dev/nvidia-uvm-tools"]
    check("Nvidia: the control nodes go with any card", nv.get("nodes") == ctl, nv.get("nodes"))
    opts = ["ro", "nosuid", "nodev", "bind"]
    want = [("/usr/lib/x/libone.so.1.2", "/usr/lib64/libone.so.1.2", opts), ("/usr/bin/smi", "/usr/lib64/smi", opts)]
    check("Nvidia: the listed files, read-only; a missing file and a bad line left out",
          nv.get("mounts") == want, nv.get("mounts"))
    check("the missing file is said", "gone.so" in p.stderr, p.stderr)
    p = t.run()
    check("and said once", "gone.so" not in p.stderr, p.stderr)
    check("system/gpu on Nvidia has every node and the files",
          s.get("system/gpu", {}).get("devices") == {"all": [r(129), r(128), "/dev/nvidia1", "/dev/nvidia0"] + ctl}
          and s.get("system/gpu", {}).get("mounts") == want and "amd.com/gpu" not in s, s.get("system/gpu"))

    # A card taken away.
    os.unlink(t.path("/dev/nvidia1"))
    os.unlink(t.path("/dev/dri/renderD129"))
    shutil.rmtree(t.path("/proc/driver/nvidia/gpus/0000:17:00.0"))
    t.run()
    check("a card taken away is out of every kind",
          t.names().get("nvidia.com/gpu") == {"0": ["/dev/nvidia0", r(128)], "all": ["/dev/nvidia0", r(128)]}
          and r(129) not in json.dumps(t.names()) and "nvidia1" not in json.dumps(t.names()), t.names())
    os.unlink(t.path("/dev/nvidia0"))
    os.unlink(t.path("/dev/dri/renderD128"))
    t.run()
    check("the last card gone: no description left", t.specs() == {}, t.specs())
    t.close()


def nvidia_without():
    t = Tree()
    t.card("renderD128", "0000:65:00.0", NVIDIA)
    t.run()
    check("an open driver on an Nvidia card: system/gpu alone", t.names() == {"system/gpu": {"all": [r(128)]}},
          t.names())
    t.driver()
    t.nvidia("0000:65:00.0", 0)
    os.unlink(t.path("/usr/share/rouge/gpu/nvidia.mounts"))
    t.run()
    check("Nvidia's driver in an image with no list: no nvidia.com/gpu", "nvidia.com/gpu" not in t.names(), t.names())
    t.close()


def odd():
    t = Tree()
    t.card("renderD128", "0000:00:02.0", VIRTIO)
    t.write("/dev/dri/renderD130", "a file, not a node")
    os.symlink("renderD128", t.path("/dev/dri/renderD131"))
    t.node("/dev/dri/renderD13x")
    t.node('/dev/dri/renderD1"')
    t.node("/dev/dri/card0", 226, 0)
    p = t.run()
    check("files, links, odd names and card nodes are not handed out",
          p.returncode == 0 and t.names() == {"system/gpu": {"all": [r(128)]}}, (p.stderr, t.names()))
    t.close()


def killed():
    t = Tree()
    t.card("renderD128", "0000:00:02.0", VIRTIO)
    t.run()
    t.card("renderD129", "0000:00:03.0", VIRTIO)
    # Killed between the temporary file and the rename.
    p = t.run(path=shim(t, "mv", "kill -9 $PPID\n"))
    left = os.listdir(t.path("/run/cdi"))
    check("killed before the rename: the old description whole, the new one under a name CDI does not read",
          p.returncode == -9 and t.names() == {"system/gpu": {"all": [r(128)]}} and ".rouge-gpu.tmp" in left,
          (p.returncode, t.names(), left))
    p = t.run()
    left = os.listdir(t.path("/run/cdi"))
    check("the next run writes it and takes the leftover away",
          t.names() == {"system/gpu": {"all": [r(128), r(129)]}} and ".rouge-gpu.tmp" not in left, (t.names(), left))
    t.close()


def busy():
    t = Tree()
    t.card("renderD128", "0000:00:02.0", VIRTIO)
    os.makedirs(t.path("/run/cdi"))
    with open(t.path("/run/cdi/.rouge-gpu.lock"), "w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        p = t.run()
        check("another run at work: this one ends at once, and leaves its mark",
              p.returncode == 0 and p.seconds < 1 and os.path.exists(t.path("/run/cdi/.rouge-gpu.again")),
              (p.returncode, p.seconds, p.stderr))
    t.close()


def meanwhile():
    """An event that arrives while a run is at work: a card appears after the
    scan, and its own run finds the lock taken."""
    t = Tree()
    t.card("renderD128", "0000:00:02.0", VIRTIO)
    once = t.path("/once")
    d = "/sys/devices/pci0000:00/0000:00:03.0"
    script = f"""if ! [ -e {once} ]; then
  : > {once}
  mkdir -p {t.path(d)} {t.path('/sys/class/drm/renderD129')}
  echo 0x1af4 > {t.path(d)}/vendor
  ln -s {t.path(d)} {t.path('/sys/class/drm/renderD129/device')}
  mknod {t.path('/dev/dri/renderD129')} c 226 129
  sh {PROGRAM} --root {t.root}
fi
exec /usr/bin/mv "$@"
"""
    t.run(path=shim(t, "mv", script))
    check("an event during a run is in the description when it ends",
          t.names() == {"system/gpu": {"all": [r(128), r(129)]}}, t.names())
    t.close()


def at_once():
    t = Tree()
    t.card("renderD128", "0000:00:02.0", VIRTIO)
    procs = []
    for i in range(129, 139):
        t.card(f"renderD{i}", f"0000:{i - 100:02x}:00.0", VIRTIO)
        procs.append(subprocess.Popen(["sh", PROGRAM, "--root", t.root]))
    codes = [p.wait(timeout=60) for p in procs]
    check("ten events at once: every card in one whole description",
          codes == [0] * 10 and sorted(t.names().get("system/gpu", {}).get("all", [])) == [r(i) for i in range(128, 139)],
          (codes, t.names()))
    t.close()


for case in (none, virtio, amd, mixed, nvidia, nvidia_without, odd, killed, busy, meanwhile, at_once):
    try:
        case()
    except Exception as e:  # noqa: BLE001 - a case that cannot run has failed
        check(case.__name__, False, repr(e))
print(f"gpu-cdi: {len(FAILED)} failed")
sys.exit(1 if FAILED else 0)
