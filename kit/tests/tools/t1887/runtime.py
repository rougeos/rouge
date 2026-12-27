"""T1887, a trial: the Vulkan loader of the runtime a Flatpak app of ours gets (package.mjs), read
file by file from Flathub's public repository. Argument: where to write libvulkan.so.1."""
import re, subprocess, sys, zlib

BASE = "https://dl.flathub.org/repo"


def get(path):
    return subprocess.run(["curl", "-sfL", "--retry", "3", f"{BASE}/{path}"], capture_output=True).stdout


def obj(sum, kind):
    return get(f"objects/{sum[:2]}/{sum[2:]}.{kind}")


commit = get("refs/heads/runtime/org.freedesktop.Platform/x86_64/26.08").decode().strip()
data = obj(commit, "commit")
assert data, "no commit object"
# The root folder's checksum is one of the last fields: the one that names an object.
tree = next(t for i in range(len(data) - 32, len(data) - 120, -1) if (t := obj(data[i:i + 32].hex(), "dirtree")))


def entry(tree, name):
    at = re.search(rb"(?:^|[\x00-\xff])" + re.escape(name.encode()) + b"\x00", tree)
    assert at, f"no {name}"
    return tree[at.end():at.end() + 32].hex()


for part in ("files", "lib", "x86_64-linux-gnu"):
    tree = obj(entry(tree, part), "dirtree")
names = sorted(set(re.findall(rb"libvulkan\.so\.1\.\d+\.\d+", tree)))
print("the runtime's loader:", commit[:12], [n.decode() for n in names])
z = obj(entry(tree, names[-1].decode()), "filez")
header = int.from_bytes(z[:4], "big")
open(sys.argv[1], "wb").write(zlib.decompressobj(-15).decompress(z[8 + header:]))
