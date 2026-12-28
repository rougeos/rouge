#!/usr/bin/env python3
"""Rewrite the layers of an OCI image layout so that bootc's composefs
backend can import them.

A workaround for an upstream bug, reported as
https://gitlab.com/freedesktop-sdk/freedesktop-sdk/-/issues/2141 ("build-oci
writes layer tars without the end-of-archive marker"). Remove this file, and
its call in os/include/oci-image.yml, once a freedesktop-sdk release we pin
contains the fix.

freedesktop-sdk's build-oci (26.08.6, oci_builder/image_builder.py,
build_layer) hashes and copies the layer tar before the tarfile object is
closed, so the blob lacks tar's end-of-archive marker (two zero blocks).
podman tolerates that; bootc 1.17.6 (composefs-rs 0.10.0) fails with
"Unexpected EOF in splitstream". Rewriting the layer with Python's tarfile
writes a complete archive. While at it, it drops the "." root entry, the
"./" name prefixes and the custom freedesktopsdk.* PAX records (each of
those changes alone was tested and is not needed for the fix). Ownership,
modes, mtimes, links and extended attributes (file capabilities included)
are kept. The manifest, config and index are updated to the new digests.

--dates ROOT LIST is not about that bug and outlives it: build-oci writes
SOURCE_DATE_EPOCH on every entry, and with this option the folders and files
named in LIST, as content-dates.py prints it for the tree at ROOT, get their
dates (font folders and GStreamer plugins: tasks T1147, T1157).

A hard link's entry carries its target's time. The two names are one file, but
whoever unpacks a layer sets the link's own time on it, while the composefs
import takes the target's: with two times, the two readings of an image
differ, and the sealed image is refused (the app installation's plugins, links
to dated ones: task T515).

Usage: normalize-layers.py LAYOUT_DIR [--keep-checksum] [--keep-dot-names]
                           [--dates ROOT LIST]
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


def read_dates(root, listing):
    """{name in the layer: date} of the "date path" lines in listing."""
    with open(listing) as f:
        return {os.path.relpath(path, root): int(date)
                for date, path in (line.rstrip("\n").split(" ", 1) for line in f)}


def rewrite_layer(src, dst, keep_checksum, keep_dot, dates):
    with open(src, "rb") as fin, open(dst, "wb") as fout:
        tin = tarfile.open(fileobj=fin, mode="r:")
        tout = tarfile.open(fileobj=fout, mode="w:", format=tarfile.PAX_FORMAT)
        times = {}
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
            if member.isdir() or member.isreg():
                member.mtime = dates.pop(strip_dot(member.name), member.mtime)
                times[member.name] = member.mtime
            elif member.islnk():
                # A KeyError, which stops the build, for a target that is not in this layer.
                member.mtime = times[member.linkname]
            if member.isreg():
                tout.addfile(member, tin.extractfile(member))
            else:
                tout.addfile(member)
        tout.close()
        tin.close()
    sha = hashlib.sha256()
    with open(dst, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            sha.update(chunk)
    return "sha256:" + sha.hexdigest(), os.path.getsize(dst)


def main():
    layout = sys.argv[1]
    keep_checksum = "--keep-checksum" in sys.argv
    keep_dot = "--keep-dot-names" in sys.argv
    dates = {}
    if "--dates" in sys.argv:
        at = sys.argv.index("--dates")
        dates = read_dates(*sys.argv[at + 1:at + 3])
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
        if dates and len(manifest["layers"]) != 1:
            raise SystemExit("--dates takes an image of one layer")
        for i, ldesc in enumerate(manifest["layers"]):
            if ldesc["mediaType"] != "application/vnd.oci.image.layer.v1.tar":
                raise SystemExit(f"unsupported layer media type {ldesc['mediaType']}")
            src = blob_path(layout, ldesc["digest"])
            tmp = os.path.join(layout, "blobs", "sha256", "new-layer.tmp")
            digest, size = rewrite_layer(src, tmp, keep_checksum, keep_dot, dates)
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
    if dates:
        raise SystemExit(f"paths with a date, and in no layer: {sorted(dates)}")
    with open(index_file, "w") as f:
        json.dump(index, f)
    for digest in old_blobs:
        os.unlink(blob_path(layout, digest))


if __name__ == "__main__":
    main()
