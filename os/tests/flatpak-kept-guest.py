#!/usr/bin/env python3
"""F30: another maker's source that the image keeps in every account (T1600,
os/docs/app-delivery.md), inside the booted TEST image, as root, after F14,
whose helpers it uses (flatpak-guest.py as fg.py, apps-service-guest.py and
jobs.py, beside this file) with the signed repository of the same part
(/run/fg/repo-dir).

    flatpak-kept-guest.py USER PASSWORD

First the image's own such source, Flatport, as the sign-in gave it to USER's
account. Its server is not asked for anything: the machine has no network, and
its name leads to the machine itself. Then a made-up one, `made`, with throwaway
keys, in the image's place: a bind mount over the files that name the sources.
It has the tests' app, and comes first in the order, before the other source: a
runtime that both have is taken from it (T3093). Later the image names a collection for it (T3073), in the account that has it already. Last,
Flathub, of which the image keeps the key alone (T2343): the image's key is
changed and then withdrawn under an account that has the real one and that the
person has made their own. Nothing is asked of Flathub's servers.

Its last line is JSON: {"checks": {name: bool}, "evidence": text}.
"""
import importlib.util
import json
import os
import re
import shlex
import shutil
import sys
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import fg  # noqa: E402
import jobs  # noqa: E402

spec = importlib.util.spec_from_file_location("f14", f"{HERE}/apps-service-guest.py")
f14 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(f14)
note, evidence = f14.note, f14.evidence

WORK, SHARE = "/run/kept", "/usr/share/rouge/flatpak"
MADE, OTHER, PORT = "made", "rouge-test", 8014
URL = f"http://127.0.0.1:{PORT}"
# Its runtime is not its own: that is one of other apps too.
APP, PLATFORM = f14.OTHER, "org.rouge.Test.Platform"
# An app whose runtime only the made-up source has, by an id that all apps
# share.
WANTS, SHARED = "org.rouge.Test.Wants", "org.freedesktop.Platform"
# An app that only the other source has, on a runtime that both have.
TAKES, BOTH = "org.rouge.Test.Takes", "org.rouge.Test.Both"
UNIT = "rouge-flatpak-remotes.service"
FLATPORT = ["66F2865932A2EA32407974B4363173A12D6CDA1F", "E3F85DCDBF4AF841DAB50B85161470CCAC2296F9"]
KEYS = {}
# The name of a collection that the image comes to give the made-up source, and
# another.
NAME, ELSEWHERE = "org.rouge.Test.Made", "org.rouge.Test.Elsewhere"
# The two that are signed with at first, and the two that replace both.
OLD, NEW = ("a1", "a2"), ("b1", "b2")
SOURCE = r"""
w=$1 arch=$(flatpak --default-arch)
app() { mkdir -p "$1/files" "$1/export"; printf '[Application]\nname=%s\nruntime=%s/%s/99\nsdk=%s/%s/99\ncommand=x\n' "$2" "$3" "$arch" "$3" "$arch" > "$1/metadata"; }
runtime() { mkdir -p "$1/files"; echo x > "$1/files/x"; printf '[Runtime]\nname=%s\nruntime=%s/%s/99\nsdk=%s/%s/99\n' "$2" "$2" "$arch" "$2" "$arch" > "$1/metadata"; }
app "$w/wants" "$2" "$3"; runtime "$w/shared" "$3"; app "$w/takes" "$4" "$5"; runtime "$w/both" "$5"
ostree init --repo="$w/built" --mode=archive-z2; ostree init --repo="$w/www/made" --mode=archive-z2
flatpak build-export --disable-sandbox "$w/built" "$w/wants" stable
for r in shared both; do flatpak build-export --runtime --files=files "$w/built" "$w/$r" 99; done
# The other source: a copy of the tests' repository with one app more.
cp -a "$6/repo" "$w/www/other"
key=$(gpg --homedir "$6/gnupg" --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ { print $10; exit }')
sign="--gpg-sign=$key --gpg-homedir=$6/gnupg"
flatpak build-export --disable-sandbox $sign "$w/www/other" "$w/takes" stable
flatpak build-export $sign --runtime --files=files "$w/www/other" "$w/both" 99
flatpak build-update-repo $sign "$w/www/other"
chmod -R a+rX "$w/www/other"
"""


