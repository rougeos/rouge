#!/usr/bin/env python3
"""Tests for tools/task. Run: python3 tools/task_test.py (standard library only)."""

import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = os.path.join(HERE, "task")


def run(folder, *args, stdin=None, env=None):
    e = dict(os.environ)
    e.pop("TASKS_DIR", None)
    if env:
        e.update(env)
    cmd = [sys.executable, TOOL] + (["--dir", folder] if folder else []) + list(args)
    return subprocess.run(cmd, input=stdin, capture_output=True, text=True, env=e,
                          stdin=None if stdin is not None else subprocess.DEVNULL)


class TaskToolTest(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.mkdtemp(prefix="task-test-")
        self.tasks = os.path.join(self.dir, "tasks")

    def tearDown(self):
        shutil.rmtree(self.dir, ignore_errors=True)

    def ok(self, *args, **kw):
        r = run(self.tasks, *args, **kw)
        self.assertEqual(r.returncode, 0, f"{args}: {r.stderr}")
        return r

    def fails(self, *args, **kw):
        r = run(self.tasks, *args, **kw)
        self.assertNotEqual(r.returncode, 0, f"{args} should fail: {r.stdout}")
        self.assertEqual(r.stdout, "")
        self.assertEqual(len(r.stderr.strip().splitlines()), 1, r.stderr)
        return r

    def new(self, title="Scroll bar insets", *extra):
        r = self.ok("new", title, "--owner", "scrolling agent", "--area", "kit",
                    "--goal", "Make the bar sit inside the edge.", *extra)
        tid, path = r.stdout.split()
        return tid, path

    def read(self, path):
        with open(path, encoding="utf-8", newline="") as f:
            return f.read()

    def fields(self, text):
        head = text.split("\n---\n", 1)[0].splitlines()[1:]
        return [tuple(l.split(": ", 1)) for l in head]

    # ---- new

    def test_new_writes_the_spec_shape(self):
        self.fails("new", "Orphan", "--owner", "o", "--area", "kit", "--goal", "g", "--parent", "9")
        self.new("Parent")
        tid, path = self.new("Scroll bar insets", "--parent", "1",
                             "--done-when", "Measured on macOS.", "--done-when", "On main.")
        self.assertEqual(tid, "T002")
        self.assertEqual(os.path.basename(path), "T002-scroll-bar-insets.md")
        self.assertTrue(os.path.isdir(self.tasks))
        text = self.read(path)
        keys = [k for k, _ in self.fields(text)]
        self.assertEqual(keys, ["id", "title", "status", "owner", "area", "created", "updated", "parent"])
        f = dict(self.fields(text))
        self.assertEqual(f["status"], "queued")
        self.assertEqual(f["parent"], "T001")
        self.assertRegex(f["created"], r"^\d{4}-\d{2}-\d{2}$")
        self.assertRegex(f["updated"], r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}Z$")
        body = text.split("\n---\n", 1)[1]
        self.assertEqual(body, "\n## Goal\n\nMake the bar sit inside the edge.\n\n## Done when\n\n"
                               "- [ ] Measured on macOS.\n- [ ] On main.\n")
        self.ok("validate")

    def test_new_numbers_in_order_and_goal_from_stdin(self):
        self.new()
        r = self.ok("new", "Second one", "--owner", "orchestrator", "--area", "specs",
                    "--status", "in-progress", stdin="Goal from a pipe.\n")
        tid, path = r.stdout.split()
        self.assertEqual(tid, "T002")
        text = self.read(path)
        self.assertIn("status: in-progress\n", text)
        self.assertIn("## Goal\n\nGoal from a pipe.\n", text)

    def test_new_needs_a_goal_and_good_values(self):
        self.fails("new", "No goal", "--owner", "x", "--area", "kit")
        self.fails("new", "Bad area", "--owner", "x", "--area", "Two Words", "--goal", "g")
        self.assertFalse(os.path.exists(self.tasks) and os.listdir(self.tasks))

    def test_new_never_gives_the_same_number_twice(self):
        procs = [subprocess.Popen(
            [sys.executable, TOOL, "--dir", self.tasks, "new", f"Parallel {i}",
             "--owner", "tester", "--area", "kit", "--goal", "g"],
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, stdin=subprocess.DEVNULL, text=True)
            for i in range(20)]
        ids = []
        for p in procs:
            out, err = p.communicate()
            self.assertEqual(p.returncode, 0, err)
            ids.append(out.split()[0])
        self.assertEqual(len(set(ids)), 20, ids)
        self.assertEqual(sorted(ids), [f"T{n:03d}" for n in range(1, 21)])
        self.assertEqual(len([n for n in os.listdir(self.tasks) if n.endswith(".md")]), 20)
        self.assertEqual([n for n in os.listdir(self.tasks) if n.startswith(".")], [])
        self.ok("validate")

    def test_numbers_are_not_reused_after_a_gap(self):
        self.new("One")
        _, p2 = self.new("Two")
        self.new("Three")
        os.unlink(p2)
        tid, _ = self.new("Four")
        self.assertEqual(tid, "T004")

    # ---- updates

    def test_start_log_block_unblock_check_done(self):
        tid, path = self.new("Work", "--done-when", "First.", "--done-when", "Second.")
        self.ok("start", tid, "--owner", "kit agent")
        self.ok("log", tid, "measured on macOS: 12 px")
        self.ok("block", tid, "waiting for the owner")
        text = self.read(path)
        f = dict(self.fields(text))
        self.assertEqual(f["status"], "in-progress")
        self.assertEqual(f["owner"], "kit agent")
        self.assertEqual(f["blocked"], "waiting for the owner")
        self.assertEqual([k for k, _ in self.fields(text)][-1], "blocked")
        self.ok("unblock", tid)
        self.ok("check", tid, "2")
        text = self.read(path)
        self.assertNotIn("blocked:", text.split("\n---\n", 1)[0])
        self.assertIn("- [ ] First.\n- [x] Second.\n", text)
        r = self.fails("done", tid, "it is built")
        self.assertIn("orchestrator", r.stderr)
        self.assertIn("status: in-progress", self.read(path))
        self.ok("block", tid, "again")
        self.ok("done", tid, "Built in commit abc.", "--by", "orchestrator")
        text = self.read(path)
        f = dict(self.fields(text))
        self.assertEqual(f["status"], "done")
        self.assertNotIn("blocked", f)
        log = text.split("## Log\n\n", 1)[1].split("\n\n", 1)[0].splitlines()
        events = [re.sub(r"^- \S+ ", "", l) for l in log]
        self.assertEqual(events, ["started", "measured on macOS: 12 px", "blocked: waiting for the owner",
                                  "unblocked", "checked: Second.", "blocked: again", "done"])
        for l in log:
            self.assertRegex(l, r"^- \d{4}-\d{2}-\d{2}T\d{2}:\d{2}Z ")
        self.assertTrue(text.endswith("## Result\n\nBuilt in commit abc.\n"), text)
        sections = re.findall(r"^## (.+)$", text, re.M)
        self.assertEqual(sections, ["Goal", "Done when", "Log", "Result"])
        self.ok("validate")

    def test_errors_are_one_line_and_leave_the_file_alone(self):
        tid, path = self.new("Plain")  # no Done when section
        before = self.read(path)
        self.fails("check", tid, "1")
        self.fails("unblock", tid)
        self.fails("log", "T999", "nothing")
        self.fails("log", "banana", "nothing")
        self.fails("log", tid, "   ")
        self.assertEqual(self.read(path), before)
        with open(path, "w") as f:
            f.write("not a task\n")
        self.fails("log", tid, "x")
        self.assertEqual(self.read(path), "not a task\n")
        with open(path, "w") as f:
            f.write("---\nid: T001\nstatus done\n---\n")
        self.fails("start", tid)
        self.assertEqual(self.read(path), "---\nid: T001\nstatus done\n---\n")

    def test_round_trip_keeps_unknown_text_byte_for_byte(self):
        os.makedirs(self.tasks)
        path = os.path.join(self.tasks, "T007-hand-written.md")
        original = (
            "---\nid: T007\ntitle: Hand written\nstatus: queued\nowner: the owner\narea: os\n"
            "created: 2026-12-01\nupdated: 2026-12-01T10:00Z\ncolor: red\n---\n"
            "Text before any section.\n\n## Goal\n\nKeep   this  *exactly*.\n  Odd indent\n\n"
            "## Notes of my own\n\n```\n## Log\nnot a heading inside a fence\n```\n\n"
            "## Done when\n\n- [ ] one\n* [ ] two\n\n## Result\n\ntrailing\n"
        )
        with open(path, "w") as f:
            f.write(original)
        self.ok("log", "T007", "first")
        self.ok("check", "T007", "2")
        text = self.read(path)
        # the Log section is created in the spec's order, before Result
        expected = original.replace("updated: 2026-12-01T10:00Z", "updated: X")
        expected = expected.replace("* [ ] two\n", "* [x] two\n")
        expected = expected.replace("\n## Result\n", "\n## Log\n\n- L first\n- L checked: two\n\n## Result\n")
        got = re.sub(r"updated: \S+", "updated: X", text)
        got = re.sub(r"- \d{4}-\d\d-\d\dT\d\d:\d\dZ ", "- L ", got)
        self.assertEqual(got, expected)
        # the unknown field kept its place; validate names it
        self.assertIn("color: red\n---\n", text)
        r = run(self.tasks, "validate")
        self.assertEqual(r.returncode, 1)
        self.assertIn("unknown field 'color'", r.stdout)

    def test_crlf_files_stay_crlf(self):
        os.makedirs(self.tasks)
        path = os.path.join(self.tasks, "T001-crlf.md")
        text = ("---\nid: T001\ntitle: Crlf\nstatus: queued\nowner: o\narea: kit\n"
                "created: 2026-12-01\nupdated: 2026-12-01T10:00Z\n---\n\n## Goal\n\ng\n").replace("\n", "\r\n")
        with open(path, "w", newline="") as f:
            f.write(text)
        self.ok("block", "1", "why")
        got = self.read(path)
        self.assertNotIn("\n", got.replace("\r\n", ""))
        self.assertIn("blocked: why\r\n", got)
        self.ok("validate")

    def test_replace_is_one_step(self):
        """A reader polling the file while it is rewritten many times never sees it partial."""
        tid, path = self.new("Watched", "--goal", "x" * 20000)
        stop = threading.Event()
        bad = []

        def reader():
            while not stop.is_set():
                with open(path, encoding="utf-8") as f:
                    t = f.read()
                if not (t.startswith("---\n") and "x" * 20000 in t and t.endswith("\n")):
                    bad.append(len(t))
        th = threading.Thread(target=reader)
        th.start()
        inode = os.stat(path).st_ino
        for i in range(15):
            self.ok("log", tid, f"step {i}")
        stop.set()
        th.join()
        self.assertEqual(bad, [])
        self.assertNotEqual(os.stat(path).st_ino, inode)  # replaced by a rename, not rewritten
        self.assertEqual(self.read(path).count("step "), 15)
        self.assertEqual([n for n in os.listdir(self.tasks) if n.startswith(".")], [])

    # ---- reading

    def test_list_path_show(self):
        a, pa = self.new("Alpha")
        b, _ = self.new("Beta")
        self.ok("start", b)
        self.ok("block", b, "waiting")
        out = self.ok("list").stdout.splitlines()
        self.assertEqual(len(out), 2)
        self.assertTrue(out[0].startswith("T001") and out[0].endswith("Alpha"))
        self.assertIn("in-progress (blocked)", out[1])
        out = self.ok("list", "--status", "queued").stdout.splitlines()
        self.assertEqual([l.split()[0] for l in out], ["T001"])
        self.assertEqual(self.ok("path").stdout.strip(), self.tasks)
        self.assertEqual(self.ok("path", "T1").stdout.strip(), pa)
        self.assertEqual(self.ok("show", a).stdout, self.read(pa))
        self.fails("show", "T42")

    def test_tasks_dir_env(self):
        r = run(None, "path", env={"TASKS_DIR": self.tasks})
        self.assertEqual(r.stdout.strip(), self.tasks)

    def test_finds_the_main_checkout_from_a_worktree(self):
        repo = os.path.join(self.dir, "repo")
        os.makedirs(repo)
        git = lambda *a, cwd=repo: subprocess.run(["git", *a], cwd=cwd, check=True, capture_output=True)
        git("init", "-q")
        git("-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "--allow-empty", "-m", "x")
        wt = os.path.join(self.dir, "wt")
        git("worktree", "add", "-q", wt)
        sub = os.path.join(wt, "deep", "er")
        os.makedirs(sub)
        e = dict(os.environ)
        e.pop("TASKS_DIR", None)
        r = subprocess.run([sys.executable, TOOL, "new", "From a worktree", "--owner", "o", "--area", "kit",
                            "--goal", "g"], cwd=sub, capture_output=True, text=True, env=e, stdin=subprocess.DEVNULL)
        self.assertEqual(r.returncode, 0, r.stderr)
        path = r.stdout.split()[1]
        self.assertEqual(os.path.realpath(os.path.dirname(path)), os.path.realpath(os.path.join(repo, "tasks")))
        self.assertFalse(os.path.exists(os.path.join(wt, "tasks")))

    def test_validate_finds_problems(self):
        self.new("Good")
        bad = {
            "T002-wrong-id.md": "---\nid: T003\ntitle: t\nstatus: queued\nowner: o\narea: kit\n"
                                "created: 2026-12-01\nupdated: 2026-12-01T10:00Z\n---\n\n## Goal\n\ng\n",
            "T004-bad-values.md": "---\nid: T004\ntitle: t\nstatus: doing\nowner: o\narea: kit\n"
                                  "created: 2026-13-01\nupdated: 2026-12-01 10:00\nparent: T050\n---\n\n## Log\n\nfree text\n",
            "T005-missing.md": "---\nid: T005\ntitle: t\n---\n\n## Goal\n\ng\n",
            "T006-broken.md": "no fields at all\n",
            "notes.md": "x\n",
        }
        for name, text in bad.items():
            with open(os.path.join(self.tasks, name), "w") as f:
                f.write(text)
        r = run(self.tasks, "validate")
        self.assertEqual(r.returncode, 1)
        out = r.stdout
        for needle in ["T002-wrong-id.md: id T003 does not match the file name",
                       "T004-bad-values.md: status 'doing'", "T004-bad-values.md: created '2026-13-01'",
                       "T004-bad-values.md: updated '2026-12-01 10:00'", "T004-bad-values.md: parent T050 does not exist",
                       "T004-bad-values.md: no '## Goal' section", "T004-bad-values.md: log line 'free text'",
                       "T005-missing.md: missing field 'status'", "T006-broken.md: does not start",
                       "notes.md: the name is not"]:
            self.assertIn(needle, out)
        self.assertNotIn("T001", out)


if __name__ == "__main__":
    unittest.main(verbosity=1)
