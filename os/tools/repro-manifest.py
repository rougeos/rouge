#!/usr/bin/env python3
"""List every file of a directory or a tar archive with its type, mode,
owner, size, modification time, extended attributes and SHA-256, one line
per entry, sorted, so that two builds can be compared with diff.

    repro-manifest.py PATH [PREFIX]          # directory or .tar
    repro-manifest.py --oci OCI_LAYOUT_DIR   # every layer of an OCI layout

For an OCI layout, the manifest, config and index digests are listed first.
"""
import hashlib
import json
import os
import stat
import sys
import tarfile


def h(data):
    return hashlib.sha256(data).hexdigest()


def hfile(path):
    d = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            d.update(chunk)
    return d.hexdigest()


def from_dir(root, prefix=""):
    out = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames.sort()
        for name in sorted(dirnames + filenames):
            p = os.path.join(dirpath, name)
            rel = prefix + os.path.relpath(p, root)
            st = os.lstat(p)
            try:
                xa = ",".join(sorted(f"{k}={h(os.getxattr(p, k, follow_symlinks=False))[:12]}"
                                     for k in os.listxattr(p, follow_symlinks=False)))
            except OSError:
                xa = ""
            if stat.S_ISLNK(st.st_mode):
                kind, digest = "l", h(os.readlink(p).encode())
            elif stat.S_ISDIR(st.st_mode):
                kind, digest = "d", "-"
            elif stat.S_ISREG(st.st_mode):
                kind, digest = "f", hfile(p)
            else:
                kind, digest = "o", "-"
            out.append(f"{rel} {kind} {stat.S_IMODE(st.st_mode):o} {st.st_size if kind == 'f' else 0} "
                       f"mtime={int(st.st_mtime)} {digest} {xa}")
    return out


def from_tar(path_or_obj, prefix=""):
    out = []
    tf = tarfile.open(fileobj=path_or_obj, mode="r|*") if hasattr(path_or_obj, "read") \
        else tarfile.open(path_or_obj, mode="r|*")
    for m in tf:
        kind = "f" if m.isreg() else "d" if m.isdir() else "l" if m.issym() else "h" if m.islnk() else "o"
        if kind == "f":
            digest = h(tf.extractfile(m).read())
        elif kind in ("l", "h"):
            digest = "->" + m.linkname
        else:
            digest = "-"
        pax = ",".join(sorted(f"{k}={h(v.encode('utf-8', 'surrogateescape'))[:12]}"
                              for k, v in m.pax_headers.items()))
        out.append(f"{prefix}{m.name.lstrip('./')} {kind} {m.mode:o} {m.size if kind == 'f' else 0} "
                   f"mtime={int(m.mtime)} uid={m.uid} gid={m.gid} {digest} {pax}")
    return sorted(out)


def from_oci(layout):
    out = []
    index = json.load(open(os.path.join(layout, "index.json")))
    out.append(f"# index.json {hfile(os.path.join(layout, 'index.json'))}")
    for desc in index["manifests"]:
        mpath = os.path.join(layout, "blobs", *desc["digest"].split(":"))
        manifest = json.load(open(mpath))
        out.append(f"# manifest {desc['digest']}")
        out.append(f"# config {manifest['config']['digest']}")
        for i, layer in enumerate(manifest["layers"]):
            out.append(f"# layer{i} {layer['digest']} {layer['size']}")
            lpath = os.path.join(layout, "blobs", *layer["digest"].split(":"))
            out.extend(from_tar(lpath, prefix=f"layer{i}:"))
    return out


if __name__ == "__main__":
    if sys.argv[1] == "--oci":
        lines = from_oci(sys.argv[2])
    elif os.path.isdir(sys.argv[1]):
        lines = from_dir(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "")
    else:
        lines = from_tar(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "")
    sys.stdout.write("\n".join(lines) + "\n")
