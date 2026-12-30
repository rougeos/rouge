#!/usr/bin/env python3
"""The unit tests of every package of the workspace but those named (tests/ci/suite.sh, `unit-first`):
one after the other, each ended after LIMIT_S. Says how long each took; exits 1 when one failed.

    python3 tests/ci/packages.py [FOLDER...]    # the folders left out, from the repository's root"""
import glob, json, os, signal, subprocess, sys, time

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
LIMIT_S = 120


def tested(left_out):
    """The folders of the packages that have tests, without `left_out`. One of those that is no such folder
    ends the script: its tests would run in no job once it was renamed."""
    said = lambda folder: json.load(open(os.path.join(ROOT, folder, "package.json")))
    all_ = [os.path.relpath(f, ROOT) for w in said("")["workspaces"] for f in sorted(glob.glob(os.path.join(ROOT, w)))]
    have = [f for f in all_ if os.path.exists(os.path.join(ROOT, f, "package.json")) and "test" in said(f).get("scripts", {})]
    if wrong := [f for f in left_out if f not in have]:
        sys.exit(f"packages.py: no package with tests in {', '.join(wrong)}")
    return [f for f in have if f not in left_out]


def main():
    bad, folders = [], tested(sys.argv[1:])
    for f in folders:
        start = time.monotonic()
        p = subprocess.Popen([os.path.join(ROOT, "tools", "yarn"), "run", "test"], cwd=os.path.join(ROOT, f), start_new_session=True)
        try:
            code = p.wait(LIMIT_S)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, signal.SIGKILL)
            p.wait()
            code = f"stopped after {LIMIT_S} s"
        print(f"packages.py: {f}: {'passed' if code == 0 else f'FAILED ({code})'}, {time.monotonic() - start:.0f} s", flush=True)
        if code != 0:
            bad.append(f)
    for f in bad:
        print(f"FAIL unit-first.{f}: its tests failed or did not end, above", flush=True)
    print(f"packages.py: {len(folders) - len(bad)} of {len(folders)} packages passed", flush=True)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
