"""No program an app starts meets a graphics driver that is being closed (T1887). The Vulkan loader
closes a driver that refuses the computer each time it is asked what there is, and Node starts
programs with fork(), which runs the fork handlers the driver left: the app crashed. The framework
tells the loader to close nothing (keep_graphics_drivers, crates/backend-rune).

The driver is tests/tools/refusing-driver.c, listed for this app alone, and the app
(app/spawns.tsx) starts programs one after the other from its first line. Checked:

- `graphics-drivers.asked`: the loader did ask the driver (without it the rest says nothing).
- `graphics-drivers.alive`: the app is still there after starting programs for 3 s. FAIL on main,
  where the first start made while the driver is closed ends it with a segmentation fault.
- `graphics-drivers.kept`: the driver is never closed. FAIL on main.
- `graphics-drivers.switch`: the loader's switch is in neither a child's environment nor the
  process's own by the time the driver is asked, so that no program the app starts has it.

    python3 packages/components/test/graphics_drivers.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402

DRIVER = os.path.join(KIT, "target", "addon", "kit-refusing-driver.so")
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")


def main():
    with tempfile.TemporaryDirectory() as work:
        manifest = os.path.join(work, "refusing.json")
        with open(manifest, "w") as f:
            json.dump({"file_format_version": "1.0.0", "ICD": {"library_path": DRIVER, "api_version": "1.3.0"}}, f)
        # The GPU from the start: on a computer with no graphics card, as a test machine is, the
        # renderer otherwise stays on its CPU painter and never asks the loader anything.
        env = dict(os.environ, VK_ADD_DRIVER_FILES=manifest, KIT_NEW_INSTANCE="test", RUNE_CPU_FIRST="off")
        env.pop("VK_LOADER_DISABLE_DYNAMIC_LIBRARY_UNLOADING", None)
        out = os.path.join(work, "app.log")
        with open(out, "w") as f:
            app = subprocess.Popen(["node", CLI, "start", "--bundle", "dist/spawns.mjs"], cwd=os.path.join(HERE, "app"),
                                   env=env, stdout=f, stderr=subprocess.STDOUT)
            try:
                app.wait(8)
            except subprocess.TimeoutExpired:
                pass
            ended = app.poll()
            if ended is None:
                app.terminate()
                try:
                    app.wait(10)
                except subprocess.TimeoutExpired:
                    app.kill()
        with open(out, errors="replace") as f:
            text = f.read()
    asked = re.findall(r"refusing-driver: asked, switch (\S+)", text)
    closed = text.count("refusing-driver: closed")
    spawned = re.search(r'\{"event":"spawned".*\}', text)
    spawned = json.loads(spawned.group(0)) if spawned else None
    check("graphics-drivers.asked", len(asked) > 0, f"asked {len(asked)} times")
    check("graphics-drivers.alive", ended is None and spawned is not None,
          f"ended with {ended}, started {spawned and spawned['started']} programs; last lines: {text[-300:]!r}")
    check("graphics-drivers.kept", closed == 0, f"closed {closed} times")
    check("graphics-drivers.switch", spawned is not None and spawned["child"] == "unset" and set(asked) == {"unset"},
          f"a child saw {spawned and spawned['child']}, the driver saw {sorted(set(asked))}")
    sys.exit(len(failures))


main()
