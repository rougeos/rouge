"""Copy the artifacts with the given strong keys, and every object they
reference, from one BuildStream cache directory to another.

Run by os/tools/own-cache inside freedesktop-sdk's bst2 container, which
has BuildStream's protocol buffer modules.

    python3 own-cache.py SRC_CACHE DST_CACHE KEYS_FILE

Build trees, staged sources and build roots are left out: BuildStream does
not need them to reuse an artifact, and they are large.
"""
import os
import shutil
import sys

from buildstream._protos.buildstream.v2 import artifact_pb2
from buildstream._protos.build.bazel.remote.execution.v2 import remote_execution_pb2

src, dst, keys_file = sys.argv[1:4]
keys = {line.strip() for line in open(keys_file) if line.strip()}


def obj(digest):
    return os.path.join("cas", "objects", digest.hash[:2], digest.hash[2:])


wanted = set()


def blob(digest):
    if digest.hash:
        wanted.add(obj(digest))


def tree(digest):
    if not digest.hash or obj(digest) in wanted:
        return
    blob(digest)
    d = remote_execution_pb2.Directory()
    with open(os.path.join(src, obj(digest)), "rb") as f:
        d.ParseFromString(f.read())
    for f in d.files:
        blob(f.digest)
    for sub in d.directories:
        tree(sub.digest)


# Every project's refs: the keys decide what is copied.
refs_root = os.path.join("artifacts", "refs")
refs = []
found = set()
for dirpath, _, files in os.walk(os.path.join(src, refs_root)):
    for name in files:
        path = os.path.join(dirpath, name)
        art = artifact_pb2.Artifact()
        with open(path, "rb") as f:
            art.ParseFromString(f.read())
        if art.strong_key not in keys or not art.build_success:
            continue
        refs.append(os.path.relpath(path, src))
        if art.strong_key in found:
            continue
        found.add(art.strong_key)
        tree(art.files)
        for d in (art.public_data, art.low_diversity_meta, art.high_diversity_meta):
            blob(d)
        for log in art.logs:
            blob(log.digest)

missing = keys - found
total = 0
for rel in refs + sorted(wanted):
    s = os.path.join(src, rel)
    t = os.path.join(dst, rel)
    os.makedirs(os.path.dirname(t), exist_ok=True)
    shutil.copy2(s, t)
    total += os.path.getsize(s)
print(f"own-cache: {len(found)} artifacts, {len(refs)} refs, {len(wanted)} objects, "
      f"{total / 1e9:.2f} GB; not found: {len(missing)}")
