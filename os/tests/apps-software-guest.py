"""F31: Software in its sandbox (task T516, os/docs/apps-service.md), a part of
F14's run: apps-service-guest.py calls sandboxed() with its source served and
its catalogue fetched. Pushed to the guest as software.py.

Software itself (delivery/app-store.bst, opened in G7) is out of the way here,
with the image's other apps: a stand-in with its id is put where they are
installed, as F17 does (flatpak-guest.py, kept()). Its
platform gets the machine's Python, to talk to the socket with. What it may
have comes from the image alone: the file that names it, the list of kept ids,
and the grant and the override that the start of the computer put in place.
"""
import glob
import hashlib
import json
import os
import shutil
import struct
import subprocess
import sys
import sysconfig
import time
import zlib

import fg

STORE = "com.rougeos.Store"
# Another app of the image: it gets nothing by being there. Its id is one kept
# for the image, so that it runs with the image's platform as Software does, not
# with the person's copy.
OTHER = "com.rougeos.Beside"
SOCKET = "xdg-run/rouge-apps/apps:ro"
INSTALLATION = "fg-software"
CONF = f"/etc/flatpak/installations.d/{INSTALLATION}.conf"
# What the text is padded to, for the time it takes and to be cut in: more than
# the socket holds, and about what a large catalogue is.
LARGE = 8 << 20

# The stand-in in the service's test source: an app that asks for the socket as
# Software must, with a catalogue entry and its pictures.
EXPORT = r"""
dir=$1 repo=$2/repo name=$3 id=$4 arch=$(flatpak --default-arch)
sign=(--gpg-sign="$(gpg --homedir "$2/gnupg" --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ { print $10; exit }')" --gpg-homedir="$2/gnupg")
p=org.rouge.Test.Platform/$arch/1
mkdir -p "$dir/export" "$dir/files/share/app-info/xmls"
printf '[Application]\nname=%s\nruntime=%s\nsdk=%s\ncommand=python3\n\n[Context]\nfilesystems=xdg-run/rouge-apps/apps:ro;\n' $id $p $p > "$dir/metadata"
printf '<?xml version="1.0" encoding="UTF-8"?><components version="0.8" origin="flatpak"><component type="desktop-application"><id>%s</id><name>%s</name><summary>Stands in</summary><bundle type="flatpak">app/%s/%s/stable</bundle><icon type="cached" height="64" width="64">%s.png</icon><icon type="cached" height="128" width="128">%s.png</icon></component></components>' \
  $id "$name" $id $arch $id $id | gzip -n > "$dir/files/share/app-info/xmls/$id.xml.gz"
flatpak build-export "${sign[@]}" "$repo" "$dir" stable >/dev/null
flatpak build-update-repo "${sign[@]}" "$repo" >/dev/null
chmod -R a+rX "$repo"
"""

