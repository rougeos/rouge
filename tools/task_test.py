#!/usr/bin/env python3
"""Tests for tools/task. Run: python3 tools/task_test.py (standard library only)."""

import json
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

    def test_new_without_a_goal_for_a_coordinator(self):
        # A task the owner asks for may come with no goal while nobody has it (D78): an empty Goal
        # section that its coordinator fills; validate accepts it only while it is unassigned.
        r = self.ok("new", "Fan curve", "--owner", "unassigned", "--area", "kit")
        tid, path = r.stdout.split()
        text = self.read(path)
        self.assertTrue(text.endswith("---\n\n## Goal\n"), text)
        self.ok("validate")
        self.ok("assign", tid, "--owner", "fan agent")
        r = run(self.tasks, "validate")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("the goal is empty", r.stdout + r.stderr)
        # The goal written in by hand, as a coordinator does: valid again.
        text = self.read(path)
        with open(path, "w") as f:
            f.write(text.replace("## Goal\n", "## Goal\n\nThe fans stay quiet below 60 degrees.\n", 1))
        self.ok("validate")

    @unittest.skipIf(hasattr(os, "geteuid") and os.geteuid() == 0, "root writes anywhere")
    def test_a_write_that_fails_is_one_plain_line(self):
        tid, _ = self.new()
        os.chmod(self.tasks, 0o555)
        try:
            for args in (["new", "Another", "--owner", "x", "--area", "kit", "--goal", "g"], ["log", tid, "a line"]):
                r = self.fails(*args)
                line = r.stderr.strip()
                self.assertRegex(line, r"^task: cannot write T\d+-[a-z0-9-]+\.md: permission denied$", line)
                self.assertNotIn(self.dir, line)
        finally:
            os.chmod(self.tasks, 0o755)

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
        self.assertIn("coordinator", r.stderr)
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
        # The file as it was stays open across the first rewrite: while it is open its inode
        # number cannot be given to the new file, so "a different inode" means "replaced by a
        # rename" and nothing else. (Comparing numbers after all 15 rewrites, with the old file
        # closed, failed once on a hosted runner: a freed number had been given out again.)
        with open(path, encoding="utf-8") as held:
            self.ok("log", tid, "step 0")
            self.assertNotEqual(os.stat(path).st_ino, os.fstat(held.fileno()).st_ino)
        for i in range(1, 15):
            self.ok("log", tid, f"step {i}")
        stop.set()
        th.join()
        self.assertEqual(bad, [])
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

    # ---- a choice for the owner

    def test_choose_and_answer(self):
        tid, path = self.new("Sidebar row height")
        self.ok("log", tid, "built three heights")
        self.fails("answer", tid, "--option", "1")  # no choice yet
        self.fails("choose", tid, "How tall?", "--option", "24 pt")  # one option
        self.fails("choose", tid, "How tall?", "--option", "24 pt", "--option", "28 pt", "--lean", "3")
        self.ok("choose", tid, "How tall is a sidebar row?", "--option", "24 pt",
                "--option", "28 pt: the default until chosen", "--option", "32 pt", "--lean", "2")
        self.fails("choose", tid, "Again?", "--option", "a", "--option", "b")  # one not yet answered
        text = self.read(path)
        f = dict(self.fields(text))
        # the question goes to the owner's inbox; the task stays with whoever asked
        self.assertEqual((f["owner"], f["blocked"], f["waiting"]), ("scrolling agent", "waiting for the owner's answer", "the owner"))
        body = text.split("\n---\n", 1)[1]
        # the Choice section sits after Goal and before Log; the Log keeps its lines
        self.assertIn("## Goal\n\nMake the bar sit inside the edge.\n\n## Choice\n\nHow tall is a sidebar row?\n\n"
                      "1. 24 pt\n2. 28 pt: the default until chosen\n3. 32 pt\n\nLean: 2\n\n## Log\n", body)
        self.assertRegex(body, r"- \S+ built three heights\n- \S+ asked: How tall is a sidebar row\? "
                               r"\(1: 24 pt; 2: 28 pt: the default until chosen; 3: 32 pt\)\n$")
        self.ok("validate")

        self.fails("answer", tid)  # neither an option nor text
        self.fails("answer", tid, "--option", "4")
        before = self.read(path)
        self.fails("answer", tid, "--option", "0")
        self.assertEqual(self.read(path), before)  # a refused answer leaves the file alone
        r = self.ok("answer", tid, "--option", "2")
        self.assertEqual(r.stdout.strip(), f"{tid} answered")
        text = self.read(path)
        f = dict(self.fields(text))
        self.assertEqual(f["owner"], "scrolling agent")  # back to whoever asked
        self.assertNotIn("blocked", f)
        self.assertNotIn("waiting", f)
        self.assertEqual(f["status"], "queued")
        self.assertRegex(text, r"Lean: 2\n\n## Answer\n\n- \S+ option 2: 28 pt: the default until chosen\n\n## Log\n")
        self.assertRegex(text, r"- \S+ answered: option 2 \(28 pt: the default until chosen\)\n$")
        # a changed mind: the history stays, the last line counts
        self.ok("answer", tid, "--option", "3", "--text", "and try it at 2x")
        self.ok("answer", tid, "--text", "Keep 28 pt after all.")
        text = self.read(path)
        answers = re.findall(r"^- \S+ (option \d+: .*|wrote: .*)$", text.split("## Answer", 1)[1].split("## Log")[0], re.M)
        self.assertEqual(answers, ["option 2: 28 pt: the default until chosen", "option 3: 32 pt; and try it at 2x",
                                   "wrote: Keep 28 pt after all."])
        self.assertTrue(text.rstrip().endswith("answered: Keep 28 pt after all."))
        self.ok("validate")
        # A second question once the first is answered: the sections hold the latest question,
        # the log keeps the first one with its options and its answers.
        self.ok("log", tid, "built at 28 pt")
        self.ok("ask", tid, "Does the toolbar match at 2x?")
        text = self.read(path)
        body = text.split("\n---\n", 1)[1]
        self.assertTrue(body.startswith("\n## Goal\n\nMake the bar sit inside the edge.\n\n## Choice\n\nDoes the toolbar match at 2x?\n\n## Log\n"), body)
        self.assertNotIn("## Answer", body)
        self.assertNotIn("24 pt\n", body.split("## Log")[0])
        log = re.findall(r"^- \S+ (.*)$", body.split("## Log", 1)[1], re.M)
        self.assertEqual([l for l in log if l.startswith(("asked:", "answered:"))], [
            "asked: How tall is a sidebar row? (1: 24 pt; 2: 28 pt: the default until chosen; 3: 32 pt)",
            "answered: option 2 (28 pt: the default until chosen)", "answered: option 3 (32 pt); and try it at 2x",
            "answered: Keep 28 pt after all.", "asked: Does the toolbar match at 2x?"])
        self.assertEqual(dict(self.fields(text))["waiting"], "the owner")
        self.fails("ask", tid, "A third?")  # the second is not answered yet
        self.ok("answer", tid, "--text", "Yes")
        self.ok("validate")
        self.ok("done", tid, "--by", "orchestrator")
        self.fails("answer", tid, "--option", "1")  # a done task takes no answer

    # ---- areas, coordinators, the inbox (D78)

    def areas(self, extra=""):
        os.makedirs(self.tasks, exist_ok=True)
        with open(os.path.join(self.tasks, "areas.md"), "w") as f:
            f.write("# Areas\n\nOne line per area.\n\n- os: OS; coordinator: os coordinator\n"
                    "- kit: Kit; coordinator: kit coordinator\n- apps: Apps; coordinator: apps coordinator\n" + extra)

    def test_areas_assign_and_done_by_coordinator(self):
        self.areas()
        r = self.fails("new", "Off the list", "--owner", "unassigned", "--area", "design", "--goal", "g")
        self.assertIn("no area 'design' in areas.md", r.stderr)
        r = self.ok("new", "A new task", "--owner", "unassigned", "--area", "apps", "--goal", "g")
        tid, path = r.stdout.split()
        self.ok("validate")  # areas.md itself is not a task
        r = self.ok("assign", tid, "--owner", "board agent")
        self.assertEqual(r.stdout.strip(), f"{tid} board agent")
        text = self.read(path)
        self.assertEqual(dict(self.fields(text))["owner"], "board agent")
        self.assertRegex(text, r"## Log\n\n- \S+ assigned: board agent\n$")
        self.ok("done", tid, "--by", "coordinator")
        # a file whose area is not listed: every command still reads and writes it; validate says so
        with open(os.path.join(self.tasks, "T009-old-area.md"), "w") as f:
            f.write("---\nid: T009\ntitle: t\nstatus: queued\nowner: o\narea: design\ncreated: 2026-12-01\n"
                    "updated: 2026-12-01T10:00Z\n---\n\n## Goal\n\ng\n")
        self.ok("log", "9", "still works")
        r = run(self.tasks, "validate")
        self.assertEqual(r.returncode, 1)
        self.assertIn("T009-old-area.md: area 'design' is not in areas.md", r.stdout)
        # a malformed area line is a problem of areas.md
        self.areas("- broken line\n")
        r = run(self.tasks, "validate")
        self.assertIn("areas.md: line 8 is not '- id: Name; coordinator: role'", r.stdout)

    def test_a_question_of_several_lines_and_reword(self):
        self.areas()
        r = self.ok("new", "Display scale", "--owner", "an agent", "--area", "kit", "--goal", "g")
        tid, path = r.stdout.split()
        # a line that would be read as an option, a lean or a heading is refused
        self.fails("ask", tid, "Which way?\n1. Apps: exact or shrunk", "--option", "a", "--option", "b")
        self.fails("ask", tid, "Which way?\nLean: 2", "--option", "a", "--option", "b")
        self.fails("ask", tid, "Which way?\n## Answer", "--option", "a", "--option", "b")
        self.fails("ask", tid, " \n\n ")
        self.fails("ask", tid, "Which way?", "--reword")  # nothing to reword yet
        self.ok("ask", tid, "Which   way?\nThe proposal is on main.\n\n\n(1) Apps.\n(2) Scales.\n", "--option", "All as recommended", "--option", "Something else")
        text = self.read(path)
        self.assertIn("## Choice\n\nWhich way?\nThe proposal is on main.\n\n(1) Apps.\n(2) Scales.\n\n1. All as recommended\n2. Something else\n", text)
        # the log keeps the question on one line
        self.assertRegex(text, r"\n- \S+ asked: Which way\? The proposal is on main\. \(1\) Apps\. \(2\) Scales\. \(1: All as recommended; 2: Something else\)\n")
        self.ok("validate")
        # an unanswered question is asked again only with --reword, which replaces it whole
        self.fails("ask", tid, "Another?", "--option", "a", "--option", "b")
        self.ok("ask", tid, "Which way, then?\n(1) Apps.", "--option", "Yes", "--option", "No", "--reword")
        text = self.read(path)
        self.assertIn("## Choice\n\nWhich way, then?\n(1) Apps.\n\n1. Yes\n2. No\n", text)
        self.assertEqual(text.count("## Choice"), 1)
        self.assertRegex(text, r"\n- \S+ reworded: Which way, then\? \(1\) Apps\. \(1: Yes; 2: No\)\n")
        self.assertEqual(dict(self.fields(text))["waiting"], "the owner")
        self.ok("validate")
        self.ok("answer", tid, "--option", "1")
        self.fails("ask", tid, "Again?", "--reword")  # answered: a new question is asked without --reword
        self.ok("ask", tid, "Again?")

    def test_open_question_inbox_and_the_old_form(self):
        self.areas()
        r = self.ok("new", "Name the shell", "--owner", "shell agent", "--area", "apps", "--goal", "g")
        tid, path = r.stdout.split()
        self.fails("ask", tid, "What is it called?", "--lean", "1")  # a lean with no options
        r = self.ok("ask", tid, "What is the shell called?")
        self.assertEqual(r.stdout.strip(), f"{tid} waiting")
        text = self.read(path)
        f = dict(self.fields(text))
        self.assertEqual((f["owner"], f["waiting"], f["blocked"]), ("shell agent", "the owner", "waiting for the owner's answer"))
        self.assertEqual([k for k, _ in self.fields(text)], ["id", "title", "status", "owner", "area", "created", "updated", "blocked", "waiting"])
        self.assertIn("## Choice\n\nWhat is the shell called?\n\n## Log\n", text)
        self.ok("validate")
        # an old-style waiting task (blocked, owner the owner) is in the inbox too; a done one is not
        with open(os.path.join(self.tasks, "T005-old-style.md"), "w") as fh:
            fh.write("---\nid: T005\ntitle: Old style\nstatus: queued\nowner: the owner\narea: kit\ncreated: 2026-12-01\n"
                     "updated: 2026-12-01T10:00Z\nblocked: waiting for the owner's choice\n---\n\n## Goal\n\ng\n\n"
                     "## Log\n\n- 2026-12-01T10:00Z blocked: waiting for the owner's choice\n")
        with open(os.path.join(self.tasks, "T006-done.md"), "w") as fh:
            fh.write("---\nid: T006\ntitle: Done one\nstatus: done\nowner: the owner\narea: kit\ncreated: 2026-12-01\n"
                     "updated: 2026-12-01T10:00Z\nblocked: x\n---\n\n## Goal\n\ng\n")
        inbox = self.ok("list", "--waiting").stdout.splitlines()
        self.assertEqual(len(inbox), 2)
        self.assertTrue(inbox[0].startswith("T005  kit  2026-12-01T10:00Z  Old style: waiting for the owner's choice"), inbox)
        self.assertTrue(inbox[1].startswith(f"{tid}  apps  ") and inbox[1].endswith("Name the shell: What is the shell called?"), inbox)
        # an open question takes text only
        self.fails("answer", tid, "--option", "1")
        self.ok("answer", tid, "--text", "Harbor, for now")
        text = self.read(path)
        f = dict(self.fields(text))
        self.assertNotIn("waiting", f)
        self.assertNotIn("blocked", f)
        self.assertEqual((f["owner"], f["status"]), ("shell agent", "queued"))
        self.assertRegex(text, r"## Answer\n\n- \S+ wrote: Harbor, for now\n\n## Log\n")
        self.assertRegex(text, r"- \S+ answered: Harbor, for now\n$")
        self.ok("validate")
        self.assertEqual([l.split()[0] for l in self.ok("list", "--waiting").stdout.splitlines()], ["T005"])
        # `choose` is the same command as `ask`
        r = self.ok("new", "Pick", "--owner", "o", "--area", "kit", "--goal", "g")
        self.ok("choose", r.stdout.split()[0], "Which?", "--option", "a", "--option", "b")
        self.assertIn("waiting: the owner", self.read(r.stdout.split()[1]))

    def test_watch(self):
        self.areas()
        new = lambda title, area="kit", owner="unassigned": self.ok("new", title, "--owner", owner, "--area", area, "--goal", "g").stdout.split()
        a, _ = new("First new one")
        new("Another area", area="os")
        b, _ = new("Being worked on", owner="components agent")
        self.ok("ask", b, "Which one?", "--option", "x", "--option", "y")
        self.fails("watch", "--area", "nope", "--once")
        r = self.ok("watch", "--area", "kit", "--once")
        self.assertEqual(r.stdout, f"{a} new First new one\n")  # a waiting task needs nobody yet
        self.ok("answer", b, "--option", "2")
        self.assertEqual(self.ok("watch", "--area", "kit", "--once").stdout, f"{a} new First new one\n{b} answered Being worked on\n")

        # Kept running: a line each time a task newly needs its coordinator, never a repeat,
        # never a stop on a half-written file or on a broken one.
        with open(os.path.join(self.tasks, "T080-broken.md"), "w") as fh:
            fh.write("no fields at all\n")
        e = dict(os.environ)
        e.pop("TASKS_DIR", None)
        p = subprocess.Popen([sys.executable, TOOL, "--dir", self.tasks, "watch", "--area", "kit"],
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=e)
        lines = []
        reader = threading.Thread(target=lambda: [lines.append(l.rstrip("\n")) for l in p.stdout], daemon=True)
        reader.start()

        def wait_for(n, timeout=6):
            end = time.time() + timeout
            while len(lines) < n and time.time() < end:
                time.sleep(0.05)
            return list(lines)
        try:
            self.assertEqual(wait_for(2), [f"{a} new First new one", f"{b} answered Being worked on"])
            self.ok("assign", a, "--owner", "kit agent")   # no longer needs the coordinator: no line
            self.ok("log", b, "acted on the answer")        # acted on: no line
            c, _ = new("Second new one")
            self.assertEqual(wait_for(3)[2:], [f"{c} new Second new one"])
            # a half-written file is skipped, then seen once whole
            half = os.path.join(self.tasks, "T090-half.md")
            whole = ("---\nid: T090\ntitle: Written in two goes\nstatus: queued\nowner: unassigned\narea: kit\n"
                     "created: 2026-12-01\nupdated: 2026-12-01T10:00Z\n---\n\n## Goal\n\ng\n")
            with open(half, "w") as fh:
                fh.write(whole[:30])
            time.sleep(1.5)
            with open(half, "w") as fh:
                fh.write(whole)
            self.assertEqual(wait_for(4)[3:], ["T090 new Written in two goes"])
            # the owner answers again: the task needs its coordinator anew
            self.ok("answer", b, "--option", "1")
            self.assertEqual(wait_for(5)[4:], [f"{b} answered Being worked on"])
            time.sleep(1.5)
            self.assertEqual(len(lines), 5, lines)  # nothing repeated
            self.assertIsNone(p.poll())
        finally:
            p.terminate()
            p.wait(5)

    # ---- results in lines, sections laid out again

    def test_a_result_keeps_its_lines(self):
        tid, path = self.new("Lines")
        self.fails("done", tid, "Built.\n## Log\nnot a heading", "--by", "coordinator")
        self.fails("done", tid, "Built.\n```\nopen", "--by", "coordinator")
        self.ok("done", tid, "Built in commit abc.  \n\n\n\nWhat was checked:\n- the unit tests\n  - nested\n- the pictures\n",
                "--by", "coordinator")
        text = self.read(path)
        self.assertTrue(text.endswith("## Result\n\nBuilt in commit abc.\n\nWhat was checked:\n- the unit tests\n"
                                      "  - nested\n- the pictures\n"), text)
        # a second result under the first is a paragraph of its own
        self.ok("done", tid, "Landed again.", "--by", "coordinator")
        self.assertTrue(self.read(path).endswith("- the pictures\n\nLanded again.\n"))
        self.ok("validate")

    REFLOW_GOAL = ("The owner, 2026-12-21: \"I see big blobs of text.\" What is known: the app draws paragraphs. "
                   "To do: (1) a tool; (2) the texts. Not in this task: the `os` area, **ever**.")

    def reflow_task(self):
        tid, path = self.new("Reflow", "--goal", self.REFLOW_GOAL, "--done-when", "One.")
        self.ok("log", tid, "a step")
        self.ok("ask", tid, "Which way? The first is faster. (1) Apps first. (2) Texts first.",
                "--option", "Apps", "--option", "Texts", "--lean", "2")
        return tid, path

    def test_reflow_lays_out_and_changes_no_word(self):
        tid, path = self.reflow_task()
        before = self.read(path)
        new = ("The owner, 2026-12-21: \"I see big blobs of text.\"\n\nWhat is known: the app draws paragraphs.\n\n"
               "To do:\n- (1) a tool;\n- (2) the texts.\n\nNot in this task: the `os` area, **ever**.\n")
        r = self.ok("reflow", tid, "--section", "Goal", "--dry-run", stdin=new)
        self.assertEqual(r.stdout.strip(), f"{tid} Goal would be laid out")
        self.assertEqual(self.read(path), before)
        r = self.ok("reflow", tid, "--section", "Goal", stdin=new)
        self.assertEqual(r.stdout.strip(), f"{tid} Goal laid out")
        text = self.read(path)
        self.assertIn("## Goal\n\n" + new + "\n## Choice\n", text)
        # nothing else changed: not the time of the last change, not the log
        self.assertEqual(text.replace(new, self.REFLOW_GOAL + "\n"), before)
        self.ok("validate")
        # the same again is no change; and back to one block is allowed
        self.assertEqual(self.ok("reflow", tid, "--section", "Goal", stdin=new).stdout.strip(), f"{tid} Goal unchanged")
        self.ok("reflow", tid, "--section", "Goal", stdin=self.REFLOW_GOAL)
        self.assertEqual(self.read(path), before)

    def test_reflow_refuses_a_change_of_words(self):
        tid, path = self.reflow_task()
        before = self.read(path)
        g = self.REFLOW_GOAL
        for bad in [
            g.replace("big", "large"),                               # a changed word
            g.replace("What is known: the app draws paragraphs. ", ""),  # a dropped sentence
            g.replace("To do: (1) a tool; (2) the texts.", "To do: (2) the texts. (1) a tool;"),  # reordered
            g + " More.",                                            # an added word
            g.replace("blobs", "blob s"),                            # a word split in two
            g.replace("big blobs", "bigblobs"),                      # two words joined
            g.replace("**ever**", "ever"),                           # bold removed
            "## Heading\n\n" + g,                                    # a heading added
            g.replace("To do: ", "To do:\n- - "),                    # a dash added
            g.replace("the `os` area", "the `os\n\narea`"),          # inline code split between paragraphs
            g.replace("area, **ever**", "area, **\n\never**"),       # bold split between paragraphs
            g.replace("To do: ", "To do:\n- ").replace("tool; ", "tool;\n- ").replace("texts. ", "texts.\n"),  # a line under an item
            "",                                                     # empty
        ]:
            r = run(self.tasks, "reflow", tid, "--section", "Goal", stdin=bad)
            self.assertNotEqual(r.returncode, 0, bad)
            self.assertEqual(len(r.stderr.strip().splitlines()), 1, r.stderr)
        self.fails("reflow", tid, "--section", "Done when", stdin="One.")
        self.fails("reflow", tid, "--section", "Result", stdin="x")  # no Result yet
        self.fails("reflow", "T999", "--section", "Goal", stdin=g)
        self.assertEqual(self.read(path), before)
        # a goal with a code block is left to a person
        os.makedirs(self.tasks, exist_ok=True)
        fenced = os.path.join(self.tasks, "T050-fenced.md")
        with open(fenced, "w") as f:
            f.write("---\nid: T050\ntitle: t\nstatus: queued\nowner: o\narea: kit\ncreated: 2026-12-01\n"
                    "updated: 2026-12-01T10:00Z\n---\n\n## Goal\n\nRun it:\n\n```\nlab/x --y\n```\n")
        self.fails("reflow", "50", "--section", "Goal", stdin="Run it:\n```\nlab/x --y\n```\n")
        # a word that would start a line and be drawn as Markdown, not as text, is left inline
        marks = os.path.join(self.tasks, "T051-marks.md")
        goal = "Two steps: 1. read, 2. write; 3 * 4 is twelve; issue # 5; a --- b. Then:\n- one\n- two"
        with open(marks, "w") as f:
            f.write("---\nid: T051\ntitle: t\nstatus: queued\nowner: o\narea: kit\ncreated: 2026-12-01\n"
                    "updated: 2026-12-01T10:00Z\n---\n\n## Goal\n\n" + goal + "\n")
        for bad in [goal.replace(" 1. read", "\n1. read"), goal.replace(" * 4", "\n* 4"),
                    goal.replace(" # 5", "\n# 5"), goal.replace(" --- b", "\n---\nb")]:
            r = run(self.tasks, "reflow", "51", "--section", "Goal", stdin=bad)
            self.assertNotEqual(r.returncode, 0, bad)
            self.assertIn("drawn as Markdown", r.stderr)
        # the list that was there stays a list, or becomes a paragraph again
        self.ok("reflow", "51", "--section", "Goal", stdin=goal.replace(" Then:", "\n\nThen:"))
        self.ok("reflow", "51", "--section", "Goal", stdin=goal.replace("\n- ", " "))

    def test_reflow_lays_out_a_question_and_leaves_the_options(self):
        tid, path = self.reflow_task()
        before = self.read(path)
        q = "Which way?\nThe first is faster.\n\n(1) Apps first.\n(2) Texts first.\n"
        self.ok("reflow", tid, "--section", "Choice", stdin=q)
        text = self.read(path)
        self.assertIn("## Choice\n\n" + q + "\n1. Apps\n2. Texts\n\nLean: 2\n\n## Done when\n", text)
        self.assertEqual(text.replace(q, "Which way? The first is faster. (1) Apps first. (2) Texts first.\n"), before)
        self.ok("validate")
        for bad in [
            q.replace("faster", "quicker"),                 # a changed word
            q.replace("(1)", "- (1)"),                      # a bullet: the form shows the dash as text
            q.replace("(1) Apps", "1. Apps"),               # reads as an option
            q + "Lean: 2\n",                                # reads as a lean (and adds words)
            q.replace("(2) Texts first.", "## (2) Texts first."),
        ]:
            r = run(self.tasks, "reflow", tid, "--section", "Choice", stdin=bad)
            self.assertNotEqual(r.returncode, 0, bad)
        # an answered question is laid out the same way; its answer stays
        self.ok("answer", tid, "--option", "2")
        answered = self.read(path)
        self.ok("reflow", tid, "--section", "Choice", stdin="Which way? The first is faster.\n(1) Apps first.\n(2) Texts first.")
        text = self.read(path)
        self.assertIn("## Choice\n\nWhich way? The first is faster.\n(1) Apps first.\n(2) Texts first.\n\n1. Apps\n", text)
        self.assertEqual(text.split("## Answer", 1)[1], answered.split("## Answer", 1)[1])
        self.ok("validate")
        # an open question: the whole section is the question
        r = self.ok("new", "Open", "--owner", "o", "--area", "kit", "--goal", "g")
        oid, opath = r.stdout.split()
        self.ok("ask", oid, "What is it called? It needs a name.")
        self.ok("reflow", oid, "--section", "Choice", stdin="What is it called?\n\nIt needs a name.")
        self.assertIn("## Choice\n\nWhat is it called?\n\nIt needs a name.\n\n## Log\n", self.read(opath))
        self.ok("validate")

    def test_reflow_waits_for_the_lock(self):
        # Many writers at once, logs and layouts: every log line lands and the layout is kept.
        tid, path = self.reflow_task()
        new = self.REFLOW_GOAL.replace(" What is known", "\n\nWhat is known")
        procs = [subprocess.Popen([sys.executable, TOOL, "--dir", self.tasks, "log", tid, f"line {i}"],
                                  stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE) for i in range(8)]
        p = subprocess.run([sys.executable, TOOL, "--dir", self.tasks, "reflow", tid, "--section", "Goal"],
                           input=new, capture_output=True, text=True)
        for q in procs:
            q.communicate()
            self.assertEqual(q.returncode, 0)
        self.assertEqual(p.returncode, 0, p.stderr)
        text = self.read(path)
        self.assertIn(new, text)
        self.assertEqual(len(re.findall(r" line \d$", text, re.M)), 8)

    # ---- reword

    def reworded(self, path):
        """The log entries that a reword wrote, without their times."""
        text = self.read(path).split("## Log\n", 1)[1]
        entries = re.split(r"^- \S+ ", text, flags=re.M)[1:]
        return [e.rstrip("\n") for e in entries if e.startswith(("reworded", "wrote"))]

    def refused(self, path, *args, says="", **kw):
        before = self.read(path)
        r = self.fails(*args, **kw)
        self.assertIn(says, r.stderr)
        self.assertEqual(self.read(path), before, args)

    def test_reword_writes_the_new_words_and_logs_the_old(self):
        tid, path = self.new("Old title", "--goal", "One line.\n\nTo do:\n- a tool\n- the texts",
                             "--done-when", "Measured.", "--done-when", "On main.")
        self.ok("check", tid, "2")
        with open(path) as f:
            before = f.read()
        with open(path, "w") as f:  # an item that goes on under its first line
            f.write(before.replace("- [ ] Measured.\n", "- [ ] Measured.\n  - On the Mac.\n"))

        self.assertEqual(self.ok("reword", tid, "--title", "  A new   title ").stdout.strip(), f"{tid} title reworded")
        self.assertIn(("title", "A new title"), self.fields(self.read(path)))
        self.assertTrue(os.path.basename(path).endswith("-old-title.md"))  # the file keeps its name
        self.assertEqual(self.ok("path", tid).stdout.strip(), path)

        goal = "Another line.\n\nTo do:\n- the texts\n"
        self.assertEqual(self.ok("reword", tid, "--goal", "-", stdin=goal).stdout.strip(), f"{tid} goal reworded")
        self.assertIn("---\n\n## Goal\n\n" + goal + "\n## Done when\n", self.read(path))

        self.ok("reword", tid, "--item", "1", "Measured twice.\nOn the Mac.\n- On Linux.")
        self.assertIn("## Done when\n\n- [ ] Measured twice.\n  - On the Mac.\n  - On Linux.\n- [x] On main.\n\n## Log\n",
                      self.read(path))
        self.assertEqual(self.reworded(path), [
            "reworded the title; it was: Old title",
            "reworded the goal; it was:\n  - One line.\n  - To do:\n  - a tool\n  - the texts",
            "reworded item 1 of 'Done when'; it was:\n  - Measured.\n  - On the Mac.",
        ])
        self.ok("validate")
        # the same words again change nothing, not even the time or the log
        after = self.read(path)
        for same in (["--title", "A new title"], ["--goal", goal], ["--item", "1", "Measured twice.\nOn the Mac.\nOn Linux."]):
            self.assertIn("unchanged", self.ok("reword", tid, *same).stdout)
        self.assertEqual(self.read(path), after)
        # `check` counts the items as before
        self.ok("check", tid, "1")
        self.assertIn("- [x] Measured twice.\n  - On the Mac.\n", self.read(path))

    def test_reword_writes_a_goal_that_was_left_empty(self):
        r = self.ok("new", "From the app", "--owner", "unassigned", "--area", "kit", "--done-when", "One.")
        tid, path = r.stdout.split()
        self.ok("reword", tid, "--goal", "What is wanted.")
        self.assertIn("## Goal\n\nWhat is wanted.\n\n## Done when\n\n- [ ] One.\n", self.read(path))
        self.assertEqual(self.reworded(path), ["wrote the goal; there was none"])
        self.ok("validate")

    def test_reword_refuses_what_is_settled_and_what_would_break_the_file(self):
        tid, path = self.new("Settled", "--done-when", "One.", "--done-when", "Two.")
        self.ok("check", tid, "1")
        self.refused(path, "reword", tid, "--item", "1", "Another.", says="ticked")
        self.refused(path, "reword", tid, "--item", "3", "Another.", says="has 2 item(s), not 3")
        for bad in ("0", "two", "1.5"):
            self.refused(path, "reword", tid, "--item", bad, "Another.", says="counted from 1")
        self.refused(path, "reword", tid, "--item", "2", "Another.\n- [ ] And one more.", says="an item of its own")
        self.refused(path, "reword", tid, "--item", "2", "  ", says="empty")
        self.refused(path, "reword", tid, "--goal", " \n ", says="empty")
        self.refused(path, "reword", tid, "--goal", "New.\n\n## Log\n\nx", says="heading")
        self.refused(path, "reword", tid, "--goal", "New.\n```\nopen", says="does not close")
        self.refused(path, "reword", tid, "--title", " ", says="empty")
        self.fails("reword", "T999", "--title", "x")
        before = self.read(path)
        for args in ([], ["--title", "a", "--goal", "b"], ["--item", "2"]):  # one part at a time, and all of it
            self.assertEqual(run(self.tasks, "reword", tid, *args).returncode, 2, args)
        self.assertEqual(self.read(path), before)
        self.ok("done", tid, "Built.", "--by", "coordinator")
        for args in (["--title", "a"], ["--goal", "b"], ["--item", "2", "c"]):
            self.refused(path, "reword", tid, *args, says="is done")

    def test_reword_keeps_the_owners_words(self):
        said = '"Make it bigger.\n\nAnd keep the edge, don\'t lose it."'
        goal = f"It is small.\n\nThe owner, 2026-12-21: {said}\n\nThe button is named \"Open\"."
        tid, path = self.new("Owner", "--goal", goal)
        for bad in [
            "It is small.",                                                          # the quote dropped
            goal.replace("bigger", "larger"),                                       # a word of it changed
            goal.replace(" don't lose it.", ""),                                    # cut short
            goal.replace("lose it.", "lose it. Ship it."),                          # words put into it
            goal.replace("bigger.\n\nAnd", 'bigger." Then: "And'),                   # cut in two
            goal.replace("The owner, 2026-12-21: ", "Somewhere it says: "),         # no longer said to be the owner's
            goal.replace(said, said.strip('"')),                                    # no longer a quote
        ]:
            self.refused(path, "reword", tid, "--goal", bad, says="words of the owner's")
        # everything around it may change, the other quote too; and the quote may be laid out again
        new = "All of it is small now.\n\nThe owner, on 2026-12-21:\n\n" + said.replace("\n\n", " ") + '\n\nThe button says "Go".'
        self.ok("reword", tid, "--goal", new)
        self.assertIn("## Goal\n\n" + new + "\n\n## Log\n", self.read(path))
        self.ok("validate")

    def test_reword_reads_the_quotes_people_write(self):
        cases = [
            # single marks, with apostrophes inside, over list items
            ("Owner, 2026-12-21 (T1):\n- yes, with 'the apps' look, and don't\n- stop there. Same for \"it\".'", "stop there", "go on"),
            # curly marks, and who said it after the quote
            ("Smaller. \u201cIt isn\u2019t right.\u201d (the owner)", "isn\u2019t", "is"),
            # the quote in a paragraph of its own, and a second one after it
            ('The owner said:\n\n"First."\n\n"Second."', "First", "Third"),
            # a mark that never closes keeps all that follows
            ('The owner, 2026-12-21: "First. Then more.', "more", "less"),
        ]
        for i, (goal, a, b) in enumerate(cases):
            tid, path = self.new(f"Case {i}", "--goal", goal)
            self.assertIn(a, goal)
            self.refused(path, "reword", tid, "--goal", goal.replace(a, b), says="words of the owner's")
            self.ok("reword", tid, "--goal", "New.\n\n" + goal)
        # not the owner's words: a name in quotes with nobody beside it, marks inside code, an apostrophe
        goal = "Press \"Open\" in the apps' list, and it's done.\n\nThe owner's wish of 2026-12-21: no `echo \"` in the apps' logs."
        tid, path = self.new("Not quotes", "--goal", goal)
        self.ok("reword", tid, "--goal", "Press \"Go\".")
        # a title and an item are held to the same rule
        tid, path = self.new("The owner: \"bigger\"", "--done-when", "As the owner said on 2026-12-21, \"no line\".")
        self.refused(path, "reword", tid, "--title", "The owner: \"smaller\"", says="words of the owner's")
        self.refused(path, "reword", tid, "--item", "1", "No line.", says="words of the owner's")
        self.ok("reword", tid, "--item", "1", "Shown to the owner, who said on 2026-12-21: \"no line\".")

    def test_a_log_entry_of_several_lines(self):
        self.areas()
        r = self.ok("new", "Entries", "--owner", "an agent", "--area", "kit", "--goal", "g")
        tid, path = r.stdout.split()
        self.ok("log", tid, "First sentence.\n\nSecond   sentence.\n- Third, with a dash given.")
        self.ok("log", tid, "one line")
        text = self.read(path)
        self.assertRegex(text, r"## Log\n\n- \S+ First sentence\.\n  - Second sentence\.\n  - Third, with a dash given\.\n- \S+ one line\n$")
        self.ok("validate")
        # the last entry is read from its first line, under lines included
        self.ok("ask", tid, "Which?", "--option", "a", "--option", "b")
        self.ok("answer", tid, "--option", "1")
        r = self.ok("reflow", tid, "--section", "Log", stdin="\n".join(self.log_lines(path)))
        self.assertEqual(r.stdout.strip(), f"{tid} Log unchanged")
        log = self.log_lines(path)
        stamp, rest = re.match(r"^- (\S+) (.*)$", log[-1]).groups()
        self.assertTrue(rest.startswith("answered:"))
        new = log[:-1] + [f"- {stamp} answered:", f"  - {rest[len('answered: '):]}"]
        self.ok("reflow", tid, "--section", "Log", stdin="\n".join(new))
        self.assertEqual(self.ok("watch", "--area", "kit", "--once").stdout, f"{tid} answered Entries\n")
        self.ok("validate")
        # a line that is neither an entry nor under one is a problem of validate
        with open(path, "a") as f:
            f.write("loose text\n")
        self.assertIn("log line 'loose text'", run(self.tasks, "validate").stdout)

    def log_lines(self, path):
        return [l for l in self.read(path).split("## Log\n", 1)[1].splitlines() if l.strip()]

    def test_reflow_of_the_log_and_done_when(self):
        tid, path = self.new("Log", "--done-when", "Measured on the Mac. And on Linux, twice.", "--done-when", "On main.")
        self.ok("log", tid, "measured: 12 px. The bar sits inside. Both scales.")
        self.ok("log", tid, "second entry")
        self.ok("check", tid, "2")
        before = self.read(path)
        log = self.log_lines(path)
        s1 = re.match(r"^- (\S+) ", log[0]).group(1)
        good = [f"- {s1} measured: 12 px.", "  - The bar sits inside.", "  - Both scales.", log[1]]
        for bad in [
            [f"- {s1} measured: 12 px.", "  - The bar sits outside.", "  - Both scales.", log[1]],      # a word
            [f"- {s1} measured: 12 px. The bar sits inside.", log[1], "  - Both scales."],              # moved to another entry
            [log[1], log[0]],                                                                        # order
            ["- 2026-12-01T10:00Z measured: 12 px. The bar sits inside. Both scales.", log[1]],       # a time
            [f"- {s1} measured: 12 px.", "The bar sits inside. Both scales.", log[1]],                  # not indented as an item
            [f"- {s1}", "  - measured: 12 px. The bar sits inside. Both scales.", log[1]],             # nothing left on the entry's line
            good + ["- 2026-12-01T10:00Z an entry the file does not have"],
        ]:
            r = run(self.tasks, "reflow", tid, "--section", "Log", stdin="\n".join(bad))
            self.assertNotEqual(r.returncode, 0, bad)
            self.assertEqual(len(r.stderr.strip().splitlines()), 1, r.stderr)
        self.assertEqual(self.read(path), before)
        # the first entry only: the ones after it, as if written since, are kept
        self.ok("reflow", tid, "--section", "Log", stdin="\n".join(good[:3]))
        text = self.read(path)
        self.assertIn("\n".join(good) + "\n", text)
        self.assertEqual(text.count("checked: On main."), 1)
        self.assertEqual(re.sub(r"\n  - ", " ", text), before)  # no log line, no new time, nothing else
        self.ok("validate")
        # Done when: an item keeps its mark; check counts items, not the lines under them
        self.ok("reflow", tid, "--section", "Done when", stdin="- [ ] Measured on the Mac.\n  - And on Linux, twice.\n- [x] On main.")
        self.fails("reflow", tid, "--section", "Done when", stdin="- [x] Measured on the Mac.\n  - And on Linux, twice.\n- [x] On main.")
        self.fails("reflow", tid, "--section", "Done when", stdin="- [ ] Measured on the Mac.\n  - [ ] And on Linux, twice.\n- [x] On main.")
        self.ok("check", tid, "1")
        text = self.read(path)
        self.assertIn("- [x] Measured on the Mac.\n  - And on Linux, twice.\n- [x] On main.\n", text)
        self.fails("check", tid, "3")
        self.ok("validate")

    def test_choice_validation_and_old_files(self):
        head = "---\nid: {id}\ntitle: t\nstatus: queued\nowner: the owner\narea: kit\ncreated: 2026-12-01\n" \
               "updated: 2026-12-01T10:00Z\nblocked: waiting for the owner's choice\n---\n\n## Goal\n\ng\n"
        files = {
            # an existing file with its options in the Goal: accepted unchanged
            "T001-old.md": head.format(id="T001") + "\n**Options:**\n\n- 24 pt\n- 28 pt\n\n## Log\n\n- 2026-12-01T10:00Z blocked: x\n",
            "T002-one-option.md": head.format(id="T002") + "\n## Choice\n\nQ?\n\n1. only\n",
            "T003-bad-lean.md": head.format(id="T003") + "\n## Choice\n\nQ?\n\n1. a\n2. b\n\nLean: 5\n",
            "T004-out-of-order.md": head.format(id="T004") + "\n## Choice\n\nQ?\n\n1. a\n3. b\n",
            "T005-no-question.md": head.format(id="T005") + "\n## Choice\n\n1. a\n2. b\n",
            "T006-orphan-answer.md": head.format(id="T006") + "\n## Answer\n\n- 2026-12-01T10:00Z wrote: yes\n",
            "T007-bad-answer.md": head.format(id="T007") + "\n## Choice\n\nQ?\n\n1. a\n2. b\n\n## Answer\n\n"
                                  "- 2026-12-01T10:00Z option 3: c\n- yesterday wrote: x\n",
            "T008-order.md": head.format(id="T008") + "\n## Log\n\n- 2026-12-01T10:00Z x\n\n## Choice\n\nQ?\n\n1. a\n2. b\n",
            "T009-good.md": head.format(id="T009") + "\n## Choice\n\nA question\non two lines?\n\n1. a\n2. b\n\nLean: 1\n\n"
                            "## Answer\n\n- 2026-12-01T10:00Z option 1: a\n- 2026-12-01T10:05Z wrote: b after all\n",
        }
        os.makedirs(self.tasks)
        for name, text in files.items():
            with open(os.path.join(self.tasks, name), "w") as f:
                f.write(text)
        r = run(self.tasks, "validate")
        out = r.stdout
        self.assertEqual(r.returncode, 1)
        for needle in ["T002-one-option.md: the choice has one option",
                       "T003-bad-lean.md: 'Lean: 5' is not one of the options",
                       "T004-out-of-order.md: option 3 is out of order",
                       "T005-no-question.md: the choice has no question",
                       "T006-orphan-answer.md: an '## Answer' section with no '## Choice'",
                       "T007-bad-answer.md: answer line '- 2026-12-01T10:00Z option 3: c' names an option",
                       "T007-bad-answer.md: answer line '- yesterday wrote: x' is not",
                       "T008-order.md: sections are not in the order"]:
            self.assertIn(needle, out)
        self.assertNotIn("T001", out)
        self.assertNotIn("T009", out)
        # answering a file whose choice is broken is refused, and the file is left alone
        before = self.read(os.path.join(self.tasks, "T002-one-option.md"))
        self.fails("answer", "2", "--option", "1")
        self.assertEqual(self.read(os.path.join(self.tasks, "T002-one-option.md")), before)

    # ------------------------------------------------------------ previews and the thread

    def store(self):
        return os.path.join(self.dir, "build", "preview", "targets.json")

    def test_preview_canvas_page_and_clear(self):
        tid, path = self.new()
        self.ok("preview", tid, "--branch", "kit/t232-scene", "--entry", "Lock screen", "--entry", "Patterns/Liquid pill")
        self.assertIn("preview: canvas kit/t232-scene: Lock screen; Patterns/Liquid pill\n", self.read(path))
        # the fields stay in the spec's order, and the file is valid
        self.assertEqual([k for k, _ in self.fields(self.read(path))][-1], "preview")
        self.ok("validate")
        # a page: its name in the file, its address only in the untracked store beside tasks/
        self.ok("preview", tid, "--page", "App icons: the first set", "--url", "https://claude.ai/public/artifacts/abc")
        text = self.read(path)
        self.assertIn("preview: page App icons: the first set\n", text)
        self.assertNotIn("claude.ai", text)
        import json
        with open(self.store()) as f:
            self.assertEqual(json.load(f), {tid: {"url": "https://claude.ai/public/artifacts/abc"}})
        self.assertEqual(os.stat(self.store()).st_mode & 0o777, 0o600)
        # a canvas target replaces the page and drops its address
        self.ok("preview", tid, "--branch", "kit/x", "--entry", "A")
        with open(self.store()) as f:
            self.assertEqual(json.load(f), {})
        r = self.ok("preview", tid, "--print")
        self.assertEqual(json.loads(r.stdout), {"id": tid, "title": "Scroll bar insets", "kind": "canvas", "branch": "kit/x", "entries": ["A"]})
        self.ok("preview", tid, "--page", "P", "--url", "https://example.com/p")
        r = self.ok("preview", tid, "--print")
        self.assertEqual(json.loads(r.stdout)["url"], "https://example.com/p")
        self.ok("preview", tid, "--clear")
        self.fails("preview", tid, "--print")
        self.assertNotIn("preview:", self.read(path).split("## Log")[0])
        with open(self.store()) as f:
            self.assertEqual(json.load(f), {})
        self.assertIn("preview cleared", self.read(path))

    def test_preview_refusals(self):
        tid, path = self.new()
        before = self.read(path)
        for args in (["--branch", "kit/x"],                                   # no entry
                     ["--branch", "kit/../x", "--entry", "A"],                # not a branch
                     ["--branch", "kit/x", "--entry", "A; B"],                # ';' separates titles
                     ["--branch", "kit/x", "--entry", "A", "--url", "https://a.b"],
                     ["--page", "P"],                                         # no address
                     ["--page", "P", "--url", "http://example.com"],          # not https
                     ["--page", "P", "--url", "https://user:pw@example.com"],
                     ["--page", "P", "--url", "file:///etc/passwd"],
                     ["--page", "P", "--url", "https://a.b", "--entry", "A"],
                     ["--clear"],                                             # nothing to clear
                     []):
            self.fails("preview", tid, *args)
        self.assertEqual(self.read(path), before)
        self.assertFalse(os.path.exists(self.store()))

    def project(self, name, package=True, vite=0o755):
        cwd = os.path.join(self.dir, name)
        os.makedirs(os.path.join(cwd, "node_modules", ".bin"))
        if package:
            with open(os.path.join(cwd, "package.json"), "w") as f:
                f.write("{}\n")
        if vite is not None:
            path = os.path.join(cwd, "node_modules", ".bin", "vite")
            with open(path, "w") as f:
                f.write("#!/bin/sh\n")
            os.chmod(path, vite)
        return cwd

    def test_preview_dev_server(self):
        import json
        tid, path = self.new()
        cwd = self.project("site")
        self.ok("preview", tid, "--page", "The local site", "--dev-server", cwd, "--route", "/docs/a")
        text = self.read(path)
        self.assertIn("preview: page The local site\n", text)
        self.assertNotIn(cwd, text)
        with open(self.store()) as f:
            self.assertEqual(json.load(f), {tid: {"devServer": {"cwd": cwd, "route": "/docs/a"}}})
        self.assertEqual(json.loads(self.ok("preview", tid, "--print").stdout),
                         {"id": tid, "title": "Scroll bar insets", "kind": "page", "name": "The local site", "url": None})
        # without --route it opens at /; a folder given from where the tool is run is kept whole
        self.ok("preview", tid, "--page", "The local site", "--dev-server", os.path.relpath(cwd))
        with open(self.store()) as f:
            entry = json.load(f)[tid]["devServer"]
        self.assertEqual((os.path.realpath(entry["cwd"]), entry["route"]), (os.path.realpath(cwd), "/"))
        self.assertTrue(os.path.isabs(entry["cwd"]))
        # an address takes the project's place
        self.ok("preview", tid, "--page", "P", "--url", "https://example.com/p")
        with open(self.store()) as f:
            self.assertEqual(json.load(f), {tid: {"url": "https://example.com/p"}})

    def test_preview_dev_server_refusals(self):
        tid, path = self.new()
        before = self.read(path)
        good = self.project("good")
        page = ["--page", "P", "--dev-server"]
        for folder, says in ((os.path.join(self.dir, "absent"), "no such folder"),
                             (os.path.join(good, "package.json"), "no such folder"),
                             (self.project("empty", package=False), "no web project"),
                             (self.project("bare", vite=None), "no Vite installed"),
                             (self.project("unrunnable", vite=0o644), "no Vite installed")):
            self.assertIn(says, self.fails("preview", tid, *page, folder).stderr)
        for args in (page + [good, "--route", "docs"],
                     page + [good, "--route", ""],
                     page + [good, "--url", "https://a.b"],
                     page + [good, "--entry", "A"],
                     ["--dev-server", good],                                  # no page's name
                     ["--branch", "kit/x", "--route", "/", "--dev-server", good],
                     ["--clear", "--dev-server", good],
                     ["--print", "--dev-server", good]):
            self.fails("preview", tid, *args)
        self.assertEqual(self.read(path), before)
        self.assertFalse(os.path.exists(self.store()))

    def test_preview_web(self):
        import json
        tid, path = self.new()
        self.ok("preview", tid, "--page", "P", "--url", "https://example.com/p")
        self.ok("preview", tid, "--branch", "branding/t1645-home", "--route", "/a/b_c~d.e-f")
        self.assertIn("preview: web branding/t1645-home: /a/b_c~d.e-f\n", self.read(path))
        with open(self.store()) as f:
            self.assertEqual(json.load(f), {})
        self.ok("validate")
        r = self.ok("preview", tid, "--print")
        self.assertEqual(json.loads(r.stdout), {"id": tid, "title": "Scroll bar insets", "kind": "web",
                                                "branch": "branding/t1645-home", "route": "/a/b_c~d.e-f"})
        # The canvas's rule is not asked: with a main to compare with and no such branch here, a
        # canvas round would be refused.
        for args in (["init", "-q", "-b", "main"], ["commit", "-q", "--allow-empty", "-m", "main"]):
            subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", *args],
                           cwd=self.dir, check=True, capture_output=True)
        self.ok("thread", "iteration", tid, "first look")
        self.ok("preview", tid, "--clear")
        self.assertNotIn("preview:", self.read(path).split("## Log")[0])

    def test_preview_web_refusals(self):
        tid, path = self.new()
        before = self.read(path)
        for route in ("", "a", "//a", "/a//b", "/../a", "/a/..", "/a b", "/a;b", "/a?q=1", "/a#f", "/a\n", "/$(x)", "/\u00e9"):
            self.fails("preview", tid, "--branch", "kit/x", "--route", route)
        for branch in ("kit/../x", "kit//x", "kit/x/", "kit/x.lock", "kit/x\n", "-x"):
            self.fails("preview", tid, "--branch=" + branch, "--route", "/")
        for args in (["--branch", "kit/x", "--route", "/", "--entry", "A"],
                     ["--branch", "kit/x", "--route", "/", "--url", "https://a.b"],
                     ["--page", "P", "--url", "https://a.b", "--route", "/"],
                     ["--clear", "--route", "/"],
                     ["--print", "--route", "/"]):
            self.fails("preview", tid, *args)
        self.assertEqual(self.read(path), before)

    def test_validate_a_bad_web_preview(self):
        head = "---\nid: {id}\ntitle: t\nstatus: queued\nowner: an agent\narea: kit\ncreated: 2026-12-01\n" \
               "updated: 2026-12-01T10:00Z\npreview: {preview}\n---\n\n## Goal\n\ng\n"
        previews = ["web kit/a: /", "web kit/a: /../x", "web kit/a: /a b", "web kit/a: /a;b", "web kit/a: a", "web kit/../a: /"]
        os.makedirs(self.tasks)
        for n, preview in enumerate(previews, 1):
            with open(os.path.join(self.tasks, f"T00{n}-x.md"), "w") as f:
                f.write(head.format(id=f"T00{n}", preview=preview))
        out = run(self.tasks, "validate").stdout
        self.assertNotIn("T001", out)
        for n in range(2, len(previews) + 1):
            self.assertIn(f"T00{n}-x.md: preview", out)

    def test_validate_a_bad_preview_and_thread(self):
        head = "---\nid: {id}\ntitle: t\nstatus: in-progress\nowner: an agent\narea: kit\ncreated: 2026-12-01\n" \
               "updated: 2026-12-01T10:00Z\n{extra}---\n\n## Goal\n\ng\n"
        files = {
            "T001-good.md": head.format(id="T001", extra="preview: canvas kit/a: X; Y\n") +
                            "\n## Thread\n\n- 2026-12-01T10:00Z agent, iteration 1: a\n  - b\n"
                            "- 2026-12-01T10:01Z owner: c\n- 2026-12-01T10:02Z agent, state: working on it\n"
                            "- 2026-12-01T10:03Z agent: d\n- 2026-12-01T10:04Z agent, iteration 2: e\n",
            "T002-bad-preview.md": head.format(id="T002", extra="preview: run rm -rf /\n"),
            "T003-bad-thread.md": head.format(id="T003", extra="") +
                                  "\n## Thread\n\n- 2026-12-01T10:00Z coordinator: x\n- 2026-12-01T10:01Z owner, iteration 1: y\n"
                                  "- 2026-12-01T10:02Z agent, iteration 3: z\n",
            "T004-thread-after-log.md": head.format(id="T004", extra="") + "\n## Log\n\n- 2026-12-01T10:00Z x\n"
                                        "\n## Thread\n\n- 2026-12-01T10:00Z owner: x\n",
        }
        os.makedirs(self.tasks)
        for name, text in files.items():
            with open(os.path.join(self.tasks, name), "w") as f:
                f.write(text)
        out = run(self.tasks, "validate").stdout
        self.assertNotIn("T001", out)
        for needle in ["T002-bad-preview.md: preview 'run rm -rf /' is not",
                       "T003-bad-thread.md: thread line '- 2026-12-01T10:00Z coordinator: x' is not",
                       "T003-bad-thread.md: thread line '- 2026-12-01T10:01Z owner, iteration 1: y': only the agent",
                       "T003-bad-thread.md: thread line '- 2026-12-01T10:02Z agent, iteration 3: z': iterations are numbered",
                       "T004-thread-after-log.md: sections are not in the order"]:
            self.assertIn(needle, out)
        # show reads the entries, their further lines included
        r = self.ok("thread", "show", "T001")
        self.assertEqual(r.stdout.splitlines()[:2], ["2026-12-01T10:00Z agent, iteration 1: a", "  b"])

    def test_an_iteration_with_an_older_canvas_than_mains_is_not_posted(self):
        src = "kit/apps/canvas/src/"

        def git(*args, cwd=self.dir):
            subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", *args],
                           cwd=cwd, check=True, capture_output=True)

        def write(path, text, cwd=self.dir):
            os.makedirs(os.path.dirname(os.path.join(cwd, path)), exist_ok=True)
            with open(os.path.join(cwd, path), "w") as f:
                f.write(text)

        def commit(message, cwd=self.dir):
            git("add", "-A", "kit", cwd=cwd)
            git("commit", "-q", "-m", message, cwd=cwd)

        lines = [f"line {i}\n" for i in range(20)]
        git("init", "-q", "-b", "main")
        write(src + "zoom.ts", "".join(lines))
        commit("the canvas")
        tree = os.path.join(self.dir, "round")
        git("worktree", "add", "-q", "-b", "kit/round", tree)
        # The round changes the canvas too, away from what main will change.
        write(src + "zoom.ts", "".join(lines[:-1]) + "the round's line\n", cwd=tree)
        commit("the round", cwd=tree)
        tid, path = self.new()
        path = os.path.join(self.tasks, os.path.basename(path))
        # No canvas preview, then one that has all of main: posted.
        self.ok("thread", "iteration", tid, "one")
        self.ok("preview", tid, "--branch", "kit/round", "--entry", "X")
        self.ok("thread", "iteration", tid, "two")
        # main moves elsewhere: nothing the preview lacks.
        write("kit/other.ts", "x\n")
        commit("not the canvas")
        self.ok("thread", "iteration", tid, "three")
        write(src + "zoom.ts", "main's line\n" + "".join(lines[1:]))
        write(src + "pan.ts", "pan\n")
        write("kit/packages/components/test/zoom.sh", "a check\n")
        commit("Canvas: the zoom is right")
        before = self.read(path)
        r = self.fails("thread", "iteration", tid, "four")
        self.assertIn("Canvas: the zoom is right", r.stderr)
        self.assertNotIn("not the canvas", r.stderr)
        self.assertEqual(self.read(path), before)
        # A message is not held up; an iteration is posted when asked for, and says it.
        self.ok("thread", "say", tid, "a word")
        self.ok("thread", "iteration", tid, "four", "--older-canvas")
        self.assertIn("iteration 4: four\n  - the canvas around it is older than main's\n", self.read(path))
        # The command that the refusal gives is the one that repairs it, with no commit needed.
        command = re.search(r"git diff .* --index", r.stderr).group(0)
        # A change of the canvas made with the framework is not asked for: as a patch, it would import
        # what the branch does not have. It is told, and the command does not bring it.
        write(src + "host.ts", "import { New } from the framework\n")
        write("kit/packages/react/src/index.ts", "export New\n")
        commit("Framework: New, and the canvas on it")
        r = self.fails("thread", "iteration", tid, "five")
        self.assertIn("Canvas: the zoom is right", r.stderr)
        self.assertNotIn("Framework: New", r.stderr)
        self.assertEqual(re.search(r"git diff .* --index", r.stderr).group(0), command)
        subprocess.run(command, shell=True, cwd=tree, check=True, capture_output=True)
        with open(os.path.join(tree, src + "zoom.ts")) as f:
            self.assertEqual(f.read(), "main's line\n" + "".join(lines[1:-1]) + "the round's line\n")
        self.assertFalse(os.path.exists(os.path.join(tree, src + "host.ts")))
        r = self.ok("thread", "iteration", tid, "five")
        self.assertRegex(r.stderr, r"only a merge of main brings to kit/round: \w+ Framework: New, and the canvas on it\n$")
        self.assertNotIn("five\n  - the canvas around", self.read(path))
        # Committed, and with no worktree: the branch itself is read.
        commit("main's canvas", cwd=tree)
        git("worktree", "remove", "--force", tree)
        self.ok("thread", "iteration", tid, "six")
        # main takes a file away.
        os.remove(os.path.join(self.dir, src + "pan.ts"))
        commit("Canvas: no pan")
        git("branch", "-f", "kit/late", "main~1")
        self.ok("preview", tid, "--branch", "kit/late", "--entry", "X")
        self.assertIn("Canvas: no pan", self.fails("thread", "iteration", tid, "seven").stderr)

    def test_a_canvas_change_that_a_later_one_replaced_is_not_missed(self):
        path = "kit/apps/canvas/src/tabs.ts"

        def git(*args):
            return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", *args],
                                  cwd=self.dir, check=True, capture_output=True, text=True).stdout.strip()

        def commit(message, first, last="end\n", more=None):
            for name, text in {path: first + "middle\n" * 9 + last, **(more or {})}.items():
                os.makedirs(os.path.dirname(os.path.join(self.dir, name)), exist_ok=True)
                with open(os.path.join(self.dir, name), "w") as f:
                    f.write(text)
            git("add", "-A", "kit")
            git("commit", "-q", "-m", message)

        git("init", "-q", "-b", "main")
        commit("the canvas", "tabs\n")
        start = git("rev-parse", "HEAD")
        commit("Canvas: a menu of pages", "tabs, a menu\n")
        commit("Canvas: a menu, wider", "tabs, a wider menu\n")
        # With the framework, so the file stays behind main's whatever a patch brings.
        commit("Framework: rows", "tabs, a wider menu\n", "end of rows\n", {"kit/packages/react/src/index.ts": "rows\n"})
        tid, _ = self.new()
        self.ok("preview", tid, "--branch", "kit/round", "--entry", "X")
        # The round has the later menu: neither menu is missing.
        git("checkout", "-q", "-b", "kit/round", start)
        commit("the round", "tabs, a wider menu\n")
        self.assertRegex(self.ok("thread", "iteration", tid, "one").stderr, r"to kit/round: \w+ Framework: rows\n$")
        # With the first menu alone, the wider one is what it lacks.
        commit("the round, back", "tabs, a menu\n")
        r = self.fails("thread", "iteration", tid, "two")
        self.assertIn("a menu, wider", r.stderr)
        self.assertNotIn("a menu of pages", r.stderr)

    def test_thread_iterations_and_the_inbox(self):
        tid, path = self.new()
        self.ok("start", tid)
        self.ok("thread", "iteration", tid, "the gold is warmer\nlook at the top edge\nwaiting for: your eyes")
        text = self.read(path)
        self.assertIn("\n## Thread\n\n- ", text)
        self.assertRegex(text, r"- \S+Z agent, iteration 1: the gold is warmer\n  - look at the top edge\n  - waiting for: your eyes\n")
        # an iteration puts the task in the inbox; the thread comes before the log
        self.assertIn(("waiting", "the owner"), self.fields(text))
        self.assertLess(text.index("## Thread"), text.index("## Log"))
        self.assertIn(tid, self.ok("list", "--waiting").stdout)
        # the owner's remark takes it out again, and the agent's next iteration is number 2
        self.ok("thread", "owner", tid, "a bit less saturated")
        self.assertNotIn("waiting", dict(self.fields(self.read(path))))
        self.ok("thread", "state", tid, "working on it")
        r = self.ok("thread", "iteration", tid, "less saturated")
        self.assertEqual(r.stdout.strip(), f"{tid} agent iteration 2")
        self.ok("validate")
        # nothing of the thread goes to the log: the log stays the record the agent writes
        self.assertNotIn("saturated", self.read(path).split("## Log")[1])
        # the text is required, and a done task takes no more
        self.assertNotEqual(run(self.tasks, "thread", "say", tid).returncode, 0)
        self.ok("done", tid, "--by", "coordinator")
        self.fails("thread", "owner", tid, "one more thing")

    def test_an_agents_answer_puts_the_task_back_in_the_inbox(self):
        tid, path = self.new()
        self.ok("start", tid)
        self.ok("thread", "iteration", tid, "the fade is earlier")
        # the owner asks something: out of the inbox
        self.ok("thread", "owner", tid, "are you waiting for me?")
        self.assertNotIn("waiting", dict(self.fields(self.read(path))))
        # a state does not bring it back: the agent is at work
        self.ok("thread", "state", tid, "seen")
        self.assertNotIn("waiting", dict(self.fields(self.read(path))))
        # the agent's answer does: it is the owner's turn again
        self.ok("thread", "say", tid, "for you: it is built and ready")
        self.assertEqual(dict(self.fields(self.read(path))).get("waiting"), "the owner")
        self.assertIn(tid, self.ok("list", "--waiting").stdout)
        # a message that needs no answer does not
        self.ok("thread", "owner", tid, "looks right, ship it")
        self.ok("thread", "say", tid, "thank you; checks come next", "--fyi")
        self.assertNotIn("waiting", dict(self.fields(self.read(path))))
        self.ok("validate")

    def test_a_remark_leaves_an_open_question_in_the_inbox(self):
        tid, path = self.new()
        self.ok("ask", tid, "Which gold?", "--option", "warm", "--option", "cool")
        self.ok("thread", "iteration", tid, "both golds side by side")
        self.ok("thread", "owner", tid, "the warm one looks muddy at 1x")
        fields = dict(self.fields(self.read(path)))
        self.assertEqual(fields.get("waiting"), "the owner")
        self.ok("validate")

    def test_settle_takes_a_task_out_of_the_inbox(self):
        tid, path = self.new()
        self.ok("start", tid)
        self.fails("thread", "settle", tid, "nothing waits")
        self.ok("thread", "say", tid, "it is built")
        self.assertNotEqual(run(self.tasks, "thread", "settle", tid).returncode, 0)
        self.fails("thread", "settle", tid, "no question to take back", "--withdraw")
        self.assertIn(tid, self.ok("list", "--waiting").stdout)
        self.ok("thread", "settle", tid, "asked in T001\nsidebar and table together")
        text = self.read(path)
        self.assertNotIn("waiting", dict(self.fields(text)))
        self.assertNotIn(tid, self.ok("list", "--waiting").stdout)
        # why, in the thread and in the log, and no answer in the owner's name
        for part in text.split("## Log"):
            self.assertRegex(part, r"- \S+Z (agent, state: )?no answer needed: asked in T001\n  - sidebar and table together\n")
        self.assertNotIn("## Answer", text)
        self.assertNotIn(" owner: ", text)
        self.fails("thread", "say", tid, "a word", "--withdraw")
        self.ok("validate")

    def test_settle_leaves_an_open_question_unless_it_is_withdrawn(self):
        tid, path = self.new()
        self.ok("ask", tid, "Which gold?", "--option", "warm", "--option", "cool")
        self.fails("thread", "settle", tid, "it is built")
        self.assertEqual(dict(self.fields(self.read(path))).get("waiting"), "the owner")
        self.ok("thread", "settle", tid, "the word came another way", "--withdraw")
        text = self.read(path)
        for field in ("waiting", "blocked"):
            self.assertNotIn(field, dict(self.fields(text)))
        self.assertNotIn("## Choice", text)
        self.assertNotIn("## Answer", text)
        # the question's words stay in the log
        self.assertIn("asked: Which gold? (1: warm; 2: cool)", text)
        self.assertIn("question withdrawn: the word came another way", text.split("## Log")[1])
        self.ok("validate")
        # an answered one needs no withdrawing, and stays
        self.ok("ask", tid, "Which gold?", "--option", "warm", "--option", "cool")
        self.ok("answer", tid, "--option", "1")
        self.ok("thread", "iteration", tid, "warm it is")
        self.ok("thread", "settle", tid, "on main")
        self.assertIn("## Answer", self.read(path))
        self.ok("validate")

    def test_thread_wait(self):
        tid, path = self.new()
        # nothing from the owner: times out, exit 3, one line
        r = run(self.tasks, "thread", "wait", tid, "--timeout", "1")
        self.assertEqual(r.returncode, 3)
        self.assertEqual(r.stdout, "")
        # messages already there are printed at once, oldest first, and marked seen
        self.ok("thread", "say", tid, "the first look is up")
        self.ok("thread", "owner", tid, "first remark")
        self.ok("thread", "owner", tid, "second remark\non two lines")
        r = self.ok("thread", "wait", tid, "--timeout", "5")
        lines = r.stdout.splitlines()
        self.assertRegex(lines[0], r"Z owner: first remark$")
        self.assertRegex(lines[1], r"Z owner: second remark$")
        self.assertEqual(lines[2], "  on two lines")
        self.assertRegex(self.read(path), r"agent, state: seen\n")
        # seen: the next wait waits for a new message, written while it waits
        p = subprocess.Popen([sys.executable, TOOL, "--dir", self.tasks, "thread", "wait", tid, "--timeout", "20"],
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        time.sleep(1.5)
        self.assertIsNone(p.poll())
        self.ok("thread", "owner", tid, "third remark")
        out, err = p.communicate(timeout=10)
        self.assertEqual(p.returncode, 0, err)
        self.assertRegex(out.strip(), r"Z owner: third remark$")
        # --no-ack prints and posts nothing
        self.ok("thread", "owner", tid, "fourth")
        before = self.read(path)
        self.ok("thread", "wait", tid, "--no-ack", "--timeout", "5")
        self.assertEqual(self.read(path), before)

    def test_thread_wait_reads_past_a_partial_file(self):
        tid, path = self.new()
        self.ok("thread", "say", tid, "up")
        good = self.read(path)
        p = subprocess.Popen([sys.executable, TOOL, "--dir", self.tasks, "thread", "wait", tid, "--timeout", "20"],
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        time.sleep(1.2)
        # an editor caught halfway through writing in place: the block of fields cut, then whole
        with open(path, "w") as f:
            f.write(good[:20])
        time.sleep(1.5)
        self.assertIsNone(p.poll())
        with open(path, "w") as f:
            f.write(good + "- 2026-12-21T10:00Z owner: written by hand\n")
        out, err = p.communicate(timeout=10)
        self.assertEqual(p.returncode, 0, err)
        self.assertIn("owner: written by hand", out)

    def test_two_writers_in_the_thread_keep_every_entry_in_order(self):
        tid, path = self.new()
        self.ok("start", tid)
        def writer(who, n):
            for i in range(n):
                r = run(self.tasks, "thread", who, tid, f"{who} {i}")
                assert r.returncode == 0, r.stderr
        a = threading.Thread(target=writer, args=("owner", 8))
        b = threading.Thread(target=writer, args=("say", 8))
        a.start(); b.start(); a.join(); b.join()
        entries = [l for l in self.read(path).split("## Thread")[1].split("## Log")[0].splitlines() if l.startswith("- ")]
        self.assertEqual(len(entries), 16)
        owner = [l.rsplit(" ", 1)[1] for l in entries if " owner: " in l]
        agent = [l.rsplit(" ", 1)[1] for l in entries if " agent: " in l]
        self.assertEqual(owner, [str(i) for i in range(8)])
        self.assertEqual(agent, [str(i) for i in range(8)])
        self.ok("validate")


def ago(minutes):
    """A task file's time, `minutes` ago."""
    t = time.gmtime(time.time() - minutes * 60)
    return time.strftime("%Y-%m-%dT%H:%MZ", t)


class ListenTest(unittest.TestCase):
    """listen, inbox and status (T366): the board read without pipes, and a listener that wakes its
    caller once for each thing, whether or not it was running when the thing happened."""

    def setUp(self):
        self.dir = tempfile.mkdtemp(prefix="task-listen-")
        self.tasks = os.path.join(self.dir, "tasks")
        os.makedirs(self.tasks)
        with open(os.path.join(self.tasks, "areas.md"), "w") as f:
            f.write("# Areas\n\n- kit: Kit; coordinator: kit coordinator\n- os: OS; coordinator: os coordinator\n")
        self.procs = []

    def tearDown(self):
        for p in self.procs:
            if p.poll() is None:
                p.kill()
            p.communicate(timeout=5)
        shutil.rmtree(self.dir, ignore_errors=True)

    def ok(self, *args, env=None):
        r = run(self.tasks, *args, env=env)
        self.assertEqual(r.returncode, 0, f"{args}: {r.stderr}")
        return r

    def new(self, title, owner="kit agent", area="kit", env=None, *extra):
        return self.ok("new", title, "--owner", owner, "--area", area, "--goal", "g", *extra, env=env).stdout.split()[0]

    def put(self, num, title, owner="kit agent", status="in-progress", area="kit", log=(), fields="", body=""):
        """A task file written by hand, with log entries at chosen times."""
        name = os.path.join(self.tasks, f"T{num:03d}-hand.md")
        text = (f"---\nid: T{num:03d}\ntitle: {title}\nstatus: {status}\nowner: {owner}\narea: {area}\n"
                f"created: 2026-12-01\nupdated: {ago(0)}\n{fields}---\n\n## Goal\n\ng\n{body}")
        if log:
            text += "\n## Log\n\n" + "".join(f"- {at} {what}\n" for at, what in log)
        with open(name, "w") as f:
            f.write(text)
        return f"T{num:03d}", name

    def read(self, path):
        with open(path, encoding="utf-8") as f:
            return f.read()

    def listen(self, *args, timeout="0"):
        return run(self.tasks, "listen", *args, "--timeout", timeout)

    def lines(self, r):
        return r.stdout.splitlines()

    def start(self, *args):
        e = dict(os.environ)
        e.pop("TASKS_DIR", None)
        p = subprocess.Popen([sys.executable, TOOL, "--dir", self.tasks, "listen", *args],
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=e)
        self.procs.append(p)
        return p

    def finish(self, p, timeout=15):
        out, err = p.communicate(timeout=timeout)
        return p.returncode, out, err

    def until(self, cond, timeout=8):
        end = time.time() + timeout
        while time.time() < end:
            if cond():
                return True
            time.sleep(0.1)
        return False

    # ---- what a coordinator is told

    def test_an_owner_created_task_and_the_coordinators_own(self):
        a = self.new("From the app", owner="unassigned")
        r = self.listen("--as", "kit-coordinator", "--area", "kit")
        self.assertEqual(self.lines(r), [f"{a} new: From the app (unassigned, nobody has it yet)"])
        self.assertIn("first run for 'kit-coordinator'", r.stderr)
        self.assertEqual(self.lines(self.listen("--as", "kit-coordinator", "--area", "kit")), [])  # told once
        # the coordinator's own unassigned tasks: --as, or TASK_AS, and its listener is not told
        b = self.new("Queued by the coordinator", "unassigned", "kit", None, "--as", "kit-coordinator")
        c = self.new("Also queued", "unassigned", env={"TASK_AS": "Kit-Coordinator"})
        self.assertEqual(self.lines(self.listen("--as", "kit-coordinator", "--area", "kit")), [])
        # ... but another listener of the area is: a task someone else created is news to it
        self.assertEqual([l.split()[0] for l in self.lines(self.listen("--as", "apps-coordinator", "--area", "kit"))], [a, b, c])
        # assigned, then given back: news again
        self.ok("assign", a, "--owner", "kit agent")
        self.assertEqual(self.lines(self.listen("--as", "kit-coordinator", "--area", "kit")), [])
        self.ok("assign", a, "--owner", "unassigned")
        self.assertEqual(self.lines(self.listen("--as", "kit-coordinator", "--area", "kit")), [f"{a} new: From the app (unassigned, nobody has it yet)"])
        # another area's task is not this listener's
        self.new("An OS one", owner="unassigned", area="os")
        self.assertEqual(self.lines(self.listen("--as", "kit-coordinator", "--area", "kit")), [])
        # a name whose only record is a `new --as` still has its first run said
        d = self.new("Before any listen", "unassigned", "kit", None, "--as", "brand new")
        r = self.listen("--as", "brand new", "--area", "kit")
        self.assertNotIn(d, r.stdout)
        self.assertIn("first run for 'brand new'", r.stderr)

    def test_an_answer_while_nobody_listens_is_told_once_whatever_came_after(self):
        a = self.new("Rows")
        self.ok("ask", a, "How tall?", "--option", "24 pt", "--option", "28 pt")
        self.assertEqual(self.lines(self.listen("--as", "kit-coordinator", "--area", "kit")), [])  # waiting: nothing yet
        self.ok("answer", a, "--option", "2", "--text", "and check it at 2x")
        self.ok("log", a, "the agent acted on it")  # watch would have lost the answer here
        r = self.listen("--as", "kit-coordinator", "--area", "kit")
        self.assertEqual(self.lines(r), [f"{a} answered: Rows: option 2: 28 pt; and check it at 2x"])
        self.assertEqual(self.lines(self.listen("--as", "kit-coordinator", "--area", "kit")), [])
        # the agent on its own task is told too, apart
        self.assertEqual(self.lines(self.listen("--as", "rows agent", "--task", a)), [])  # first run: already acted on
        self.ok("ask", a, "And the gap?")
        self.ok("answer", a, "--text", "8 pt")
        self.assertEqual(self.lines(self.listen("--as", "rows agent", "--task", a)), [f"{a} answered: Rows: 8 pt"])
        self.assertEqual(self.lines(self.listen("--as", "kit-coordinator", "--area", "kit")), [f"{a} answered: Rows: 8 pt"])
        # a first run follows watch's rule: an answer nobody has acted on is told
        self.ok("log", a, "8 pt it is")
        b = self.new("Gaps")
        self.ok("ask", b, "Which?", "--option", "a", "--option", "b")
        self.ok("answer", b, "--option", "1")
        r = self.listen("--as", "fresh", "--area", "kit")
        self.assertEqual(self.lines(r), [f"{b} answered: Gaps: option 1: a"])
        self.assertRegex(r.stderr, r"first run for 'fresh': 1 task\(s\) in scope taken as already told, 1 reported")

    # A `git pull --rebase` in the main checkout puts the task files back to the pushed state for a
    # moment (it checks out origin/main, then picks the local commit), writing them in place. A
    # listener that reads then must not take the older file as news when the newer one comes back
    # (T366, seen 2026-12-22 at 00:23Z on T042 and T207).

    def test_an_answer_told_is_not_told_again_after_the_file_goes_back_in_time(self):
        a = self.new("Pin")
        self.ok("ask", a, "Move the pin?", "--option", "Yes", "--option", "Hold")
        path = self.ok("path", a).stdout.strip()
        before_answer = self.read(path)
        self.ok("answer", a, "--option", "1")
        self.assertEqual(self.lines(self.listen("--as", "k", "--area", "kit")), [f"{a} answered: Pin: option 1: Yes"])
        after_answer = self.read(path)
        with open(path, "w") as f:      # the rebase's checkout: the answer is not there
            f.write(before_answer)
        self.assertEqual(self.lines(self.listen("--as", "k", "--area", "kit")), [])
        with open(path, "w") as f:      # the pick: it is back
            f.write(after_answer)
        self.ok("log", a, "moving the pin")
        self.assertEqual(self.lines(self.listen("--as", "k", "--area", "kit")), [])
        self.assertEqual(self.lines(self.listen("--as", "k", "--area", "kit")), [])

    def test_an_ask_that_replaces_an_answered_question_does_not_bring_the_old_answer_back(self):
        a = self.new("Selection")
        self.ok("ask", a, "Round where?", "--option", "Ends", "--option", "Every line")
        self.ok("answer", a, "--text", "Round only at first and last line.")
        self.ok("log", a, "built it")   # acted on long ago
        self.assertEqual(self.lines(self.listen("--as", "k", "--area", "kit")), [])
        path = self.ok("path", a).stdout.strip()
        old = self.read(path)
        self.ok("ask", a, "Right as it is?", "--option", "Yes", "--option", "Change something")
        self.assertEqual(self.lines(self.listen("--as", "k", "--area", "kit")), [])
        asked = self.read(path)
        with open(path, "w") as f:      # the rebase's checkout: the old question and its answer
            f.write(old)
        self.assertEqual(self.lines(self.listen("--as", "k", "--area", "kit")), [])
        with open(path, "w") as f:
            f.write(asked)
        self.assertEqual(self.lines(self.listen("--as", "k", "--area", "kit")), [])
        self.ok("answer", a, "--option", "1")   # the new answer is news, once
        self.assertEqual(self.lines(self.listen("--as", "k", "--area", "kit")), [f"{a} answered: Selection: option 1: Yes"])
        self.assertEqual(self.lines(self.listen("--as", "k", "--area", "kit")), [])

    def test_nothing_is_told_twice_when_files_go_back_in_time(self):
        # new: assigned since the push; the older file shows it unassigned
        a = self.new("Given out", owner="unassigned")
        pa = self.ok("path", a).stdout.strip()
        unassigned = self.read(pa)
        self.assertEqual(len(self.lines(self.listen("--as", "k", "--area", "kit"))), 1)
        self.ok("assign", a, "--owner", "kit agent")
        # done: marked done since the push
        b = self.new("Finished")
        pb = self.ok("path", b).stdout.strip()
        open_b = self.read(pb)
        self.assertEqual(self.lines(self.listen("--as", "agent", "--task", b, "--quiet-after", "0")), [])
        self.ok("done", b, "--by", "coordinator")
        self.assertEqual(self.lines(self.listen("--as", "agent", "--task", b)), [f"{b} done: Finished"])
        # quiet: an entry since the push; the older file shows the task silent for hours
        c, pc = self.put(30, "Working", log=[(ago(300), "started")])
        silent = self.read(pc)
        with open(pc, "a") as f:
            f.write(f"- {ago(1)} built it\n")
        # unread: the agent's 'seen' since the push; the older file shows the owner's message alone
        d, pd = self.put(31, "Round", log=[(ago(2), "started")],
                         body=f"\n## Thread\n\n- {ago(40)} agent, iteration 1: rounder\n- {ago(30)} owner: rounder still\n")
        alone = self.read(pd)
        self.ok("thread", "state", d, "seen")
        k = ["--as", "k", "--area", "kit"]
        self.assertEqual(self.lines(self.listen(*k)), [])
        news = {p: self.read(p) for p in (pa, pc, pd)}
        for p, older in ((pa, unassigned), (pc, silent), (pd, alone)):
            with open(p, "w") as f:
                f.write(older)
        with open(pb, "w") as f:
            f.write(open_b)
        self.assertEqual(self.lines(self.listen(*k)), [])
        self.assertEqual(self.lines(self.listen("--as", "agent", "--task", b)), [])
        for p, newer in news.items():
            with open(p, "w") as f:
                f.write(newer)
        self.assertEqual(self.lines(self.listen(*k)), [])
        # a task really given back is news again
        self.ok("assign", a, "--owner", "unassigned")
        self.assertEqual(self.lines(self.listen(*k)), [f"{a} new: Given out (unassigned, nobody has it yet)"])

    def test_a_thread_message_for_the_agent_and_unread_for_the_coordinator(self):
        a = self.new("Lock screen")
        self.ok("start", a)
        self.ok("thread", "iteration", a, "the gold is warmer")
        self.ok("thread", "owner", a, "less saturated\nand the clock lower")
        path = self.ok("path", a).stdout.strip()
        before = self.read(path)
        r = self.listen("--as", "lock agent", "--task", a)
        self.assertEqual(self.lines(r), [f"{a} thread: owner: less saturated", "  and the clock lower"])
        self.assertEqual(self.read(path), before)  # the listener writes nothing
        self.assertEqual(self.lines(self.listen("--as", "lock agent", "--task", a)), [])
        self.ok("thread", "owner", a, "and a bit bigger")
        self.assertEqual(self.lines(self.listen("--as", "lock agent", "--task", a)), [f"{a} thread: owner: and a bit bigger"])
        # the coordinator hears of a thread message only when no agent entry follows it in time
        b, _ = self.put(50, "Pills", body=f"\n## Thread\n\n- {ago(30)} agent, iteration 1: rounder\n- {ago(20)} owner: rounder still\n",
                        log=[(ago(31), "started")])
        r = self.listen("--as", "kit-coordinator", "--area", "kit", "--quiet-after", "0")
        self.assertEqual(len(self.lines(r)), 1, r.stdout)
        self.assertRegex(r.stdout, rf"^{b} unread: Pills: the owner wrote in the thread 2[01]m ago and no agent entry has followed\n$")
        self.assertEqual(self.lines(self.listen("--as", "kit-coordinator", "--area", "kit", "--quiet-after", "0")), [])
        r = self.listen("--as", "kit-coordinator", "--area", "kit", "--quiet-after", "0", "--unread-after", "30")
        self.assertEqual(self.lines(r), [])

    def test_a_quiet_agent(self):
        last = ago(101)
        a, _ = self.put(10, "Busy", log=[(ago(120), "started"), (last, "built it")])
        self.put(11, "Fresh", log=[(ago(5), "started")])
        self.put(12, "Blocked", fields="blocked: a run\n", log=[(ago(300), "blocked: a run")])
        self.put(13, "The coordinator's", owner="kit coordinator", log=[(ago(300), "started")])
        self.put(14, "Long gone", log=[(ago(4 * 24 * 60), "started")])  # abandoned: status, not a ring
        self.put(15, "Queued", status="queued", log=[(ago(300), "created")])
        self.put(16, "Mac's", owner="mac-coordinator", log=[(ago(300), "started")])
        self.put(17, "Waiting on the owner", fields="waiting: the owner\n", log=[(ago(300), "asked: x")])
        r = self.listen("--as", "kit-coordinator", "--area", "kit")
        self.assertEqual(len(self.lines(r)), 1, r.stdout)
        self.assertRegex(r.stdout, rf"^{a} quiet: Busy: kit agent, no entry for 1h4[12]m \(last {last}\)\n$")
        self.assertEqual(self.lines(self.listen("--as", "kit-coordinator", "--area", "kit")), [])  # once a spell
        self.ok("log", a, "still building")  # a new spell starts: nothing until it is quiet again
        self.assertEqual(self.lines(self.listen("--as", "kit-coordinator", "--area", "kit")), [])
        self.assertEqual(self.lines(self.listen("--as", "kit-coordinator", "--area", "kit", "--quiet-after", "0")), [])
        # a task named with --task: whatever its owner, at its own limit
        r = self.listen("--as", "os-coordinator", "--task", "T013:200", "--task", "T016:400", "--task", "T011")
        self.assertEqual([l.split(" ", 2)[:2] for l in self.lines(r)], [["T013", "quiet:"]])
        r = self.listen("--as", "os-coordinator", "--task", "T011:4")
        self.assertEqual([l.split(" ", 2)[:2] for l in self.lines(r)], [["T011", "quiet:"]])

    def test_done_is_told_to_the_agent(self):
        a = self.new("Short one")
        self.assertEqual(self.lines(self.listen("--as", "agent", "--task", a, "--quiet-after", "0")), [])
        self.ok("done", a, "--by", "coordinator")
        self.assertEqual(self.lines(self.listen("--as", "agent", "--task", a)), [f"{a} done: Short one"])
        self.assertEqual(self.lines(self.listen("--as", "agent", "--task", a)), [])

    def test_json_timeout_and_refusals(self):
        a = self.new("From the app", owner="unassigned")
        import json
        r = self.listen("--as", "k", "--area", "kit", "--json")
        e = json.loads(r.stdout)
        self.assertEqual((e["id"], e["kind"], e["title"], e["area"], e["owner"]), (a, "new", "From the app", "kit", "unassigned"))
        t0 = time.time()
        r = self.listen("--as", "k", "--area", "kit", timeout="2")
        self.assertEqual((r.returncode, r.stdout), (0, ""))
        self.assertIn("nothing for 'k' in 2 s", r.stderr)
        self.assertGreaterEqual(time.time() - t0, 1.5)
        for bad in (["--as", "k"], ["--area", "kit"], ["--as", "k", "--area", "nope"], ["--as", "k", "--task", "T999"],
                    ["--as", "k", "--task", "T001:x"]):
            r = self.listen(*bad)
            self.assertEqual(r.returncode, 1, bad)
            self.assertEqual(len(r.stderr.strip().splitlines()), 1, r.stderr)

    # ---- running listeners

    def test_a_running_listener_wakes_and_two_names_each_get_it(self):
        self.new("Already there", owner="unassigned")
        for name in ("one", "two"):
            self.listen("--as", name, "--area", "kit")  # told what is already there
        p1 = self.start("--as", "one", "--area", "kit")
        p2 = self.start("--as", "two", "--area", "kit")
        time.sleep(1.5)
        self.assertIsNone(p1.poll())
        self.assertIsNone(p2.poll())
        who = self.ok("listen", "--who").stdout
        self.assertRegex(who, r"one  area kit  listening since \S+ \(pid \d+\)")
        self.assertRegex(who, r"two  area kit  listening since")
        a = self.new("While they listen", owner="unassigned")
        for p in (p1, p2):
            code, out, _ = self.finish(p)
            self.assertEqual((code, out), (0, f"{a} new: While they listen (unassigned, nobody has it yet)\n"))
        who = self.ok("listen", "--who").stdout
        self.assertRegex(who, r"one  area kit  not listening: exited \S+ \(told 1 event\(s\)\)")
        self.assertEqual(self.lines(self.listen("--as", "one", "--area", "kit")), [])

    def test_a_finished_task_reopened_under_a_running_listener(self):
        # A listener keeps the fields alone of a finished task (T2010); what is told after the task
        # is open again is in its text.
        a = self.new("Rows")
        self.ok("ask", a, "How tall?")
        self.ok("answer", a, "--text", "24 pt")
        self.ok("log", a, "24 pt it is")
        self.ok("done", a, "--by", "coordinator")
        for scope in (["--area", "kit"], ["--task", a], ["--area", "kit", "--task", a]):
            name = " ".join(scope)
            self.listen("--as", name, *scope)
            p = self.start("--as", name, *scope)
            time.sleep(1.5)
            self.assertIsNone(p.poll(), name)
            self.ok("start", a)
            time.sleep(1.5)
            self.assertIsNone(p.poll(), name)  # the answer given before is not news
            self.ok("ask", a, f"And now, {name}?")
            self.ok("answer", a, "--text", f"28 pt, {name}")
            code, out, _ = self.finish(p)
            self.assertEqual((code, out), (0, f"{a} answered: Rows: 28 pt, {name}\n"))
            self.ok("done", a, "--by", "coordinator")

    def test_a_second_listener_under_one_name_replaces_the_first(self):
        p1 = self.start("--as", "same", "--area", "kit")
        time.sleep(1.2)
        # a check with --timeout 0 replaces nothing
        self.listen("--as", "same", "--area", "kit")
        time.sleep(1.5)
        self.assertIsNone(p1.poll())
        p2 = self.start("--as", "same", "--area", "kit")
        code, out, err = self.finish(p1)
        self.assertEqual((code, out), (1, ""))
        self.assertIn("a newer listener for 'same' replaced this one", err)
        self.assertIsNone(p2.poll())
        p2.kill()
        p2.communicate(timeout=5)
        self.assertRegex(self.ok("listen", "--who").stdout, r"same  area kit  dead: pid \d+ is gone")

    def test_a_file_caught_half_written(self):
        p = self.start("--as", "k", "--area", "kit")
        time.sleep(1.2)
        half = os.path.join(self.tasks, "T090-half.md")
        whole = ("---\nid: T090\ntitle: Written in two goes\nstatus: queued\nowner: unassigned\narea: kit\n"
                 "created: 2026-12-01\nupdated: 2026-12-01T10:00Z\n---\n\n## Goal\n\ng\n")
        with open(half, "w") as fh:
            fh.write(whole[:30])
        time.sleep(1.5)
        self.assertIsNone(p.poll())
        with open(half, "w") as fh:
            fh.write(whole)
        code, out, err = self.finish(p)
        self.assertEqual((code, out), (0, "T090 new: Written in two goes (unassigned, nobody has it yet)\n"), err)

    def test_a_listener_of_named_tasks_reads_no_other_file(self):
        a, b = self.new("Rows"), self.new("Bars")
        # Whoever opens this one stands still: nobody writes to the pipe.
        os.mkfifo(os.path.join(self.tasks, "T900-other.md"))
        p = self.start("--as", "rows agent", "--task", a, "--task", f"{b}:90")
        self.assertTrue(self.until(lambda: f"task {a}" in self.ok("listen", "--who").stdout))
        path = self.ok("path", b).stdout.strip()
        os.rename(path, os.path.join(self.tasks, f"{b}-bars-renamed.md"))
        time.sleep(1.5)
        self.assertIsNone(p.poll())
        self.ok("done", b, "--by", "coordinator")
        code, out, _ = self.finish(p)
        self.assertEqual((code, out), (0, f"{b} done: Bars\n"))
        # with an area beside the task the whole board is read, so a new task is news
        os.unlink(os.path.join(self.tasks, "T900-other.md"))
        p = self.start("--as", "kit coordinator", "--task", a, "--area", "kit")
        self.assertTrue(self.until(lambda: "area kit, task " + a in self.ok("listen", "--who").stdout))
        time.sleep(1.5)
        c = self.new("Lists", owner="unassigned")
        self.assertEqual(self.finish(p)[1], f"{c} new: Lists (unassigned, nobody has it yet)\n")

    def test_an_event_while_nobody_listens_is_told_at_the_next_run_once(self):
        self.listen("--as", "k", "--area", "kit")
        p = self.start("--as", "k", "--area", "kit")
        time.sleep(1.2)
        p.terminate()  # the harness stopped it
        self.finish(p)
        self.assertRegex(self.ok("listen", "--who").stdout, r"k  area kit  not listening: exited \S+ \(stopped\)")
        a = self.new("While nobody listens", owner="unassigned")
        p = self.start("--as", "k", "--area", "kit")
        code, out, _ = self.finish(p)
        self.assertEqual((code, out), (0, f"{a} new: While nobody listens (unassigned, nobody has it yet)\n"))
        p = self.start("--as", "k", "--area", "kit", "--timeout", "2")
        self.assertEqual(self.finish(p)[:2], (0, ""))

    # ---- what waits for another task (T2640)

    def test_a_task_that_is_done_is_told_to_whoever_names_it(self):
        self.put(44, "First", status="in-progress")
        self.put(46, "Second", status="queued")
        self.put(55, "Waiter", status="queued", fields="blocked: after T044 and T046, see kit/T099-branch\n")
        args = ("--as", "k", "--area", "kit")
        self.assertEqual(self.lines(self.listen(*args)), [])
        self.put(44, "First", status="done")
        self.assertEqual(self.lines(self.listen(*args)),
                         ["T055 waited: Waiter: T044 done; still not done: T046"])
        self.assertEqual(self.lines(self.listen(*args)), [])
        # reopened and closed again (or put back by a pull): told once
        self.put(44, "First", status="in-progress")
        self.assertEqual(self.lines(self.listen(*args)), [])
        self.put(44, "First", status="done")
        self.assertEqual(self.lines(self.listen(*args)), [])
        p = self.start(*args)
        self.assertTrue(self.until(lambda: "listening since" in self.ok("listen", "--who").stdout))
        time.sleep(1.2)
        self.ok("done", "T046", "closed", "--by", "coordinator")
        code, out, _ = self.finish(p)
        self.assertEqual((code, out), (0, "T055 waited: Waiter: T046 done; nothing else it names is open\n"))

    def test_what_was_closed_before_the_first_listener_is_one_line(self):
        import json
        self.put(1, "Closed", status="done")
        self.put(2, "Also closed", status="done", area="os")
        self.put(3, "Open")
        self.put(10, "Waits for closed", fields="blocked: after T001\n")
        self.put(11, "For two closed", status="queued", fields="blocked: T001, then T002 (D001, Q002)\n")
        self.put(12, "Still waits", fields="blocked: T001 and T003\n")
        self.put(13, "Words only", fields="blocked: the owner's look at t001\n")
        self.put(14, "Itself and its parent", fields="parent: T001\nblocked: T014 closes with T001\n")
        self.put(15, "No such task", fields="blocked: T999\n")
        args = ("--as", "k", "--area", "kit")
        r = self.listen(*args)
        self.assertEqual(self.lines(r), ["waited: 2 open task(s) wait only for closed ones: T010 T011"])
        self.assertEqual(self.lines(self.listen(*args)), [])
        # a later block that names a task closed long ago is no news
        self.put(16, "Blocked later", fields="blocked: T002\n")
        self.assertEqual(self.lines(self.listen(*args)), [])
        rows = [json.loads(l) for l in self.lines(self.listen("--as", "other", "--area", "kit", "--json"))]
        self.assertEqual([(e["kind"], e["ids"]) for e in rows], [("waited", ["T010", "T011", "T016"])])

    def test_an_agent_hears_when_what_its_task_names_is_done(self):
        self.put(44, "First")
        a, _ = self.put(55, "Mine", fields="blocked: after T044\n")
        os.mkfifo(os.path.join(self.tasks, "T900-other.md"))  # never opened
        p = self.start("--as", "a", "--task", a)
        self.assertTrue(self.until(lambda: f"task {a}" in self.ok("listen", "--who").stdout))
        time.sleep(1.2)
        self.assertIsNone(p.poll())
        self.ok("done", "T044", "closed", "--by", "coordinator")
        code, out, _ = self.finish(p)
        self.assertEqual((code, out), (0, f"{a} waited: Mine: T044 done; nothing else it names is open\n"))

    def test_status_lists_the_tasks_whose_reason_to_wait_is_gone(self):
        self.put(1, "Closed", status="done")
        self.put(3, "Open")
        self.put(10, "Waits for closed", status="queued", fields="blocked: after T001\n")
        self.put(11, "Still waits", fields="blocked: T001 and T003\n")
        self.put(12, "Its parent alone", fields="parent: T001\nblocked: T001\n")
        self.put(13, "Words only", fields="blocked: the owner\n")
        self.put(14, "OS waits", area="os", owner="os agent", fields="blocked: T001\n")
        self.put(15, "Done itself", status="done", fields="blocked: T001\n")
        out = self.ok("status", "--area", "kit").stdout
        table, _, gone = out.partition("\ntheir reason to wait is gone:\n")
        self.assertEqual([l.split()[0] for l in table.splitlines()], ["T003", "T011", "T012", "T013"])
        self.assertEqual(gone, "T010  kit agent  queued  waited for T001  Waits for closed\n")
        out = self.ok("status", "--stale").stdout
        self.assertIn("T014  os agent   in-progress  waited for T001  OS waits\n", out)
        self.assertNotIn("gone", self.ok("status", "--owner", "nobody").stdout)

    # ---- the read commands

    def test_inbox_and_status(self):
        import json
        a = self.new("Rows")
        self.ok("ask", a, "How tall?", "--option", "24 pt", "--option", "28 pt", "--lean", "2")
        self.new("OS question", area="os")
        b, _ = self.put(20, "All ticked", log=[(ago(10), "started")],
                        body="\n## Done when\n\n- [x] one\n- [x] two\n")
        c, _ = self.put(21, "Last open", log=[(ago(130), "started")],
                        body="\n## Done when\n\n- [x] one\n- [ ] landed on main\n")
        self.put(22, "Coordinator's", owner="kit coordinator", log=[(ago(5), "started")],
                 body="\n## Done when\n\n- [ ] one\n- [ ] two\n")
        rows = json.loads(self.ok("inbox", "--area", "kit", "--json").stdout)
        self.assertEqual([(r["id"], r["question"], r["options"], r["lean"]) for r in rows], [(a, "How tall?", ["24 pt", "28 pt"], 2)])
        self.assertEqual(self.ok("inbox", "--area", "os").stdout, "")
        self.assertRegex(self.ok("inbox").stdout, rf"^{a}  kit  \S+  Rows: How tall\?\n$")
        self.assertEqual(self.ok("inbox").stdout, self.ok("list", "--waiting").stdout)
        s = {r["id"]: r for r in json.loads(self.ok("status", "--area", "kit", "--json").stdout)}
        self.assertEqual(sorted(s), [b, c, "T022"])  # in progress only (Rows is queued)
        self.assertEqual(s[b]["flags"], ["all checked"])
        self.assertEqual(s[c]["flags"], ["quiet", "only the last item open"])
        self.assertEqual(s[c]["items"], {"checked": 1, "total": 2, "open": [2]})
        self.assertIn(s[c]["minutes_since"], (130, 131))
        self.assertEqual(s["T022"]["flags"], [])
        self.ok("start", a)
        s = {r["id"]: r for r in json.loads(self.ok("status", "--json").stdout)}
        self.assertEqual((s[a]["turn"], s[a]["flags"]), ("owner", ["blocked", "owner's turn"]))
        stale = self.ok("status", "--area", "kit", "--stale").stdout.splitlines()
        self.assertEqual([l.split()[0] for l in stale], [b, c])
        self.assertRegex(stale[1], r"^T021  kit agent  items 1/2  last entry 2h1[01]m ago  quiet; only the last item open  Last open$")
        self.assertEqual([r["id"] for r in json.loads(self.ok("status", "--owner", "Kit Coordinator", "--json").stdout)], ["T022"])


class PriorityTest(unittest.TestCase):
    """priority (T2285): the lead coordinator's flag for a task on the critical path."""

    setUp, tearDown = TaskToolTest.setUp, TaskToolTest.tearDown
    ok, fails, new, read, fields = (TaskToolTest.ok, TaskToolTest.fails, TaskToolTest.new,
                                    TaskToolTest.read, TaskToolTest.fields)
    LEAD = ("--by", "lead-coordinator")

    def test_only_the_lead_coordinator_sets_and_clears_it(self):
        tid, path = self.new()
        before = self.read(path)
        for by in ((), ("--by", "coordinator"), ("--by", "kit-coordinator")):
            r = self.fails("priority", tid, *by)
            self.assertIn("ask lead-coordinator", r.stderr)
            self.fails("priority", tid, "--clear", *by)
        self.assertEqual(self.read(path), before)
        self.assertEqual(self.ok("priority", tid, "--clear", *self.LEAD).stdout, f"{tid} has no priority; nothing written\n")
        self.assertEqual(self.read(path), before)
        self.assertEqual(self.ok("priority", tid, *self.LEAD).stdout, f"{tid} priority high\n")
        text = self.read(path)
        self.assertEqual(self.fields(text)[-1], ("priority", "high"))
        self.assertRegex(text, r"\n- \d{4}-\d\d-\d\dT\d\d:\d\dZ priority: high\n")
        self.assertEqual(self.ok("priority", tid, *self.LEAD).stdout, f"{tid} already has priority; nothing written\n")
        self.assertEqual(self.read(path), text)
        self.assertEqual(self.ok("priority", tid, "--clear", *self.LEAD).stdout, f"{tid} priority cleared\n")
        text = self.read(path)
        self.assertNotIn("priority", dict(self.fields(text)))
        self.assertIn(" priority: cleared\n", text)

    def test_every_other_write_keeps_the_field_last(self):
        tid, path = self.new("Rows", "--done-when", "one")
        self.ok("priority", tid, *self.LEAD)
        self.ok("start", tid, "--owner", "kit agent")
        self.ok("block", tid, "waiting for a run")
        self.ok("ask", tid, "How tall?")
        self.ok("preview", tid, "--branch", "kit/rows", "--entry", "Rows")
        self.assertEqual(self.fields(self.read(path))[-1], ("priority", "high"))
        self.ok("validate")
        self.ok("answer", tid, "--text", "28 pt")
        self.ok("check", tid, "1")
        self.ok("done", tid, "Built.", "--by", "coordinator")
        self.assertEqual(self.fields(self.read(path))[-1], ("priority", "high"))
        self.ok("validate")

    def test_validate_refuses_another_value(self):
        tid, path = self.new()
        self.ok("priority", tid, *self.LEAD)
        for bad in ("low", ""):
            text = re.sub(r"\npriority:.*\n", f"\npriority: {bad}\n", self.read(path))
            with open(path, "w", encoding="utf-8") as f:
                f.write(text)
            r = run(self.tasks, "validate")
            self.assertNotEqual(r.returncode, 0)
            self.assertIn(f"priority '{bad}' is not 'high'", r.stdout + r.stderr)

    def test_the_inbox_and_the_list_put_it_first(self):
        ids = [self.new(title)[0] for title in ("A", "B", "C", "D", "E")]
        for tid in ids:
            self.ok("ask", tid, "Which?")
        normal = [r["id"] for r in json.loads(self.ok("inbox", "--json").stdout)]
        self.assertEqual(normal, ids)
        for tid in (ids[3], ids[1], ids[4]):
            self.ok("priority", tid, *self.LEAD)
        self.ok("done", ids[4], "--by", "coordinator")  # done: with the others again
        rows = json.loads(self.ok("inbox", "--json").stdout)
        self.assertEqual([(r["id"], r["priority"]) for r in rows],
                         [(ids[1], "high"), (ids[3], "high"), (ids[0], None), (ids[2], None)])
        self.assertRegex(self.ok("inbox").stdout.splitlines()[0], rf"^{ids[1]}  kit  \S+  \(priority\) B: Which\?$")
        self.assertEqual(self.ok("inbox").stdout, self.ok("list", "--waiting").stdout)
        lines = self.ok("list").stdout.splitlines()
        self.assertEqual([l.split()[0] for l in lines], [ids[1], ids[3], ids[0], ids[2], ids[4]])
        self.assertTrue(lines[0].endswith("  (priority) B"), lines[0])
        self.assertTrue(lines[4].endswith("  E"), lines[4])

    def test_the_flag_is_not_work_nor_an_answer_seen(self):
        tid, path = self.new()
        self.ok("start", tid)
        with open(path, encoding="utf-8") as f:
            text = f.read()
        text = re.sub(r"\n- \S+ started\n", "\n- 2026-01-01T00:00Z answered: 28 pt\n", text)
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)
        self.ok("priority", tid, *self.LEAD)
        row = json.loads(self.ok("status", "--json").stdout)[0]
        self.assertEqual(row["last_activity"], "2026-01-01T00:00Z")
        self.assertEqual(self.ok("watch", "--area", "kit", "--once").stdout.split()[:2], [tid, "answered"])


class DayTest(unittest.TestCase):
    """day (T447): the facts of a local calendar day for a coordinator's report, the board's UTC
    stamps converted to the machine's zone (TZ in these tests)."""

    PACIFIC = {"TZ": "America/Los_Angeles"}   # UTC-8 in December: 2026-12-21 is 08:00Z to 08:00Z the next day

    def setUp(self):
        self.dir = tempfile.mkdtemp(prefix="task-day-")
        self.tasks = os.path.join(self.dir, "tasks")
        os.makedirs(self.tasks)
        with open(os.path.join(self.tasks, "areas.md"), "w") as f:
            f.write("# Areas\n\n- kit: Kit; coordinator: kit coordinator\n- os: OS; coordinator: os coordinator\n")

    def tearDown(self):
        shutil.rmtree(self.dir, ignore_errors=True)

    def put(self, num, title, created, updated, status="in-progress", area="kit", fields="", body=""):
        with open(os.path.join(self.tasks, f"T{num:03d}-day.md"), "w") as f:
            f.write(f"---\nid: T{num:03d}\ntitle: {title}\nstatus: {status}\nowner: kit agent\narea: {area}\n"
                    f"created: {created}\nupdated: {updated}\n{fields}---\n\n## Goal\n\ng\n{body}")

    def day(self, *args, env=PACIFIC):
        r = run(self.tasks, "day", *args, env=env)
        self.assertEqual(r.returncode, 0, f"{args}: {r.stderr}")
        return r.stdout

    def board(self):
        # Created on the local day: its first stamp of the created date is 09:00Z (01:00 there).
        self.put(1, "Made in the morning", "2026-12-21", "2026-12-21T09:00Z", status="queued")
        # Created at 05:00Z on the 21st: the 20th there.
        self.put(2, "Made the evening before", "2026-12-21", "2026-12-21T06:00Z",
                 body="\n## Log\n\n- 2026-12-21T05:00Z started\n- 2026-12-21T07:59Z the last entry of the 20th there\n")
        # Created at 03:00Z on the 22nd: still the 21st there. Done that evening, 23:30 there.
        self.put(3, "Made and done in the evening", "2026-12-22", "2026-12-22T07:30Z", status="done",
                 body="\n## Log\n\n- 2026-12-22T03:00Z started\n- 2026-12-22T04:10Z measured: 2 pt\n"
                      "  - at scale 1 and 2\n  - in light and dark\n- 2026-12-22T07:30Z done\n\n"
                      "## Result\n\nThe bar sits 2 pt inside the edge.\n\nA second paragraph.\n")
        # Done the next morning there (08:30Z on the 22nd): not done that day.
        self.put(4, "Done the next day", "2026-12-10", "2026-12-22T08:30Z", status="done",
                 body="\n## Log\n\n- 2026-12-21T12:00Z a note of the day\n- 2026-12-22T08:30Z done\n\n## Result\n\nLater.\n")
        # The owner answered and wrote in a thread that day; it waits on the owner again now.
        self.put(5, "Rows", "2026-12-10", "2026-12-21T20:00Z", status="queued", fields="waiting: the owner\n",
                 body="\n## Choice\n\nHow tall?\n\n1. 24 pt\n2. 28 pt\n\n## Answer\n\n"
                      "- 2026-12-20T10:00Z option 1: 24 pt\n- 2026-12-21T18:00Z option 2: 28 pt; and at 2x\n\n"
                      "## Thread\n\n- 2026-12-21T19:00Z agent, iteration 1: rows at 28 pt\n"
                      "- 2026-12-21T19:30Z owner: a bit less padding\n  - at the top only\n"
                      "- 2026-12-21T20:00Z agent, iteration 2: less padding at the top\n")
        # Another area's task, busy that day.
        self.put(6, "An OS task", "2026-12-21", "2026-12-21T10:00Z", area="os",
                 body="\n## Log\n\n- 2026-12-21T10:00Z started\n")

    def test_the_facts_of_a_local_day(self):
        self.board()
        f = json.loads(self.day("--area", "kit", "--date", "2026-12-21", "--json"))
        self.assertEqual((f["day"], f["from"], f["to"]), ("2026-12-21", "2026-12-21T08:00Z", "2026-12-22T08:00Z"))
        self.assertEqual([r["id"] for r in f["created"]], ["T001", "T003"])
        self.assertEqual([(r["id"], r["at"], r["result"]) for r in f["done"]],
                         [("T003", "2026-12-22T07:30Z", "The bar sits 2 pt inside the edge.")])
        log = {r["id"]: [(e["at"], e["text"], e["more"]) for e in r["entries"]] for r in f["log"]}
        self.assertEqual(sorted(log), ["T003", "T004"])
        self.assertEqual(log["T003"], [("2026-12-22T03:00Z", "started", []),
                                       ("2026-12-22T04:10Z", "measured: 2 pt", ["at scale 1 and 2", "in light and dark"]),
                                       ("2026-12-22T07:30Z", "done", [])])
        self.assertEqual(log["T004"], [("2026-12-21T12:00Z", "a note of the day", [])])
        self.assertEqual([(r["id"], r["text"]) for r in f["answers"]], [("T005", "option 2: 28 pt; and at 2x")])
        self.assertEqual([(r["id"], r["text"], r["more"]) for r in f["thread"]], [("T005", "a bit less padding", ["at the top only"])])
        self.assertEqual([r["id"] for r in f["waiting"]], ["T005"])
        # Every area: the OS task too.
        f = json.loads(self.day("--date", "2026-12-21", "--json"))
        self.assertEqual([r["id"] for r in f["created"]], ["T001", "T003", "T006"])

    def test_the_day_is_the_machines(self):
        self.board()
        # In Tokyo (UTC+9) the 21st is 2026-12-20T15:00Z to 2026-12-21T15:00Z.
        f = json.loads(self.day("--area", "kit", "--date", "2026-12-21", "--json", env={"TZ": "Asia/Tokyo"}))
        self.assertEqual((f["from"], f["to"]), ("2026-12-20T15:00Z", "2026-12-21T15:00Z"))
        self.assertEqual([r["id"] for r in f["created"]], ["T001", "T002"])
        self.assertEqual(f["done"], [])
        self.assertEqual([r["id"] for r in f["log"]], ["T002", "T004"])

    def test_text_times_are_local(self):
        self.board()
        out = self.day("--area", "kit", "--date", "2026-12-21")
        self.assertTrue(out.startswith("2026-12-21 on this machine (UTC-08:00: 2026-12-21T08:00Z to 2026-12-22T08:00Z), area kit\n"), out)
        self.assertIn("\nDone (1)\n  T003  23:30  Made and done in the evening\n      The bar sits 2 pt inside the edge.\n", out)
        self.assertIn("    20:10  measured: 2 pt\n           - at scale 1 and 2\n", out)
        self.assertIn("\nThe owner's answers (1)\n  T005  10:00  Rows: option 2: 28 pt; and at 2x\n", out)
        self.assertIn("\nWaiting on the owner now (1)\n  T005  since 2026-12-21T20:00Z  Rows: How tall?\n", out)

    def test_refusals(self):
        for args in (["--date", "2026-02-30"], ["--date", "yesterday"], ["--area", "nope"]):
            r = run(self.tasks, "day", *args, env=self.PACIFIC)
            self.assertEqual(r.returncode, 1, args)
            self.assertEqual(r.stdout, "")
            self.assertEqual(len(r.stderr.strip().splitlines()), 1, r.stderr)


if __name__ == "__main__":
    unittest.main(verbosity=1)
