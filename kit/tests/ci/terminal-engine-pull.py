#!/usr/bin/env python3
"""Fetches libghostty-vt, the terminal control's engine, as OS built it from source for this state
of the tree, and prints where it is (kit/docs/terminal.md, "Building"):

    eval "$(python3 tests/ci/terminal-engine-pull.py)"    # from kit/

OS says the tag (os/tools/libghostty-vt-tag, which its push runs too) and pushes the files as
ghcr.io/rougeos/rouge-kit-box:<tag>, a public image from scratch. A tag that is not there ends
this with one sentence: nothing is ever built here instead. Every layer is held to its digest.
"""
import hashlib
import io
import json
import os
import platform
import subprocess
import sys
import tarfile
import urllib.error
import urllib.parse
import urllib.request

KIT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
REPOSITORY = "rougeos/rouge-kit-box"
ACCEPT = ", ".join(["application/vnd.oci.image.index.v1+json", "application/vnd.oci.image.manifest.v1+json",
                    "application/vnd.docker.distribution.manifest.list.v2+json",
                    "application/vnd.docker.distribution.manifest.v2+json"])
ARCH = {"x86_64": "amd64", "aarch64": "arm64"}


def stop(why):
    sys.exit(f"terminal-engine: {why}")


class Elsewhere(urllib.request.HTTPRedirectHandler):
    """A blob is served from another host, which must not get the registry's token."""

    def redirect_request(self, req, fp, code, msg, headers, newurl):
        new = super().redirect_request(req, fp, code, msg, headers, newurl)
        if new and urllib.parse.urlsplit(newurl).netloc != urllib.parse.urlsplit(req.full_url).netloc:
            new.remove_header("Authorization")
        return new


def get(url, headers=None):
    opener = urllib.request.build_opener(Elsewhere)
    with opener.open(urllib.request.Request(url, headers=headers or {}), timeout=60) as answer:
        return answer.read()


def tag_of(processor):
    tool = os.environ.get("KIT_VT_TAG_TOOL") or os.path.join(KIT, "..", "os/tools/libghostty-vt-tag")
    if not os.path.exists(tool):
        stop("os/tools/libghostty-vt-tag, which says the library's tag, is not in this tree")
    said = subprocess.run([tool, processor], capture_output=True, text=True)
    tag = said.stdout.strip()
    if said.returncode or not tag.startswith(f"libghostty-vt-{processor}-") or not all(c.isalnum() or c in "._-" for c in tag):
        stop(f"os/tools/libghostty-vt-tag gave no tag for {processor}: {said.stderr.strip() or tag}")
    return tag


def pull(registry, tag, processor, into):
    token = json.loads(get(f"{registry}/token?scope=repository:{REPOSITORY}:pull&service=ghcr.io"))["token"]
    signed = {"Authorization": f"Bearer {token}", "Accept": ACCEPT}
    base = f"{registry}/v2/{REPOSITORY}"
    try:
        manifest = json.loads(get(f"{base}/manifests/{tag}", signed))
    except urllib.error.HTTPError as e:
        if e.code == 404:
            stop(f"ghcr.io/{REPOSITORY}:{tag} is not there: OS builds and pushes it for this state of the library's elements, and nothing is built here")
        raise
    if "manifests" in manifest:
        ours = [m for m in manifest["manifests"] if (m.get("platform") or {}).get("architecture") == ARCH[processor]]
        if not ours:
            stop(f"{tag} has no image for {processor}")
        manifest = json.loads(get(f"{base}/manifests/{ours[0]['digest']}", signed))
    for layer in manifest["layers"]:
        kind, _, want = layer["digest"].partition(":")
        data = get(f"{base}/blobs/{layer['digest']}", signed)
        if kind != "sha256" or hashlib.sha256(data).hexdigest() != want:
            stop(f"a layer of {tag} is not what its digest says")
        with tarfile.open(fileobj=io.BytesIO(data)) as tar:
            tar.extractall(into, filter="data")


def found(into):
    """The prefix that holds the headers, and the archive's folder."""
    prefix = os.path.join(into, "usr")
    if os.path.isfile(os.path.join(prefix, "include/ghostty/vt.h")):
        for folder, _, names in os.walk(os.path.join(prefix, "lib")):
            if "libghostty-vt.a" in names:
                return prefix, folder
    return None


def main():
    processor = platform.machine().replace("arm64", "aarch64")
    if processor not in ARCH or platform.system() != "Linux":
        stop(f"OS builds no library for {platform.system()} {processor} (a Mac's module: tests/ci/terminal-engine.sh)")
    tag = tag_of(processor)
    into = os.path.join(os.environ.get("KIT_VT_WORK") or os.path.join(KIT, "target/vt-pulled"), tag)
    if not found(into):
        partial = f"{into}.{os.getpid()}"
        os.makedirs(partial)
        try:
            pull(os.environ.get("KIT_VT_REGISTRY") or "https://ghcr.io", tag, processor, partial)
        except (OSError, ValueError, KeyError, tarfile.TarError) as e:
            stop(f"{tag} could not be fetched: {type(e).__name__}: {e}")
        if not found(partial):
            stop(f"{tag} holds no usr/include/ghostty/vt.h and libghostty-vt.a")
        os.rename(partial, into)
    prefix, libdir = found(into)
    print(f"terminal-engine: ghcr.io/{REPOSITORY}:{tag}", file=sys.stderr)
    print(f"export KIT_VT_PREFIX='{prefix}' KIT_VT_LIBDIR='{libdir}'")


if __name__ == "__main__":
    main()
