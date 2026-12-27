"""Copy the artifacts with the given strong keys, and every object they
reference, from one BuildStream cache directory to another.

Run by os/tools/own-cache inside freedesktop-sdk's bst2 container, which
has BuildStream's protocol buffer modules.

    python3 own-cache.py SRC_CACHE DST_CACHE KEYS_FILE

Build trees, staged sources and build roots are left out: BuildStream does
not need them to reuse an artifact, and they are large. An artifact that
lacks one of the objects it names is left out whole, named in the log and in
incomplete.json beside DST_CACHE. os/tools/build-again's self-test tests
pick().
"""
import json
import os
import shutil
import sys


def obj(digest):
    return os.path.join("cas", "objects", digest.hash[:2], digest.hash[2:])


def pick(refs, keys, has, directory):
    """Which of refs, {path under artifacts/refs: Artifact}, to copy for keys:
    (their paths, the objects they name, {"project/element key": what is
    missing}). A ref that names an object that is not there is never copied,
    and its element is named unless another ref of it is whole.

    Every ref is read: two elements can have one key, and their artifacts
    then name different logs."""
    taken, wanted, whole, broken = [], set(), set(), {}
    for rel, art in sorted(refs.items()):
        if art.strong_key not in keys or not art.build_success:
            continue
        need, gone = set(), []

        def want(digest, what):
            if not digest.hash:
                return False
            need.add(obj(digest))
            if not has(obj(digest)):
                gone.append(f"{what} ({digest.hash[:12]})")
                return False
            return True

        def tree(digest, path):
            if obj(digest) not in need and want(digest, f"folder {path or '/'}"):
                d = directory(obj(digest))
                for f in d.files:
                    want(f.digest, f"file {path}/{f.name}")
                for sub in d.directories:
                    tree(sub.digest, f"{path}/{sub.name}")

        tree(art.files, "")
        want(art.public_data, "public data")
        want(art.low_diversity_meta, "low diversity meta")
        want(art.high_diversity_meta, "high diversity meta")
        for log in art.logs:
            want(log.digest, f"log {log.name}")
        element = (os.path.dirname(rel), art.strong_key)
        if gone:
            broken[element] = gone
        else:
            taken.append(rel)
            wanted |= need
            whole.add(element)
    return taken, wanted, {f"{e} {k}": gone for (e, k), gone in broken.items() if (e, k) not in whole}


def main(src, dst, keys_file):
    from buildstream._protos.buildstream.v2 import artifact_pb2
    from buildstream._protos.build.bazel.remote.execution.v2 import remote_execution_pb2

    with open(keys_file) as f:
        keys = {line.strip() for line in f if line.strip()}

    def parsed(message, path):
        with open(path, "rb") as f:
            message.ParseFromString(f.read())
        return message

    # Every project's refs: the keys decide what is copied.
    refs_root = os.path.join(src, "artifacts", "refs")
    refs = {}
    for dirpath, _, files in os.walk(refs_root):
        for name in files:
            path = os.path.join(dirpath, name)
            refs[os.path.relpath(path, refs_root)] = parsed(artifact_pb2.Artifact(), path)

    taken, wanted, broken = pick(refs, keys, lambda o: os.path.exists(os.path.join(src, o)),
                                 lambda o: parsed(remote_execution_pb2.Directory(), os.path.join(src, o)))
    found = {refs[rel].strong_key for rel in taken}
    total = 0
    for rel in [os.path.join("artifacts", "refs", r) for r in taken] + sorted(wanted):
        s = os.path.join(src, rel)
        t = os.path.join(dst, rel)
        os.makedirs(os.path.dirname(t), exist_ok=True)
        shutil.copy2(s, t)
        total += os.path.getsize(s)
    # To stderr, which base.yml does not cut with `tail`.
    for element, gone in broken.items():
        print(f"::warning title=Incomplete artifact left out::{element}: {len(gone)} missing: {', '.join(gone[:5])}", file=sys.stderr)
    if broken:
        with open(os.path.join(os.path.dirname(dst), "incomplete.json"), "w") as f:
            json.dump(broken, f, indent=1)
    print(f"own-cache: {len(found)} artifacts, {len(taken)} refs, {len(wanted)} objects, "
          f"{total / 1e9:.2f} GB; not found: {len(keys - found)}")


if __name__ == "__main__":
    main(*sys.argv[1:4])
