#!/usr/bin/env python3
"""Integrity G7's rows for Preview (T2995), run as the person. Each command prints one line of JSON.

    preview-guest.py make FOLDER     a small picture, a small PDF and a file beside them, made here
    preview-guest.py defaults        what GIO names for the three kinds Preview opens
    preview-guest.py open FILE       FILE opened as Files opens it, with no app named (an app's unit)
    preview-guest.py probe FILE      what a sandbox of Preview's can do with the document made of FILE
    preview-guest.py reads yes|no    whether a screen reader is said to be there, and what was said before
    preview-guest.py bar NAME...     the menu bar's titles that open something, read as a screen reader
                                     does, once NAMEs are among them (5 s at most)

The picture is cyan and the PDF's page magenta, all over, so that the test can see on the screen
that each was drawn.
"""
import json
import os
import struct
import subprocess
import sys
import time
import zlib

APP = "com.rougeos.Preview"
ADDON = "/usr/lib/rouge/kit/kit_node_host.node"
KINDS = ("image/jpeg", "image/png", "application/pdf")
PICTURE, DOCUMENT, BESIDE = "picture.png", "page.pdf", "beside"
# The opener as an app's code calls it (kit/packages/apps, openFile): the kind's default app.
OPEN = """const host = require(process.argv[1]);
host.openFiles([Buffer.from(process.argv[2])], undefined, new host.OpenRequest(1))
  .then((answers) => { console.log(JSON.stringify(answers)); process.exit(0); });
"""
SHELL = "/usr/lib/rouge/apps/shell"
ACCESSIBLE = "org.a11y.atspi.Accessible"
HAS_POPUP = 42  # AT-SPI's number of the state
# In a sandbox of Preview's own: $1 the document, $2 the file beside the one it was made of.
PROBE = r"""
t=$XDG_DATA_HOME/tool
{ echo a >"$t" && : >"$t" && mv "$t" "$t.2" && rm "$t.2" && echo tools=yes; } 2>/dev/null
read=no; { : <"$1"; } 2>/dev/null && read=yes
write=no; { echo changed >>"$1"; } 2>/dev/null && write=yes
truncate=no; { : >"$1"; } 2>/dev/null && truncate=yes
replace=no; { echo other >"${1%/*}/.new"; } 2>/dev/null && mv "${1%/*}/.new" "$1" 2>/dev/null && replace=yes
remove=no; rm "$1" 2>/dev/null && remove=yes
beside=no; { { : <"$2"; } 2>/dev/null || { : <"${1%/*}/${2##*/}"; } 2>/dev/null; } && beside=yes
printf '%s\n' "read=$read" "write=$write" "truncate=$truncate" "replace=$replace" "remove=$remove" "beside=$beside"
"""


def run(*cmd, timeout=120):
    try:
        p = subprocess.run(cmd, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return -1, "no end"
    return p.returncode, (p.stdout + p.stderr).strip()[-2000:]


def png(width, height, rgb):
    def part(name, data):
        return struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))

    rows = (b"\0" + bytes(rgb) * width) * height
    return (b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
            + part(b"IDAT", zlib.compress(rows)) + part(b"IEND", b""))


def pdf(width, height, rgb):
    """One page filled with RGB, each part 0 or 1."""
    paint = "%d %d %d rg 0 0 %d %d re f" % (*rgb, width, height)
    objects = ["<< /Type /Catalog /Pages 2 0 R >>",
               "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
               f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] /Resources << >> /Contents 4 0 R >>",
               f"<< /Length {len(paint)} >>\nstream\n{paint}\nendstream"]
    out, places = b"%PDF-1.4\n", []
    for number, body in enumerate(objects, 1):
        places.append(len(out))
        out += f"{number} 0 obj\n{body}\nendobj\n".encode()
    table = len(out)
    out += f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n".encode()
    out += "".join(f"{at:010} 00000 n \n" for at in places).encode()
    return out + f"trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n".encode()


def make(folder):
    os.makedirs(folder)
    for name, data in ((PICTURE, png(200, 150, (0, 255, 255))), (DOCUMENT, pdf(300, 200, (1, 0, 1))), (BESIDE, b"beside\n")):
        with open(os.path.join(folder, name), "wb") as f:
            f.write(data)
    return {"made": sorted(os.listdir(folder))}


