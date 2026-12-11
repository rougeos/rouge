#!/usr/bin/python3
"""Compare two OCI image layouts file by file and byte by byte.

Usage: compare-layers.py OCI_DIR_A OCI_DIR_B OUT_DIR

Both inputs are OCI image layout directories holding one image each
(podman save --format oci-dir --uncompressed). Writes:
  OUT_DIR/summary.txt       counts, digests, and the list of differing paths
  OUT_DIR/differences.tsv   one line per differing path: category, layer, path, detail
  OUT_DIR/files/{a,b}/...   both versions of every file whose bytes differ,
                            for diffoscope

Layers are compared by position. A layer whose digest is identical in both
images is skipped. Within a differing layer every tar entry is compared on
content (SHA-256), type, mode, owner, mtime, link target, extended attributes
and position in the archive.
"""

import hashlib
import json
import os
import sys
import tarfile

FIELDS = ("type", "mode", "uid", "gid", "uname", "gname", "mtime", "linkname", "size")


def blob(layout, digest):
    algo, hexd = digest.split(":")
    return os.path.join(layout, "blobs", algo, hexd)


def load(layout):
    with open(os.path.join(layout, "index.json")) as f:
        index = json.load(f)
    mdesc = index["manifests"][0]
    with open(blob(layout, mdesc["digest"])) as f:
        manifest = json.load(f)
    with open(blob(layout, manifest["config"]["digest"])) as f:
        config = json.load(f)
    return mdesc["digest"], manifest, config


def entries(path):
    out = {}
    with tarfile.open(path, "r:") as tar:
        for pos, m in enumerate(tar):
            rec = {f: getattr(m, f) for f in FIELDS}
            rec["type"] = m.type.decode() if isinstance(m.type, bytes) else m.type
            rec["xattrs"] = {k: v for k, v in sorted(m.pax_headers.items())
                             if k.startswith("SCHILY.xattr.")}
            rec["pos"] = pos
            if m.isfile():
                h = hashlib.sha256()
                f = tar.extractfile(m)
                while chunk := f.read(1 << 20):
                    h.update(chunk)
                rec["sha256"] = h.hexdigest()
            out[m.name] = rec
    return out


def extract(path, names, dest_root):
    """Write the named regular files from a layer tar under dest_root."""
    with tarfile.open(path, "r:") as tar:
        for m in tar:
            if m.name in names and m.isfile():
                dest = os.path.join(dest_root, m.name.lstrip("/"))
                os.makedirs(os.path.dirname(dest), exist_ok=True)
                with open(dest, "wb") as f:
                    f.write(tar.extractfile(m).read())


def main():
    a_dir, b_dir, out_dir = sys.argv[1:4]
    os.makedirs(out_dir, exist_ok=True)
    a_mdig, a_man, a_cfg = load(a_dir)
    b_mdig, b_man, b_cfg = load(b_dir)
    a_ids, b_ids = a_cfg["rootfs"]["diff_ids"], b_cfg["rootfs"]["diff_ids"]

    lines = []
    rows = []
    lines.append(f"manifest digest (uncompressed layout): A {a_mdig}")
    lines.append(f"                                       B {b_mdig}")
    lines.append(f"config digest: A {a_man['config']['digest']}")
    lines.append(f"               B {b_man['config']['digest']}")
    lines.append(f"layers: A {len(a_ids)}, B {len(b_ids)}")

    # Config differences, ignoring the layer list (compared below).
    a_c = dict(a_cfg); b_c = dict(b_cfg)
    a_c.pop("rootfs", None); b_c.pop("rootfs", None)
    for key in sorted(set(a_c) | set(b_c)):
        if a_c.get(key) != b_c.get(key):
            rows.append(("config", "-", key, "image config field differs"))

    same_layers = 0
    for i, (la, lb) in enumerate(zip(a_ids, b_ids)):
        if la == lb:
            same_layers += 1
            continue
        lines.append(f"layer {i} differs: A {la} B {lb}")
        pa = blob(a_dir, a_man["layers"][i]["digest"])
        pb = blob(b_dir, b_man["layers"][i]["digest"])
        ea, eb = entries(pa), entries(pb)
        content_names = set()
        for name in sorted(set(ea) | set(eb)):
            ra, rb = ea.get(name), eb.get(name)
            if ra is None or rb is None:
                rows.append(("only-in-" + ("b" if ra is None else "a"), i, name, ""))
                continue
            if ra.get("sha256") != rb.get("sha256"):
                rows.append(("content", i, name, f"size {ra['size']} vs {rb['size']}"))
                content_names.add(name)
            meta = [f for f in FIELDS + ("xattrs",) if f != "size" and ra[f] != rb[f]]
            if meta:
                detail = "; ".join(f"{f}: {ra[f]!r} vs {rb[f]!r}" for f in meta)
                rows.append(("metadata", i, name, detail))
            if ra["pos"] != rb["pos"] and not meta and ra.get("sha256") == rb.get("sha256"):
                rows.append(("order", i, name, f"tar position {ra['pos']} vs {rb['pos']}"))
        if content_names:
            extract(pa, content_names, os.path.join(out_dir, "files", "a"))
            extract(pb, content_names, os.path.join(out_dir, "files", "b"))

    lines.append(f"identical layers: {same_layers} of {len(a_ids)}")
    cats = {}
    for r in rows:
        cats[r[0]] = cats.get(r[0], 0) + 1
    lines.append("differences by category: " + (", ".join(f"{k} {v}" for k, v in sorted(cats.items())) or "none"))
    lines.append("")
    lines.append("differing paths (category, layer, path, detail):")
    for r in rows:
        lines.append("  " + "\t".join(str(x) for x in r))
    with open(os.path.join(out_dir, "differences.tsv"), "w") as f:
        for r in rows:
            f.write("\t".join(str(x) for x in r) + "\n")
    with open(os.path.join(out_dir, "summary.txt"), "w") as f:
        f.write("\n".join(lines) + "\n")
    print("\n".join(lines))
    return 0 if not rows and a_mdig == b_mdig else 1


if __name__ == "__main__":
    sys.exit(main())
