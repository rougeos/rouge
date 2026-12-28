#!/usr/bin/env python3
"""What starts the workflow `kit` is what its `plan` job counts as its own. `on.push.paths` names the files, and
the step's `kit()` repeats them: one that is there alone starts a run that builds and checks nothing, and is green.
And what the build job puts beside the native module is what the test jobs are handed (T555).

    python3 kit/tests/ci/unittest-lines.py ci.plan kit/tests/ci/plan_test.py
"""
import os, re, subprocess, unittest

HERE = os.path.dirname(os.path.abspath(__file__))


def text_of(path):
    with open(os.path.join(HERE, path), encoding="utf-8") as f:
        return f.read()


WORKFLOW = text_of("../../../.github/workflows/kit.yml")


def filter_of(workflow):
    """`on.push.paths`, in order: (whether it takes a file, or with `!` leaves it out; the pattern)."""
    block = re.search(r"^    paths:\n((?:      .*\n)+)", workflow, re.M).group(1)
    entries = [row.strip()[2:].strip("'\"") for row in block.splitlines() if not row.strip().startswith("#")]
    return [(not e.startswith("!"), e.lstrip("!")) for e in entries]


def step_of(workflow):
    """The step's `kit()`, as bash."""
    return re.search(r"^        kit\(\) \{.*?^        \}\n", workflow, re.M | re.S).group(0)


def entries_of(step):
    """What `kit()` lists: {(whether it says yes, the pattern)}."""
    rows = re.findall(r"^ +([^\s()]+)\) return ([01]) ;;", re.sub(r"\\\n +", "", step), re.M)
    return {(code == "0", pattern) for patterns, code in rows for pattern in patterns.split("|")}


def in_bash(pattern):
    """A pattern of the filter as `case` has it, where `*` takes a `/` too."""
    return pattern.replace("/**/*", "/*").replace("/**", "/*")


def differences(workflow):
    asked = {(takes, in_bash(pattern)) for takes, pattern in filter_of(workflow)}
    return sorted(pattern for _, pattern in asked ^ entries_of(step_of(workflow)))


def starts(path, entries):
    """Whether the filter takes the file: the last pattern that is its own says."""
    said = False
    for takes, pattern in entries:
        parts = re.split(r"(\*\*/|\*\*|\*)", pattern)
        if re.fullmatch("".join({"**/": "(.*/)?", "**": ".*", "*": "[^/]*"}.get(p, re.escape(p)) for p in parts), path):
            said = takes
    return said


def braces(words):
    """What bash makes of `a{b,c}`, for each of the words."""
    out = set()
    for word in words:
        head, _, rest = word.partition("{")
        inner, _, tail = rest.partition("}")
        out |= {head + part + tail for part in inner.split(",")} if rest else {word}
    return out


def programs(text, folder):
    """The system helper's programs that a text names in a folder."""
    return {os.path.basename(p) for p in braces(re.findall(rf"{folder}/(kit-system[\w{{}},-]*)", text))}


def without_player(text):
    return re.sub(r"^ +\S+-fake-player\n", "", text, flags=re.M).replace("power,player}", "power}")


class Programs(unittest.TestCase):
    def handed(self, workflow, job):
        """The programs that the hand-over names, that the test jobs may run, and that a hosted job may."""
        upload = re.search(r"name: kit-bin-.*?retention-days", workflow, re.S).group(0)
        return [programs(upload, "addon"), programs(re.search(r"chmod \+x kit/target/release/vinput.*", workflow).group(0), "addon"),
                programs(re.search(r"for f in release/vinput.*", job).group(0), "addon")]

    def test_what_the_build_makes_is_handed_on(self):
        built = programs(re.search(r"install -m 755 (target/release/kit-system.*) \.\./target/addon/", text_of("suite.sh")).group(1), "release")
        self.assertGreater(len(built), 4)
        job = text_of("../../../.github/workflows/kit-job.yml")
        self.assertEqual(self.handed(WORKFLOW, job), [built] * 3)
        self.assertIn("--bin kit-web-stand-in", text_of("suite.sh"))
        self.assertEqual([WORKFLOW.count("release/kit-web-stand-in"), job.count("release/kit-web-stand-in")], [2, 1])
        missing = built - {"kit-system-fake-player"}
        self.assertEqual(self.handed(without_player(WORKFLOW), without_player(job)), [missing] * 3)


class Plan(unittest.TestCase):
    def test_the_two_lists_are_the_same(self):
        self.assertGreater(len(filter_of(WORKFLOW)), 20)
        self.assertEqual(differences(WORKFLOW), [])

    def test_an_entry_that_one_of_them_lacks_is_named(self):
        for takes, pattern in filter_of(WORKFLOW):
            row = f"      - {pattern}\n" if takes else f"      - '!{pattern}'\n"
            self.assertEqual(WORKFLOW.count(row), 1, pattern)
            self.assertEqual(differences(WORKFLOW.replace(row, "")), [in_bash(pattern)])
            step = step_of(WORKFLOW)
            without = re.sub(rf"(?<=[\s|]){re.escape(in_bash(pattern))}(?=[|)])", "no/such/file", step, count=1)
            self.assertEqual(differences(WORKFLOW.replace(step, without)), sorted([in_bash(pattern), "no/such/file"]))

    def test_the_step_answers_as_the_filter_does(self):
        entries = filter_of(WORKFLOW)
        files = ["README.md", "os/README.md", "desktop/compositor/src/main.rs", "kit/README.md", "tools/other"]
        for _, pattern in entries:
            one = pattern.replace("**/*", "**").replace("**", "a/b.c").replace("*", "a")
            files += [one, one + ".md", one.replace("a/b.c", "b.md")]
        script = step_of(WORKFLOW) + 'while read -r f; do if kit "$f"; then echo "True $f"; else echo "False $f"; fi; done'
        said = subprocess.run(["bash", "-c", script], input="\n".join(files) + "\n", capture_output=True, text=True, check=True)
        self.assertEqual(said.stdout.splitlines(), [f"{starts(f, entries)} {f}" for f in files])


if __name__ == "__main__":
    unittest.main()
