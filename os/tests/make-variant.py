#!/usr/bin/env python3
"""Make a variant of an unsigned OCI image layout for the update tests
(os/tests/updates.py), the way a rebuild with one small change would differ:
only the layer that holds the changed file is rewritten; every other layer
keeps its bytes, so its digest is unchanged.

    make-variant.py SRC_LAYOUT DST_LAYOUT [--append PATH TEXT]...
                    [--empty PATH]... [--mkdir PATH MODE]... [--add PATH MODE FILE]...
                    [--put PATH MODE FILE]...
                    [--label KEY=VALUE]...

--append  appends TEXT to an existing regular file, in the topmost layer that
          holds it (its size changes; owner, mode and time stay).
--put     as --add, but a file that is there already is replaced, in the
          layer that holds it (its time stays).
--empty   leaves an existing regular file with nothing in it (owner, mode and
          time stay).
--add     adds a new regular file (MODE in octal), in the top layer, with
          its time taken from the file's parent directory, and the entries of
          the directories above it copied into that layer if it lacks them.
          Missing parent directories are not created: they must exist in the
          image, or be made with --mkdir.
--mkdir   adds a directory (MODE in octal) where the image has none, in the
          top layer, owned by root, with its time taken from its parent
          directory, which must exist in the image or be made by an earlier
          --mkdir.
--label   adds a label to the image config. With no file changes, every
          layer keeps its bytes and only the config and manifest differ: an
          image with the same files, and so the same composefs digest, as
          its source, the way a rebuild that changes nothing in the system
          looks. Layers are not read then, so they may be compressed.

Directory entries are not changed, so directory times stay as built. The
manifest, config and index are rewritten for the new layer digest; the
image's single manifest gets the same ref name. Layers must be uncompressed
tar (our build's layout). Standard library only.
"""
import argparse
import hashlib
import io
import json
import os
import shutil
import tarfile


def blob(layout, digest):
    algo, h = digest.split(":", 1)
    return os.path.join(layout, "blobs", algo, h)


def put_blob(layout, data):
    d = "sha256:" + hashlib.sha256(data).hexdigest()
    with open(blob(layout, d), "wb") as f:
        f.write(data)
    return d, len(data)


