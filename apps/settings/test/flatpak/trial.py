"""Offline packaging probe, run as a disposable Linux user in a test machine.

Run apps/settings/test/flatpak/run.sh on Linux with bubblewrap, Flatpak,
GnuPG, bash, ldd and Python 3.
The shell peer exercises the wire format only. It does not run React.
"""

import asyncio
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

APP = "org.rouge.Test.Settings"
RUNTIME = "org.rouge.Test.SettingsPlatform"


def run(*args):
    return subprocess.check_output(args, text=True, timeout=30).strip()


def runtime(arch, signing):
    # Minimal runtime like os/tests/flatpak-repo.sh. Only bring in bash and
    # its loader and libraries. No network access or external SDK required.
    bash = "/usr/bin/bash"
    for source in [bash, *re.findall(r"/\S+", run("ldd", bash))]:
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


async def exchange(rows):
    location = Path(run("flatpak", "info", "--user", "--show-location", APP))
    if json.loads((location / "files/rows.json").read_text()) != rows:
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
    print(rows, "Mail off -> on")


def probe():
    print(run("flatpak", "--version"))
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
    first = run("flatpak", "info", "--user", "--show-commit", APP)
    asyncio.run(asyncio.wait_for(exchange(["mail"]), 10))
    publish(arch, signing, ["mail", "calendar"])
    run("flatpak", "update", "--user", "-y", APP)
    if first == run("flatpak", "info", "--user", "--show-commit", APP):
        raise ValueError("deployment unchanged")
    asyncio.run(asyncio.wait_for(exchange(["mail", "calendar"]), 10))
    run("flatpak", "update", "--user", "-y", f"--commit={first}", APP)
    if first != run("flatpak", "info", "--user", "--show-commit", APP):
        raise ValueError("rollback failed")
    asyncio.run(asyncio.wait_for(exchange(["mail"]), 10))
    run("flatpak", "uninstall", "--user", "-y", APP)
    if APP in run("flatpak", "list", "--user", "--app", "--columns=application").splitlines():
        raise ValueError("app still installed")
    print("Removed")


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
