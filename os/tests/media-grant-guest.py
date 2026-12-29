"""F36: the video player reaches the system's decoder, and no other app does
(task T2628; os/docs/flatpak-ceiling.md). Part of the Flatpak tests (accounts.py
part FP): pushed to the guest as media.py, beside flatpak-guest.py (fg.py) and
apps-software-guest.py (software.py), and run as root for a signed-in USER.

    media.py USER [ceiling|wide]

No image carries the video player yet, so a stand-in with its id is put where
the image's own apps are installed, as F31 does for Software. What it may have
comes from the image alone: the grant and the override that the start of the
computer put in place.

The second argument spoils the rules on purpose, for seeing a row fail:
`ceiling` gives the socket to every app by a line of the ceiling; `wide` gives
the player the whole folder, to write.

Prints one JSON object on its last line: {"media": {row: [passed, what]}}.
"""
import glob
import json
import os
import shutil
import sys
import time

import fg
from software import give_python

APP = "com.rougeos.Videos"
OTHER = "org.rouge.Test.MediaOther"
SOCKET = "xdg-run/rouge-media/decode:ro"
INSTALLATION = "fg-media"
CONF = f"/etc/flatpak/installations.d/{INSTALLATION}.conf"
# Not under /run: Flatpak installs nothing where less than 500 MB would stay
# free, which /run does not have.
WORK = "/tmp/fg-media"
REMOTE = "fg-media"
INSTANCES = "rouge-media@*.service"

# Two apps that ask for the socket in their metadata, the player and another.
EXPORT = r"""
dir=$1 repo=$2 id=$3 command=$4 arch=$(flatpak --default-arch)
sign=(--gpg-sign="$(gpg --homedir "$repo/gnupg" --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ { print $10; exit }')" --gpg-homedir="$repo/gnupg")
p=org.rouge.Test.Platform/$arch/1
rm -rf "$dir"; mkdir -p "$dir/export" "$dir/files/bin"
printf '[Application]\nname=%s\nruntime=%s\nsdk=%s\ncommand=%s\n\n[Context]\nfilesystems=xdg-run/rouge-media/decode:ro;\n' $id $p $p $command > "$dir/metadata"
flatpak build-export "${sign[@]}" "$repo/repo" "$dir" stable >/dev/null
flatpak build-update-repo "${sign[@]}" "$repo/repo" >/dev/null
chmod -R a+rX "$repo/repo"
"""

# What runs in the player's sandbox, as `fg-media.py hold|write`.
CLIENT = r"""
import json, os, socket, sys, time
folder = os.environ["XDG_RUNTIME_DIR"] + "/rouge-media"
path = folder + "/decode"

def call(s, method, parameters=None, upgrade=False):
    s.sendall(json.dumps({"method": "com.rougeos.Media." + method, "parameters": parameters or {},
                          **({"upgrade": True} if upgrade else {})}).encode() + b"\0")
    got = b""
    while not got.endswith(b"\0"):
        piece = s.recv(4096)
        if not piece:
            return {"closed": True}
        got += piece
    return json.loads(got[:-1])

def answers():
    try:
        s = socket.socket(socket.AF_UNIX)
        s.settimeout(30)
        s.connect(path)
        formats = call(s, "Formats")
        version = formats.get("parameters", {}).get("version", 1)
        opened = call(s, "Open", {"version": version, "codec": "h264", "config": "", "width": 0, "height": 0}, True)
        return s, {"formats": formats, "open": opened}
    except OSError as e:
        return None, {"error": str(e)}

if sys.argv[1] == "hold":
    s, said = answers()
    print(json.dumps(said), flush=True)
    time.sleep(8)
else:
    def attempt(what, do):
        try:
            do()
            return f"{what}: done"
        except OSError as e:
            return f"{what}: {e.strerror}"
    seen = os.path.exists(path)
    def plant():
        s = socket.socket(socket.AF_UNIX)
        s.bind(path)
        s.listen()
    tried = [attempt("chmod", lambda: os.chmod(path, 0o666)),
             attempt("new file", lambda: open(folder + "/fg-new", "w").write("x")),
             attempt("new folder", lambda: os.mkdir(folder + "/fg-dir")),
             attempt("rename over", lambda: (open(folder + "/fg-over", "w").write("x"), os.rename(folder + "/fg-over", path))),
             attempt("rename away", lambda: os.rename(path, folder + "/fg-away")),
             attempt("remove", lambda: os.unlink(path)),
             attempt("own socket", plant)]
    print(json.dumps({"seen": seen, "tried": tried}), flush=True)
"""


def lines(out):
    said = {}
    for line in out.splitlines():
        if line.startswith("{"):
            said.update(json.loads(line))
    return said