# What runs in the sandbox, as `fg-software.py MODE`. Each prints one line of
# JSON for each thing that it has to say.
CLIENT = r"""
import base64, hashlib, json, os, socket, sys, time
FOLDER = os.environ["XDG_RUNTIME_DIR"] + "/rouge-apps"

class Call:
    def __init__(self, method=None, parameters=None, more=False):
        self.s, self.rest = socket.socket(socket.AF_UNIX), b""
        self.s.settimeout(60)
        self.s.connect(FOLDER + "/apps")
        if method:
            call = {"method": "com.rougeos.Apps." + method, "parameters": parameters or {}, **({"more": True} if more else {})}
            try:
                self.s.sendall(json.dumps(call).encode() + b"\0")
            except OSError:
                pass  # refused before it was read: the answer is there

    def next(self):
        while b"\0" not in self.rest:
            piece = self.s.recv(65536)
            if not piece:
                return {"closed": True}
            self.rest += piece
        one, self.rest = self.rest.split(b"\0", 1)
        return json.loads(one)

    def all(self):
        answers = [self.next()]
        while answers[-1].get("continues"):
            answers.append(self.next())
        return answers

def said(answer):
    return answer.get("error", "").rsplit(".", 1)[-1] or answer.get("parameters", {}).get("end") or "answered"

def marks():
    listed = Call("List").next()["parameters"]
    source = next(x for x in listed["sources"] if x["name"] == "rouge-test")
    return listed, {"source": "rouge-test", "source_mark": source["mark"], "catalogue_mark": source["catalogue"]["mark"]}

def text(of, pause=0):
    call, got, start = Call("Text", of, True), b"", time.time()
    answers = [call.next()]
    if pause:
        print(json.dumps({"first": len(answers[0].get("parameters", {}).get("bytes", ""))}), flush=True)
        time.sleep(pause)
    while answers[-1].get("continues"):
        got += base64.b64decode(answers[-1]["parameters"]["bytes"])
        answers.append(call.next())
    size = answers[0].get("parameters", {}).get("size")
    return {"end": said(answers[-1]), "parts": len(answers) - 1, "bytes": len(got), "size": size,
            "sha256": hashlib.sha256(got).hexdigest(), "ms": round((time.time() - start) * 1000)}

def art(size, of):
    start = time.time()
    answers = Call("Art", {"size": size, **of}, True).all()
    pictures = [a["parameters"]["picture"] for a in answers if "picture" in a.get("parameters", {})]
    seen = {p["item"]: (p.get("kind"), hashlib.sha256(base64.b64decode(p["bytes"])).hexdigest()) if "bytes" in p else (p.get("bytes_missing"), None)
            for p in pictures}
    return {"end": said(answers[-1]), "pictures": [seen[i] for i in sorted(seen)], "ms": round((time.time() - start) * 1000)}

def show(**what):
    print(json.dumps(what), flush=True)

mode, given = sys.argv[1], [json.loads(a) for a in sys.argv[2:]]
if mode == "look":
    with open("/.flatpak-info") as f:
        path = next(line.partition("=")[2].strip() for line in f if line.startswith("app-path="))
    show(folder=sorted(os.listdir(FOLDER)) if os.path.isdir(FOLDER) else None, path=path,
         person=[os.path.exists(a) for a in given])
elif mode == "refused":
    show(list=said(Call("List").next()))
elif mode == "use":
    listed, of = marks()
    store = next(a for a in listed["apps"] if a["id"] == "com.rougeos.Store")
    installed = {"installed": [{"id": store["id"], "place": store["place"], "commit": store["commit"]}]}
    name = "com.rougeos.Store.png"
    show(marks=of, app=[store["place"], store["in_image"]], watch=said(Call("Watch").next()),
         other=[said(Call(m, p).next()) for m, p in (("Look", {"id": "org.rouge.Test", "source": "rouge-test"}), ("Settings", {}), ("Access", {"id": "org.rouge.Test"}))],
         text=text(of), catalogue=[art(s, {"catalogue": {**of, "names": [name, "org.rouge.Gone.png"]}}) for s in (64, 128)],
         installed=[art(s, installed) for s in (64, 128)])
elif mode == "full":
    # One after the other, so that the third is the third.
    watches, watched = [], []
    for _ in range(3):
        watches.append(Call("Watch", more=True))
        watched.append(said(watches[-1].next()))
    time.sleep(0.5)
    # Two watches, and six connections that say nothing: eight.
    silent = [Call() for _ in range(6)]
    time.sleep(0.5)
    show(watched=watched, ninth=said(Call("List").next()))
    time.sleep(5)
    for c in watches + silent:
        c.s.close()
    time.sleep(0.5)
    show(after=said(Call("List").next()))
elif mode == "slow":
    show(text=text(given[0], 3))
elif mode == "old":
    names = {"catalogue": {**given[0], "names": ["com.rougeos.Store.png"]}}
    _, now = marks()
    show(old=[text(given[0])["end"], art(64, names)["end"]], new=text(now), now=now)
elif mode == "measure":
    _, of = marks()
    names = {"catalogue": {**of, "names": ["com.rougeos.Store.png"] * 24}}
    show(text=[text(of) for _ in range(5)], art=[art(64, names)["ms"] for _ in range(5)], large=art(128, names)["ms"])
"""