def must(cmd, timeout=300):
    rc, out = fg.sh(cmd, timeout=timeout)
    if rc != 0:
        raise RuntimeError(f"{cmd}: {rc}: {out[-1500:]}")
    return out


def publish(names, listed=None, built=None):
    """A new build of all that the made-up source has, and its list, signed
    with these keys and no others; the builds for the collection `built`, the
    list for `listed`."""
    arch = must("flatpak --default-arch")
    sign = f"--gpg-homedir={WORK}/gnupg " + " ".join(f"--gpg-sign={KEYS[n]}" for n in names)
    def for_collection(name):
        config = f"ostree --repo={WORK}/www/made config"
        must(f"{config} set core.collection-id {name}" if name else f"{config} unset core.collection-id || true")

    # A build's time is in seconds, and an update takes none that is older.
    time.sleep(1)
    for_collection(built)
    for src, refs in ((f"{f14.REPO}/repo", [f"app/{APP}/{arch}/stable", f"runtime/{PLATFORM}/{arch}/1"]),
                      (f"{WORK}/built", [f"app/{WANTS}/{arch}/stable", f"runtime/{SHARED}/{arch}/99", f"runtime/{BOTH}/{arch}/99"])):
        must(f"flatpak build-commit-from --force --no-update-summary {sign} --src-repo={src} {WORK}/www/made {' '.join(refs)}")
    for_collection(listed)
    # Without the last catalogue, which is kept with its old signature while the apps are the same.
    must(f"rm -rf {WORK}/www/made/summary* {WORK}/www/made/refs/heads/appstream*; flatpak build-update-repo {sign} {WORK}/www/made; chmod -R a+rX {WORK}/www/made")
    return must(f"ostree --repo={WORK}/www/made rev-parse app/{APP}/{arch}/stable")


def image_has(names, collection=None):
    """The image's files name the made-up source with these keys, and with this
    collection, as the build makes them."""
    must(f"cat {' '.join(f'{WORK}/{n}.gpg' for n in names)} > {WORK}/image/keys/{MADE}.gpg")
    key = must(f"base64 -w0 {WORK}/image/keys/{MADE}.gpg")
    with open(f"{WORK}/image/remotes/{MADE}.flatpakrepo", "w") as f:
        named = f"CollectionID={collection}\n" if collection else ""
        f.write(f"[Flatpak Repo]\nTitle=Made up\nUrl={URL}/made/\n{named}GPGKey={key}\n")


def fingerprints(path):
    out = fg.sh(f"GNUPGHOME={WORK}/gnupg gpg --batch --no-autostart --show-keys --with-colons {path} 2>&1")[1]
    return sorted(re.findall(r"^pub:.*\n(?:(?!pub:|fpr:).*\n)*fpr:+([0-9A-F]+):", out + "\n", re.M))


class Account:
    def __init__(self, user, password):
        self.user, self.password, self.repo = user, password, f"/home/{user}/config/flatpak/repo"
        self.s = f14.Service(user)

    def has(self, name):
        """What the account has of a source, and whose keys."""
        out = fg.as_user(self.user, f"sed -n '/^\\[remote \"{name}\"\\]/,/^\\[/p' {self.repo}/config")[1]
        return dict(line.split("=", 1) for line in out.splitlines() if "=" in line), fingerprints(f"{self.repo}/{name}.trustedkeys.gpg")

    def sign_out(self):
        return fg.fe("signout", self.user)

    def sign_in(self):
        """In a new session, once its step for the sources is done, and whether
        that ended well."""
        rc, said = fg.fe("signin", self.user, pw=self.password)
        started = fg.sh(f"systemctl start user@{self.s.uid}.service")
        for _ in range(180):
            state = fg.as_user(self.user, f"systemctl --user show -P ActiveState -P Result -P ExecMainExitTimestampMonotonic {UNIT}")[1].split()
            if len(state) == 3 and state[0] in ("inactive", "failed") and state[2] != "0":
                break
            time.sleep(1)
        self.s.restart()
        return {"well": rc == 0 and said.get("ok") is True and state[:2] == ["inactive", "success"], "seen": (rc, said, started, state)}

    def source(self, name):
        return next((x for x in self.s.one("List")[0].get("sources", []) if x["name"] == name), {})

    def app(self, id):
        return next((a for a in self.s.one("List")[0].get("apps", []) if a["id"] == id), {})

    def job(self, method, parameters):
        """How a job ends, or why none began."""
        answer, error = self.s.one(method, parameters)
        if error:
            return error
        out = fg.as_user(self.user, f"python3 -I {WORK}/watch {self.s.socket} {answer['job']} done,failed,cancelled", timeout=180)
        row = self.s.read(out).get("row", {})
        return row.get("error") or row.get("step") or out

    def install(self, id, source=MADE):
        look, error = self.s.one("Look", {"id": id, "source": source})
        return error or self.job("Install", {"id": id, "source": source, "commit": look["commit"]})

    def from_where(self):
        out = fg.as_user(self.user, "flatpak list --user --columns=application,origin")[1]
        return dict(line.split("\t") for line in out.splitlines() if "\t" in line)


