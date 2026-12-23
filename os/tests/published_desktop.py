#!/usr/bin/env python3
"""Files and its framework as main last published them, taken out of the dev
image in the registry (ghcr.io/rougeos/rouge-dev:latest), so that G8 can start
them beside the image under test's own, on the same machine (T704).

Only the layers that can hold them are fetched: kit/node-host.bst has a layer
of its own, and the small elements of ours share the layers named rouge-NN
(the image's history names them; os/elements/oci/owners.bst). About 32 MB of
the image's 2 GB. Reading needs no account: the image is public.

    published_desktop.py ARCH OUT.tar       ARCH: amd64 or arm64
"""
import hashlib
import io
import json
import re
import sys
import tarfile
import time
import urllib.request

REPO = "rougeos/rouge-dev"
LAYERS = re.compile(r"single:rouge:kit/node-host\.bst$|cut: rouge-\d+$")
# What a start of Files runs that is ours: the framework, the app, the
# command and the unit.
UNIT = "usr/lib/systemd/user/app-com.rougeos.Files.service"
FOLDERS = ("usr/lib/rouge/kit", "usr/lib/rouge/apps/files")
FILES = ("usr/bin/kit-react", UNIT)
COMMIT = "usr/lib/rouge/kit/source-commit"


def fetch(arch, out, tag="latest", timeout=30):
    """Writes the files to the tar `out`. Returns what they are."""
    t0 = time.time()
    url = f"https://ghcr.io/token?scope=repository:{REPO}:pull"
    token = json.load(urllib.request.urlopen(url, timeout=timeout))["token"]

    def get(path):
        r = urllib.request.Request(f"https://ghcr.io/v2/{REPO}/{path}", headers={
            "Authorization": f"Bearer {token}",
            "Accept": "application/vnd.oci.image.index.v1+json, application/vnd.oci.image.manifest.v1+json"})
        return urllib.request.urlopen(r, timeout=timeout).read()

    def blob(digest):
        data = get(f"blobs/{digest}")
        if "sha256:" + hashlib.sha256(data).hexdigest() != digest:
            raise ValueError(f"{digest}: other bytes came")
        return data
    index = json.loads(get(f"manifests/{tag}"))
    man = next(m["digest"] for m in index["manifests"] if m["platform"]["architecture"] == arch)
    man = json.loads(get(f"manifests/{man}"))
    conf = json.loads(blob(man["config"]["digest"]))
    made = [h["created_by"] for h in conf["history"] if not h.get("empty_layer")]
    wanted = [l for l, by in zip(man["layers"], made, strict=True) if LAYERS.search(by)]
    found, commit = set(), None
    with tarfile.open(out, "w") as t:
        for layer in wanted:
            with tarfile.open(fileobj=io.BytesIO(blob(layer["digest"])), mode="r:*") as src:
                for m in src:
                    name = m.name.lstrip("./")
                    if name in FILES or any(name == d or name.startswith(d + "/") for d in FOLDERS):
                        data = src.extractfile(m) if m.isreg() else None
                        if name == COMMIT:
                            commit = data.read().decode().strip()
                            data.seek(0)
                        m.name = name
                        t.addfile(m, data)
                        found.add(name)
    lacks = [n for n in (*FILES, *FOLDERS, COMMIT) if n not in found]
    if lacks:
        raise ValueError(f"not in the layers fetched ({len(wanted)}): {lacks}")
    return {"commit": commit, "version": conf["config"]["Labels"].get("org.opencontainers.image.version"),
            "files": len(found), "fetched_mb": round(sum(l["size"] for l in wanted) / 1e6, 1),
            "seconds": round(time.time() - t0, 1)}


if __name__ == "__main__":
    print(json.dumps(fetch(sys.argv[1], sys.argv[2])))
