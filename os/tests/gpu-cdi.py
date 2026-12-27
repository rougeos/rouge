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
        self.uptime(1000)

    def uptime(self, seconds):
        self.write("/proc/uptime", f"{seconds}.25 1.00\n")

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
        r = subprocess.run(["sh", PROGRAM, "--root", self.root], capture_output=True, text=True, env=env, timeout=60)
        return r

    def specs(self):
        """{kind: {"devices": {name: [node]}, "nodes": [], "mounts": []}}; every
        *.json and *.yaml in run/cdi, as CDI reads them."""
        out = {}
        d = self.path("/run/cdi")
        for f in sorted(os.listdir(d)) if os.path.isdir(d) else []:
            if not f.endswith((".json", ".yaml")) or os.path.isdir(os.path.join(d, f)):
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
    os.unlink(t.path("/dev/dri/renderD128"))
    os.unlink(t.path("/dev/dri/renderD129"))
    t.run()
    check("AMD: no name is left for /dev/kfd alone, which outlasts the last card", not t.names(), t.names())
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
    ctl = ["/dev/nvidiactl", "/dev/nvidia-uvm"]
    check("Nvidia: the control nodes go with any card, the profiler's not", nv.get("nodes") == ctl, nv.get("nodes"))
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


def only_descriptions():
    """What the program leaves in run/cdi, where everyone reads: descriptions
    alone, and a run that does not mind who has them open."""
    t = Tree()
    t.card("renderD128", "0000:65:00.0", NVIDIA)
    t.driver()
    t.nvidia("0000:65:00.0", 0)
    with open(t.path("/usr/share/rouge/gpu/nvidia.mounts"), "a") as f:
        f.write("/usr/lib/x/gone.so /usr/lib64/gone.so\n")
    t.run()
    left = sorted(os.listdir(t.path("/run/cdi")))
    check("only descriptions stay in run/cdi", left == ["rouge-nvidia.json", "rouge-system.json"], left)
    held = []
    for name in [""] + left:
        fd = os.open(t.path("/run/cdi/" + name), os.O_RDONLY)
        fcntl.flock(fd, fcntl.LOCK_SH)
        held.append(fd)
    for name in os.listdir(t.path("/run/cdi")):
        if name not in left:
            fd = os.open(t.path("/run/cdi/" + name), os.O_RDONLY)
            fcntl.flock(fd, fcntl.LOCK_SH)
            held.append(fd)
    t.card("renderD129", "0000:00:02.0", INTEL)
    p = t.run()
    check("a run goes through with everything there open", p.returncode == 0 and "intel.com/gpu" in t.names(),
          (p.returncode, p.stderr, list(t.names())))
    for fd in held:
        os.close(fd)
    t.close()


def unchanged():
    t = Tree()
    t.card("renderD128", "0000:00:02.0", VIRTIO)
    t.run()
    before = os.stat(t.path("/run/cdi/rouge-system.json")).st_ino
    t.run()
    check("a description that says the same is not written again",
          os.stat(t.path("/run/cdi/rouge-system.json")).st_ino == before)
    t.close()


def no_sysfs():
    """A render node that sysfs no longer knows (a card going), and vendor
    files that are not a vendor."""
    t = Tree()
    t.node("/dev/dri/renderD128", 226, 128)
    p = t.run()
    check("a node with no place in sysfs is handed out under its own name",
          p.returncode == 0 and t.names() == {"system/gpu": {"all": [r(128)]}}, (p.stderr, t.names()))
    for i, vendor in enumerate(("", '0x10"2', "0x1002\nsecond line", "two words"), 129):
        t.card(f"renderD{i}", f"0000:{i - 100:02x}:00.0", vendor)
    p = t.run()
    got = t.names()
    check("an empty or odd vendor shifts nothing",
          p.returncode == 0 and sorted(got.get("system/gpu", {}).get("all", [])) == [r(i) for i in range(128, 133)]
          and got.get("amd.com/gpu", {}).get("all") == [r(131)], (p.stderr, got))
    t.close()


def virtio_sysfs():
    """A virtio card as sysfs has it: under its PCI place, the vendor in the
    virtio device."""
    t = Tree()
    d = "/sys/devices/pci0000:00/0000:00:02.0/virtio0"
    t.write(d + "/vendor", "0x1af4\n")
    t.write("/sys/devices/pci0000:00/0000:00:02.0/vendor", "0x1af4\n")
    os.makedirs(t.path("/sys/class/drm/renderD128"))
    os.symlink(t.path(d), t.path("/sys/class/drm/renderD128/device"))
    t.node("/dev/dri/renderD128", 226, 128)
    p = t.run()
    check("a virtio card's layout: system/gpu alone",
          p.returncode == 0 and t.names() == {"system/gpu": {"all": [r(128)]}}, (p.stderr, t.names()))
    t.close()


def both():
    t = Tree()
    t.card("renderD128", "0000:00:02.0", AMD)
    t.card("renderD129", "0000:65:00.0", NVIDIA)
    t.node("/dev/kfd", 235, 0)
    t.driver()
    t.nvidia("0000:65:00.0", 0)
    t.run()
    s = t.specs()
    n = t.names()
    check("an AMD and an Nvidia card: each kind has its own card",
          n.get("amd.com/gpu", {}).get("all") == [r(128)]
          and n.get("nvidia.com/gpu", {}).get("all") == ["/dev/nvidia0", r(129)], n)
    check("system/gpu has both, kfd, Nvidia's nodes and its files",
          sorted(n.get("system/gpu", {}).get("all", [])) == sorted([r(128), r(129), "/dev/kfd", "/dev/nvidia0",
                  "/dev/nvidiactl", "/dev/nvidia-uvm"])
          and s["system/gpu"]["mounts"] == s["nvidia.com/gpu"]["mounts"] and s["amd.com/gpu"]["mounts"] == [], n)

    # Nvidia's card unbound from its driver: the node stays, the card is not
    # the driver's any more.
    shutil.rmtree(t.path("/proc/driver/nvidia/gpus/0000:65:00.0"))
    t.run()
    n = t.names()
    check("a node left after an unbind describes no card",
          "nvidia.com/gpu" not in n and "/dev/nvidia0" not in n.get("system/gpu", {}).get("all", [])
          and t.specs()["system/gpu"]["mounts"] == [], n)
    t.close()