def flatport(a):
    """The image's own, before anything stands in for its files."""
    config, keys = a.has("flatport")
    with open(f"{SHARE}/order") as f:
        order = [line.split() for line in f.read().splitlines()[1:] if line and not line.startswith("#")]
    note("the image prefers its own source, then Flatport, then Flathub", order == [["rouge"], ["flatport", "confirmed"], ["flathub"]], order)
    want = {"url": "https://dl.flatport.org/repo/", "gpg-verify": "true", "gpg-verify-summary": "true", "url-is-set": "true", "xa.prio": "2", "xa.title": "Flatport",
            "collection-id": "org.flatport.Stable"}
    same = fg.sh(f"cmp {SHARE}/keys/flatport.gpg {a.repo}/flatport.trustedkeys.gpg && stat -c '%U %F' {a.repo}/flatport.trustedkeys.gpg")
    note("an account has Flatport at its address, under its collection, checked by its two keys alone, and preferred", want.items() <= config.items() and not {"gpgkeypath", "xa.nodeps"} & set(config)
         and keys == sorted(FLATPORT) and same == (0, f"{a.user} regular file"), (config, keys, same))
    listed = a.s.one("List")[0].get("sources", [])
    note("List has Flatport before Flathub", [(x["name"], x["state"], x.get("catalogue_missing")) for x in listed]
         == [("flatport", "on", "never-fetched"), ("flathub", "on", "never-fetched")] and all(x.get("mark") for x in listed), listed)

    # As an older image left it: never asked for a runtime, and not preferred.
    group = """--group='remote "flatport"'"""
    old = fg.as_user(a.user, f"ostree --repo={a.repo} config {group} set xa.nodeps true && ostree --repo={a.repo} config {group} unset xa.prio")
    had = a.has("flatport")[0]
    a.sign_out()
    signed_in, config = a.sign_in(), a.has("flatport")[0]
    note("an account with the entry of an older image is put right at the next sign-in", old[0] == 0 and had.get("xa.nodeps") == "true" and "xa.prio" not in had
         and signed_in["well"] and want.items() <= config.items() and "xa.nodeps" not in config, (old, had, signed_in, config))


def set_up(a):
    must(f"mkdir -p {WORK}/www {WORK}/image && cp -r {SHARE}/remotes {SHARE}/keys {SHARE}/order {WORK}/image/")
    for n in OLD + NEW:
        must(f"gpg --homedir {WORK}/gnupg --batch --quiet --passphrase '' --quick-gen-key '{n} <{n}@invalid>' ed25519 sign never")
        KEYS[n] = re.search(r"^fpr:+([0-9A-F]+):", must(f"gpg --homedir {WORK}/gnupg --batch --with-colons --list-keys {n}@invalid"), re.M)[1]
        must(f"gpg --homedir {WORK}/gnupg --batch --export {KEYS[n]} > {WORK}/{n}.gpg")
    for name, text in (("source", SOURCE), ("watch", jobs.WATCH)):
        with open(f"{WORK}/{name}", "w") as f:
            f.write(text)
    must(f"bash -euo pipefail {WORK}/source {WORK} {WANTS} {SHARED} {TAKES} {BOTH} {f14.REPO}")
    with open(f"{WORK}/image/order", "w") as f:
        f.write(f"rouge-sources 1\n{MADE} confirmed\n{OTHER}\nflatport confirmed\nflathub\n")
    with open(f"{WORK}/image/remotes/{OTHER}.flatpakrepo", "w") as f:
        f.write(f"[Flatpak Repo]\nTitle=The test\nUrl={URL}/other/\nGPGKey={must(f'base64 -w0 {f14.REPO}/key.gpg')}\n")
    image_has(OLD)
    must(f"systemd-run --unit=kept-web python3 -m http.server {PORT} --bind 127.0.0.1 -d {WORK}/www")
    # Nothing answers for the two real ones.
    must(f"touch /etc/hosts; cp -a /etc/hosts {WORK}/hosts; echo 127.0.0.1 dl.flathub.org dl.flatport.org >> /etc/hosts")
    for name in ("remotes", "keys", "order"):
        must(f"mount --bind {WORK}/image/{name} {SHARE}/{name}")


