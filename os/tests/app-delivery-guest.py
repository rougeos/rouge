#!/usr/bin/env python3
"""DL1 to DL5 (tasks T245, T701, T1240), the part that runs inside the machine, as root: an
app of ours, on the framework as a shared Flatpak extension, from a signed
source whose key is in the image only (os/docs/app-delivery.md).

    app-delivery-guest.py setup REPO PUBLISH [--stock-platform]
                                                 before the user's sign-in
    app-delivery-guest.py install USER           DL1; leaves the app's window open
    app-delivery-guest.py update USER            DL2; closes it
    app-delivery-guest.py repair USER            DL3
    app-delivery-guest.py folder USER            DL4
    app-delivery-guest.py beside USER STEP       DL5, once for each step of
                                                 os/tests/app-data-apart.py
    app-delivery-guest.py trial USER             with --stock-platform only: the
                                                 trial and a picture

With --stock-platform the apps run on the stock Freedesktop Platform, which
the sign-in's Flathub source gives (a download, so not for CI), and more is
checked on it: os/tests/stock-platform.py.

REPO is the repository os/elements/delivery/repo.bst makes, PUBLISH is
os/tools/app-publish. The last line of each is JSON: {"checks": {name: bool},
"evidence": text}, and from `beside` also "close": where the close button of
the app's window is, which is pressed from outside. Nothing is written to the
image: the folder of trusted keys and the folder of our sources, both empty in
it, and the list of the ids kept for the image's own apps are stood in for with
bind mounts. The two keys are made here and end with the machine. The disk
is mounted at /run/apprepo, writable, and what is written to it is thrown away.
"""
import importlib.util
import json
import os
import pwd
import re
import shutil
import struct
import subprocess
import sys
import time
import xml.etree.ElementTree as ET
import zlib

WORK = "/run/apprepo/work"  # the disk's own room: /var is in memory, and small
NAME = "rougetest"
PORT = 8011
URL = f"http://127.0.0.1:{PORT}/"
APP = "com.rougeos.TestSample"
ORDINARY = "org.example.Ordinary"  # anyone's app, made here: it asks for no permission
RELEASE = "1.0.0"  # the version every app here is published as
OVERRIDES = "/usr/share/rouge/flatpak/overrides"
GRANTS = "/var/lib/rouge/flatpak/grants"
KEYS = "/usr/share/ostree/trusted.gpg.d"
SOURCES = "/usr/share/rouge/flatpak/sources"
RESERVED = "/usr/share/rouge/flatpak/reserved-ids"
IMAGE_INSTALLATION = "/etc/flatpak/installations.d/rouge.conf"
UNIT = "rouge-flatpak-remotes.service"
SCRIPT = "/usr/libexec/rouge/flatpak-remotes"
SPAWN = "/run/apprepo/platform/usr/bin/flatpak-spawn"  # the stock Platform's (repo.bst)
STATE, SERVED = f"{WORK}/state", f"{WORK}/served"
checks, evidence, more = {}, [], {}


def sh(cmd, timeout=600, check=False):
    p = subprocess.run(["bash", "-c", cmd], capture_output=True, text=True, timeout=timeout,
                       env={**os.environ, "GNUPGHOME": f"{WORK}/gnupg"})
    out = (p.stdout + p.stderr).strip()
    if check and p.returncode:
        raise RuntimeError(f"{cmd[:300]}\nrc={p.returncode}\n{out[-3000:]}")
    return p.returncode, out


def note(title, text):
    evidence.append(f"--- {title}\n{str(text)[-1800:]}")


class User:
    """Commands as services of the user's own manager: a session's environment."""

    def __init__(self, name):
        p = pwd.getpwnam(name)
        self.name, self.home, rt = name, p.pw_dir, f"/run/user/{p.pw_uid}"
        self.mgr = ["setpriv", f"--reuid={p.pw_uid}", f"--regid={p.pw_gid}", "--init-groups", "--", "env", "-i",
                    "PATH=/usr/bin:/bin", f"HOME={p.pw_dir}", f"XDG_RUNTIME_DIR={rt}",
                    f"DBUS_SESSION_BUS_ADDRESS=unix:path={rt}/bus"]

    def direct(self, *cmd, timeout=60):
        p = subprocess.run([*self.mgr, *cmd], capture_output=True, text=True, timeout=timeout)
        return p.returncode, (p.stdout + p.stderr).strip()

    def __call__(self, cmd, timeout=300):
        return self.direct("systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", "--",
                           "bash", "-c", cmd, timeout=timeout)

    def background(self, unit, cmd):
        return self.direct("systemd-run", "--user", "--quiet", "--collect", f"--unit={unit}", "--", "bash", "-c", cmd)

    def sign_in_unit(self):
        """The unit that runs at sign-in, run again and waited for (its count of
        starts put back: one sign-in never starts it six times in ten seconds)."""
        self.direct("systemctl", "--user", "reset-failed", UNIT)
        self.direct("systemctl", "--user", "start", UNIT)
        return self.settle()

    def settle(self):
        for _ in range(200):
            _, st = self.direct("systemctl", "--user", "show", "-P", "ActiveState", UNIT)
            if st not in ("activating", "active", "deactivating", "reloading"):
                break
            time.sleep(0.5)
        return self.direct("systemctl", "--user", "show", "-P", "Result", UNIT)[1]

    def source(self, name=NAME):
        """The source's entry in the account's configuration, and its key file."""
        _, out = self('cat "$FLATPAK_USER_DIR/repo/config"')
        entry, inside = {}, False
        for line in out.splitlines():
            if line.startswith("["):
                inside = line == f'[remote "{name}"]'
            elif inside and "=" in line:
                k, _, v = line.partition("=")
                entry[k] = v
        entry["key_file"] = self(f'test -e "$FLATPAK_USER_DIR/repo/{name}.trustedkeys.gpg"')[0] == 0
        return entry

    def installed(self, ref=APP):
        rc, out = self(f"flatpak info --user --show-commit {ref}")
        return out if rc == 0 else None

    def windows(self, *more):
        """The app id of each window, or with `more` a list of these too."""
        code = ("import json,os,socket\nrt=os.environ['XDG_RUNTIME_DIR']\n"
                "n=sorted(x for x in os.listdir(rt) if x.startswith('wayland-') and x.endswith('.control'))[0]\n"
                "s=socket.socket(socket.AF_UNIX);s.settimeout(10);s.connect(os.path.join(rt,n))\n"
                "s.sendall(b'{\"cmd\":\"windows\"}\\n');d=b''\n"
                "while not d.endswith(b'\\n'):\n c=s.recv(65536)\n if not c: break\n d+=c\n"
                f"m={list(more)!r}\nprint(json.dumps([[w.get(k) for k in ['app_id',*m]] if m else w.get('app_id') for w in json.loads(d)['windows']]))")
        rc, out = self.direct("python3", "-c", code)
        try:
            return json.loads(out.splitlines()[-1])
        except (ValueError, IndexError):
            return None


def is_checked(s):
    return (s.get("gpg-verify") == "true" and s.get("gpg-verify-summary") == "true" and s.get("url") == URL
            and "gpgkeypath" not in s and not s["key_file"])


def key(name):
    return open(f"{WORK}/{name}.fpr").read().strip()


def trust(*names):
    """The image's folder of trusted keys holds exactly these."""
    for f in os.listdir(f"{WORK}/trusted"):
        os.unlink(f"{WORK}/trusted/{f}")
    for n in names:
        shutil.copy(f"{WORK}/{n}.gpg", f"{WORK}/trusted/{n}.gpg")


def publish(built, *names, new=False, extra=""):
    args = " ".join(f"--key {key(n)}" for n in names) + (" --one-key" if len(names) == 1 else "") + (" --new" if new else "") + f" {extra}"
    apps = sh(f"ostree --repo={built} refs | sed -n 's|^app/\\([^/]*\\)/.*|\\1|p'", check=True)[1]
    args += "".join(f" --release {a}={RELEASE}" for a in apps.split())
    p = f"{WORK}/app-publish"
    _, a = sh(f"{p} sign {built} {STATE} {args}", check=True)
    _, b = sh(f"{p} upload {STATE} {SERVED} && {p} clean {STATE} {SERVED}", check=True)
    return "\n".join(a.splitlines()[-4:] + b.splitlines())


def published(ref=None):
    ref = ref or sh(f"ostree --repo={STATE} refs | grep ^app/{APP}/", check=True)[1]
    return sh(f"ostree --repo={STATE} rev-parse {ref}", check=True)[1]


