#!/usr/bin/env python3
"""The start of the conformance suite (specs/13-app-framework.md, section 9): the demo driven
headless, checked through our inspect interface only, with compositor input and screenshots.

    tests/conformance/run.sh            # starts the headless session, builds the bundle, runs this
    tests/conformance/run.py [--only a,b] [--job NAME] [--out FILE]   # inside a session already started

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures. A
timing check that the machine is too loaded to judge prints UNJUDGED instead (counted apart in
the last line, never as a pass; canvas.switch). A measurement kept for comparison and judged by
nobody prints REPORT (the first visits with an assistive client reading, `assistive`).

The session runs with no assistive client reading (tests/lib/session.sh: the AT-SPI bus there,
IsEnabled false), as a desktop without a screen reader does, and timings are judged on that.
The `assistive` group turns it on for its own windows: the accessibility checks, the canvas's
health saying so, and the switch timings again as REPORT lines with an `.assistive` suffix.
Screenshots go to tests/results/. The checks are the proof's functional checks (its
dev/checks.py and dev/shots.py), with pass conditions written down.
"""
import argparse, json, os, sys, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import RESULTS, loadavg  # noqa: E402
from verdicts import results, failures, unjudged, check  # noqa: E402
from demo_checks import t_inspect, t_accessibility, t_functional, t_screens, t_single  # noqa: E402
from canvas_checks import t_canvas, t_clean_install, t_canvas_control, t_scroll_record, t_redraw, t_fixture_switch, t_sidebar  # noqa: E402
from switch_checks import t_switch, t_assistive  # noqa: E402
from motion_checks import t_motion, t_enter_delay, t_first_frame  # noqa: E402
from list_checks import t_lists, t_busy, t_no_async_load, t_one_pass, t_list_place  # noqa: E402
from scroll_checks import t_scroll_replay, t_scroll_bar, t_mac_list, t_pan_both  # noqa: E402


TESTS = {"mac-list": t_mac_list, "pan-both": t_pan_both, "first-frame": t_first_frame, "fixture-switch": t_fixture_switch, "list-place": t_list_place, "scroll-bar": t_scroll_bar, "sidebar": t_sidebar, "scroll-replay": t_scroll_replay, "no-async-load": t_no_async_load, "one-pass": t_one_pass, "busy": t_busy, "motion": t_motion, "enter-delay": t_enter_delay, "lists": t_lists, "canvas": t_canvas, "switch": t_switch, "scroll-record": t_scroll_record, "redraw": t_redraw, "canvas-control": t_canvas_control, "assistive": t_assistive, "clean-install": t_clean_install, "inspect": t_inspect, "accessibility": t_accessibility, "functional": t_functional, "screens": t_screens, "single": t_single}

# The groups of CI's second conformance job (tests/ci/suite.sh, conformance-frames; T2140), by
# their measured time about half of the whole: the first frames' 200 s of it. The first job runs
# every other group, so that a new group is in it without being named.
FRAMES = {"first-frame", "lists", "busy", "one-pass", "no-async-load", "canvas-control", "clean-install", "single"}

if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", default="inspect,assistive,functional,screens,canvas,switch,fixture-switch,first-frame,list-place,scroll-record,redraw,sidebar,scroll-replay,mac-list,pan-both,scroll-bar,motion,enter-delay,lists,busy,one-pass,no-async-load,canvas-control,clean-install,single")
    ap.add_argument("--job", choices=["conformance", "conformance-frames"], help="CI's job: its groups of --only")
    ap.add_argument("--out", default=os.path.join(RESULTS, "conformance.json"))
    args = ap.parse_args()
    results["load"] = loadavg()
    # The runner's speed at a fixed workload, before anything else runs (speed.py): the timing
    # checks print it beside their figures and are not judged when it is too slow.
    from speed import runner_speed
    from verdicts import report
    report("runner.speed", runner_speed())
    for name in args.only.split(","):
        if args.job and (name in FRAMES) != (args.job == "conformance-frames"):
            continue
        began = time.monotonic()
        try:
            TESTS[name]()
        except Exception as e:  # a crashed group fails, the others still run
            check(name, False, repr(e)[:600])
        print(f"run.py: group {name} took {time.monotonic() - began:.0f} s", flush=True)
    json.dump(results, open(args.out, "w"), indent=1, ensure_ascii=False)
    print(f"{len(failures)} failed" + (f": {', '.join(failures)}" if failures else "")
          + (f"; {len(unjudged)} not judged: {', '.join(unjudged)}" if unjudged else ""))
    sys.exit(len(failures))
