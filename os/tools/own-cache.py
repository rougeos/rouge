"""Copy the artifacts with the given strong keys, and every object they
reference, from one BuildStream cache directory to another.

Run by os/tools/own-cache inside freedesktop-sdk's bst2 container, which
has BuildStream's protocol buffer modules.

    python3 own-cache.py SRC_CACHE DST_CACHE KEYS_FILE

Build trees, staged sources and build roots are left out: BuildStream does
not need them to reuse an artifact, and they are large. An artifact that
lacks one of the objects it names is left out whole, named in the log and in
incomplete.json beside DST_CACHE. Exits 3 when not every key asked for was
copied whole. os/tools/build-again's self-test tests pick() and left_out().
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


def left_out(keys, found, broken):
    """The exit status: 0 when every key asked for was copied whole, else 3."""
    return 3 if broken or keys - found else 0


def sizes(src, taken, refs, directory):
    """[(bytes, of which under /usr/lib/debug, element)], largest first: what
    each artifact's files are, unpacked, whether or not others share them."""
    out = []
    for rel in taken:
        total = debug = 0
        todo = [(refs[rel].files, "")]
        while todo:
            digest, path = todo.pop()
            if not digest.hash:
                continue
            d = directory(obj(digest))
            for f in d.files:
                total += f.digest.size_bytes
                if path.startswith("/usr/lib/debug"):
                    debug += f.digest.size_bytes
            todo += [(sub.digest, f"{path}/{sub.name}") for sub in d.directories]
        out.append((total, debug, os.path.dirname(rel)))
    return sorted(set(out), reverse=True)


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

    def directory(o):
        return parsed(remote_execution_pb2.Directory(), os.path.join(src, o))

    taken, wanted, broken = pick(refs, keys, lambda o: os.path.exists(os.path.join(src, o)), directory)
    found = {refs[rel].strong_key for rel in taken}
    total = 0
    for rel in [os.path.join("artifacts", "refs", r) for r in taken] + sorted(wanted):
        s = os.path.join(src, rel)
        t = os.path.join(dst, rel)
        os.makedirs(os.path.dirname(t), exist_ok=True)
        shutil.copy2(s, t)
        total += os.path.getsize(s)
    # What makes an entry large (T2107): kept in the job's log.
    each = sizes(src, taken, refs, directory)
    for n, debug, element in each[:20]:
        print(f"own-cache: size {n / 1e6:7.0f} MB, of it debug files {debug / 1e6:6.0f} MB  {element}", file=sys.stderr)
    print(f"own-cache: size {sum(n for n, _, _ in each) / 1e6:7.0f} MB, of it debug files "
          f"{sum(d for _, d, _ in each) / 1e6:6.0f} MB  all {len(each)}", file=sys.stderr)
    # To stderr, which base.yml does not cut with `tail`.
    for element, gone in broken.items():
        print(f"::warning title=Incomplete artifact left out::{element}: {len(gone)} missing: {', '.join(gone[:5])}", file=sys.stderr)
    if broken:
        with open(os.path.join(os.path.dirname(dst), "incomplete.json"), "w") as f:
            json.dump(broken, f, indent=1)
    print(f"own-cache: {len(found)} artifacts, {len(taken)} refs, {len(wanted)} objects, "
          f"{total / 1e9:.2f} GB; not found: {len(keys - found)}")
    return left_out(keys, found, broken)


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:4]))
