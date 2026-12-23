"""The conformance suite's verdicts (run.py): every check's result, and the lines that print it."""
import json


results = {}
failures = []
unjudged = []


def check(name, ok, seen):
    results[name] = {"pass": bool(ok), "seen": seen}
    # A PASS line is cut at 400 characters; a FAIL line is printed whole (T553).
    said = json.dumps(seen, ensure_ascii=False, default=str)
    print(f"{'PASS' if ok else 'FAIL'} {name}: {said[:400] if ok else said}", flush=True)
    if not ok:
        failures.append(name)


def not_judged(name, why, seen):
    """A check whose numbers were measured but cannot be judged here (a timing check on a machine
    too loaded to time anything): its own kind of line, `UNJUDGED`, neither a pass nor a failure,
    counted apart in the summary so that a loaded run is seen and not read as a pass."""
    results[name] = {"pass": None, "not_judged": why, "seen": seen}
    print(f"UNJUDGED {name}: not judged ({why}) {json.dumps(seen, ensure_ascii=False, default=str)}", flush=True)
    unjudged.append(name)


def report(name, seen):
    """A measurement printed for comparison, judged by nobody: neither a pass nor a failure."""
    results[name] = {"pass": None, "report": True, "seen": seen}
    print(f"REPORT {name}: {json.dumps(seen, ensure_ascii=False, default=str)[:400]}", flush=True)


def known_or_check(name, ok, seen, known):
    """A check with a difference that is known and being worked on (`known`: the task and what
    differs): failing, it prints `KNOWN` (counted apart, like the components' settled checks,
    packages/components/test/settled.py), neither a pass nor a failure; passing, it prints
    `FIXED` as well, so the mark is removed."""
    if not known:
        return check(name, ok, seen)
    if not ok:
        results[name] = {"pass": None, "known": known, "seen": seen}
        print(f"KNOWN {name}: {known} {json.dumps(seen, ensure_ascii=False, default=str)[:400]}", flush=True)
        return
    print(f"FIXED {name}: passes; remove its known mark", flush=True)
    check(name, ok, seen)
