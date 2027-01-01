#!/usr/bin/env python3
"""How the behaviour shards are evened, and what says that they are not (shards.py, T1127), over
parts and logs made here. No container; Python and bash only.

    python3 kit/tests/ci/shards_test.py
"""
import contextlib, io, os, re, subprocess, sys, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.dont_write_bytecode = True
sys.path.insert(0, HERE)
import shards


class Table(unittest.TestCase):
    """The repository's own parts and workflow (no parts made here)."""

    def test_the_workflow_has_a_job_for_each_shard_the_parts_name_and_no_other(self):
        workflow = os.path.join(HERE, "..", "..", "..", ".github", "workflows", "kit.yml")
        with open(workflow, encoding="utf-8") as f:
            matrices = re.findall(r"^\s*suite: \[(behaviour-.+)\]$", f.read(), re.M)
        wanted = [f"behaviour-{n}" for n in shards.table()]
        self.assertEqual([m.split(", ") for m in matrices], [wanted] * 3)

    def test_a_name_that_no_part_has_is_refused_before_anything_is_built(self):
        runner = os.path.join(shards.PARTS, "..", "behaviour.sh")
        r = subprocess.run(["bash", runner, "--only", "lists,list"], capture_output=True, text=True, timeout=60)
        self.assertEqual((r.returncode, r.stdout, r.stderr), (2, "", "behaviour.sh: no part named list (--list)\n"))


