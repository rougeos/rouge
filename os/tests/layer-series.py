#!/usr/bin/env python3
"""What a machine would download between consecutive builds (spec 29).

For a series of one-layer TEST images built from consecutive commits, each
with its file owners (oci/test/owners.bst), cut every image three ways and
measure, for each step, the layers a machine holding the previous image
would fetch:

  single    the image as built before layering: one layer
  layerkeep layerkeep (os/layerkeep), as the image build runs it
  chunkah   chunkah with ownership written as user.component attributes,
            as Dakota does (optional; github.com/coreos/chunkah), with
            the same layer budget

and what the changed files alone would need: every entry whose content or
metadata differs, or that is new, in one tar, compressed. Sizes are gzip
level 6 (what registries are pushed with by default); the sealed UKI,
about 66 MB on every update, is not in these images and comes on top.

  layer-series.py --states DIR --chain s1,s2,... [--bump OLD,NEW]
                  --layerkeep BIN --config FILE [--chunkah BIN]
                  [--max-layers N] --out DIR

DIR/<state>/ holds rouge-test.oci.tar.zst and owners.json.zst.
"""
import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tarfile

WORK = "/var/tmp/series"


def sh(*a, **kw):
    return subprocess.run(a, check=True, **kw)


def gz_size(path):
    p = subprocess.run(f"pigz -6 -c < '{path}' | wc -c", shell=True, check=True, capture_output=True, text=True)
    return int(p.stdout.strip())


def layout_layers(d):
    idx = json.load(open(os.path.join(d, "index.json")))
    m = json.load(open(os.path.join(d, "blobs/sha256", idx["manifests"][0]["digest"].split(":")[1])))
    cfg = json.load(open(os.path.join(d, "blobs/sha256", m["config"]["digest"].split(":")[1])))
    out = []
    for l, diff in zip(m["layers"], cfg["rootfs"]["diff_ids"]):
        out.append({"diff": diff, "path": os.path.join(d, "blobs/sha256", l["digest"].split(":")[1]),
                    "size": l["size"], "id": l.get("annotations", {}).get("dev.layerkeep.layer", "")})
    return out


def with_gz(layers):
    for l in layers:
        l["gz"] = gz_size(l["path"])
    return layers


def signatures(layer_tar):
    """path -> signature of everything composefs keeps about the entry."""
    sigs = {}
    with tarfile.open(layer_tar, "r:") as t:
        for m in t:
            h = ""
            if m.isreg():
                h = hashlib.sha256(t.extractfile(m).read()).hexdigest()
            x = sorted((k, v) for k, v in m.pax_headers.items() if k.startswith("SCHILY.xattr."))
            sigs[m.name.lstrip("./")] = (m.type, m.mode, m.uid, m.gid, int(m.mtime), m.linkname, h, repr(x))
    return sigs


def changed_bytes(layer_tar, prev_sigs, cur_sigs, out_tar):
    changed = {p for p, s in cur_sigs.items() if prev_sigs.get(p) != s}
    removed = len(set(prev_sigs) - set(cur_sigs))
    with tarfile.open(layer_tar, "r:") as t, tarfile.open(out_tar, "w:", format=tarfile.PAX_FORMAT) as o:
        for m in t:
            if m.name.lstrip("./") in changed:
                o.addfile(m, t.extractfile(m) if m.isreg() else None)
    gz = gz_size(out_tar)
    os.unlink(out_tar)
    return {"entries": len(changed), "removed": removed, "gz": gz, "paths": sorted(changed)[:40]}


def set_components(rootfs, owners):
    """Dakota's way: each regular file gets user.component = its element;
    files no element installed, or changed after install, 'integration'."""
    n = 0
    for dirpath, dirs, files in os.walk(rootfs):
        for f in files:
            full = os.path.join(dirpath, f)
            if os.path.islink(full) or not os.path.isfile(full):
                continue
            rel = os.path.relpath(full, rootfs)
            o = owners.get(rel)
            comp = "integration"
            if o is not None and o[1].startswith("f:"):
                with open(full, "rb") as fh:
                    if "f:" + hashlib.file_digest(fh, "sha256").hexdigest() == o[1]:
                        comp = o[0]
            os.setxattr(full, "user.component", comp.encode(), follow_symlinks=False)
            n += 1
    return n


