#!/usr/bin/env python3
"""Tests for tools/folders. Run: python3 tools/folders_test.py (standard library only).

Every test makes a repository of its own under build/folders-test/, with a bare origin, and a
stand-in for agentcom on PATH. lsof and git are the real ones.
"""

import json
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import time
import unittest

HERE = os.path.dirname(os.path.realpath(__file__))
TOOL = os.path.join(HERE, "folders")
SCRATCH = os.path.join(os.path.dirname(HERE), "build", "folders-test")


class FoldersTest(unittest.TestCase):
    def setUp(self):
        os.makedirs(SCRATCH, exist_ok=True)
        self.dir = tempfile.mkdtemp(dir=SCRATCH)
        self.main = os.path.join(self.dir, "main")
        bin_dir = os.path.join(self.dir, "bin")
        os.makedirs(bin_dir)
        self.agents = os.path.join(self.dir, "agents.json")
        self.put(self.agents, "[]")
        self.put(os.path.join(bin_dir, "agentcom"), f"#!/bin/sh\ncat '{self.agents}'\n")
        os.chmod(os.path.join(bin_dir, "agentcom"), 0o755)
        self.env = dict(os.environ, PATH=bin_dir + os.pathsep + os.environ["PATH"],
                        GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_SYSTEM="/dev/null",
                        GIT_AUTHOR_NAME="a", GIT_AUTHOR_EMAIL="a@example.invalid",
                        GIT_COMMITTER_NAME="a", GIT_COMMITTER_EMAIL="a@example.invalid")
        self.git(self.dir, "init", "-q", "--bare", "-b", "main", "origin.git")
        self.git(self.dir, "init", "-q", "-b", "main", "main")
        self.put(os.path.join(self.main, ".gitignore"), "build/\nnode_modules/\ntarget/\n.env\n.claude/\n")
        self.put(os.path.join(self.main, "file"), "one\n")
        self.git(self.main, "add", ".gitignore", "file")
        self.git(self.main, "commit", "-qm", "first")
        self.git(self.main, "remote", "add", "origin", os.path.join(self.dir, "origin.git"))
        self.git(self.main, "push", "-q", "origin", "main")
        os.makedirs(os.path.join(self.main, "tasks"))
        self.hours = 5  # since every worktree was last used

    def tearDown(self):
        subprocess.run(["chmod", "-R", "u+w", self.dir])
        if hasattr(os, "chflags"):
            subprocess.run(["chflags", "-R", "nouchg", self.dir])
        shutil.rmtree(self.dir)

    # ------------------------------------------------------------ helpers

    def put(self, path, text=""):
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as f:
            f.write(text)
        return path

    def git(self, folder, *args):
        return subprocess.run(["git", "-C", folder, *args], check=True, capture_output=True, text=True,
                              env=self.env).stdout

    def add(self, name="build/worktrees/one", branch=None):
        path = os.path.join(self.main, name)
        self.git(self.main, "worktree", "add", "-q", "-b", branch or "b-" + str(abs(hash(name))), path)
        return path

    def commit(self, path, text="two\n"):
        self.put(os.path.join(path, "file"), text)
        self.git(path, "commit", "-qam", "change")

    def task(self, number, status="queued", more=""):
        self.put(os.path.join(self.main, "tasks", f"T{number:03d}-x.md"),
                 f"---\nid: T{number:03d}\nstatus: {status}\narea: kit\n{more}---\n\n## Goal\n\nx\n")

    def tool(self, *args, age=True):
        """Run the tool; unless age is False, every worktree was last used long ago."""
        admin = os.path.join(self.main, ".git", "worktrees")
        if age and os.path.isdir(admin):
            then = time.time() - self.hours * 3600
            for name in os.listdir(admin):
                for part in ("HEAD", "logs/HEAD", "index"):
                    if os.path.exists(os.path.join(admin, name, part)):
                        os.utime(os.path.join(admin, name, part), (then, then))
        return subprocess.run([sys.executable, TOOL, *args], cwd=self.main, env=self.env,
                              capture_output=True, text=True)

    def judged(self, path):
        r = self.tool("list", "--json")
        self.assertEqual(r.returncode, 0, r.stderr)
        return next(f for f in json.loads(r.stdout)["folders"] if f["path"] == path)

    def expect(self, path, verdict, code=None):
        found = self.judged(path)
        self.assertEqual(found["verdict"], verdict, found["reasons"])
        if code:
            self.assertIn(code, [r["code"] for r in found["reasons"]], found["reasons"])
        return found

    def refused(self, path, why, *args):
        r = self.tool("remove", *(args or [path]))
        self.assertNotEqual(r.returncode, 0, r.stdout)
        self.assertIn(why, r.stderr)
        self.assertTrue(os.path.lexists(path))

    def removed(self, path, *args):
        r = self.tool("remove", *(args or [path]))
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertFalse(os.path.lexists(path))
        self.assertNotIn(f"worktree {path}\n", self.git(self.main, "worktree", "list", "--porcelain"))
        return r

    # ------------------------------------------------------------ the verdicts

    def test_a_finished_folder_can_go(self):
        path = self.add()
        self.assertEqual(self.expect(path, "can go")["reasons"], [])

    def test_the_main_checkout(self):
        self.expect(self.main, "keep", "main")
        self.refused(self.main, "main checkout")

    def test_the_folders_that_stay(self):
        for name in (".claude/worktrees/desktop", "build/worktrees/kc-c"):
            path = self.add(name)
            self.expect(path, "keep", "kept")
            self.refused(path, "stays")

    def test_the_keep_file(self):
        path = self.add("build/worktrees/apps-x")
        other = self.add("build/worktrees/other")
        self.put(os.path.join(self.main, "build/folders-keep.txt"), "# a note\nbuild/worktrees/apps- # theirs\n")
        self.assertIn("theirs", self.expect(path, "keep", "kept-file")["reasons"][0]["text"])
        self.expect(other, "can go")

    def test_a_keep_file_that_cannot_be_read(self):
        path = self.add()
        os.makedirs(os.path.join(self.main, "build/folders-keep.txt"))
        self.expect(path, "ask", "unread")

    def test_a_folder_outside_the_known_parents(self):
        path = os.path.join(self.dir, "elsewhere")
        self.git(self.main, "worktree", "add", "-q", "-b", "e", path)
        self.expect(path, "keep", "elsewhere")
        self.refused(path, "outside")

    def test_locked_in_git(self):
        path = self.add()
        self.git(self.main, "worktree", "lock", "--reason", "mine", path)
        self.expect(path, "keep", "locked")
        self.refused(path, "locked")

    def test_an_agent_is_registered_there(self):
        path = self.add()
        self.put(self.agents, json.dumps([{"name": "x", "cwd": os.path.join(path, "sub"), "listening": False}]))
        self.expect(path, "keep", "agent")
        self.refused(path, "registered")

    def test_a_process_works_there(self):
        path = self.add()
        sleeper = subprocess.Popen(["sleep", "60"], cwd=path)
        try:
            self.expect(path, "keep", "process")
            self.refused(path, "working folder")
        finally:
            sleeper.kill()
            sleeper.wait()

    def test_an_open_task_named_by_the_branch(self):
        self.task(7)
        path = self.add(branch="kit/t007-thing")
        self.assertEqual(self.expect(path, "keep", "task")["area"], "kit")
        self.refused(path, "T007 is queued")

    def test_an_open_task_named_by_the_folder(self):
        self.task(1022, "in-progress")
        self.expect(self.add("build/worktrees/t1022"), "keep", "task")

    def test_an_open_task_named_by_the_preview_branch(self):
        self.task(8, more="preview: canvas kit/look: An entry\n")
        self.expect(self.add(branch="kit/look"), "keep", "task")

    def rested(self, branch="kit/t007-thing", name="build/worktrees/one"):
        """A folder of the open task T007, with a pushed commit of its own, unused for 49 hours."""
        self.task(7, "in-progress")
        path = self.add(name, branch=branch)
        self.commit(path)
        self.git(path, "push", "-q", "origin", branch)
        self.hours = 49
        return path

    def test_an_open_task_whose_folder_rested(self):
        path = self.rested()
        self.expect(path, "can go", "rested")
        self.removed(path)
        self.git(self.main, "rev-parse", "--verify", "refs/heads/kit/t007-thing")

    def test_an_open_task_whose_folder_has_not_rested_enough(self):
        path = self.rested()
        self.hours = 47
        self.expect(path, "keep", "task")
        self.refused(path, "T007 is in-progress")

    def test_a_rested_folder_with_something_to_lose(self):
        path = self.rested()
        for name, code in (("file", "changed"), ("new", "untracked"), ("build/notes.txt", "ignored")):
            with self.subTest(code):
                self.put(os.path.join(path, name), "three\n")
                self.expect(path, "keep", code)
                self.refused(path, "T007 is in-progress", "--yes-ask", path)
                if name == "file":
                    self.git(path, "checkout", "file")
                else:
                    os.remove(os.path.join(path, name))
        self.expect(path, "can go")

    def test_a_rested_folder_with_only_what_a_build_makes_again(self):
        path = self.rested()
        self.put(os.path.join(path, "node_modules/x/index.js"))
        self.expect(path, "can go", "rested")

    def test_a_rested_folder_with_a_commit_that_is_not_pushed(self):
        path = self.rested()
        self.commit(path, "three\n")
        self.expect(path, "keep", "commits")
        self.refused(path, "nowhere else")

    def test_a_rested_folder_that_a_preview_shows(self):
        for kind in ("canvas", "web"):
            with self.subTest(kind):
                path = self.rested(f"look/{kind}", f"build/worktrees/{kind}")
                self.task(7, "in-progress", more=f"preview: {kind} look/{kind}: An entry\n")
                self.expect(path, "keep", "preview")
                self.refused(path, "preview shows its branch")

    def test_a_rested_folder_that_is_listed_as_kept(self):
        path = self.rested()
        self.put(os.path.join(self.main, "build/folders-keep.txt"), "build/worktrees/one # mine\n")
        self.expect(path, "keep", "kept-file")

    def test_a_rested_folder_with_somebody_in_it(self):
        path = self.rested()
        sleeper = subprocess.Popen(["sleep", "60"], cwd=path)
        try:
            self.expect(path, "keep", "process")
        finally:
            sleeper.kill()
            sleeper.wait()
        self.put(self.agents, json.dumps([{"name": "x", "cwd": path, "listening": True}]))
        self.expect(path, "keep", "agent")

    def test_a_rested_folder_when_something_cannot_be_read(self):
        path = self.rested()
        self.put(self.agents, "not json")
        self.expect(path, "keep", "unread")

    def test_a_done_task(self):
        self.task(7, "done")
        self.expect(self.add(branch="kit/t007-thing"), "can go")

    def test_a_task_that_is_not_on_the_board(self):
        self.expect(self.add(branch="kit/t999-thing"), "ask", "no-task")

    def test_a_design_round(self):
        self.task(7, "done")
        self.put(os.path.join(self.main, "build/preview/targets.json"),
                 json.dumps({"T007": {"url": "https://private.invalid/page"}}))
        path = self.add(branch="kit/t007-thing")
        self.expect(path, "keep", "round")
        self.refused(path, "design round")
        self.assertNotIn("private.invalid", self.tool("list", "--json").stdout)

    def test_design_rounds_that_cannot_be_read(self):
        path = self.add()
        self.put(os.path.join(self.main, "build/preview/targets.json"), "https://private.invalid/page")
        self.expect(path, "ask", "unread")
        self.assertNotIn("private.invalid", self.tool("list", "--json").stdout)

    def test_agents_that_cannot_be_read(self):
        path = self.add()
        self.put(self.agents, "not json")
        self.expect(path, "ask", "unread")

    def test_processes_that_cannot_be_read(self):
        path = self.add()
        lsof = self.put(os.path.join(self.dir, "bin/lsof"), "#!/bin/sh\nexit 1\n")
        os.chmod(lsof, 0o755)
        self.expect(path, "ask", "unread")

    def test_a_folder_that_is_gone(self):
        path = self.add()
        shutil.rmtree(path)
        self.expect(path, "ask", "unread")

    def test_a_changed_file(self):
        path = self.add()
        self.put(os.path.join(path, "file"), "other\n")
        self.expect(path, "ask", "changed")
        self.refused(path, "changed or staged")

    def test_a_staged_file(self):
        path = self.add()
        self.put(os.path.join(path, "new"), "x")
        self.git(path, "add", "new")
        self.expect(path, "ask", "changed")

    def test_a_file_git_does_not_know(self):
        path = self.add()
        self.put(os.path.join(path, "loose file"), "x")
        self.assertEqual(self.expect(path, "ask", "untracked")["lost"]["untracked"], ["loose file"])
        self.refused(path, "does not know")

    def test_a_half_done_merge(self):
        path = self.add()
        gitdir = self.git(path, "rev-parse", "--absolute-git-dir").strip()
        self.put(os.path.join(gitdir, "MERGE_HEAD"), self.git(path, "rev-parse", "HEAD"))
        self.expect(path, "ask", "in-progress")

    def test_a_commit_that_is_nowhere_else(self):
        path = self.add(branch="kit/work")
        self.commit(path)
        found = self.expect(path, "ask", "commits")
        self.assertEqual((found["lost"]["commits"], found["lost"]["commits_on_main"]), (1, False))
        self.refused(path, "nowhere else")

    def test_a_commit_on_another_branch_of_origin(self):
        path = self.add(branch="kit/work")
        self.commit(path)
        self.git(path, "push", "-q", "origin", "HEAD:refs/heads/elsewhere")
        self.expect(path, "can go")

    def test_a_commit_whose_content_landed_in_another_form(self):
        path = self.add(branch="kit/work")
        self.commit(path, "half\n")
        self.commit(path, "two\n")
        self.commit(self.main, "two\n")
        self.commit(self.main, "three\n")
        self.git(self.main, "push", "-q", "origin", "main")
        found = self.expect(path, "ask", "commits")
        self.assertEqual((found["lost"]["commits"], found["lost"]["commits_on_main"]), (2, True))
        self.assertIn("on main", found["reasons"][0]["text"])

    def test_outputs_a_build_makes_again(self):
        path = self.add()
        for name in ("node_modules/a/i.js", "kit/node_modules/b", "dist/x", "build/hosted-jobs/1/log",
                     "build/cargo/CACHEDIR.TAG", "build/cargo/debug/bin", "target/.rustc_info.json", "target/x",
                     "build/.bun/cache/y"):
            self.put(os.path.join(path, name), "x")
        self.put(os.path.join(self.main, ".git/info/exclude"), "dist/\n")
        self.expect(path, "can go")

    def test_ignored_files_no_build_makes_again(self):
        path = self.add()
        self.put(os.path.join(path, "build/t1/result.md"), "x" * 5000)
        self.put(os.path.join(path, "build/t1/node_modules/a"), "x")
        self.put(os.path.join(path, ".env"), "x")
        items = dict(self.expect(path, "ask", "ignored")["lost"]["ignored"])
        self.assertEqual(sorted(items), [".env", "build/t1"])
        self.assertGreaterEqual(items["build/t1"], 5000)
        self.refused(path, "no build makes again")

    def test_a_worktree_inside_another(self):
        outer = self.add(".claude/worktrees/agent-a")
        inner = self.add(".claude/worktrees/agent-a/build/worktrees/in")
        self.expect(outer, "keep", "nested")
        self.refused(outer, "inside")
        self.expect(inner, "can go")
        self.removed(inner)
        self.removed(outer)

    def test_list_changes_nothing(self):
        path = self.add()
        os.utime(os.path.join(path, "file"), (1, 1))  # the index is now stale
        gitdir = self.git(path, "rev-parse", "--absolute-git-dir").strip()

        def state():
            with open(os.path.join(gitdir, "index"), "rb") as f:
                return f.read(), self.git(self.main, "for-each-ref"), sorted(os.listdir(self.main + "/build"))

        before = state()
        self.assertEqual(self.tool("list").returncode, 0)
        self.assertEqual(state(), before)

    def test_one_area(self):
        self.add("build/worktrees/k", "kit/x")
        self.add("build/worktrees/a", "apps-x")
        r = json.loads(self.tool("list", "--json", "--area", "kit").stdout)
        self.assertEqual([f["name"] for f in r["folders"]], ["build/worktrees/k"])

    def test_used_in_the_last_three_hours(self):
        path = self.add()
        r = self.tool("list", "--json", age=False)
        found = next(f for f in json.loads(r.stdout)["folders"] if f["path"] == path)
        self.assertEqual((found["verdict"], [x["code"] for x in found["reasons"]]), ("ask", ["recent"]))
        self.assertIn("used 0.0 h ago", found["reasons"][0]["text"])

    def test_a_link_from_another_worktree(self):
        path = self.add()
        other = self.add("build/worktrees/trial")
        os.makedirs(os.path.join(path, "node_modules"))
        os.symlink(os.path.join(path, "node_modules"), os.path.join(other, "node_modules"))
        found = self.expect(path, "ask", "linked")
        self.assertIn("build/worktrees/trial", found["reasons"][0]["text"])
        self.refused(path, "a link into it")

    # ------------------------------------------------------------ remove

    def test_remove_keeps_the_branch_and_writes_a_line(self):
        path = self.add(branch="kit/work")
        head = self.git(path, "rev-parse", "HEAD").strip()
        self.removed(path)
        self.assertIn("kit/work", self.git(self.main, "branch", "--list", "kit/work"))
        with open(os.path.join(self.main, "build/folders-removed.txt")) as f:
            line = f.read().rstrip("\n").split("\t")
        self.assertEqual(line[:3], [path, "kit/work", head])
        self.assertEqual(len(line), 4)

    def test_remove_with_ignored_outputs_and_a_space_in_the_name(self):
        path = self.add("build/worktrees/a name")
        self.put(os.path.join(path, "node_modules/a"), "x")
        self.removed(path)

    def test_remove_with_a_read_only_folder_among_the_outputs(self):
        path = self.add()
        self.put(os.path.join(path, "node_modules/a/b"), "x")
        os.chmod(os.path.join(path, "node_modules/a"), 0o555)
        self.removed(path)

    @unittest.skipUnless(hasattr(os, "chflags"), "needs a file that cannot be deleted")
    def test_a_removal_that_git_refuses_half_way(self):
        path = self.add()
        stuck = self.put(os.path.join(path, "node_modules/stuck"), "x")
        os.chflags(stuck, stat.UF_IMMUTABLE)
        r = self.tool("remove", path)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("only partly removed", r.stderr)
        self.assertNotIn("Traceback", r.stderr)
        with open(os.path.join(self.main, "build/folders-removed.txt")) as f:
            self.assertTrue(f.read().endswith("\tpartly\n"))

    def test_git_refuses_before_it_touches_anything(self):
        path = self.add()
        # A submodule: nothing tools/folders looks at, and git will not remove the worktree.
        self.git(path, "-c", "protocol.file.allow=always", "submodule", "--quiet", "add",
                 os.path.join(self.dir, "origin.git"), "sub")
        self.git(path, "commit", "-qm", "sub")
        self.git(path, "push", "-q", "origin", "HEAD:refs/heads/with-sub")
        self.refused(path, "git refuses")

    def test_a_link_given_for_a_folder(self):
        path = self.add()
        link = os.path.join(self.main, "build/worktrees/link")
        os.symlink(path, link)
        self.refused(path, "it is a link", link)

    def test_a_link_where_the_folder_was(self):
        path = self.add()
        aside = os.path.join(self.dir, "aside")
        os.rename(path, aside)
        os.symlink(aside, path)
        self.expect(path, "ask", "unread")
        r = self.tool("remove", "--yes-ask", path)
        self.assertNotEqual(r.returncode, 0)
        # The tool's own refusal, before git or a deletion is tried.
        self.assertIn("not removed: " + path + ": it is a link", r.stderr)
        self.assertTrue(os.path.islink(path))
        self.assertTrue(os.path.exists(os.path.join(aside, "file")))

    def test_what_is_not_a_worktree(self):
        path = os.path.join(self.main, "build/elsewhere")
        os.makedirs(path)
        self.refused(path, "not a worktree", "--yes-ask", path)

    # ------------------------------------------------------------ folders git does not list

    def orphan(self, name="build/worktrees/apps-left", hours=5):
        path = os.path.join(self.main, name)
        self.put(os.path.join(path, "build/result"), "x")
        then = time.time() - hours * 3600
        for part in ("build/result", "build", ""):
            os.utime(os.path.join(path, part), (then, then))
        return path

    def test_an_orphan_is_listed_and_goes_only_when_named(self):
        for name in ("build/worktrees/apps-left", ".claude/worktrees/left"):
            path = self.orphan(name)
            found = self.expect(path, "ask", "orphan")
            self.assertEqual([r["code"] for r in found["reasons"]], ["orphan"])
            self.assertEqual(found["lost"]["changed"] + found["lost"]["untracked"], [])
            self.refused(path, "git does not list it")
            self.removed(path, "--yes-ask", path)
            self.assertTrue(os.path.exists(os.path.join(self.main, "file")))

    def test_a_worktree_that_git_forgot(self):
        path = self.add()
        shutil.rmtree(os.path.join(self.main, ".git", "worktrees", os.path.basename(path)))
        found = self.expect(path, "ask", "orphan")
        self.assertIn(".git of its own", found["reasons"][0]["text"])

    def test_an_orphan_in_use(self):
        path = self.orphan(hours=0)
        self.expect(path, "ask", "recent")
        self.put(self.agents, json.dumps([{"name": "x", "cwd": path, "listening": True}]))
        self.expect(path, "keep", "agent")
        self.put(self.agents, "[]")
        self.put(os.path.join(self.main, "build/folders-keep.txt"), "build/worktrees/apps- # theirs\n")
        self.expect(path, "keep", "kept-file")
        self.refused(path, "keep", "--yes-ask", path)
        os.remove(os.path.join(self.main, "build/folders-keep.txt"))
        sleeper = subprocess.Popen(["sleep", "60"], cwd=path)
        try:
            self.expect(path, "keep", "process")
            self.refused(path, "keep", "--yes-ask", path)
        finally:
            sleeper.kill()
            sleeper.wait()

    def test_a_plain_folder_that_holds_a_worktree(self):
        inner = self.add("build/worktrees/group/in")
        outer = os.path.join(self.main, "build/worktrees/group")
        self.expect(outer, "keep", "nested")
        self.refused(outer, "inside", "--yes-ask", outer)
        self.expect(inner, "can go")

    def test_links_and_files_beside_the_worktrees_are_not_orphans(self):
        self.put(os.path.join(self.main, "build/worktrees/note"), "x")
        os.symlink(self.dir, os.path.join(self.main, "build/worktrees/link"))
        names = [f["name"] for f in json.loads(self.tool("list", "--json").stdout)["folders"]]
        self.assertEqual(names, ["."])

    def test_the_area_of_an_orphan(self):
        for name, area in (("apps-left", "apps"), ("kit-left", "kit"), ("land-base", "unknown")):
            self.assertEqual(self.judged(self.orphan(f"build/worktrees/{name}"))["area"], area)

    def test_yes_ask(self):
        path = self.add()
        self.put(os.path.join(path, "loose"), "x")
        self.put(os.path.join(path, "build/result"), "x")
        r = self.removed(path, "--yes-ask", path)
        self.assertIn("loose", r.stdout)
        self.assertIn("build/result", r.stdout)

    def test_yes_ask_covers_its_one_path_only(self):
        one, two = self.add(), self.add("build/worktrees/two")
        for path in (one, two):
            self.put(os.path.join(path, "loose"), "x")
        self.refused(one, "one path", "--yes-ask", one, "--yes-ask", two)
        r = self.tool("remove", "--yes-ask", one, two)
        self.assertNotEqual(r.returncode, 0)
        self.assertFalse(os.path.exists(one))
        self.assertTrue(os.path.exists(two))

    def test_yes_ask_never_removes_keep(self):
        self.task(7)
        path = self.add(branch="kit/t007-x")
        self.refused(path, "keep", "--yes-ask", path)


if __name__ == "__main__":
    unittest.main()