def run(user, password):
    os.makedirs(f14.WORK, exist_ok=True)
    os.makedirs(WORK)
    os.mkdir(f"{WORK}/gnupg", 0o700)
    a = Account(user, password)
    with open(f"{f14.WORK}/client.py", "w") as f:
        f.write(f14.CLIENT)
    flatport(a)

    a.sign_out()
    set_up(a)
    first = publish(OLD)
    # Its own updates would come in between.
    signed_in = a.sign_in()
    off = a.s.one("SetUpdates", {"on": False})
    config, keys = a.has(MADE)
    note("a source that is new in the image is there after the sign-in", signed_in["well"] and keys == sorted(KEYS[n] for n in OLD) and config.get("xa.prio") == "2" and "xa.nodeps" not in config
         and [x["name"] for x in a.s.one("List")[0].get("sources", [])] == [MADE, OTHER, "flatport", "flathub"], (signed_in, off, config, keys))

    ended, here = a.install(APP), a.from_where()
    note("its app comes from it", ended == "done" and here.get(APP) == MADE and a.app(APP).get("commit") == first, (ended, here, first))
    about = a.s.one("About", {"id": APP})[0]
    note("the image confirms its app, and names no address for that", about.get("maker") == "confirmed" and "publisher" not in about, about)
    # Flathub cannot be asked here, which the flatpak command would say of each
    # runtime: off for these.
    off = fg.as_user(user, "flatpak remote-modify --user --disable flathub")
    ended, here = a.install(TAKES, OTHER), a.from_where()
    note("an app of another source gets its runtime from it, which is first in the order, though its own has it too",
         off[0] == 0 and ended == "done" and here.get(TAKES) == OTHER and here.get(BOTH) == MADE, (off, ended, here))
    gone = fg.as_user(user, f"flatpak uninstall --user -y --noninteractive {TAKES}; flatpak uninstall --user -y --noninteractive --unused")
    before = a.from_where()
    command = fg.as_user(user, f"flatpak install --user -y --noninteractive {OTHER} {TAKES} 2>&1", timeout=300)
    here = a.from_where()
    note("and so does the flatpak command", not {TAKES, BOTH} & set(before) and command[0] == 0 and here.get(TAKES) == OTHER and here.get(BOTH) == MADE,
         (gone, before, command, here))
    look, ended = a.s.one("Look", {"id": WANTS, "source": MADE}), a.install(WANTS)
    on = fg.as_user(user, "flatpak remote-modify --user --enable flathub")
    here = a.from_where()
    note("a runtime that only it has comes from it", on[0] == 0 and look[0].get("can") == "yes" and ended == "done" and here.get(SHARED) == MADE, (look, ended, here, on))

    fetched, before = a.s.one("Refresh", {"source": MADE}), a.source(MADE)
    # A system update replaces both keys while nobody is signed in, and the
    # source signs with the new two alone from then on.
    a.sign_out()
    image_has(NEW)
    second = publish(NEW)
    signed_in = a.sign_in()
    (config, keys), after = a.has(MADE), a.source(MADE)
    note("both keys replaced while the person was signed out: the account has the new two alone", signed_in["well"] and keys == sorted(KEYS[n] for n in NEW), (signed_in, config, keys))
    note("it is the same source, and its catalogue is gone until the next refresh", before.get("mark") and before["mark"] == after.get("mark")
         and "catalogue" in before and after.get("catalogue_missing") == "never-fetched", (fetched, before, after))
    ended, app, again = a.job("Update", {"id": APP}), a.app(APP), a.s.one("Refresh", {"source": MADE})
    note("its app is updated with the new keys, and stays with it", ended == "done" and app.get("commit") == second != first and app.get("source") == MADE
         and again[1] is None and "catalogue" in a.source(MADE), (ended, app, second, again))
    publish(OLD)
    refused = a.s.one("Look", {"id": APP, "source": MADE})[1], a.job("Update", {"id": APP}), a.app(APP).get("commit")
    note("what the old two sign is refused", refused == ("com.rougeos.Apps.BadSignature", "BadSignature", second), refused)

    # The same again for a source that the person switched off, and with a
    # collection from now on, which the account from before has to get.
    switched = fg.as_user(user, f"flatpak remote-modify --user --disable {MADE}")
    a.sign_out()
    image_has(OLD, NAME)
    signed_in = a.sign_in()
    (config, keys), listed = a.has(MADE), a.source(MADE)
    note("both keys replaced while it is off, and a collection named: it has both, and stays off", switched[0] == 0 and signed_in["well"]
         and keys == sorted(KEYS[n] for n in OLD) and config.get("collection-id") == NAME and config.get("xa.disable") == "true" and listed.get("state") == "off", (switched, signed_in, config, keys, listed))
    third = publish(OLD, NAME, NAME)
    fg.as_user(user, f"flatpak remote-modify --user --enable {MADE}")
    ended, app = a.job("Update", {"id": APP}), a.app(APP)
    note("switched on by the person, it updates its app", ended == "done" and app.get("commit") == third and app.get("source") == MADE, (ended, app, third))

    # Builds that were not made for the collection, by the service and by hand.
    seen = []
    for built in (None, ELSEWHERE):
        publish(OLD, NAME, built)
        ended = a.job("Update", {"id": APP})
        by_hand = fg.as_user(user, f"flatpak update --user -y --noninteractive {APP} 2>&1", timeout=300)
        seen.append((built, ended, by_hand[0] != 0 and "collection ID" in by_hand[1], a.app(APP).get("commit") == third, by_hand[1][-300:]))
    note("a build for no collection, or for another, is refused", all(s[1:4] == ("BadSignature", True, True) for s in seen), seen)
    # And the list still needs its signature: one by other keys, and none.
    publish(NEW, NAME, NAME)
    by_others = a.s.one("Look", {"id": APP, "source": MADE})[1]
    publish(OLD, NAME, NAME)
    must(f"rm {WORK}/www/made/*.sig {WORK}/www/made/summaries/*.sig")
    unsigned = a.s.one("Look", {"id": APP, "source": MADE})[1]
    note("under the collection, a list signed by others or not at all is refused", by_others == unsigned == "com.rougeos.Apps.BadSignature"
         and a.app(APP).get("commit") == third, (by_others, unsigned))
    flathub(a)
    evidence.append("--- the step's own words (recorded, not judged)\n" + fg.sh(f"journalctl -q -b -o cat _UID={a.s.uid} -t rouge-flatpak-remotes -t flatpak-remotes | tail -20")[1])


