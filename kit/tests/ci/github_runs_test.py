#!/usr/bin/env python3
"""The answer about GitHub's runs that every waiting loop shares (tests/tools/github_runs.py, T918).
GitHub is a stand-in `gh` on the PATH that notes each call. The waits run in threads on a stand-in
clock, which moves only when all of them sleep; the file, its lock and the calls are real.

    python3 kit/tests/ci/unittest-lines.py ci.github-runs kit/tests/ci/github_runs_test.py
"""
import contextlib, importlib.machinery, importlib.util, io, itertools, json, os, signal, stat, subprocess, sys, tempfile, threading, time, unittest

sys.dont_write_bytecode = True
TOOLS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../tools")
sys.path.insert(0, TOOLS)
import github_runs

T0 = 1_800_000_000
GH = """#!/bin/bash
# gh api -i PATH: notes the call with the clock's time, then answers with the file named after PATH
[ "$1 $2" = "api -i" ] || { echo "unexpected: gh $*" >&2; exit 2; }
echo "$(cat "$STAND/now") $3" >>"$STAND/calls"
[ -f "$STAND/slow" ] && sleep "$(cat "$STAND/slow")"
if [ -f "$STAND/refused" ]; then
  printf 'HTTP/2.0 403 Forbidden\\r\\nX-Ratelimit-Remaining: 0\\r\\nX-Ratelimit-Reset: %s\\r\\n\\r\\n{"message":"API rate limit exceeded"}' "$(cat "$STAND/refused")"
  echo 'gh: API rate limit exceeded (HTTP 403)' >&2; exit 1
fi
name=${3#repos/*/actions/}; name=${name//[\\/?&=]/_}
if [ ! -f "$STAND/$name" ]; then printf 'HTTP/2.0 404 Not Found\\r\\n\\r\\n{}'; echo 'gh: Not Found (HTTP 404)' >&2; exit 1; fi
printf 'HTTP/2.0 200 OK\\r\\nX-Ratelimit-Remaining: 4000\\r\\nX-Ratelimit-Reset: 1\\r\\n\\r\\n'; cat "$STAND/$name"
"""


def the_ci_tool():
    """`ci`, a script with no ending, as a module."""
    loader = importlib.machinery.SourceFileLoader("ci", os.path.join(TOOLS, "ci"))
    module = importlib.util.module_from_spec(importlib.util.spec_from_loader("ci", loader))
    loader.exec_module(module)
    return module


class Clock:
    """Time for N threads: it moves to the next one's waking when every one of them sleeps."""
    def __init__(self, n, stand):
        self.now, self.awake, self.sleepers, self.events = T0, n, [], []
        self.turn, self.stand = threading.Condition(), stand
        self.note()

    def note(self):
        with open(os.path.join(self.stand, "now"), "w") as f:
            f.write(str(self.now - T0))

    def time(self):
        return self.now

    def move(self):
        while self.awake == 0 and self.sleepers:
            self.now = min(self.sleepers + [t for t, _ in self.events])
            self.note()
            for t, do in [e for e in self.events if e[0] <= self.now]:
                do()
            self.events = [e for e in self.events if e[0] > self.now]
            self.awake = sum(t <= self.now for t in self.sleepers)
            self.sleepers = [t for t in self.sleepers if t > self.now]
            self.turn.notify_all()

    def sleep(self, seconds):
        if seconds <= 0:
            return  # it goes on at once: counted as asleep, the clock would move under its call
        with self.turn:
            until = self.now + seconds
            self.sleepers.append(until)
            self.awake -= 1
            self.move()
            while self.now < until:
                self.turn.wait()

    def leave(self):
        with self.turn:
            self.awake -= 1
            self.move()


def run(i, status="in_progress", conclusion=None, workflow="kit.yml", branch="kit/a", attempt=1):
    return {"id": i, "name": "kit", "path": f".github/workflows/{workflow}", "display_title": "x", "head_branch": branch,
            "head_sha": "a" * 40, "status": status, "conclusion": conclusion, "run_attempt": attempt, "actor": {"login": "x"}}


