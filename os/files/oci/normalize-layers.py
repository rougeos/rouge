#!/usr/bin/env python3
"""Rewrite the layers of an OCI image layout so that bootc's composefs
backend can import them.

freedesktop-sdk's build-oci writes each regular file with a custom PAX
record (freedesktopsdk.checksum.sha256), and names entries "./path" under a
"." root entry. bootc 1.17.6 (composefs-rs 0.10.0) fails to import such a
layer with "Unexpected EOF in splitstream", while the same files written by
podman import fine. This rewrites each layer with plain names and without
the custom PAX records, keeping ownership, modes, mtimes, links and
extended attributes, then updates the manifest, config and index.

Usage: normalize-layers.py LAYOUT_DIR [--keep-checksum] [--keep-dot-names]
(the --keep flags turn off one change each, to find which one matters)
Layers must be uncompressed (build-oci with gzip: disabled).
"""
import hashlib
import json
import os
import sys
import tarfile

CUSTOM_PAX_PREFIX = "freedesktopsdk."


def blob_path(layout, digest):
    algo, hexd = digest.split(":", 1)
    return os.path.join(layout, "blobs", algo, hexd)


def write_blob(layout, data):
    digest = "sha256:" + hashlib.sha256(data).hexdigest()
    with open(blob_path(layout, digest), "wb") as f:
        f.write(data)
    return digest, len(data)


def strip_dot(name):
    while name.startswith("./"):
        name = name[2:]
    return name


def rewrite_layer(src, dst, keep_checksum, keep_dot):
    sha = hashlib.sha256()

    class Hashing:
        def __init__(self, f):
            self.f = f

        def write(self, b):
            sha.update(b)
            return self.f.write(b)

    with open(src, "rb") as fin, open(dst, "wb") as fout:
        tin = tarfile.open(fileobj=fin, mode="r:")
        tout = tarfile.open(fileobj=Hashing(fout), mode="w:", format=tarfile.PAX_FORMAT)
        for member in tin:
            if not keep_dot:
                if member.name in (".", "./"):
                    continue
                member.name = strip_dot(member.name)
                if member.islnk():
                    member.linkname = strip_dot(member.linkname)
            if not keep_checksum:
                member.pax_headers = {
                    k: v for k, v in member.pax_headers.items()
                    if not k.startswith(CUSTOM_PAX_PREFIX)
                }
            if member.isreg():
                tout.addfile(member, tin.extractfile(member))
            else:
                tout.addfile(member)
        tout.close()
        tin.close()
    return "sha256:" + sha.hexdigest(), os.path.getsize(dst)


def main():
    layout = sys.argv[1]
    keep_checksum = "--keep-checksum" in sys.argv
    keep_dot = "--keep-dot-names" in sys.argv
    index_file = os.path.join(layout, "index.json")
    with open(index_file) as f:
        index = json.load(f)
    old_blobs = set()
    for mdesc in index["manifests"]:
        with open(blob_path(layout, mdesc["digest"])) as f:
            manifest = json.load(f)
        with open(blob_path(layout, manifest["config"]["digest"])) as f:
            config = json.load(f)
        old_blobs.update([mdesc["digest"], manifest["config"]["digest"]])
        for i, ldesc in enumerate(manifest["layers"]):
            if ldesc["mediaType"] != "application/vnd.oci.image.layer.v1.tar":
                raise SystemExit(f"unsupported layer media type {ldesc['mediaType']}")
            src = blob_path(layout, ldesc["digest"])
            tmp = os.path.join(layout, "blobs", "sha256", "new-layer.tmp")
            digest, size = rewrite_layer(src, tmp, keep_checksum, keep_dot)
            os.rename(tmp, blob_path(layout, digest))
            old_blobs.add(ldesc["digest"])
            old_blobs.discard(digest)
            ldesc["digest"], ldesc["size"] = digest, size
            config["rootfs"]["diff_ids"][i] = digest
            print(f"layer {i}: {digest} ({size} bytes)")
        cdigest, csize = write_blob(layout, json.dumps(config).encode())
        manifest["config"]["digest"], manifest["config"]["size"] = cdigest, csize
        mdigest, msize = write_blob(layout, json.dumps(manifest).encode())
        mdesc["digest"], mdesc["size"] = mdigest, msize
        old_blobs.difference_update([cdigest, mdigest])
        print(f"manifest: {mdigest}")
    with open(index_file, "w") as f:
        json.dump(index, f)
    for digest in old_blobs:
        os.unlink(blob_path(layout, digest))


if __name__ == "__main__":
    main()
