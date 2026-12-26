#!/usr/bin/env python3
"""THROWAWAY TEST keys and signatures for the update tests (task T1546).

    signing.py keys DIR               two keys the test images accept (one,
                                      two) and one they do not (other), with
                                      the images' policy files
    signing.py variant-args DIR       make-variant.py's arguments that put
                                      the policy and the public keys into an
                                      unsigned image before it is sealed
    signing.py relabel LAYOUT SRC DST KEY=VALUE...
                                      tag DST: the image at SRC with labels
                                      added, its layers untouched
    signing.py index LAYOUT SRC DST   tag DST: an index of two architectures,
                                      both naming the image at SRC
    signing.py tiny LAYOUT TAG        tag TAG: an image with no layers
    signing.py sign LAYOUT DIR [TAG=KEY]...
                                      sign every tag of the layout with key
                                      one, an index and the images it names;
                                      TAG=KEY names another key,
                                      TAG=KEY@REPOSITORY signs it as that
                                      repository's, TAG= leaves it unsigned
    signing.py copy-signature LAYOUT FROM TO
                                      put FROM's signature where TO's would be
    signing.py break-signature LAYOUT TAG
                                      make TAG's signature unreadable

A signature is what a registry holds beside an image: the manifest tagged
sha256-<its digest>.sig. The images accept these keys for their own
repository only; another repository on the same registry is as any other.
skopeo signs on the way into a registry only, so
`sign` pushes through one of its own and copies the signature tags into the
layout that oci-registry.py serves. The guest reaches that at 10.0.2.2:5000,
so that is the identity signed.

DIR is temporary storage of the current job: the private keys are never
uploaded, cached or committed, and are thrown away with the job.
"""
import hashlib
import json
import os
import subprocess
import sys
import time

GUEST = "10.0.2.2:5000"
REPOSITORY = "rouge-test"
ACCEPTED = ("one", "two")
KEYS = ACCEPTED + ("other",)
REF_NAME = "org.opencontainers.image.ref.name"
KEY_FOLDER = "/usr/lib/rouge/keys"
# distribution 2.8.3, as base.yml's rehearsal registry.
REGISTRY_IMAGE = ("docker.io/library/registry:2.8.3@sha256:"
                  "a3d8aaa63ed8681a604f1dea0aa03f100d5895b6a58ace528858a7b332415373")
PORT = 5001


def run(*cmd):
    subprocess.run(cmd, check=True, stdin=subprocess.DEVNULL)


def keys(folder):
    os.makedirs(folder, mode=0o700, exist_ok=True)
    empty = os.path.join(folder, "empty")
    open(empty, "w").close()
    for k in KEYS:
        run("skopeo", "generate-sigstore-key", "--output-prefix", os.path.join(folder, k), "--passphrase-file", empty)
    policy = {"default": [{"type": "insecureAcceptAnything"}],
              "transports": {"docker": {f"{GUEST}/{REPOSITORY}": [{
                  "type": "sigstoreSigned",
                  "keyPaths": [f"{KEY_FOLDER}/test-{k}.pub" for k in ACCEPTED],
                  "signedIdentity": {"type": "matchRepository"}}]}}}
    with open(os.path.join(folder, "policy.json"), "w") as f:
        json.dump(policy, f, indent=1)
    with open(os.path.join(folder, "guest.yaml"), "w") as f:
        f.write(f"docker:\n  {GUEST}/{REPOSITORY}:\n    use-sigstore-attachments: true\n")


def variant_args(folder):
    args = []
    for d in ("/etc/containers", "/etc/containers/registries.d", KEY_FOLDER):
        args += ["--mkdir", d, "755"]
    files = [("/etc/containers/policy.json", "policy.json"),
             ("/etc/containers/registries.d/50-rouge-test.yaml", "guest.yaml")]
    files += [(f"{KEY_FOLDER}/test-{k}.pub", f"{k}.pub") for k in ACCEPTED]
    for path, name in files:
        # The TEST/dev image has a policy of its own (rouge/image-policy.bst):
        # this one takes its place.
        args += ["--put", path, "644", os.path.join(folder, name)]
    return args