def put_in(user, repo, rows):
    """The stand-ins, and the image's installation that holds the player."""
    share, image = f"{WORK}/share", f"{fg.CEIL_SHARE}/core"
    made = [fg.sh(["bash", "-euc", EXPORT, "export", f"{WORK}/app", repo, app, command], timeout=300)
            for app, command in ((APP, "python3"), (OTHER, "bash"))]
    # All of the image's folder but its own apps, which are large and not needed
    # here: the stand-in has an installation of its own in their place.
    fg.sh(f"rm -rf {share} && mkdir -p {share}/core {os.path.dirname(CONF)} && "
          f"find {fg.CEIL_SHARE} -mindepth 1 -maxdepth 1 ! -name core -exec cp -a {{}} {share}/ \\; && "
          f"printf '[Installation \"{INSTALLATION}\"]\\nPath={image}\\n' > {CONF}")
    mounted = fg.sh(f"mount --bind {share} {fg.CEIL_SHARE}")
    put = fg.sh(f"flatpak remote-add --installation={INSTALLATION} --gpg-import={repo}/key.gpg {REMOTE} file://{repo}/repo && "
                f"flatpak install --installation={INSTALLATION} -y --noninteractive {REMOTE} {APP}", timeout=900)
    other = fg.as_user(user, f"flatpak remote-add --user --gpg-import={repo}/key.gpg {REMOTE} file://{repo}/repo && "
                             f"flatpak install --user -y --noninteractive {REMOTE} {OTHER}", timeout=900)
    # Nobody is there to answer the question of a first start.
    fg.allow(user, OTHER)
    found = glob.glob(f"{image}/runtime/{fg.RUNTIME}/*/1/active/files")
    if found:
        give_python(found[0])
        with open(f"{found[0]}/bin/fg-media.py", "w") as f:
            f.write(CLIENT)
        fg.sh(f"chmod -R a+rX {found[0]}")
    rows["set up: the two apps are installed"] = [
        all(r[0] == 0 for r in (*made, mounted, put, other)) and bool(found), [made, mounted, put, other]]
    return share