class State:
    def __init__(self, a, name):
        self.a, self.name = a, name
        self.dir = os.path.join(WORK, name)

    def unpack(self):
        shutil.rmtree(self.dir, ignore_errors=True)
        os.makedirs(self.dir + "/oci")
        src = os.path.join(self.a.states, self.name)
        sh("sh", "-c", f"zstd -d -c '{src}/rouge-test.oci.tar.zst' | tar -C '{self.dir}/oci' -xf -")
        sh("sh", "-c", f"zstd -d -c '{src}/owners.json.zst' > '{self.dir}/owners.json'")
        shutil.rmtree(self.dir + "/oci/layerkeep", ignore_errors=True)
        self.single = layout_layers(self.dir + "/oci")
        assert len(self.single) == 1, "the series takes one-layer images"
        self.layer_tar = self.single[0]["path"]

    def cut(self):
        d = f"{self.dir}/layerkeep"
        sh("cp", "-al", self.dir + "/oci", d)
        sh(self.a.layerkeep, "cut", "--layout", d, "--owners", self.dir + "/owners.json", "--config", self.a.config,
           "--plan-out", f"{self.dir}/plan.json", "--report", f"{self.dir}/report.json", stderr=subprocess.DEVNULL)
        return with_gz(layout_layers(d))

    def chunk(self):
        root = self.dir + "/rootfs"
        os.makedirs(root)
        sh("tar", "--xattrs", "--xattrs-include=*", "--numeric-owner", "-xpf", self.layer_tar, "-C", root)
        owners = json.load(open(self.dir + "/owners.json"))
        omap = {f[0]: (owners["elements"][f[1]], f[2]) for f in owners["files"]}
        set_components(root, omap)
        sde = str(int(os.stat(os.path.join(root, "usr/lib/os-release"), follow_symlinks=False).st_mtime))
        out = self.dir + "/chunkah"
        sh(self.a.chunkah, "build", "--rootfs", root, "--max-layers", str(self.a.max_layers), "-o", "oci:" + out,
           env={**os.environ, "SOURCE_DATE_EPOCH": sde}, stdout=subprocess.DEVNULL)
        shutil.rmtree(root)
        return with_gz(layout_layers(out))


def fetch(prev, cur):
    have = {l["diff"] for l in prev}
    need = [l for l in cur if l["diff"] not in have]
    return {"layers": len(need), "of": len(cur), "bytes": sum(l["size"] for l in need),
            "gz": sum(l["gz"] for l in need), "image_gz": sum(l["gz"] for l in cur),
            "ids": [l["id"] for l in need][:20]}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--states", required=True)
    ap.add_argument("--chain", required=True)
    ap.add_argument("--bump")
    ap.add_argument("--layerkeep", required=True)
    ap.add_argument("--config", required=True)
    ap.add_argument("--chunkah")
    ap.add_argument("--max-layers", type=int, default=100)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    chain = a.chain.split(",")
    results = {"states": {}, "steps": []}
    kinds = ("single", "layerkeep", "chunkah")

    def process(name, tag):
        s = State(a, name)
        s.unpack()
        r = {"single": with_gz(s.single), "layerkeep": s.cut()}
        if a.chunkah:
            r["chunkah"] = s.chunk()
        r["sigs"] = signatures(s.layer_tar)
        r["layer_tar"] = s.layer_tar
        shutil.copy(f"{s.dir}/plan.json", os.path.join(a.out, f"plan-{tag}.json"))
        shutil.copy(f"{s.dir}/report.json", os.path.join(a.out, f"report-{tag}.json"))
        results["states"][tag] = {k: {"layers": len(r[k]), "bytes": sum(l["size"] for l in r[k]), "gz": sum(l["gz"] for l in r[k]),
                                      "largest_gz": sorted((l["gz"] for l in r[k]), reverse=True)[:5]}
                                  for k in kinds if k in r}
        return s, r

    def step(label, p, c):
        st = {"step": label}
        for k in kinds:
            if k in c:
                st[k] = fetch(p[k], c[k])
        st["changed_files"] = changed_bytes(c["layer_tar"], p["sigs"], c["sigs"], WORK + "/changed.tar")
        print(json.dumps({k: (v if k == "step" else {x: v[x] for x in v if x not in ("ids", "paths")}) for k, v in st.items()}), flush=True)
        results["steps"].append(st)
        json.dump(results, open(os.path.join(a.out, "series.json"), "w"), indent=1)

    pairs = [(chain[i - 1], chain[i], f"{chain[i - 1]} -> {chain[i]}") for i in range(1, len(chain))]
    if a.bump:
        old, new = a.bump.split(",")
        pairs.append((old, new, f"freedesktop-sdk bump: {old} -> {new}"))
    prev = None
    for o, n, label in pairs:
        if prev is None or prev[0] != o:
            if prev:
                shutil.rmtree(prev[1].dir)
            prev = (o, *process(o, o))
        cur = (n, *process(n, n if not label.startswith("freedesktop") else "bump-" + n))
        step(label, prev[2], cur[2])
        shutil.rmtree(prev[1].dir)
        prev = cur
    json.dump(results, open(os.path.join(a.out, "series.json"), "w"), indent=1)


if __name__ == "__main__":
    sys.exit(main())
