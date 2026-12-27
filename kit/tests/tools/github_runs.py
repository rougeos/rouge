#!/usr/bin/env python3
"""GitHub's workflow runs, asked for once and read by everyone who waits (T918).

Every agent uses one account's 5,000 calls an hour. On 2026-12-23 some thirty waiting loops, each
asking for itself, spent them, and every call failed for everyone. So the last answer is kept in one
file, build/github-runs.json of the main checkout, whatever worktree the caller is in: the hundred
newest runs, asked for again by whoever finds them 60 s old, under a lock that ends with its process.

    import github_runs
    runs = github_runs.Runs()
    run, asked, why = runs.run(RUN_ID)      # its state now: (None, 0, why) when it is not known
    run, asked, why = runs.newest("kit.yml", BRANCH)
    run = runs.wait(RUN_ID, 90 * 60)        # until it has ended; None when the time has passed
    jobs = runs.jobs(run)                   # None when not known. One call, so only to print them

    github_runs.py list                     # for a shell: a line a run, newest first (ID WORKFLOW
                                            # BRANCH STATUS CONCLUSION CREATED COMMIT); exits 3 when
                                            # the answer is older than two minutes

A run is what GitHub's API calls one, cut to the fields of RUN; a job, to those of JOB. A call that
fails is "not known", never an end. One that GitHub refuses for the budget says until when, and nobody
asks before then.

The file: {"not_before": SECONDS, "why": TEXT, "remaining": CALLS, "answers": {KEY: {"tried": SECONDS,
"asked": SECONDS, "answer": ..., "error": TEXT or null}}}. `asked` is when the answer kept was asked
for, `tried` when the last call was made. The keys: "runs", the hundred newest; "run ID", one that is
not among them; "newest WORKFLOW BRANCH"; "jobs ID". Read it as you like, but write it only from here.
"""
import contextlib, fcntl, json, os, re, subprocess, sys, time

REPO = os.environ.get("GITHUB_REPOSITORY", "rougeos/rouge")
ACTIONS = f"repos/{REPO}/actions"
EVERY = 60        # seconds the hundred newest runs are read before they are asked for again
EVERY_ONE = 120   # ... and one run, or a going run's jobs
OLD = 180         # a going run is not known any more when its last answer is older than this
PASS = 20         # seconds between two looks of a wait at the file, which cost nothing
KEEP = 24 * 3600  # an answer nobody asked for again goes from the file
RUN = ("id", "name", "path", "display_title", "head_branch", "head_sha", "event", "status", "conclusion",
       "created_at", "run_started_at", "updated_at", "run_attempt", "html_url")
JOB = ("id", "name", "status", "conclusion", "started_at", "completed_at")
NEVER = {"tried": 0, "asked": 0, "answer": None, "error": None}


class Failed(Exception):
    """A call that brought no answer; GONE when GitHub says there is no such thing."""
    gone = False


class NoRun(Exception):
    """GitHub said, when asked at ASKED, that there is no such run."""
    def __init__(self, asked):
        super().__init__("no such run")
        self.asked = asked


def cut(thing, fields):
    return {f: thing.get(f) for f in fields}


def clock(seconds):
    return time.strftime("%H:%M:%SZ", time.gmtime(seconds))


def main_checkout():
    p = subprocess.run(["git", "-C", os.path.dirname(os.path.abspath(__file__)), "rev-parse", "--path-format=absolute",
                        "--git-common-dir"], capture_output=True, text=True, check=True)
    return os.path.dirname(p.stdout.strip())


