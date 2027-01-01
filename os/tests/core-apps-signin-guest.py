#!/usr/bin/env python3
"""The step at sign-in that removes an account's older copy of an app of the
image (T515, D403; os/docs/apps.md). Run as root inside the booted TEST image
by G34, with an account made for it. A "sign-in" is a new start of that
account's service manager.

The account's copies are small stand-ins under the image's ids, each with a
file `/app/words` that the image's app does not have. While one is installed
or started, another list of kept ids stands over the image's (our Flatpak
refuses such a copy), and the step then reads the image's.

    core-apps-signin-guest.py ACCOUNT [--without-the-step | --with-a-step-that-takes-all]

The two options are how each row is seen red: the step's unit is masked, or
its program is replaced by one that removes every app of the account. The last
line is a JSON object: {"checks": {row: true or false}, "seen": [...]}.
"""
import contextlib
import fcntl
import json
import os
import pwd
import shutil
import subprocess
import sys
import threading
import time

UNIT = "rouge-apps-sweep.service"
CORE = "/usr/share/rouge/flatpak/core"
RESERVED = "/usr/share/rouge/flatpak/reserved-ids"
CEILING = "/usr/share/rouge/flatpak/ceiling"
APP = "com.rougeos.TestSample"
KIT = "com.rougeos.Platform.Kit"
TEN = [f"com.rougeos.Sweep{n}" for n in range(10)]
OLDER, IMAGE_DATE, NEWER, NONE = "2020-01-01T00:00:00Z", "2030-01-01T00:00:00Z", "2035-01-01T00:00:00Z", "2011-11-11T11:11:11Z"

checks, seen = {}, []


def sh(cmd, check=True, timeout=600):
    p = subprocess.run(["bash", "-c", cmd], capture_output=True, text=True, timeout=timeout)
    if check and p.returncode:
        raise RuntimeError(f"{cmd[:400]}\nrc={p.returncode}\n{(p.stdout + p.stderr)[-2000:]}")
    return p.returncode, p.stdout.strip()


def row(name, ok, *said):
    checks[name] = bool(ok)
    seen.append(f"{'ok  ' if ok else 'FAIL'} {name}: " + " | ".join(str(s)[-600:] for s in said))


class Account:
    def __init__(self, name):
        p = pwd.getpwnam(name)
        self.name, self.uid, self.gid, self.home = name, p.pw_uid, p.pw_gid, p.pw_dir
        self.flatpak = f"{p.pw_dir}/config/flatpak"
        self.work = f"{p.pw_dir}/files/sweep-work"

    def as_user(self, cmd, check=True, timeout=600):
        rt = f"/run/user/{self.uid}"
        return sh(f"setpriv --reuid={self.uid} --regid={self.gid} --init-groups -- env -i PATH=/usr/bin:/bin "
                  f"HOME={self.home} FLATPAK_USER_DIR={self.flatpak} XDG_RUNTIME_DIR={rt} "
                  f"DBUS_SESSION_BUS_ADDRESS=unix:path={rt}/bus bash -c {quote(cmd)}", check, timeout)

    def show(self, unit, *names):
        _, out = self.as_user(f"systemctl --user show {unit} " + " ".join(f"-p {n}" for n in names), check=False)
        return dict(l.split("=", 1) for l in out.splitlines() if "=" in l)

    def settle(self):
        """Waits for the step's program to end, or for none to start."""
        for _ in range(600):
            s = self.show(UNIT, "ActiveState", "SubState")
            if s.get("ActiveState") != "activating" and s.get("SubState") != "running":
                return
            time.sleep(0.2)

    def sign_out(self):
        sh(f"systemctl stop user@{self.uid}.service")

    def sign_in(self):
        t = time.time()
        sh(f"systemctl start user@{self.uid}.service", timeout=120)
        return time.time() - t

    def has(self, ref, kind="app"):
        return self.as_user(f"test -d {self.flatpak}/{kind}/{ref}/*/*/active/files", check=False)[0] == 0

    def empty(self):
        self.as_user("flatpak --user uninstall -y --noninteractive --all >/dev/null 2>&1; true", check=False)


def quote(text):
    return "'" + text.replace("'", "'\\''") + "'"


