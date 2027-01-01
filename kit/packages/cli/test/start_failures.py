#!/usr/bin/env python3
"""A start that cannot load its app ends at once, loudly (`start-failures`; T384).

An app started on a bundle that does not exist used to open a window, draw nothing, print nothing
and never exit: in the worker model the launcher's thread is held in the drawing loop, so the
worker's error never reached it. Each case here starts the app as `kit-react start` (or `dev`)
does and wants:
- an exit with a failing code,
- the path of the bundle (or the entry) in what it printed,
- the exit within a second of the failure: of the start for a file that cannot be read (no window
  is opened for it), of the error's line for a module that throws while loading (the window is
  open by then, and closed again).

The cases:
- `missing`: a bundle that does not exist; also through `--app DIR`, as an installed app starts;
- `unreadable`: a folder where the bundle should be, and a file with no read permission (not when
  the check runs as root, who reads it anyway);
- `throws`: a bundle that throws at its top level, in the worker model (the default) and on the
  interface thread;
- `throws-after-render`: a bundle that throws after the test app's bundle, imported first, has
  loaded the renderer, connected to the window and rendered;
- `awaits`: a bundle whose top-level `await` is rejected (T306: the demo on the first image, whose
  database could not be opened);
- `first-render`, `first-effect`: a bundle that loads, whose first render throws, or an effect of
  it, in the worker model and on the interface thread (`-interface`); `first-start`: one whose own
  start is rejected before it renders; `first-wait`: one that has rendered nothing yet when a timer
  of its own throws; `first-exit`: one that ends itself before it renders, with the status it
  gives, which the worker's own exit would lose. No window was ever shown for any of them, so a
  process that went on would be one nobody sees (app/startFailure.tsx, T306);
- `later-render`: a render that throws once the first frame is on screen does not end the app: its
  window is there, for the person to close;
- `kept.windowless-render`, `kept.later-render`: an app that runs without a window, whose first
  render throws in a start with none, or a later one that takes its window with it: either way no
  window is left, and its unit starts it again only once it has ended;
- `interface`: a bundle built for a later interface of the framework, and one that does not say for
  which (docs/interface-number.md): refused before a window opens and before any of it runs;
- `dev`: a missing entry, and an entry that throws while loading, in dev mode.
- `starts`: a bundle that loads starts, and is still running after the others' second.
- `lone`: the launcher as the image has it, one file that esbuild bundled from cli.mjs with the
  options of os/elements/kit/launcher.bst, alone in a folder, the native module named by
  KIT_ADDON (as the image's /usr/bin/kit-react does): a built app starts through it in the default
  model and draws its first frame (`lone.starts`), and a bundle that throws while loading fails
  loudly through it (`lone.throws`). Kit's other checks run the launcher from the source tree,
  where every file of packages/cli/node is beside it; a launcher that names one of them at run
  time breaks only on the image (T384's first form did, with a worker file of its own).

Linux, in the headless session (tests/lib/session.sh), after behaviour.sh has built the test app.
  python3 start_failures.py"""
import json, os, re, shutil, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import CLI, NODE, PAINTER_ENV, RUN  # noqa: E402
from checks import check, failures  # noqa: E402

TEST_APP = os.path.join(KIT, "packages", "components", "test", "app")
BUILT = os.path.join(TEST_APP, "dist", "app.mjs")
FAILING = os.path.join(TEST_APP, "dist", "startFailure.mjs")
WORK = os.path.join(RUN, "start-failures")
# A start that has not ended by then hangs, as T384's did: it is stopped and the case fails.
HANG_S = 20
LIMIT_S = 1.0
# The launcher's line that ends a start (packages/cli/node/start-failure.mjs).
FAILURE_LINE = re.compile(r"kit-react (start|dev): ")
with open(os.path.join(KIT, "packages", "cli", "interface", "version.json")) as f:
    # The first line of every bundle this framework serves (packages/cli/node/interface-line.mjs).
    INTERFACE_LINE = f"// kit-interface {json.load(f)['version']}\n"


