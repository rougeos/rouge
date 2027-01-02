#!/usr/bin/env python3
"""One toolbox image, as a dev environment uses it (spec 43), with real rootless Podman.

    python3 -I os/toolbox-images/test-image.py debian|ubuntu|fedora IMAGE

Run as a normal user, never as root: that user is the person outside. The container is started,
entered, stopped and started with the words of os/services/environments (src/env/main.rs; a session
is /bin/bash). Needs a network for apt or dnf. Prints one line for each check and the sizes; exits 1
when one failed. With GITHUB_STEP_SUMMARY set, the sizes go there too.
"""
import json
import os
import subprocess
import sys
import tarfile
import tempfile

# What specs/43 "Images" says of the images offered before ours, in MB: compressed (x86_64,
# arm64) and unpacked (arm64).
BEFORE = {"debian": ((388, 380), 995), "ubuntu": ((341, 331), 925), "fedora": ((392, 366), 1100)}
NAME = f"rouge-toolbox-test-{os.getpid()}"
FAILED = []


def podman(*args, timeout=900):
    r = subprocess.run(["podman", *args], capture_output=True, text=True, timeout=timeout, stdin=subprocess.DEVNULL)
    return r.returncode, (r.stdout + r.stderr).strip()


def check(name, is_ok, said=""):
    print(f"{'PASS' if is_ok else 'FAIL'} {name}", flush=True)
    if not is_ok:
        FAILED.append(name)
        print("  " + said[-3000:].replace("\n", "\n  "))


def session(script, folder):
    return podman("exec", "--user", "0:0", "-w", folder, NAME, "/bin/bash", "-c", script)


def run_checks(kind, image, folder):
    rc, out = podman("run", "-d", "--name", NAME, "--init", "--network=host", "--log-driver=k8s-file",
                     "--pull=never", "-v", f"{folder}:{folder}", "--entrypoint", "sh", image,
                     "-c", "trap '' TERM; exec sleep infinity")
    check("the main container starts", rc == 0, out)
    if rc:
        return
    rc, out = session('id -u && echo "$BASH_VERSION" && getconf GNU_LIBC_VERSION', folder)
    check("a session is bash, as root, with glibc", rc == 0 and out.split()[0] == "0" and "glibc" in out, out)
    tools = ["git", "sudo", "curl"] + (["gcc", "make"] if kind != "fedora" else [])
    rc, out = session(" && ".join(f"command -v {t}" for t in tools) + " && sudo -n id -u", folder)
    check(f"{', '.join(tools)} are there, and sudo works", rc == 0 and out.split()[-1] == "0", out)
    rc, out = session("git init -q . && echo a > a && git add a && "
                      "git -c user.name=t -c user.email=t@localhost commit -qm a && git log --oneline", folder)
    check("git commits in the project folder", rc == 0, out)
    if kind != "fedora":
        rc, out = session("printf 'int main(void){return 0;}\\n' > m.c && make -s m CC=gcc && ./m", folder)
        check("a C program is made and runs", rc == 0, out)
    install = "dnf -y install hello" if kind == "fedora" else "apt-get update && apt-get -y install hello"
    rc, out = session(f"{install} && hello", folder)
    check("a tool is installed and runs", rc == 0 and "Hello" in out, out)
    rc, out = session("touch made-inside && mkdir made-folder", folder)
    owners = [os.stat(os.path.join(folder, n)).st_uid for n in ("made-inside", "made-folder")] if rc == 0 else []
    check("what is made in the project folder is the person's outside", owners == [os.getuid()] * 2,
          f"{out} {owners}")
    rc, out = podman("stop", "--time", "5", NAME)
    check("it stops", rc == 0, out)
    rc, out = podman("start", NAME)
    check("it starts again", rc == 0, out)
    rc, out = session("hello && test -e made-inside", folder)
    check("what was installed is still there", rc == 0, out)


def sizes(kind, image):
    """Compressed is what is downloaded: the layers as Podman writes them for a registry."""
    with tempfile.TemporaryDirectory(dir=os.environ.get("RUNNER_TEMP", "/var/tmp")) as d:
        archive = os.path.join(d, "image.tar")
        rc, out = podman("save", "--format", "oci-archive", "-o", archive, image)
        if rc:
            check("its size is read", False, out)
            return
        with tarfile.open(archive) as tar:
            def blob(digest):
                return json.load(tar.extractfile("blobs/" + digest.replace(":", "/")))
            index = json.load(tar.extractfile("index.json"))
            compressed = sum(layer["size"] for layer in blob(index["manifests"][0]["digest"])["layers"])
    rc, out = podman("image", "inspect", "--format", "{{.Size}}", image)
    if rc:
        check("its size is read", False, out)
        return
    arm = os.uname().machine == "aarch64"
    (x86_before, arm_before), disk_before = BEFORE[kind]
    line = (f"{kind} {os.uname().machine}: download {compressed / 1e6:.0f} MB (before: "
            f"{arm_before if arm else x86_before} MB), unpacked {int(out) / 1e6:.0f} MB "
            f"(before, arm64: {disk_before} MB)")
    print(line)
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as f:
            f.write(line + "\n\n")


def main():
    if len(sys.argv) != 3 or sys.argv[1] not in BEFORE:
        sys.exit(__doc__)
    if os.getuid() == 0:
        sys.exit("run it as a normal user: the test is about who owns what is made inside")
    kind, image = sys.argv[1], sys.argv[2]
    with tempfile.TemporaryDirectory(dir="/var/tmp") as folder:
        try:
            run_checks(kind, image, folder)
        finally:
            podman("rm", "-f", "--time", "0", NAME)
    sizes(kind, image)
    sys.exit(1 if FAILED else 0)


if __name__ == "__main__":
    main()
