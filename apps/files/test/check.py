"""Run the shipped Files bundle against generated folders in Kit's headless Linux session."""
from pathlib import Path
import json
import shlex
import sys
import tempfile

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
sys.path.insert(0, str(KIT / "tests/lib"))
sys.path.insert(0, str(KIT / "packages/components/test"))
from kitapp import App
from behaviour import check, chord, click, failures, node, typed, wait_for, walk


def rows(app):
    listing = node(app, "files-table-list")
    return [item["id"].removeprefix("files-table-") for item in walk(listing) if item.get("role") == "row"]


def exercise(app, home):
    app.wait_first_frame()
    app.wait_sockets()
    app.inspect.idle(5)
    ascending = ["Documents", "Music", "Pictures", ".profile", "A.txt", "Z.txt"]
    descending = ["Pictures", "Music", "Documents", "Z.txt", "A.txt", ".profile"]
    check("files-home.contents", rows(app) == ascending, rows(app))
    for dark in (True, False):
        app.inspect.call("appearance", dark=dark)
        app.inspect.idle(5)
        app.inspect.present()
        mode = "dark" if dark else "light"
        app.inspect.snapshot(str(KIT / f"tests/results/files-home-{mode}.png"))
        check(f"files-home.{mode}", rows(app) == ascending, rows(app))

    click(app, "files-table-h-name")
    check("files-home.descending", rows(app) == descending, rows(app))
    click(app, "files-table-h-name")
    check("files-home.ascending", rows(app) == ascending, rows(app))

    # A first click hints the child. Record every frame through the open, including
    # the old selection. The first different set of rows must be the entire child.
    click(app, "files-table-Documents")
    states = node(app, "files-table-Documents").get("states", [])
    check("files-home.select", "selected" in states, states)
    app.inspect.call("lists", record=True)
    chord("ctrl", "Down")
    app.inspect.idle(5)
    app.inspect.present()
    frames = app.inspect.call("lists", record=False)["drawn"]
    child = [".private", "Guide.md"]
    names = ascending + child
    seen = [[name for name in names if "files-table-" + name in frame["nodes"]] for frame in frames]
    check("files-home.cached-first-frame", bool(seen) and seen[-1] == child
          and all(frame in (ascending, child) for frame in seen), seen[:10])

    added = home / "Documents" / "Plan.md"
    added.touch()
    check("files-home.add", wait_for(lambda: rows(app) == child + ["Plan.md"]), rows(app))
    added.unlink()
    check("files-home.remove", wait_for(lambda: rows(app) == child), rows(app))
    click(app, "files-toolbar-back")
    check("files-home.back", rows(app) == ascending and "selected" in
          node(app, "files-table-Documents").get("states", []), rows(app))
    click(app, "files-toolbar-forward")
    check("files-home.forward", rows(app) == child, rows(app))
    click(app, "files-toolbar-search")
    typed("guide")
    check("files-home.search", rows(app) == ["Guide.md"], rows(app))


def main():
    args = shlex.split(json.loads((APP / "package.json").read_text())["scripts"]["start"])
    size = args[args.index("--size") + 1]
    output = KIT.parent / "build"
    output.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output, prefix="files-home-") as root:
        home = Path(root) / "user"
        for folder in ("Documents", "Pictures", "Music"):
            (home / folder).mkdir(parents=True)
        for name in (".profile", "A.txt", "Z.txt", "Documents/.private", "Documents/Guide.md"):
            (home / name).touch()
        app = App(bundle=str(APP / "dist/app.mjs"), cwd=APP, size=size,
                  args=args[args.index("--bundle") + 2:],
                  env={"HOME": root, "KIT_WATCH_DRAWN": "files-table-*"})
        try:
            exercise(app, home)
        finally:
            app.stop()


if __name__ == "__main__":
    main()
    sys.exit(len(failures))
