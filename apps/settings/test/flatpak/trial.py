"""Offline packaging probe, run as a disposable Linux user in a test machine.

Run apps/settings/test/flatpak/run.sh on Linux with bubblewrap, Flatpak,
GnuPG, bash, ldd and Python 3.
The default peer is a shell script. To exercise React on Linux with Node installed,
run from the repository root after installing the workspace dependencies.

    mkdir -p build/t489
    node apps/settings/test/provider/child.mjs --bundle > build/t489/peer.mjs
    bash apps/settings/test/flatpak/run.sh --bundle build/t489/peer.mjs

For extracted packages, insert the tools directory before --bundle.
"""

import asyncio
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

APP = "org.rouge.Test.Settings"
RUNTIME = "org.rouge.Test.SettingsPlatform"


PEER = Path("/peer.mjs")
LOG = sys.stderr if os.environ.get("TRIAL_OBSERVE") else sys.stdout


def run(*args):
    return subprocess.check_output(args, text=True, timeout=30).strip()


def runtime(arch, signing):
    # Only the selected executables and their loader and libraries.
    sources = {"/usr/bin/bash"}
    if PEER.exists():
        sources.add("/usr/bin/node")
    for binary in sorted(sources):
        sources.update(re.findall(r"/\S+", run("ldd", binary)))
    for source in sorted(sources):
        target = Path("platform/usr") / source.removeprefix("/usr/").lstrip("/")
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(source, target)
    Path("platform/usr/bin/sh").symlink_to("bash")
    Path("platform/metadata").write_text(
        f"[Runtime]\nname={RUNTIME}\nruntime={RUNTIME}/{arch}/1\nsdk={RUNTIME}/{arch}/1\n"
    )
    run("flatpak", "build-export", "--runtime", "--files=usr", *signing, "repo", "platform", "1")


def publish(arch, signing, rows):
    Path("app/files/bin").mkdir(parents=True, exist_ok=True)
    Path("app/export").mkdir(exist_ok=True)
    Path("app/metadata").write_text(
        f"[Application]\nname={APP}\nruntime={RUNTIME}/{arch}/1\nsdk={RUNTIME}/{arch}/1\ncommand=page\n"
    )
    Path("app/files/rows.json").write_text(json.dumps(rows))
    peer = Path("app/files/bin/page")
    if PEER.exists():
        shutil.copy(PEER, "app/files/bin/peer.mjs")
        peer.write_text("""#!/usr/bin/bash
set -eu
[[ -f /.flatpak-info ]]
exec /usr/bin/node /app/bin/peer.mjs
""")
    else:
        peer.write_text("""#!/usr/bin/bash
set -eu
[[ -f /.flatpak-info ]]
echo '{"version":1,"revision":0,"isChecked":false,"status":"off"}'
IFS= read -r request
[[ $request == '{"version":1,"revision":0,"isChecked":true}' ]]
echo '{"version":1,"revision":1,"isChecked":true,"status":"on"}'
""")
    peer.chmod(0o755)
    run("flatpak", "build-export", *signing, "repo", "app", "stable")
    run("flatpak", "build-update-repo", *signing, "repo")


def deployed():
    return run("flatpak", "info", "--user", "--show-commit", APP)


def observe(snapshot):
    # The test host acknowledges each installed state before the next change.
    if not os.environ.get("TRIAL_OBSERVE"):
        return
    print(json.dumps(snapshot), flush=True)
    if input() != "next":
        raise ValueError("expected acknowledgement")