class Shards(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(prefix="kit-shards-")
        self.addCleanup(folder.cleanup)
        self.kit = folder.name
        os.makedirs(os.path.join(self.kit, "parts"))
        for name, value in ("KIT", self.kit), ("PARTS", os.path.join(self.kit, "parts")), ("STANDALONE", {"tasks": "2"}):
            self.addCleanup(setattr, shards, name, getattr(shards, name))
            setattr(shards, name, value)

    def part(self, file, *declared):
        with open(os.path.join(self.kit, "parts", f"{file}.sh"), "w") as f:
            f.write("".join(f"part {name} {shard}\n" for name, shard in declared) + "run() { true; }\n")

    def logs(self, run, **took):
        """The logs of RUN: s1={"a": 10}, a line a file; =tasks a stage of its own."""
        root = os.path.join(self.kit, run)
        self.declared = ""
        for f in os.listdir(os.path.join(self.kit, "parts")):
            with open(os.path.join(self.kit, "parts", f)) as g:
                self.declared += g.read()
        for shard, parts in took.items():
            d = os.path.join(root, f"kit-logs-behaviour-{shard[1:]}-ARM64")
            os.makedirs(d)
            own = {k[1:]: v for k, v in parts.items() if k.startswith("=")}
            rest = {k: v for k, v in parts.items() if not k.startswith("=")}
            with open(os.path.join(d, "components.log"), "w") as f:
                f.write("".join(f"PASS {k}.check: it\nbehaviour.sh: part {k} took {v} s\n" for k, v in rest.items()))
            ran = [p for k in rest for p in k.split(", ") if f"part {p} {shard[1:]}\n" in self.declared] + list(own)
            with open(os.path.join(d, "shard.txt"), "w") as f:
                f.write(" ".join([shard[1:], *ran]) + "\n")
            with open(os.path.join(d, "stages.tsv"), "w") as f:
                f.write("".join(f"{k}\t0\t{v}\n" for k, v in [("components", sum(rest.values())), *own.items()]))
        return root

    def even(self, count, *folders, write=False):
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            shards.even(count, folders, write)
        return said.getvalue()

    def test_a_check_that_must_be_decided_and_was_not_turns_the_verdict_red(self):
        # T2800: a PASS or a FAIL in any of the shard's logs decides it; UNJUDGED or nothing does not.
        self.part("drag", ("drag-out", 1))
        root = self.logs("run", s1={"drag-out": 1})
        d = os.path.join(root, "kit-logs-behaviour-1-ARM64")
        said = lambda: self.verdict(root)
        self.assertIn("FAIL shards.not-decided: drag-out.gtk", said())
        with open(os.path.join(d, "other.log"), "w") as f:
            f.write("UNJUDGED drag-out.gtk: SKIPPED\n")
        self.assertIn("FAIL shards.not-decided: drag-out.gtk", said())
        with open(os.path.join(d, "other.log"), "w") as f:
            f.write("PASS drag-out.gtk: it\n")
        self.assertNotIn("not-decided", said())

    def verdict(self, root):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            shards.check_logs({"1": ["drag-out"]}, root, "behaviour", [])
        return out.getvalue()

    def test_times_lists_the_longest_first_with_each_shards_sum(self):
        for name, shard in ("a", 1), ("b", 2), ("c", 2):
            self.part(name, (name, shard))
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            shards.listed([self.logs("r", s1={"a": 10}, s2={"b": 30, "=tasks": 5})])
        self.assertEqual(said.getvalue(), "  30 s  shard 2  b\n  10 s  shard 1  a\n   5 s  shard 2  tasks\n"
                         "   - s  shard 2  c\nseconds a shard: 1: 10, 2: 35\n")
        # A part that has moved since keeps the time it has in the logs.
        self.part("b", ("b", 3))
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            shards.listed([os.path.join(self.kit, "r")])
        self.assertIn("  30 s  shard 3  b\n", said.getvalue())

    def test_the_longest_shard_gives_to_the_new_one_and_nothing_else_moves(self):
        for name, shard in ("a", 1), ("b", 2), ("c", 2), ("d", 2):
            self.part(name, (name, shard))
        said = self.even(3, self.logs("r", s1={"a": 100}, s2={"b": 100, "c": 90, "d": 5, "=tasks": 0}), write=True)
        self.assertEqual(said, "b: shard 2 to 3 (100 s)\nseconds a shard: 1: 100 to 100, 2: 195 to 95, 3: 0 to 100\n")
        self.assertEqual(sorted(s for _, s, _ in shards.declarations()), ["1", "2", "2", "2", "3"])

    def test_a_file_run_in_two_shards_is_weighed_in_each_and_moves_apart(self):
        self.part("many", ("main", 1), ("menus", 1), ("desktop", 2))
        self.part("other", ("other", 2))
        self.logs("r", s1={"main, menus, desktop": 60}, s2={"main, menus, desktop": 40, "other": 60})
        self.assertIn("desktop: shard 2 to 3 (40 s)", self.even(3, os.path.join(self.kit, "r"), write=True))
        self.assertEqual({p: s for p, s, _ in shards.declarations() if p != "tasks"}, {"main": "1", "menus": "1", "desktop": "3", "other": "2"})

    def test_a_time_is_the_median_of_the_runs(self):
        self.part("a", ("a", 1))
        folders = [self.logs(f"r{i}", s1={"a": s}) for i, s in enumerate((10, 12, 300))]
        self.assertEqual(shards.times(folders), {("parts/a.sh", ("a",)): 12})

    def test_a_stage_of_its_own_counts_and_does_not_move(self):
        for name in "a", "b":
            self.part(name, (name, 1))
        said = self.even(2, self.logs("r", s1={"a": 50, "b": 40}, s2={"=tasks": 90}))
        self.assertEqual(said, "seconds a shard: 1: 90 to 90, 2: 90 to 90\n")

    def test_a_part_with_no_time_is_named_and_left(self):
        self.part("a", ("a", 1))
        self.part("new", ("new", 1))
        self.assertIn("no time in these logs, left where they are: new, tasks", self.even(2, self.logs("r", s1={"a": 50})))

    def test_a_shard_over_a_quarter_above_the_median_is_named_and_none_below(self):
        self.assertEqual(shards.uneven({"1": 700, "2": 740, "3": 690, "4": 780}), [])
        (line,) = shards.uneven({"1": 780, "2": 1160, "3": 840, "4": 680})
        self.assertIn("shard 2 took 19m20s, 1.4 times the median of the 4 (13m30s)", line)


if __name__ == "__main__":
    unittest.main(verbosity=2)