def start(name, args, cwd=WORK, cli=CLI, env=None, failure=FAILURE_LINE, hang_s=HANG_S):
    """Runs the launcher with `args` until it ends (or `hang_s`). Returns what was seen: its exit
    code, the end of its standard error, whether it said that its first frame was shown, and the
    seconds to its exit from the start, and from the first line of its failure (`failure`)."""
    err_path = os.path.join(WORK, f"{name}.err")
    env = dict(os.environ, **PAINTER_ENV["cpu"], **(env or {}))
    env.pop("KIT_INSPECT", None)
    with open(err_path, "w") as err:
        t0 = time.monotonic()
        p = subprocess.Popen([NODE, cli, *args, "--size", "400x300"], cwd=cwd, env=env,
                             stdout=subprocess.DEVNULL, stderr=err, start_new_session=True)
        failed_at = None
        while p.poll() is None and time.monotonic() - t0 < hang_s:
            if failed_at is None and failure.search(open(err_path, errors="replace").read()):
                failed_at = time.monotonic()
            time.sleep(0.005)
        ended = p.poll() is not None
        t1 = time.monotonic()
        if not ended:
            os.killpg(p.pid, 9)
            p.wait()
    text = open(err_path, errors="replace").read()
    if failed_at is None and failure.search(text):
        failed_at = t1
    return {"code": p.returncode if ended else "hung", "s": round(t1 - t0, 2),
            "after_error_s": round(t1 - failed_at, 2) if failed_at else None,
            "first_frame": '"event":"first-frame"' in text, "stderr": text[-600:]}


def failed_loudly(name, args, path, window, cwd=WORK, cli=CLI, env=None, says=""):
    """The case ends with a failing code, names `path`, says `says`, and ends within the limit: of
    the start (no window) or of its error line (a window had opened)."""
    seen = start(name, args, cwd, cli, env)
    seen["path"] = path
    in_time = seen["s"] <= LIMIT_S if not window else seen["after_error_s"] is not None and seen["after_error_s"] <= LIMIT_S
    check(f"start-failures.{name}", isinstance(seen["code"], int) and seen["code"] != 0
          and path in seen["stderr"] and says in seen["stderr"] and in_time, seen)


def failed_unseen(name, fails, error, args=(), cwd=WORK, code=1):
    """An app with no window on screen ends within the limit of its error, with a failing code (1,
    or the app's own) and the error in what it printed."""
    seen = start(name, ["start", "--bundle", FAILING, *args], cwd, env={"KIT_TEST_FAILS": fails}, failure=re.compile(re.escape(error)))
    check(f"start-failures.{name}", seen["code"] == code
          and seen["after_error_s"] is not None and seen["after_error_s"] <= LIMIT_S, seen)


def write(path, text):
    with open(path, "w") as f:
        f.write(text)


