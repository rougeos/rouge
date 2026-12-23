"""Two real Files development processes in Kit's private Linux test session."""
from contextlib import closing
from hashlib import sha256
import os
from pathlib import Path
import sqlite3
import sys
import tempfile


def sentinel(database, name):
    database.parent.mkdir(parents=True, mode=0o700)
    with closing(sqlite3.connect(database)) as connection:
        connection.execute("CREATE TABLE sentinel (id TEXT)")
        connection.execute("INSERT INTO sentinel VALUES (?)", (name,))
        connection.commit()


def snapshot(folder):
    result = {}
    for path in folder.rglob("*"):
        info = path.lstat()
        assert not path.is_symlink()
        result[path.relative_to(folder)] = (
            info.st_dev, info.st_ino, info.st_mtime_ns, info.st_ctime_ns,
            sha256(path.read_bytes()).digest() if path.is_file() else None,
        )
    return result


def opened(database):
    with closing(sqlite3.connect(database.as_uri() + "?mode=ro", uri=True)) as connection:
        return connection.execute(
            "SELECT window_key, path, selected, direction FROM open_windows ORDER BY rowid").fetchall()


def check_shutdown(app):
    # App.stop sends one SIGTERM. A timed-out closing can also exit zero.
    assert app.p.returncode == 0, app.p.returncode
    trace = Path(app.err_path).read_text(errors="replace")
    assert any('"what":"closing-sent"' in line and '"reason":"Ended"' in line
               for line in trace.splitlines())
    assert '"what":"closing-answered"' in trace
    assert '"what":"closing-bound"' not in trace and '"what":"closing-held"' not in trace
    assert "an onClosing handler failed" not in trace


def exercise(home):
    from check import APP, MANIFEST, App, click, rows
    from launches import owner_pid
    from painter import wait_for

    installed = MANIFEST["kit"]["id"]
    dev = installed + ".Devel"
    installs = home / "apps"
    for name in (installed, "org.example.FilesTrial"):
        sentinel(installs / name / "data/windows.sqlite", name)
    before = snapshot(installs)
    user = home / "user"
    user.mkdir()
    names = ["A.txt", "Z.txt"]
    for name in names:
        (user / name).touch()

    shared = home / "shared"
    shared.mkdir()
    database = shared / dev / "data/windows.sqlite"
    env = dict(HOME=str(home), XDG_DATA_HOME=str(shared), XDG_CACHE_HOME=None,
               HOST_XDG_DATA_HOME=None, HOST_XDG_CACHE_HOME=None, KIT_NEW_INSTANCE=None,
               XDG_CONFIG_HOME=str(home / "config"), KIT_APP_ID=None, KIT_TRACE_WINDOW="1")
    saved = []
    previous = None
    for start in (1, 2):
        assert owner_pid(dev) is None
        app = App(dev=True, cwd=APP, size=None, env=env, n=f"files-dev-{start}")
        try:
            app.wait_first_frame(60)
            # The demo's probe socket never appears in Files.
            assert wait_for(lambda: Path(app.insp_path).is_socket())
            assert owner_pid(dev) == app.p.pid and owner_pid(installed) is None
            assert wait_for(lambda: rows(app) == names), rows(app)
            assert database.parent.stat().st_mode & 0o777 == 0o700
            assert (home / ".cache" / dev / "cache").stat().st_mode & 0o777 == 0o700
            identity = database.stat()
            if previous:
                assert os.path.samestat(identity, previous)
            previous = identity
            current = opened(database)
            assert len(current) == start and current[:-1] == saved
            assert current[-1][1:] == ("", "[]", "ascending")
            assert current[-1][0] not in {row[0] for row in saved}
            if start == 1:
                click(app, "files-table-h-name")
                assert wait_for(lambda: rows(app) == names[::-1])
                click(app, "files-table-Z.txt")
                current[-1] = (current[-1][0], "", '["Z.txt"]', "descending")
                assert wait_for(lambda: opened(database) == current)
            saved = current
        finally:
            app.stop()
        check_shutdown(app)
        assert wait_for(lambda: owner_pid(dev) is None)
        assert opened(database) == saved
        assert snapshot(installs) == before
        assert set(home.rglob("windows.sqlite")) == {
            database, installs / installed / "data/windows.sqlite",
            installs / "org.example.FilesTrial/data/windows.sqlite",
        }
        print(f"PASS Files dev start {start}, shared/{dev}/data/windows.sqlite, "
              f"{len(saved)} windows, installed and trial sentinels unchanged", flush=True)


if __name__ == "__main__":
    if sys.platform != "linux" or os.environ.get("KIT_IN_BOX") != "1" or not __debug__:
        raise SystemExit("Requires the Linux Kit test container with assertions enabled")
    state = Path(os.environ["SESS_STATE"])
    if (os.environ.get("XDG_RUNTIME_DIR") != str(state / "xdg")
            or os.environ.get("DBUS_SESSION_BUS_ADDRESS") != f"unix:path={state}/bus"
            or not (state / "vinput.pid").is_file()):
        raise SystemExit("Start Kit's private test session first")
    with tempfile.TemporaryDirectory(dir=state, prefix="files-") as home:
        exercise(Path(home))
