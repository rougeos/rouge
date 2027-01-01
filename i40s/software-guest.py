#!/usr/bin/env python3
"""G7's source for Software (task T2397), run in the booted TEST image. A person's own
catalogue is empty until something asks a source, and Software only reads: so the test
gives the image a source of its own, with one app whose icon is a color nothing else on
the screen has, and asks for its catalogue as the person.

    software-guest.py serve      as root: the source, served, and named by the image
    software-guest.py fetch      as the person: added to the account, its catalogue fetched
    software-guest.py clean      as the person, then root: both taken away again
    software-guest.py unserve    as root
    software-guest.py named      as the person: the image's apps and their names

`fetch` and `named` print one line of JSON.
"""
import gzip
import json
import os
import shutil
import socket
import struct
import subprocess
import sys
import zlib

WORK = "/run/g7/software"
REMOTES = "/usr/share/rouge/flatpak/remotes"
# A name of its own: "rouge-test" is the source that G10 installs from in the same session.
NAME, APP, PORT = "g7-software", "org.rouge.Test.Catalogued", 8766
# Pure magenta: the desktop, its menu bar and Software's own colors have none.
COLOR = (255, 0, 255)


def run(command, **more):
    done = subprocess.run(command, capture_output=True, text=True, timeout=300, **more)
    if done.returncode:
        # The test keeps the last lines only: what the command said comes last.
        raise SystemExit(f"{' '.join(command)} ended with {done.returncode}:\n{(done.stdout + done.stderr)[-1200:]}")
    return done.stdout


def png(side):
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    rows = (b"\0" + bytes(COLOR) * side) * side
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", side, side, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b"")


def put(path, data):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(data)


def serve():
    shutil.rmtree(WORK, ignore_errors=True)
    os.makedirs(f"{WORK}/gnupg", mode=0o700)
    gpg = ["gpg", "--homedir", f"{WORK}/gnupg", "--batch"]
    run([*gpg, "--passphrase", "", "--quick-gen-key", "rouge-g7", "ed25519", "sign", "never"])
    key = next(line.split(":")[9] for line in run([*gpg, "--with-colons", "--list-secret-keys"]).splitlines() if line.startswith("fpr:"))
    put(f"{WORK}/key.gpg", subprocess.run([*gpg, "--export", key], check=True, capture_output=True).stdout)

    arch = run(["flatpak", "--default-arch"]).strip()
    platform = f"org.rouge.Test.Platform/{arch}/1"
    tree = f"{WORK}/tree"
    put(f"{tree}/metadata", f"[Application]\nname={APP}\nruntime={platform}\nsdk={platform}\ncommand=true\n".encode())
    os.makedirs(f"{tree}/export")
    entry = (f'<?xml version="1.0" encoding="UTF-8"?><components version="0.8" origin="flatpak"><component type="desktop-application">'
             f'<id>{APP}</id><name>Aardvark Reader</name><summary>Stands in for a catalogue</summary>'
             f'<bundle type="flatpak">app/{APP}/{arch}/stable</bundle>'
             f'<icon type="cached" height="64" width="64">{APP}.png</icon><icon type="cached" height="128" width="128">{APP}.png</icon>'
             '</component></components>')
    put(f"{tree}/files/share/app-info/xmls/{APP}.xml.gz", gzip.compress(entry.encode(), mtime=0))
    for side in (64, 128):
        put(f"{tree}/files/share/app-info/icons/flatpak/{side}x{side}/{APP}.png", png(side))
    signed = [f"--gpg-sign={key}", f"--gpg-homedir={WORK}/gnupg"]
    run(["flatpak", "build-export", *signed, f"{WORK}/repo", tree, "stable"])
    run(["flatpak", "build-update-repo", *signed, f"{WORK}/repo"])
    run(["chmod", "-R", "a+rX", f"{WORK}/repo", f"{WORK}/key.gpg"])
    os.chmod(WORK, 0o755)

    shutil.copytree(REMOTES, f"{WORK}/remotes")
    put(f"{WORK}/remotes/{NAME}.flatpakrepo", b"[Flatpak Repo]\nTitle=A test source\n")
    run(["chmod", "-R", "a+rX", f"{WORK}/remotes"])
    run(["mount", "--bind", f"{WORK}/remotes", REMOTES])
    run(["systemd-run", "--quiet", "--unit=g7-software-source", "python3", "-m", "http.server", "-b", "127.0.0.1",
         "-d", f"{WORK}/repo", str(PORT)])
    run(["bash", "-c", f"for i in $(seq 40); do sleep 0.5; python3 -c 'import urllib.request as u; "
                       f"u.urlopen(\"http://127.0.0.1:{PORT}/summary\")' 2>/dev/null && exit 0; done; exit 1"])


def call(method, parameters, more=False):
    """The apps service's answers, on the person's own socket."""
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(120)
    s.connect(os.environ["XDG_RUNTIME_DIR"] + "/rouge-apps/apps")
    s.sendall(json.dumps({"method": f"com.rougeos.Apps.{method}", "parameters": parameters, **({"more": True} if more else {})}).encode() + b"\0")
    rest, answers = b"", []
    while True:
        while b"\0" not in rest:
            piece = s.recv(65536)
            if not piece:
                return answers
            rest += piece
        one, rest = rest.split(b"\0", 1)
        answers.append(json.loads(one))
        if not answers[-1].get("continues"):
            return answers


def fetch():
    # The service reads the image's sources at its start.
    run(["systemctl", "--user", "stop", "rouge-apps.service"])
    run(["flatpak", "remote-add", "--user", f"--gpg-import={WORK}/key.gpg", NAME, f"http://127.0.0.1:{PORT}/"])
    refreshed = call("Refresh", {"source": NAME}, True)
    sources = call("List", {})[-1].get("parameters", {}).get("sources", [])
    print(json.dumps({"refresh": refreshed[-1:], "source": [x for x in sources if x.get("name") == NAME]}), flush=True)


def fetch_again():
    print(json.dumps({"refresh": call("Refresh", {"source": NAME}, True)[-1:]}), flush=True)


def updates():
    on = sys.argv[2] == "on"
    print(json.dumps({"set": call("SetUpdates", {"on": on})[-1], "settings": call("Settings", {})[-1]}), flush=True)


def named():
    apps = call("List", {})[-1]["parameters"]["apps"]
    print(json.dumps({a["id"]: a.get("name") for a in apps if a.get("place") == "image"}), flush=True)


def clean():
    run(["flatpak", "remote-delete", "--user", "--force", NAME])
    run(["systemctl", "--user", "stop", "rouge-apps.service"])


def unserve():
    subprocess.run(["systemctl", "stop", "g7-software-source"], timeout=60)
    subprocess.run(["umount", REMOTES], timeout=60)
    shutil.rmtree(WORK, ignore_errors=True)


if __name__ == "__main__":
    {"serve": serve, "fetch": fetch, "clean": clean, "unserve": unserve, "named": named, "updates": updates, "fetch-again": fetch_again}[sys.argv[1]]()