# Whoever calls this machine in Flathub's place, a line each: whether it named
# it, as a request's first bytes do, secured or not.
EARS = r"""
import selectors, socket, sys
s = selectors.DefaultSelector()
for port in (80, 443):
    l = socket.create_server(("127.0.0.1", port))
    s.register(l, selectors.EVENT_READ)
while True:
    for key, _ in s.select():
        c = key.fileobj.accept()[0]
        c.settimeout(5)
        try:
            said = c.recv(4096)
        except OSError:
            said = b""
        c.close()
        with open(sys.argv[1], "a") as f:
            f.write("flathub\n" if b"flathub" in said else "other\n")
"""


def calls():
    with open(f"{WORK}/calls") as f:
        return f.read().split()


def flathub_key(a, key):
    """A system update while nobody is signed in: the image's Flathub has this
    key, or none."""
    a.sign_out()
    path = f"{WORK}/image/remotes/flathub.flatpakrepo"
    with open(path) as f:
        text = re.sub(r"(?m)^GPGKey=.*$", lambda _: f"GPGKey={key}", f.read())
    with open(path, "w") as f:
        f.write(text)
    signed_in = a.sign_in()
    config, keys = a.has("flathub")
    return signed_in, config, keys


def flathub(a):
    user, own = a.user, f"{a.repo}/flathub.trustedkeys.gpg"
    must(f"systemd-run --unit=kept-ears python3 -c {shlex.quote(EARS)} {WORK}/calls; touch {WORK}/calls")
    # That they hear: one call of this test's own.
    fg.sh("for _ in $(seq 50); do ss -ltn | grep -q ':443 ' && break; sleep 0.2; done; "
          "python3 -c \"import urllib.request as u; u.urlopen('https://dl.flathub.org/', timeout=5)\"")
    heard = calls()
    must(f": > {WORK}/calls; cp {own} {WORK}/flathub.kept")
    image = fingerprints(f"{WORK}/flathub.kept")
    before = a.has("flathub")

    must(f"echo 'deny *' > /home/{user}/files/kept-filter && chown {user}: /home/{user}/files/kept-filter")
    person = fg.as_user(user, f"flatpak remote-modify --user --url={URL}/mirror/ --filter=/home/{user}/files/kept-filter --disable flathub")
    mine = a.has("flathub")[0]
    is_mine = (person[0] == 0 and mine.get("url") == f"{URL}/mirror/" and mine.get("xa.disable") == "true"
               and mine.get("xa.filter", "").endswith("kept-filter"))
    signed_in, config, keys = flathub_key(a, must(f"base64 -w0 {WORK}/{NEW[0]}.gpg").strip())
    note("Flathub's key replaced: the account that had the old one has the new one alone, and the person's mirror, filter and switch stay",
         len(image) == 1 and before[1] == image and signed_in["well"] and keys == [KEYS[NEW[0]]] and is_mine and config == mine,
         (image, before, person, mine, signed_in, config, keys))
    signed_in, config, keys = flathub_key(a, "")
    empty = fg.sh(f"stat -c '%s %F' {own}")
    note("Flathub's key withdrawn: it is gone from the account, and the person's settings stay",
         signed_in["well"] and keys == [] and empty == (0, "0 regular empty file") and config == mine, (signed_in, config, keys, empty))
    note("nothing is asked of Flathub's servers for it", "flathub" in heard and "flathub" not in calls(), (heard, calls()))
    # As the sign-in had made it, for the tests that come after.
    must(f"cp {WORK}/flathub.kept {own}")
    fg.as_user(user, f"flatpak remote-modify --user --url=https://dl.flathub.org/repo/ --no-filter --enable flathub; rm /home/{user}/files/kept-filter")