def main():
    shutil.rmtree(WORK, ignore_errors=True)
    os.makedirs(WORK)
    if not os.path.exists(BUILT):
        check("start-failures.built", False, {"missing": BUILT, "hint": "behaviour.sh builds the test app first"})
        return

    missing = os.path.join(WORK, "dist", "nowhere.mjs")
    failed_loudly("missing", ["start", "--bundle", missing], missing, window=False)
    app = os.path.join(WORK, "installed")
    os.makedirs(app)
    write(os.path.join(app, "package.json"), '{"name": "installed", "kit": {"id": "com.rougeos.StartFailures", "name": "Start failures"}}\n')
    failed_loudly("missing-installed", ["start", "--app", app], os.path.join(app, "dist", "app.mjs"), window=False)

    folder = os.path.join(WORK, "folder.mjs")
    os.makedirs(folder)
    failed_loudly("unreadable-folder", ["start", "--bundle", folder], folder, window=False)
    if os.geteuid() != 0:
        closed = os.path.join(WORK, "closed.mjs")
        write(closed, "export {};\n")
        os.chmod(closed, 0)
        failed_loudly("unreadable-file", ["start", "--bundle", closed], closed, window=False)
    else:
        print("UNJUDGED start-failures.unreadable-file: run as root, who reads a file with no read permission", flush=True)

    throws = os.path.join(WORK, "throws.mjs")
    write(throws, INTERFACE_LINE + 'throw new Error("thrown while loading");\n')
    failed_loudly("throws", ["start", "--bundle", throws], throws, window=True)
    failed_loudly("throws-interface", ["start", "--bundle", throws, "--interface"], throws, window=True)
    after = os.path.join(WORK, "after-render.mjs")
    write(after, INTERFACE_LINE + f'import {BUILT!r};\nthrow new Error("thrown after the app was drawn");\n')
    failed_loudly("throws-after-render", ["start", "--bundle", after], after, window=True)

    awaits = os.path.join(WORK, "awaits.mjs")
    write(awaits, INTERFACE_LINE + 'await Promise.reject(new Error("rejected while loading"));\n')
    failed_loudly("awaits", ["start", "--bundle", awaits], awaits, window=True)
    failed_loudly("awaits-interface", ["start", "--bundle", awaits, "--interface"], awaits, window=True)

    if os.path.exists(FAILING):
        for thread, args in (("", ()), ("-interface", ("--interface",))):
            failed_unseen(f"first-render{thread}", "render", "thrown in the first render", args)
            failed_unseen(f"first-effect{thread}", "effect", "thrown in the first effect", args)
            failed_unseen(f"first-start{thread}", "start", "rejected before the first render", args)
            failed_unseen(f"first-wait{thread}", "wait", "thrown while it had nothing to show", args)
        # On the interface thread this is Node's own exit, and prints nothing.
        failed_unseen("first-exit", "exit", "ended before it drew anything, with status 3", code=3)
        kept = os.path.join(WORK, "kept")
        os.makedirs(kept)
        write(os.path.join(kept, "package.json"), '{"name": "kept", "kit": {"id": "com.rougeos.test.KeptFailure", "runsWithoutWindow": true}}\n')
        failed_unseen("kept.windowless-render", "render", "thrown in the first render", ("--windowless",), kept)
        failed_unseen("kept.later-render", "update", "thrown in a later render", (), kept)
        # On screen for a second, then its error, then well past the limit: still there.
        seen = start("later-render", ["start", "--bundle", FAILING], env={"KIT_TEST_FAILS": "update"},
                     failure=re.compile("thrown in a later render"), hang_s=6)
        check("start-failures.later-render", seen["code"] == "hung" and seen["first_frame"]
              and seen["after_error_s"] is not None and seen["after_error_s"] > LIMIT_S, seen)
    else:
        check("start-failures.built-failing", False, {"missing": FAILING, "hint": "behaviour.sh builds it first"})

    ran = os.path.join(WORK, "ran")
    for name, line, says in (("later", "// kit-interface 9999.0\n", "the framework is too old"), ("unnamed", "", "the app is too old")):
        other = os.path.join(WORK, f"{name}.mjs")
        write(other, f'{line}import("node:fs").then((fs) => fs.writeFileSync({ran!r}, ""));\n')
        failed_loudly(f"interface-{name}", ["start", "--bundle", other], other, window=False, says=says)
    check("start-failures.interface-nothing-ran", not os.path.exists(ran), {"file": ran})

    css = os.path.join(TEST_APP, "app.css")
    no_entry = os.path.join(WORK, "nowhere.tsx")
    failed_loudly("dev-missing", ["dev", "--entry", no_entry, "--css", css], no_entry, window=False)
    dev_throws = os.path.join(WORK, "devThrows.tsx")
    write(dev_throws, 'throw new Error("thrown while loading");\n')
    failed_loudly("dev-throws", ["dev", "--entry", dev_throws, "--css", css], dev_throws, window=True)

    # A bundle that loads is not ended by any of this: still running well after the second.
    env = dict(os.environ, **PAINTER_ENV["cpu"])
    env.pop("KIT_INSPECT", None)
    with open(os.path.join(WORK, "starts.err"), "w") as err:
        p = subprocess.Popen([NODE, CLI, "start", "--bundle", BUILT, "--size", "400x300"], cwd=TEST_APP, env=env,
                             stdout=subprocess.DEVNULL, stderr=err, start_new_session=True)
        time.sleep(4)
        running = p.poll() is None
        if running:
            os.killpg(p.pid, 15)
        try:
            p.wait(timeout=10)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, 9)
            p.wait()
    seen = {"running_after_4s": running, "stderr": open(os.path.join(WORK, "starts.err"), errors="replace").read()[-400:]}
    check("start-failures.starts", running and not FAILURE_LINE.search(seen["stderr"]), seen)
    lone()