def png(side):
    """A picture that does not pack: about the size that a real one has."""
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    rows = b"".join(b"\0" + os.urandom(side * 3) for _ in range(side))
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", side, side, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b"")


def export(work, repo, icons, name, app=STORE):
    tree = f"{work}/store"
    shutil.rmtree(tree, ignore_errors=True)
    for side, picture in icons.items():
        folder = f"{tree}/files/share/app-info/icons/flatpak/{side}x{side}"
        os.makedirs(folder)
        with open(f"{folder}/{app}.png", "wb") as f:
            f.write(picture)
    return fg.sh(["bash", "-euc", EXPORT, "export", tree, repo, name, app], timeout=300)


def give_python(files):
    """The machine's Python in the stand-in platform's folder, which is the
    sandbox's /usr."""
    stdlib = sysconfig.get_path("stdlib")
    shutil.copytree(stdlib, f"{files}{stdlib.removeprefix('/usr')}", dirs_exist_ok=True, symlinks=True,
                    ignore=shutil.ignore_patterns("test", "tests", "config-*", "site-packages", "__pycache__", "idlelib", "tkinter"))
    python = os.path.realpath(sys.executable)
    os.makedirs(f"{files}/bin", exist_ok=True)
    shutil.copy(python, f"{files}/bin/python3")
    needs = set()
    for binary in [python, *glob.glob(f"{stdlib}/lib-dynload/*.so")]:
        for line in subprocess.run(["ldd", binary], capture_output=True, text=True).stdout.splitlines():
            found = line.split("=>")[-1].split("(")[0].strip()
            if found.startswith("/"):
                needs.add(found)
    for path in needs:
        # By the name it is asked for, in the folder of /usr that it is in.
        there = f"{files}{os.path.join(os.path.realpath(os.path.dirname(path)), os.path.basename(path)).removeprefix('/usr')}"
        if not os.path.exists(there):
            os.makedirs(os.path.dirname(there), exist_ok=True)
            shutil.copy(path, there)


def lines(out):
    said = {}
    for line in out.splitlines():
        if line.startswith("{"):
            said.update(json.loads(line))
    return said


