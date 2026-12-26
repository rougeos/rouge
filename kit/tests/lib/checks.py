"""A check's verdicts: each prints PASS, FAIL or UNJUDGED with what it saw, and `failures` holds the
names that failed, one list for all that runs in the process. A check ends with
`sys.exit(len(failures))` or its like. (The conformance suite has its own, with a table of results:
tests/conformance/verdicts.py.)"""
import json

failures = []


def check(name, ok, seen):
    """A PASS line is cut at 300 characters; a FAIL line is printed whole, so that what failed can
    be read from a job's log (T553: a failing line cut there hid the frame intervals it was about)."""
    said = json.dumps(seen, ensure_ascii=False, default=str)
    print(f"{'PASS' if ok else 'FAIL'} {name}: {said[:300] if ok else said}", flush=True)
    if not ok:
        failures.append(name)


def not_judged(name, why, seen):
    """A check that could not be judged here (too few frames on a loaded machine): its own line,
    UNJUDGED, neither a pass nor a failure, printed whole like a failure."""
    print(f"UNJUDGED {name}: not judged ({why}) {json.dumps(seen, ensure_ascii=False, default=str)}", flush=True)