def version(n, metainfo=False):
    """The TEST app again, with one file more: a build of another version.
    `metainfo`: one whose metainfo names another app."""
    ref = sh(f"ostree --repo={WORK}/built refs | grep ^app/{APP}/", check=True)[1]
    d = f"{WORK}/app-{n}"
    sh(f"rm -rf {d} {WORK}/built-{n}; ostree --repo={WORK}/built checkout -U {ref} {d} && echo {n} > {d}/files/lib/app/version && "
       + (f"sed -i 's|<id>.*</id>|<id>{ORDINARY}</id>|' {d}/export/share/metainfo/{APP}.metainfo.xml && " if metainfo else "") +
       f"flatpak build-export --disable-sandbox --no-update-summary --timestamp=2011-11-11T11:11:11Z {WORK}/built-{n} {d} {ref.split('/')[-1]}",
       check=True)
    return f"{WORK}/built-{n}"


def stock():
    """The stock Platform's checks, os/tests/stock-platform.py, which the disk
    has beside this script for a run with --stock-platform."""
    spec = importlib.util.spec_from_file_location("stock_platform", "/run/apprepo/stock-platform.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    module.init(sys.modules[__name__])
    return module


def is_stock():
    return json.load(open(f"{WORK}/framework.json"))["stock"]


def platform():
    """A stand-in for the stock Freedesktop Platform, under its name: the
    machine's own copies of the programs and libraries the app uses (both are
    freedesktop-sdk's). It proves the delivery, not that the stock Platform
    has everything: os/elements/delivery/framework.bst checks the libraries,
    and the real one is tried by hand (os/docs/app-delivery.md)."""
    branch = json.load(open(f"{WORK}/framework.json"))["platform"]
    arch = sh("flatpak --default-arch", check=True)[1]
    rt = f"{WORK}/platform"
    sh(PLATFORM.replace("@RT@", rt).replace("@KIT@", f"{WORK}/framework/files").replace("@SPAWN@", SPAWN), check=True)
    # With the web engine's repository on the disk (T1662), the libraries that
    # the engine links and the image lacks, from freedesktop-sdk too.
    if os.path.isdir("/run/apprepo/web"):
        sh(f"cp -a --update=none /run/apprepo/platform/usr/. {rt}/files/", check=True)
        # And a graphics driver that runs on the processor: the framework
        # draws a web view's surface with none, and the window is never shown.
        # A real Platform brings Mesa's as its GL extension.
        note("the software graphics driver", sh(PLATFORM.split("for b in")[0].replace("@RT@", rt) + DRIVER.replace("@RT@", rt), check=True)[1])
    with open(f"{rt}/metadata", "w") as f:
        f.write(f"[Runtime]\nname=org.freedesktop.Platform\nruntime=org.freedesktop.Platform/{arch}/{branch}\n"
                f"sdk=org.freedesktop.Sdk/{arch}/{branch}\n")
    sh(f"flatpak build-export --disable-sandbox --no-update-summary --runtime --files=files {WORK}/built-platform {rt} {branch}", check=True)
    return f"{WORK}/built-platform"


def ordinary():
    """An app of nobody's in particular, on the same platform, to compare with."""
    platform, arch = json.load(open(f"{WORK}/framework.json"))["platform"], sh("flatpak --default-arch", check=True)[1]
    d = f"{WORK}/ordinary"
    os.makedirs(f"{d}/files")
    # What publishing asks of every app: a metainfo, an icon and the
    # catalogue's two PNGs of it. The icons are the TEST app's.
    test = sh(f"ostree --repo={WORK}/built refs | grep ^app/{APP}/", check=True)[1]
    for path in ["export/share/icons/hicolor/scalable/apps/{}.svg"] + [
            f"files/share/app-info/icons/flatpak/{n}x{n}/{{}}.png" for n in (64, 128)]:
        own = f"{d}/{path.format(ORDINARY)}"
        os.makedirs(os.path.dirname(own), exist_ok=True)
        sh(f"ostree --repo={WORK}/built cat {test} /{path.format(APP)} > {own}", check=True)
    os.makedirs(f"{d}/export/share/metainfo")
    with open(f"{d}/export/share/metainfo/{ORDINARY}.metainfo.xml", "w") as f:
        f.write(f"<component type='desktop-application'><id>{ORDINARY}</id><metadata_license>MIT</metadata_license>"
                "<name>Ordinary</name><summary>An app to compare with</summary>"
                "<description><p>An app to compare with.</p></description></component>")
    with open(f"{d}/metadata", "w") as f:
        f.write(f"[Application]\nname={ORDINARY}\nruntime=org.freedesktop.Platform/{arch}/{platform}\n"
                f"sdk=org.freedesktop.Sdk/{arch}/{platform}\ncommand=sh\n")
    sh(f"flatpak build-export --disable-sandbox --no-update-summary {WORK}/built-ordinary {d} stable", check=True)
    return f"{WORK}/built-ordinary"


# No graphics driver is copied: the framework then draws on the processor.
PLATFORM = r"""set -eu
rt=@RT@/files
mkdir -p $rt/bin $rt/lib $rt/etc $rt/share
for ld in /lib64/ld-linux-x86-64.so.2 /lib/ld-linux-aarch64.so.1; do [ -e "$ld" ] && break; done
libdir=$(dirname "$(ls /usr/lib/*/libwayland-client.so.0)")
# A file or folder at its own path below /usr, and what its link leads to.
take() { for p in "$1" "$(readlink -f "$1")"; do r=$rt${p#/usr}; [ -e "$r" ] || [ -L "$r" ] || { mkdir -p "$(dirname "$r")"; cp -a "$p" "$r"; }; done; }
with() { take "$1"; { "$ld" --list "$1" 2>/dev/null || true; } | { grep -o '/[^ ]*' || true; } | while read -r l; do case "$l" in *libcares*) ;; *) take "$l" ;; esac; done; }
for b in bash sh env cat dirname readlink ldconfig test; do with "/usr/bin/$b"; done
for l in wayland-client wayland-cursor wayland-egl xkbcommon fontconfig vulkan EGL GLESv2 gio-2.0; do
  for f in $libdir/lib$l.so.*; do [ ! -e "$f" ] || with "$f"; done
done
for f in @KIT@/bin/node @KIT@/kit/kit_node_host.node @KIT@/libexec/rouge/picture-helper @KIT@/libexec/rouge/picture-decoders/*; do
  "$ld" --list "$f" | grep -o '/usr[^ ]*' | grep -v libcares | while read -r l; do with "$l"; done
done
# Poppler's two commands, with the extension's libpoppler, which the Platform
# must not get: what they load besides is the Platform's.
for f in @KIT@/libexec/rouge/poppler/bin/* @KIT@/libexec/rouge/poppler/lib/*; do
  LD_LIBRARY_PATH=@KIT@/libexec/rouge/poppler/lib "$ld" --list "$f" | grep -o '/usr[^ ]*' | while read -r l; do with "$l"; done
done
for d in /usr/share/X11/xkb /usr/share/fontconfig; do [ ! -e $d ] || take $d; done
# For a picture: the program that asks Flatpak's portal for the helper, which
# the image does not have, and the picture library's loader for a PNG.
mkdir -p $rt/bin && cp @SPAWN@ $rt/bin/flatpak-spawn
"$ld" --list @SPAWN@ | grep -o '/usr[^ ]*' | while read -r l; do with "$l"; done
with /usr/libexec/glycin-loaders/2+/glycin-image-rs
# With which an app of the tests calls another one (T661); the stock Platform
# has its own.
with /usr/bin/gdbus
# The MIME database's files by which the framework tells a file's kind, and the
# picture library a picture's (magic, its first bytes).
for f in globs2 subclasses aliases magic; do take /usr/share/mime/$f; done
cp -aL /etc/fonts $rt/etc/fonts
take "$ld"
# As the stock Platform's: what Flatpak writes for the app's extensions.
printf 'include /run/flatpak/ld.so.conf.d/app-*.conf\ninclude /app/etc/ld.so.conf\n/app/lib\ninclude /run/flatpak/ld.so.conf.d/runtime-*.conf\n' > $rt/etc/ld.so.conf
"""


# Mesa's Vulkan driver for the processor (lavapipe), from the image, with what
# it loads. Stops when the image has none.
DRIVER = r"""
j=$(find -L /usr/share/vulkan/icd.d /usr/lib/*/GL -name 'lvp_icd*.json' 2>/dev/null | head -1)
[ -n "$j" ] || { echo "no lavapipe in the image"; find / -xdev -name '*icd*.json' 2>/dev/null; exit 1; }
lib=$(sed -n 's/.*"library_path"[^"]*"\([^"]*\)".*/\1/p' "$j")
case $lib in /*) ;; *) lib=$(find -L /usr/lib -name "${lib##*/}" | head -1) ;; esac
echo "$j -> $lib"
with "$lib"
mkdir -p $rt/share/vulkan/icd.d
printf '{"file_format_version": "1.0.0", "ICD": {"library_path": "%s", "api_version": "1.3.0"}}\n' "$lib" > $rt/share/vulkan/icd.d/lvp.json
dirname "$lib" >> $rt/etc/ld.so.conf
"""


def setup(repo, tool, option=None):
    if option not in (None, "--stock-platform"):
        raise ValueError(f"setup has no option {option}")
    os.makedirs(WORK, exist_ok=True)
    os.chmod(WORK, 0o755)
    shutil.copy(tool, f"{WORK}/app-publish")
    os.chmod(f"{WORK}/app-publish", 0o755)
    shutil.copy(os.path.join(os.path.dirname(tool), "app-catalogue"), f"{WORK}/app-catalogue")
    checks["the image trusts no key and names no source of ours"] = (
        [f for f in os.listdir(KEYS) if not f.startswith("README")] == []
        and (not os.path.isdir(SOURCES) or os.listdir(SOURCES) == []))
    os.makedirs(f"{WORK}/gnupg", mode=0o700, exist_ok=True)
    for n in ("a", "b"):
        sh(f"gpg --batch --quiet --passphrase '' --quick-gen-key 'TEST key {n} <{n}@invalid>' ed25519 sign never", check=True)
        _, k = sh(f"gpg --batch --with-colons --list-secret-keys {n}@invalid", check=True)
        fpr = re.search(r"^fpr:+([0-9A-F]{40}):", k, re.M).group(1)
        open(f"{WORK}/{n}.fpr", "w").write(fpr)
        sh(f"gpg --batch --export {fpr} > {WORK}/{n}.gpg", check=True)
    for d in ("trusted", "sources", "served"):
        os.makedirs(f"{WORK}/{d}", exist_ok=True)
    trust("a")
    open(f"{WORK}/sources/{NAME}.source", "w").write(f"url={URL}\ntitle=Test source\n")
    sh(f"mount --bind {WORK}/trusted {KEYS} && mount --bind {WORK}/sources {SOURCES}", check=True)
    # The TEST app has an id of ours, which only the image's own copy may have
    # (T527, F17): a list with another name stands in for the image's.
    sh(f"printf 'rouge-reserved-ids 1\\norg.rouge.DlNobody\\n' > {WORK}/reserved-ids && chmod 644 {WORK}/reserved-ids && "
       f"mount --bind {WORK}/reserved-ids {RESERVED}", check=True)
    # The image carries the sample app and the stock Platform in an installation
    # of its own (T515). These tests install theirs from a source, with a
    # stand-in for the Platform: Flatpak is not told of the image's here.
    if os.path.exists(IMAGE_INSTALLATION):
        # An empty file, not /dev/null: Flatpak takes the folder's entry for a
        # file and then refuses to read a device ("Not a regular file").
        sh(f": > {WORK}/no-installation && chmod 644 {WORK}/no-installation && "
           f"mount --bind {WORK}/no-installation {IMAGE_INSTALLATION}", check=True)
    sh(f"cp -a {repo} {WORK}/built", check=True)
    _, refs = sh(f"ostree --repo={WORK}/built refs", check=True)
    framework = next(r for r in refs.splitlines() if r.startswith("runtime/"))
    sh(f"ostree --repo={WORK}/built checkout -U {framework} {WORK}/framework", check=True)
    _, ext, _, br = framework.split("/")
    json.dump({"platform": br.split("-", 1)[1], "extension": ext, "ref": framework, "stock": option is not None},
              open(f"{WORK}/framework.json", "w"))
    built = [f"{WORK}/built", ordinary()]
    if option is None:
        t = time.time()
        built.insert(0, platform())
        note("the stand-in platform", f"{sh(f'du -sm {WORK}/platform')[1]} MB, {time.time() - t:.0f} s")
    t = time.time()
    said = [publish(b, "a", new=i == 0) for i, b in enumerate(built)]
    note("published, signed with key A", "\n".join(said) + f"\n{time.time() - t:.0f} s")
    sh(f"systemd-run --quiet --unit=app-delivery-server -- python3 -m http.server -b 127.0.0.1 -d {SERVED} {PORT}", check=True)
    code, out = sh(f"for i in $(seq 20); do sleep 0.5; [ \"$(python3 -c 'import urllib.request as u; print(u.urlopen(\"{URL}summary.idx\").status)' 2>/dev/null)\" = 200 ] && exit 0; done; exit 1")
    checks["the repository is served"] = code == 0
    if option is None:
        # The stand-in Platform is taken from our source only while no other has
        # one: Flatport comes first for a runtime (T3093), and its real one
        # fills this machine's disk. Nothing here is of the two real sources.
        sh("echo 127.0.0.1 dl.flathub.org dl.flatport.org >> /etc/hosts", check=True)


# 60 by 40, quarters of these colors.
QUARTERS = [(200, 60, 40), (40, 160, 60), (40, 60, 200), (128, 128, 128)]
HELPER = "/app/lib/kit/libexec/rouge/picture-helper"  # where the framework looks (kit/packages/pictures)

def quarters_pdf():
    """A PDF of two pages of 60 by 40 points, each of four quarters: the first of QUARTERS in their order,
    the second in the reverse one, so that the two can be told apart."""
    def page(colors):
        return b"".join(b"%.4f %.4f %.4f rg %d %d 30 20 re f\n" % (*(c / 255 for c in color), i % 2 * 30, 20 - i // 2 * 20)
                        for i, color in enumerate(colors))

    streams = [page(QUARTERS), page(QUARTERS[::-1])]
    objects = [b"<</Type/Catalog/Pages 2 0 R>>", b"<</Type/Pages/Count 2/Kids[3 0 R 4 0 R]>>",
               *[b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 60 40]/Contents %d 0 R>>" % n for n in (5, 6)],
               *[b"<</Length %d>>stream\n%sendstream" % (len(s), s) for s in streams]]
    pdf, places = b"%PDF-1.4\n", []
    for n, body in enumerate(objects):
        places.append(len(pdf))
        pdf += b"%d 0 obj%s endobj\n" % (n + 1, body)
    table = b"".join(b"%010d 00000 n \n" % p for p in places)
    return pdf + (b"xref\n0 %d\n0000000000 65535 f \n%strailer<</Size %d/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF\n"
                  % (len(places) + 1, table, len(places) + 1, len(pdf)))


# Run in the app's sandbox. The start is the framework's own, word for word:
# flatpak-spawn has the portal make a sandbox for this one file.
PICTURES = f"""
[ ! -x {HELPER} ] || echo found
cd "$XDG_DATA_HOME"
for k in jpeg png pdf cut; do
  {{ /usr/bin/flatpak-spawn --sandbox --no-network --directory=/ {HELPER} --in-flatpak --fit 30x30 < dl1.$k; echo "$k=$?" >&2; }} | cat > dl1.$k.answer
done
{{ /usr/bin/flatpak-spawn --sandbox --no-network --directory=/ {HELPER} --in-flatpak --fit 30x30 --page 2 < dl1.pdf; echo "second=$?" >&2; }} | cat > dl1.second.answer
{{ {HELPER} --in-flatpak --fit 30x30 < dl1.jpeg; echo "unconfined=$?" >&2; }} | cat > dl1.unconfined.answer
"""


# The framework's call for a picture, timed from the call to the file's size
# and to the pixels (T1016). askHelper and helperInFlatpak are the framework's:
# readPicture is these two and the picture made of the pixels.
TIMED = r"""
import { open } from "node:fs/promises";
import { askHelper, helperInFlatpak } from "./helper.ts";
for (const name of ["dl1.jpeg", "dl1.png"]) {
  const file = await open(new URL(name, import.meta.url), "r");
  const said = {};
  const start = performance.now();
  const answer = await askHelper(helperInFlatpak("/app/lib/kit/libexec/rouge/picture-helper"), {
    file, size: { width: 30, height: 30 }, fit: "contain", formats: ["jpeg", "png"],
    isBackground: false, signal: new AbortController().signal,
    onFacts: facts => { said.size_ms = performance.now() - start; said.size = facts.original; },
  }, () => {});
  said.picture_ms = performance.now() - start;
  said.kind = answer.kind;
  await file.close();
  console.log("said=" + JSON.stringify([name, said]));
}
"""


def timed(u, own):
    """How long a picture takes an app of ours in its sandbox. The times are
    printed; the limits only catch a call that hangs on something."""
    with open(f"{WORK}/timed.mjs", "w") as f:
        f.write(TIMED)
    os.chmod(f"{WORK}/timed.mjs", 0o644)
    _, out = u(f"cp {WORK}/timed.mjs /run/apprepo/helper.ts {own}/ && "
               f"flatpak run --user --command=/app/lib/kit/bin/node {APP} {own}/timed.mjs 2>&1")
    note("a picture through the framework's call, and its times", out)
    said = dict(json.loads(line[5:]) for line in out.splitlines() if line.startswith("said="))
    for name, kind in (("dl1.jpeg", "JPEG"), ("dl1.png", "PNG")):
        a = said.get(name, {})
        checks[f"the framework's call gives a {kind}'s size, then its pixels, in time"] = (
            a.get("kind") == "pixels" and a.get("size") == {"width": 60, "height": 40, "unit": "pixels"}
            and a.get("size_ms", 1e9) < 5000 and a.get("picture_ms", 1e9) < 10000)
    u(f"rm -f {own}/timed.mjs {own}/helper.ts")


def pictures(u):
    """The picture helper the framework's extension carries (T1017), found and
    started from inside the app: a JPEG, which its own decoder reads, a PNG,
    which the picture library's loader does, both pages of a PDF, which the
    extension's Poppler draws (T2647), and a PDF cut short. Started without the
    sandbox it asks for, it refuses."""
    rgb = b"".join(bytes(QUARTERS[y // 20 * 2 + x // 30]) for y in range(40) for x in range(60))
    chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    files = {
        "jpeg": subprocess.run(["cjpeg", "-quality", "95", "-sample", "1x1"], input=b"P6 60 40 255\n" + rgb, capture_output=True, check=True).stdout,
        "png": (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 60, 40, 8, 2, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(b"".join(b"\0" + rgb[y * 180:][:180] for y in range(40)))) + chunk(b"IEND", b""))}
    pdf = quarters_pdf()
    for k, data in (*files.items(), ("pdf", pdf), ("cut", pdf[:40])):
        with open(f"{WORK}/dl1.{k}", "wb") as f:
            f.write(data)
        os.chmod(f"{WORK}/dl1.{k}", 0o644)
    with open(f"{WORK}/pictures.sh", "w") as f:
        f.write(PICTURES)
    os.chmod(f"{WORK}/pictures.sh", 0o644)
    own = f"{u.home}/apps/{APP}/data"
    t = time.time()
    _, out = u(f"cp {WORK}/dl1.jpeg {WORK}/dl1.png {WORK}/dl1.pdf {WORK}/dl1.cut {own}/ && flatpak run --user --command=sh {APP} -c \"$(cat {WORK}/pictures.sh)\" 2>&1")
    note(f"pictures, from inside the app ({time.time() - t:.1f} s)", out)
    said = {}
    for k in (*files, "pdf", "second", "cut", "unconfined"):
        try:
            line, _, pixels = open(f"{own}/dl1.{k}.answer", "rb").read().partition(b"\n")
            said[k] = (json.loads(line), pixels)
        except (OSError, ValueError) as e:
            said[k] = ({"no answer": str(e)}, b"")
        note(f"the answer for {k}", f"{said[k][0]}, then {len(said[k][1])} bytes")
    lines = out.splitlines()
    checks["the app finds the framework's picture helper"] = "found" in lines
    for k in files:
        answer, pixels = said[k]
        want = {"protocol": 1, "kind": k, "pages": 1, "page": 1, "width": 30, "height": 20, "color": "srgb",
                "original": {"width": 60, "height": 40, "unit": "pixels"}}
        # The middle of each quarter.
        got = [pixels[((5 + i // 2 * 10) * 30 + 7 + i % 2 * 15) * 4:][:4] for i in range(4)]
        checks[f"and reads a {k.upper()} with it"] = (
            f"{k}=0" in lines and answer == want and len(pixels) == 30 * 20 * 4
            and all(abs(a - b) <= 6 for g, c in zip(got, QUARTERS) for a, b in zip(g, (*c, 255))))
    for k, page, colors in (("pdf", 1, QUARTERS), ("second", 2, QUARTERS[::-1])):
        answer, pixels = said[k]
        got = [pixels[((5 + i // 2 * 10) * 30 + 7 + i % 2 * 15) * 4:][:4] for i in range(4)]
        checks[f"and draws page {page} of a PDF of two with the extension's Poppler"] = (
            f"{k}=0" in lines and (answer.get("kind"), answer.get("page"), answer.get("pages"), answer.get("width"), answer.get("height")) == ("pdf", page, 2, 30, 20)
            and answer.get("original") == {"width": 60, "height": 40, "unit": "points"} and len(pixels) == 30 * 20 * 4
            and all(abs(a - b) <= 6 for g, c in zip(got, colors) for a, b in zip(g, (*c, 255))))
    checks["a PDF cut short is refused as damaged, with no pixels"] = (
        "cut=1" in lines and said["cut"][0].get("error") == "damaged" and not said["cut"][1])
    checks["started without a sandbox of its own, the helper refuses"] = (
        "unconfined=1" in lines and said["unconfined"][0].get("error") == "cannotConfine" and not said["unconfined"][1])
    if not all(f"{k}=0" in lines for k in (*files, "pdf", "second")):
        note("the portal's journal", u.direct("journalctl", "--user", "-u", "flatpak-portal", "-o", "cat", "--no-pager", "-n", "30")[1])
    timed(u, own)
    u(f"rm -f {own}/dl1.*")


def interface(u):
    """The step of the framework's interface that each app of ours needs, and
    those that the framework serves (T1183), read as an installer does before
    any download: from the source's list of contents. An app that declares the
    framework and does not say was packaged before the word existed; none may
    be in a source of ours when the service starts to refuse such a one."""
    framework = json.load(open(f"{WORK}/framework.json"))

    def said(ref):
        """The metadata, by group."""
        rc, out = u(f"flatpak remote-info --user --show-metadata {NAME} {ref}")
        groups, group = {}, {}
        for line in out.splitlines() if rc == 0 else []:
            if line.startswith("["):
                group = groups.setdefault(line.strip("[]"), {})
            elif "=" in line:
                k, _, v = line.partition("=")
                group[k] = v
        return groups
    serves = said(framework["ref"]).get("Rouge Framework", {}).get("serves", "")
    note("the framework serves, as its source says", serves)
    m = re.fullmatch(r"(\d+)\.(\d+)-\1\.(\d+)", serves)
    _, refs = u(f"flatpak remote-ls --user --app --columns=ref {NAME}")
    needs = {}
    for ref in refs.split():
        ref = ref if ref.startswith("app/") else f"app/{ref}"
        groups = said(ref)
        if f"Extension {framework['extension']}" in groups:
            needs[ref.split("/")[1]] = groups.get("Rouge Framework", {}).get("needs", "")
    note("its apps need", needs)
    checks["the source says which steps the framework serves"] = m is not None
    checks["and that each app on it needs one of them"] = m is not None and APP in needs and all(
        (n := re.fullmatch(r"(\d+)\.(\d+)", v)) and n[1] == m[1] and int(m[2]) <= int(n[2]) <= int(m[3]) for v in needs.values())


def catalogue(u):
    """What a store reads of our source, by the image's own Flatpak (T669)."""
    rc, out = u(f"flatpak update --appstream --user {NAME}")
    note(f"the source's catalogue fetched (rc {rc})", out)
    # remote-ls reads our source's catalogue alone; `search` would also fetch Flathub's.
    _, found = u(f"flatpak remote-ls --user --app --columns=application,name,description,version {NAME}")
    note("flatpak remote-ls", found)
    checks["the catalogue names the TEST app, with its summary and release"] = any(
        row[:2] == [APP, "Sample"] and len(row) == 4 and row[2] and row[3] == RELEASE
        for row in (line.split("\t") for line in found.splitlines()))
    arch = sh("flatpak --default-arch", check=True)[1]
    fetched = u(f'echo "$FLATPAK_USER_DIR/appstream/{NAME}/{arch}/active"')[1].strip()
    try:
        root = ET.parse(f"{fetched}/appstream.xml").getroot()
        own = next(c for c in root.findall("component") if c.findtext("id") == APP)
        release = own.find("releases/release")
        note("its entry", ET.tostring(own, encoding="unicode"))
        said = "".join(own.find("description").itertext()).strip()
        checks["its entry has the description, the version and the day"] = (
            bool(said) and release.get("version") == RELEASE and bool(re.fullmatch(r"\d{4}-\d\d-\d\d", release.get("date"))))
        sizes = {}
        for n in (64, 128):
            with open(f"{fetched}/icons/{n}x{n}/{APP}.png", "rb") as f:
                sizes[n] = struct.unpack(">II", f.read(24)[16:])
        note("its icons", sizes)
        checks["and both its icons are in it"] = sizes == {64: (64, 64), 128: (128, 128)}
    except (OSError, StopIteration, AttributeError, ET.ParseError) as e:
        note("the catalogue could not be read", repr(e))
        checks["its entry has the description, the version and the day"] = False
        checks["and both its icons are in it"] = False


def install(user):
    u = User(user)
    note("the unit's result at sign-in", u.settle())
    s = u.source()
    note("the source, as the sign-in added it", s)
    checks["the sign-in added our source, checked and with no key"] = is_checked(s)
    f = u.source("flathub")
    note("Flathub, beside it", f)
    checks["Flathub is there as before, with its own key"] = f.get("gpg-verify") == "true" and f["key_file"]
    catalogue(u)
    interface(u)
    t = time.time()
    rc, out = u(f"flatpak install --user -y --noninteractive {NAME} {APP}", timeout=2400 if is_stock() else 600)
    note(f"install (rc {rc}, {time.time() - t:.0f} s)", out)
    _, refs = u("flatpak list --user --columns=ref,origin")
    note("installed", refs)
    framework = json.load(open(f"{WORK}/framework.json"))["ref"].split("/", 1)[1]
    # The stock Platform comes from Flatport, as it does for a person (T3093).
    origin = "flatport" if is_stock() else NAME
    said = ("the app and the framework are installed from it, the platform from Flatport" if is_stock()
            else "the app, the framework and the platform are installed from it")
    checks[said] = rc == 0 and all(
        re.search(rf"^{re.escape(r)}\S*\s+{o}$", refs, re.M)
        for r, o in ((APP, NAME), (framework, NAME), ("org.freedesktop.Platform/", origin)))
    checks["the app is the published commit"] = u.installed() == published()
    # As a launcher does: the exported desktop entry's own command.
    _, entry = u(f'sed -n "s/^Exec=//p" "$FLATPAK_USER_DIR/exports/share/applications/{APP}.desktop"')
    note("the exported command", entry)
    # Started with no file: %F is replaced by nothing, between Flatpak's marks.
    entry = re.sub(r" %[fFuU]", "", entry)
    # What the app's helper reads (files/delivery/helper-check.ts): the
    # catalogue of our source as Flatpak fetched it, compressed, in the app's
    # own data folder, which its sandbox sees.
    arch = sh("flatpak --default-arch", check=True)[1]
    # Written from inside the sandbox, by the framework's Node: the stand-in
    # Platform has a shell and little more.
    write = 'require("fs");process.stdin.pipe(fs.createWriteStream(process.env.XDG_DATA_HOME+"/catalog.xml.gz"))'
    rc, out = u(f'gzip -c "$FLATPAK_USER_DIR/appstream/{NAME}/{arch}/active/appstream.xml" | '
                f"flatpak run --user --command=/app/lib/kit/bin/node {APP} -e 'const fs={write}'")
    note(f"the catalogue given to the app (rc {rc})", out)
    u.background("app-delivery-app", f"exec {entry}")
    w = None
    for _ in range(60):
        w = u.windows()
        if w and APP in w:
            break
        time.sleep(1)
    note("windows", w)
    checks["its window is open in the session"] = bool(w) and w.count(APP) == 1
    note("its journal", u.direct("journalctl", "--user", "-u", "app-delivery-app", "-o", "cat", "--no-pager", "-n", "30")[1])
    helper(u, arch)
    _, ps = u("flatpak ps --columns=application,runtime,runtime-branch")
    note("flatpak ps", ps)
    if is_stock():
        stock().platform(u)
    pictures(u)
    if is_stock():
        stock().pictures(u)
    # A sandbox of its own, which reaches the copy that is open (T661). Nobody
    # pressed anything for it here, so whether the window comes to the front
    # is recorded only.
    rc, out = u(f"timeout 30 {entry}")
    time.sleep(2)
    w = u.windows()
    checks["started again while it is open, it ends well and its one window stays"] = rc == 0 and bool(w) and w.count(APP) == 1
    note(f"a second start (rc {rc}); windows after it, focused, asking for attention: {u.windows('focused', 'attention')}", out)


def helper(u, arch):
    """The app's own compiled program (T2068): what the app said it made of the
    catalogue (files/delivery/helper-check.ts)."""
    said = None
    for _ in range(30):
        try:
            with open(f"{u.home}/apps/{APP}/data/helper.json") as f:
                said = json.load(f)
            break
        except OSError:
            time.sleep(1)
    note("the helper, as the app said it", json.dumps(said))
    said = said or {}
    whole, cut = said.get("whole") or {}, said.get("cut") or {}
    rows = [json.loads(row) for row in whole.get("rows", [])]
    checks["the app's appHelper() names the program its package holds"] = said.get("path") == "/app/lib/app/bin/catalog-reader"
    checks["the program reads our source's catalogue and lists the TEST app"] = (
        whole.get("status") == 0 and [(r.get("bundle"), r.get("name")) for r in rows] == [(f"app/{APP}/{arch}/stable", "Sample")])
    checks["and refuses the same catalogue cut short"] = cut.get("status") == 1


def update(user):
    u = User(user)
    u(f"flatpak kill {APP}")
    up = f"flatpak update --user -y --noninteractive {APP}"

    def tried(title, want_new):
        before = u.installed()
        rc, out = u(up)
        now, pub = u.installed(), published()
        note(f"{title}: rc {rc}, installed {before[:12]} -> {now[:12]}, published {pub[:12]}", out)
        return now == pub and now != before if want_new else now == before and now != pub

    trust("a", "b")
    note("version 2, signed with key B alone", publish(version(2), "b"))
    checks["an update signed with the new key is taken while both are trusted"] = tried("both trusted", True)
    trust("b")
    note("version 3, signed with key A alone, A no longer trusted", publish(version(3), "a"))
    checks["an update signed with the withdrawn key is refused"] = tried("A withdrawn", False)
    # The list of contents signed with the good key, the app's commit still not.
    sh(f"flatpak build-update-repo --no-update-appstream --gpg-sign={key('b')} --gpg-homedir={WORK}/gnupg {STATE} && "
       f"{WORK}/app-publish upload {STATE} {SERVED}", check=True)
    checks["and refused under a list signed with the good key"] = tried("A withdrawn, the list signed with B", False)
    note("version 3 again, signed with both", publish(f"{WORK}/built-3", "a", "b"))
    checks["the same version signed with both keys is taken"] = tried("signed with both", True)
    note("rolled back: version 1 published again", publish(f"{WORK}/built", "a", "b"))
    checks["a rollback, the older build published again, is taken"] = tried("rollback", True)
    checks["and gives version 1's files"] = u(f'test ! -e "$(flatpak info --user --show-location {APP})/files/lib/app/version"')[0] == 0
    before = published()
    publish(f"{WORK}/built", "a", "b")
    checks["the same build published again is the same commit, its catalogue entry with it"] = published() == before
    # Another app's metainfo in the place of the app's own: refused, and nothing added.
    bad = version("bad-metainfo", metainfo=True)
    rc, out = sh(f"{WORK}/app-publish sign {bad} {STATE} --key {key('a')} --key {key('b')}")
    note("a metainfo with another app's id", out)
    checks["a metainfo with another app's id is refused in a sentence, and nothing is added"] = (
        rc == 1 and "another app's id" in out and published() == before)
    _, n = sh(f"for r in $(ostree --repo={STATE} refs); do echo $r $(ostree --repo={STATE} show --gpg-homedir={WORK}/gnupg $r | sed -n 's/^Found \\([0-9]*\\) signature.*/\\1/p'); done")
    note("signatures of each newest commit, after the same was published twice", n)
    counts = [line.split()[-1] for line in n.splitlines() if re.match(r"(app|runtime|appstream2?)/", line)]
    checks["each newest commit has its two signatures, once each"] = len(counts) >= 4 and set(counts) == {"2"}
    w = f"{WORK}/app-publish"
    rc, out = sh(f"exec 8> {STATE}.lock; flock -n 8; {w} sign {WORK}/built {STATE} --key {key('a')} --key {key('b')} 8>&-")
    checks["a second publication at the same time is refused"] = rc == 1 and "another publication holds" in out
    rc, out = sh(f"{w} sign {WORK}/built {STATE} --key {key('a')}")
    checks["one signature is refused"] = rc == 1 and "two different --key" in out
    # A list that carries a key or another address, on copies of the state.
    # Signed with a good key: one that is not is refused for that alone.
    signed = f"--gpg-sign={key('b')} --gpg-homedir={WORK}/gnupg"
    for name, option in (("gpg-keys", f"--gpg-import={WORK}/a.gpg"), ("redirect-url", "--redirect-url=http://127.0.0.1:1/")):
        bad, served = f"{WORK}/state-{name}", f"{WORK}/served-{name}"
        sh(f"cp -a {STATE} {bad} && flatpak build-update-repo --no-update-appstream {signed} {option} {bad}", check=True)
        sign = sh(f"{w} sign {WORK}/built {bad} --key {key('a')} --key {key('b')}")
        sh(f"ostree --repo={bad} config unset --group=flatpak {name}", check=True)
        upload = sh(f"{w} upload {bad} {served}")
        note(f"a list of contents with {name}: signed again, then uploaded", (sign, upload))
        checks[f"a list of contents with {name} is neither signed nor uploaded"] = (
            sign[0] == upload[0] == 1 and f"would put {name}" in sign[1] and f"has {name}" in upload[1] and not os.listdir(served))


def repair(user):
    u = User(user)
    repo = '--repo="$FLATPAK_USER_DIR/repo"'
    g = f"--group='remote \"{NAME}\"'"
    faults = {
        "commit check off": f"ostree {repo} config set {g} gpg-verify false",
        "list check off": f"ostree {repo} config set {g} gpg-verify-summary false",
        "both off, by Flatpak's own command": f"flatpak remote-modify --user --no-gpg-verify {NAME}",
        "both unset (a crash inside flatpak remote-add)": f"ostree {repo} config unset {g} gpg-verify; ostree {repo} config unset {g} gpg-verify-summary",
        "another address": f"ostree {repo} config set {g} url http://127.0.0.1:1/",
        "another key named": f"ostree {repo} config set {g} gpgkeypath /var/tmp/x.gpg",
        "a key file in the account": f'cp {WORK}/a.gpg "$FLATPAK_USER_DIR/repo/{NAME}.trustedkeys.gpg"',
    }
    for title, cmd in faults.items():
        rc, out = u(cmd)
        broken = u.source()
        result = u.sign_in_unit()
        s = u.source()
        checks[f"repaired: {title}"] = not is_checked(broken) and is_checked(s) and result == "success"
        if not checks[f"repaired: {title}"]:
            note(f"NOT repaired: {title} (rc {rc}, unit {result})", f"{out}\n{broken}\n{s}")
    u(f"flatpak remote-modify --user --disable {NAME}; ostree {repo} config set {g} gpg-verify false")
    u.sign_in_unit()
    s = u.source()
    checks["a source the user disabled is repaired and stays disabled"] = is_checked(s) and s.get("xa.disable") == "true"
    u(f"flatpak remote-modify --user --enable {NAME}")
    checks["the app is still installed and updates from it"] = u(f"flatpak update --user -y --noninteractive {APP}")[0] == 0 and u.installed() == published()

    # Killed at 24 moments of its run, from nothing: never there unchecked.
    # Its whole run is timed first, on this machine, and the kills are spread
    # from its start to 120 % of that, so that a slow machine sees them all.
    gone = f"ostree {repo} remote delete --if-exists {NAME}"
    run = f"{SCRIPT} /nonexistent {SOURCES}"
    _, out = u(f"{gone}; a=$(date +%s%N); {run}; echo ns=$(( $(date +%s%N) - a ))")
    whole = int(re.search(r"^ns=(\d+)$", out, re.M).group(1)) / 1e9
    seen, order = {"absent": 0, "checked": 0, "unchecked": 0}, ""
    for i in range(24):
        # Not 0, which is no limit to timeout.
        u(f"{gone}; timeout -s KILL {max(0.001, whole * 1.2 * i / 23):.3f} {run}")
        s = u.source()
        what = "absent" if "url" not in s and len(s) == 1 else "checked" if is_checked(s) else "unchecked"
        seen[what] += 1
        order += {"absent": "-", "checked": "c", "unchecked": "X"}[what]
    note(f"the script's whole run: {whole * 1000:.0f} ms; killed 24 times, from 1 to {whole * 1200:.0f} ms after its start", f"{seen} {order}")
    checks["killed at any moment, it leaves no unchecked source"] = seen["unchecked"] == 0 and seen["absent"] > 0 and seen["checked"] > 0
    u.sign_in_unit()
    checks["and the next sign-in adds it"] = is_checked(u.source())

    d = f"{u.home}/files/dl-remotes"
    rc, out = u(f"mkdir -p {d} && printf '[Flatpak Repo]\\nUrl={URL}\\n' > {d}/nokey.flatpakrepo; {SCRIPT} {d} /nonexistent; echo rc=$?; "
                f"flatpak remotes --user --show-disabled --columns=name; rm -rf {d}")
    note("a .flatpakrepo with no key", out)
    checks["a .flatpakrepo with no key is not added"] = "rc=1" in out and "holds no key" in out and "\nnokey" not in out
    _, files = u('find "$FLATPAK_USER_DIR/repo" -maxdepth 1 -name "*.gpg"')
    note("key files in the account", files)
    checks["the only key files in the account are Flathub's and Flatport's"] = sorted(os.path.basename(f) for f in files.splitlines()) == ["flathub.trustedkeys.gpg", "flatport.trustedkeys.gpg"]


# An installed app's seven folders in ~/apps/<id> (T756, os/docs/apps.md).
OWN = ("data", "config", ".local/state", "sandbox", "cache", "tmp", "reserved")

# Run in an app's sandbox as `sh -c LOOK x <the person's folder> <the test's
# folder in it>`: builtins only, as the stand-in platform has a shell and
# little more. A folder of the app's own counts when it is a mount of its own,
# where the app's variable leads, and takes a file.
LOOK = r"""
if [ -e "$1" ]; then echo user=seen; else echo user=not-there; fi
if read -r l < "$2/chosen.txt"; then echo "read=$l"; fi 2>/dev/null
if echo x > "$2/by-$FLATPAK_ID"; then echo written; fi 2>/dev/null
app=${XDG_DATA_HOME%/*}
own() {
  [ "$2" = "$app/$1" ] || { echo "elsewhere=$1 $2"; return; }
  m=no
  while read -r _ _ _ _ at _; do [ "$at" = "$2" ] && m=yes; done < /proc/self/mountinfo
  if [ $m = yes ] && echo x > "$2/dl4-own"; then echo "own=$1"; else echo "not-own=$1 mount=$m"; fi
}
own data "$XDG_DATA_HOME"; own config "$XDG_CONFIG_HOME"; own .local/state "$XDG_STATE_HOME"
own sandbox "$app/sandbox"; own cache "$XDG_CACHE_HOME"; own tmp "$TMPDIR"; own reserved "$ROUGE_RESERVED_DIR"
echo done
"""


def lets_folder(*apps):
    """The computer's grant file (os/docs/flatpak-ceiling.md) for each: the
    person's folder, which the image's override asks for, passes the ceiling."""
    os.makedirs(GRANTS, exist_ok=True)
    for app in apps:
        with open(f"{GRANTS}/{app}", "w") as f:
            f.write("rouge-flatpak-grant 1\nfilesystem ~/files\n")
        os.chmod(f"{GRANTS}/{app}", 0o644)


def folder(user):
    """What the person's folder is to an app of ours that needs none (T701,
    os/files/flatpak/no-folders.list) and to anyone's app; then a file given
    to ours through its exported entry, as a file manager gives one."""
    u = User(user)
    dies_at_start(user)
    u(f"flatpak kill {APP}")
    d = f"{u.home}/files/dl-folder"
    u(f"mkdir -p {d} && echo the-chosen-one > {d}/chosen.txt && echo the-neighbour > {d}/neighbour.txt")
    checks["the image carries an override of its own for our app"] = (
        os.path.realpath(f"/var/lib/flatpak/overrides/{APP}") == f"{OVERRIDES}/{APP}"
        and not os.path.exists(f"{OVERRIDES}/{ORDINARY}"))
    # Neither asks for the person's folder, so nobody is asked about it: root's
    # grant lets it through for both, and the image's override keeps it from ours.
    lets_folder(APP, ORDINARY)
    rc, out = u(f"flatpak install --user -y --noninteractive {NAME} {ORDINARY}", timeout=600)
    checks["an ordinary app is installed beside it"] = rc == 0
    if rc:
        note("the ordinary app's install", out)
    with open(f"{WORK}/look.sh", "w") as f:
        f.write(LOOK)
    os.chmod(f"{WORK}/look.sh", 0o644)
    seen, own = {}, {}
    for app in (APP, ORDINARY):
        _, seen[app] = u(f"flatpak run --user --command=sh {app} -c \"$(cat {WORK}/look.sh)\" x {u.home}/files {d} 2>&1")
        note(f"the person's folder and its own, seen from {app}", seen[app])
        top = f"{u.home}/apps/{app}"
        own[app] = [k for k in OWN if os.path.isfile(f"{top}/{k}/dl4-own")]
    note("the folders in apps/<id> that hold what the app wrote", own)
    here = sorted(os.listdir(d))
    note("in the folder after both", here)
    all_own = [f"own={k}" for k in OWN]
    checks["our app does not see the person's folder"] = (
        seen[APP].splitlines()[:1] == ["user=not-there"] and f"by-{APP}" not in here)
    checks["our app keeps its seven folders, and nothing else differs"] = (
        seen[APP].splitlines() == ["user=not-there", *all_own, "done"] and own[APP] == list(OWN))
    checks["an ordinary app still reads and writes the person's folder, beside its own seven"] = (
        seen[ORDINARY].splitlines() == ["user=seen", "read=the-chosen-one", "written", *all_own, "done"]
        and f"by-{ORDINARY}" in here and own[ORDINARY] == list(OWN))

    # A file opened with it: GIO starts the exported entry, and Flatpak hands
    # the file over through the document portal.
    _, entry = u(f'sed -n "s/^Exec=//p" "$FLATPAK_USER_DIR/exports/share/applications/{APP}.desktop"')
    note("the exported command", entry)
    u.background("app-delivery-open", f'gio launch "$FLATPAK_USER_DIR/exports/share/applications/{APP}.desktop" {d}/chosen.txt; sleep 90')
    given = None
    for _ in range(60):
        given = next((m for m in map(document, processes()) if m), None)
        w = u.windows()
        if given and w and APP in w:
            break
        time.sleep(1)
    note("the path the app was given", given)
    note("windows", w)
    checks["a file opened through its entry starts it, with a document's path"] = bool(given) and bool(w) and APP in w
    if not given:
        # Not the unit's alone: Flatpak has moved the app to a scope of its own.
        note("the user's journal", u.direct("journalctl", "--user", "-o", "cat", "--no-pager", "-n", "40")[1])
        return
    # The app is open. Another app, from its own sandbox and let through to it
    # by the bus proxy, asks it to come forward, as a second start of it would
    # (T661): the app itself refuses, by name.
    # The image's Flatpak widens no app's bus by --talk-name alone: a grant of
    # root's says it too, for this call only.
    grant = f"/var/lib/rouge/flatpak/grants/{ORDINARY}"
    os.makedirs(os.path.dirname(grant), exist_ok=True)
    with open(grant, "w") as f:
        f.write(f"rouge-flatpak-grant 1\n# T661: this run only\ntalk {APP}\n")
    os.chmod(grant, 0o644)
    _, out = u(f"flatpak run --user --talk-name={APP} --command=gdbus {ORDINARY} call --session --timeout 20 "
               f"--dest {APP} --object-path /{APP.replace('.', '/')} --method org.freedesktop.Application.Activate '@a{{sv}} {{}}' 2>&1")
    os.unlink(grant)
    note("another app's launch of it, from that app's sandbox", out)
    checks["a launch from another app's sandbox is refused by the app, as not a copy of it"] = "com.rougeos.Launch.NotACopy" in out
    beside = os.path.dirname(given)
    # Read by the app itself: another start of the same id, a shell this time.
    _, out = u(f"flatpak run --user --command=sh {APP} -c '"
               f'if read -r l < {given}; then echo "read=$l"; fi; for f in {beside}/*; do echo "beside=$f"; done; '
               f"for f in {beside}/neighbour.txt {d}/neighbour.txt {d}/chosen.txt; do if [ -e $f ]; then echo \"seen=$f\"; fi; done; echo done' 2>&1")
    note("the document and what is beside it, from the app", out)
    checks["the app reads that file"] = "read=the-chosen-one" in out.splitlines()
    checks["and not its neighbour, by either path"] = out.splitlines()[1:] == [f"beside={given}", "done"]
    # Recorded, not judged (T625 asks the owner about it): the entry's own
    # way of handing over always gives the right to write.
    _, out = u(f"flatpak run --user --command=sh {APP} -c 'if echo by-the-app >> {given}; then echo written; fi' 2>&1; tail -n 1 {d}/chosen.txt")
    note("writing to the document (recorded)", out)
    u(f"flatpak kill {APP}; rm -rf {d}")


FILES, TRIAL = "com.rougeos.Files", "org.example.FilesTrial"


def dies_at_start(user):
    """An app of the image that crashes before it has its name (T714): its
    unit, given a program that does, in place of its own. Without the unit's
    own answer the caller would be held for the bus's 120 s."""
    u = User(user)
    unit = f"app-{FILES}.service"
    drop = f"/run/user/{pwd.getpwnam(user).pw_uid}/systemd/user/{unit}.d"
    os.makedirs(drop, exist_ok=True)
    shutil.chown(os.path.dirname(drop), user)
    shutil.chown(drop, user)
    with open(f"{drop}/t714.conf", "w") as f:
        f.write("[Service]\nExecStart=\nExecStart=/bin/sh -c 'sleep 0.3; kill -SEGV $$$$'\n")
    u(f"systemctl --user daemon-reload; systemctl --user stop {unit}; systemctl --user reset-failed {unit}")
    try:
        t = time.monotonic()
        # One call and nothing before it: `gdbus call` asks what the name offers first, and its call
        # can then reach the unit's answer as that leaves, which the bus says as NoReply. busctl prints
        # an error's message alone: DidNotStart's is the app's id.
        rc, out = u.direct("busctl", "--user", "--timeout=30", "call", FILES, f"/{FILES.replace('.', '/')}",
                           "org.freedesktop.Application", "Activate", "a{sv}", "0", timeout=60)
        took = time.monotonic() - t
        note(f"a launch of Files, which crashes at its start (rc {rc}, {took:.2f} s)", out)
        checks["a launch of an app that crashes at its start is answered, with the app's name"] = (
            out == f"Call failed: {FILES}" and took < 10)
    finally:
        shutil.rmtree(drop)
    u(f"systemctl --user daemon-reload; systemctl --user stop {unit}; systemctl --user reset-failed {unit}")
    rc, out = u(f"systemctl --user start {unit} && systemctl --user is-active {unit}")
    checks["and the app starts again once it can"] = rc == 0 and out.splitlines()[-1:] == ["active"]
    if rc:
        note("the start after it", u.direct("journalctl", "--user", "-u", unit, "-o", "cat", "--no-pager", "-n", "20")[1])


MARKER, OTHER_NAME = "SharedHomeMarker.txt", "SharedHomeRenamed.txt"
# As the user: what the compositor's control socket answers to a request, and
# the sha256 of the picture that follows it, if one does.
ASK = """import hashlib, json, os, socket, sys
rt = os.environ["XDG_RUNTIME_DIR"]
n = sorted(x for x in os.listdir(rt) if x.startswith("wayland-") and x.endswith(".control"))[0]
s = socket.socket(socket.AF_UNIX); s.settimeout(20); s.connect(os.path.join(rt, n))
s.sendall(sys.argv[1].encode() + b"\\n")
f = s.makefile("rb")
r = json.loads(f.readline())
if r.get("bytes"):
    r["sha256"] = hashlib.sha256(f.read(r["bytes"])).hexdigest()
print(json.dumps(r))
"""


def beside(user, step):
    """Files under a trial's id beside the image's Files (T1238): one step.
    `baseline` installs the trial from a repository that only this test has;
    each other opens or closes one window, then os/tests/app-data-apart.py
    reads what each app keeps. While an app's window is the only one of Files,
    the marker in the person's folder is renamed and named back: its window
    showed the name if its picture changes.

    Nobody presses anything to open these windows, so one opens in front only
    while no window has the keyboard, and else under the one that has it. The
    session's first windows are closed for that; then the image's is in front,
    and the trial's under it until the image's is closed."""
    u = User(user)
    home, report = f"{u.home}/files", f"/run/user/{pwd.getpwnam(user).pw_uid}/dl5.json"

    def places(app):
        """Where its windows are; None when the windows could not be read, or
        one of its has no place yet: it is listed before its first picture."""
        seen = u.windows("x", "y", "width", "height")
        if seen is None:
            return None
        own = [w[1:] for w in seen if w[0] == app]
        return None if any(None in place for place in own) else own

    def wait(ready, seconds=60):
        """Whether `ready` held in that time. It is not asked again once it
        held: the reader takes each step once."""
        end = time.time() + seconds
        while not ready():
            if time.time() >= end:
                return False
            time.sleep(0.5)
        return True

    def picture(rect):
        """The window's picture once it has come to rest."""
        last = None
        for _ in range(20):
            _, out = u.direct("python3", "-c", ASK, json.dumps({"cmd": "picture", "rect": rect}))
            try:
                now = json.loads(out.splitlines()[-1]).get("sha256")
            except (ValueError, IndexError):
                now = None
            if now and now == last:
                return now
            last = now
            time.sleep(0.7)
        note("no picture at rest", out)
        return None

    def shows_the_marker(app):
        rect = places(app)[0]
        at_first = picture(rect)
        u(f"mv {home}/{MARKER} {home}/{OTHER_NAME}")
        changed = wait(lambda: picture(rect) not in (None, at_first), 15)
        u(f"mv {home}/{OTHER_NAME} {home}/{MARKER}")
        note(f"{app}, the marker named back: the picture is the first again (recorded)", wait(lambda: picture(rect) == at_first, 15))
        return at_first is not None and changed

    def is_open(app):
        """One window, and where its close button is: the framework's place
        for it (kit/packages/components/src/windowFrame.tsx, lightStart)."""
        if not wait(lambda: len(places(app) or []) == 1):
            note(f"{app} opened no window", u("journalctl --user -o cat --no-pager -n 200 | grep -v -e '^run-p' -e 'Started .systemd-run' | tail -n 25")[1])
            return False
        place = places(app)
        if place:
            more["close"] = [place[0][0] + 24, place[0][1] + 24]
        return bool(place)

    def open_image():
        """The call that its desktop entry stands for (DBusActivatable), by a
        caller that stays for the answer: `gio launch` ends as it has sent it,
        and the framework refuses a caller whose process it cannot read."""
        rc, out = u(f"busctl --user --timeout=25 call {FILES} /{FILES.replace('.', '/')} org.freedesktop.Application Activate 'a{{sv}}' 0")
        note(f"the launch of the image's (rc {rc})", out)

    def open_trial():
        return u.background(f"app-delivery-{step}", f"exec flatpak run --user {TRIAL}")

    def reads():
        """The reader's word for this step, once what the window left is saved
        (its size, too, a moment after it opened: the next step's reading
        would take that for the other app's doing)."""
        time.sleep(3)
        said = []

        def holds():
            rc, out = u(f"python3 -I /run/apprepo/app-data-apart.py {step} {report}")
            said[:] = [out]
            return rc == 0
        ok = wait(holds, 20)
        note(f"the reader, at {step}", said[0])
        return ok

    if step == "baseline":
        u(f"flatpak kill {APP}; printf generated > {home}/{MARKER}")
        note("published for this test, signed with both keys", publish("/run/apprepo/tests", "a", "b"))
        interface(u)
        rc, out = u(f"flatpak install --user -y --noninteractive {NAME} {TRIAL}", timeout=600)
        # The framework's packages cannot ask for the person's files yet.
        lets_folder(TRIAL)
        checks["the trial is installed beside the image's Files"] = rc == 0 and os.path.isdir("/usr/lib/rouge/apps/files")
        note("installed", out + "\n" + u("flatpak list --user --columns=ref,active")[1])
        _, out = u(f"flatpak run --user --command=sh {TRIAL} -c 'read -r l < {home}/{MARKER}; echo \"read=$l\"; echo \"data=$XDG_DATA_HOME\"' 2>&1")
        note("the person's folder and the data folder, from the trial's sandbox", out)
        checks["the trial reaches the person's folder"] = "read=generated" in out.splitlines()
        u("systemctl --user stop 'app-com.rougeos.Demo@*.service' 'app-com.rougeos.Tasks@*.service'")
        checks["no window is left that could cover theirs"] = wait(lambda: u.windows() == [], 20)
        checks["neither has a window or a saved one"] = places(FILES) == places(TRIAL) == [] and reads()
        return
    app = TRIAL if step.endswith("trial") else FILES
    who = "the trial's" if app == TRIAL else "the image's"
    if step == "reopen-trial":
        u(f"flatpak kill {TRIAL}; systemctl --user restart app-{FILES}.service")
        checks["both were ended, and neither opens a window by itself"] = (
            u.direct("systemctl", "--user", "is-active", f"app-{FILES}.service")[0] == 0
            and not wait(lambda: places(FILES) or places(TRIAL), 5) and places(FILES) == places(TRIAL) == [])
    if step.startswith("close"):
        checks[f"{who} window closes at its button"] = wait(lambda: places(app) == [], 20)
    else:
        (open_trial if app == TRIAL else open_image)()
        opens = f"{who} window opens" + (" again" if step.startswith("reopen") else "")
        checks[opens] = is_open(app)
        if not checks[opens]:
            return
    checks[f"{step}: only {who} own data has changed, by that window"] = reads()
    # The one app whose window is alone now.
    alone = {"image": FILES, "close-image": TRIAL}.get(step)
    if alone:
        checks[f"{'the trial' if alone == TRIAL else 'the image'}'s window shows the person's folder"] = is_open(alone) and shows_the_marker(alone)
    if step == "reopen-image":
        note("windows", u.windows("x", "y", "width", "height", "focused"))
        u(f"flatpak kill {TRIAL}; rm -f {home}/{MARKER} {report}")


def terminal(user, step):
    """The framework's terminal control in the installed TEST app (T2811;
    os/files/delivery/terminal-check.tsx). `open` starts the app so that it
    shows the control over a real program; the test then types, from outside;
    `read` says what reached that program and puts the app back."""
    u = User(user)
    own = f"{u.home}/apps/{APP}/data"

    def wait(ready, seconds=60):
        end = time.time() + seconds
        while not ready():
            if time.time() >= end:
                return False
            time.sleep(0.5)
        return True

    if step == "open":
        u(f"flatpak kill {APP}; systemctl --user stop 'app-com.rougeos.Demo@*.service' 'app-com.rougeos.Tasks@*.service'")
        checks["no window is left that could take the keys"] = wait(lambda: u.windows() == [], 20)
        u(f"rm -f {own}/ready {own}/typed; touch {own}/terminal-check")
        _, entry = u(f'sed -n "s/^Exec=//p" "$FLATPAK_USER_DIR/exports/share/applications/{APP}.desktop"')
        u.background("app-delivery-terminal", "exec " + re.sub(r" %[fFuU]", "", entry))
        seen = []

        def placed():
            seen[:] = [w[1:] for w in u.windows("x", "y", "width", "height") or [] if w[0] == APP]
            return len(seen) == 1 and None not in seen[0] and os.path.exists(f"{own}/ready")
        checks["the app shows the terminal control, and its program is started"] = wait(placed)
        if checks["the app shows the terminal control, and its program is started"]:
            more["window"] = seen[0]
        return
    typed = []

    def reached():
        try:
            typed[:] = [open(f"{own}/typed").read()]
        except OSError:
            return False
        return typed == ["rouge"]
    checks["what was typed into the terminal reached the program"] = wait(reached, 20)
    note("what the program read", typed)
    note("its journal", u.direct("journalctl", "--user", "-u", "app-delivery-terminal", "-o", "cat", "--no-pager", "-n", "30")[1])
    u(f"flatpak kill {APP}; rm -f {own}/terminal-check {own}/ready {own}/typed")
    # No window left is an empty list; None is that they could not be read.
    checks["the app is closed again"] = wait(lambda: (w := u.windows()) is not None and APP not in w, 20)


def processes():
    """The command line of every process, as a list of its words."""
    for p in os.listdir("/proc"):
        if p.isdigit():
            try:
                yield open(f"/proc/{p}/cmdline", "rb").read().decode(errors="replace").split("\0")
            except OSError:
                pass


def document(words):
    """The document portal's path that the framework's start was given."""
    if "--files" in words:
        return next((w for w in words[words.index("--files"):] if re.fullmatch(r"/run/user/\d+/doc/[^/]+/chosen\.txt", w)), None)
    return None


if __name__ == "__main__":
    t0 = time.time()
    try:
        {"setup": setup, "install": install, "update": update, "repair": repair, "folder": folder, "beside": beside, "terminal": terminal,
         "trial": lambda user: stock().trial(user)}[sys.argv[1]](*sys.argv[2:])
    except Exception as e:  # noqa: BLE001
        checks[f"{sys.argv[1]} ran to its end"] = False
        note("stopped", f"{type(e).__name__}: {e}")
    evidence.append(f"({sys.argv[1]}: {time.time() - t0:.0f} s)")
    print(json.dumps({"checks": checks, "evidence": "\n".join(evidence), **more}))