def sandboxed(s, note, evidence, grant, source, repo, work):
    """`grant` is F14's: root grants an app one thing, and gets what takes it
    back."""
    user, home = s.user, f"/home/{s.user}"
    share, image = f"{work}/share-software", f"{fg.CEIL_SHARE}/core"
    out_file = f"{home}/user/fg-software.out"

    named = fg.sh(f"sed '1d; /^#/d; /^$/d' {fg.CEIL_SHARE}/software; stat -c '%U %a %F' {fg.CEIL_GRANTS}/{STORE} && "
                  f"cmp {fg.CEIL_SHARE}/grants/{STORE} {fg.CEIL_GRANTS}/{STORE} && echo same")
    # The reset (and the host entry it implies) and the socket, nothing else.
    override = fg.sh(f"cat /var/lib/flatpak/overrides/{STORE}")
    note("F31: the image names Software, and the start of the computer put its grant and its override in place",
         named[1].splitlines() == [STORE, "root 644 regular file", "same"]
         and len(override[1].split()) == 2 and override[1].split()[0] == "[Context]"
         and sorted(filter(None, override[1].split()[1].removeprefix("filesystems=").split(";")))
         == sorted(["!host", "!host:reset", SOCKET]), (named, override))

    # As an older image's grant, or a changed one, would be found at a start;
    # then what the start of the computer does with this image's tmpfiles.
    step = fg.sh(f"echo 'filesystem xdg-run/rouge-apps:ro' >> {fg.CEIL_GRANTS}/{STORE} && ! cmp -s {fg.CEIL_SHARE}/grants/{STORE} {fg.CEIL_GRANTS}/{STORE} && "
                 f"systemd-tmpfiles --create --remove --boot /usr/lib/tmpfiles.d/rouge-flatpak.conf && cmp {fg.CEIL_SHARE}/grants/{STORE} {fg.CEIL_GRANTS}/{STORE} && "
                 f"stat -c '%U %a %F' {fg.CEIL_GRANTS}/{STORE}")
    note("F31: a grant changed on the computer is the image's again after its next start",
         step[0] == 0 and step[1].strip().splitlines()[-1:] == ["root 644 regular file"], step)

    icons = {64: png(64), 128: png(128)}
    made = export(work, repo, icons, "Beside", OTHER), export(work, repo, icons, "Store stand-in")
    hashes = {side: hashlib.sha256(picture).hexdigest() for side, picture in icons.items()}
    # A catalogue with the stand-in's entry, fetched as any other.
    fetched = s.one("Refresh", {"source": source})

    fg.sh(f"mkdir -p {share} && cp -a {fg.CEIL_SHARE}/. {share}/ && mkdir -p {share}/core {os.path.dirname(CONF)} && "
          f"printf '[Installation \"{INSTALLATION}\"]\\nPath={image}\\n' > {CONF}")
    mounted = fg.sh(f"mount --bind {share} {fg.CEIL_SHARE}")
    put = fg.sh(f"flatpak remote-add --installation={INSTALLATION} --gpg-import={repo}/key.gpg {source} file://{repo}/repo && "
                f"flatpak install --installation={INSTALLATION} -y --noninteractive {source} {STORE} {OTHER}", timeout=900)
    files = glob.glob(f"{image}/runtime/{fg.RUNTIME}/*/1/active/files")[0]
    give_python(files)
    with open(f"{files}/bin/fg-software.py", "w") as f:
        f.write(CLIENT)
    fg.sh(f"chmod -R a+rX {files}")
    s.restart()
    evidence.append(f"--- F31: set up\n{made}\n{fetched}\n{mounted}\n{put}")

    def command(mode, *given, app=STORE, extra=""):
        args = " ".join(f"'{json.dumps(a)}'" for a in given)
        # No --installation: with it the platform may be taken from the
        # person's own installation, which has no Python.
        return f"flatpak run {extra} --command=python3 {app} -I /usr/bin/fg-software.py {mode} {args}"

    def run(mode, *given, app=STORE, extra=""):
        r = fg.as_user(user, command(mode, *given, app=app, extra=extra), timeout=180)
        return lines(r[1]) or {"raw": r}

    def begin(mode, *given):
        """One that says something and goes on."""
        fg.sh(f"rm -f {out_file}")
        fg.as_user(user, f"systemd-run --user --quiet --collect --expand-environment=no --unit=fg-software -- "
                         f"sh -c \"exec {command(mode, *given).replace(chr(34), chr(92) + chr(34))} > {out_file} 2>&1\"")

    def wait(word, seconds=30):
        for _ in range(seconds * 10):
            try:
                with open(out_file) as f:
                    said = f.read()
            except FileNotFoundError:
                said = ""
            if word in said:
                return lines(said)
            time.sleep(0.1)
        return {"raw": said}

    # A file of the person's, which the sandbox must not show.
    mine = f"{home}/user/fg-software.mine"
    fg.as_user(user, f"touch {mine}")
    seen = run("look", mine)
    note("F31: its sandbox has the one socket of the service, and nothing of the person's folder",
         seen.get("folder") == ["apps"] and seen.get("person") == [False], seen)

    # The file that Text gives, from outside.
    listed = s.one("List")[0]
    catalogue = next(x for x in listed.get("sources", []) if x["name"] == source).get("catalogue", {})
    text_file = f"{catalogue.get('path')}/appstream.xml.gz"
    with open(text_file, "rb") as f:
        whole = f.read()
    used = run("use")
    text = used.get("text", {})
    note("F31: it may watch and list, and nothing that changes anything or asks for more",
         used.get("app") == ["image", True] and used.get("watch") == "answered" and used.get("other") == ["NotAllowed"] * 3, used)
    note("F31: Text gives the catalogue's file as it is",
         text.get("end") == "done" and text.get("sha256") == hashlib.sha256(whole).hexdigest() and text.get("size") == len(whole) > 0, (text, len(whole)))
    note("F31: Art gives a catalogue's pictures, and says which is not there",
         [(a.get("end"), a.get("pictures")) for a in used.get("catalogue", [])]
         == [("done", [["png", hashes[side]], ["unavailable", None]]) for side in (64, 128)], used.get("catalogue", used))
    note("F31: Art gives the pictures of an app of the image from its build",
         [(a.get("end"), a.get("pictures")) for a in used.get("installed", [])]
         == [("done", [["png", hashes[side]]]) for side in (64, 128)], used.get("installed", used))

    begin("full")
    held = wait('"ninth"')
    person = s.one("List")[1], s.one("Watch")[1]
    after = wait('"after"')
    note("F31: a third Watch and a ninth call are Busy, the person is still answered, and the places come back",
         held.get("watched") == ["answered", "answered", "Busy"] and held.get("ninth") == "Busy" and person == (None, None)
         and after.get("after") == "answered", (held, person, after))

    # A text larger than the socket holds, in the catalogue's own folder: its
    # mark is of the folder. The link leads elsewhere while it is being read.
    active = os.path.join(os.path.dirname(catalogue.get("path", "")), "active")
    with open(f"{work}/large", "wb") as f:
        f.write(os.urandom(LARGE))
    os.chmod(f"{work}/large", 0o644)
    was = os.readlink(active) if os.path.islink(active) else os.path.basename(catalogue.get("path", ""))
    fg.as_user(user, f"cp {text_file} {home}/user/fg-software.text && cp {work}/large {text_file}")
    measured = run("measure")
    begin("slow", used.get("marks"))
    first = wait('"first"')
    fg.as_user(user, f"cd {os.path.dirname(active)} && cp -a {was} fg-other && ln -sfn fg-other active")
    slow = wait('"text"').get("text", {})
    fg.as_user(user, f"cd {os.path.dirname(active)} && ln -sfn {was} active && rm -r fg-other && cp {home}/user/fg-software.text {was}/appstream.xml.gz")
    note("F31: a catalogue replaced while its text is read ends with changed",
         first.get("first", 0) > 0 and slow.get("end") == "changed", (first, slow))

    newer = export(work, repo, icons, "Store stand-in, newer"), s.one("Refresh", {"source": source})
    old = run("old", used.get("marks"))
    note("F31: after another catalogue was fetched, the old marks end with changed and the new ones give it",
         newer[1] == ({"step": "done", "changed": True}, None) and old.get("old") == ["changed", "changed"]
         and old.get("new", {}).get("end") == "done" and old.get("now") != used.get("marks"), (newer, old, used.get("marks")))

    other = run("look", app=OTHER, extra=f"--filesystem={SOCKET}")
    back = grant(OTHER, f"filesystem {SOCKET}")
    given = run("look", app=OTHER, extra=f"--filesystem={SOCKET}"), run("refused", app=OTHER, extra=f"--filesystem={SOCKET}")
    back()
    note("F31: another app of the image does not get the socket, and given it by root is refused",
         other.get("path", "").startswith(image) and other.get("folder", "?") is None and given[0].get("folder") == ["apps"] and given[1].get("list") == "NotAllowed", (other, given))

    evidence.append(f"--- F31: what it took (recorded, not judged)\nthe text of {LARGE} bytes in ms {[t.get('ms') for t in measured.get('text', [])]}; "
                    f"24 pictures of 64 in ms {measured.get('art')}; of 128 {measured.get('large')}; a picture is {len(icons[64])} and {len(icons[128])} bytes\n"
                    f"{'' if 'text' in measured else measured}")
    cleared = fg.sh(f"umount {fg.CEIL_SHARE} && rm -rf {share} {work}/store {work}/large {CONF} {out_file} {mine} {home}/user/fg-software.text")
    note("F31: nothing of the stand-in is left", cleared[0] == 0, cleared)
    s.restart()