def defaults():
    said = {}
    for kind in KINDS:
        rc, out = run("gio", "mime", kind)
        first = (out.splitlines() or [""])[0]
        said[kind] = first.rsplit(": ", 1)[1] if rc == 0 and first.startswith("Default application") else out[:200]
    return said


def probe(path):
    """The documents portal's line for PATH that names Preview, and what its sandbox can do."""
    rc, out = run("flatpak", "documents", "--columns=id,origin,application,permissions")
    rows = [line.split("\t") for line in out.splitlines()]
    mine = [r for r in rows if len(r) >= 4 and r[1] == path and r[2] == APP]
    if len(mine) != 1:
        return {"error": f"{len(mine)} documents of {path} for {APP} (rc {rc}): {out[:600]}"}
    given = f"/run/user/{os.getuid()}/doc/{mine[0][0]}/{os.path.basename(path)}"
    with open(path, "rb") as f:
        before = f.read()
    rc, out = run("flatpak", "run", "--command=bash", APP, "-c", PROBE, "probe", given,
                  os.path.join(os.path.dirname(path), BESIDE))
    said = dict(line.split("=", 1) for line in out.splitlines() if "=" in line)
    try:
        with open(path, "rb") as f:
            same = f.read() == before
    except OSError:
        same = False
    return {"permissions": mine[0][3], "said": said, "same": same, "rc": rc, "out": out[-600:]}


def reads(on):
    status = ("org.a11y.Bus", "/org/a11y/bus", "org.a11y.Status", "IsEnabled")
    rc, was = run("busctl", "--user", "get-property", *status)
    rc2, out = run("busctl", "--user", "set-property", *status, "b", "true" if on else "false")
    return {"ok": rc == rc2 == 0, "was": was == "b true", "out": out}


class Bar:
    """The desktop's menu bar on the accessibility bus."""

    def __init__(self):
        self.address = self.call("--user", "org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus", "GetAddress")[0]

    def call(self, where, *what):
        # Not by run(), which keeps the end of a long answer only.
        p = subprocess.run(["busctl", where, "--json=short", "--timeout=5", "call", "--", *what],
                           stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=20)
        return json.loads(p.stdout)["data"] if p.returncode == 0 else [None]

    def ask(self, dest, path, member):
        return self.call(f"--address={self.address}", dest, path, ACCESSIBLE, member)[0]

    def name(self, dest, path):
        got = self.call(f"--address={self.address}", dest, path, "org.freedesktop.DBus.Properties", "Get", "ss", ACCESSIBLE, "Name")[0]
        return got["data"] if got else ""

    def inside(self, dest, path):
        """Every object in PATH with its name, in the order they are drawn."""
        for _, p in self.ask(dest, path, "GetChildren") or []:
            yield p, self.name(dest, p)
            yield from self.inside(dest, p)

    def below(self, dest, path):
        """The same, the nearest to PATH first."""
        level = [path]
        while level:
            level = [p for at in level for _, p in self.ask(dest, at, "GetChildren") or []]
            for p in level:
                yield p, self.name(dest, p)

    def titles(self):
        for dest, path in self.ask("org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root", "GetChildren") or []:
            pid = self.call(f"--address={self.address}", "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus",
                            "GetConnectionUnixProcessID", "s", dest)[0]
            try:
                with open(f"/proc/{pid}/cmdline") as f:
                    if SHELL not in f.read().split("\0"):
                        continue
            except OSError:  # it has just gone
                continue
            group = next((p for p, name in self.below(dest, path) if name == "Menu bar"), None)
            if group:
                return [name for p, name in self.inside(dest, group)
                        if name and (self.ask(dest, p, "GetState") or [0, 0])[1] >> HAS_POPUP - 32 & 1]
        return None


def bar(names):
    b, end = Bar(), time.monotonic() + 5
    while True:
        titles = b.titles()
        if set(names) <= set(titles or []) or time.monotonic() > end:
            return {"titles": titles}
        time.sleep(0.2)


def main(argv):
    command = argv[0]
    if command == "make":
        said = make(argv[1])
    elif command == "defaults":
        said = defaults()
    elif command == "open":
        rc, out = run("node", "-e", OPEN, ADDON, argv[1])
        said = {"rc": rc, "answer": out}
    elif command == "probe":
        said = probe(argv[1])
    elif command == "reads":
        said = reads(argv[1] == "yes")
    elif command == "bar":
        said = bar(argv[1:])
    else:
        raise SystemExit(__doc__)
    print(json.dumps(said))


if __name__ == "__main__":
    main(sys.argv[1:])