def norm(p):
    return p.lstrip("/").removeprefix("./")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("src")
    ap.add_argument("dst")
    ap.add_argument("--append", nargs=2, action="append", default=[], metavar=("PATH", "TEXT"))
    ap.add_argument("--empty", action="append", default=[], metavar="PATH")
    ap.add_argument("--mkdir", nargs=2, action="append", default=[], metavar=("PATH", "MODE"))
    ap.add_argument("--add", nargs=3, action="append", default=[], metavar=("PATH", "MODE", "FILE"))
    ap.add_argument("--put", nargs=3, action="append", default=[], metavar=("PATH", "MODE", "FILE"))
    ap.add_argument("--label", action="append", default=[], metavar="KEY=VALUE")
    a = ap.parse_args()

    shutil.rmtree(a.dst, ignore_errors=True)
    os.makedirs(os.path.join(a.dst, "blobs", "sha256"))
    shutil.copy(os.path.join(a.src, "oci-layout"), a.dst)
    for name in os.listdir(os.path.join(a.src, "blobs", "sha256")):
        s = os.path.join(a.src, "blobs", "sha256", name)
        d = os.path.join(a.dst, "blobs", "sha256", name)
        try:
            os.link(s, d)
        except OSError:
            shutil.copy(s, d)

    index = json.load(open(os.path.join(a.src, "index.json")))
    assert len(index["manifests"]) == 1, "one image per layout"
    mdesc = index["manifests"][0]
    manifest = json.load(open(blob(a.src, mdesc["digest"])))
    config = json.load(open(blob(a.src, manifest["config"]["digest"])))
    layers = manifest["layers"]

    # Which layer holds each path (the topmost one wins).
    where, dirs = {}, {}
    for i, l in enumerate(layers if a.append or a.empty or a.add or a.put or a.mkdir else []):
        with tarfile.open(blob(a.src, l["digest"]), "r:") as t:
            for m in t:
                where[norm(m.name)] = i
                if m.isdir():
                    dirs[norm(m.name)] = m
    edits = {}  # layer index -> {path: ("append", text) | ("add", mode, data)}
    for path, text in a.append:
        p = norm(path)
        if p not in where:
            raise SystemExit(f"{path}: not in the image")
        edits.setdefault(where[p], {})[p] = ("append", text.encode())
    for path in a.empty:
        p = norm(path)
        if p not in where:
            raise SystemExit(f"{path}: not in the image")
        edits.setdefault(where[p], {})[p] = ("empty",)
    top = len(layers) - 1
    for path, mode in a.mkdir:
        p = norm(path)
        if p in dirs:
            continue  # there already: left as it is
        if p in where:
            raise SystemExit(f"{path}: already in the image")
        if os.path.dirname(p) not in dirs:
            raise SystemExit(f"{path}: parent directory missing")
        ti = tarfile.TarInfo(p)
        ti.type, ti.mode, ti.uid, ti.gid = tarfile.DIRTYPE, int(mode, 8), 0, 0
        ti.mtime = int(dirs[os.path.dirname(p)].mtime)
        dirs[p] = ti
        edits.setdefault(top, {})[p] = ("mkdir",)
    for path, mode, src in a.add:
        p = norm(path)
        if p in where:
            raise SystemExit(f"{path}: already in the image")
        if os.path.dirname(p) not in dirs:
            raise SystemExit(f"{path}: parent directory missing")
        edits.setdefault(top, {})[p] = ("add", int(mode, 8), open(src, "rb").read())

    for path, mode, src in a.put:
        p = norm(path)
        data = open(src, "rb").read()
        if p in where:
            edits.setdefault(where[p], {})[p] = ("replace", data)
        elif os.path.dirname(p) not in dirs:
            raise SystemExit(f"{path}: parent directory missing")
        else:
            edits.setdefault(top, {})[p] = ("add", int(mode, 8), data)

    for i, changes in sorted(edits.items()):
        src = blob(a.src, layers[i]["digest"])
        tmp = os.path.join(a.dst, "blobs", "sha256", "layer.tmp")
        done = set()
        with tarfile.open(src, "r:") as tin, open(tmp, "wb") as fout:
            tout = tarfile.open(fileobj=fout, mode="w:", format=tarfile.PAX_FORMAT)
            present = set()
            for m in tin:
                p = norm(m.name)
                present.add(p)
                if m.isreg() and p in changes and changes[p][0] in ("append", "empty", "replace"):
                    kind = changes[p][0]
                    data = b"" if kind == "empty" else changes[p][1]
                    if kind == "append":
                        data = tin.extractfile(m).read() + data
                    m.size = len(data)
                    m.pax_headers = {k: v for k, v in m.pax_headers.items() if not k.startswith("freedesktopsdk.")}
                    tout.addfile(m, io.BytesIO(data))
                    done.add(p)
                elif m.isreg():
                    tout.addfile(m, tin.extractfile(m))
                else:
                    tout.addfile(m)
            for p, ch in sorted(changes.items()):
                if ch[0] not in ("add", "mkdir"):
                    continue
                # Every directory above it, as the image has it, if this
                # layer does not hold it: otherwise container storage makes
                # the directory with the current time when it unpacks the
                # layer, and the mounted root differs from what bootc
                # imports (updates run in base run 49507858291).
                parts = p.split("/")
                for k in range(1, len(parts) + (ch[0] == "mkdir")):
                    d = "/".join(parts[:k])
                    if d not in present:
                        tout.addfile(dirs[d])
                        present.add(d)
                if ch[0] == "mkdir":
                    done.add(p)
                    continue
                parent = dirs[os.path.dirname(p)]
                ti = tarfile.TarInfo(p)
                ti.mode, ti.uid, ti.gid, ti.mtime = ch[1], 0, 0, int(parent.mtime)
                ti.size = len(ch[2])
                tout.addfile(ti, io.BytesIO(ch[2]))
                done.add(p)
            tout.close()
        missing = set(changes) - done
        if missing:
            raise SystemExit(f"not changed: {sorted(missing)}")
        h = hashlib.sha256()
        with open(tmp, "rb") as f:
            while c := f.read(1 << 20):
                h.update(c)
        d = "sha256:" + h.hexdigest()
        os.replace(tmp, blob(a.dst, d))
        old = layers[i]["digest"]
        layers[i] = dict(layers[i], digest=d, size=os.path.getsize(blob(a.dst, d)))
        config["rootfs"]["diff_ids"][i] = d
        if all(l["digest"] != old for l in layers):
            os.unlink(blob(a.dst, old))
        print(f"layer {i}: {old} -> {d}")

    for kv in a.label:
        k, v = kv.split("=", 1)
        c = config["config"] = config.get("config") or {}
        c["Labels"] = dict(c.get("Labels") or {}, **{k: v})
        print(f"label {k}={v}")

    cd, cs = put_blob(a.dst, json.dumps(config).encode())
    manifest["config"] = dict(manifest["config"], digest=cd, size=cs)
    md, ms = put_blob(a.dst, json.dumps(manifest).encode())
    index["manifests"][0] = dict(mdesc, digest=md, size=ms)
    json.dump(index, open(os.path.join(a.dst, "index.json"), "w"))
    print(f"manifest: {md}")


if __name__ == "__main__":
    main()