def last_line():
    t = Tree()
    t.card("renderD128", "0000:65:00.0", NVIDIA)
    t.driver()
    t.nvidia("0000:65:00.0", 0)
    t.write("/usr/bin/smi", "x")
    with open(t.path("/usr/share/rouge/gpu/nvidia.mounts"), "a") as f:
        f.write("/usr/bin/smi /usr/bin/a /usr/bin/b\n/usr/bin/smi /usr/bin/smi")
    p = t.run()
    inside = [m[1] for m in t.specs()["nvidia.com/gpu"]["mounts"]]
    check("the list's last line counts without a newline; three paths are no line",
          inside == ["/usr/lib64/libone.so.1.2", "/usr/bin/smi"] and "left out" in p.stderr, (inside, p.stderr))
    t.close()


def failed_look():
    """A look at the cards that fails is not "no cards": the run fails, to be
    tried again, and what was written stays."""
    t = Tree()
    t.card("renderD128", "0000:65:00.0", NVIDIA)
    t.driver()
    t.nvidia("0000:65:00.0", 0)
    t.run()
    before = t.specs()
    for tool in ("readlink", "sort", "sed"):
        p = t.run(path=shim(t, tool, "exit 1\n"))
        check(f"{tool} failing: the run fails and changes nothing", p.returncode != 0 and t.specs() == before,
              (p.returncode, t.names()))
        shutil.rmtree(t.path("/shim"))
    t.close()


def late_node():
    """A card the driver names before its node is there: the others are
    written, the run fails for a minute, the numbers do not move."""
    t = Tree()
    t.driver()
    t.card("renderD128", "0000:17:00.0", NVIDIA)
    t.card("renderD129", "0000:65:00.0", NVIDIA)
    t.nvidia("0000:17:00.0", 0, node=False)
    t.nvidia("0000:65:00.0", 1)
    p = t.run()
    got = t.names().get("nvidia.com/gpu")
    want = {"1": ["/dev/nvidia1", r(129)], "all": ["/dev/nvidia1", r(129)]}
    check("a card without its node: the run fails, the other card is written under its own number",
          p.returncode == 1 and got == want and "0000:17:00.0" in p.stderr, (p.returncode, got, p.stderr))
    t.uptime(1059)
    p = t.run()
    check("still failing within the minute", p.returncode == 1, (p.returncode, p.stderr))
    t.uptime(1060)
    p = t.run()
    check("after the minute it rests", p.returncode == 0 and t.names().get("nvidia.com/gpu") == want,
          (p.returncode, p.stderr))
    t.node("/dev/nvidia0", 195, 0)
    p = t.run()
    left = sorted(os.listdir(t.path("/run/cdi")))
    check("the node there: both cards, and nothing kept about the waiting",
          p.returncode == 0 and sorted(t.names()["nvidia.com/gpu"]) == ["0", "1", "all"]
          and left == ["rouge-nvidia.json", "rouge-system.json"], (p.returncode, t.names(), left))
    os.unlink(t.path("/dev/nvidia0"))
    t.uptime(5000)
    p = t.run()
    check("a later wait has a minute of its own", p.returncode == 1, (p.returncode, p.stderr))
    os.unlink(t.path("/proc/driver/nvidia/gpus/0000:17:00.0/information"))
    p = t.run()
    check("a card whose information is gone still counts in the numbers",
          p.returncode == 1 and sorted(t.names()["nvidia.com/gpu"]) == ["1", "all"], (p.returncode, t.names()))
    t.close()


def failed_write():
    t = Tree()
    t.card("renderD128", "0000:00:02.0", VIRTIO)
    t.run()
    t.card("renderD129", "0000:00:03.0", VIRTIO)
    p = t.run(path=shim(t, "mv", "exit 1\n"))
    left = os.listdir(t.path("/run/cdi"))
    check("a write that fails: no old description, no leftover, and the run fails",
          p.returncode == 1 and left == [] and "could not write" in p.stderr, (p.returncode, left, p.stderr))
    os.makedirs(t.path("/run/cdi/rouge-system.json"))
    p = t.run()
    inside = os.listdir(t.path("/run/cdi/rouge-system.json"))
    check("a folder under a description's name: a failure, nothing moved into it",
          p.returncode != 0 and inside == [], (p.returncode, inside))
    t.close()


def no_removal():
    t = Tree()
    os.makedirs(t.path("/run/cdi/rouge-amd.json/in-the-way"))
    p = t.run()
    check("a description that cannot be removed is said, and the run fails",
          p.returncode != 0 and "could not remove" in p.stderr, (p.returncode, p.stderr))
    t.close()


for case in (none, virtio, virtio_sysfs, amd, mixed, both, nvidia, nvidia_without, odd, no_sysfs, last_line,
             killed, unchanged, only_descriptions, failed_look, late_node, failed_write, no_removal):
    try:
        case()
    except Exception as e:  # noqa: BLE001 - a case that cannot run has failed
        check(case.__name__, False, repr(e))
print(f"gpu-cdi: {len(FAILED)} failed")
sys.exit(1 if FAILED else 0)