def read_index(layout):
    with open(os.path.join(layout, "index.json")) as f:
        return json.load(f)


def write_index(layout, index):
    path = os.path.join(layout, "index.json")
    with open(path + ".new", "w") as f:
        json.dump(index, f)
    os.replace(path + ".new", path)


def entry(index, tag):
    found = [m for m in index["manifests"] if m.get("annotations", {}).get(REF_NAME) == tag]
    if not found:
        raise SystemExit(f"no tag {tag} in the layout")
    return found[0]


def put_tag(layout, tag, desc):
    index = read_index(layout)
    index["manifests"] = [m for m in index["manifests"] if m.get("annotations", {}).get(REF_NAME) != tag]
    index["manifests"].append(dict(desc, annotations={REF_NAME: tag}))
    write_index(layout, index)


def blob(layout, digest):
    return os.path.join(layout, "blobs", "sha256", digest.split(":", 1)[1])


def put_blob(layout, value):
    data = json.dumps(value).encode()
    digest = "sha256:" + hashlib.sha256(data).hexdigest()
    with open(blob(layout, digest), "wb") as f:
        f.write(data)
    return digest, len(data)


def relabel(layout, src, dst, labels):
    desc = entry(read_index(layout), src)
    with open(blob(layout, desc["digest"])) as f:
        manifest = json.load(f)
    with open(blob(layout, manifest["config"]["digest"])) as f:
        config = json.load(f)
    inner = config["config"] = config.get("config") or {}
    inner["Labels"] = dict(inner.get("Labels") or {}, **dict(x.split("=", 1) for x in labels))
    digest, size = put_blob(layout, config)
    manifest["config"] = dict(manifest["config"], digest=digest, size=size)
    digest, size = put_blob(layout, manifest)
    put_tag(layout, dst, {"mediaType": desc["mediaType"], "digest": digest, "size": size})
    print(f"{dst}: {src} with {' '.join(labels)}: {digest}")


def index(layout, src, dst):
    desc = entry(read_index(layout), src)
    kind = "application/vnd.oci.image.index.v1+json"
    child = {k: v for k, v in desc.items() if k != "annotations"}
    digest, size = put_blob(layout, {"schemaVersion": 2, "mediaType": kind, "manifests": [
        dict(child, platform={"architecture": a, "os": "linux"}) for a in ("amd64", "arm64")]})
    put_tag(layout, dst, {"mediaType": kind, "digest": digest, "size": size})
    print(f"{dst}: an index naming {src}: {digest}")


def tiny(layout, tag):
    kind = "application/vnd.oci.image.manifest.v1+json"
    digest, size = put_blob(layout, {"architecture": "amd64", "os": "linux",
                                     "rootfs": {"type": "layers", "diff_ids": []}, "config": {}})
    config = {"mediaType": "application/vnd.oci.image.config.v1+json", "digest": digest, "size": size}
    digest, size = put_blob(layout, {"schemaVersion": 2, "mediaType": kind, "config": config, "layers": []})
    put_tag(layout, tag, {"mediaType": kind, "digest": digest, "size": size})
    print(f"{tag}: an image with no layers: {digest}")


def break_signature(layout, tag):
    index = read_index(layout)
    name = signature_tag(entry(index, tag)["digest"])
    desc = entry(index, name)
    with open(blob(layout, desc["digest"])) as f:
        manifest = json.load(f)
    for layer in manifest["layers"]:
        layer["annotations"]["dev.cosignproject.cosign/signature"] = "!!!"
    digest, size = put_blob(layout, manifest)
    put_tag(layout, name, {"mediaType": desc["mediaType"], "digest": digest, "size": size})


def signature_tag(digest):
    return digest.replace(":", "-") + ".sig"


