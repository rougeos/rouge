#!/usr/bin/env python3
"""The image's own fonts and fontconfig files, for the font check (part image-fonts, T371).

The check draws each script the way our apps draw it on the image, so it needs the image's fonts,
not the box's (Fedora's set differs: it has no GNU FreeFont, and its Noto families are split into
more files). They are read from the published dev image, pinned by digest below, anonymously, and
only these paths are kept: usr/share/fonts, usr/share/fontconfig, etc/fonts (whose conf.d entries
are relative links into usr/share/fontconfig/conf.avail).

Run on the runner, not in the container. kit.yml carries what it pulled from one run to the next as
a workflow artifact named by `key` (as the renderer is: tests/ci/renderer.sh), so the image is read
once per digest and architecture, not in every run.

    tests/ci/image_fonts.py key          # prints the artifact's name
    tests/ci/image_fonts.py pull DIR     # writes DIR/image-fonts.tar.zst
    tests/ci/image_fonts.py unpack DIR   # DIR/image-fonts.tar.zst into target/image-fonts

A pull that fails leaves target/image-fonts/missing holding the reason: the part is then UNJUDGED
with it, never PASS."""
import json
import os
import platform
import shutil
import subprocess
import sys
import tarfile
import threading
import time
import urllib.request

# The image the check reads its fonts from: rouge-dev's index (both architectures), by digest, so
# that a run reads the same fonts however often `latest` moves. Moved by hand to the digest of
# ghcr.io/rougeos/rouge-dev:latest when the image's fonts or their configuration change (the OS
# coordinator says so: os/elements/rouge/fonts.bst, or freedesktop-sdk's fonts at a new pin), with
# the part's report before and after in the commit that moves it.
REPOSITORY = "rougeos/rouge-dev"
DIGEST = "sha256:decb18f361ae7e3add222eb6c5b9827d3fef5475de50e522a51f436cf5ef17d5"

KEEP = ("usr/share/fonts/", "usr/share/fontconfig/", "etc/fonts/")
KIT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
TARGET = os.path.join(KIT, "target", "image-fonts")
ACCEPT = ",".join(["application/vnd.oci.image.index.v1+json", "application/vnd.docker.distribution.manifest.list.v2+json",
                   "application/vnd.oci.image.manifest.v1+json", "application/vnd.docker.distribution.manifest.v2+json"])


def arch():
    return {"x86_64": "amd64", "aarch64": "arm64", "arm64": "arm64"}[platform.machine()]


def get(url, token, accept=None):
    req = urllib.request.Request(url, headers={"Authorization": f"Bearer {token}"})
    if accept:
        req.add_header("Accept", accept)
    return urllib.request.urlopen(req, timeout=300)


def pull(out_dir):
    t = time.time()
    root = os.path.join(out_dir, "root")
    shutil.rmtree(root, ignore_errors=True)
    os.makedirs(root)
    with urllib.request.urlopen(f"https://ghcr.io/token?scope=repository:{REPOSITORY}:pull", timeout=60) as r:
        token = json.load(r)["token"]
    with get(f"https://ghcr.io/v2/{REPOSITORY}/manifests/{DIGEST}", token, ACCEPT) as r:
        index = json.load(r)
    manifest = next(m for m in index["manifests"] if m.get("platform", {}).get("architecture") == arch())
    with get(f"https://ghcr.io/v2/{REPOSITORY}/manifests/{manifest['digest']}", token, ACCEPT) as r:
        layers = json.load(r)["layers"]
    kept, read = 0, 0
    for layer in layers:
        kind = layer["mediaType"]
        blob = get(f"https://ghcr.io/v2/{REPOSITORY}/blobs/{layer['digest']}", token)
        if "zstd" in kind:
            unz = subprocess.Popen(["zstd", "-dc"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)

            def feed(src=blob, dst=unz.stdin):
                while chunk := src.read(1 << 20):
                    dst.write(chunk)
                dst.close()
            threading.Thread(target=feed, daemon=True).start()
            stream, mode = unz.stdout, "r|"
        elif "gzip" in kind:
            stream, mode = blob, "r|gz"
        else:
            stream, mode = blob, "r|"
        with tarfile.open(fileobj=stream, mode=mode) as tar:
            for m in tar:
                name = m.name.lstrip("./")
                if not name.startswith(KEEP) or os.path.basename(name).startswith(".wh."):
                    continue
                m.name = name
                tar.extract(m, root, filter="tar")
                kept += 1
        read += layer["size"]
    subprocess.run(f"tar -C {root} -cf - . | zstd -q -T0 -10 -o {out_dir}/image-fonts.tar.zst", shell=True, check=True)
    shutil.rmtree(root)
    size = os.path.getsize(os.path.join(out_dir, "image-fonts.tar.zst"))
    print(f"image-fonts: {kept} entries from {len(layers)} layers ({read / 1e9:.2f} GB read) of {REPOSITORY}@{DIGEST[:19]} "
          f"({arch()}), packed {size / 1e6:.0f} MB, in {time.time() - t:.0f} s")


def unpack(in_dir):
    t = time.time()
    shutil.rmtree(TARGET, ignore_errors=True)
    os.makedirs(os.path.join(TARGET, "root"))
    subprocess.run(f"zstd -dc {in_dir}/image-fonts.tar.zst | tar -x -C {TARGET}/root -f -", shell=True, check=True)
    with open(os.path.join(TARGET, "digest"), "w") as f:
        f.write(f"{REPOSITORY}@{DIGEST}\n")
    print(f"image-fonts: unpacked in {time.time() - t:.0f} s")


def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""
    if cmd == "key":
        print(f"kit-image-fonts-{arch()}-{DIGEST.split(':')[1][:12]}")
    elif cmd == "pull":
        try:
            pull(sys.argv[2])
        except Exception as e:
            os.makedirs(TARGET, exist_ok=True)
            with open(os.path.join(TARGET, "missing"), "w") as f:
                f.write(f"the image's fonts could not be read from {REPOSITORY}@{DIGEST[:19]}: {e}\n")
            print(f"image-fonts: pull failed: {e}")
    elif cmd == "unpack":
        unpack(sys.argv[2])
    else:
        print(__doc__, file=sys.stderr)
        sys.exit(2)


if __name__ == "__main__":
    main()