@contextlib.contextmanager
def any_id(account):
    """Another list of kept ids over the image's: our Flatpak then installs
    and starts a copy under one of ours. And the question at an app's first
    start is out (os/docs/flatpak-ceiling.md, "the way back"): this account
    has no desktop that could ask."""
    path, ceiling = f"/run/sweep-reserved-{account.uid}", f"/run/sweep-ceiling-{account.uid}"
    open(path, "w").write("rouge-reserved-ids 1\norg.rouge.Nobody\n")
    sh(f"sed -e 's|^ask files$|filesystem ~/files|' -e '/^ask /d' {CEILING} > {ceiling}")
    for made, over in ((path, RESERVED), (ceiling, CEILING)):
        os.chmod(made, 0o644)
        sh(f"mount --bind {made} {over}")
    try:
        yield
    finally:
        sh(f"umount {CEILING}; umount {RESERVED}")


def export(account, repo, kind, ref, branch, date, metadata, words, files=1):
    """One build of a small piece, in a repository of the account's."""
    d = f"{account.work}/piece"
    shutil.rmtree(d, ignore_errors=True)
    os.makedirs(f"{d}/files/many")
    os.makedirs(f"{d}/export/share/applications")
    open(f"{d}/metadata", "w").write(metadata)
    open(f"{d}/files/words", "w").write(words + "\n")
    for n in range(files):
        open(f"{d}/files/many/{n}", "w").write(f"{words} {n}\n" * 100)
    if kind == "app":
        open(f"{d}/export/share/applications/{ref}.desktop", "w").write(
            f"[Desktop Entry]\nType=Application\nName={words}\nExec=true\nMimeType=text/x-sweep;\n")
    os.chmod(d, 0o755)
    sh(f"flatpak build-export {'--runtime' if kind == 'runtime' else ''} --disable-sandbox --no-update-summary --files=files "
       f"--timestamp={date} --subject='{words}' {repo} {d} {branch}")


def publish(account, name, pieces):
    repo = f"{account.work}/{name}"
    shutil.rmtree(repo, ignore_errors=True)
    for p in pieces:
        export(account, repo, *p)
    sh(f"flatpak build-update-repo {repo} && chmod -R a+rX {account.work}")
    return repo


def install(account, pieces):
    """The account's copies, as a store's install would leave them."""
    repo = publish(account, "account-repo", pieces)
    with any_id(account):
        account.as_user("flatpak --user remote-delete --force sweep >/dev/null 2>&1; true")
        account.as_user(f"flatpak --user remote-add --no-gpg-verify sweep file://{repo}")
        for kind, ref, branch, *_ in pieces:
            account.as_user(f"flatpak --user install -y --noninteractive --no-deps --no-related sweep {kind}/{ref}/$(flatpak --default-arch)/{branch}")


def image_piece(kind, ref):
    """(the branch, the metadata) of what the image has."""
    _, out = sh(f"ls -d {CORE}/{kind}/{ref}/*/*/active | head -1")
    return out.split("/")[-2], open(f"{out}/metadata").read()


def stand_in(ref, runtime):
    return f"[Application]\nname={ref}\nruntime={runtime}\ncommand=sh\n"


def runs_the_images(account):
    rc, out = account.as_user(f"systemd-run --user --wait --pipe --quiet --collect -- flatpak run --command=sh {APP} -c "
                              "'test -e /app/words && cat /app/words || echo of-the-image' 2>&1", check=False)
    # Its last line: Flatpak may say something of its own first.
    return out.splitlines()[-1] if out else ""