# The launcher bundled as os/elements/kit/launcher.bst bundles it (its esbuild call, run from kit/).
LONE_BUILD = ["packages/cli/node/cli.mjs", "--bundle", "--platform=node", "--format=esm", "--target=es2023",
              "--external:./build.mjs", "--log-level=warning"]
ADDON = os.path.join(KIT, "target", "addon", "kit_node_host.node")


def lone():
    folder = os.path.join(WORK, "lone")
    os.makedirs(folder)
    launcher = os.path.join(folder, "kit-react.mjs")
    # The workspace's packages, at the repository's root beside kit/ (T244).
    esbuild = os.path.join(os.path.dirname(KIT), "node_modules", ".bin", "esbuild")
    built = subprocess.run([esbuild, *LONE_BUILD, f"--outfile={launcher}"], cwd=KIT, capture_output=True, text=True, timeout=60)
    beside = sorted(os.listdir(folder))
    if built.returncode != 0 or beside != ["kit-react.mjs"]:
        check("start-failures.lone.built", False, {"code": built.returncode, "stderr": built.stderr[-400:], "folder": beside})
        return
    # As the image's /usr/bin/kit-react sets them: the module and the fonts named, nothing found
    # beside the launcher.
    fonts = os.path.join(KIT, "fonts", "files")
    env = {"KIT_ADDON": ADDON,
           "KIT_FONT_INTERFACE": f"{fonts}/InterVariable.ttf:{fonts}/InterVariable-Italic.ttf",
           "KIT_FONT_CODE": f"{fonts}/CommitMono-VF.ttf",
           "KIT_FONT_SCRIPTS": f"Thai={fonts}/RougeSystemThai.ttf:Hang={fonts}/RougeSystemKorean.ttf"}

    # The default model, a built app: its first frame, and still running after it.
    err_path = os.path.join(WORK, "lone-starts.err")
    e = dict(os.environ, **PAINTER_ENV["cpu"], **env)
    e.pop("KIT_INSPECT", None)
    first = None
    with open(err_path, "w") as err:
        t0 = time.monotonic()
        p = subprocess.Popen([NODE, launcher, "start", "--bundle", BUILT, "--size", "400x300"], cwd=TEST_APP, env=e,
                             stdout=subprocess.DEVNULL, stderr=err, start_new_session=True)
        while p.poll() is None and time.monotonic() - t0 < HANG_S and first is None:
            m = re.search(r'\{"event":"first-frame"[^{}]*\}', open(err_path, errors="replace").read())
            first = m.group(0) if m else None
            time.sleep(0.005)
        time.sleep(1)
        running = p.poll() is None
        if running:
            os.killpg(p.pid, 15)
        try:
            p.wait(timeout=10)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, 9)
            p.wait()
    text = open(err_path, errors="replace").read()
    check("start-failures.lone.starts", first is not None and running and not FAILURE_LINE.search(text),
          {"first_frame": first, "running_1s_after": running, "stderr": text[-400:]})

    throws = os.path.join(WORK, "throws.mjs")
    failed_loudly("lone.throws", ["start", "--bundle", throws], throws, window=True, cli=launcher, env=env)


main()
shutil.rmtree(WORK, ignore_errors=True)
sys.exit(len(failures))