class Shared(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.stand, self.file, self.said = d.name, os.path.join(d.name, "build", "github-runs.json"), []
        gh = os.path.join(d.name, "gh")
        with open(gh, "w") as f:
            f.write(GH)
        os.chmod(gh, os.stat(gh).st_mode | stat.S_IXUSR)
        for name, value in {"STAND": d.name, "PATH": d.name + os.pathsep + os.environ["PATH"]}.items():
            self.addCleanup(os.environ.__setitem__ if name in os.environ else lambda n, _: os.environ.pop(n), name, os.environ.get(name))
            os.environ[name] = value
        self.gives(*(run(i) for i in range(130, 100, -1)))

    def write(self, name, text):
        with open(os.path.join(self.stand, name), "w") as f:
            f.write(str(text))

    def gives(self, *runs):
        self.write("runs_per_page_100", json.dumps({"total_count": len(runs), "workflow_runs": runs}))

    def calls(self):
        """(the clock's second, the path) of each call so far."""
        try:
            with open(os.path.join(self.stand, "calls")) as f:
                return [(float(l.split()[0]), l.split()[1].split("/actions/")[1]) for l in f]
        except FileNotFoundError:
            return []

    def together(self, does, events=()):
        """Runs each of DOES(runs, clock) in a thread of its own, started within the first 20 s;
        returns (what it returned, when)."""
        clock, out = Clock(len(does), self.stand), [None] * len(does)
        clock.events = [(T0 + t, do) for t, do in events]
        def one(i):
            try:
                clock.sleep(i * 20 / len(does))
                runs = github_runs.Runs(self.file, clock, self.said.append)
                got = does[i](runs)
                out[i] = got, clock.now - T0
            except Exception as e:
                out[i] = e, clock.now - T0
            finally:
                clock.leave()
        threads = [threading.Thread(target=one, args=(i,), daemon=True) for i in range(len(does))]
        for t in threads:
            t.start()
        for t in threads:
            t.join(60)
        self.assertNotIn(None, out, "a wait hangs")
        return out

    def alone(self, clock=None):
        self.write("now", 0)
        return github_runs.Runs(self.file, clock or time, self.said.append)

    def test_thirty_waits_of_ten_minutes_make_ten_calls(self):
        out = self.together([lambda r, i=i: r.wait(i, 600) for i in range(101, 131)])
        self.assertEqual({got for got, _ in out}, {None})
        calls = [c for c in self.calls() if c[0] < 600]
        self.assertLessEqual(len(calls), 10, calls)
        self.assertGreaterEqual(len(calls), 8, calls)  # and they did go on asking

    def test_an_end_is_seen_by_all_within_a_minute_of_the_call_after_it(self):
        def end():
            self.gives(*(run(i, "completed", "failure" if i == 105 else "success") for i in range(130, 100, -1)))
        out = self.together([lambda r, i=i: r.wait(i, 3600) for i in range(101, 131)], [(200, end)])
        call = min(t for t, _ in self.calls() if t >= 200)
        self.assertLessEqual(call, 260)
        for i, (got, at) in enumerate(out):
            self.assertEqual((got["id"], got["conclusion"]), (101 + i, "failure" if i == 4 else "success"))
            self.assertLessEqual(at - call, 60)

    def test_a_refused_call_stops_all_until_the_named_time(self):
        self.write("refused", T0 + 500)
        def again():
            os.remove(os.path.join(self.stand, "refused"))
            self.gives(*(run(i, "completed", "success") for i in range(130, 100, -1)))
        out = self.together([lambda r, i=i: r.wait(i, 3600) for i in range(101, 131)], [(500, again)])
        times = [t for t, _ in self.calls()]
        self.assertEqual(len([t for t in times if t < 500]), 1, times)
        self.assertTrue(all(got["status"] == "completed" and at < 580 for got, at in out), out)
        self.assertEqual(len(self.said), 30)  # once for each wait
        self.assertIn("nobody asks before " + github_runs.clock(T0 + 501), self.said[0])

    def test_what_was_going_before_the_refusal_is_not_known_after_it(self):
        def look(r):
            self.assertEqual(r.run(105)[0]["status"], "in_progress")
            self.write("refused", T0 + 3000)
            r.time.sleep(400)
            return r.run(105)
        (run_, _, why), _ = self.together([look])[0]
        self.assertIsNone(run_)
        self.assertIn("it was in_progress at", why)

    def test_two_at_once_make_one_call(self):
        self.write("slow", 0.5); self.write("now", 0)
        code = f"import sys; sys.path.insert(0, {TOOLS!r}); import github_runs; print(len(github_runs.Runs({self.file!r}).recent()['answer']))"
        both = [subprocess.Popen([sys.executable, "-B", "-c", code], stdout=subprocess.PIPE, text=True) for _ in range(2)]
        self.assertEqual([p.communicate(timeout=20)[0] for p in both], ["30\n"] * 2)
        self.assertEqual(len(self.calls()), 1)

    def test_a_writer_killed_with_the_lock_blocks_nobody(self):
        self.write("slow", 30); self.write("now", 0)
        code = f"import sys; sys.path.insert(0, {TOOLS!r}); import github_runs; github_runs.Runs({self.file!r}).recent()"
        writer = subprocess.Popen([sys.executable, "-B", "-c", code], start_new_session=True)
        self.addCleanup(os.killpg, writer.pid, signal.SIGKILL)  # its `gh`, which goes on without it
        end = time.time() + 20
        while not self.calls() and time.time() < end:
            time.sleep(0.02)
        writer.kill(); writer.wait()
        os.remove(os.path.join(self.stand, "slow"))
        t = time.time()
        self.assertEqual(len(self.alone().recent()["answer"]), 30)
        self.assertLess(time.time() - t, 5)
        self.assertEqual(len(self.calls()), 2)

    def test_a_run_not_among_the_hundred_is_asked_for_every_two_minutes_for_all(self):
        self.write("runs_7", json.dumps(run(7)))
        self.together([lambda r: r.wait(7, 600)] * 5)
        own = [t for t, path in self.calls() if path == "runs/7" and t < 600]
        self.assertTrue(4 <= len(own) <= 5, own)
        self.assertTrue(all(b - a >= 120 for a, b in zip(own, own[1:])), own)

    def test_a_run_just_started_is_waited_for_and_not_asked_for_by_itself(self):
        out = self.together([lambda r: r.wait(900, 3600)] * 3,
                            [(5, lambda: self.gives(run(900), run(130))), (300, lambda: self.gives(run(900, "completed", "success"), run(130)))])
        self.assertEqual({got["id"] for got, _ in out}, {900})
        self.assertEqual({path for _, path in self.calls()}, {"runs?per_page=100"})

    def test_a_run_that_does_not_exist_ends_the_wait(self):
        (got, at), = self.together([lambda r: r.wait(999, 3600)])
        self.assertIsInstance(got, github_runs.NoRun)
        self.assertLess(at, 200)

    def test_an_end_asked_for_before_a_push_is_not_taken(self):
        self.gives(run(130, "completed", "success"))
        def wait(r):
            r.recent(); r.time.sleep(10)  # an answer with the run before the push
            return r.wait(lambda: r.newest("kit.yml", "kit/a"), 3600, ended=lambda run: True, after=r.time.time())
        (got, _), = self.together([wait], [(15, lambda: self.gives(run(131), run(130, "completed", "success")))])
        self.assertEqual(got["id"], 131)

    def test_the_jobs_of_an_ended_run_are_asked_for_once(self):
        job = {"id": 1, "name": "build (arm64)", "status": "completed", "conclusion": "success", "started_at": "", "completed_at": "", "steps": [1]}
        self.write("runs_105_jobs_per_page_100_page_1", json.dumps({"total_count": 1, "jobs": [job]}))
        going, ended = run(105), run(105, "completed", "success")
        def look(r):
            for state, seconds in (going, 30), (going, 30), (ended, 0), (ended, 4000), (ended, 0):
                self.assertEqual(r.jobs(state)[0]["name"], "build (arm64)")
                r.time.sleep(seconds)
            return "seen"
        self.assertEqual(self.together([look])[0][0], "seen")
        self.assertEqual([t for t, _ in self.calls()], [0, 60])

    def test_ci_wait_ends_with_the_jobs_that_count_and_asks_for_jobs_every_two_minutes(self):
        ci = the_ci_tool()
        at = lambda s: time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(T0 + s))
        self.gives(dict(run(105, branch="main"), run_started_at=at(0), created_at=at(0), event="push", html_url=""))
        def jobs(done, late_one=None):
            names = ["build (arm64)", "macos (arm64)", "conformance (arm64)", "behaviour (arm64)", "unit (arm64)", "pictures (arm64)"]
            state = lambda ended: {"status": "completed" if ended else "in_progress", "conclusion": "success" if ended else None}
            # The other halves of the split jobs (T2140) count as much as the rest.
            late = [{"id": 4, "name": n, "started_at": at(0), "completed_at": at(9), **state(done and n != late_one)}
                    for n in ("unit-rust (arm64)", "conformance-frames (arm64)")]
            self.write("runs_105_jobs_per_page_100_page_1", json.dumps({"total_count": 10, "jobs": late + [
                {"id": 1, "name": n, "started_at": at(0), "completed_at": at(9), **state(done)} for n in names]
                + [{"id": 2, "name": "build (x86_64)", "started_at": at(0), "completed_at": None, **state(False)},
                   # Red, and it decides nothing (T1034).
                   {"id": 3, "name": "macos-27 (arm64)", "started_at": at(0), "completed_at": at(9), "status": "completed", "conclusion": "failure"}]}))
        jobs(False)
        said = io.StringIO()
        def wait(runs):
            ci.RUNS, ci.time = runs, runs.time
            self.addCleanup(setattr, sys, "argv", sys.argv)
            sys.argv = ["ci", "wait", "main"]
            with contextlib.redirect_stdout(said):
                return ci.main()
        (code, when), = self.together([wait], [(600, lambda: jobs(True, late_one="unit-rust (arm64)")),
                                              (800, lambda: jobs(True, late_one="conformance-frames (arm64)")), (1000, lambda: jobs(True))])
        self.assertEqual(code, 0, said.getvalue())
        self.assertIn("the jobs that count have ended: passed; x86_64 is still running", said.getvalue())
        self.assertIn("failure      macos-27 (arm64)", said.getvalue())
        self.assertTrue(1000 <= when <= 1000 + 140, when)
        asked = [t for t, path in self.calls() if "jobs" in path]
        self.assertGreater(asked[0], 3 * 60)
        self.assertTrue(all(b - a >= 120 for a, b in zip(asked, asked[1:])), asked)

    def test_ci_status_of_main_names_macos_27_by_the_kit_runs_id(self):
        """The comparison is a run of its own (T2365): not there, going, red, or with nothing to judge."""
        ci = the_ci_tool()
        main = dict(run(105, "completed", "success", branch="main"), created_at="", event="push", html_url="")
        after = lambda i, of, status, conclusion=None: dict(run(i, status, conclusion, workflow="kit-macos-27.yml", branch="main"),
                                                            display_title=f"macOS 27 of kit run {of}", html_url=f"run/{i}")
        def jobs(i, *jobs):
            self.write(f"runs_{i}_jobs_per_page_100_page_1", json.dumps({"total_count": len(jobs), "jobs": [
                {"id": i * 10, "name": n, "status": "completed", "conclusion": c, "started_at": "", "completed_at": ""} for n, c in jobs]}))
        jobs(105, ("macos (arm64)", "success"), ("macos-27 (arm64)", "skipped"))
        jobs(201, ("what the run built", "success"), ("macos-27 (arm64)", "failure"))
        jobs(202, ("what the run built", "success"), ("macos-27 (arm64)", "skipped"))
        files = itertools.count()
        def said(*others):
            self.gives(*others, main)
            ci.RUNS = github_runs.Runs(os.path.join(self.stand, f"file{next(files)}"), say=self.said.append)
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                ci.report(main)
            return out.getvalue()
        # Another kit run's comparison is not this one's.
        self.assertIn("macos-27: not run yet", said(after(200, 1050, "completed", "success")))
        self.assertIn("macos-27: running, decides nothing: run/201", said(after(201, 105, "in_progress")))
        self.assertIn("macos-27: failed, decides nothing: run/201", said(after(201, 105, "completed", "failure")))
        self.assertIn("macos-27: not checked: that run built no module", said(after(202, 105, "completed", "success")))

    def test_ci_wait_ends_at_the_first_red_job_and_says_what_still_runs(self):
        """The conformance job is red after 300 s, the pictures' after 800, and all have ended after 1000."""
        ci = the_ci_tool()
        at = lambda s: time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(T0 + s))
        self.gives(dict(run(105, branch="main"), run_started_at=at(0), created_at=at(0), event="push", html_url=""))
        def jobs(**red):
            done = lambda n: {"status": "completed", "conclusion": "failure" if n in red.get("red", ()) else "success"}
            going = {"status": "in_progress", "conclusion": None}
            state = lambda n: done(n) if n.startswith("build (arm64") or n in red.get("red", ()) or red.get("all") else going
            # The shards' own check is listed only once they have ended.
            names = ["build (arm64)", "macos (arm64)", "conformance (arm64)", "behaviour-1 (arm64)", "unit (arm64)", "pictures (arm64)"] + (["behaviour (arm64)"] if red.get("all") else [])
            listed = [{"id": i, "name": n, "started_at": at(0), "completed_at": at(9), **state(n)} for i, n in enumerate(names)]
            listed += [{"id": 9, "name": "build (x86_64)", "started_at": at(0), "completed_at": at(9), "status": "completed", "conclusion": "failure"}]
            self.write("runs_105_jobs_per_page_100_page_1", json.dumps({"total_count": len(listed), "jobs": listed}))
        jobs()  # x86_64 is red from the start, and ends no wait
        said = {}
        def wait(*args):
            def one(runs):
                ci.RUNS, ci.time, ci.fail_lines = runs, runs.time, lambda job_id: [f"FAIL of job {job_id}"]
                self.addCleanup(setattr, sys, "argv", sys.argv)
                sys.argv, text = ["ci", "wait", *args, "main"], io.StringIO()
                with contextlib.redirect_stdout(text):
                    code = ci.main()
                said[args] = text.getvalue()
                return code
            return one
        first, both = ("conformance (arm64)",), ("conformance (arm64)", "pictures (arm64)")
        events = [(300, lambda: jobs(red=first)), (800, lambda: jobs(red=both)), (1000, lambda: jobs(red=both, all=True))]
        (code, when), = self.together([wait()], events)
        self.assertEqual(code, 1)
        self.assertTrue(300 <= when <= 300 + 140, when)
        self.assertIn("FAIL of job 2", said[()])
        self.assertIn("Still running or to come: macos (arm64), behaviour-1 (arm64), unit (arm64), pictures (arm64), behaviour (arm64).", said[()])
        self.assertIn("ci wait --rest", said[()])

    def test_ci_wait_rest_goes_on_past_a_red_job(self):
        ci = the_ci_tool()
        at = lambda s: time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(T0 + s))
        self.gives(dict(run(105, branch="main"), run_started_at=at(0), created_at=at(0), event="push", html_url=""))
        names = ["build (arm64)", "macos (arm64)", "conformance (arm64)", "behaviour (arm64)", "unit (arm64)", "pictures (arm64)"]
        def jobs(ended):
            of = lambda n: {"status": "completed", "conclusion": "failure" if n.startswith("conf") else "success"} if ended or n.startswith("conf") else {"status": "in_progress", "conclusion": None}
            self.write("runs_105_jobs_per_page_100_page_1", json.dumps({"total_count": 7, "jobs": [
                {"id": 1, "name": n, "started_at": at(0), "completed_at": at(9), **of(n)} for n in names]
                + [{"id": 2, "name": "build (x86_64)", "started_at": at(0), "completed_at": None, "status": "in_progress", "conclusion": None}]}))
        jobs(False)
        said = io.StringIO()
        def wait(runs):
            ci.RUNS, ci.time, ci.fail_lines = runs, runs.time, lambda job_id: []
            self.addCleanup(setattr, sys, "argv", sys.argv)
            sys.argv = ["ci", "wait", "--rest", "main"]
            with contextlib.redirect_stdout(said):
                return ci.main()
        (code, when), = self.together([wait], [(1000, lambda: jobs(True))])
        self.assertEqual(code, 1, said.getvalue())
        self.assertGreaterEqual(when, 1000)
        self.assertIn("the jobs that count have ended: FAILED; x86_64 is still running", said.getvalue())

    def test_ci_status_says_how_the_compositor_stands_on_each_architecture(self):
        ci = the_ci_tool()
        ended = lambda i, conclusion, branch: dict(run(i, "completed", conclusion, "desktop.yml", branch), event="push", created_at="", html_url="")
        self.gives(ended(130, "failure", "main"), ended(129, "success", "kit/a"))
        job = lambda i, name, conclusion: {"id": i, "name": name, "status": "completed", "conclusion": conclusion, "started_at": "", "completed_at": ""}
        arm = [job(i, f"compositor (arm64, part {i})", "success") for i in range(1, 5)]
        x86 = [job(i + 4, f"compositor (x86_64, part {i})", "failure" if i == 2 else "success") for i in range(1, 5)]
        for i, jobs in (130, arm + x86), (129, arm + [job(5, "compositor (x86_64, part ${{ matrix.part }})", "skipped")]):
            self.write(f"runs_{i}_jobs_per_page_100_page_1", json.dumps({"total_count": len(jobs), "jobs": jobs}))
        self.write("workflows_desktop.yml_runs_branch_kit_none_per_page_1", json.dumps({"total_count": 0, "workflow_runs": []}))
        asked = []
        ci.RUNS, ci.fail_lines = self.alone(), lambda job_id, *what: asked.append(what) or [f"{'UNJUDGED' if what else 'FAIL'} of job {job_id}"]
        said, more = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(said):
            for branch in "main", "kit/a", "kit/none":
                ci.report_desktop(branch, False)
        self.assertEqual(asked, [()], "what no part could judge is asked for only when it is wanted")
        with contextlib.redirect_stdout(more):
            ci.report_desktop("kit/a", True)
        self.assertRegex(said.getvalue(), r"desktop: failed: run 130 .*: arm64 4 of 4 parts passed, x86_64 3 of 4 parts passed\n.*\n"
                                          r"  failure      compositor \(x86_64, part 2\)\n      FAIL of job 6\n"
                                          r"desktop: passed: run 129 .*: arm64 4 of 4 parts passed, x86_64 not run\n.*\n$")
        self.assertRegex(more.getvalue(), r"(  not a pass   compositor \(arm64, part \d\)\n      UNJUDGED of job \d\n){4}$")

    def test_every_worktree_has_the_main_checkouts_file(self):
        top = os.path.join(self.stand, "repo"); git = lambda *a: subprocess.run(["git", "-C", top, "-c", "user.name=x", "-c", "user.email=x",
                                                                              "-c", "commit.gpgsign=false", *a], check=True, capture_output=True)
        os.makedirs(top); git("init", "-q")
        with open(os.path.join(TOOLS, "github_runs.py")) as f, open(os.path.join(top, "github_runs.py"), "w") as to:
            to.write(f.read())
        git("add", "."); git("commit", "-qm", "x"); git("worktree", "add", "-q", os.path.join(top, "build/worktrees/w"))
        files = {subprocess.run([sys.executable, "-B", "-c", "import github_runs; print(github_runs.Runs().file)"], cwd=d, capture_output=True, text=True).stdout.strip()
                 for d in (top, os.path.join(top, "build/worktrees/w"))}
        self.assertEqual(files, {os.path.join(os.path.realpath(top), "build", "github-runs.json")})


if __name__ == "__main__":
    unittest.main()