def apps_rows(account):
    branch, metadata = image_piece("app", APP)
    kit_branch, _ = image_piece("runtime", KIT)
    kit_metadata = f"[Runtime]\nname={KIT}\n"

    def copy(date, words):
        return ("app", APP, branch, date, metadata_of_copy, words)

    runtime = next(l.split("=", 1)[1] for l in metadata.splitlines() if l.startswith("runtime="))
    metadata_of_copy = stand_in(APP, runtime)

    # Older, with its framework extension, and something of the person's.
    account.sign_out()
    account.sign_in()
    account.settle()
    account.empty()
    install(account, [copy(OLDER, "older"), ("runtime", KIT, kit_branch, OLDER, kit_metadata, "older-kit")])
    account.as_user(f"mkdir -p ~/apps/{APP}/data && echo mine > ~/apps/{APP}/data/kept && flatpak --user override --filesystem=/tmp {APP}")
    _, kept = account.as_user(f"cd ~ && sha256sum apps/{APP}/data/kept {account.flatpak}/overrides/{APP}")
    with any_id(account):
        before = runs_the_images(account)
    account.sign_out()
    since = time.time()
    account.sign_in()
    account.settle()
    after = runs_the_images(account)
    _, refs = account.as_user(f"ostree --repo={account.flatpak}/repo refs", check=False)
    row("an account's older copy goes at sign-in and the image's runs",
        before == "older" and not account.has(APP) and APP not in refs and after == "of-the-image", before, after, refs)
    row("an account's older framework extension goes too", not account.has(KIT, "runtime"))
    _, now = account.as_user(f"cd ~ && sha256sum apps/{APP}/data/kept {account.flatpak}/overrides/{APP}", check=False)
    row("its data and the person's permissions are as they were", now == kept and not account.has(APP), now)
    _, menu = account.as_user(f"cat {account.flatpak}/exports/share/applications/mimeinfo.cache 2>/dev/null; "
                              f"ls {account.flatpak}/exports/share/applications", check=False)
    row("nothing of the removed copy is left in the menu's files", f"{APP}.desktop" not in menu and not account.has(APP), menu)
    _, when = sh(f"journalctl --since=@{since:.3f} _UID={account.uid} -o cat | grep -c 'removed the account.s app/{APP}/'", check=False)
    row("the journal says what was removed", when not in ("", "0"), when)

    for date, words, name in ((NEWER, "newer", "a newer copy stays"), (NONE, "undated", "a copy whose age cannot be told stays")):
        account.empty()
        install(account, [copy(date, words)])
        account.sign_out()
        account.sign_in()
        account.settle()
        ran = account.show(UNIT, "ExecMainStartTimestampMonotonic").get("ExecMainStartTimestampMonotonic", "0")
        row(name, account.has(APP) and ran != "0", f"the step ran: {ran}")

    # None of ours in the account: nothing is started.
    account.empty()
    account.sign_out()
    t = account.sign_in()
    account.settle()
    s = account.show(UNIT, "ConditionResult", "ExecMainStartTimestampMonotonic", "ConditionTimestampMonotonic")
    row("with no copy of ours, no process is started",
        s.get("ConditionResult") == "no" and s.get("ExecMainStartTimestampMonotonic") == "0" and s.get("ConditionTimestampMonotonic") != "0",
        s, f"sign-in {t:.2f} s")

    # The same with the older copy open: a second run of the step.
    account.empty()
    install(account, [copy(OLDER, "open")])
    # Made here: the account's own folder is not the person's to write.
    said = f"{account.work}/open.out"
    open(said, "w").close()
    os.chown(said, account.uid, account.gid)
    with any_id(account):
        account.as_user(f"systemd-run --user --quiet --collect --unit=sweep-open -p StandardOutput=truncate:{said} -- "
                        f"flatpak run --command=sh {APP} -c 'while sleep 1; do cat /app/words; done'")
        time.sleep(3)
    was_open = account.show("sweep-open.service", "ActiveState").get("ActiveState")
    account.as_user(f"systemctl --user restart {UNIT}", check=False)
    account.settle()
    lines = len(open(said).read().split())
    time.sleep(3)
    since_it_went = open(said).read().split()[lines:]
    is_open = account.show("sweep-open.service", "ActiveState").get("ActiveState")
    row("the older copy goes while it is open, and the open one goes on with its files",
        was_open == "active" and is_open == "active" and not account.has(APP) and set(since_it_went) == {"open"},
        was_open, is_open, since_it_went)
    account.as_user("systemctl --user stop sweep-open.service", check=False)

    # Another holds Flatpak's lock: the sign-in does not wait for it.
    account.empty()
    install(account, [copy(OLDER, "held")])
    account.sign_out()
    lock = f"{account.flatpak}/lock"
    with open(lock, "a+") as held:
        os.chown(lock, account.uid, account.gid)
        fcntl.lockf(held, fcntl.LOCK_EX)
        t = account.sign_in()
        waited_with = account.has(APP)
        time.sleep(3)
        fcntl.lockf(held, fcntl.LOCK_UN)
    for _ in range(100):
        if not account.has(APP):
            break
        time.sleep(0.2)
    row("with Flatpak's lock held, the sign-in goes on after 5 s and the copy goes when it is let go",
        5 <= t < 7 and waited_with and not account.has(APP), f"sign-in {t:.2f} s")


