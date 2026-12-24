#!/usr/bin/env python3
"""How long a person waits for the account service, judged (task T1117).

The service writes the time of every request to its own log. The accounts
tests (accounts.py) read that log on every machine they start, before it is
lost, and each part fails when its slowest request of a kind passes the
limit of its kind below. What a test did to a request itself (held it,
killed the service under it, cut the power) is left out by name and counted.

    request_times.py table FILE...    the times of the runs' request-times.json, one table

Tests without a machine: test_request_times.py.
"""
import json
import sys

# (kind, condition): the limit in seconds, and why, with what was measured.
# A condition is what a test makes happen around a request (accounts-guest.py,
# `condition`); without a row of its own, it has the limit of the plain kind.
# None is above 10 s without its reason.
# Provisional, until every request of a run has been measured.
LIMITS = {(k, ""): (10, "") for k in ("create", "signin", "signout", "passwd", "update", "wipe", "admin", "status", "list", "space", "signout-all", "ping")}
LIMITS["signout", "programs that do not end when asked"] = (10, "")


class Box:
    """The requests of one machine, over its boots."""

    def __init__(self, name):
        self.name = name
        self.requests, self.faults = [], []
        self.boot = 0
        self.start()

    def start(self):
        """A new boot: the log and the notes start again."""
        self.next, self.begun, self.notes, self.boot = 0, {}, [], self.boot + 1

    def add(self, res):
        """What the guest read (accounts-guest.py, `cmd_requests`)."""
        self.next = res["next"]
        self.notes = res["notes"]
        self.begun.update({b[0]: b for b in res["begun"]})
        for t, op, user, ok, seconds, error in res["ends"]:
            self.begun.pop(t, None)
            self.requests.append({"part": self.name, "boot": self.boot, "t": t, "op": op, "user": user, "ok": ok,
                                  "seconds": seconds, "error": error})
        for r in self.requests:
            if r["boot"] == self.boot:
                r.update(noted(self.notes, r["t"], r["op"], r["user"], ended=True))

    def end(self, cut=None):
        """The boot is over. `cut`: (op, user) of the request the power was
        cut under, whose line went with the machine."""
        for t, op, user in self.begun.values():
            out = noted(self.notes, t, op, user).get("out")
            if out is None:
                self.faults.append(f"boot {self.boot}: {op} of {user} began and never ended")
            self.left(op, user, out or "never ended")
        if cut:
            self.left(*cut, "the power cut under it")
        self.begun = {}

    def left(self, op, user, why):
        self.requests.append({"part": self.name, "boot": self.boot, "t": 0, "op": op, "user": user, "ok": False,
                              "seconds": None, "error": "", "out": why})


def noted(notes, t, op, user, ended=False):
    """What the test's notes say of the request that began at `t`. One that
    ended before the service was killed is judged like any other."""
    out = {}
    for n in notes:
        if not n["t0"] <= t <= n["t1"]:
            continue
        if "condition" in n:
            out["condition"] = n["condition"]
        elif (n["op"], n["user"]) == (op, user) and not (ended and n["what"] == "killed"):
            out["out"] = n["what"]
    return out


def row(r, limits):
    """The row of LIMITS that a request is judged by."""
    k = (r["op"], r.get("condition", ""))
    return k if k in limits else (r["op"], "")


def limit(op, condition=""):
    """The most seconds a request may take."""
    return LIMITS[row({"op": op, "condition": condition}, LIMITS)][0]


def judge(requests, faults=(), limits=None):
    """(what is wrong, the table's lines). Nothing collected is wrong too."""
    limits = LIMITS if limits is None else limits
    bad, rows = list(faults), {}
    for r in requests:
        rows.setdefault(row(r, limits), []).append(r)
    if not any(r.get("out") is None for r in requests):
        bad.append("no request's time was collected")
    lines = [f"{'request':<52} {'times':>5} {'middle':>8} {'slowest':>8} {'limit':>6}  left out"]
    for k, rs in sorted(rows.items()):
        name = k[0] + (f", {k[1]}" if k[1] else "")
        most = limits.get(k, (None,))[0]
        timed = sorted((r for r in rs if r.get("out") is None), key=lambda r: r["seconds"])
        out = {}
        for r in rs:
            if r.get("out") is not None:
                out[r["out"]] = out.get(r["out"], 0) + 1
        s = [r["seconds"] for r in timed]
        lines.append(f"{name:<52} {len(s):>5} " + (f"{s[len(s) // 2]:>8.2f} {s[-1]:>8.2f}" if s else f"{'-':>8} {'-':>8}")
                     + f" {most if most is not None else 'none':>6}  " + ", ".join(f"{n} {w}" for w, n in sorted(out.items())))
        if most is None:
            bad.append(f"{name}: a kind of request with no limit")
            continue
        for r in timed:
            if r["seconds"] > most:
                bad.append(f"{name} of {r['user']}: {r['seconds']:.1f} s, over its limit of {most} s ({r['part']}, boot {r['boot']}"
                           + (f", refused: {r['error']}" if not r["ok"] else "") + ")")
    return bad, lines


def main():
    if len(sys.argv) < 3 or sys.argv[1] != "table":
        sys.exit(__doc__)
    requests = []
    for p in sys.argv[2:]:
        with open(p) as f:
            requests += json.load(f)
    print("\n".join(judge(requests)[1]))


if __name__ == "__main__":
    main()
