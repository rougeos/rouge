#!/usr/bin/env python3
"""In the TEST machine, as root: the tests' signed repository (flatpak-repo.sh) with one app of our own
that keeps a document, served as software-guest.py serves its source. `serve`, or `publish N`."""
import gzip, os, shutil, struct, subprocess, sys, zlib

WORK, REMOTES = "/run/g7/software", "/usr/share/rouge/flatpak/remotes"
APP, PORT = "org.rouge.Test.Keeper", 8766


def run(command, **more):
    done = subprocess.run(command, capture_output=True, text=True, timeout=600, **more)
    if done.returncode:
        raise SystemExit(f"{command[:3]} ended with {done.returncode}: {(done.stdout + done.stderr)[-800:]}")
    return done.stdout


def put(path, data, mode=0o644):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(data)
    os.chmod(path, mode)


def png(side):
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    rows = (b"\0" + bytes((255, 0, 255)) * side) * side
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", side, side, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b"")


def publish(version):
    arch = run(["flatpak", "--default-arch"]).strip()
    platform = f"org.rouge.Test.Platform/{arch}/1"
    key = next(l.split(":")[9] for l in run(["gpg", "--homedir", f"{WORK}/gnupg", "--batch", "--with-colons", "--list-secret-keys"]).splitlines() if l.startswith("fpr:"))
    tree = f"{WORK}/tree"
    shutil.rmtree(tree, ignore_errors=True)
    put(f"{tree}/metadata", f"[Application]\nname={APP}\nruntime={platform}\nsdk={platform}\ncommand=keep\n\n[Context]\nsockets=wayland;\n".encode())
    put(f"{tree}/files/version", f"{version}\n".encode())
    put(f"{tree}/files/bin/keep", b'#!/bin/sh\nread v < /app/version\n[ -s "$XDG_DATA_HOME/document.txt" ] || echo "document written by version $v" > "$XDG_DATA_HOME/document.txt"\n'
        b'echo "started version $v" >> "$XDG_DATA_HOME/starts.log"\nexec 3>>"$XDG_DATA_HOME/document.txt"\nexec rouge-gfx-client shm --size 480x300 --seconds 900\n', 0o755)
    put(f"{tree}/export/share/applications/{APP}.desktop", b"[Desktop Entry]\nType=Application\nName=Aardvark Keeper\nExec=keep\n")
    entry = (f'<?xml version="1.0" encoding="UTF-8"?><components version="0.8" origin="flatpak"><component type="desktop-application">'
             f'<id>{APP}</id><name>Aardvark Keeper</name><summary>Keeps one document</summary>'
             f'<releases><release version="{version}.0" timestamp="{1798000000 + version * 100}"/></releases>'
             f'<bundle type="flatpak">app/{APP}/{arch}/stable</bundle>'
             f'<icon type="cached" height="64" width="64">{APP}.png</icon><icon type="cached" height="128" width="128">{APP}.png</icon>'
             '</component></components>')
    put(f"{tree}/files/share/app-info/xmls/{APP}.xml.gz", gzip.compress(entry.encode(), mtime=0))
    for side in (64, 128):
        put(f"{tree}/files/share/app-info/icons/flatpak/{side}x{side}/{APP}.png", png(side))
    signed = [f"--gpg-sign={key}", f"--gpg-homedir={WORK}/gnupg"]
    run(["flatpak", "build-export", *signed, f"{WORK}/repo", tree, "stable"])
    run(["flatpak", "build-update-repo", *signed, f"{WORK}/repo"])
    run(["chmod", "-R", "a+rX", f"{WORK}/repo"])
    print("published", version)


def serve():
    os.makedirs("/run/g7", exist_ok=True)
    os.chmod("/run/g7", 0o755)
    run(["bash", "/run/i37/flatpak-repo.sh", WORK, "wayland"])
    publish(1)
    os.chmod(WORK, 0o755)
    shutil.copytree(REMOTES, f"{WORK}/remotes")
    put(f"{WORK}/remotes/g7-software.flatpakrepo", b"[Flatpak Repo]\nTitle=A test source\n")
    run(["chmod", "-R", "a+rX", f"{WORK}/remotes", f"{WORK}/key.gpg"])
    run(["mount", "--bind", f"{WORK}/remotes", REMOTES])
    run(["systemd-run", "--quiet", "--unit=g7-software-source", "python3", "-m", "http.server", "-b", "127.0.0.1", "-d", f"{WORK}/repo", str(PORT)])
    run(["bash", "-c", f"for i in $(seq 40); do sleep 0.5; python3 -c 'import urllib.request as u; u.urlopen(\"http://127.0.0.1:{PORT}/summary\")' 2>/dev/null && exit 0; done; exit 1"])
    print("served")


serve() if sys.argv[1] == "serve" else publish(int(sys.argv[2]))