def leave(user):
    evidence.append("--- left as it was\n" + str([
        f14.Service(user).one("SetUpdates", {"on": True}),
        fg.as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {APP} {TAKES} {WANTS}; flatpak uninstall --user -y --noninteractive --unused; "
                         f"flatpak remote-delete --user --force {MADE}; flatpak remote-delete --user --force {OTHER}; systemctl --user stop rouge-apps.service"),
        fg.sh(f"for n in remotes keys order; do umount {SHARE}/$n; done; cat {WORK}/hosts > /etc/hosts; systemctl stop kept-web kept-ears")]))
    shutil.rmtree(WORK, ignore_errors=True)


if __name__ == "__main__":
    try:
        run(*sys.argv[1:3])
    except (Exception, KeyboardInterrupt) as e:  # noqa: BLE001 - a check not reached is a failure, with its reason; the second is accounts.py's, when it takes too long
        at = [f"line {f.lineno}" for f in traceback.extract_tb(e.__traceback__) if f.filename == os.path.abspath(__file__)]
        note("the test ran to its end", False, f"{traceback.format_exc()}\nit was at: {at}")
    try:
        leave(sys.argv[1])
    finally:
        evidence.sort(key=lambda e: ": NOT AS IT MUST BE" not in e.split("\n")[0])
        print(json.dumps({"checks": f14.checks, "evidence": "\n".join(evidence)[:14000]}))
