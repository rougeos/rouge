#!/usr/bin/env python3
"""The picture checks' script (packages/components/test/snapshots.sh, T2415) runs every one of its
steps, whatever the one before it said, and fails at its end. The script itself, with stand-ins for
`node` and `timeout` that do as each test asks: no pictures, no session. Python and bash only.

    python3 kit/tests/ci/snapshots_test.py
"""
import os, subprocess, tempfile, unittest

SCRIPT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "packages", "components", "test", "snapshots.sh")
# Writes down each step, then ends as the first line of the plan whose word is in the step says.
NODE = """#!/usr/bin/env bash
echo "$*" >> "$STEPS"
while IFS='|' read -r word code said; do
  if [ -n "$word" ] && [[ "$*" == *"$word"* ]]; then
    [ -n "$said" ] && echo "$said"
    exit "$code"
  fi
done <<< "$PLAN"
echo "PASS stand-in: $1"
"""
# `timeout --kill-after=10 SECONDS COMMAND…`: runs the command, whose 124 is then a step out of time.
TIMEOUT = """#!/usr/bin/env bash
shift 2
exec "$@"
"""


class EveryStepRuns(unittest.TestCase):
    def run_script(self, *plan):
        with tempfile.TemporaryDirectory(prefix="kit-snapshots-") as folder:
            for name, text in (("node", NODE), ("timeout", TIMEOUT)):
                path = os.path.join(folder, name)
                with open(path, "w", encoding="utf-8") as f:
                    f.write(text)
                os.chmod(path, 0o755)
            steps = os.path.join(folder, "steps")
            env = dict(os.environ, PATH=folder + os.pathsep + os.environ["PATH"], STEPS=steps, PLAN="\n".join(plan))
            r = subprocess.run(["bash", SCRIPT, os.path.join(folder, "out")], env=env, capture_output=True, text=True, timeout=60)
            with open(steps, encoding="utf-8") as f:
                return r.returncode, r.stdout.splitlines(), [line.replace(folder, "") for line in f.read().splitlines()]

    def setUp(self):
        self.status, self.said, self.all_steps = self.run_script()

    def test_green_when_every_step_is(self):
        self.assertEqual(self.status, 0, self.said[-5:])
        self.assertGreater(len(self.all_steps), 40)
        self.assertFalse([line for line in self.said if line.startswith("FAIL")])

    def test_a_red_step_hides_no_other_and_the_script_fails(self):
        status, said, steps = self.run_script("window-corner.mjs|1|FAIL corner.one: first", "pill-ends.mjs|1|FAIL pill.two: last")
        self.assertEqual(steps, self.all_steps)
        self.assertEqual(status, 1)
        self.assertEqual([line for line in said if line.startswith("FAIL")], ["FAIL corner.one: first"] * 2 + ["FAIL pill.two: last"] * 2)
        self.assertIn("snapshots.sh: 4 of its steps are red:", said)

    def test_a_step_that_breaks_with_no_line_gets_one(self):
        status, said, steps = self.run_script("window-edge.mjs|3|")
        self.assertEqual((status, steps), (1, self.all_steps))
        [line] = [line for line in said if line.startswith("FAIL")]
        self.assertRegex(line, r"^FAIL snapshots\.step: ended with 3 and no FAIL line of its own: node .*window-edge\.mjs")

    def test_a_step_out_of_time_ends_the_script(self):
        status, said, steps = self.run_script("toolbar-size.mjs|124|")
        self.assertEqual(status, 1)
        self.assertIn("toolbar-size.mjs", steps[-1])
        self.assertLess(len(steps), len(self.all_steps))
        self.assertRegex(said[-1], r"^FAIL snapshots\.time-limit: did not end within 60 s: node .*toolbar-size\.mjs")


if __name__ == "__main__":
    unittest.main()