def copy_signature(layout, src, dst):
    index = read_index(layout)
    signature = entry(index, signature_tag(entry(index, src)["digest"]))
    put_tag(layout, signature_tag(entry(index, dst)["digest"]), signature)


def sign(layout, folder, chosen):
    chosen = dict(x.split("=", 1) for x in chosen)
    tags = [m["annotations"][REF_NAME] for m in read_index(layout)["manifests"]
            if REF_NAME in m.get("annotations", {}) and not m["annotations"][REF_NAME].endswith(".sig")]
    unknown = sorted(set(chosen) - set(tags))
    if unknown:
        raise SystemExit(f"no such tags: {unknown}")
    conf = os.path.join(folder, "host.d")
    os.makedirs(conf, exist_ok=True)
    with open(os.path.join(conf, "host.yaml"), "w") as f:
        f.write(f"docker:\n  localhost:{PORT}:\n    use-sigstore-attachments: true\n")
    store = os.path.join(folder, "registry")
    os.makedirs(store, exist_ok=True)
    podman = ["podman"] if os.geteuid() == 0 else ["sudo", "podman"]
    # From Docker Hub: an outside service, so three tries.
    for attempt in (1, 2, 3):
        if subprocess.run([*podman, "pull", "-q", REGISTRY_IMAGE]).returncode == 0:
            break
        if attempt == 3:
            raise SystemExit("the signing registry's image cannot be pulled")
        time.sleep(30)
    run(*podman, "run", "-d", "--pull=never", "--name", "rouge-sign", "-p", f"127.0.0.1:{PORT}:5000",
        "-v", f"{store}:/var/lib/registry", REGISTRY_IMAGE)
    try:
        for attempt in range(30):
            if subprocess.run(["curl", "-fs", f"http://localhost:{PORT}/v2/"], stdout=subprocess.DEVNULL).returncode == 0:
                break
            time.sleep(1)
        else:
            raise SystemExit("the signing registry does not answer")
        skopeo = ["skopeo", "--registries.d", conf, "copy", "-q", "--preserve-digests"]
        for tag in tags:
            key, _, repository = chosen.get(tag, "one").partition("@")
            if not key:
                continue
            name = f"localhost:{PORT}/{REPOSITORY}"
            run(*skopeo, "--all", "--dest-tls-verify=false", "--sign-by-sigstore-private-key",
                os.path.join(folder, f"{key}.private"), "--sign-passphrase-file", os.path.join(folder, "empty"),
                "--sign-identity", f"{GUEST}/{repository or REPOSITORY}:{tag}", f"oci:{layout}:{tag}",
                f"docker://{name}:{tag}")
            sig = signature_tag(entry(read_index(layout), tag)["digest"])
            run(*skopeo, "--src-tls-verify=false", f"docker://{name}:{sig}", f"oci:{layout}:{sig}")
            print(f"signed {tag} with key {key}{' as ' + repository if repository else ''}", flush=True)
    finally:
        subprocess.run([*podman, "rm", "-f", "rouge-sign"], stdout=subprocess.DEVNULL)
        subprocess.run([*podman[:-1], "rm", "-rf", store])


def main():
    what, args = (sys.argv[1], sys.argv[2:]) if len(sys.argv) > 1 else (None, [])
    if what == "keys" and len(args) == 1:
        keys(args[0])
    elif what == "variant-args" and len(args) == 1:
        print("\n".join(variant_args(args[0])))
    elif what == "relabel" and len(args) >= 4:
        relabel(args[0], args[1], args[2], args[3:])
    elif what == "index" and len(args) == 3:
        index(*args)
    elif what == "tiny" and len(args) == 2:
        tiny(*args)
    elif what == "break-signature" and len(args) == 2:
        break_signature(*args)
    elif what == "sign" and len(args) >= 2:
        sign(args[0], args[1], args[2:])
    elif what == "copy-signature" and len(args) == 3:
        copy_signature(*args)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