def media(user, spoil):
    rows = {}
    # The person's manager, which a part before this one may have left running.
    fg.manager(user)
    run = f"/run/user/{fg.uid_of(user)}"
    repo = f"{WORK}/repo"
    os.makedirs(WORK, exist_ok=True)
    os.chmod(WORK, 0o755)

    named = fg.sh(f"stat -c '%U %a %F' {fg.CEIL_GRANTS}/{APP} && cmp {fg.CEIL_SHARE}/grants/{APP} {fg.CEIL_GRANTS}/{APP} && "
                  f"sed '1d; /^#/d' {fg.CEIL_GRANTS}/{APP}")
    override = fg.sh(f"cat /var/lib/flatpak/overrides/{APP}")
    rows["the image's grant and override for the player are in place"] = [
        named[1].splitlines() == ["root 644 regular file", f"filesystem {SOCKET}"]
        and override[1].split() == ["[Context]", f"filesystems={SOCKET};"], [named, override]]

    made = fg.sh(f"bash {fg.HERE}/flatpak-repo.sh {repo}", timeout=300)
    share = put_in(user, repo, rows)

    if spoil == "ceiling":
        with open(f"{share}/ceiling", "a") as f:
            f.write(f"filesystem {SOCKET}\n")
    elif spoil == "wide":
        wide = "xdg-run/rouge-media"
        for path, text in ((f"{fg.CEIL_GRANTS}/{APP}", f"rouge-flatpak-grant 1\nfilesystem {wide}\n"),
                           (f"{share}/overrides/{APP}", f"[Context]\nfilesystems={wide};\n")):
            with open(path, "w") as f:
                f.write(text)

    def instances():
        return fg.as_user(user, f"systemctl --user list-units --all --plain --no-legend '{INSTANCES}'")[1].splitlines()

    def until(true, seconds=30):
        for _ in range(seconds * 5):
            if true():
                return True
            time.sleep(0.2)
        return False

    def player(mode, extra=""):
        r = fg.as_user(user, f"flatpak run {extra} --command=python3 {APP} -I /usr/bin/fg-media.py {mode} 2>&1", timeout=120)
        return lines(r[1]) or {"raw": r}

    def opened(said):
        version = said.get("formats", {}).get("parameters", {}).get("version")
        return isinstance(version, int) and said.get("open") == {"parameters": {"version": version}}

    # The first connection from the sandbox, with no decoder running.
    quiet = until(lambda: not instances())
    socket_unit = fg.as_user(user, "systemctl --user show -P ActiveState rouge-media.socket")[1]
    out = f"{WORK}/hold.out"
    fg.sh(f"rm -f {out}; install -o {user} -m 644 /dev/null {out}")
    fg.as_user(user, f"systemd-run --user --quiet --collect --unit=fg-media -- "
                     f"sh -c 'exec flatpak run --command=python3 {APP} -I /usr/bin/fg-media.py hold > {out} 2>&1'")
    until(lambda: open(out).read().count("\n") > 0 and any(l.startswith("{") for l in open(out).read().splitlines()))
    running = instances()
    held = lines(open(out).read())
    rows["the decoder, not running, starts at the player's first connection"] = [
        quiet and socket_unit == "active" and len(running) == 1 and "running" in running[0].split(),
        [quiet, socket_unit, running]]
    rows["the player opens a stream and is answered"] = [opened(held), held or open(out).read()]
    until(lambda: not instances())

    # What the player can do to the decoder's folder, asking for all of it too.
    folder = f"{run}/rouge-media"

    def state():
        if not os.path.isdir(folder):
            return None
        return sorted((n, os.lstat(f"{folder}/{n}").st_ino, oct(os.lstat(f"{folder}/{n}").st_mode)) for n in os.listdir(folder))

    before = state()
    wrote = player("write", "--filesystem=xdg-run/rouge-media --filesystem=xdg-run/rouge-media/decode "
                            "--filesystem=xdg-run/rouge-media:create")
    after = state()
    again = player("hold")
    rows["the player cannot write, replace or remove anything in the decoder's folder"] = [
        wrote.get("seen") is True and before is not None and [n for n, _, _ in before] == ["decode"] and after == before
        and opened(again), [before, after, wrote, again]]
    if after != before:
        # What the attempts left, when they got through: the next run starts clean.
        fg.sh(f"rm -rf {folder}/fg-*")
        fg.as_user(user, "systemctl --user restart rouge-media.socket")

    # Another app, each way of asking.
    # The socket itself: an empty file or folder of its name may be left in the
    # sandbox's own runtime folder from a start that had it mounted.
    look = "[ -S $XDG_RUNTIME_DIR/rouge-media/decode ] && echo there; echo end"

    def other(flags=""):
        return fg.as_user(user, f"flatpak run {flags} --command=bash {OTHER} -c '{look}' 2>&1", timeout=120)[1].splitlines()

    asked = {"its metadata": other()}
    for value in ("xdg-run/rouge-media/decode", "xdg-run/rouge-media/decode:ro", "xdg-run/rouge-media", "xdg-run/rouge-media:create"):
        asked[f"flatpak run --filesystem={value}"] = other(f"--filesystem={value}")
    for name, app in (("the person's override for it", OTHER), ("the person's override for every app", "")):
        fg.as_user(user, f"flatpak override --user --filesystem=xdg-run/rouge-media/decode --filesystem=xdg-run/rouge-media {app}")
        asked[name] = other()
        fg.as_user(user, f"flatpak override --user --reset {app}")
    rows["another app gets nothing, however it asks"] = [all(v[-1:] == ["end"] and "there" not in v for v in asked.values()), asked]

    # A name that begins like the listed one.
    def refused(line):
        with open(f"{share}/ceiling") as f:
            kept = f.read()
        with open(f"{share}/ceiling", "w") as f:
            f.write(kept + f"filesystem {line}\n")
        said = fg.as_user(user, f"flatpak run --command=bash {OTHER} -c 'echo end' 2>&1", timeout=120)[1]
        with open(f"{share}/ceiling", "w") as f:
            f.write(kept)
        return "Nothing is granted to" in said, said[-300:]

    alike = {line: refused(line) for line in ("xdg-run/rouge-media-shares", "xdg-run/rouge-mediax/decode:ro")}
    listed = refused("xdg-run/rouge-media/fg-other:ro")
    shares = os.path.isdir(f"{run}/rouge-media-shares")
    seen = fg.as_user(user, f"flatpak run --filesystem=xdg-run/rouge-media-shares --command=bash {APP} -c "
                            f"'[ -e $XDG_RUNTIME_DIR/rouge-media-shares/{APP} ] && echo there; echo end' 2>&1", timeout=120)[1].splitlines()
    rows["a name that begins like the listed one is refused"] = [
        all(r[0] for r in alike.values()) and not listed[0] and shares and seen[-1:] == ["end"] and "there" not in seen,
        [alike, listed, shares, seen]]

    left = [fg.as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {OTHER}; "
                             f"flatpak uninstall --user -y --noninteractive --unused; flatpak remote-delete --user --force {REMOTE}; systemctl --user stop fg-media.service"),
            fg.sh(f"umount {fg.CEIL_SHARE}; rm -rf {CONF} {WORK}/share; GNUPGHOME={repo}/gnupg gpgconf --kill all")]
    if spoil == "wide":
        fg.sh(f"cp {fg.CEIL_SHARE}/grants/{APP} {fg.CEIL_GRANTS}/{APP}")
    rows["set up: the two apps are installed"][1].append([made, left])
    return rows


if __name__ == "__main__":
    print(json.dumps({"media": media(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "")}))
