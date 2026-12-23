#!/usr/bin/env python3
"""The scale of the display a component is shown on, as the component reads it, on macOS (T762;
the Linux check is display_scale.py). The fixture (app/displayScale.tsx) shows `useDisplayScale`:

- `os.mac.display-scale.at-start`: the number shown is the display's (its mode's pixels a point).
  UNJUDGED on a display at 1, which is what an app has before it is told.
- `os.mac.display-scale.changes`: the display switched to a mode of another scale under the open
  window (macscale.swift), the number shown becomes that one, in one more render. UNJUDGED on a
  display that offers one scale only.

It switches the display's mode, put back as it ends: only on the workflow's machine
(GITHUB_ACTIONS), never on a person's.

    KIT_ADDON=… python3 packages/components/test/display_scale_mac.py   # after building the bundle

Exit status: 1 with a failure, 2 when something could not be judged, else 0."""
import json, os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "conformance"))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from verdicts import check, failures, not_judged, unjudged  # noqa: E402

CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
NODE = os.environ.get("KIT_NODE", "node")
BUNDLE = os.path.join(HERE, "app", "dist", "displayScale.mjs")
NAME = "os.mac.display-scale"


def main():
    if sys.platform != "darwin" or not os.environ.get("GITHUB_ACTIONS"):
        print(f"UNJUDGED {NAME}: SKIPPED, the workflow's macOS machine only (it switches the display's mode)", flush=True)
        return 0
    with tempfile.TemporaryDirectory(prefix="kit-ds-", dir="/tmp") as work:
        tool = os.path.join(work, "macscale")
        built = subprocess.run(["swiftc", "-O", "-o", tool, os.path.join(HERE, "macscale.swift")], capture_output=True, text=True)
        if built.returncode != 0:
            check(f"{NAME}.helper", False, {"swiftc": built.returncode, "error": built.stderr[-1500:]})
            return 1
        display = subprocess.Popen([tool], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        words = display.stdout.readline().split()
        out, err = os.path.join(work, "out.jsonl"), os.path.join(work, "app.err")
        app = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300"], cwd=KIT,
                               env=dict(os.environ, DISPLAY_SCALE_OUT=out), stdout=subprocess.DEVNULL, stderr=open(err, "w"))

        def renders():
            try:
                return [l["reader"] for l in map(json.loads, open(out)) if "reader" in l]
            except (OSError, ValueError):
                return []

        def reaches(want, timeout=20):
            end = time.time() + timeout
            while time.time() < end and app.poll() is None and renders()[-1:] != [want]:
                time.sleep(0.05)
            # Long enough for a render too many to be seen.
            time.sleep(0.5)
            return renders()

        def log():
            return open(err, errors="replace").read()[-800:]

        try:
            if len(words) != 2 or words[0] == "no":
                not_judged(NAME, "the machine has no display to read", {"said": words})
                return 2
            now, other = float(words[0]), None if words[1] == "none" else float(words[1])
            seen = reaches(now)
            facts = {"display": now, "renders": seen}
            if not seen or seen not in ([now], [1, now]):
                check(f"{NAME}.at-start", False, {**facts, "log": log()})
            elif now == 1:
                not_judged(f"{NAME}.at-start", "the display is at 1, which is what an app has before it is told", facts)
            else:
                check(f"{NAME}.at-start", True, facts)
            if other is None:
                not_judged(f"{NAME}.changes", "the display offers one scale only", facts)
                return 1 if failures else 2
            display.stdin.write("switch\n")
            display.stdin.flush()
            said = display.stdout.readline().strip()
            if said != "switched":
                not_judged(f"{NAME}.changes", "the system refused the display's other mode", {"said": said, "other": other})
                return 1 if failures else 2
            after = reaches(other)
            check(f"{NAME}.changes", after == seen + [other], {"display": other, "renders": after, "log": None if after[-1:] == [other] else log()})
        finally:
            app.terminate()
            try:
                app.wait(5)
            except subprocess.TimeoutExpired:
                app.kill()
            display.stdin.close()
            display.wait(10)
    return 1 if failures else 2 if unjudged else 0


if __name__ == "__main__":
    sys.exit(main())