def ten_rows(account):
    """Ten apps that the image also has: a stand-in for the image's
    installation is mounted over it for these rows."""
    runtime = f"org.rouge.Nothing/{sh('flatpak --default-arch')[1]}/1"
    image = f"{account.work}/ten-image"
    config = f"{account.work}/ten-config/installations.d"
    os.makedirs(config, exist_ok=True)
    shutil.rmtree(image, ignore_errors=True)
    os.makedirs(image)
    open(f"{config}/ten.conf", "w").write(f'[Installation "ten"]\nPath={image}\n')
    repo = publish(account, "ten-repo", [("app", a, "stable", IMAGE_DATE, stand_in(a, runtime), "image", 200) for a in TEN])
    with any_id(account):
        fp = f"env FLATPAK_CONFIG_DIR={os.path.dirname(config)} FLATPAK_TRIGGERSDIR=/nonexistent flatpak --installation=ten"
        sh(f"{fp} remote-add --no-gpg-verify ten file://{repo}")
        for a in TEN:
            sh(f"{fp} install -y --noninteractive --no-deps --no-related ten app/{a}/$(flatpak --default-arch)/stable")
    sh(f"chmod -R a+rX {image}")
    account.empty()
    install(account, [("app", a, "stable", OLDER, stand_in(a, runtime), "older", 200) for a in TEN])
    account.sign_out()
    sh(f"mount --bind {image} {CORE}")
    try:
        t = account.sign_in()
        account.settle()
        s = account.show(UNIT, "InactiveExitTimestampMonotonic", "ActiveEnterTimestampMonotonic", "ExecMainExitTimestampMonotonic")
        basic = account.show("basic.target", "ActiveEnterTimestampMonotonic").get("ActiveEnterTimestampMonotonic", "0")
        start, ready, end = (int(s.get(k, 0) or 0) for k in ("InactiveExitTimestampMonotonic", "ActiveEnterTimestampMonotonic",
                                                              "ExecMainExitTimestampMonotonic"))
        left = [a for a in TEN if account.has(a)]
        figures = (f"with ten copies: until the sign-in goes on {(ready - start) / 1e6:.2f} s, until all are gone "
                   f"{(end - start) / 1e6:.2f} s; the whole sign-in {t:.2f} s")
        row("ten older copies go at one sign-in, which does not run into the 5 s bound",
            not left and start and ready and end and (ready - start) < 4.5e6, figures, f"left: {left}")
        # When the last one is said to be gone. The program itself ends a
        # moment after it has said that the sign-in may go on.
        _, lines = sh(f"journalctl -b _UID={account.uid} -o export | grep -a -B30 '^MESSAGE=rouge-apps: removed the account.s app/com.rougeos.Sweep' "
                      "| grep -a '^__MONOTONIC_TIMESTAMP=' || true", check=False)
        gone = max((int(line.split("=")[1]) for line in lines.splitlines()), default=0)
        row("the copies are gone before the sign-in's basic.target",
            not left and gone and gone <= int(basic), f"gone {gone}, basic.target {basic}", f"left: {left}")
    finally:
        account.sign_out()
        sh(f"umount {CORE}")
    account.sign_in()
    account.settle()


def main():
    name, mode = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else ""
    account = Account(name)
    os.makedirs(account.work, exist_ok=True)
    os.chmod(account.work, 0o755)
    masked = f"/etc/systemd/user/{UNIT}"
    drop = f"{masked}.d"
    if mode == "--without-the-step":
        os.symlink("/dev/null", masked)
    elif mode == "--with-a-step-that-takes-all":
        os.makedirs(drop, exist_ok=True)
        open(f"{drop}/all.conf", "w").write(
            "[Service]\nType=oneshot\nExecStart=\nExecStart=flatpak --user uninstall -y --noninteractive --all\n")
    try:
        for part in (apps_rows, ten_rows):
            try:
                part(account)
            except Exception as e:  # noqa: BLE001
                row(f"{part.__name__}: the rows ran to their end", False, repr(e)[-1500:])
    finally:
        with contextlib.suppress(Exception):
            account.sign_out()
        with contextlib.suppress(FileNotFoundError):
            if mode == "--without-the-step":
                os.remove(masked)
            elif mode == "--with-a-step-that-takes-all":
                shutil.rmtree(drop)
    print(json.dumps({"checks": checks, "seen": seen}))


if __name__ == "__main__":
    main()