async def exchange(rows, update):
    # This probe controls all deployment changes. Comparing commits here tests
    # dropping a delayed reply, not authenticating the process that was launched.
    opened = deployed()
    location = Path(run("flatpak", "info", "--user", "--show-location", APP))
    installed = json.loads((location / "files/rows.json").read_text())
    if installed != rows:
        raise ValueError("wrong installed rows")
    peer = await asyncio.create_subprocess_exec(
        "flatpak", "run", "--user", "--sandbox", "--command=page", APP,
        stdin=asyncio.subprocess.PIPE, stdout=asyncio.subprocess.PIPE, limit=1024,
    )
    try:
        initial = json.loads(await peer.stdout.readline())
        if initial != {"version": 1, "revision": 0, "isChecked": False, "status": "off"}:
            raise ValueError("unexpected initial state")
        request = {"version": 1, "revision": initial["revision"], "isChecked": True}
        peer.stdin.write((json.dumps(request, separators=(",", ":")) + "\n").encode())
        await peer.stdin.drain()
        if update:
            # Keep the old pipe open through the install. Its revision 1 reply
            # would otherwise look exactly like a response from the new peer.
            await asyncio.to_thread(run, "flatpak", "update", "--user", "-y", APP)
        reply = json.loads(await peer.stdout.readline())
        if reply != {"version": 1, "revision": 1, "isChecked": True, "status": "on"}:
            raise ValueError("unexpected reply")
        peer.stdin.close()
        if await peer.stdout.readline() or await peer.wait():
            raise ValueError("unclean exit")
    finally:
        if peer.returncode is None:
            peer.kill()
            await peer.wait()
    return dict(commit=opened, rows=installed, reply=reply) if opened == deployed() else None


def check(rows, *, update=False):
    snapshot = asyncio.run(asyncio.wait_for(exchange(rows, update), 40 if update else 10))
    if update and snapshot is not None:
        raise ValueError("accepted a reply from the previous deployment")
    if not update and snapshot is None:
        raise ValueError("lost the current session")
    print(rows, "discarded previous deployment reply" if update else "Mail off -> on", file=LOG)
    if not update:
        observe(snapshot)


def probe():
    print(run("flatpak", "--version"), "React" if PEER.exists() else "shell", file=LOG)
    arch = run("flatpak", "--default-arch")
    run("gpg", "--batch", "--passphrase", "", "--quick-gen-key", "Trial <test@invalid>", "ed25519", "sign", "never")
    keys = run("gpg", "--batch", "--with-colons", "--list-secret-keys")
    key = next(line.split(":")[9] for line in keys.splitlines() if line.startswith("fpr:"))
    run("gpg", "--batch", "--output", "key.gpg", "--export", key)
    signing = [f"--gpg-sign={key}", f"--gpg-homedir={Path.cwd()}/keys"]
    runtime(arch, signing)
    publish(arch, signing, ["mail"])
    run("flatpak", "remote-add", "--user", "--gpg-import=key.gpg", "trial", Path("repo").absolute().as_uri())
    run("flatpak", "install", "--user", "-y", "trial", APP)
    first = deployed()
    check(["mail"])
    publish(arch, signing, ["mail", "calendar"])
    check(["mail"], update=True)
    check(["mail", "calendar"])
    run("flatpak", "update", "--user", "-y", f"--commit={first}", APP)
    if first != deployed():
        raise ValueError("rollback failed")
    check(["mail"])
    run("flatpak", "uninstall", "--user", "-y", APP)
    if APP in run("flatpak", "list", "--user", "--app", "--columns=application").splitlines():
        raise ValueError("app still installed")
    observe(dict(commit=None, rows=[], reply=None))
    print("Removed", file=LOG)


if __name__ == "__main__":
    if Path.cwd() != Path("/trial") or os.environ.get("HOME"):
        raise SystemExit("Use run.sh in a disposable namespace")
    for name, folder in {
        "HOME": "home", "GNUPGHOME": "keys", "TMPDIR": "tmp",
        "XDG_RUNTIME_DIR": "run", "FLATPAK_USER_DIR": "installation",
        "FLATPAK_SYSTEM_DIR": "system",
    }.items():
        Path(folder).mkdir(mode=0o700)
        os.environ[name] = str(Path.cwd() / folder)
    probe()