class Runs:
    def __init__(self, file=None, time=time, say=lambda line: print(line, file=sys.stderr, flush=True)):
        self.file = file or os.path.join(main_checkout(), "build", "github-runs.json")
        self.time, self.say = time, say

    # The file.

    def read(self):
        try:
            with open(self.file, encoding="utf-8") as f:
                return json.load(f)
        except (OSError, ValueError):
            return {"not_before": 0, "why": "", "remaining": None, "answers": {}}

    @contextlib.contextmanager
    def lock(self):
        # The system's lock on an open file: it goes when its process does, killed or not, and a
        # program that process started does not hold it on.
        os.makedirs(os.path.dirname(self.file), exist_ok=True)
        with open(self.file + ".lock", "w") as f:
            fcntl.flock(f, fcntl.LOCK_EX)
            yield

    def held(self):
        """Until when nobody asks, and why; (0, "") when one may."""
        state = self.read()
        return (state["not_before"], state["why"]) if state["not_before"] > self.time.time() else (0, "")

    def shared(self, key, fetch, every, of=None):
        """The entry under KEY, FETCH having been called first when it is EVERY seconds old, or was
        not of the state OF that is wanted now."""
        def due(state):
            entry, now = state["answers"].get(key, NEVER), self.time.time()
            wait = every if entry.get("of") == of else 0
            if entry["error"]:
                wait = max(wait, EVERY)  # after a failure nobody hurries, whatever they want
            # A `tried` in the future is a clock set back: ask.
            return now >= state["not_before"] and not 0 <= now - entry["tried"] < wait
        state = self.read()
        if due(state):
            with self.lock():
                state = self.read()  # someone may have asked while this one waited for the lock
                if due(state):
                    entry = {**state["answers"].get(key, NEVER), "tried": self.time.time(), "error": None}
                    try:
                        entry.update(answer=fetch(state), asked=entry["tried"], of=of)
                    except Failed as e:
                        entry["error"] = str(e)
                        if e.gone:
                            entry.update(answer=None, asked=entry["tried"])
                    state["answers"][key] = entry
                    state["answers"] = {k: e for k, e in state["answers"].items() if entry["tried"] - e["tried"] < KEEP}
                    with open(self.file + ".new", "w", encoding="utf-8") as f:
                        json.dump(state, f)
                    os.rename(self.file + ".new", self.file)
        return state["answers"].get(key, NEVER)

    # The calls. Each is made with the lock held.

    def call(self, state, path):
        """One call. What GitHub says of the budget goes into STATE."""
        try:
            p = subprocess.run(["gh", "api", "-i", path], capture_output=True, text=True, timeout=60)
        except subprocess.TimeoutExpired:
            raise Failed("GitHub gave no answer in 60 s")
        head, _, body = p.stdout.replace("\r\n", "\n").partition("\n\n")
        headers = {k.lower(): v.strip() for k, _, v in (l.partition(":") for l in head.split("\n")[1:])}
        code = (re.match(r"HTTP/\S+ (\d+)", head) or [None, ""])[1]
        now, number = self.time.time(), lambda name: int(headers.get(name) or 0) if (headers.get(name) or "0").isdigit() else 0
        if headers.get("x-ratelimit-remaining", "").isdigit():
            state["remaining"] = number("x-ratelimit-remaining")
        until = 0
        if headers.get("x-ratelimit-remaining") == "0" and number("x-ratelimit-reset") > now:
            until = number("x-ratelimit-reset")
        elif code in ("403", "429") and (number("retry-after") or "rate limit" in body.lower()):
            until = now + (number("retry-after") or 60)
        if until:
            # Never more than the hour the budget is counted by, should a header say so.
            state.update(not_before=min(until + 1, now + 3660), why="GitHub's budget of calls is spent")
        if p.returncode or code != "200":
            e = Failed(f"HTTP {code}" if code else (p.stderr.strip().splitlines() or ["gh gave no answer"])[-1][:200])
            e.gone = code == "404"
            raise e
        try:
            return json.loads(body)
        except ValueError:
            raise Failed("the answer was not JSON")

    # What callers ask.

    def recent(self):
        """The hundred newest runs of every workflow, newest first, as the entry of the file."""
        return self.shared("runs", lambda s: [cut(r, RUN) for r in self.call(s, f"{ACTIONS}/runs?per_page=100")["workflow_runs"]], EVERY)

    def run(self, run_id, since=None):
        """(the run, when that was asked for, ""), or (None, 0, why it is not known). Raises NoRun.
        SINCE is when the caller began to wait for it, if it does: a run just started is not in the
        answers yet, and is not asked for by itself before they had the time to hold it."""
        run_id, entry = int(run_id), self.recent()
        for r in entry["answer"] or ():
            if r["id"] == run_id:
                return self.known(r, entry)
        newest = max((r["id"] for r in entry["answer"] or ()), default=0)
        if run_id > newest and entry["asked"] < (since or self.time.time()) + 30:
            return None, 0, self.why(entry) or "it is newer than the last answer, which is asked for again within a minute"
        entry = self.shared(f"run {run_id}", lambda s: cut(self.call(s, f"{ACTIONS}/runs/{run_id}"), RUN), EVERY_ONE)
        if entry["error"] == "HTTP 404":
            raise NoRun(entry["asked"])
        return self.known(entry["answer"], entry)

    def known(self, run, entry):
        if not run:
            return None, 0, self.why(entry) or "it was not asked for yet"
        if run["status"] != "completed" and self.time.time() - entry["asked"] > OLD:
            return None, 0, f"{self.why(entry)}; it was {run['status']} at {clock(entry['asked'])}"
        return run, entry["asked"], ""

    def newest(self, workflow, branch):
        """As `run`, for the newest run of WORKFLOW (a file's name) on BRANCH. It may be up to a
        minute behind a push: a wait gives AFTER."""
        entry = self.recent()
        for r in entry["answer"] or ():
            if r["head_branch"] == branch and r["path"].split("@")[0].endswith("/" + workflow):
                return self.known(r, entry)
        if not entry["answer"]:
            return self.known(None, entry)
        def fetch(state):
            q = "".join(c if c.isalnum() or c in "-._~/" else f"%{ord(c):02X}" for c in branch)
            return [cut(r, RUN) for r in self.call(state, f"{ACTIONS}/workflows/{workflow}/runs?branch={q}&per_page=1")["workflow_runs"]]
        entry = self.shared(f"newest {workflow} {branch}", fetch, EVERY_ONE)
        if entry["answer"] == []:
            raise NoRun(entry["asked"])
        return self.known((entry["answer"] or [None])[0], entry)

    def jobs(self, run):
        """The run's jobs, or None when they are not known. Those of an ended run are asked for once;
        a going run's again after two minutes, or when its state has changed."""
        def fetch(state):
            jobs, page = [], 1
            while True:
                d = self.call(state, f"{ACTIONS}/runs/{run['id']}/jobs?per_page=100&page={page}")
                jobs += [cut(j, JOB) for j in d["jobs"]]
                if len(jobs) >= d["total_count"] or not d["jobs"]:
                    return jobs
                page += 1
        ended, of = run["status"] == "completed", [run["status"], run["run_attempt"]]
        entry = self.shared(f"jobs {run['id']}", fetch, KEEP if ended else EVERY_ONE, of)
        return entry["answer"] if entry.get("of") == of or not ended else None

    def wait(self, which, limit, ended=lambda run: False, after=0):
        """Waits until a run has completed, or ENDED(run) says that it is enough; returns the run, or
        None after LIMIT seconds. WHICH is its id, or a function that looks for it as `newest` does.
        What was asked for before AFTER does not end the wait: give the time of a push or a new
        attempt, which an older answer does not know. Raises NoRun."""
        start, told = self.time.time(), False
        look = which if callable(which) else lambda: self.run(which, since=start)
        while True:
            try:
                run, asked, _ = look()
                if run and asked >= after and (run["status"] == "completed" or ended(run)):
                    return run
            except NoRun as e:
                if e.asked >= after:
                    raise
            until, why = self.held()
            if until and not told:
                self.say(f"{why}: nobody asks before {clock(until)}. This wait goes on")
                told = True
            if self.time.time() - start >= limit:
                return None
            self.time.sleep(PASS)

    def why(self, entry):
        until, why = self.held()
        return f"{why}: nobody asks before {clock(until)}" if until else entry["error"] or ""


def main():
    if sys.argv[1:] != ["list"]:
        print(__doc__, file=sys.stderr)
        return 2
    runs = Runs()
    entry = runs.recent()
    for r in entry["answer"] or ():
        print(r["id"], os.path.basename(r["path"].split("@")[0]), r["head_branch"], r["status"], r["conclusion"] or "-", r["created_at"], r["head_sha"])
    if time.time() - entry["asked"] < 2 * EVERY:
        return 0
    print(f"not known since {clock(entry['asked'])}: {runs.why(entry)}", file=sys.stderr)
    return 3


if __name__ == "__main__":
    sys.exit(main())
