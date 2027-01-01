"""A kind of file that only an installed app defines (T3138): a double press in the shipped Files
bundle on a project file starts that app, and the list that Default Apps reads has the kind with its
name. The app is a stand-in (test/open.py) and so is the apps service, on a socket of its own.
"""
from pathlib import Path
import json
import os
import shlex
import socket
import sys
import tempfile
import threading

from check import APP, KIT, MANIFEST, account_folder, launch_env
from kitapp import App, centre, pointer
from checks import check, failures
from driving import wait_for
from reading import node
from open import RECEIVER, after, received

PROJECT = "Intro.ecproj"
KINDS = {"parameters": {"kinds": [{"app": "org.example.Effects", "kind": "application/x-effect-project",
                                   "extensions": ["ecproj"], "name": {"en": "Effect project"}}]}}


def service(path):
    """Answers every call with the kinds, and keeps the calls."""
    calls = []
    listener = socket.socket(socket.AF_UNIX)
    listener.bind(str(path))
    listener.listen()

    def serve():
        while True:
            stream, _ = listener.accept()
            with stream:
                call = b""
                while not call.endswith(b"\0"):
                    part = stream.recv(4096)
                    if not part:
                        break
                    call += part
                calls.append(json.loads(call.rstrip(b"\0")))
                stream.sendall(json.dumps(KINDS).encode() + b"\0")

    threading.Thread(target=serve, daemon=True).start()
    return calls


def main():
    args = shlex.split(MANIFEST["scripts"]["start"])
    bundle = str(APP / args[args.index("--bundle") + 1])
    output = Path(os.environ.get("FILES_TEST_ROOT", KIT.parent / "build"))
    output.mkdir(exist_ok=True)
    # Not under /tmp: a file there is given to no app.
    with tempfile.TemporaryDirectory(dir=output, prefix="files-kinds-") as temporary, \
            tempfile.TemporaryDirectory(prefix="kinds-") as run:
        root = Path(temporary).resolve()
        account = root / "account"
        home = account / "files"
        home.mkdir(parents=True)
        (home / PROJECT).write_text("a project")
        log = root / "received"
        log.touch()
        receiver = root / "receive"
        receiver.write_text(RECEIVER.format(log=shlex.quote(str(log))))
        receiver.chmod(0o755)
        entries = root / "installed" / "applications"
        entries.mkdir(parents=True)
        (entries / "org.example.Effects.desktop").write_text(
            "[Desktop Entry]\nType=Application\nName=Effects\n"
            f"Exec={receiver} Effects %F\nMimeType=application/x-effect-project;\n")
        # A short path: a socket's has little room.
        sock = Path(run) / "apps"
        calls = service(sock)
        env = {**account_folder(account), "KIT_LANG": "en", "KIT_TEST_APPS_SOCKET": str(sock),
               "XDG_DATA_DIRS": f"{root / 'installed'}:/usr/local/share:/usr/share"}
        launch_env(account)
        app = App(bundle=bundle, cwd=APP, size=None, args=args[args.index("--bundle") + 2:], env=env)
        try:
            app.wait_first_frame()
            app.wait_sockets()
            app.inspect.idle(5)
            ident = f"files-table-{PROJECT}"
            wait_for(lambda: node(app, ident))
            x, y = centre(app, ident)
            pointer("move", int(x), int(y))
            pointer("click")
            pointer("click")
            got = after(log, 0)
            check("app-kinds.double-press", got == [["Effects", str(home / PROJECT), "a project"]], got)
            check("app-kinds.asked", [c["method"] for c in calls][:1] == ["com.rougeos.Apps.FileKinds"], calls)
        finally:
            app.stop()

        listed = root / "kinds.json"
        app = App(bundle=str(APP / "dist/appKinds.mjs"), cwd=APP, size=None, args=(),
                  env={**env, "KIT_TEST_KINDS_OUT": str(listed)})
        try:
            wait_for(lambda: listed.exists() and listed.read_text().endswith("}"), 100)
            kinds = json.loads(listed.read_text()).get("kinds", []) if listed.exists() else []
            row = next((k for k in kinds if k.get("fileKind") == "application/x-effect-project"), None)
            check("app-kinds.default-apps",
                  row is not None and row.get("name") == "Effect project" and row.get("extensions") == ["ecproj"]
                  and row.get("defaultId") == "org.example.Effects", row or len(kinds))
        finally:
            app.stop()
            account.chmod(0o755)
            if failures:
                print(Path(app.err_path).read_text()[-3000:], flush=True)


if __name__ == "__main__":
    main()
    sys.exit(len(failures))
